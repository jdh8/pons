//! Constrained layout sampling — the inverse of [`Inferences`]
//!
//! [`Inferences`] reads an auction *forward* into per-player shown ranges (suit
//! lengths and points).  This module runs that backward: given the player to
//! act, their actual hand, and those ranges, it deals the *other three* hands at
//! random so each falls within everything the calls have shown.
//!
//! Because every range starts at [`Envelope::unknown`] and only ever narrows
//! soundly (`Range::intersect`'s soundness-over-tightness), a hand that truly
//! made these calls always lands inside its range.  The sampled layouts are
//! therefore a sound *superset* of "full deals this auction could have come
//! from" — the substrate a double-dummy search scores each candidate call over
//! (AI-bidder M2.1, the prerequisite for M2.2's call-EV evaluator).  Sound is
//! not conditioned: [`sample_layouts`] accepts uniformly within the readings,
//! including worlds on which the bidder would not make these calls, and
//! [`sample_layouts_replay`][crate::bidding::sampler::sample_layouts_replay]
//! narrows that only by replay of the authored rules (each authored call a
//! legal argmax, abstaining off-book).  Neither is the posterior given the
//! auction.
//!
//! # Method
//!
//! Rejection sampling on top of [`fill_deals`][contract_bridge::deck::fill_deals]:
//! the actor's known thirteen cards are pinned into a partial deal, so every
//! draw deals only the other thirty-nine; a draw is kept iff LHO, partner, and
//! RHO each land within their shown ranges, and discarded otherwise.  This is
//! correct by construction — an accepted layout satisfies every range by the
//! acceptance test itself — and reuses the battle-tested dealer rather than
//! reinventing constrained shuffling.
//!
//! The shown ranges are deliberately loose, so acceptance is workable; a tight
//! or jointly-infeasible auction is bounded by an attempt cap (see
//! [`sample_layouts`]) and may return fewer layouts than requested rather than
//! loop forever.  A smarter importance sampler can replace the rejection loop
//! later if EV throughput demands it; the signature would not change.

use super::Bidder;
use super::inference::{Inferences, Relative, relative_of};
use contract_bridge::auction::{Auction, Call, RelativeVulnerability};
use contract_bridge::deck::fill_deals;
use contract_bridge::{Builder, Card, FullDeal, Hand, Seat};
use rand::Rng;
use rand::seq::SliceRandom;

/// Random deals tried per requested layout before giving up
///
/// Rejection sampling needs roughly `1 / acceptance` draws per kept layout, so
/// the total budget is `n * MAX_ATTEMPTS_PER_LAYOUT`.  The cap exists only to
/// terminate auctions whose ranges no hand can satisfy.
///
/// It was 256, which the ranges *do* approach: `probe-replay-yield` measured
/// 59–93 % fills on ordinary auctions (`(1NT) X`, `1♥ (2♣)`, a 2/1 sequence),
/// each exhausting the whole budget — the shortfall was the cap, not
/// infeasibility.  A short fill is the expensive failure: `ev_all` then averages
/// over fewer, edge-biased worlds.  A draw is ~0.24 µs (same probe), so even a
/// fully-spent 128-layout budget costs ~125 ms against the double-dummy solve
/// each kept layout pays — look harder rather than loosen the envelope
/// ([`Inferences`] soundness).
const MAX_ATTEMPTS_PER_LAYOUT: usize = 4096;

/// Random splits tried per requested mid-play world, before topping up hard-only
///
/// The mid-play sampler ([`sample_hidden_remnants`]) keeps the old, tighter
/// budget: it runs at every turn of every Monte-Carlo playout, and a starved
/// draw there degrades gracefully (the hard masks still hold) rather than
/// shortening the population.
const HIDDEN_ATTEMPTS_PER_WORLD: usize = 256;

/// Total random deals the *replay* sampler will draw for one request — a generous
/// ceiling (~10-20 s, in tempo for a human bid), since a deal is a ~0.3 µs shuffle
/// and the accept test a few classifies, both far below the double-dummy solve
/// each *accepted* layout then pays.  Look as hard as it takes rather than fall
/// back to the unfaithful ranges.
///
/// This is only a backstop: [`REPLAY_DRY_LIMIT`] governs termination in practice,
/// so a feasible auction stops when it fills and an infeasible one bails early.
const REPLAY_DRAW_CAP: usize = 50_000_000;

