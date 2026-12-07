//! Probe-local accept tests for the replay-conditioning comparison of
//! `docs/ai-bidder/logit-calibration.md` §4e: the library sampler's accept
//! test with its margin exposed (`strict` is margin 0, `relaxed` is
//! [`RELAXED_MARGIN`]), and exact reproduction by the full bidder (`full`).
//!
//! Nothing here is on a bidding path.  The library call
//! ([`sample_layouts_replay`][pons::bidding::sampler::sample_layouts_replay])
//! has run at margin 0 since 2026-12-07, so it is `strict`'s twin:
//! `probe-seam-lookahead` asserts that [`Replay::margin`] at 0 under
//! [`within_ranges`] deals the library's worlds.  `relaxed` is drawn here.

use contract_bridge::auction::{Auction, Call};
use contract_bridge::deck::fill_deals;
use contract_bridge::{AbsoluteVulnerability, Builder, FullDeal, Hand, Seat};
use pons::bidding::context::relative;
use pons::bidding::inference::{Inferences, Relative};
use pons::bidding::table::select_legal_call;
use pons::bidding::{Bidder, Partnership};
use rand::Rng;

/// `sampler.rs`'s private `REPLAY_DRAW_CAP`: every arm draws at this budget
pub const REPLAY_DRAW_CAP: usize = 50_000_000;
/// `sampler.rs`'s private `REPLAY_DRY_LIMIT`
pub const REPLAY_DRY_LIMIT: usize = 1 << 20;
/// `sampler.rs`'s `MARGIN` until 2026-12-07, in nats: the `relaxed` arm
pub const RELAXED_MARGIN: f32 = 3.0;

/// One non-actor call of the auction, as the bidder met it
struct Step {
    who: Seat,
    vul: contract_bridge::auction::RelativeVulnerability,
    prefix: Auction,
    made: Call,
    /// The shipped sampler holds no reading here: the call is tombstoned or
    /// the node is unauthored (hand-independent)
    abstains: bool,
}

/// The non-actor calls of one auction, ready to replay on candidate layouts
pub struct Replay<'a> {
    policy: &'a Partnership,
    /// Authored calls before the ones the shipped sampler abstains at, deepest
    /// first within each
    steps: Vec<Step>,
}

impl<'a> Replay<'a> {
    /// `auction` is the table auction up to `actor`'s turn; `policy` bids all
    /// four seats (self-play)
    pub fn new(
        policy: &'a Partnership,
        actor: Seat,
        vul: AbsoluteVulnerability,
        auction: &[Call],
    ) -> Self {
        let len = auction.len();
        let mut steps: Vec<Step> = (0..len)
            .rev()
            .filter_map(|i| {
                // The parity of `inference::relative_of`.
                let who = match (len - i) % 4 {
                    0 => return None,
                    1 => actor.rho(),
                    2 => actor.partner(),
                    _ => actor.lho(),
                };
                let pvul = relative(vul, who);
                let mut prefix = Auction::new();
                prefix
                    .try_extend(auction[..i].iter().copied())
                    .expect("a prior table auction is legal");
                Some(Step {
                    who,
                    vul: pvul,
                    abstains: policy.tombstoned_at(pvul, &prefix, auction[i])
                        || !policy.authored_at(pvul, &prefix),
                    prefix,
                    made: auction[i],
                })
            })
            .collect();
        // Authored calls first: a book node classifies far faster than the
        // floor and rejects most draws.  The accepted set does not depend on
        // the order.
        steps.sort_by_key(|step| step.abstains);
        Self { policy, steps }
    }

    /// `(index in the auction, whether the shipped sampler abstains)` per
    /// non-actor call, deepest first
    pub fn abstentions(&self) -> impl Iterator<Item = (usize, bool)> + '_ {
        self.steps
            .iter()
            .map(|step| (step.prefix.len(), step.abstains))
    }

    /// `sampler.rs`'s `rules_accept` with its margin exposed: every authored
    /// call ranks within `margin` nats of that seat's best legal logit, the
    /// same abstentions.  `0.0` is the `strict` arm (a legal argmax, ties in).
    pub fn margin(&self, deal: &FullDeal, margin: f32) -> bool {
        self.steps.iter().all(|step| {
            if step.abstains {
                return true;
            }
            let Some(logits) = self.policy.classify(deal[step.who], step.vul, &step.prefix) else {
                return true;
            };
            let best = logits
                .0
                .iter()
                .filter(|(call, _)| step.prefix.can_push(*call).is_ok())
                .fold(f32::NEG_INFINITY, |best, (_, &logit)| best.max(logit));
            *logits.0.get(step.made) >= best - margin
        })
    }

    /// The `full` arm: every non-actor call is the call the bidder makes on
    /// that hand, authored or not.  The bidder is deterministic, so this is
    /// exact conditioning on the auction under self-play.
    pub fn full(&self, deal: &FullDeal) -> bool {
        self.steps.iter().all(|step| {
            let logits = self.policy.classify(deal[step.who], step.vul, &step.prefix);
            select_legal_call(logits, &step.prefix) == step.made
        })
    }

    /// Where [`full`][Self::full] rejects `deal`: `(index in the auction, the
    /// call the bidder makes there instead)` for every non-actor call it does
    /// not reproduce
    pub fn misses(&self, deal: &FullDeal) -> Vec<(usize, Call)> {
        self.steps
            .iter()
            .filter_map(|step| {
                let logits = self.policy.classify(deal[step.who], step.vul, &step.prefix);
                let call = select_legal_call(logits, &step.prefix);
                (call != step.made).then_some((step.prefix.len(), call))
            })
            .collect()
    }
}

/// `sampler.rs`'s `within_ranges`: LHO, partner and RHO inside their readings
pub fn within_ranges(deal: &FullDeal, actor: Seat, inferences: &Inferences) -> bool {
    [
        (actor.lho(), Relative::Lho),
        (actor.partner(), Relative::Partner),
        (actor.rho(), Relative::Rho),
    ]
    .into_iter()
    .all(|(other, who)| inferences.admits(who, deal[other]))
}

/// `sampler.rs`'s `sample_with` at the replay budgets: up to `n` layouts
/// around the pinned `hand` that pass `accept`, and the draws they took
pub fn draw(
    hand: Hand,
    actor: Seat,
    rng: &mut impl Rng,
    n: usize,
    accept: impl Fn(&FullDeal) -> bool,
) -> (Vec<FullDeal>, usize) {
    let mut out = Vec::with_capacity(n);
    if n == 0 {
        return (out, 0);
    }
    let mut builder = Builder::new();
    builder[actor] = hand;
    let partial = builder
        .build_partial()
        .expect("one thirteen-card hand is a valid partial deal");
    let (mut draws, mut dry) = (0usize, 0usize);
    for deal in fill_deals(rng, partial).take(REPLAY_DRAW_CAP) {
        draws += 1;
        if accept(&deal) {
            out.push(deal);
            if out.len() == n {
                break;
            }
            dry = 0;
        } else {
            dry += 1;
            if dry >= REPLAY_DRY_LIMIT {
                break;
            }
        }
    }
    (out, draws)
}