/// Consecutive rejected draws after which the replay sampler gives up on the
/// current request — the auction is *feasibility*-limited, not budget-limited
/// (e.g. a penalty double needs the doubler to hold 15+, impossible when the
/// actor is strong), so more draws will not help and the caller tops up with the
/// ranges.  Resets on every accept, so it never cuts short an auction yielding
/// more than roughly `1 / REPLAY_DRY_LIMIT`.
const REPLAY_DRY_LIMIT: usize = 1 << 20;

/// How far below its best legal call the policy may rank a player's actual call
/// and still accept the hand, in nats (the replay sampler's relaxation knob).
///
/// **`0.0`: strict argmax, ties accepted** (jdh8, 2026-12-07).  It was `3.0`,
/// tuned for yield on the fear that strict argmax would starve the rejection
/// loop.  The comparison in `docs/ai-bidder/logit-calibration.md` §4e found
/// no starvation (margin 0 filled every decision at three seams, at 1.07 to
/// 4.0 times the draws), better calibration at every seam, and no score loss
/// beyond δ.  Zero is also invariant to rescaling the rule weights, which are
/// precedence, not odds.
const MARGIN: f32 = 0.0;

/// How a batch of sampled worlds was made: the constrained sample against its
/// fallback tier
///
/// Every sampler here rejection-samples against the auction reading and, when
/// the reading starves it, either returns short or **tops up** from a looser
/// tier — unconstrained deals ([`single_dummy_leads`][crate::single_dummy_leads]),
/// range-only deals after rule replay ([`ev_all`][crate::bidding::ev_all]), or
/// hard-only splits mid-play ([`sample_hidden_remnants`]).  The worlds alone
/// do not say which tier dealt them; this does, so a scorer can report how
/// much of a verdict rests on the fallback rather than on the reading.
///
/// Counts add ([`AddAssign`][std::ops::AddAssign], [`Sum`][std::iter::Sum]),
/// so a caller folds per-call stats into per-board or per-arm totals.
/// Collecting them costs one counter per draw and never touches the RNG: a
/// `*_with_stats` variant deals exactly the worlds its plain sibling deals for
/// the same seed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SampleStats {
    /// Worlds asked for
    pub requested: usize,
    /// Random draws the constrained sampler tried
    pub draws: usize,
    /// Worlds the constrained sampler accepted
    pub accepted: usize,
    /// Random draws the fallback tier tried — equal to [`fallback`][Self::fallback]
    /// for an unconditional fill (unconstrained or hard-only), more for
    /// `ev_all`'s rejection-sampled range-only top-up
    pub fallback_draws: usize,
    /// Worlds the fallback tier filled
    pub fallback: usize,
}

impl SampleStats {
    /// Worlds returned: the constrained sample plus the fallback fill
    #[must_use]
    pub const fn returned(&self) -> usize {
        self.accepted + self.fallback
    }

    /// Requested worlds neither tier filled (only `ev_all` can return short)
    #[must_use]
    pub const fn shortfall(&self) -> usize {
        self.requested.saturating_sub(self.returned())
    }

    /// Whether any world came from the fallback tier, or any went unfilled
    #[must_use]
    pub const fn degraded(&self) -> bool {
        self.fallback > 0 || self.shortfall() > 0
    }
}

impl std::ops::AddAssign for SampleStats {
    fn add_assign(&mut self, rhs: Self) {
        self.requested += rhs.requested;
        self.draws += rhs.draws;
        self.accepted += rhs.accepted;
        self.fallback_draws += rhs.fallback_draws;
        self.fallback += rhs.fallback;
    }
}

impl std::ops::Add for SampleStats {
    type Output = Self;

    fn add(mut self, rhs: Self) -> Self {
        self += rhs;
        self
    }
}

impl std::iter::Sum for SampleStats {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::default(), |acc, stats| acc + stats)
    }
}

/// Deal up to `n` full layouts consistent with what an auction has shown
///
/// `hand` is the actor's own thirteen cards and `seat` their absolute seat;
/// both are held fixed while the other three hands are dealt at random so that
/// LHO, partner, and RHO each fall within their [`Inferences`] ranges (which are
/// relative to `seat`, the side to act).  `rng` is the caller's — the model
/// never samples, so the learned floor stays deterministic (invariant §0.5).
///
/// Returns at most `n` layouts.  Fewer (possibly none) means the attempt budget
/// of `n * 4096` draws ran out first, which happens only when the shown ranges
/// are tight or jointly infeasible given `hand`; a caller should read a short
/// result as a weak or absent signal, not an error.
#[must_use]
pub fn sample_layouts(
    hand: Hand,
    seat: Seat,
    inferences: &Inferences,
    rng: &mut impl Rng,
    n: usize,
) -> Vec<FullDeal> {
    sample_layouts_with_stats(hand, seat, inferences, rng, n).0
}

/// [`sample_layouts`] with its [`SampleStats`]: the same layouts for the same
/// `rng`, plus how many draws they took (no fallback tier — a short result
/// shows as [`shortfall`][SampleStats::shortfall])
#[must_use]
pub fn sample_layouts_with_stats(
    hand: Hand,
    seat: Seat,
    inferences: &Inferences,
    rng: &mut impl Rng,
    n: usize,
) -> (Vec<FullDeal>, SampleStats) {
    let budget = n.saturating_mul(MAX_ATTEMPTS_PER_LAYOUT);
    sample_with(hand, seat, rng, n, budget, usize::MAX, |deal| {
        within_ranges(deal, seat, inferences)
    })
}

/// Deal up to `n` layouts, accepting each by *replaying the rule* on top of the
/// [`Inferences`] ranges (gated by
/// [`rule_accept`][field@crate::bidding::inference::ReadingProfile::rule_accept]).
///
/// A hand is kept iff it (a) falls within `inferences` — the old range reading,
/// which covers every call — *and* (b) at every **authored** node a non-actor
/// player bid ([`Bidder::authored_at`]), `policy` re-run on the candidate ranks
/// the made call within a margin of its best legal call.  Replay only tightens
/// where a rule answers; a bid the keyless floor handled (a competitive
/// raise/rebid with no authored node) is left to the range reading alone.  `vul`
/// is relative to `seat` (the actor): partner shares it, the opponents see it
/// side-swapped.
///
/// Short-result semantics match [`sample_layouts`], but with a far larger draw
/// budget: replay is tight, and looking harder is cheap next to the double-dummy
/// solve each accepted layout pays.
#[must_use]
// Each argument is a distinct fact of the decision, as in [`ev_all`].
#[allow(clippy::too_many_arguments)]
pub fn sample_layouts_replay(
    hand: Hand,
    seat: Seat,
    policy: &dyn Bidder,
    vul: RelativeVulnerability,
    auction: &[Call],
    inferences: &Inferences,
    rng: &mut impl Rng,
    n: usize,
) -> Vec<FullDeal> {
    sample_layouts_replay_with_stats(hand, seat, policy, vul, auction, inferences, rng, n).0
}

/// [`sample_layouts_replay`] with its [`SampleStats`]: the same layouts for
/// the same `rng`, plus how many draws they took
#[must_use]
// Each argument is a distinct fact of the decision, as in [`ev_all`].
#[allow(clippy::too_many_arguments)]
pub fn sample_layouts_replay_with_stats(
    hand: Hand,
    seat: Seat,
    policy: &dyn Bidder,
    vul: RelativeVulnerability,
    auction: &[Call],
    inferences: &Inferences,
    rng: &mut impl Rng,
    n: usize,
) -> (Vec<FullDeal>, SampleStats) {
    sample_with(
        hand,
        seat,
        rng,
        n,
        REPLAY_DRAW_CAP,
        REPLAY_DRY_LIMIT,
        |deal| {
            within_ranges(deal, seat, inferences) && rules_accept(deal, seat, policy, vul, auction)
        },
    )
}

/// Rejection-sample up to `n` layouts whose other three hands pass `accept`,
/// drawing at most `budget` random deals and giving up early after `dry_limit`
/// consecutive rejects (pass `usize::MAX` to disable the early-out).  The
/// stats count the draws; there is no fallback tier here.
///
/// The actor's thirteen cards are pinned, so each draw deals only the other
/// thirty-nine.
// ponytail: the `build_partial` expect cannot fire — one hand placed in an
// otherwise empty builder is always a valid partial deal.
fn sample_with(
    hand: Hand,
    seat: Seat,
    rng: &mut impl Rng,
    n: usize,
    budget: usize,
    dry_limit: usize,
    accept: impl Fn(&FullDeal) -> bool,
) -> (Vec<FullDeal>, SampleStats) {
    let mut out = Vec::with_capacity(n);
    let mut stats = SampleStats {
        requested: n,
        ..SampleStats::default()
    };
    if n == 0 {
        return (out, stats);
    }

    let mut builder = Builder::new();
    builder[seat] = hand;
    let partial = builder
        .build_partial()
        .expect("one thirteen-card hand is a valid partial deal");

    let mut dry = 0usize;
    for deal in fill_deals(rng, partial).take(budget) {
        stats.draws += 1;
        if accept(&deal) {
            out.push(deal);
            if out.len() == n {
                break;
            }
            dry = 0;
        } else {
            dry += 1;
            if dry >= dry_limit {
                break;
            }
        }
    }
    stats.accepted = out.len();
    (out, stats)
}

/// Whether LHO, partner, and RHO in `deal` each fall within their shown ranges
///
/// The actor's own hand was pinned, so it is consistent by construction and is
/// not re-checked.
fn within_ranges(deal: &FullDeal, seat: Seat, inferences: &Inferences) -> bool {
    [
        (seat.lho(), Relative::Lho),
        (seat.partner(), Relative::Partner),
        (seat.rho(), Relative::Rho),
    ]
    .into_iter()
    .all(|(other, who)| inferences.admits(who, deal[other]))
}

/// Whether LHO, partner, and RHO in `deal` each rank their actual calls within
/// [`MARGIN`] of their best legal call under `policy`, at authored nodes only
/// (the relaxed rule-replay accept test; see [`made_plausibly`] and
/// [`sample_layouts_replay`]).
fn rules_accept(
    deal: &FullDeal,
    seat: Seat,
    policy: &dyn Bidder,
    vul: RelativeVulnerability,
    auction: &[Call],
) -> bool {
    let len = auction.len();
    let theirs = swap_sides(vul);
    [
        (seat.lho(), Relative::Lho, theirs),
        (seat.partner(), Relative::Partner, vul),
        (seat.rho(), Relative::Rho, theirs),
    ]
    .into_iter()
    .all(|(other, who, pvul)| {
        let hand = deal[other];
        // This player's own call indices, deepest first — the tightest node
        // rejects fastest, short-circuiting the rest.
        (0..len)
            .rev()
            .filter(|&i| relative_of(len, i) == who)
            .all(|i| made_plausibly(hand, policy, pvul, &auction[..i], auction[i]))
    })
}

/// Whether `policy`, classifying `hand` at `prefix`, ranks the `made` call
/// within [`MARGIN`] of its best legal call.  A call no rule authors (nothing
/// to replay) abstains so the range reader handles it, an off-book node has no
/// opinion, and a [tombstoned][Bidder::tombstoned_at] call is one our own
/// policy forbids — a foreign engine may still make it, and we hold no reading
/// for it; all three accept.  A **pass** replays like any call — the
/// negative inference the interval ranges cannot express: a candidate whose
/// best alternative beats the pass is rejected (hard where the pass gate is
/// `-∞`, e.g. a 12-count at the opening node; and, at [`MARGIN`] zero, wherever
/// any alternative such as a preempt outranks the pass).  A candidate the node
/// rejects wholesale accepts (`-∞ ≥ -∞ − MARGIN`) — the floor-pass worlds
/// stay in.
fn made_plausibly(
    hand: Hand,
    policy: &dyn Bidder,
    vul: RelativeVulnerability,
    prefix: &[Call],
    made: Call,
) -> bool {
    // A tombstoned call is one our policy masks to `-∞`: no candidate hand can
    // rank it, so enforcing the reading would reject every world and burn the
    // sampler dry.  Zero information — abstain, exactly as at an off-book node.
    if policy.tombstoned_at(vul, prefix, made) {
        return true;
    }
    if !policy.authored_at(vul, prefix) {
        return true;
    }
    let Some(logits) = policy.classify(hand, vul, prefix) else {
        return true;
    };
    // Best over *legal* calls only — a fallback book may offer a call now illegal
    // at this node, which must not inflate the argmax the made call is judged
    // against (the made call is legal by construction).
    let mut played = Auction::new();
    played
        .try_extend(prefix.iter().copied())
        .expect("a prior table auction is legal");
    let best = logits
        .0
        .iter()
        .filter(|(call, _)| played.can_push(*call).is_ok())
        .fold(f32::NEG_INFINITY, |best, (_, &logit)| best.max(logit));
    *logits.0.get(made) >= best - MARGIN
}

/// One of the two hands a mid-play sampler deals: who holds it and what the
/// play has shown of it
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HiddenHand {
    /// The holder, relative to the seat whose reading is applied
    pub who: Relative,
    /// The cards it has played
    pub played: Hand,
    /// The cards it can still hold: a hand that showed out of a suit holds
    /// none of it, and everyone saw that
    pub may: Hand,
}

/// Deal exactly `n` mid-play worlds consistent with one seat's view
///
/// A Monte-Carlo card player ([`MonteCarlo`][crate::single_dummy::MonteCarlo])
/// asks, at each of its turns: how might the cards it *cannot* see lie?
/// `pool` is those cards, the unplayed cards of the two hidden hands: both
/// defenders for declarer, declarer and partner for a defender.  Each world
/// splits `pool` between `first` and `second` at their remaining hand sizes
/// (thirteen minus what each has played), subject to two layers of
/// constraint:
///
/// - **Hard** — each hand's [`may`][HiddenHand::may].  Satisfied
///   *constructively*: cards only one hand may hold are forced there and the
///   rest split at random, so every world respects the masks — a violating
///   world would be an impossible layout (and a revoke waiting to happen at
///   the solver's door).
/// - **Soft** — the shown ranges of `inferences`, read from the **sampling
///   seat's** perspective and applied to each hand's reconstructed
///   *original* thirteen (remnant ∪ played).  Rejection-sampled; when the
///   reading is too tight to fill within the attempt budget, the remainder
///   is topped up hard-only (a weak signal, not an error — the player must
///   price its candidates over *some* population, and the lead scorer tops
///   up the same way), so this function always returns exactly `n` worlds.
///
/// Each world is `(first's remnant, second's remnant)`.
///
/// # Panics
///
/// Panics if the inputs do not reconstruct two thirteen-card hands
/// (`pool.len() + first.played.len() + second.played.len() == 26` with
/// `pool` disjoint from both), or if the masks make the true layout
/// impossible (a pool card neither hand may hold, or more forced cards than
/// a remnant has room for) — the caller tracks the play, so either is a
/// bookkeeping bug.
#[must_use]
pub fn sample_hidden_remnants(
    pool: Hand,
    first: HiddenHand,
    second: HiddenHand,
    inferences: &Inferences,
    rng: &mut impl Rng,
    n: usize,
) -> Vec<(Hand, Hand)> {
    sample_hidden_remnants_with_stats(pool, first, second, inferences, rng, n).0
}

/// [`sample_hidden_remnants`] with its [`SampleStats`]: the same worlds for
/// the same `rng`, plus how many satisfied the soft auction reading and how
/// many were topped up hard-only ([`fallback`][SampleStats::fallback])
///
/// # Panics
///
/// As [`sample_hidden_remnants`].
#[must_use]
pub fn sample_hidden_remnants_with_stats(
    pool: Hand,
    first: HiddenHand,
    second: HiddenHand,
    inferences: &Inferences,
    rng: &mut impl Rng,
    n: usize,
) -> (Vec<(Hand, Hand)>, SampleStats) {
    assert!(
        pool & (first.played | second.played) == Hand::EMPTY
            && pool.len() + first.played.len() + second.played.len() == 26,
        "pool and played cards must reconstruct two thirteen-card hands"
    );
    // Cards only one hand may hold are forced; the rest split at random.
    let first_forced = pool - second.may;
    let second_forced = pool - first.may;
    let first_len = 13 - first.played.len();
    assert!(
        first_forced & second_forced == Hand::EMPTY
            && first_forced.len() <= first_len
            && second_forced.len() <= pool.len() - first_len,
        "hard masks must admit the true layout"
    );
    let mut free: Vec<Card> = (pool - first_forced - second_forced).into_iter().collect();
    let first_free = first_len - first_forced.len();
    let mut split = move |rng: &mut _| {
        let (drawn, _) = free.partial_shuffle(rng, first_free);
        let dealt = first_forced | drawn.iter().copied().collect();
        (dealt, pool - dealt)
    };

    let mut out = Vec::with_capacity(n);
    let mut stats = SampleStats {
        requested: n,
        ..SampleStats::default()
    };
    for _ in 0..n.saturating_mul(HIDDEN_ATTEMPTS_PER_WORLD) {
        if out.len() == n {
            break;
        }
        stats.draws += 1;
        let (one, other) = split(rng);
        if inferences.admits(first.who, one | first.played)
            && inferences.admits(second.who, other | second.played)
        {
            out.push((one, other));
        }
    }
    stats.accepted = out.len();
    // Tight or jointly-infeasible reading: top up hard-only.
    while out.len() < n {
        out.push(split(rng));
    }
    stats.fallback = n - stats.accepted;
    stats.fallback_draws = stats.fallback;
    (out, stats)
}

/// Vulnerability seen from the opposing side: swap the WE and THEY bits.
fn swap_sides(vul: RelativeVulnerability) -> RelativeVulnerability {
    let mut out = RelativeVulnerability::NONE;
    out.set(
        RelativeVulnerability::WE,
        vul.contains(RelativeVulnerability::THEY),
    );
    out.set(
        RelativeVulnerability::THEY,
        vul.contains(RelativeVulnerability::WE),
    );
    out
}

#[cfg(test)]
mod tests;
