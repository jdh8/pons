//! The instinct bidder: a keyless floor for off-book auctions
//!
//! Competitive auctions cannot be enumerated — interference multiplies
//! sequences combinatorially, and a book that stops mid-auction leaves the
//! driver to pass by default.  The worst of those defaults is passing
//! partner's takeout double on a worthless hand, turning a routine advance
//! into a doubled partscore for the opponents.
//!
//! [`instinct()`] is the floor under the book: one context-driven [`Rules`]
//! ladder that answers *every* auction with a sane natural action.  Attach it
//! as a root [`Always`][super::fallback::Always] fallback — as
//! [`american()`][crate::bidding::american::american] does for its
//! competitive and defensive books — and the system never falls off the book.
//! By [`Trie::resolve`][super::Trie::resolve] precedence the root is reached
//! last, so instinct can never override an authored rule, only catch what
//! falls past all of them.
//!
//! # Everything is natural
//!
//! Instinct fires precisely where the book has no agreement, so partner's
//! continuation is usually off-book too — decoded by *partner's* instinct.
//! The two halves stay coherent because every instinct call is natural:
//! bids show the bid suit, raises show support, doubles are takeout.  No
//! conventional calls (in particular no strength-showing cue-bids) belong
//! here until both sides of the convention are authored.
//!
//! # Advancing partner's double
//!
//! Partner's live takeout double — the auction ends `… (bid) X -` with
//! their suit bid at the three level or below doubled by partner — calls for an
//! advance, but a takeout double is *not 100% forcing*.  Pass means *play the
//! top bid*: with length behind their doubled suit the better action is to
//! **defend** (pass plays their doubled contract), so the floor passes; only a
//! hand that cannot beat their contract advances — a penalty pass on a trump
//! stack, a major-suit game jump or 3NT with values, the longest unbid suit at
//! the cheapest level, and a notrump escape so *some* action is always
//! available.  A four-level new suit is a *free bid* (you could defend instead),
//! so it shows values.  The interpretation of the double is deliberately
//! mechanical: a classifier may know its system, and instinct's system is plain
//! standard.  (The defend-or-advance reading is the "settle floor", default on;
//! [`settle_floor`][crate::bidding::instinct::InstinctProfile::settle_floor]
//! `false` recovers the old always-advance behavior.)
//!
//! # Observability
//!
//! Instinct activations are visible in the
//! [`Provenance`][super::trie::Provenance] returned by
//! [`Trie::resolve`][super::Trie::resolve]: `depth == 0` with
//! `fallback == Some(_)` is the floor firing.  In simulation, count these —
//! the most-hit auctions are the next nodes worth authoring properly.

use super::Rules;
use super::agreements::Agreements;
use super::array::Logits;
use super::constraint::{
    Cons, Constraint, balanced, described, hcp, len, min_level_is, partner_shown_len,
    partner_suit_is, point_count_on, points, pred, short_in_their_suits, stopper_in_their_suits,
    support, support_point_count_in_on, support_point_count_on, takeout_double_shape_ok, they_bid,
    top_honors,
};
use super::context::{Context, DecisionProfile};
use super::evaluator::Gaussian;
use super::inference::{Inferences, ReadingProfile, Relative, relative_of};
use super::rules::{Alert, FaceId};
use contract_bridge::auction::{Call, RelativeVulnerability};
use contract_bridge::eval::hcp as holding_hcp;
use contract_bridge::{Bid, Contract, Hand, Penalty, Rank, Strain, Suit};
use std::sync::atomic::{self, AtomicU64};

/// The per-call alert for responder's gambling 3NT over a double of our 1NT: a
/// long minor run, *not* a natural balanced 3NT.  Marks the call artificial so
/// the inference reader suppresses the natural notrump reading — without it the
/// sampler would deal responder balanced and mis-score the gamble.
const GAMBLING_3NT: Alert = Alert("1ntx:gambling-3nt");

/// What responder's `2NT` shows in the doubled-1NT runout (A/B knob)
///
/// This governs only the weak, no-five-card-suit responder's both-minor action;
/// a hand with a five-card suit always escapes naturally, in every mode.
#[doc(hidden)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Unusual2nt {
    /// `2NT` = both minors, four-four (the scramble); opener picks the better
    /// minor.  The historic behavior, now an opt-in.
    FourFour,
    /// `FourFour` plus a five-five-minors hand bids `2NT` too (above the natural
    /// escape) so opener picks the better fit rather than guess a minor.  A/B'd a
    /// *loss* vs the default, so opt-in only.
    FiveFiveAdd,
    /// No `2NT` relay: a four-four bust bids its longer minor directly at the two
    /// level — one double-exposure instead of the relay's two.  The default: A/B'd
    /// a win over the relay (the extra exposure and higher landing level cost more
    /// than the better minor the relay finds).
    #[default]
    Direct,
}

/// What a *latched* later double means after our natural penalty double of their
/// 1NT — the `(1NT) X (2Y) X` second double (A/B knob, see
/// [`latch_style`][InstinctProfile::latch_style])
///
/// The mirror of [`DoubleStyle`][super::american::DoubleStyle] on the defensive
/// side: the same penalty-vs-optional question the we-open `1NT (2X) X` faced.
#[doc(hidden)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LatchStyle {
    /// Pure penalty: the latched double needs a trump stack (4+ with two top
    /// honors) and partner *sits*.  The default — the human "once penalty, always
    /// penalty" rule.
    #[default]
    Penalty,
    /// Cooperative / optional: the latched double shows only 2-3 cards in their
    /// suit with values, and partner *cooperates* (sit on a fit, run when short)
    /// via the general advance-a-double machinery instead of being forced to sit.
    Optional,
}

/// What the settle floor's four-card pass of partner's takeout double asks
/// when their doubled bid is at the one level (A/B knob, see
/// [`one_level_defend_pass`][InstinctProfile::one_level_defend_pass])
///
/// A trump stack (four or more cards with two of the top three honors) sits
/// under every variant, and a doubled bid above the one level is untouched.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum OneLevelDefendPass {
    /// Four or more cards in their suit, any quality.  The default.
    #[default]
    Length,
    /// Two of the top five honors in their suit, or a fifth card.
    Quality,
    /// Nothing short of the trump stack sits.
    Stack,
    /// Four or more cards, and no four-card major they have not bid.
    Major,
    /// Four or more cards, and no four-card major they have not bid that
    /// holds more HCP than their suit does.
    BetterMajor,
    /// Four or more cards, and no sure eight-card fit: no five-card suit
    /// they have not bid, the double promising three cards in each (jdh8's
    /// rule: bid the sure fit at an acceptable level, not the penalty).
    Fit,
}

/// The classify-time instinct knobs, snapshotted into a
/// [`DecisionProfile`] when a partnership is built
///
/// One field per agreement the floor reads *during* classification.  Build-time
/// cells (`COMPETITIVE_REBID`, `REOPENING_NOTRUMP`, `DOUBLER_XX_RUNOUT`) are
/// deliberately absent — each is read inside [`instinct`]'s table builder, so
/// it is baked into the rules that come back.  One exception reads a build-time
/// cell at classify time: with [`xx_runout_rails`][InstinctProfile::xx_runout_rails] on,
/// the doubler arm of [`forced`] (`xx_runout_rail_now`) reads
/// `DOUBLER_XX_RUNOUT` off the partnership serving the decision
/// (`own_system().agreements()`), the same [`Agreements`] the ladder it
/// delegates to was built from, so it stays partnership-scoped without joining
/// this struct (a public-API change).  Knobs the reading
/// layer already snapshots ([`ReadingProfile`]:
/// `penalty_latch`, `rubens_advances`, `floor_rkcb`, `rkcb_variant`) are not
/// duplicated here.
///
/// Membership is decided by *where the value is read*, not by what it
/// configures: `rein_advance_raise` shapes the table at one site and is read
/// again inside a `pred` closure at another, which puts it here.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InstinctProfile {
    /// Consult the auction interpretation for known fits
    ///
    /// **Default on.**  Off, the floor ignores partner's shown shape and falls
    /// back to the shape-blind `3NT` / six-card-major game selection — the off
    /// arm of the `inference-floor` measurement, kept for A/B only.
    pub inference_aware: bool,
    /// A weak responder runs from our doubled `1NT`
    ///
    /// **Default on.**  When our `1NT` is doubled a weak responder escapes to
    /// its longest five-plus-card suit instead of sitting for the penalty, and
    /// opener passes that escape.  Off, the auction falls back to the natural
    /// floor — Pass.  The A/B is the `ab-one-nt-runout` example.
    pub one_nt_runout: bool,
    /// HCP floor at which responder redoubles a doubled `1NT` to play
    ///
    /// **Default 7.**  `XX` shows values and suggests defending `1NT`
    /// redoubled.  It is keyed on raw HCP — defensive strength — not the
    /// shape-upgraded point count, because a shapely weak hand should run
    /// rather than sit.  Responder considers running at all only below
    /// `RUNOUT_MAX_HCP` (8); with more, `1NT` doubled rates to make opposite a
    /// 15–17 opener.  Swept by `ab-one-nt-runout --xx-min`.
    pub runout_xx_min: u8,
    /// The runout is universal, not just responder's direct seat
    ///
    /// **Default on.**  Opener too escapes its own five-plus-card suit, and
    /// SOS-redoubles (the balancing redouble) when it has none, in the seat
    /// where the double comes back to it with a weak partner.  Off restricts
    /// the runout to the weak responder's direct seat.
    pub one_nt_runout_universal: bool,
    /// What responder's `2NT` shows in the doubled-`1NT` runout
    ///
    /// Governs only the weak, no-five-card-suit responder's both-minor action:
    /// a hand with a five-card suit escapes naturally in every mode.
    /// **Default [`Unusual2nt::Direct`]** — no relay, a four-four bust bids its
    /// longer minor at the two level.  It A/B'd a win over the
    /// [`FourFour`][Unusual2nt::FourFour] relay: the relay's second
    /// double-exposure and higher landing level cost more than the better minor
    /// it finds.
    pub unusual_2nt: Unusual2nt,
    /// Double the opponents' escape from our doubled `1NT` on a trump stack
    ///
    /// We hold a stack in the suit they ran to, so the escape is punished
    /// instead of played undisturbed, and opener leaves the double in.
    ///
    /// **Default off** since 2026-10-18.  With it on, opener also sits for the
    /// floor's *takeout* double of an unredoubled escape, since the stack
    /// double itself almost never fires.  Measured against BBA at all four
    /// cells (`scripts/ab-escape-double-4cell.sh`, 2 400 000 boards each),
    /// on − off plain DD read a loss in every cell (−0.0003..−0.0007 IMPs per
    /// board), PD a win (+0.0008..+0.0011).
    pub penalize_escape_stack: bool,
    /// Double their escape from our `1NT` XX on values
    ///
    /// Once responder's business redouble has shown the values, the double of
    /// their escape is made on strength rather than on a trump stack, and
    /// opener leaves it in.
    ///
    /// **Default off** since 2026-10-18.  Measured against BBA at all four
    /// cells with [`penalize_escape_stack`][Self::penalize_escape_stack] off
    /// (`scripts/ab-escape-values-lane.sh`, 2 400 000 boards each), on − off
    /// plain DD read a loss in every cell (−0.0005..−0.0006 IMPs per board), PD
    /// a wash: opener sat for the double against our 3NT.
    pub penalize_escape_values: bool,
    /// Encircle the opponents' escape from our `1NT (2NT) X`
    ///
    /// The Unusual-vs-Unusual penalty chase — "all our doubles are penalty from
    /// the first `X` on", and a pass conveys inability to punish *this*
    /// contract.  The responder `X` itself lives in the american book
    /// (`agreements.competition.uvu`); this adds only the follow-up chase, so
    /// it is dormant unless that convention is armed.  **Default on.**
    pub uvu_encircle: bool,
    /// The "settle" view of Pass — partner's takeout double is not 100% forcing
    ///
    /// **Default on**, an A/B win on `ab-settle-floor`'s perfect-defense
    /// measure: **+0.26 IMPs/board vul none, +0.37 vul both**.  Pass means
    /// *play the top bid*, so a hand with length behind their doubled suit
    /// defends instead of advancing, and a four-level advance becomes a *free
    /// bid* that shows values.  Off recovers the old always-advance floor.
    pub settle_floor: bool,
    /// What a *latched* later double means after our penalty double of their `1NT`
    ///
    /// The second double of `(1NT) X (2Y) X`.  **[`LatchStyle::Penalty`] by
    /// default** — a trump stack (four-plus with two top honors) and partner
    /// sits, the human "once penalty, always penalty" rule — against
    /// [`LatchStyle::Optional`], which shows only 2-3 cards in their suit with
    /// values and lets partner cooperate through the general advance-a-double
    /// machinery.  The defensive mirror of
    /// [`DoubleStyle`][super::american::DoubleStyle].
    pub latch_style: LatchStyle,
    /// A weak advancer runs from their redoubled penalty double
    ///
    /// **Default on.**  After our natural penalty double of their `1NT`, their
    /// business redouble (`(1NT) X (XX)`) marks their side with the values —
    /// BBA and our own system both read it as "we make `1NT` redoubled" — so a
    /// broke advancer escapes to its long suit rather than sit for the doom.
    /// The defensive mirror of the responder runout
    /// ([`one_nt_runout`][Self::one_nt_runout]).
    ///
    /// **Inert under the shipped net floor unless
    /// [`xx_runout_rails`][Self::xx_runout_rails] is on.**  The rule lives in
    /// the deterministic ladder, and `(1NT) X (XX)` is not a [`forced`] rail,
    /// so the v6 net answers there and this knob moves nothing; it was
    /// measured and shipped (June 2026, `782a4aaf`) when the ladder was the
    /// floor.  It still gates the rule for the instinct-floored
    /// [`american_instinct`][super::american::american_instinct] and for the
    /// rail.
    pub advancer_xx_runout: bool,
    /// Hand the redoubled-penalty-double nodes to the deterministic ladder
    ///
    /// **Default off.**  On, [`forced`] also answers `true` at the advancer's
    /// node `(1NT) X (XX)` and at the doubler's node `(1NT) X (XX) - -`, so the
    /// neural shell delegates both to the ladder, whose runouts
    /// ([`advancer_xx_runout`][Self::advancer_xx_runout] and
    /// [`InstinctKnobs::doubler_xx_runout`][super::agreements::InstinctKnobs::doubler_xx_runout])
    /// were measured and shipped default-on in June 2026 but are inert under
    /// the net floor, which owns every seat after our natural penalty `X` of
    /// their `1NT`.  Each arm of the rail is on only while its runout is: the
    /// advancer arm reads the pinned `advancer_xx_runout`, the doubler arm
    /// the build-time `doubler_xx_runout` off the partnership serving the
    /// decision (the same [`Agreements`] the ladder was built from), so
    /// turning a runout off never leaves the rail handing its node to a
    /// ladder without it.  The rail stays auction-determined: it hands the
    /// ladder the *whole* decision there, and the ladder's answer is a
    /// five-plus-card runout on a weak advancer (under 8 HCP) or any doubler,
    /// and `Pass` (defend `1NTxx`) on everything else.
    ///
    /// Evidence (natural census, 393k accepted boards per cell), and what this
    /// build covers of it.  At `(1NT) X (XX) - -` the doubler sits in `1NTxx`
    /// on 56 (none) / 65 (both) boards per cell, 17 / 22 of them holding a
    /// five-plus suit; the −7.0 / −8.3 IMPs per board on those boards is a
    /// *non-causal* comparison against the other table's result, not the
    /// value of running.  At `(1NT) X (XX)` the net passes a weak advancer
    /// holding a five-card suit on ~7 boards per cell.  The rail covers the
    /// doubler arm and that five-card advancer piece — about 40% of the
    /// boards the verdict priced.  The "+4.2 to +6.6 IMPs per changed board"
    /// counterfactual for running from `(XX)` on 0–4 HCP belongs to the
    /// **four-card** runouts this ladder does not make (a 4-4 or 4-3-3-3
    /// bust sits here), so it is not this build's expected gain.  The
    /// four-card piece is the book alternative
    /// [`DefenseKnobs::xx_dont_runout`][super::agreements::DefenseKnobs::xx_dont_runout]
    /// (owner decision 2026-10-20; default on since 2026-10-21, so this rail is
    /// inert at those nodes in the default system).  **With both on, the book
    /// wins:** its nodes at `(1NT) X (XX)` and `(1NT) X (XX) - -` have finite
    /// mass and shadow the floor, so this rail never fires there.
    ///
    /// A/B owed: `scripts/ab-xx-runout-rails.sh` (arms off / rails / dont).
    pub xx_runout_rails: bool,
    /// Hand the doubled-`1NT` runout nodes to the deterministic ladder
    ///
    /// **Default off.**  The responder runout
    /// ([`one_nt_runout`][Self::one_nt_runout]: the five-plus-card escape, the
    /// business redouble from [`runout_xx_min`][Self::runout_xx_min] HCP,
    /// opener's pass of the escape, and the universal layer's balancing
    /// escape and SOS redouble) lives in the ladder, and under the shipped net
    /// floor none of its nodes is a [`forced`] rail except opener's turn over
    /// a `2♦`/`2♥` escape (the transfer rail).  So the net answers
    /// `1NT (X) ?`, and it sits: on a self-play census it redoubles 1 of 55
    /// balanced 7-9 counts.  On, [`forced`] also answers `true` at responder's
    /// first turn over the double, at opener's next turn over responder's
    /// suit escape or `2NT`, and (while
    /// [`one_nt_runout_universal`][Self::one_nt_runout_universal] is on) at
    /// opener's balancing turn `1NT (X) - -`, responder's answer to the SOS
    /// redouble and opener's turn over that answer.  The rail hands the
    /// ladder the *whole* decision at each node, so it is off whenever
    /// `one_nt_runout` is.  A book node at any of these auctions has finite
    /// mass and shadows the floor, rail included.
    ///
    /// The same exact-auction delegation as
    /// [`xx_runout_rails`][Self::xx_runout_rails], on our side of the table.
    /// **Default on** since 2026-12-10 (jdh8).  Vs BBA
    /// (`scripts/ab-one-nt-runout-rails.sh`) a plain win and a PD loss in
    /// all four cells; vs BEN (`scripts/ab-ben-one-nt-runout-rails.sh`) a
    /// plain win in all four with PD a win or non-inferior, which broke the
    /// tie.
    pub one_nt_runout_rails: bool,
    /// HCP floor at which a strong-`1NT` responder forces game off the floor
    ///
    /// **Default 9**, an A/B win: plain **+0.0048 IMPs/board** vs BBA, PD wash.
    /// The authored direct-`3NT` game force is already 9, but a 9-count
    /// *five-card-major* hand cannot bid it (it must transfer) and matches no
    /// authored game-forcing transfer rebid, so it lands on the floor; 9 here
    /// closes that post-transfer seam symmetrically.
    ///
    /// Undisturbed auctions only.  Forcing a thin 9 over a suit overcall
    /// measured a DD loss — the enemy lead and shape beat the thin `3NT` — and
    /// over a double the business `XX` governs
    /// ([`suppress_nt_gf_over_double`][Self::suppress_nt_gf_over_double]).
    pub nt_responder_game_floor: u8,
    /// Suppress that game force at responder's first turn over a double of `1NT`
    ///
    /// **Default on.**  The business redouble is unlimited, so over the double
    /// we defend `1NT` redoubled (or escape a long suit) rather than pull to
    /// `3NT`.  Isolated A/B win of **+5.6 IMPs per fired board on both plain DD
    /// and perfect defense**, on a rare trigger (~0.03%).
    pub suppress_nt_gf_over_double: bool,
    /// Opener corrects a choice-of-games `3NT` to `4M` on a known eight-card fit
    ///
    /// **Default on**, and gated twice: *undisturbed*, and holding a ruffing
    /// doubleton.  The 5-3 ruffing edge is single-dummy lore that double dummy
    /// shares only when the trump-short hand can ruff — a flat 4-3-3-3 has no
    /// ruff, and `3NT` keeps its ninth trick against `4M`'s tenth — while a
    /// contested pull walks into a penalty double.  Ungated the correction lost
    /// **−0.037 IMPs/board**; gated on both conditions it wins **+0.0062 plain
    /// / +0.0068 PD** (CI ±0.0005, two seeds).
    pub correct_3nt_to_major: bool,
    /// Responder's `3NT` over a double of our `1NT` is the gambling long-minor game
    ///
    /// **Default off — an opt-in A/B knob.**  On, `1NT (X) 3NT` shows a
    /// six-plus-card club or diamond run, semi-solid, instead of the suppressed
    /// game force / business-`XX` baseline.  The minor length floor is fixed at
    /// six — it must be a build-time `len` so the reader can project the suit —
    /// while the quality and ace gates below stay runtime knobs.
    pub gambling_3nt_over_double: bool,
    /// Top-honor floor (count of A/K/Q) the gambling `3NT`'s long minor must hold
    ///
    /// The "semi-solid" gate.  **Default 2**; `0` disables it and leaves the
    /// length requirement alone.
    pub gambling_3nt_top_honors: u8,
    /// The gambling `3NT` requires the ace of its own long minor
    ///
    /// **On by default when the package is armed**: with the suit ace the run
    /// starts from the top and buffs total tricks.
    pub gambling_3nt_require_ace: bool,
    /// Responder's `4M` over a double of our `1NT` is a preemptive long-major game
    ///
    /// **Default off — an opt-in A/B knob.**  On, `1NT (X) 4M` is loosened from
    /// full game values to a six-plus-card major plus a modest HCP floor.  It
    /// only adds a rule inside the doubled-`1NT` runout: the undisturbed `4M`
    /// and the one over an overcall are unchanged.
    pub preempt_4m_over_double: bool,
    /// HCP floor for the preemptive `4M`
    ///
    /// **Default 5** — a source of tricks, not a bust.
    pub preempt_4m_floor: u8,
    /// Top-honor floor (count of A/K/Q) the preemptive `4M`'s long major must hold
    ///
    /// The same "semi-solid" gate the gambling `3NT` uses, so `4M` is a
    /// *quality* long major and not any six-bagger (`0` = length only).
    /// **Default 2**: a ragged six-card major jumping to game fails double
    /// dummy exactly as a ragged minor `3NT` does.
    pub preempt_4m_top_honors: u8,
    /// The preemptive `4M` requires the trump ace
    ///
    /// **On by default when the package is armed** — the ace of the long major
    /// is a sure trump trick and a control, both of which buff total tricks.
    pub preempt_4m_require_ace: bool,
    /// Combined-points floor at which the floor's RKCB ask (`4NT`) fires on a
    /// known five-plus-card fit
    ///
    /// **Default 29**, lowered from the 33 notrump small-slam yardstick to
    /// enter keycarding on the shape-slam band a population probe found: 5-3
    /// and 5-4 fits at ~29 combined points make a small slam more than half the
    /// time double-dummy within genuine eight-plus fits.  The ask's own
    /// five-plus decodability gate keeps it off bare 4-4 fits, which would
    /// blast the uncontrolled direct milestone, so the lower floor only ever
    /// routes through RKCB's keycard check.  A/B'd a **plain-DD win at both
    /// vulnerabilities (~+0.005 IMPs/board, PD in lockstep)**; 29 beat 28,
    /// whose marginal fires overreach and dilute, and 33 restores the pre-knob
    /// gate.
    ///
    /// Bypassed while [`accountant_floor`][Self::accountant_floor] is on: the ask then
    /// enters on the net's make probability instead of this point sum.
    pub floor_slam_entry: u8,
    /// Combined-points floor for a major game on a known eight-plus fit,
    /// counting the trump length as points
    ///
    /// The total-tricks yardstick where a ninth trump ≈ a point.  Game once
    /// `own_points + partner_shown_floor + (own_len + partner_shown_len) >= t`,
    /// so an eight-card fit games at `t - 8` combined, a nine-card fit at
    /// `t - 9`, a ten-card fit at `t - 10` — strictly lighter as the fit
    /// lengthens.  Proven default-on, so there is no off state; the threshold
    /// is always armed.
    ///
    /// **Default 31**, the dual-metric peak of a swept boundary: 34→31 was each
    /// step a CI-clean plain-DD gain with perfect defense tracking, and at 30
    /// the non-vulnerable perfect-defense line turns negative — a doubling
    /// artifact.  31 also holds under the default-on `support_point_count`
    /// scale: re-probed 2026-07-14 (`ab-fit-sum-game --support-points`,
    /// 200k×2 vul), 32-vs-31 is NV PD +0.004 but **vul PD −0.004
    /// (parity/behind)** — not a bump.  The gate re-adds `own_len`, which the
    /// scale's own long-suit term already counts, so the hotness self-cancels
    /// and the peak stays at 31.  (An earlier, broader re-probe under the
    /// since-deleted global scale had suggested 32; the fit-known-only scale
    /// that shipped is narrower and refuted it.)
    pub fit_sum_game: u8,
    /// The *accountant* floor — price the game/slam boundary gates with the learned
    /// trick evaluator instead of point arithmetic
    ///
    /// **Shipped default-on 2026-07-21.**  The `ab-accountant-floor` duplicate
    /// match over 200 000 boards per arm put it ahead on *both* scorers at
    /// *both* vulnerabilities — non-vul **+0.036 IMPs/board plain DD** (95% CI
    /// [+0.030, +0.042]) and **+0.009 PD** ([+0.002, +0.016]); vulnerable
    /// **+0.065 plain DD** ([+0.057, +0.073]) and **+0.013 PD** ([+0.003,
    /// +0.022]).  Both arms clear the decision table's win/win row, and the
    /// gain is larger vulnerable than non-vul (as is the divergence rate, 4.29%
    /// vs 3.52%) — the vulnerability axis the point gates were blind to, moving
    /// the direction the design predicts.  Off recovers the point-gate
    /// arithmetic.
    ///
    /// On, each converted gate asks
    /// [`trick_estimates`][super::evaluator::trick_estimates] for the
    /// contract's make probability and compares it against the IMP break-even
    /// for that decision at the live vulnerability: partscore→game at even
    /// money non-vul / 44.4% vul (our failing branch priced *doubled*, per the
    /// bid-scoring split), small slam at even money, grand at ~56–58%.  The
    /// RKCB ask enters there instead of at the
    /// [`floor_slam_entry`][Self::floor_slam_entry] point floor.
    ///
    /// The net was fit on trie-prefixed readings, so it wants a real
    /// [`Partnership`][super::Partnership] behind the decision; a bare [`Context`] hands
    /// it the looser projection-less ranges it was not trained on.
    ///
    /// Formerly `bilans_floor`, tipping the hat to Edward Piwowar: *bilans*
    /// (Polish for "balance") is his term for the always-running deal evaluator
    /// inside EPBot, the engine behind BBA, whose reverse-engineering
    /// (`docs/ai-bidder/bba-floor.md` §5) inspired this floor.  Renamed so that
    /// *bilans* always means his engine and *accountant* always means ours:
    /// his is analytic winner/loser arithmetic on reconstructed hands; ours is
    /// the session-C learned net over the same question.
    pub accountant_floor: bool,
    /// Collar the accountant net instead of letting it replace the point arithmetic
    ///
    /// [`accountant_floor`][Self::accountant_floor] as shipped masks the authored
    /// arithmetic *off* and hands the net the whole criterion — an unbounded
    /// veto over hands the point sums accept, and an unbounded reach below
    /// them.  With the collar on, the arithmetic is the criterion again and the
    /// net rules on it in one direction only, chosen by the decision's own IMP
    /// economics:
    ///
    /// | decision | `tricks` | break-even, both vuls | net's licence |
    /// | --- | --- | --- | --- |
    /// | game | ≤ 11 | never *above* even money | accelerate |
    /// | slam | ≥ 12 | never *below* even money | veto |
    ///
    /// A game is taken at or below even money, so the cheap direction is to
    /// *add* hands the point sums decline, bounded by a collar (`COLLAR_SLACK`,
    /// two points below the authored threshold — the invitational band, where a
    /// human already calls it judgment).  A slam needs at or above even money,
    /// so the net may only *decline*.  The two boundary rows sit exactly on 0.5
    /// (non-vul game under the bid-scoring doubling premium, and the small slam
    /// on every convention — its bonus is symmetric), where the economics give
    /// no direction; the tie-break there is structural, since a veto keeps the
    /// authored reading and an accelerator does not
    /// (`docs/ai-bidder/evaluator-net.md`, "The reach ceiling").
    ///
    /// **Default off** — byte-identical to the shipped mask in every
    /// [`accountant_floor`][Self::accountant_floor] state.
    pub net_collar: bool,
    /// Price the contested game-level decision — the **competitive accountant**
    ///
    /// Above the 3-level nothing in the book acts: every double rule is gated
    /// `their_live_bid_at_most(3)` and the competitive raise ladder stops at
    /// four, so when they bid a game the floor's unpriced judgement logits are
    /// alone.  On, `competitive_gate` reprices that node from the same
    /// forward pass the constructive gates read — learned physics (both
    /// declarers' trick Gaussians) composed with exact economics (score tables,
    /// vulnerability, the measured doubling rate) — and demotes calls the
    /// economics refuse.  It never introduces a call the net did not rank.
    ///
    /// **Default on** since `scripts/ab-competitive-accountant.sh`: plain DD
    /// +0.0088 ±0.0023 (none) and +0.0140 ±0.0029 (both) over 204,800
    /// boards/arm/vul against BBA, perfect defense a wash either way.  Off
    /// skips the stage entirely.  Designed in
    /// `docs/ai-bidder/competitive-accountant.md`, calibrated in
    /// `docs/ai-bidder/doubling-calibration.md`.
    pub competitive_accountant: bool,
    /// Keep the accountant's Pass demotion — the one action that *adds* a
    /// call (a pushed double of their four- or five-level contract)
    ///
    /// Off, the bid veto and the double mask stay and no double is pushed:
    /// arm 2 of `docs/ai-bidder/competitive-accountant.md`, sized offline by
    /// `bba-decompose --demotion-census` before any A/B.  **Default on** (the
    /// shipped gate); meaningless when
    /// [`competitive_accountant`][Self::competitive_accountant] is off.
    pub competitive_pass_demotion: bool,
    /// Push a double only of a *structurally natural* bid of theirs — their
    /// side's first bid, or a strain it had already named
    ///
    /// The accountant prices their live bid as a contract even when it is a
    /// cue, a splinter or Blackwood (the fourth leaf approximation,
    /// `docs/ai-bidder/competitive-accountant.md`); `bba-decompose
    /// --demotion-census` measured ~70% of the demotion's flips over such
    /// calls on both references.  On, the demotion skips them; the bid veto
    /// and the double mask are untouched.  **Default on** (2026-10-12: plain
    /// wash, PD win vs BBA both vuls; plain wash vs BEN); inert when
    /// [`competitive_pass_demotion`][Self::competitive_pass_demotion] is off.
    pub competitive_push_natural_only: bool,
    /// Edit 1 — read partner's fit-known strength off the `support_points` gauge
    ///
    /// In the fit-sum game gate, take partner's shown strength from the
    /// dedicated `support_points` gauge, falling back to the length-scale
    /// `points` when it is unpopulated.  **Default off** — byte-identical to
    /// reading `points`.  The on arm of `ab-fit-sum-game`.
    ///
    /// **Refused 2026-08-16**: 0 of 20,480 boards fired, and 0 again under
    /// `--ns-net-collar`.  Its consumer `fit_sum_game` sits inside
    /// `points_or_net`, whose authored arm is constant-false while
    /// [`accountant_floor`][Self::accountant_floor] is on and
    /// [`net_collar`][Self::net_collar] is off — the shipped pair.  Reviving it
    /// takes a collar, not a flip; see `docs/authored-reading-handoff.md`.
    pub fit_sum_support_read: bool,
    /// Edit 2 — value the notrump milestones on raw HCP
    ///
    /// Price the notrump game and slam milestones on raw HCP — our own hand
    /// plus partner's crisp `hcp` gauge — instead of the length-upgraded
    /// `point_count`.  **Default off**, in which state the combined-HCP read is
    /// the combined-points read verbatim.  An A/B knob.
    ///
    /// **Refused 2026-08-16**: masked out under the shipped accountant defaults
    /// exactly as [`fit_sum_support_read`][Self::fit_sum_support_read] is (0 of
    /// 20,480 fired), and under `--ns-net-collar` it fires 0.16% and *loses*
    /// (−0.0085/bd plain, −0.0081 PD).  Every worst board is a slam it talks us
    /// out of on a hand with a long running suit: raw HCP is right that a
    /// ruffing value is worthless in notrump and wrong that length is.
    pub nt_hcp_read: bool,
    /// Edit 3 — a partner who denied the values has not forced us to game
    ///
    /// The floor forces to game off *pure auction shape* — our strong notrump
    /// and any three-level suit bid by partner —
    /// which cannot tell a game force from a Lebensohl **sign-off**, the one
    /// three-level suit call that promises at most nine.  On, the force also
    /// requires partner's projected `points` ceiling to leave game in reach.
    ///
    /// **Default on since 2026-08-16**, on three independent seeds ×
    /// 204,800 boards/arm/vulnerability: **12 of 12 cells positive**, pooled
    /// +0.0001 plain / +0.0003 PD both vulnerabilities, firing on 0.01% of
    /// boards at +2 to +6 IMPs each.
    ///
    /// This is the first consumer of a strength *ceiling* in
    /// this file, so it only bites where partner's envelope carries one — under
    /// the shipped [`ReadingScope::All`][super::inference::ReadingScope]
    /// that means an informative authored call with a two-sided band, and it rides
    /// [`strength_ceilings`][field@super::inference::ReadingProfile::strength_ceilings]
    /// the way [`nt_hcp_read`][field@Self::nt_hcp_read] rides `hcp_floor()`.
    /// The off arm is now off-distribution for the v6 nets, so measuring it
    /// prices a net perturbation, not only this rail.
    pub forcing_ceiling_read: bool,
    /// A live 2/1 floors partner's shown strength for the slam-entry gate
    ///
    /// **Default on since 2026-07-20.**  The 2/1 response is alerted, so the
    /// inference walk skips its natural reading and takes the rule's projection
    /// instead — and the rule gates on `points(13..)`, which on the rule-of-N+8
    /// scale soundly projects to *no* high-card floor at all (a 13-point hand
    /// can be an eight-count with a six-card suit).  Partner therefore reads as
    /// **zero** through an established game force and the slam-entry gate never
    /// fires: opener holding a 26-count opposite the force counts `26 + 0 < 29`
    /// and signs off in game.  On, partner's shown minimum is floored at the 13
    /// points the two-over-one promised — the same scale our own
    /// [`support_point_count`][super::constraint::support_point_count] term
    /// uses, so the sum stays consistent.  Only when *partner* made the
    /// two-over-one; opener's one-level opening is read naturally and needs no
    /// floor.
    ///
    /// Measured vs BBA (409,600×2, both scorers): **+0.0032/+0.0042 plain,
    /// +0.0031/+0.0041 PD** IMPs/board NV/vul, all CI>0, firing on 0.08%/0.09%
    /// of boards at +3.8/+4.8 IMPs each.  The same run priced deleting
    /// [`opener_third`][super::agreements::GameForceKnobs::opener_third] *on
    /// top of* this floor at +0.0003/+0.0004 with the CI straddling zero, so
    /// that node stays: the constructive re-audit's candidate #2 was starved of
    /// a reading, not shadowing a better call.
    pub two_over_one_slam_strength: bool,
    /// The floor's keycard ask reaches agreed **minors** as well as majors
    ///
    /// **Default on since 2026-08-01**, reversing an earlier measured verdict.
    /// The ask was majors-only because round 4 of the M6.4 A/B lost to the
    /// milestone 6NT power-blast on minor and thin 6-2 asks, and **that verdict
    /// expired on the 2026-08 system**.  Arm B of the three-arm kickback A/B
    /// (`ab-kickback`, 1M boards a cell, seed 1785546026) re-priced it and the
    /// ask now beats the blast on every scoring row at both vulnerabilities:
    /// **+0.00394 PD / +0.00375 plain DD** per board vul none (1840 divergent)
    /// and **+0.00502 / +0.00471** vul both (1753), every 95% CI clear of zero.
    /// Half the gain is the ask *declining* a slam — `5♦ vs 6♦` ran +44 IMPs
    /// over four audited boards where the majors-only arm blasted six without
    /// the keycards.
    ///
    /// Off, the ask reverts to majors-only — the plain-`4NT` carve this field
    /// owns.  A live relocation implies the minors' reach regardless:
    /// [`RkcbVariant::Redwood`] and [`RkcbVariant::Kickback`] bring their own
    /// minor lanes.  The tie-break still prefers the higher suit either way, so
    /// a major fit of equal length keeps winning.
    pub keycard_minors: bool,
    /// Rein in a minimum takeout doubler that over-raises partner's forced advance
    ///
    /// **Default on.**  After we double an opponent's suit for takeout and
    /// partner names a suit — a forced, possibly bust advance — a minimum
    /// doubler (under 17 total points) that redoubles or raises the advance to
    /// the three level double-counts the values its double already showed, and
    /// drives to a doubled game (`1X (1Y) - (1Z) X - 2m (2Z) 3m (X) …`).  Off
    /// restores the blind raise ladder for the A/B.
    pub rein_advance_raise: bool,
    /// Advance partner's takeout double over their redouble
    ///
    /// **Default on** (won 4/4 on plain against BBA on the ladder arm,
    /// `scripts/ab-redoubled-takeout-runout.sh`; the five-trump sit below was
    /// added after that run).
    /// Off, the ladder reads partner's double as live only after RHO's pass
    /// (`… (bid) X -`), so over `… (bid) X (XX)` the advancer takes the
    /// unforced pass, the doubler passes too, and they play a redoubled
    /// partscore: 737 boards at the BBA anchor `bc64fc7a`, of which they made
    /// 651.  On, the advancer bids over the redouble exactly as over a pass
    /// (cheapest four-card suit, the notrump escape, a trump stack still
    /// sits), except that four small trumps no longer settle for defending;
    /// five or more of their trumps still sit, whatever the honors (running
    /// from those lost 1,637 plain IMPs over 1,240 boards in the A/B).
    /// **Inert under the shipped net floor:** [`forced`] keeps the strict
    /// reading, so the net answers there.
    pub redoubled_takeout_runout: bool,
    /// HCP floor for a second takeout double facing a silent partner at the
    /// three level
    ///
    /// **Default `Some(18)`** (jdh8, 2026-12-04; `None` is no floor).  The
    /// A/B (`scripts/ab-second-double-floor.sh`, ladder vs BBA, 819,200
    /// boards per cell) won 4/4 on plain and PD at 15, at 16 and at never;
    /// by the doubler's HCP every band through 17 gains in all four cells
    /// and 18 and up lose when we are not vulnerable.  18 itself was read
    /// off the never arm, not run.  The generic takeout double asks
    /// only for shortness and 12 HCP (or 17 points, any shape), whoever has
    /// already shown what.  `Some(n)` demands `n` HCP of either double when
    /// we have already made a non-pass call, partner has only passed, and
    /// their live bid is at the three level: a minimum that has bid its hand
    /// no longer doubles a partner who could not act a level lower into
    /// answering at the three level.  Class B of the ladder's doubles
    /// (`docs/ml-opt-out.md` §5): at the BBA anchor `bc64fc7a` the 12 to 14
    /// HCP three-level slice is 1,683 boards of 409,600 and +5,372 plain IMPs
    /// for the net, which passes.  `Some(38)` never doubles there.
    pub second_double_floor: Option<u8>,
    /// HCP floor for opener's reopening double of their three-level
    /// overcall
    ///
    /// **Default `Some(15)`** since 2026-12-19 (jdh8): it won 4/4 on plain DD
    /// vs BBA (+0.0006 to +0.0014 IMPs/board,
    /// `scripts/ab-reopening-double.sh`); perfect defense lost where we are
    /// vulnerable, on partner's `3NT` answer.  `None` lets the
    /// [`second_double_floor`][Self::second_double_floor] bind, as on any
    /// three-level double by a hand that has already acted.  `Some(n)`
    /// replaces it with `n` when we opened one of a suit, LHO overcalled a
    /// suit at the three level and partner and RHO passed
    /// (`1♦ (3♠) - - X`): partner may hold a penalty pass or values short
    /// of a free bid.  The
    /// [`three_level_double_floor`][Self::three_level_double_floor] and the
    /// two shape gates still bind, so a value under 15 acts as 15 today.
    /// `docs/ml-opt-out/ladder-doubles.md`: at the anchor `3b7459de` the
    /// net doubles there where the ladder passes on 132 boards of 409,600,
    /// +498 plain / +5 PD IMPs; 15-17 HCP are 96 of them, +417 / +89.
    pub reopening_double_floor: Option<u8>,
    /// HCP floor for a two-level bidder's takeout double of their two-level
    /// bid, facing a silent partner
    ///
    /// **Default `Some(15)`** since 2026-12-06: never doubling there won 4/4
    /// on plain DD and perfect defense, and 12, 13 and 14 HCP each gained
    /// in every vulnerability cell while 15 and up washed
    /// (`scripts/ab-two-level-double-floor.sh`).  `Some(n)` demands `n` HCP
    /// of either generic takeout double when our first non-pass call was a
    /// two-level suit bid (a two-level overcall, a weak two), partner has
    /// only passed, and their live bid is at the two level: the hand has
    /// shown its suit and its values, and partner could not act.
    /// [`second_double_floor`][Self::second_double_floor] covers the three
    /// level only, so once
    /// [`silent_rebid_length`][Self::silent_rebid_length] blocks the
    /// six-card three-level rebid the hand falls to this double instead of
    /// passing: 3,797 boards of 3,276,800 and −7,205 plain IMPs in that
    /// knob's A/B, losing in every HCP band (`docs/ml-opt-out.md` §5).
    /// `Some(38)` never doubles there; `None` is no floor.
    pub two_level_double_floor: Option<u8>,
    /// HCP floor for the second takeout double of their two-level bid by a
    /// one-of-a-suit opener or a `1NT` bidder, facing a silent partner
    ///
    /// **Default `Some(19)`** since 2026-12-07 (jdh8): it won 4/4 on plain
    /// DD and on perfect defense vs BBA on a fresh seed (+0.0069 to +0.0168
    /// plain IMPs/board, `scripts/ab-wide-two-level-double-floor.sh`).
    /// `None` is no floor.  `Some(n)` demands `n`
    /// HCP of either generic takeout double when partner has only passed,
    /// their live bid is at the two level, and either our first non-pass call
    /// was `1NT` (opened or overcalled, either seat) or we opened one of a
    /// suit and RHO has just acted.  Opener's reopening double in the
    /// pass-out seat is free: it protects a partner who may be sitting on a
    /// trap pass.  So are a one-level suit overcaller and a takeout doubler
    /// who double again: a first A/B gated them too, and `Some(38)` won 4/4
    /// vs BBA while those two classes lost 5,880 plain IMPs
    /// (`docs/ml-opt-out.md` §5).  A two-level suit first call belongs to
    /// [`two_level_double_floor`][Self::two_level_double_floor].  `Some(38)`
    /// never doubles there.
    pub wide_two_level_double_floor: Option<u8>,
    /// HCP floor for the takeout double by an opener whose partner passed
    /// the opening
    ///
    /// **Default `Some(18)`** since 2026-12-17 (jdh8): it won 4/4 on plain DD
    /// and on perfect defense vs BBA (+0.0010 to +0.0021 plain IMPs/board,
    /// `scripts/ab-passed-opening-double.sh`); a floor of 20 lost plain where
    /// we are not vulnerable.  `None` is no floor.  `Some(n)` demands `n` HCP
    /// of either generic takeout double when we opened one of a suit, LHO
    /// and partner passed it, and partner has only passed since
    /// (`1♦ - - (1♠) X`, `1♣ - - (X) - (1♥) - - X`): partner is short of a
    /// response, so no trap pass sits behind the double and the hand it
    /// asks to bid is a bust.  The other floors still bind
    /// ([`wide_two_level_double_floor`][Self::wide_two_level_double_floor]
    /// in the direct seat at the two level, the three-level floors); the
    /// highest applies.  `docs/ml-opt-out/passed-opening-double.md`: at the
    /// anchor `b8a0adab` the ladder makes this double at or after the first
    /// divergence on 872 boards of 409,600, +1,640 plain / +2,442 PD IMPs
    /// for the net, losing in every HCP band.  `Some(38)` never doubles
    /// there.
    pub passed_opening_double_floor: Option<u8>,
    /// HCP floor for the same double when their live bid is at the two level
    /// or higher
    ///
    /// **Default `None`**: no separate floor, so
    /// [`passed_opening_double_floor`][Self::passed_opening_double_floor]
    /// binds at every level.  `Some(n)` demands `n` HCP of that double from
    /// the two level up (`1♦ - - (2♣) X`, `1♣ - - (X) - (2♥) - - X`); the
    /// higher of the two floors applies, so a value below the base floor
    /// does nothing.  Chosen after the read of
    /// `scripts/ab-passed-opening-double.sh`: at 18-19 HCP the double lost
    /// plain over a two- or three-level bid (1,427 boards, +1,128 plain /
    /// +6,743 PD IMPs for barring it) and won over a one-level one (2,035,
    /// -1,283 / +2,793).  Read 2026-12-18 on a fresh seed
    /// (`scripts/ab-passed-opening-double-high.sh`): `Some(20)` wins plain
    /// where we are vulnerable, loses it at none, and wins PD 4/4, so the
    /// knob stays off.
    pub passed_opening_double_high_floor: Option<u8>,
    /// [`passed_opening_double_high_floor`][Self::passed_opening_double_high_floor]
    /// while we are vulnerable
    ///
    /// **Default `Some(20)`** since 2026-12-21 (jdh8): on top of the length
    /// cap it won plain DD and perfect defense vs BBA in both vulnerable
    /// cells (+0.0001 / +0.0002 plain, +0.0015 / +0.0017 PD at ns / both,
    /// `scripts/ab-passed-opening-double-joint.sh`).  `None` is one high
    /// floor at both vulnerabilities.  `Some(n)` replaces the high floor with `n` while
    /// our side is vulnerable, even when
    /// [`passed_opening_double_high_floor`][Self::passed_opening_double_high_floor]
    /// is `None`.  `docs/ml-opt-out/passed-opening-double.md`: `Some(20)`
    /// at both vulnerabilities won plain DD where we are vulnerable
    /// (+0.0003 / +0.0007 IMPs/board at ns / both) and lost it at none.
    /// On a fresh seed `Some(20)` won plain at ns and both (+0.0005 /
    /// +0.0008), mostly on boards
    /// [`passed_opening_double_high_length`][Self::passed_opening_double_high_length]
    /// already bars, hence the joint A/B.
    pub passed_opening_double_high_floor_vulnerable: Option<u8>,
    /// Most cards in their last suit at which the same double is spared
    /// the high floors while their live bid is at the two level
    ///
    /// **Default `Some(1)`** since 2026-12-21 (jdh8): on a fresh seed it won
    /// plain DD vs BBA in both vulnerable cells (+0.00014 / +0.00018
    /// IMPs/board at ns / both, perfect defense flat,
    /// `scripts/ab-passed-opening-double-short.sh`).  `None`: the high
    /// floors bind whatever the length.  `Some(n)` lifts
    /// [`passed_opening_double_high_floor`][Self::passed_opening_double_high_floor]
    /// and
    /// [`passed_opening_double_high_floor_vulnerable`][Self::passed_opening_double_high_floor_vulnerable]
    /// from a hand with at most `n` cards in their suit when their live
    /// bid is a suit at the two level (`1♣ - - (X) - (2♥) - - X` on a
    /// singleton heart); the base
    /// [`passed_opening_double_floor`][Self::passed_opening_double_floor]
    /// still binds.  `docs/ml-opt-out/passed-opening-double.md`: under the
    /// vulnerable floor of 20 a void or singleton at the two level lost
    /// plain DD (530 boards, -1,157 plain / -385 PD IMPs in A/B
    /// `passed-opening-double-joint`), the singleton on three seeds; at
    /// the three level the same holdings gained (208, +83 / +706).
    pub passed_opening_double_high_floor_short: Option<u8>,
    /// Most cards in their last suit for the same double when their live
    /// bid is at the two level or higher
    ///
    /// **Default `Some(3)`** since 2026-12-19 (jdh8): it won 4/4 on plain
    /// DD and on perfect defense vs BBA (+0.0003 to +0.0008 plain
    /// IMPs/board, `scripts/ab-passed-opening-double-length.sh`).  `None`
    /// is the opt-out: any length doubles.
    /// `Some(n)` bars that double, whatever the strength, on more than `n`
    /// cards in the suit of their live bid while partner has stayed silent
    /// (`1♦ - - (2♣) X` with four clubs passes at `Some(3)`).
    /// `docs/ml-opt-out/passed-opening-double.md`: three quarters of the
    /// boards it moved (704 of 934) were a takeout double of their natural
    /// bid in the suit we opened, `1♣ - - (X) - (2♣) - - X`, which partner
    /// pulled.
    pub passed_opening_double_high_length: Option<u8>,
    /// HCP floor for any takeout double of their three-level bid
    ///
    /// **Default `Some(15)`** since 2026-12-09 (jdh8): it won 4/4 on plain
    /// DD and on perfect defense vs BBA (+0.0021 to +0.0169 plain
    /// IMPs/board, `scripts/ab-three-level-double-floor.sh`).  `None` is no
    /// floor.  `Some(n)` demands `n` HCP
    /// of either generic takeout double when their live bid is at the three
    /// level, whoever has acted.
    /// [`second_double_floor`][Self::second_double_floor] covers only the
    /// hand that has acted facing a silent partner and still binds there, so
    /// the higher of the two applies.  The rest of the ladder's three-level
    /// doubles (`docs/ml-opt-out.md` §5, anchor `a8db8257`): 2,601 boards of
    /// 409,600 where the net passes, +6,868 plain / +17,617 PD IMPs for the
    /// net, losing in every class and every HCP band; with both partners
    /// already bidding it is 1,219 boards and +3,603 / +8,913.  `Some(38)`
    /// never doubles there.
    pub three_level_double_floor: Option<u8>,
    /// Length in a minor partner has bid that bars the takeout double of
    /// their three-level bid
    ///
    /// **Default `Some(3)`** since 2026-12-11 (jdh8): it won 4/4 on plain DD
    /// and on perfect defense vs BBA (+0.0008 to +0.0032 plain IMPs/board,
    /// `scripts/ab-three-level-double-shape.sh`).  `None` is no bar.
    /// `Some(n)` passes instead
    /// of either generic takeout double when their live bid is at the three
    /// level and we hold `n` cards in a minor partner has bid that the
    /// reading leaves natural (three cards shown): support for partner's
    /// suit is not takeout shape.  `docs/ml-opt-out.md` §5: with
    /// [`four_level_minor_raise`][Self::four_level_minor_raise] off, 3,316
    /// hands of 3,276,800 that used to raise the minor double instead, all
    /// on 15+ HCP, for −5,847 plain IMPs, losing at every strength and every
    /// length in their suit.
    pub three_level_double_minor_support: Option<u8>,
    /// Most cards in their suit for the takeout double of their three-level
    /// suit bid
    ///
    /// **Default `Some(2)`** since 2026-12-11 (jdh8): it won 4/4 on plain DD
    /// and on perfect defense vs BBA (+0.0022 to +0.0065 plain IMPs/board,
    /// `scripts/ab-three-level-double-shape.sh`); `Some(1)` is only
    /// non-inferior when nobody is vulnerable.  `None` is no demand beyond
    /// each rule's own.  `Some(n)` passes instead
    /// of either generic takeout double when their live bid is a three-level
    /// suit bid and we hold more than `n` cards in it.  The shape double is
    /// already short; this binds the 17-point double, which asks no shape.
    /// `docs/ml-opt-out.md` §5 (`scripts/ab-three-level-double-floor.sh`):
    /// above the floor of 15, the doubles on 16+ HCP with a doubleton or
    /// longer in their suit are 15,070 boards of 3,276,800 and −11,670 plain
    /// IMPs.
    pub three_level_double_shortness: Option<u8>,
    /// HCP below which a `1NT` overcaller in the pass-out seat is spared the
    /// [`wide_two_level_double_floor`][Self::wide_two_level_double_floor]
    ///
    /// **Default `None`** (nobody is spared; `Some(17)` measured 2026-12-08,
    /// `scripts/ab-passout-overcaller-double.sh`: a plain win only when we
    /// are not vulnerable, a PD loss when we are).  `Some(n)` lets the
    /// overcaller of `(1♠) 1NT (2♠) - -` double again on fewer than `n` HCP.
    /// Both runs of the wide floor at 19 vs BBA lost there at 15-16 HCP
    /// (2,993 boards, −0.51 plain / +0.37 PD IMPs per board on the second)
    /// and gained at 17-18 (`docs/ml-opt-out.md` §5), so the knob is a
    /// band, not a floor.
    pub passout_overcaller_double_below: Option<u8>,
    /// Suit length for rebidding at the three level a suit we first bid at
    /// the two level, facing a silent partner
    ///
    /// **Default `Some(7)`** (jdh8, 2026-12-05; `None` or `Some(0)` is no
    /// extra demand).  The A/B (`scripts/ab-three-level-overbid.sh`, ladder
    /// vs BBA, 819,200 boards per cell) won 4/4 on plain and PD at 7, and 7
    /// beat 14 on plain in every cell.  The competitive rebid
    /// ([`InstinctKnobs::competitive_rebid`][crate::bidding::agreements::InstinctKnobs::competitive_rebid])
    /// takes the three level on seven cards or a good six (two of the top
    /// three honors).  `Some(n)` demands `n` cards when our first non-pass
    /// call was a two-level bid of the suit (a weak two, a two-level
    /// overcall) and partner has only passed: the hand has shown its six
    /// cards once, and partner could not raise.  Worklist item 2 of the
    /// ladder's overbids (`docs/ml-opt-out.md` §5): at the BBA anchor
    /// `9285a501` the six-card slice is 1,863 boards of 409,600 and +4,291
    /// plain IMPs for the net, which passes.  `Some(14)` never rebids there.
    pub silent_rebid_length: Option<u8>,
    /// Known combined trumps for bidding our own raised suit again at the
    /// three level in a contested auction
    ///
    /// **Default `Some(9)`** (jdh8, 2026-12-05; `None` or `Some(0)` is no
    /// demand).  The A/B (`scripts/ab-three-level-overbid.sh`, ladder vs
    /// BBA, 819,200 boards per cell) won 4/4 on plain and PD at 9, and 9
    /// beat 14 on plain in every cell.  The raise ladder's
    /// three-level rung asks for three-card support and 10 points, and it
    /// reads partner's raise of *our* suit as a suit to raise: an opener or
    /// overcaller with five trumps and a minimum bids `3M` over partner's
    /// single raise, and a raiser bids again on three.  `Some(n)` demands
    /// that our length plus the length partner has shown reach `n` when we
    /// have personally bid the suit and an opponent has acted; 17 points
    /// still bid.  `Some(9)` is the Law of Total Tricks, `Some(14)` never
    /// reraises on a minimum.  Worklist item 2 (`docs/ml-opt-out.md` §5):
    /// at the anchor `9285a501` the reraise is 4,671 boards of 409,600 and
    /// +7,623 plain IMPs for the net, which passes.
    pub reraise_fit: Option<u8>,
    /// Known combined trumps for bidding our suit over their game or higher
    /// suit bid
    ///
    /// **Default `Some(10)`** since 2026-12-10 (jdh8): it won 4/4 on plain DD
    /// vs BBA (+0.0021 to +0.0136 IMPs/board,
    /// `scripts/ab-game-level-fit-game.sh`).  `None` passes.  `Some(n)` bids
    /// our suit at the cheapest level when their live undoubled bid is a suit game or higher
    /// (`4♥`, `4♠`, or any suit bid from the five level; until 2026-12-09
    /// also `4♣` / `4♦`, the slice that lost in
    /// `scripts/ab-game-level-fit.sh`), the suit is not one they bid, and our
    /// length plus the
    /// length partner has shown reaches `n` for a four-level bid and `n + 1`
    /// for a five-level one; it never bids a slam.  `Some(10)` is the Law of
    /// Total Tricks.  Worklist item 3 (`docs/ml-opt-out.md` §5): at the
    /// anchor `9285a501` the net bids four or five of a suit over their
    /// four-level bid where the ladder passes on 3,469 boards of 409,600,
    /// +13,904 plain / +8,274 PD IMPs for the net.
    pub game_level_fit: Option<u8>,
    /// Let [`game_level_fit`][Self::game_level_fit] bid over their
    /// five-level suit bid
    ///
    /// **Default on** (the rule as shipped; A/B owed,
    /// `scripts/ab-game-level-fit-five.sh`).  Off, the fit bid answers only
    /// their `4♥` and `4♠`.  The pre-registered next cut of
    /// `scripts/ab-game-level-fit-game.sh` (`docs/ml-opt-out.md` §5): the
    /// bids over their five-level suit bid were 755 boards at ns for −827
    /// plain / −2,058 PD IMPs.
    pub game_level_fit_over_five: bool,
    /// Cards in their major game's suit at which
    /// [`game_level_fit`][Self::game_level_fit] bids on one trump fewer
    ///
    /// **Default `Some(1)`** (flipped 2026-12-13; `None`, the count alone
    /// deciding, lost plain DD 4/4 to it in
    /// `scripts/ab-game-level-fit-shortness.sh`).  `Some(s)` lets a hand
    /// with at most `s` cards in the suit of their live `4♥` or `4♠` bid on
    /// one known trump fewer: nine for `4♠` over `4♥` and ten for the five
    /// level at `game_level_fit = Some(10)`.  Their five-level bids keep
    /// the plain count.  The ninth trump alone lost in
    /// `scripts/ab-game-level-fit.sh` (`f9` minus `f10`), but over their
    /// major game its boards with a singleton or void in their suit were
    /// positive on plain DD and PD in every cell (6,929 boards, +20,268
    /// plain / +14,704 PD IMPs), against 17,882 boards, −784 / −16,982
    /// with two or more (`docs/ml-opt-out/bids-over-their-game.md`).
    pub game_level_fit_shortness: Option<u8>,
    /// Known combined trumps for bidding our suit over their major game on
    /// the count of the high-level penalty double
    ///
    /// **Default `Some(8)`** (jdh8's flip, 2026-12-14; `None` before).
    /// At `None` a hand with the count for
    /// [`high_level_double`][Self::high_level_double] bids our suit only on
    /// [`game_level_fit`][Self::game_level_fit]'s trumps and otherwise
    /// doubles.  `Some(n)` lets that hand bid our suit
    /// over their live `4♥` or `4♠` on `n` known trumps at the four level
    /// and `n + 1` at the five: with the values for game, a fit plays
    /// better than their doubled contract defends.  Their five-level bids
    /// keep the plain count.  `docs/ml-opt-out/high-level-pass.md`: at the
    /// anchor `a8225c79` the net bid a suit over their `4♥` or `4♠` where
    /// the ladder doubled on 641 boards of 819,200, +2,799 plain / +1,815
    /// PD IMPs.  `scripts/ab-high-level-double-fit.sh` (ladder vs BBA): 8
    /// won plain DD in all four cells (+0.0041 / +0.0035 / +0.0015 /
    /// +0.0037 IMPs/board at none / ns / ew / both) with a PD loss at ew
    /// (−0.0023); 7 and 6 lost.
    pub high_level_double_fit: Option<u8>,
    /// Most cards in their suit for
    /// [`high_level_double_fit`][Self::high_level_double_fit]'s bid
    ///
    /// **Default `None`**: no gate.  `Some(n)` keeps the lowered trump
    /// count to a hand with at most `n` cards in their major and leaves a
    /// longer holding the plain count, so it doubles: length in their suit
    /// is defence, and wasted in ours.  A post hoc lead from
    /// `scripts/ab-high-level-double-fit.sh` (`h8` minus `base`, 6,954
    /// boards): at most a doubleton 4,992 boards, +11,515 plain / +2,320
    /// PD IMPs; three 1,490, +423 / −2,108; four or more 472, −1,464 /
    /// −2,068 (`docs/ml-opt-out/high-level-pass.md`).  Measured by
    /// `scripts/ab-high-level-double-fit-length.sh`.
    pub high_level_double_fit_their_length: Option<u8>,
    /// Known combined trumps for bidding our suit at the three level over
    /// their bid
    ///
    /// **Default `None`** (the ladder passes without the points; A/B owed,
    /// `scripts/ab-three-level-fit.sh`).  `Some(n)` bids three of a suit
    /// they have not bid when their live undoubled bid is a suit bid, three
    /// is the cheapest level of ours, and our length plus the length partner
    /// has shown reaches `n`, whatever the points.  `Some(9)` is the Law of
    /// Total Tricks.  The point-count raise ladder asks ten points for the
    /// three level and stays above this rule.  `docs/ml-opt-out.md` §5: at
    /// the anchor `a8db8257` the net bids three of a suit our side has named
    /// over their live undoubled bid where the ladder passes on 7,418
    /// boards of 409,600, +9,792 plain / +1,324 PD IMPs for the net; by
    /// true combined trumps nine is +1.54 plain a board and eight +1.00
    /// with a PD loss.
    pub three_level_fit: Option<u8>,
    /// [`three_level_fit`][Self::three_level_fit] when we are not vulnerable
    ///
    /// **Default `None`** (one threshold at both vulnerabilities; A/B owed,
    /// `scripts/ab-three-level-fit-split.sh`).  `Some(n)` replaces the
    /// threshold with `n` while our side is not vulnerable, even when
    /// [`three_level_fit`][Self::three_level_fit] is `None`.
    /// `docs/ml-opt-out.md` §5 (`scripts/ab-three-level-fit.sh`): the ninth
    /// trump on top of ten gained +0.0100 / +0.0077 plain IMPs/board in the
    /// two cells where we are not vulnerable and lost in the other two.
    pub three_level_fit_not_vulnerable: Option<u8>,
    /// Known combined trumps for raising partner's two-level overcall to
    /// three
    ///
    /// **Default `Some(10)`** since 2026-12-17 (jdh8): it won 4/4 on plain DD
    /// vs BBA (+0.0014 to +0.0022 IMPs/board, perfect defense a win or
    /// non-inferior, `scripts/ab-overcall-raise-fit.sh`); the ninth trump
    /// loses where we are vulnerable.  `None` is the opt-out: the
    /// point-count raise ladder asks ten points for the three level, so a
    /// weak hand with the trumps passes.  [`three_level_fit`][Self::three_level_fit] is the same bid
    /// over their live bid; this one is made while partner's bid is live.
    /// `Some(n)` raises to three, whatever the points, when they opened at
    /// the one level, partner's two-level suit bid is our side's first
    /// action, RHO passed or doubled, and our length plus the length
    /// partner has shown reaches `n` (`P* (1♠) 2♣ - 3♣`, `(1♦) 2♠ (X) 3♠`,
    /// `(1NT) 2♥ (X) 3♥`).  `Some(9)` is the Law of Total Tricks: four cards
    /// opposite a simple overcall, three opposite a weak jump.  Preemptive;
    /// the hand with the values still raises on points or cue-bids.
    /// `docs/ml-opt-out/overcall-raise-fit.md`: at the anchor `b8a0adab`
    /// the net makes this raise on nine known trumps where the ladder
    /// passes on 1,319 boards of 409,600, +2,221 plain / +319 PD IMPs; ten
    /// known are 397 of them, +808 / +316.
    pub overcall_raise_fit: Option<u8>,
    /// [`overcall_raise_fit`][Self::overcall_raise_fit] when we are not
    /// vulnerable
    ///
    /// **Default `Some(9)`** since 2026-12-18 (jdh8): on top of ten it won
    /// plain DD vs BBA in both cells where we are not vulnerable (+0.0037 /
    /// +0.0033 IMPs/board at none / ew, perfect defense -0.0040 / -0.0050,
    /// `scripts/ab-overcall-raise-fit-split.sh`).  `None` is one threshold
    /// at both vulnerabilities; switching the raise off altogether takes
    /// both fields at `None`.  `Some(n)` replaces the
    /// threshold with `n` while our side is not vulnerable, even when
    /// [`overcall_raise_fit`][Self::overcall_raise_fit] is `None`.
    /// `docs/ml-opt-out/overcall-raise-fit.md`: the ninth trump on top of
    /// ten gained +0.0032 / +0.0031 plain IMPs/board in the two cells where
    /// we are not vulnerable and lost in the other two.
    pub overcall_raise_fit_not_vulnerable: Option<u8>,
    /// Cards of our own that [`overcall_raise_fit`][Self::overcall_raise_fit]
    /// asks for beside the combined count
    ///
    /// **Default `Some(4)`** since 2026-12-19 (jdh8): non-inferior on plain
    /// DD vs BBA in both cells where we are not vulnerable (+0.0001
    /// IMPs/board) with a perfect-defense win in both (+0.0015 / +0.0016,
    /// `scripts/ab-overcall-raise-support.sh`); the plain gain is not
    /// established.  `None` is the combined count alone, so three cards
    /// raise a weak jump overcall on nine.  `Some(n)` also asks `n` cards
    /// in partner's suit
    /// (`(1♦) 2♠ - 3♠` on three spades passes at `Some(4)`).
    /// `docs/ml-opt-out/overcall-raise-fit.md`: the three-card raise of a
    /// jump overcall lost plain on all three seeds that ran the nine (-526
    /// IMPs, then -710 / -2,970 PD on 2,299 boards of 1,638,400, then -400
    /// / -5,142 on 4,909 of 3,276,800).  Ten trumps
    /// never met three cards on 3,276,800 boards, so only the cells where
    /// we are not vulnerable move.
    pub overcall_raise_fit_support: Option<u8>,
    /// Known combined trumps for raising partner's one-level overcall to
    /// two once RHO acts
    ///
    /// **Default `None`**: at `Some(9)` a plain win at none and ew and
    /// non-inferior at ns and both, short of its rule
    /// (`scripts/ab-two-level-fit-bid.sh`, read 2026-12-18, +1,346 plain /
    /// +321 PD IMPs on 2,906 boards).  The point-count raise ladder asks
    /// six points for the two level, so a bust with four trumps passes and
    /// leaves the overcaller alone against their fit.  `Some(n)` raises to
    /// two, whatever the points, when they opened at the one level,
    /// partner's one-level suit bid is our side's only action, RHO bid at
    /// the two level, two is the cheapest level of the suit, and our length
    /// plus the length partner has shown reaches `n`
    /// (`P* (1♥) 1♠ (2♥) 2♠`, `(1♣) 1♠ (2♦) 2♠`).  `Some(9)` is four cards
    /// opposite the overcall.  Not over RHO's pass or one-level bid, where
    /// the trace has the raise losing; RHO's double is
    /// [`two_level_fit_doubled`][Self::two_level_fit_doubled], split off
    /// after the first A/B (`scripts/ab-two-level-fit.sh`, read
    /// 2026-12-17) found the gain over the bid alone.
    /// [`three_level_fit`][Self::three_level_fit] is the same bid a level
    /// higher.  `docs/ml-opt-out/two-level-fit.md`: at the anchor
    /// `b8a0adab` the net raises there on four trumps and under 6 HCP
    /// where the ladder passes on 431 boards of 409,600, +1,020 plain /
    /// +723 PD IMPs (303 of them to the two level, +655 / +477).
    pub two_level_fit: Option<u8>,
    /// [`two_level_fit`][Self::two_level_fit] over RHO's double
    ///
    /// **Default `None`**: measured 2026-12-17 and flat
    /// (`scripts/ab-two-level-fit.sh`, both halves at 9: over the double
    /// +336 plain / +18 PD IMPs on 1,402 boards of 3,276,800, no win in any
    /// cell).  `Some(n)` is the same raise on `n` known trumps after
    /// `(1♦) 1♥ (X) 2♥`.
    pub two_level_fit_doubled: Option<u8>,
    /// Longest short side suit for jumping to three of partner's one-level
    /// overcall suit on four trumps, once RHO bids a suit at the two level
    ///
    /// **Default `None`**, unmeasured: `scripts/ab-two-level-fit-jump.sh`
    /// was held on [`two_level_fit`][Self::two_level_fit] becoming the
    /// default, which its own A/B refused 2026-12-18.
    /// `Some(n)` carries two parts.  Advancer, too weak for the point-count
    /// raise, jumps on nine known trumps when some side suit has at most `n`
    /// cards and two is still the cheapest level (`(1♥) 1♠ (2♥) 3♠`); it
    /// does not need `two_level_fit` and outranks it when both are on.  The
    /// overcaller then raises to four on 17 points instead of 13.  Natural,
    /// with no reading of its own: partner still reads three trumps and any
    /// strength.  `docs/ml-opt-out/two-level-fit.md`: at the anchor
    /// `d7975402` the net jumps there with a singleton or void where the
    /// ladder passes on 75 boards of 409,600 (39 deals), +202 +-181 plain /
    /// +140 +-171 PD IMPs.  That prices three against passing, not against
    /// two.
    pub two_level_fit_jump_shortness: Option<u8>,
    /// Extra length in opener's first suit for responder's preference over
    /// opener's two-level second suit in a contested auction
    ///
    /// **Default `Some(0)`** since 2026-12-17 (jdh8): it won 4/4 on plain DD
    /// and on perfect defense vs BBA (+0.0004 to +0.0007 plain IMPs/board,
    /// `scripts/ab-responder-preference.sh`).  `None` is no preference,
    /// so responder passes opener's second suit on any hand short of a
    /// raise.  `Some(n)` returns to two of opener's first suit when partner
    /// opened it at the one level, an opponent has bid or doubled, we have
    /// already acted without bidding that suit, partner's two-level bid of
    /// a lower new suit is the last bid and RHO passed or doubled it, and
    /// we hold two or more cards in the first suit and at least `n` more
    /// than in the second (`1♦ (1♠) X - 2♣ - 2♦`, `1♠ (1NT) 2♦ - 2♥ - 2♠`).
    /// `Some(0)` is the textbook preference, equal length to the first
    /// suit; `Some(1)` wants it longer.  Not after our negative double when
    /// the second suit is a major: the double asked for it.
    /// `docs/ml-opt-out/responder-preference.md`: at the anchor `b8a0adab`
    /// the net returns to the first suit over a live two-level second suit
    /// where the ladder passes on 122 boards of 409,600, +336 plain / +442
    /// PD IMPs.
    pub responder_preference: Option<u8>,
    /// Most raw HCP for responder's retreat to two of opener's minor over
    /// opener's `1NT` rebid in a contested auction
    ///
    /// **Default `None`**: no retreat, so responder passes `1NT` on any hand
    /// short of a raise.  `Some(n)` bids two of the minor to play on four or
    /// more cards there and at most `n` HCP when partner opened it at the one
    /// level and rebid `1NT`, RHO passed or doubled that, an opponent has
    /// acted, and we have already acted without bidding the minor
    /// (`1♦ (1♥) X - 1NT - 2♦`).  Opener then passes unless LHO bids.  Two
    /// book nodes keep their own calls: `1m (X) 1M - 1NT -` (XYZ) and
    /// `1♣ (1♦) X - 1NT -` (the both-majors double's second turn).  At the
    /// anchor `d7975402` the ladder passes 214 such hands of at most 10 HCP,
    /// and two of the minor beats `1NT` there by 211 ± 114 plain / 306 PD
    /// IMPs, both contracts passed out; 11 HCP is a wash and 12+ loses.  Arms:
    /// `scripts/ab-responder-minor-retreat.sh`.
    pub responder_minor_retreat: Option<u8>,
    /// Trust partner's natural notrump for the stoppers when raising it to
    /// `3NT`
    ///
    /// **Default on** since 2026-12-10 (jdh8): it won 4/4 on plain DD and on
    /// perfect defense vs BBA (+0.0058 to +0.0111 plain IMPs/board,
    /// `scripts/ab-partner-notrump-stops.sh`).  Off, the `3NT` game bid asks
    /// our own hand to stop every suit they bid.  On,
    /// when partner's `1NT` or `2NT` is the live bid, RHO has passed and the
    /// reading leaves it natural (no five-card suit shown), their suits
    /// count as stopped: partner bid notrump over them.  The count is
    /// unchanged, our points plus partner's shown floor reaching 25.
    /// `docs/ml-opt-out.md` §5: at the anchor `a8db8257` the net raises
    /// partner's live `2NT` to `3NT` where the ladder passes on 455 boards
    /// of 409,600, +2,175 plain / +1,933 PD IMPs for the net, and his `1NT`
    /// on 165, +576 / +444.
    pub partner_notrump_stops: bool,
    /// Combined HCP for raising partner's live `1NT` to `3NT` on his stoppers
    ///
    /// **Default `None`** (the game count alone, 25; A/B owed,
    /// `scripts/ab-trusted-notrump-count.sh`).  `Some(n)` lets
    /// [`partner_notrump_stops`][Self::partner_notrump_stops] trust a `1NT`
    /// only when our HCP plus the HCP floor partner has shown reach `n`; his
    /// `2NT` and a hand with its own stoppers are untouched.
    /// `docs/ml-opt-out.md` §5 (`scripts/ab-partner-notrump-stops.sh`): the
    /// trusted `1NT` raises under 24 true combined HCP were the one negative
    /// class, 473 boards of 6,553,600 for −496 plain / −1,424 PD IMPs.
    pub trusted_one_notrump_count: Option<u8>,
    /// Combined HCP for a penalty double of their four- or five-level suit
    /// bid
    ///
    /// **Default `Some(19)`** (flipped 2026-12-12; `None`, the ladder never
    /// doubling above the three level, lost plain DD 4/4 to it in
    /// `scripts/ab-high-level-double.sh`, and 18 and 20 are no better,
    /// `scripts/ab-high-level-double-step.sh`).  `Some(n)` doubles their
    /// live undoubled suit bid at the four or five level when our HCP plus
    /// the HCP floor partner has shown reach `n`.  Partner leaves it in: the
    /// advance of a double stops at the three level.  It ranks below the
    /// raise ladder and the known fit
    /// ([`game_level_fit`][Self::game_level_fit]), which still bid on.
    /// `docs/ml-opt-out.md` §5: at the anchor `f5237c0c` the net doubles
    /// their four- or five-level suit bid where the ladder passes on 4,160
    /// boards of 409,600, +11,206 plain / +218 PD IMPs for the net; the
    /// ladder passes such a contract out on 141,891 table-boards, and by
    /// true combined HCP a double gains from 22 up where we had bid below
    /// game.
    pub high_level_double: Option<u8>,
    /// Combined HCP for a penalty double of their bid over our game
    ///
    /// **Default `Some(14)`** (flipped 2026-12-12 with
    /// [`high_level_double`][Self::high_level_double]; 13 and 15 are no
    /// better, `scripts/ab-high-level-double-step.sh`).
    /// `Some(n)` is [`high_level_double`][Self::high_level_double] with its
    /// own count when our side's last bid was a game (`3NT`, four of a
    /// major, five of a minor) and they have bid a suit over it at the four
    /// or five level; the lower of the two counts that apply decides.
    /// `docs/ml-opt-out.md` §5: such a contract was passed out on 10,580
    /// table-boards at the anchor `f5237c0c` and went down on 72% of them;
    /// by true combined HCP a double gains from 18 up.
    pub double_over_our_game: Option<u8>,
    /// HCP for a light takeout double in the pass-out seat
    ///
    /// **Default `Some(8)`** (flipped 2026-12-12; `None`, the ladder's shape
    /// double asking 12 HCP in every seat, lost plain DD and PD 4/4 to 10, 9
    /// and 8 in `scripts/ab-balancing-double.sh`).  `Some(n)` doubles
    /// their one-level suit opening after two passes (`P* (1x) - -`) on `n`
    /// HCP with at most two cards in their suit and three or more in each
    /// other suit: the balancer bids partner's trapped values, a king light.
    /// Partner gives the king back: his jump to four of a major asks 14
    /// points for 11 and his `3NT` 16 HCP for 13, and the double reads as
    /// `n` points.  `docs/ml-opt-out.md` §5: at the anchor `f5237c0c` the
    /// net doubles there where the ladder passes on 962 boards of 409,600,
    /// +869 plain / +235 PD IMPs.
    pub balancing_double: Option<u8>,
    /// HCP for a free advance of partner's takeout double
    ///
    /// **Default `None`** (A/B owed, `scripts/ab-free-advance.sh`): once RHO
    /// bids over partner's double the advance is no longer forced, and the
    /// ladder is left with its overcall rule (a five-card suit on 8 points
    /// at the one level, 10 at the two level).  `Some(n)` bids a five-card
    /// suit they have not bid at the cheapest level on `n` HCP when partner
    /// doubled their one-level suit opening and RHO bid at the one level
    /// (`P* (1x) X (1y)`, `P* (1x) X (1NT)`, and the same after a balancing
    /// double): partner asked for our suit, and RHO's bid does not take it
    /// away.  The doubler's side needs nothing new: a suit named after our
    /// double already reads as a possibly bust advance
    /// ([`rein_advance_raise`][Self::rein_advance_raise]), and the reader
    /// claims four cards and no points for it.
    /// `docs/ml-opt-out/free-advance.md`: at the anchor `f5237c0c` the net
    /// bids a five-card or longer suit there where the ladder passes on 482
    /// boards of 409,600, +719 plain / +737 PD IMPs.
    pub free_advance: Option<u8>,
    /// Advance partner's simple overcall in a new suit of our own
    ///
    /// **Default `Some(0)`** (flipped 2026-12-14: `a0` won plain DD in all
    /// four cells against BBA, PD a loss at ns and both, a recorded
    /// trade-off; `scripts/ab-advance-new-suit.sh`).  `None` is the ladder
    /// before the flip: once partner has overcalled, the overcall rule is
    /// closed to us (`we_have_not_bid`), and the ladder advances only by
    /// raising, a Rubens transfer or the cue, so a hand with its own long
    /// suit passes.
    /// `Some(n)` bids a suit neither side has named at the cheapest level,
    /// two or three, on 6 HCP and six cards, or five with at most `n` cards
    /// in partner's suit, when partner made a simple overcall of their
    /// one-level suit opening and RHO passed or bid (`P* (1x) y -`,
    /// `P* (1x) y (z)`).  Natural and not forcing; never a call that
    /// [`rubens_advances`][crate::bidding::inference::ReadingProfile::rubens_advances]
    /// reads as a transfer.  `docs/ml-opt-out/advance-new-suit.md`: at the
    /// anchor `7b8296d9` the net bids such a suit where the ladder passes
    /// on 1,994 boards of 409,600, +2,782 plain / +271 PD IMPs; six cards,
    /// or five with at most a singleton in partner's suit, are 1,202 of
    /// them, +1,833 / +350.
    pub advance_new_suit: Option<u8>,
    /// The same advance at the one level, over partner's one-level overcall
    ///
    /// **Default `Some(5)`** since 2026-12-19 (jdh8): it won 4/4 on plain DD
    /// and on perfect defense vs BBA (+0.0022 to +0.0027 plain IMPs/board,
    /// `scripts/ab-advance-one-level.sh`).  `Some(4)` also won plain 4/4,
    /// but its four-card step lost perfect defense in every cell, on the
    /// four-card suit with a doubleton in partner's suit.  `None` is the
    /// opt-out: [`advance_new_suit`][Self::advance_new_suit] bids at the
    /// two and three levels only, so a major that still fits under
    /// partner's one-level overcall has no call (`(1♦) 1♥ -` with five
    /// spades passes).  `Some(n)` bids a suit neither side has named at the one
    /// level on 6 HCP and `n` cards, with at most
    /// [`advance_one_level_support`][Self::advance_one_level_support] cards
    /// in partner's suit, when partner made a simple one-level overcall of
    /// their one-level suit opening and RHO passed (`P* (1♣) 1♦ - 1♥`,
    /// `P* (1♦) 1♥ - 1♠`).  Five cards outrank four, four hearts outrank
    /// four spades, five spades outrank five hearts.  Natural and not
    /// forcing; the reader claims four cards and no points for it, as for
    /// the two-level advance.  `docs/ml-opt-out/advance-new-suit.md`: at the
    /// anchor `3b7459de` the net bids such a suit where the ladder passes
    /// on 963 boards of 409,600, +1,082 plain / +221 PD IMPs; five cards or
    /// more are 534 of them, +566 / +89.
    pub advance_one_level: Option<u8>,
    /// Most cards in partner's suit for
    /// [`advance_one_level`][Self::advance_one_level]
    ///
    /// **Default `2`**: three cards raise instead.  `1` keeps the advance
    /// to a misfit.  In the same trace at most a singleton in partner's
    /// suit is 427 boards, +760 plain / +377 PD IMPs, and a doubleton 536,
    /// +322 / -156.  Read only while the advance is on.
    pub advance_one_level_support: u8,
    /// Most cards in partner's suit for a four-card
    /// [`advance_one_level`][Self::advance_one_level]
    ///
    /// **Default `Some(1)`** since 2026-12-21 (jdh8), with
    /// [`advance_one_level_four_hcp`][Self::advance_one_level_four_hcp] at
    /// 9: it won 4/4 on plain DD vs BBA (+0.0001 to +0.0002 IMPs/board;
    /// perfect defense non-inferior at none and ns, a loss of 0.0002 at ew
    /// and both, recorded; `scripts/ab-advance-one-level-four-hcp.sh`).
    /// `None`: only the length `advance_one_level` asks advances.
    /// `Some(n)` also bids a four-card
    /// major at the one level in the same seat, on
    /// `advance_one_level_four_hcp` HCP, with at
    /// most `n` cards in partner's suit; four hearts outrank four spades.
    /// It sits below the two-level
    /// [`advance_new_suit`][Self::advance_new_suit], so it bids only where
    /// the ladder passed.  Read only while the advance is on.
    /// `docs/ml-opt-out/advance-new-suit.md`: in A/B `advance-one-level`
    /// four cards with at most a singleton were 1,438 boards, +1,698 plain
    /// / +40 PD IMPs, and four with a doubleton 3,071, -800 / -5,777.
    pub advance_one_level_four_support: Option<u8>,
    /// Fewest HCP for the four-card advance of
    /// [`advance_one_level_four_support`][Self::advance_one_level_four_support]
    ///
    /// **Default `9`** since 2026-12-21 (jdh8; `6` is the five-card
    /// advance's floor and the value before).  A/B
    /// `advance-one-level-four` (2026-12-20) split the four-card bid by HCP:
    /// 6–8 575 boards, +270 plain / −785 PD IMPs; 9–11 464, +461 / −243; 12+
    /// 180, +115 / −266.  `9` keeps the upper two bands and won plain 4/4
    /// on a fresh seed (`scripts/ab-advance-one-level-four-hcp.sh`).  Read only while that
    /// knob is on.
    pub advance_one_level_four_hcp: u8,
    /// Advance partner's overcall of their preempt in a new suit of our own
    ///
    /// **Default `Some(9)`** (flipped 2026-12-16: ladder vs BBA, plain win in
    /// all four cells, +0.0011 to +0.0014 IMPs/board, PD win in three and
    /// non-inferior in one; `Some(6)` is worse in every cell;
    /// `scripts/ab-three-level-new-suit.sh`).  `None` is the opt-out:
    /// [`advance_new_suit`][Self::advance_new_suit] reads only a simple
    /// overcall of a one-level opening, so over partner's overcall of a
    /// weak two or a three-level opening the advancer still raises or
    /// passes.  `Some(n)` bids a five-card or longer suit neither side has
    /// named at the cheapest level, two or three, on `n` HCP, when they
    /// opened `2♦`, `2♥`, `2♠` or three of a suit, partner overcalled in a
    /// suit below the four level and RHO passed (`P* (2♠) 3♦ -`).  Natural.
    /// `docs/ml-opt-out/three-level-new-suit.md`: at the anchor `cc2154cf`
    /// the net bids three of such a suit where the ladder passes on 365
    /// boards of 409,600, +591 plain / +573 PD IMPs.
    pub preempt_advance_new_suit: Option<u8>,
    /// Bid our own suit after doubling for takeout and hearing the advance
    ///
    /// **Default `Some(15)`** (flipped 2026-12-16: ladder vs BBA, plain and PD
    /// win in all four cells, +0.0013 to +0.0018 IMPs/board, and a plain win
    /// over `Some(17)` in every cell; `scripts/ab-three-level-new-suit.sh`).
    /// `None` is the opt-out: the overcall rule stops at 16 points because stronger hands double
    /// first, but once partner has advanced it is closed (`we_have_not_bid`)
    /// and the doubler has no rule for the suit the double was hiding.
    /// `Some(n)` bids a five-card or longer suit neither side has named at
    /// the cheapest level, up to three, on `n` HCP, when our takeout double
    /// was our side's first action, LHO passed, partner advanced in a suit
    /// and RHO passed (`P* (1♠) X - 2♥ -`).  Natural, the classic hand too
    /// strong to overcall.  `docs/ml-opt-out/three-level-new-suit.md`: at
    /// the anchor `cc2154cf` the net bids three of such a suit where the
    /// ladder passes on 219 boards of 409,600, +484 plain / +395 PD IMPs;
    /// 17 HCP or more are 135 of them, +368 / +371.
    pub doubler_new_suit: Option<u8>,
    /// Bid our own suit after doubling for takeout once they have bid again
    ///
    /// **Default `Some(17)`** (flipped 2026-12-30, jdh8; `None` until then).
    /// With [`doubler_new_suit_contested_major_double`][Self::doubler_new_suit_contested_major_double]
    /// it won plain 4/4 on the ladder against BBA in A/B
    /// `doubler-new-suit-contested-major` (+0.0015, +0.0016, +0.0009,
    /// +0.0009 IMPs/board at none, ns, ew, both; PD no loss).
    /// [`doubler_new_suit`][Self::doubler_new_suit] needs both opponents
    /// silent after the double.  Once either bids, the doubler's suit falls
    /// to the overcall rule while partner has only passed, and that rule
    /// stops at [`overcall_ceiling`][Self::overcall_ceiling]: a hand that
    /// doubled as too strong to overcall cannot name its suit, so it doubles
    /// again or passes.  `Some(n)` bids a five-card or longer suit neither
    /// side has named at the cheapest level, up to three, on `n` points
    /// (length included, the overcall rule's count; 17 is the first hand the
    /// default ceiling sends to the double), when our takeout double of
    /// their suit bid was our side's first action, they had bid no notrump
    /// before it, nobody has doubled or redoubled since, and either LHO bid
    /// and partner passed (`P* (1♠) X (2♠) - - 3♦`) or partner bid another
    /// suit and an opponent bid (`P* (1♠) X - 2♣ (2♠) 3♦`,
    /// `P* (1♠) X (2♠) 3♣ - 3♦`).  Partner's pass over LHO's pass is a
    /// penalty pass and is not this rule.  Natural, with no reading of its
    /// own.  `docs/ml-opt-out/fourth-seat-overcalls.md`: in A/B
    /// `overcall-ceiling` the 18-point ceiling gains only where the
    /// 16-point ladder's doubler does not bid a suit at its second turn.
    pub doubler_new_suit_contested: Option<u8>,
    /// Keep the second double, not
    /// [`doubler_new_suit_contested`][Self::doubler_new_suit_contested],
    /// with four cards in an unbid major
    ///
    /// **Default `true`** (flipped 2026-12-30 with the rule, jdh8; `false`
    /// until then).  `true` withholds
    /// that rule's bid of a suit when the hand holds four or more cards in
    /// another major neither side has bid: `AQ32.4.AKJ95.KQ9` over
    /// `P* (1♥) X (2♥) - -` does not bid `3♦`.  The mainstream preference.
    /// In A/B `doubler-new-suit-contested` it was the one class of the rule
    /// that lost plain in every cell (2,537 board-cells, -3,155 +-1,276
    /// IMPs; the rest +8,064 +-2,534), post hoc on that seed; on the fresh
    /// seed of A/B `doubler-new-suit-contested-major` the gate was flat on
    /// plain (2,421 board-cells, +236 IMPs) and won PD 4/4 (+2,783).
    /// `docs/ml-opt-out/fourth-seat-overcalls.md`.
    pub doubler_new_suit_contested_major_double: bool,
    /// Fewest cards in the suit
    /// [`doubler_new_suit_contested`][Self::doubler_new_suit_contested] bids
    ///
    /// **Default `5`** (byte-identical).  In A/B
    /// `doubler-new-suit-contested` six-card and longer suits carried the
    /// gain (3,993 board-cells, +4,456 +-1,596 plain IMPs) and five-card
    /// suits were flat (9,836, +453 +-2,358): post hoc on that seed.
    pub doubler_new_suit_contested_length: u8,
    /// Bid our own suit after doubling for takeout once partner has advanced
    /// in notrump
    ///
    /// **Default `None`** (byte-identical; A/B owed,
    /// `scripts/ab-doubler-new-suit-over-notrump.sh`).
    /// [`doubler_new_suit`][Self::doubler_new_suit] needs a suit advance, so
    /// over `P* (1♣) X - 1NT -` the hand that doubled as too strong to
    /// overcall has no rule and passes `1NT`.  `Some(n)` bids a five-card or
    /// longer suit they have not named at the cheapest level on `n` HCP,
    /// when our takeout double of their one-level suit bid was our side's
    /// first action, they had bid no notrump before it, LHO passed, partner
    /// advanced `1NT` or `2NT` and RHO passed.  Natural and forcing to game
    /// (jdh8, 2026-12-30): the doubler's suit is non-forcing only over a
    /// negative advance, the cheapest suit bid that may be a bust, and a
    /// notrump advance is not one.  It carries its reading and its answer:
    /// the walk reads the suit as five cards on `n` points, every seat's,
    /// and the advancer bids `4M` on three cards, else `3NT`.  Born on a
    /// table report (2026-12-30):
    /// the advancer passed `2♠` holding `653.J92.QJ85.A98`, reading the
    /// doubler as twelve points and four spades.
    /// `docs/ml-opt-out/fourth-seat-overcalls.md`.
    pub doubler_new_suit_over_notrump: Option<u8>,
    /// Return to our six-card suit over partner's new-suit advance of our
    /// overcall of their preempt
    ///
    /// **Default `Some(2)`** (flipped 2026-12-17: ladder vs BBA, plain win in
    /// all four cells, +0.0001 to +0.0004 IMPs/board, PD win in three and
    /// non-inferior in one; the whole gain is `Some(1)`'s, the doubleton
    /// step is flat; `scripts/ab-preempt-advance-rebid.sh`).  `None` is the
    /// opt-out: the advance
    /// ([`preempt_advance_new_suit`][Self::preempt_advance_new_suit]) is
    /// natural and not forcing, and the overcaller has rules to raise it or
    /// to bid a game, none to correct a misfit.  `Some(n)` rebids our
    /// overcall suit at the cheapest level, three or four, on six cards
    /// with at most `n` cards in partner's suit, when they opened `2♦`,
    /// `2♥`, `2♠` or three of a suit, we overcalled in a suit, partner
    /// advanced in a new suit and both opponents passed
    /// (`P* (2♠) 3♣ - 3♥ -`).  Natural; a repeated suit already reads as
    /// six.  `docs/ml-opt-out/three-level-new-suit.md`: in the A/B that
    /// shipped the advance the overcaller passed it with six cards and at
    /// most a doubleton on 513 boards of 3,276,800, -1,336 plain / -2,187
    /// PD IMPs against playing the overcall.
    pub preempt_advance_rebid: Option<u8>,
    /// Overcall a major at the four level over their four-level suit bid
    ///
    /// **Default `Some(10)`** (jdh8, 2026-12-15; `None` under
    /// `nondefault`).  `None` is the ladder as it was: the overcall rule
    /// stops at the three level, so a hand that has not bid passes
    /// `AKJ6532.J.A7.Q42` over `(4♥)`.  `Some(p)` bids `4♥` or `4♠` at
    /// the cheapest level on `p` points and six cards when our side has
    /// not bid (partner's double is not a bid) and their four-level suit
    /// bid is live and undoubled: `P* (4♥) 4♠`, `P* (1♥) - (4♥) 4♠`,
    /// `P* (4♣) - - 4♥`.  Natural and to play, with no upper limit; it
    /// outranks the high-level double.  Not over `(3♠)`, where `4♥` is
    /// the cheapest bid too: the trace found little there.
    /// `docs/ml-opt-out/four-level-overcall.md`: at the anchor `7b8296d9`
    /// the net bids such a major where the ladder passes or doubles on
    /// 348 boards of 409,600, +1,337 plain / +878 PD IMPs.  Measured on
    /// the ladder arm against BBA with the five-card widening at one:
    /// plain +0.0044 / +0.0021 / +0.0068 / +0.0042 IMPs a board at none /
    /// ns / ew / both, PD +0.0027 / +0.0003 / +0.0041 / +0.0018.
    pub four_level_overcall: Option<u8>,
    /// HCP for a simple three-level overcall on six cards over RHO's
    /// two-level response
    ///
    /// **Default `Some(9)`** since 2026-12-19 (jdh8): it won 4/4 on plain DD
    /// vs BBA (+0.0008 to +0.0012 IMPs/board, perfect defense a win or
    /// non-inferior, `scripts/ab-three-level-overcall.sh`).  `None` is the
    /// opt-out: the overcall rule asks 13 points at the three level.
    /// `Some(n)` bids
    /// a six-card suit they have not bid on `n` HCP, up to 16 points, when
    /// three is the cheapest level, they opened at the one level, RHO
    /// responded in a suit at the two level and our side has only passed
    /// (`P* (1♠) - (2♠) 3♦`, `P* (1♥) - (2♦) 3♣`).
    /// `docs/ml-opt-out/fourth-seat-overcalls.md`: at the anchor `3b7459de`
    /// the net makes a simple three-level overcall over RHO's two-level bid
    /// where the ladder passes on 209 boards of 409,600, +330 plain / +324
    /// PD IMPs; six cards or more on 9-12 HCP are 130 of them, +224 / +211.
    pub three_level_overcall_six: Option<u8>,
    /// Cards for a weak jump overcall to three over RHO's two-level
    /// response
    ///
    /// **Default `Some(6)`** since 2026-12-21 (jdh8): over `Some(7)` it won
    /// 4/4 on plain DD vs BBA (+0.0003 to +0.0008 IMPs/board, perfect
    /// defense a win or non-inferior, `scripts/ab-three-level-jump-six.sh`).
    /// `Some(7)` was the default from 2026-12-19 (4/4 plain,
    /// `scripts/ab-three-level-overcall.sh`), when six cards lost plain at
    /// ns, on the jump over their `1NT` opening.  `None` is no
    /// jump: the hand short of the two-level overcall's 10 points passes.
    /// `Some(n)` jumps to three of a suit of `n` cards they have
    /// not bid on fewer than 10 points, in the same seat
    /// (`P* (1♦) - (2♣) 3♥`, `P* (1NT) - (2♣) 3♠`).  Over their `1NT`
    /// opening it takes the larger of `n` and seven cards: the six-card
    /// jump lost there (1,765 boards, -2,639 plain / -4,190 PD IMPs) and
    /// gained over a suit opening (4,421, +2,740 / +806), which
    /// `scripts/ab-three-level-jump-six.sh` measured alone.  Preemptive.  In the
    /// same trace the net jumps to three where the ladder passes on 146
    /// boards, +282 plain / +249 PD IMPs: seven cards or more 101, +157 /
    /// +141, six cards 44, +139 / +123.
    pub three_level_jump_overcall: Option<u8>,
    /// No point ceiling for the two-level overcall over RHO's `1NT`
    /// response
    ///
    /// **Default `false`** (A/B owed,
    /// `scripts/ab-strong-overcall-over-notrump.sh`): the overcall rule
    /// stops at 16 points because stronger hands double first, but the
    /// takeout double needs their live bid in a suit, so over `(1x) - (1NT)`
    /// the strong hand has no call.  `true` overcalls a five-card suit at
    /// the two level on 17 points or more when they opened one of a suit,
    /// RHO responded `1NT` and our side has only passed
    /// (`P* (1♠) - (1NT) 2♦`).  `docs/ml-opt-out/fourth-seat-overcalls.md`:
    /// at the anchor `3b7459de` the net bids a suit there on 15 HCP or more
    /// where the ladder passes on 77 boards of 409,600, +331 plain / +291
    /// PD IMPs, and doubles on 70 more, +139 / +232.
    pub strong_overcall_over_notrump: bool,
    /// Most points for a simple overcall, above which the hand doubles first
    ///
    /// **Default `16`** (byte-identical; A/B owed,
    /// `scripts/ab-overcall-ceiling.sh`).  The overcall rule bids a
    /// five-card suit at the one, two or three level on its floor (8, 10,
    /// 13) to 16 points, and a hand above that falls to the strong takeout
    /// double.  Length counts toward points, so 15 HCP and a six-card suit
    /// is already too strong.  A larger `n` overcalls up to `n` points
    /// (`(1♦) - (1♠) 2♥` on `K6.AKQJ65.9.Q854`), capped at 20; the double
    /// keeps the hands above it.  Natural, with no reading of its own:
    /// partner still advances as if facing 16 at most.
    /// `docs/ml-opt-out/fourth-seat-overcalls.md`: at the anchor `4f8f485a`
    /// the net bids a new suit as our side's first action where the ladder
    /// doubles on 688 boards of 409,600, +1,213 plain / +1,281 PD IMPs
    /// (15 to 17 HCP 527 of them, +1,062 / +1,099).
    pub overcall_ceiling: u8,
    /// The [`overcall_ceiling`][Self::overcall_ceiling] once they opened at
    /// the two level or higher
    ///
    /// **Default `None`** (byte-identical; A/B owed,
    /// `scripts/ab-overcall-ceiling-over-preempt.sh`): one ceiling for every
    /// opening.  `Some(n)` caps the overcall at `n` points when their
    /// opening was not a one-level bid, so a raised ceiling can be kept to
    /// their one-level openings (`overcall_ceiling = 18` with `Some(16)`:
    /// `(1♦) - (1♠) 2♥` on 18 points, but `(2♥) - - X`).  Post hoc from A/B
    /// `overcall-ceiling` (`docs/ml-opt-out/fourth-seat-overcalls.md`):
    /// where ceiling 20 bids a suit and 16 doubles, it gains +11,095 plain
    /// IMPs on 10,534 boards over their one-level openings and loses 5,206
    /// on 2,325 and 4,096 on 2,777 over their two- and three-level ones.
    pub overcall_ceiling_over_preempt: Option<u8>,
    /// HCP for a natural notrump advance of partner's two- or three-level
    /// overcall
    ///
    /// **Default `None`** (byte-identical; A/B owed,
    /// `scripts/ab-overcall-notrump-advance.sh`): the ladder advances an
    /// overcall by raising, in a new suit or with the cue, so a hand with
    /// values, their suit stopped and no fit passes, and a strong overcall
    /// ([`overcall_ceiling`][Self::overcall_ceiling] above 16) is passed
    /// out below game.  `Some(n)` bids notrump when they opened in a suit,
    /// partner's non-jump suit bid at the two or three level is our side's
    /// only action, RHO passed, we stop every suit they bid and hold at
    /// most two cards in partner's major (any number in a minor): over a
    /// two-level overcall `2NT` on `n` to `n + 4` HCP and `3NT` on `n + 5`;
    /// over a three-level overcall `3NT` on `n + 2`
    /// (`(1♥) - - 2♦ - 2NT` on `AKJT.9842.63.Q82`).  Natural and not
    /// forcing.  The overcaller answers `2NT` with `3NT` on 15 points, three
    /// of a six-card suit below that, and passes otherwise.
    /// `docs/ml-opt-out/fourth-seat-overcalls.md`: in the first two cells of
    /// A/B `overcall-ceiling` the 18-point overcall is passed out on 2,193
    /// boards of 3,276,800, -1,156 plain IMPs; partner holds 8 HCP or more
    /// on 586 of them, -2,033.
    pub overcall_notrump_advance: Option<u8>,
    /// HCP for a vulnerable two-level overcall on five cards over RHO's
    /// one-level response
    ///
    /// **Default `Some(14)`** since 2026-12-21 (jdh8): it won plain DD and
    /// perfect defense vs BBA in both vulnerable cells (+0.0029 / +0.0040
    /// plain, +0.0120 / +0.0137 PD at ns / both), and letting 12 and 13
    /// HCP bid did not (`scripts/ab-sandwich-overcall.sh`).  `None`: the
    /// overcall rule's 10 points bid any five-card suit.  `Some(n)`
    /// makes a suit of exactly five cards need `n` HCP at the two level
    /// when we are vulnerable, they opened at the one level, RHO responded
    /// at the one level and our side has only passed
    /// (`P* (1♦) - (1♥) 2♣`, `P* (1♠) - (1NT) 2♥`); six cards keep the
    /// rule.  `docs/ml-opt-out/fourth-seat-overcalls.md`: at the anchor
    /// `34b72969` the ladder makes this overcall on five cards where the
    /// net passes on 1,763 vulnerable boards of 204,800, -1,148 plain /
    /// -3,982 PD IMPs for the ladder; not vulnerable the same bids gain
    /// plain (1,500 boards, +482 / -1,617).  The net itself bids 3 of
    /// 3,317 such hands on 10 HCP or fewer, 188 of 2,690 on 11-13 and 463
    /// of 693 on 14 or more.
    pub sandwich_overcall_five_vulnerable: Option<u8>,
    /// Cards of our own to raise partner's two-level overcall to three
    /// over RHO's two of the opening suit
    ///
    /// **Default `Some(3)`** since 2026-12-23 (jdh8): four cards and the
    /// step to three each won plain DD vs BBA in all four cells (`Some(3)`
    /// against `None` +0.0028 to +0.0043 IMPs/board, perfect defense
    /// +0.0013 to +0.0037, `scripts/ab-overcall-raise-over-raise.sh`).
    /// `None`: the point-count raise asks 10 points and passes the rest.
    /// `Some(n)` bids three of partner's suit on `n` cards of it, whatever
    /// the points, when they opened a suit at the one level, partner's
    /// two-level overcall is our side's only action and RHO bid two of the
    /// opening suit, as responder's raise (`P* (1♠) 2♥ (2♠) 3♥`).  Over
    /// opener's rebid (`P* (1♠) - (1NT) 2♥ (2♠) 3♥`) the count is
    /// [`overcall_raise_over_rebid`][Self::overcall_raise_over_rebid]
    /// instead.  RHO's new suit is left alone.  `docs/ml-opt-out/overcall-raise-fit.md`: at the anchor
    /// `f2627ded` the net makes this raise where the ladder passes on 302
    /// boards of 409,600 with four cards (+825 plain / +841 PD IMPs for the
    /// net) and 286 with three (+463 / +440).
    pub overcall_raise_over_raise: Option<u8>,
    /// Cards of our own for the same raise when RHO's two of the opening
    /// suit is opener's rebid, partner having overcalled in fourth or
    /// balancing seat (`P* (1♠) - (1NT) 2♥ (2♠) 3♥`)
    ///
    /// **Default `Some(4)`** since 2026-12-23 (jdh8).  Inert while
    /// [`overcall_raise_over_raise`][Self::overcall_raise_over_raise] is
    /// `None`.  `None` never makes this raise; `Some(3)` is the form
    /// measured and shipped earlier the same day.  On that A/B's boards
    /// (ladder vs BBA, 819,200 a cell, four cells) the three-card raise
    /// over opener's rebid is flat on plain DD and loses to perfect defense
    /// (1,105 boards, +101 / -903 IMPs) while four cards or more gain on
    /// both (669 boards, +631 / +371).
    /// `docs/ml-opt-out/overcall-raise-fit.md`.
    pub overcall_raise_over_rebid: Option<u8>,
    /// Cards of our own to raise partner's overcall at the cheapest level
    /// over RHO's cue-bid of it
    ///
    /// **Default `None`** (A/B `overcall-raise-over-cue`, read 2026-12-24:
    /// four cards at both levels lose plain DD in three cells of four; the
    /// narrowed form is owed `scripts/ab-overcall-raise-over-cue-three.sh`):
    /// every raise rule asks that they have not bid the suit.  `Some(n)`
    /// bids three of the suit on `n` cards of it, whatever the points (four
    /// of it takes
    /// [`overcall_raise_over_cue_four`][Self::overcall_raise_over_cue_four]
    /// cards), when they opened, partner overcalled a
    /// suit directly at the one or two level and RHO bid the same suit one
    /// level higher (`P* (1♥) 1♠ (2♠) 3♠`, `(1♠) 2♥ (3♥) 4♥`).
    /// `docs/ml-opt-out/overcall-raise-fit.md`: at the anchor `1a11529b`
    /// the net makes this raise where the ladder passes on 196 boards of
    /// 409,600, +588 plain / +403 PD IMPs for the net; four cards are 128
    /// of them (+341 / +231) and five or more 62 (+179 / +109).
    pub overcall_raise_over_cue: Option<u8>,
    /// Cards of our own for the four-level form of
    /// [`overcall_raise_over_cue`][Self::overcall_raise_over_cue], the raise
    /// of partner's two-level overcall over RHO's three-level cue-bid
    ///
    /// **Default `Some(5)`**, inert while
    /// [`overcall_raise_over_cue`][Self::overcall_raise_over_cue] is `None`.
    /// `None` never raises to four; `Some(4)` with the parent at `Some(4)` is
    /// the form A/B `overcall-raise-over-cue` measured.  There (ladder vs
    /// BBA, 1,638,400 boards a cell, four cells) the four-card raise to four
    /// was 4,439 boards, -8,949 plain / -11,524 PD IMPs, doubled where they
    /// would have stopped in a partscore or `3NT`, and five or more cards
    /// 632 boards, +380 / +35.  `docs/ml-opt-out/overcall-raise-fit.md`.
    pub overcall_raise_over_cue_four: Option<u8>,
    /// Cards of our own to raise partner's two-level overcall of their weak
    /// two to three over RHO's raise
    ///
    /// **Default `Some(4)`** since 2026-12-24 (jdh8): four cards won plain
    /// DD vs BBA in all four cells (+0.0005 / +0.0002 / +0.0004 / +0.0001
    /// IMPs/board at none / ns / ew / both, perfect defense +0.0002 /
    /// -0.0001 / +0.0001 / -0.0002, a recorded loss at both;
    /// `scripts/ab-overcall-raise-over-weak-two-raise.sh`); three cards won
    /// plain only where we are not vulnerable and lost perfect defense
    /// where we are.  `None`: the point-count
    /// raise asks 10 points and passes the rest.  `Some(n)` bids three of
    /// partner's suit on `n` cards of it, whatever the points, when they
    /// opened `2♦`, `2♥` or `2♠`, partner's two-level overcall is our
    /// side's only action and RHO raised the opening to three
    /// (`P* (2♦) 2♠ (3♦) 3♠`).
    /// [`overcall_raise_over_raise`][Self::overcall_raise_over_raise] is
    /// the same raise a level lower.
    /// `docs/ml-opt-out/overcall-raise-fit.md`: at the anchor `1a11529b`
    /// the net makes this raise where the ladder passes on 119 boards of
    /// 409,600, +381 plain / +207 PD IMPs for the net; three cards are 67
    /// of them (+253 / +169) and four 50 (+126 / +44).
    pub overcall_raise_over_weak_two_raise: Option<u8>,
    /// Cards of our own to raise partner's major-suit overcall to four
    /// over RHO's four-level bid
    ///
    /// **Default `Some(4)`** since 2026-12-26 (jdh8), under the HCP floor
    /// [`overcall_raise_over_four_hcp`][Self::overcall_raise_over_four_hcp]
    /// at 7: the pair scored plain DD vs BBA +0.0011 / +0.0003 / +0.0017 /
    /// +0.0010 IMPs/board at none / ns / ew / both (perfect defense +0.0007
    /// / -0.0002 / +0.0010 / +0.0004), a win in three cells and
    /// non-inferior at ns (`scripts/ab-overcall-raise-over-four-hcp.sh`).
    /// Without the floor `Some(4)` won only where we are not vulnerable
    /// (+0.0007 / -0.0012 / +0.0019 / -0.0002; the loss was the raise on 0
    /// to 6 HCP doubled in four of the major), and `Some(3)` lost.
    /// `None`: the point-count raise to
    /// four asks 13 points and the known fit
    /// ([`game_level_fit`][Self::game_level_fit]) ten trumps over their
    /// game only.  `Some(n)` bids four of partner's major on `n` cards of
    /// it, whatever the points, when they opened, partner's bid of the
    /// major below the four level is our side's only action, RHO bid a
    /// suit at the four level and four of the major is still open
    /// (`P* (1♥) 1♠ (4♥) 4♠`, `(1♦) 2♥ (4♦) 4♥`).
    /// `docs/ml-opt-out/overcall-raise-fit.md`: at the anchor `1a11529b`
    /// the net makes this raise where the ladder passes on 126 boards of
    /// 409,600, +630 plain / +477 PD IMPs for the net; three cards are 35
    /// of them (+253 / +220), four 66 (+293 / +219) and five or more 23
    /// (+94 / +59).
    pub overcall_raise_over_four: Option<u8>,
    /// HCP floor for the raise of
    /// [`overcall_raise_over_four`][Self::overcall_raise_over_four]
    ///
    /// **Default `7`** since 2026-12-26 (jdh8), inert while that knob is
    /// `None`; `0` is no floor.  A hand with fewer HCP keeps the old call.
    /// In A/B `overcall-raise-over-four` (ladder vs BBA, 1,638,400 boards a
    /// cell, four cells) the four-card raise on 0 to 6 HCP was 2,784
    /// boards, -4,615 plain / -6,068 PD IMPs, and on 7 HCP or more 2,610
    /// boards, +6,349 / +3,872: a post-hoc slice that A/B
    /// `overcall-raise-over-four-hcp` replicated on a fresh seed (the floor
    /// at 7 against none: +4,561 +-1,602 / +5,764 +-1,618 IMPs pooled, a
    /// plain win at none, ns and both and -0.0002 +-0.0003 IMPs/board at
    /// ew; `scripts/ab-overcall-raise-over-four-hcp.sh`).  It is also the
    /// floor of [`overcall_raise_to_five`][Self::overcall_raise_to_five].
    /// `docs/ml-opt-out/overcall-raise-fit.md`.
    pub overcall_raise_over_four_hcp: u8,
    /// Cards of our own to raise partner's overcall to five over RHO's
    /// four-level bid
    ///
    /// **Default `None`** (authored 2026-12-26, A/B owed:
    /// `scripts/ab-overcall-raise-to-five.sh`).  `None`: the known fit
    /// ([`game_level_fit`][Self::game_level_fit]) asks eleven trumps for
    /// the five level.  `Some(n)` bids five of partner's suit, a major or a
    /// minor, on `n` cards of it and
    /// [`overcall_raise_over_four_hcp`][Self::overcall_raise_over_four_hcp]
    /// HCP, in the seat of
    /// [`overcall_raise_over_four`][Self::overcall_raise_over_four] when
    /// four of the suit is gone (`(1♠) 2♥ (4♠) 5♥`, `(2♠) 3♣ (4♠) 5♣`).
    /// `docs/ml-opt-out/overcall-raise-fit.md`: at the anchor `4b21316e`
    /// the net makes this raise where the ladder passes on 66 boards of
    /// 409,600, +189 plain / +153 PD IMPs for the net; a minor is 38 of
    /// them (+172 / +156) and a major 28 (+17 / -3), four cards 44 (+128 /
    /// +79) and five or more 20 (+61 / +75).
    pub overcall_raise_to_five: Option<u8>,
    /// Length of opener's own suit to rebid it at the two level over
    /// responder's free `1NT`
    ///
    /// **Default `Some(6)`** since 2026-12-23 (jdh8): it won plain DD and
    /// perfect defense vs BBA in all four cells (+0.0003 to +0.0008 plain,
    /// +0.0006 to +0.0011 PD IMPs/board,
    /// `scripts/ab-free-notrump-rebid.sh`).  `None`: opener passes `1NT` on
    /// every unbalanced minimum.  `Some(n)` rebids
    /// two of the opened suit on `n` cards of it after
    /// `1x (1y) 1NT -`.  `docs/ml-opt-out/free-notrump-rebid.md`: at the
    /// anchor `f2627ded` the net rebids a six-card suit where the ladder
    /// passes on 195 boards of 409,600, +205 plain / +418 PD IMPs for the
    /// net.
    pub free_notrump_suit_rebid: Option<u8>,
    /// HCP floor for opener's takeout double of their two-level bid over
    /// responder's free `1NT`
    ///
    /// **Default `None`** (opt-in, unmeasured; A/B
    /// `scripts/ab-free-notrump-double.sh` queued for the week of
    /// 2027-01-01).  `None`: the generic takeout double, 12 HCP with at
    /// most three cards in their suits.  `Some(n)` demands `n` HCP of
    /// either generic takeout double after `P* 1x (1y) 1NT (2z)`: partner
    /// has limited the hand to 6-10 with their suit stopped, so a minimum
    /// opening has nothing to ask.  `docs/ml-opt-out/free-notrump-rebid.md`:
    /// at the anchor `4f8f485a` the ladder doubles there on 12 to 14 HCP
    /// where the net passes on 150 boards of 409,600, -132 plain / -386 PD
    /// IMPs for the ladder, and where the net bids three of a minor on 80
    /// more, -115 / +6.
    pub free_notrump_double_floor: Option<u8>,
    /// Cards for a vulnerable two-level overcall of their `1NT` opening in
    /// the pass-out seat
    ///
    /// **Default `Some(6)`** since 2026-12-23 (jdh8): six cards won plain
    /// DD and perfect defense vs BBA in both vulnerable cells (+0.0003 and
    /// +0.0018 plain, +0.0055 and +0.0072 PD IMPs/board at ns and both,
    /// `scripts/ab-balancing-over-notrump.sh`); the step to seven lost
    /// plain at ns.  `None`: the overcall rule's 10 points bid any
    /// five-card suit.  `Some(n)`
    /// makes the two-level overcall need `n` cards when we are vulnerable
    /// and the auction is `P* (1NT) - -`.  Not vulnerable and the direct
    /// seat keep the rule.  `docs/ml-opt-out/fourth-seat-overcalls.md`: at
    /// the anchor `f2627ded` the ladder bids where the net passes on 383
    /// vulnerable boards of 204,800, -567 plain / -2,097 PD IMPs for the
    /// ladder (five cards 322 boards, -470 / -1,766; six 59, -86 / -305);
    /// not vulnerable the same bids gain plain (369 boards, +155 / -1,016).
    pub balancing_overcall_over_notrump_vulnerable: Option<u8>,
    /// Cards for a vulnerable two-level overcall in the pass-out seat over
    /// opener's `1NT` rebid
    ///
    /// **Default `None`** (opt-in, unmeasured; A/B
    /// `scripts/ab-balancing-over-notrump-rebid.sh` queued for the week of
    /// 2027-01-01).  `None`: the overcall rule's 10 points bid any
    /// five-card suit.  `Some(n)` makes the two-level overcall need `n`
    /// cards when we are vulnerable and the auction is
    /// `P* (1x) - (1y) - (1NT) - -`, the sibling of
    /// [`balancing_overcall_over_notrump_vulnerable`][Self::balancing_overcall_over_notrump_vulnerable]
    /// one round later.  `docs/ml-opt-out/fourth-seat-overcalls.md`: at the
    /// anchor `4f8f485a` the ladder bids a five-card suit there where the
    /// net passes on 210 vulnerable boards of 204,800, -242 plain / -845 PD
    /// IMPs for the ladder; not vulnerable the two floors agree.
    pub balancing_overcall_over_notrump_rebid_vulnerable: Option<u8>,
    /// HCP for the takeout double after their major-suit raise is passed
    /// round to us
    ///
    /// **Default `Some(11)`** since 2026-12-23 (jdh8): it won plain DD vs
    /// BBA where we are not vulnerable (+0.0007 and +0.0008 IMPs/board at
    /// none and ew) and was plain non-inferior where we are (+0.0001 and
    /// -0.0000 at ns and both, perfect defense -0.0005 there, a recorded
    /// loss; `scripts/ab-balancing-double-over-raise.sh`).  `None`: the
    /// shape double asks 12 HCP and bars a flat hand.  `Some(n)`
    /// doubles on `n` HCP with at most three cards in their major and
    /// three or more in each other suit after `P* (1M) - (2M) - -`, and
    /// the advancer of any double in that seat gives a king back as it
    /// does facing [`balancing_double`][Self::balancing_double].
    /// `docs/ml-opt-out/balancing-double.md`: at the anchor `f2627ded`
    /// the net doubles where the ladder passes on 155 boards of 409,600,
    /// +218 plain / +139 PD IMPs for the net; 95 are 4333.
    pub balancing_double_over_raise: Option<u8>,
    /// The advancer gives a king back facing the pass-out double of their
    /// raise
    ///
    /// **Default `true`**, byte-identical.  Facing a double after
    /// `P* (1M) - (2M) - -` with
    /// [`balancing_double_over_raise`][Self::balancing_double_over_raise] on,
    /// four of a major asks 14 points instead of 11 and `3NT` 16 HCP instead
    /// of 13.  `false` keeps the double and drops the give-back: the double
    /// starts one HCP under the shape double, so it borrows a point, not a
    /// king.  `docs/ml-opt-out/balancing-double.md`: the give-back alone cost
    /// `american()` 385 plain / 204 PD IMPs on 148 boards of 6,553,600.
    pub balancing_double_over_raise_give_back: bool,
    /// HCP for the takeout double after their weak two is passed round to
    /// us
    ///
    /// **Default `Some(10)`** since 2026-12-24 (jdh8): it won plain DD vs
    /// BBA in all four cells (+0.0016 / +0.0011 / +0.0015 / +0.0011
    /// IMPs/board at none / ns / ew / both, perfect defense -0.0001 /
    /// +0.0002 / -0.0006 / -0.0003, a recorded loss at ew;
    /// `scripts/ab-balancing-double-over-preempt.sh`).  `None`: the shape
    /// double
    /// asks 12 HCP.  `Some(n)` doubles on `n` HCP with at most two cards in
    /// their suit and three or more in each other suit after
    /// `P* (2♦) - -`, `(2♥) - -` or `(2♠) - -`, and the advancer of any
    /// double in that seat gives a king back as it does facing
    /// [`balancing_double`][Self::balancing_double].
    /// `docs/ml-opt-out/balancing-double.md`: at the anchor `1a11529b` the
    /// net doubles where the ladder passes on 185 boards of 409,600, +450
    /// plain / -46 PD IMPs for the net; 134 have this shape on 10 or 11
    /// HCP (+330 / -86).
    pub balancing_double_over_weak_two: Option<u8>,
    /// The advancer gives a king back in notrump facing the pass-out double
    /// of their weak two
    ///
    /// **Default `false`** since 2026-12-26 (jdh8): against `true` it
    /// scored +708 +-343 plain DD / +528 +-380 perfect-defense IMPs on 197
    /// boards on the ladder vs BBA, plain positive in every cell, and +136
    /// +-251 / -51 +-299 on 128 boards on `american()`, a wash and the
    /// recorded trade-off (`scripts/ab-weak-two-notrump-give-back.sh`).
    /// Facing a double after `P* (2♦) - -`, `(2♥) - -` or `(2♠) - -` with
    /// [`balancing_double_over_weak_two`][Self::balancing_double_over_weak_two]
    /// on, `true` makes `3NT` ask 16 HCP instead of 13.  `false` keeps the
    /// give-back on four of a major and drops it on `3NT`: under 16 the
    /// advancer has no notrump invitation and fell to a three-level minor.
    /// `docs/ml-opt-out/balancing-double.md`.
    pub balancing_double_over_weak_two_notrump_give_back: bool,
    /// HCP for the takeout double after their three-level opening is passed
    /// round to us
    ///
    /// **Default `Some(12)`** since 2026-12-25 (jdh8): with a void or
    /// singleton in their suit it won plain DD vs BBA in all four cells
    /// (+0.00033 / +0.00025 / +0.00034 / +0.00030 IMPs/board at none / ns /
    /// ew / both, perfect defense non-inferior in all four;
    /// `scripts/ab-balancing-double-over-three-short.sh`).  On any shape
    /// double 12 HCP had won plain in three cells of four and lost perfect
    /// defense in all four (A/B `balancing-double-over-preempt`).  `None`:
    /// [`three_level_double_floor`][Self::three_level_double_floor] binds
    /// in every seat.  `Some(n)` puts `n` in its place after
    /// `P* (3x) - -` on a hand with at most
    /// [`balancing_double_over_three_shortness`][Self::balancing_double_over_three_shortness]
    /// cards in their suit; the shape double's own 12 HCP still bind.
    /// `docs/ml-opt-out/balancing-double.md`: at the anchor `1a11529b` the
    /// net doubles there where the ladder passes on 100 boards of 409,600,
    /// +306 plain / +43 PD IMPs for the net; 58 are on 12 to 14 HCP (+218 /
    /// +34).
    pub balancing_double_over_three: Option<u8>,
    /// Most cards in their suit for the lighter double of
    /// [`balancing_double_over_three`][Self::balancing_double_over_three]
    ///
    /// **Default `1`**, inert while that knob is `None`.  A hand with more
    /// cards in their suit keeps
    /// [`three_level_double_floor`][Self::three_level_double_floor].  `2`
    /// is the form A/B `balancing-double-over-preempt` measured (ladder vs
    /// BBA, 1,638,400 boards a cell, four cells): there a void or singleton
    /// was 591 boards, +1,664 plain / -194 PD IMPs, and a doubleton 1,107
    /// boards, +465 / -3,555.  `docs/ml-opt-out/balancing-double.md`.
    pub balancing_double_over_three_shortness: u8,
    /// HCP for the direct double of their `4♥` or `4♠` opening
    ///
    /// **Default `Some(15)`** since 2026-12-26 (jdh8): it won plain DD vs
    /// BBA in all four cells (+0.00081 / +0.00013 / +0.00126 / +0.00033
    /// IMPs/board at none / ns / ew / both, perfect defense flat at -0.00003
    /// / -0.00006 / +0.00005 / -0.00005;
    /// `scripts/ab-four-major-opening-double.sh`); `Some(13)` was
    /// non-inferior at ns.  `None`: the takeout doubles stop
    /// at the three level and the penalty double of a four-level bid
    /// ([`high_level_double`][Self::high_level_double]) counts 19 HCP
    /// between our hand and what partner has shown, which is nothing yet.
    /// `Some(n)` doubles `P* (4♥)` or `P* (4♠)` in the direct seat on `n`
    /// HCP, whatever the shape; partner leaves it in, the advance of a
    /// double stopping at the three level.
    /// `docs/ml-opt-out/high-level-pass.md`: at the anchor `1a11529b` the
    /// net doubles there where the ladder passes on 76 boards of 409,600,
    /// +370 plain / +57 PD IMPs for the net, on 13 to 18 HCP; 56 of the
    /// doubles are passed out (+258 / +0).
    pub four_major_opening_double: Option<u8>,
    /// Most cards in LHO's suit for opener's reopening double of a
    /// one-level overcall
    ///
    /// **Default `Some(2)`** since 2026-12-26 (jdh8): it won plain DD vs
    /// BBA in all four cells (+0.00041 / +0.00046 / +0.00031 / +0.00036
    /// IMPs/board at none / ns / ew / both, perfect defense +0.00026 /
    /// +0.00032 / +0.00014 / +0.00020), and the doubleton over `Some(1)`
    /// lost plain in no cell (`scripts/ab-opener-reopening-double.sh`).
    /// `None`: opener's double of
    /// `1x (1y) - -` is the direct seat's takeout double, 12 HCP and the
    /// shape discipline that sends a 5-3-3-2 or 4-4-3-2 under 14 HCP to a
    /// pass.  `Some(n)` doubles there on any hand we opened with at most
    /// `n` cards in LHO's suit and three or more in each unbid suit.
    /// `docs/ml-opt-out/ladder-doubles.md`: at the anchor `1a11529b` the
    /// net doubles there where the ladder passes on 155 boards of 409,600,
    /// +319 plain / +201 PD IMPs for the net; a void or singleton with the
    /// unbid suits is 52 of them (+173 / +60), a doubleton 70 (+48 / +74).
    pub opener_reopening_double: Option<u8>,
    /// Most cards in LHO's suit for the same double of a two-level
    /// overcall
    ///
    /// **Default `None`** (authored 2026-12-26, A/B owed:
    /// `scripts/ab-opener-reopening-double-two.sh`).  `None`: opener's
    /// double of `1x (2y) - -` is the generic takeout double, 12 HCP under
    /// its shape discipline or 17 points.  `Some(n)` doubles there as
    /// [`opener_reopening_double`][Self::opener_reopening_double] does a
    /// level lower, a jump overcall included (`1♦ (2♠) - - X`).
    /// `docs/ml-opt-out/ladder-doubles.md`: at the anchor `4b21316e` the
    /// net doubles there where the ladder passes on 297 boards of 409,600,
    /// +166 plain / +134 PD IMPs for the net; a void or singleton with
    /// three cards in each unbid suit is 163 of them (+141 / +141), a
    /// doubleton with the same 77 (+18 / +53).
    pub opener_reopening_double_two: Option<u8>,
    /// HCP for opener's redouble when the opening is passed round to
    /// LHO's partner, who doubles
    ///
    /// **Default `Some(19)`** since 2026-12-23 (jdh8): it won plain DD vs
    /// BBA in all four cells on a fresh seed (+0.00012 to +0.00019
    /// IMPs/board, perfect defense -0.00003 to +0.00007,
    /// `scripts/ab-opener-redouble-19.sh`); `Some(18)` won three cells
    /// and was non-inferior in the fourth
    /// (`scripts/ab-opener-redouble.sh`).  `None`: opener passes the
    /// double.  `Some(n)` redoubles on `n` HCP after
    /// `1x - - (X)`, a suit opening.  `docs/ml-opt-out/ladder-doubles.md`:
    /// at the anchor `f2627ded` the net redoubles where the ladder passes
    /// on 89 boards of 409,600 on 18 HCP or more, +147 plain / +217 PD
    /// IMPs for the net.
    pub opener_redouble: Option<u8>,
    /// Raise partner's overcall of their `1NT` to three once RHO doubles it
    ///
    /// **Default `true`**, byte-identical: `(1NT) 2x (X)` is one more live
    /// bid to the point-count raise, so three-card support and 10 points
    /// bid three.  `false` passes there; the raise on the known fit
    /// ([`overcall_raise_fit`][Self::overcall_raise_fit]) and the 17-point
    /// raise stay.  `docs/ml-opt-out/overcall-raise-fit.md`: at the anchor
    /// `4b21316e` the ladder raises where the net passes on 126 boards of
    /// 409,600, +252 plain / +760 PD IMPs for the net.
    pub notrump_overcall_raise_doubled: bool,
    /// Double before the jump to `3NT` in the pass-out seat
    ///
    /// **Default `Some(2)`** (jdh8, 2026-12-27; `None` until then and
    /// under `nondefault`).  `None`: `P* (1x) - -` and `P* (2x) - -` jump
    /// to `3NT` whenever the game count or the trick evaluator says so, on
    /// 14 HCP and up.  `Some(1)` doubles first over their one of a major,
    /// `Some(2)` over their weak two in a major as well, when the hand
    /// would have bid `3NT` and holds a double: 17 HCP, or at most two
    /// cards in their suit with three or more in each other suit.  Their
    /// minor keeps `3NT`.
    /// `docs/ml-opt-out/balancing-double.md`: A/B
    /// `balancing-double-before-notrump` (ladder vs BBA, 1,638,400 boards a
    /// cell) won plain and PD in all four cells at `Some(2)`, +0.0006 /
    /// +0.0005 / +0.0008 / +0.0009 plain IMPs/board at none / ns / ew /
    /// both; `Some(1)` alone was non-inferior, not a win.
    pub balancing_double_before_notrump: Option<u8>,
    /// Most cards in their suit for the 17 HCP double before `3NT` over
    /// their one of a major
    ///
    /// **Default `None`**, byte-identical: over `P* (1M) - -` any 17 HCP
    /// hand that would bid `3NT` doubles first
    /// ([`balancing_double_before_notrump`][Self::balancing_double_before_notrump]).
    /// `Some(n)` keeps `3NT` on a hand with more than `n` cards in their
    /// suit; the shape double and the weak-two seat are untouched.
    /// `docs/ml-opt-out/balancing-double.md`: in A/B
    /// `balancing-double-before-notrump` the one-level double on four or
    /// more cards in their suit was 135 boards of 6,553,600, -306 plain /
    /// -137 PD IMPs.
    pub balancing_double_before_notrump_one_level_length: Option<u8>,
    /// HCP for the double once their one-level response is passed round to
    /// us
    ///
    /// **Default `Some(9)`** (jdh8, 2026-12-27; `None` until then and
    /// under `nondefault`).  `None`: `P* (1x) - (1y) - -` is passed out
    /// short of the direct seat's takeout double.  `Some(n)` doubles on
    /// `n` HCP with at most three cards in the suit they play and three or
    /// more in each unbid suit; advancer's jumps give back a king as
    /// facing [`balancing_double`][Self::balancing_double].
    /// `docs/ml-opt-out/balancing-double.md`: A/B
    /// `balancing-double-over-response` (ladder vs BBA, 1,638,400 boards a
    /// cell) won plain in all four cells at `Some(9)`, +0.0007 / +0.0005 /
    /// +0.0007 / +0.0004 IMPs/board at none / ns / ew / both, PD
    /// non-inferior; `Some(11)` won plain 4/4 as well.
    pub balancing_double_over_response: Option<u8>,
    /// What the four-card pass of partner's takeout double asks at the one
    /// level
    ///
    /// **Default [`OneLevelDefendPass::Length`]**, byte-identical.  Under
    /// [`settle_floor`][Self::settle_floor] advancer passes the double with
    /// four cards in their suit before bidding a suit of its own, so
    /// `AQJ9.6542.J9.KT9` defends `(1♦) - (1♥) - - X` on four small trumps
    /// once [`balancing_double_over_response`][Self::balancing_double_over_response]
    /// takes its game jump away.  The other variants ask more of the pass
    /// at the one level only.  `docs/ml-opt-out/balancing-double.md`: A/B
    /// `one-level-defend-pass` is queued.
    pub one_level_defend_pass: OneLevelDefendPass,
    /// Opener bids four of the major over RHO's four-level bid facing
    /// partner's cue raise
    ///
    /// **Default `true`** (jdh8, 2026-12-27; `false` until then): over
    /// `1♠ (2♣) 3♣ (4♣)` opener bids `4♠`: we opened one of a major,
    /// partner's only call is a bid in another strain that shows three
    /// cards in the major, and RHO's four-level suit bid is live.  `false`
    /// leaves the auction to the penalty double
    /// ([`high_level_double`][Self::high_level_double]), which fires
    /// whenever the count is there, and partner's cue showed most of it.
    /// `docs/ml-opt-out/high-level-pass.md`: A/B `cue-raise-game-over-four`
    /// (ladder vs BBA, 1,638,400 boards a cell) won plain and PD in all
    /// four cells, +0.0010 / +0.0010 / +0.0021 / +0.0015 plain IMPs/board
    /// at none / ns / ew / both.
    pub cue_raise_game_over_four: bool,
    /// HCP for raising partner's three-level major preference to game after
    /// our unusual `2NT`
    ///
    /// **Default `Some(12)`** (flipped 2026-12-29, jdh8; `None` passes
    /// partner's preference whatever our strength).  `Some(n)` bids four of
    /// the major on `n` HCP when they opened one of a suit, our `2NT`
    /// overcall is our only call, partner's three of a major they have not
    /// bid is his, RHO passed, and we hold five cards in that major and
    /// five in another suit (`(1♦) 2NT - 3♥ - 4♥` on `9.AQJT3.8.KQT985`).
    /// `docs/ml-opt-out/high-level-pass.md`: at the anchor `4f8f485a` the
    /// net raises there where the ladder passes on 49 boards of 409,600,
    /// +211 plain / +217 PD IMPs (48 of them on five cards; 12 or 13 HCP
    /// 12, +48 / +38; 14 or more 36, +156 / +172).  A/B
    /// `unusual-notrump-game-raise` (ladder vs BBA, 1,638,400 boards a
    /// cell) won plain and PD in all four cells at 12 HCP, +0.0004 /
    /// +0.0009 / +0.0005 / +0.0009 plain IMPs/board at none / ns / ew /
    /// both, and the 12 or 13 HCP step over 14 won 4/4 too.
    pub unusual_notrump_game_raise: Option<u8>,
    /// Let [`four_level_overcall`][Self::four_level_overcall] bid a
    /// five-card major
    ///
    /// **Default `Some(1)`** (jdh8, 2026-12-15; `None` under `nondefault`).
    /// `None` is six cards only.  `Some(n)` also bids five cards with
    /// at most `n` cards in the suit of their live bid, on the same
    /// points.  Nothing while `four_level_overcall` is `None`.
    pub four_level_overcall_five: Option<u8>,
    /// A points floor of its own for the five-card
    /// [`four_level_overcall`][Self::four_level_overcall]
    ///
    /// **Default `None`**: five cards need the six-card floor.  `Some(p)`
    /// makes the five-card overcall need `p` points; six cards keep
    /// `four_level_overcall`'s.  In that knob's A/B the five-card hands
    /// under 13 HCP lost when we were vulnerable
    /// (`docs/ml-opt-out/four-level-overcall.md`).
    pub four_level_overcall_five_points: Option<u8>,
    /// Let the weak jump to game fire in a suit the bidder named first
    ///
    /// **Default off** (flipped 2026-12-13; on, the behavior before the
    /// knob, lost plain DD and PD 4/4 in `scripts/ab-own-suit-jump.sh`).  The
    /// preemptive jump to game (five-card
    /// support, under 6 HCP) is the weak raise of partner's suit, but its
    /// test is "partner's last suit": once partner raises a suit we named,
    /// our own five cards count as support and a bust leaps to the four
    /// level.  Off, the jump needs partner to have named the suit first.
    /// `docs/ml-opt-out/free-advance.md`: the leap cost the free advance
    /// 2 to 3 plain IMPs a board, and against BBA it lost 2.2 plain IMPs a
    /// board on 5,441 boards of 3,276,800.
    pub own_suit_preemptive_jump: bool,
    /// Raise partner's minor to the four level on three-card support and 13
    /// points
    ///
    /// **Default off since 2026-12-10** (jdh8): the rung is for the majors
    /// only, since four of a minor is not game and over partner's own live
    /// `3m` it raises nobody's contract.  On, it is the raise ladder's top
    /// rung in every suit.  Off won plain and PD 4/4 vs BBA on the ladder
    /// (`scripts/ab-ladder-overbids.sh`) and on `american()`
    /// (`scripts/ab-default-flip-american.sh`).  `docs/ml-opt-out.md` §5: at the anchor
    /// `a8db8257` the ladder bids `4♣` or `4♦` where the net passes on 1,778
    /// boards of 409,600, +3,481 plain / +7,750 PD IMPs for the net, 1,102
    /// of them over partner's live three-level bid.
    pub four_level_minor_raise: bool,
    /// Make the natural notrump overcall over their notrump
    ///
    /// **Default off** since 2026-12-09 (jdh8): off won 4/4 on plain DD and
    /// on perfect defense vs BBA (+0.0013 to +0.0031 plain IMPs/board,
    /// `scripts/ab-ladder-overbids.sh`).  On, the overcall bids notrump at
    /// the cheapest level whatever they bid.  Off,
    /// the 15 to 18 balanced overcall needs them not to have bid notrump:
    /// `2NT` over their `1NT` shows nothing they did not already know and
    /// plays a level higher.  `docs/ml-opt-out.md` §5: at the anchor
    /// `a8db8257` the ladder bids `2NT` where the net passes on 337 boards of
    /// 409,600, +1,114 plain / +2,642 PD IMPs for the net, 217 of them over
    /// their live `1NT`.
    pub notrump_overcall_over_notrump: bool,
    /// Run from RHO's double of partner's artificial bid to a suit partner
    /// has shown
    ///
    /// **Default on** since 2026-12-09 (jdh8): it won 4/4 on plain DD and on
    /// perfect defense vs BBA (+0.0137 to +0.0195 plain IMPs/board,
    /// `scripts/ab-doubled-artificial-runout.sh`).  Off, the ladder passes
    /// the doubled bid out.  On, when RHO has just
    /// doubled partner's bid and the reading says the bid was not natural (a
    /// suit bid showing fewer than three cards there, or notrump at the two
    /// level or higher beside a shown five-card suit), we bid the cheapest
    /// level of the suit with the longest known fit among those partner has
    /// shown: a five-card suit on any holding, a four-card suit on a known
    /// seven-card fit.  Five cards of our own in the doubled suit sit.  The
    /// lane (`docs/ml-opt-out.md` §5, anchor `a8db8257`): Michaels and the
    /// unusual notrump doubled, a doubled Ogust answer, a doubled cue raise.
    /// The net bids a suit over RHO's double of partner's live bid where the
    /// ladder passes on 2,144 boards of 409,600, +9,003 plain / +6,996 PD
    /// IMPs for the net, natural bids included.
    pub doubled_artificial_runout: bool,
    /// Veto a floored suit bid nobody has the cards for — the **phantom-suit
    /// rail**
    ///
    /// **Default off**, under measurement.  On, `new_suit_gate` masks every
    /// suit bid the net ranks in a suit where we hold at most four cards and
    /// our length plus partner's *announced* minimum reaches at most five.  No
    /// eight-card fit can satisfy that, so the rail is "scoped off agreed fits"
    /// by the predicate itself, and it carries **no bid-identity term**: an
    /// artificial `2♠` must not make spades a suit we have bid, which is
    /// exactly the confusion `Context::we_bid`'s raw strain bits would
    /// introduce.
    ///
    /// The net cannot learn its way out of this one.  `features_v6` feeds it a
    /// we-bid-this-strain bit set for artificial calls too
    /// ([`push_context`][super::features]) and carries no alert column, so a
    /// conventional `2♠` and a natural one are the same input; repairing that
    /// is a retrain, and this rail is the output-side alternative.  Evidence:
    /// on the §N1-lia lia3 forensic the *default system's own* floor made such
    /// calls on 6,800 (none) / 3,844 (both) boards and lost 5.2 / 6.5 IMPs per
    /// fired.  Designed in `docs/ai-bidder/new-suit-veto.md`, measured by
    /// `scripts/ab-new-suit-veto.sh`.
    pub new_suit_veto: bool,
    /// Veto a floored suit pull of **their `3NT`** by a side that has only
    /// passed or doubled
    ///
    /// **Default on** since 2026-09-25: a win in every cell (plain DD
    /// +0.0081/+0.0102, PD +0.0152/+0.0175 IMPs/board none/both, single-dummy
    /// alike; 204,800 bd/vul, SEED_BASE 1790283934, `scripts/ab-3nt-pull-veto.sh`),
    /// firing on 0.12-0.13% of boards, all of them boards they open.
    /// `their_contract_gate` masks every
    /// suit bid of five cards or fewer when the opponents' last bid is `3NT`
    /// and our side has made no bid.  The v6 net under the default regime
    /// bids four of *their* suit over it with junk (`1♣ - 1♠ - 2NT - 3NT` 4♠
    /// on `532.Q74.T943.J63`) and pulls partner's double of it
    /// (`2NT - 3NT X -` 4♣ on `9832.A973.4.6543`); the wide-`1♣` regime slot
    /// happens to suppress it, which carried most of that knob's 2026-09-24
    /// A/B win.  Narrower than [`new_suit_veto`][Self::new_suit_veto], which
    /// was refuted in aggregate.
    pub their_3nt_pull_veto: bool,

    /// Mask our silent side's double over their `2NT` opening auction
    ///
    /// **Default on** since 2026-09-25: a win in every cell (plain DD
    /// +0.0143/+0.0177, PD +0.0159/+0.0199 IMPs/board none/both, single-dummy
    /// alike; 204,800 bd/vul, SEED_BASE 1790318091,
    /// `scripts/ab-2nt-double-veto.sh`), firing on 0.35% of boards, all of
    /// them boards they open.  Found by the 2026-09-20 shipping-arm decompose
    /// (`c3bb94a7`): the v6 floor doubled `2NT - 3NT` (738 boards, −6,171
    /// plain / −6,502 PD IMPs) and `2NT - 3♣` (640, −3,575 / −5,716) with
    /// 4–9 HCP junk, and BBA passed every one of them.  `their_2nt_gate`
    /// masks `X` whenever the opponents opened `2NT` and our side has made no
    /// bid; `Pass` and every bid survive.
    pub their_2nt_double_veto: bool,

    /// Also veto a floored `4NT` over **their `3NT`** unless we hold two
    /// five-card suits — the unusual-`4NT` arm of
    /// [`their_3nt_pull_veto`][Self::their_3nt_pull_veto]'s gate
    ///
    /// **Default on** since 2026-09-25: a win in every cell (plain DD
    /// +0.0035/+0.0045, PD +0.0041/+0.0053 IMPs/board none/both, single-dummy
    /// alike; 204,800 bd/vul, SEED_BASE 1790324543,
    /// `scripts/ab-3nt-unusual-veto.sh`), firing on 0.03–0.04% of boards at
    /// +11 to +13 IMPs each, all of them boards they open.  With suit
    /// pulls masked, the v6 net still bids `4NT` over their `3NT` with junk
    /// (`1♣ - 1♠ - 2NT - 3NT` 4NT on `T65.JT97.JT64.63`), partner reads it as
    /// the minors, and the 5-level contract goes for a number.  The 2026-09-20
    /// shipping-arm decompose (`c3bb94a7`) priced it at 85 boards, −939 plain /
    /// −1,194 PD IMPs over 409.6k, BBA passing every one; the 3NT-pull rail
    /// routes some masked `4♠` there too.  Same trigger as the pull rail
    /// (their last bid `3NT`, our side has made no bid), independent of it.
    pub their_3nt_unusual_veto: bool,

    /// Veto a floored suit pull of **their game** (`4♥`, `4♠`, `5♣`, `5♦`)
    /// into a suit we hold four cards or fewer in, by a side that has only
    /// passed or doubled
    ///
    /// **Default on** since 2026-09-26: a win in every cell (plain DD
    /// +0.0016/+0.0031, PD +0.0026/+0.0048 IMPs/board none/both, single-dummy
    /// alike; 204,800 bd/vul, SEED_BASE 1790405692,
    /// `scripts/ab-game-pull-veto.sh`), firing on 0.03–0.05% of boards, all of
    /// them boards they open.  Found by the R4 trace of the 2026-09-20 shipping-arm decompose (`c3bb94a7`):
    /// over their Smolen `1NT - 2♣ - 2♦ - 3♠ - 4♥` the v6 floor bids `4♠` on
    /// junk (`T87.65.J8542.873`) and goes for a number.  Every such pull of
    /// their game priced at 48 boards, −197 plain / −577 PD IMPs over 409.6k,
    /// BBA passing 48 of 50; the five-card and longer pulls are a wash or a
    /// gain, hence the cut.  The game sibling of
    /// [`their_3nt_pull_veto`][Self::their_3nt_pull_veto], sharing its gate.
    pub their_game_pull_veto: bool,

    /// Also veto a floored `4NT` over **their `2NT`** unless we hold two
    /// five-card suits — [`their_3nt_unusual_veto`][Self::their_3nt_unusual_veto]
    /// one level down
    ///
    /// **Default off** — measured a wash 2026-09-26 (plain DD +0.0003/+0.0000,
    /// PD +0.0003/+0.0000 IMPs/board none/both, every CI covering zero,
    /// single-dummy alike; 204,800 bd/vul, SEED_BASE 1790406670,
    /// `scripts/ab-2nt-unusual-veto.sh`), firing on 0.02% of boards: the
    /// masked `4NT` was sometimes an accidental obstruction.  Found by
    /// the R4 trace of the 2026-09-20 shipping-arm decompose (`c3bb94a7`): the
    /// v6 floor jumps to `4NT` over their `1♠ - 2NT` or `2M - 2NT` on a long
    /// minor (`762.96.9.KT98652` over `2♥ - 2NT`), partner reads the minors,
    /// and the 5-level contract goes for a number.  Priced at 123 boards,
    /// −446 plain / −498 PD IMPs over 409.6k; BBA passed 97, and its 21 `3♣`
    /// lost too.  Same trigger as the 3NT arm (their last bid, our side has
    /// made no bid), independent of it.
    pub their_2nt_unusual_veto: bool,

    /// Veto a floored two- or three-level **cue of their suit** on 8 HCP or
    /// fewer, by a side that has only passed after both opponents have bid
    ///
    /// **Default off** — measured a loss 2026-09-26 (plain DD −0.0037/−0.0009,
    /// PD −0.0011/+0.0028 IMPs/board none/both; the none plain cell and its
    /// single-dummy twin −0.0050 are significant; 204,800 bd/vul, SEED_BASE
    /// 1790407171, `scripts/ab-silent-cue-veto.sh`), firing on 0.36–0.38% of
    /// boards.  The masked mass flows to other junk (a doubled `3NT`), and a
    /// cue of *responder's* suit is often natural (`1♦ - 1♠` `2♠` on five) —
    /// the gate reads no length.  Found by
    /// the R5 trace of the 2026-09-20 shipping-arm decompose (`c3bb94a7`):
    /// over their 2/1 `1♠ - 2♦` the v6 floor cues `2♠` on junk
    /// (`65.Q9765.J6.KT74`), and the same shape recurs over `1♠ - 2♣`,
    /// `1♥ - 1♠ - 2♥` and Stayman.  Priced at 1,376 boards, −1,343 plain /
    /// −2,391 PD IMPs over 409.6k with BBA passing; on 8 HCP or fewer BBA
    /// matched our cue on 33 boards and passed or did something else on 2,471,
    /// while above it the cue is often BBA's call too — hence the HCP cut.
    pub silent_cue_veto: bool,

    /// Mask our silent side's **bids** over their `2NT` opening auction on
    /// 7 HCP or fewer — the bidding sibling of
    /// [`their_2nt_double_veto`][Self::their_2nt_double_veto]
    ///
    /// **Default on** since 2026-09-26: a win in every DD cell (plain DD
    /// +0.0010/+0.0011, PD +0.0020/+0.0021 IMPs/board none/both; single-dummy
    /// plain a wash at +0.0004/+0.0008, PD +0.0015/+0.0019; 204,800 bd/vul,
    /// SEED_BASE 1790409954, `scripts/ab-2nt-bid-veto.sh`), firing on 0.05% of
    /// boards, all of them boards they open.  Found by the R6 re-census of the 2026-09-26 shipping-arm decompose
    /// (`7e0bc648`), the one family left over the bar once the shipped rails
    /// masked theirs: over `2NT - 3♣ - 3♦` the v6 floor bids `3♥`, over
    /// `2NT - 3NT` `4♣`, on 0–7 HCP.  Priced at 201 boards, −976 plain /
    /// −1,250 PD IMPs over 409.6k; BBA passed 201 of the 213 boards where we
    /// acted on 7 HCP or fewer.  Shares `their_2nt_gate`'s trigger.
    pub their_2nt_bid_veto: bool,

    /// Mask our silent side's **short-suit** bids over their `2NT` opening
    /// auction: every suit bid on four cards or fewer, at any strength — the
    /// length sibling of [`their_2nt_bid_veto`][Self::their_2nt_bid_veto]
    ///
    /// **Default on** since 2026-11-15 on naturalness (a suit bid should show
    /// the suit), behind a non-inferiority proof vs BBA
    /// (`scripts/ab-2nt-short-bid-veto.sh`, 204,800 bd/cell, SEED_BASE
    /// 1794675113521988853, IMPs/board plain DD | PD, cells none / ns / ew /
    /// both): +0.0001 | +0.0001, −0.0000 | −0.0000, +0.0003 | +0.0003 (a win),
    /// −0.0000 | −0.0000, each ±0.0002–0.0003; single-dummy non-inferior in
    /// all eight pairs.  It moves the contract on 4–8 boards a cell.  Found
    /// by the R9 trace (2026-11-15, `docs/floor-rail-campaign.md`): at
    /// `(2NT) - (3♣)` the v6 floor's top call is `3♥` on a short suit
    /// (`T73.Q3.J74.AQ964`: `3♥` 8.90, `Pass` 8.09), 26 of 27 such bids over
    /// 204,800 boards holding fewer than five hearts.  The bid reads as five
    /// or more, so the Law-raise rail raised it to `4♥` doubled: 12 boards,
    /// −159 ±91 plain IMPs over the four cells of `scripts/ab-law-raise.sh`.
    /// Notrump bids, `X` and `Pass` are untouched.  Shares `their_2nt_gate`'s
    /// trigger.
    pub their_2nt_short_bid_veto: bool,

    /// Mask our silent side's **double** once their `1NT` auction reaches an
    /// invitation — the `X` half of the 1NT-invite rail
    ///
    /// **Default on** (shipped 2026-10-20 with
    /// [`their_nt_invite_bid_veto`][Self::their_nt_invite_bid_veto]).
    /// `scripts/ab-nt-invite-rail.sh` vs BBA, 196,608 accepted
    /// `--filter-1nt --wide-1nt` boards per cell, this rail alone: plain
    /// +0.0055 to +0.0070, PD +0.0013 to +0.0043 IMPs per accepted board, a
    /// `win | win` in every cell.  This
    /// reopens the floor-rail series (closed 2026-09-26) for this one family
    /// (jdh8 approved building it, 2026-10-19; `docs/floor-rail-campaign.md`).
    /// `their_nt_invite_gate` fires when the first bid of the auction is their
    /// `1NT` (any seat), every call our side has made is a pass, and their
    /// last bid is **responder's** `2NT` or three-level **true major raise**
    /// — a major below game that opener bid before
    /// (`(1NT) - (2♣) - (2♥) - (3♥)`).  The clauses are narrowed on purpose:
    /// responder repeating its own strain (`(1NT) - (2♦) - (2♥) - (3♦)`)
    /// shows a second suit or a slam try, a minor "raise"
    /// (`(1NT) - (2♣) - (2♦) - (3♦)`, of the Stayman denial) or a Stayman
    /// follow-up `3♣` is no invitation, and opener's calls (the `2NT` that
    /// completes `(1NT) - (2♠)`'s clubs transfer, a three-level accept) are
    /// not invitations either.  `3NT` and higher never fire.  Then `X` is
    /// masked; `Pass` and every bid survive.
    ///
    /// Evidence (the clean `--isolate-defense natural` forensic at
    /// `f8286a5a`, `none`): over such an invitation the v6 floor competes or
    /// doubles and goes for a number, while BBA passes at every prefix —
    /// the un-narrowed gate's 470 fired boards cost −0.0144 plain / −0.0117
    /// PD per accepted `--filter-1nt --wide-1nt` board (≈ −3.7 / −3.0 per
    /// 1,000 random deals); the narrowed gate keeps the four priced nodes
    /// (366 boards), the dropped ones netting ≈ 0.  The `X` nodes, per fired
    /// board plain/PD:
    /// `(1NT) - (2NT) - -` 78 bd −6.85/−1.37 and
    /// `(1NT) - (2♣) - (2♥) - (3♥)` 52 bd −10.4/−6.5.  Pass was the best
    /// surviving call on 56/56 sampled fired boards once the masked calls
    /// were removed.  Independent of
    /// [`their_nt_invite_bid_veto`][Self::their_nt_invite_bid_veto], which
    /// shares the gate.
    pub their_nt_invite_double_veto: bool,

    /// Mask our silent side's **suit bids of five cards or fewer** once their
    /// `1NT` auction reaches an invitation — the bidding half of the
    /// 1NT-invite rail
    ///
    /// **Default on** (shipped 2026-10-20).  `scripts/ab-nt-invite-rail.sh`,
    /// on top of the double veto (`dxb − dx`, paired, every cell `win` on
    /// plain, PD and SD-PD): plain +0.0081 to +0.0126, PD +0.0095 to +0.0151
    /// IMPs per accepted board; both rails against neither, plain +0.0151 to
    /// +0.0182 (≈ +0.004 per random deal).  Same
    /// trigger as
    /// [`their_nt_invite_double_veto`][Self::their_nt_invite_double_veto]
    /// (their `1NT` first, our side only passed, their last bid responder's
    /// `2NT` or three-level true major raise) and the same 2026-10-19 reopening
    /// of the floor-rail series.  Then every suit bid in a suit we hold five
    /// cards or fewer in is masked; `Pass`, notrump bids and suit bids of six
    /// cards or longer survive, so a distribution always exists.
    ///
    /// Evidence (same forensic): the bid nodes, per fired board plain/PD,
    /// `(1NT) - (2NT)` suit bid 160 bd −2.00/−2.92 and
    /// `(1NT) - (2♣) - (2♥) - (2NT) - -` `3♣` 76 bd −8.57/−9.97, BBA passing
    /// throughout.  The six-card cut keeps a real long-suit competition alive:
    /// a gate that reads no length re-spends the masked mass on other junk
    /// (`silent_cue_veto`'s loss).
    pub their_nt_invite_bid_veto: bool,

    /// Demote `Pass` under a raise of partner's overcall when we hold four or
    /// more trumps and the Law of Total Tricks covers the raise — the
    /// **Law-raise rail** of the learned floor
    ///
    /// `Some(0)` is **the default** (2026-11-14): the raise may reach the Law
    /// level.  `None` is off.  `Some(slack)` arms `law_raise_gate`: it fires when the opponents made
    /// the auction's first bid, we have only passed, partner's calls are
    /// passes and exactly one suit bid read as five or more cards, we hold
    /// four or more of that suit, and the net's top call is `Pass`.  The
    /// Law level is partner's promised length plus ours minus six; a raise
    /// qualifies at a level at most that less `slack`.  Then `Pass` and every
    /// call that outranks the net's best qualifying raise drop below it, so
    /// that raise is the answer and `Pass` stays finite.
    ///
    /// Evidence (2026-11-14 census, the boards where the reference acts and
    /// we pass at the floor on such a hand): 572 boards, −972 ±301 plain /
    /// −502 ±337 PD IMPs over 409.6k vs BBA at `b3ffe8ee`; 50 boards,
    /// −130 ±91 / −60 ±107 over 20k vs BEN at `f43436de`.  Three-card
    /// support is a plain wash and a PD gain for passing, and the same hand
    /// after our own opening is a wash, hence the four-card and
    /// they-opened clauses.  The net is nearly indifferent at these nodes
    /// (`(1♦) 2♠ (-)` on `KJ98.T98.853.KJ5`: `Pass` 8.90, `3♠` 8.81).
    ///
    /// Measured 2026-11-14 vs BBA (`scripts/ab-law-raise.sh`, 204,800 boards
    /// per cell, IMPs/board vs the rail off, plain DD | PD, cells none / ns /
    /// ew / both).  `Some(0)`: +0.0049 | +0.0007, +0.0021 | −0.0039,
    /// +0.0073 | +0.0020, +0.0042 | −0.0037: a plain win in every cell, a PD
    /// loss when we are vulnerable (recorded, not a veto: BBA's real doubles
    /// are already in plain).  `Some(1)`: +0.0014 | +0.0008,
    /// +0.0008 | −0.0002, +0.0022 | +0.0011, +0.0015 | +0.0002: a win in
    /// three cells, non-inferior at ns, no PD loss.  Single-dummy plain wins
    /// all eight pairs.  A BEN confirmation is owed.
    pub advance_law_raise: Option<u8>,
}

impl Default for InstinctProfile {
    /// The shipped floor agreements — see [`ReadingProfile::default`]
    fn default() -> Self {
        Self {
            inference_aware: true,
            one_nt_runout: true,
            runout_xx_min: 7,
            one_nt_runout_universal: true,
            unusual_2nt: Unusual2nt::Direct,
            penalize_escape_stack: false,
            penalize_escape_values: false,
            uvu_encircle: true,
            settle_floor: true,
            latch_style: LatchStyle::Penalty,
            advancer_xx_runout: true,
            xx_runout_rails: false,
            one_nt_runout_rails: true,
            nt_responder_game_floor: 9,
            suppress_nt_gf_over_double: true,
            correct_3nt_to_major: true,
            gambling_3nt_over_double: false,
            gambling_3nt_top_honors: 2,
            gambling_3nt_require_ace: true,
            preempt_4m_over_double: false,
            preempt_4m_floor: 5,
            preempt_4m_top_honors: 2,
            preempt_4m_require_ace: true,
            floor_slam_entry: 29,
            fit_sum_game: 31,
            accountant_floor: true,
            net_collar: false,
            competitive_accountant: true,
            competitive_pass_demotion: true,
            competitive_push_natural_only: true,
            fit_sum_support_read: false,
            nt_hcp_read: false,
            forcing_ceiling_read: true,
            two_over_one_slam_strength: true,
            keycard_minors: true,
            rein_advance_raise: true,
            redoubled_takeout_runout: true,
            second_double_floor: Some(18),
            reopening_double_floor: Some(15),
            two_level_double_floor: Some(15),
            wide_two_level_double_floor: Some(19),
            passed_opening_double_floor: Some(18),
            passed_opening_double_high_floor: None,
            passed_opening_double_high_floor_vulnerable: Some(20),
            passed_opening_double_high_floor_short: Some(1),
            passed_opening_double_high_length: Some(3),
            three_level_double_floor: Some(15),
            three_level_double_minor_support: Some(3),
            three_level_double_shortness: Some(2),
            passout_overcaller_double_below: None,
            silent_rebid_length: Some(7),
            reraise_fit: Some(9),
            game_level_fit: Some(10),
            game_level_fit_over_five: true,
            game_level_fit_shortness: Some(1),
            high_level_double_fit: Some(8),
            high_level_double_fit_their_length: None,
            three_level_fit: None,
            three_level_fit_not_vulnerable: None,
            overcall_raise_fit: Some(10),
            overcall_raise_fit_not_vulnerable: Some(9),
            overcall_raise_fit_support: Some(4),
            two_level_fit: None,
            two_level_fit_doubled: None,
            two_level_fit_jump_shortness: None,
            responder_preference: Some(0),
            responder_minor_retreat: None,
            partner_notrump_stops: true,
            trusted_one_notrump_count: None,
            high_level_double: Some(19),
            double_over_our_game: Some(14),
            balancing_double: Some(8),
            free_advance: None,
            advance_new_suit: Some(0),
            advance_one_level: Some(5),
            advance_one_level_support: 2,
            advance_one_level_four_support: Some(1),
            advance_one_level_four_hcp: 9,
            preempt_advance_new_suit: Some(9),
            doubler_new_suit: Some(15),
            doubler_new_suit_contested: Some(17),
            doubler_new_suit_contested_major_double: true,
            doubler_new_suit_contested_length: 5,
            doubler_new_suit_over_notrump: None,
            preempt_advance_rebid: Some(2),
            four_level_overcall: Some(10),
            three_level_overcall_six: Some(9),
            three_level_jump_overcall: Some(6),
            strong_overcall_over_notrump: false,
            overcall_ceiling: 16,
            overcall_ceiling_over_preempt: None,
            overcall_notrump_advance: None,
            sandwich_overcall_five_vulnerable: Some(14),
            overcall_raise_over_raise: Some(3),
            overcall_raise_over_rebid: Some(4),
            overcall_raise_over_cue: None,
            overcall_raise_over_cue_four: Some(5),
            overcall_raise_over_weak_two_raise: Some(4),
            overcall_raise_over_four: Some(4),
            overcall_raise_over_four_hcp: 7,
            overcall_raise_to_five: None,
            free_notrump_suit_rebid: Some(6),
            free_notrump_double_floor: None,
            balancing_overcall_over_notrump_vulnerable: Some(6),
            balancing_overcall_over_notrump_rebid_vulnerable: None,
            balancing_double_over_raise: Some(11),
            balancing_double_over_raise_give_back: true,
            balancing_double_over_weak_two: Some(10),
            balancing_double_over_weak_two_notrump_give_back: false,
            balancing_double_over_three: Some(12),
            balancing_double_over_three_shortness: 1,
            four_major_opening_double: Some(15),
            opener_reopening_double: Some(2),
            opener_reopening_double_two: None,
            opener_redouble: Some(19),
            notrump_overcall_raise_doubled: true,
            balancing_double_before_notrump: Some(2),
            balancing_double_before_notrump_one_level_length: None,
            balancing_double_over_response: Some(9),
            one_level_defend_pass: OneLevelDefendPass::Length,
            cue_raise_game_over_four: true,
            unusual_notrump_game_raise: Some(12),
            four_level_overcall_five: Some(1),
            four_level_overcall_five_points: None,
            own_suit_preemptive_jump: false,
            four_level_minor_raise: false,
            notrump_overcall_over_notrump: false,
            doubled_artificial_runout: true,
            new_suit_veto: false,
            their_3nt_pull_veto: true,
            their_2nt_double_veto: true,
            their_3nt_unusual_veto: true,
            their_game_pull_veto: true,
            their_2nt_unusual_veto: false,
            silent_cue_veto: false,
            their_2nt_bid_veto: true,
            their_2nt_short_bid_veto: true,
            their_nt_invite_double_veto: true,
            their_nt_invite_bid_veto: true,
            advance_law_raise: Some(0),
        }
    }
}

impl InstinctProfile {
    /// Every field driven off its shipped default, for the keystone pinning
    /// test (`partnership_pins_knobs_across_threads`).
    #[cfg(test)]
    pub(crate) fn nondefault() -> Self {
        Self {
            inference_aware: false,
            one_nt_runout: false,
            runout_xx_min: 8,
            one_nt_runout_universal: false,
            unusual_2nt: Unusual2nt::FourFour,
            penalize_escape_stack: false,
            penalize_escape_values: false,
            uvu_encircle: false,
            settle_floor: false,
            latch_style: LatchStyle::Optional,
            advancer_xx_runout: false,
            xx_runout_rails: true,
            one_nt_runout_rails: true,
            nt_responder_game_floor: 10,
            suppress_nt_gf_over_double: false,
            correct_3nt_to_major: false,
            gambling_3nt_over_double: true,
            gambling_3nt_top_honors: 3,
            gambling_3nt_require_ace: false,
            preempt_4m_over_double: true,
            preempt_4m_floor: 6,
            preempt_4m_top_honors: 3,
            preempt_4m_require_ace: false,
            floor_slam_entry: 30,
            fit_sum_game: 32,
            accountant_floor: false,
            net_collar: true,
            competitive_accountant: false,
            competitive_pass_demotion: false,
            competitive_push_natural_only: false,
            fit_sum_support_read: true,
            nt_hcp_read: true,
            forcing_ceiling_read: false,
            two_over_one_slam_strength: false,
            keycard_minors: false,
            rein_advance_raise: false,
            redoubled_takeout_runout: false,
            second_double_floor: None,
            reopening_double_floor: None,
            two_level_double_floor: None,
            wide_two_level_double_floor: None,
            passed_opening_double_floor: None,
            passed_opening_double_high_floor: None,
            passed_opening_double_high_floor_vulnerable: None,
            passed_opening_double_high_floor_short: None,
            passed_opening_double_high_length: None,
            three_level_double_floor: None,
            three_level_double_minor_support: None,
            three_level_double_shortness: None,
            passout_overcaller_double_below: None,
            silent_rebid_length: None,
            reraise_fit: None,
            game_level_fit: None,
            game_level_fit_over_five: true,
            game_level_fit_shortness: None,
            high_level_double_fit: None,
            high_level_double_fit_their_length: None,
            three_level_fit: None,
            three_level_fit_not_vulnerable: None,
            overcall_raise_fit: None,
            overcall_raise_fit_not_vulnerable: None,
            overcall_raise_fit_support: None,
            two_level_fit: None,
            two_level_fit_doubled: None,
            two_level_fit_jump_shortness: None,
            responder_preference: None,
            responder_minor_retreat: None,
            partner_notrump_stops: false,
            trusted_one_notrump_count: None,
            high_level_double: None,
            double_over_our_game: None,
            balancing_double: None,
            free_advance: None,
            advance_new_suit: None,
            advance_one_level: None,
            advance_one_level_support: 2,
            advance_one_level_four_support: None,
            advance_one_level_four_hcp: 6,
            preempt_advance_new_suit: None,
            doubler_new_suit: None,
            doubler_new_suit_contested: None,
            doubler_new_suit_contested_major_double: false,
            doubler_new_suit_contested_length: 5,
            doubler_new_suit_over_notrump: Some(17),
            preempt_advance_rebid: None,
            four_level_overcall: None,
            three_level_overcall_six: None,
            three_level_jump_overcall: None,
            strong_overcall_over_notrump: false,
            overcall_ceiling: 18,
            overcall_ceiling_over_preempt: Some(17),
            overcall_notrump_advance: Some(9),
            sandwich_overcall_five_vulnerable: None,
            overcall_raise_over_raise: None,
            overcall_raise_over_rebid: None,
            overcall_raise_over_cue: Some(4),
            overcall_raise_over_cue_four: None,
            overcall_raise_over_weak_two_raise: None,
            overcall_raise_over_four: None,
            overcall_raise_over_four_hcp: 0,
            overcall_raise_to_five: None,
            free_notrump_suit_rebid: None,
            free_notrump_double_floor: None,
            balancing_overcall_over_notrump_vulnerable: None,
            balancing_overcall_over_notrump_rebid_vulnerable: None,
            balancing_double_over_raise: None,
            balancing_double_over_raise_give_back: false,
            balancing_double_over_weak_two: None,
            balancing_double_over_weak_two_notrump_give_back: true,
            balancing_double_over_three: None,
            balancing_double_over_three_shortness: 2,
            four_major_opening_double: None,
            opener_reopening_double: None,
            opener_reopening_double_two: None,
            opener_redouble: None,
            notrump_overcall_raise_doubled: true,
            balancing_double_before_notrump: None,
            balancing_double_before_notrump_one_level_length: None,
            balancing_double_over_response: None,
            one_level_defend_pass: OneLevelDefendPass::Length,
            cue_raise_game_over_four: false,
            unusual_notrump_game_raise: None,
            four_level_overcall_five: None,
            four_level_overcall_five_points: None,
            own_suit_preemptive_jump: true,
            four_level_minor_raise: true,
            notrump_overcall_over_notrump: true,
            doubled_artificial_runout: false,
            new_suit_veto: true,
            their_3nt_pull_veto: false,
            their_2nt_double_veto: false,
            their_3nt_unusual_veto: false,
            their_game_pull_veto: false,
            their_2nt_unusual_veto: true,
            silent_cue_veto: true,
            their_2nt_bid_veto: false,
            their_2nt_short_bid_veto: false,
            their_nt_invite_double_veto: false,
            their_nt_invite_bid_veto: false,
            advance_law_raise: Some(1),
        }
    }
}

/// The floor's knobs as pinned for this decision
///
/// Every classify-time knob read in this module goes through here, so the
/// floor's answer depends only on the [`Partnership`][super::Partnership] serving the
/// decision — never on which thread is asking.  A bare context (a rule table
/// classified without a partnership) gets the shipped default; tests that vary the
/// profile pin their explicit value with [`Context::with_profile`].
///
/// One exception: `xx_runout_rail_now` reads the build-time
/// [`InstinctKnobs::doubler_xx_runout`][super::agreements::InstinctKnobs::doubler_xx_runout]
/// at classify time off `context.own_system()` rather than through here (it is
/// not in the pinned [`DecisionProfile`]).  That is still partnership-scoped —
/// the [`Agreements`] serving the decision — and a bare context reads the
/// shipped default, so the thread-independence above holds; but a test that
/// pins a profile with [`Context::with_profile`] alone cannot move it.
fn pinned(context: &Context<'_>) -> InstinctProfile {
    context.decision_profile().instinct
}

/// The relocation stance in force under `profile`
///
/// [`RkcbVariant::Plain`] unless the floor both makes a keycard ask and
/// relocates it — derived from the pinned
/// [`rkcb_variant`][field@ReadingProfile::rkcb_variant] and
/// [`floor_rkcb`][field@ReadingProfile::floor_rkcb] fields, and what the
/// auction-only ladder helpers ([`kickback_ladder`], [`kickback_trump`],
/// [`keycard_ask_bid`]) take in place of a live knob read.
fn relocation(profile: ReadingProfile) -> RkcbVariant {
    if profile.floor_rkcb {
        profile.rkcb_variant
    } else {
        RkcbVariant::Plain
    }
}

/// Whether the pinned profile relocates RKCB — the card's and the book's reading
pub(in crate::bidding) fn relocating(profile: &DecisionProfile) -> bool {
    relocation(profile.reading) != RkcbVariant::Plain
}

/// Responder runs from a doubled 1NT below this many HCP; with more, 1NT-X
/// rates to make opposite a 15–17 opener, so sit (or redouble — see
/// [`runout_xx_min`][InstinctProfile::runout_xx_min]).
const RUNOUT_MAX_HCP: u8 = 8;

/// The floor is consulting the auction interpretation (see
/// [`inference_aware`][InstinctProfile::inference_aware])
fn inference_aware() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| pinned(context).inference_aware)
}

/// The doubled-1NT runout is enabled (see
/// [`one_nt_runout`][InstinctProfile::one_nt_runout])
fn one_nt_runout_enabled() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| pinned(context).one_nt_runout)
}

/// The "settle" view of Pass is enabled (see
/// [`settle_floor`][InstinctProfile::settle_floor])
fn settle_floor() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| pinned(context).settle_floor)
}

/// The accountant floor is enabled (see
/// [`accountant_floor`][InstinctProfile::accountant_floor])
fn accountant_floor() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| pinned(context).accountant_floor)
}

/// The accountant setting off a pinned profile — [`net_break_even_gate`]'s selector
/// runs *inside* a predicate, where bare-context defaults are the wrong source
fn accountant_pinned(profile: &DecisionProfile) -> bool {
    profile.instinct.accountant_floor
}

/// The net collar is enabled (see
/// [`net_collar`][InstinctProfile::net_collar])
fn net_collar() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| pinned(context).net_collar)
}

/// How far below an authored game threshold the collared net may reach — the
/// invitational band, where a human already calls it judgment
// ponytail: slack fixed at 2; a live NET_COLLAR_SLACK thread-local is the
// upgrade if the A/B lands close enough to want it swept.
const COLLAR_SLACK: u8 = 2;

/// The floor's 4NT keycard ask and its 1430 answers are artificial (M6.4);
/// the alert suppresses their natural reading — without it partner would read
/// a 5♦ answer as a diamond suit and the sampler would deal the phantom.
const RKCB_FLOOR: Alert = Alert("floor:rkcb");
const FACE_RKCB_ANSWER: FaceId = FaceId::new("rkcb:answer-window", 0);
const FACE_RKCB_ROPI: FaceId = FaceId::new("rkcb:ropi-window", 0);
const FACE_RKCB_DOPI: FaceId = FaceId::new("rkcb:dopi-window", 0);

const fn rkcb_relay_face(back: u8) -> FaceId {
    FaceId::new("rkcb:relay-window", back)
}

const fn rkcb_relocated_ask_face(target: Suit) -> FaceId {
    FaceId::new("rkcb:relocated-ask", target as u8)
}

/// Partner's shown minimum points, floored by a live 2/1 (see
/// [`two_over_one_slam_strength`][InstinctProfile::two_over_one_slam_strength])
fn partner_slam_strength(context: &Context<'_>) -> u8 {
    let shown = context.inferences().partner().strength.shown_floor();
    if !pinned(context).two_over_one_slam_strength || !two_over_one_game_force(context) {
        return shown;
    }
    // Partner made the two-over-one exactly when we are the opener: the opening
    // and the call to make share a lane.
    let auction = context.auction();
    match opening_bid(auction) {
        Some((index, _)) if index % 4 == auction.len() % 4 => shown.max(13),
        _ => shown,
    }
}

/// Where the keycard ask lives — the relocation stance of the 1430 machinery
///
/// The variants are the *playable* cells of what used to be two independent
/// bools (`set_kickback` + `set_redwood`, folded 2026-08-03): the full ladder
/// implies the Redwood scope — a ladder that relocated only hearts would
/// relocate exactly one call, since spades asks at 4NT either way ("there is
/// no point to kickback only hearts", jdh8 2026-08-03) — so a hearts-only
/// ladder was unrepresentable and `(kickback, redwood)` had four cells for
/// three stances. One enum field makes the honest domain the type, the
/// [`NotrumpDefense`][super::american::NotrumpDefense] precedent.  Selected
/// by [`rkcb_variant`][field@crate::bidding::inference::ReadingProfile::rkcb_variant]; either relocation implies the minors' reach
/// whatever [`keycard_minors`][InstinctProfile::keycard_minors] says
/// (`minor_asks_now`), because a ladder
/// whose payoff is the minor lanes needs a minor to ask in.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum RkcbVariant {
    /// The ask is plain 4NT for every trump — the shipped default.
    #[default]
    Plain,

    /// The minor half of the ladder alone — 4♦ asks in clubs and 4♥ in
    /// diamonds, the majors keep plain 4NT: the stance partnerships actually
    /// play under the name Redwood.  The minors are where relocation pays: a
    /// plain 4NT ask over an agreed minor blows past five of trump on half
    /// its answers, while the majors barely move.
    ///
    /// **Unmeasured as its own arm.**  The full-kickback A/B lost (see
    /// [`Kickback`][Self::Kickback]) and its per-lane cut charged the minor
    /// lanes too, but a per-lane cut of one arm prices no stance — the
    /// routing moves with the ladder.  Opt-in until an arm of its own says
    /// otherwise.
    ///
    /// The floor's weights approximate under this stance: Redwood has no
    /// distilled twin, so the v3 floor serves the kickback twin — which reads
    /// the relocated minor lanes correctly and is merely trained to expect a
    /// 4♠ ask the hearts lane no longer makes — and the generated card
    /// discloses "Kickback 1430", the nearest row BBA's card offers (it
    /// over-claims the hearts lane the same way).  Reading and weights stay
    /// consistent with each other either way; the approximation is to the
    /// *stance*, and a twin of its own is owed before this could ever ship
    /// default-on.
    Redwood,

    /// The full ladder: the Redwood scope plus 4♠ asking in hearts — the
    /// cheapest unguarded suit above each trump, so every 1430 answer lands
    /// at or below five of trump instead of blowing past it.  The ladder is
    /// `kickback_ladder`, face-only, so both members derive the same asking
    /// call with no reading at all.  4NT keeps its meaning throughout:
    /// kickback *adds* asks, it never removes one.
    ///
    /// **Measured a loss, and the loss survived the defence.**  It shipped
    /// default-on 2026-08-02 on a PD win under the *twin* nets, where the
    /// arms differed by a two-week-newer artifact as well as by the
    /// convention.  The configured net (`features_v4`) made the fair
    /// comparison possible — one net, arms one card row apart — and gate 2
    /// read plain DD −0.0105/−0.0092 (NV/vul, 2M boards a cell, seed
    /// 1785708870), PD parity, **sd-declarer −0.0088/−0.0073** with both
    /// intervals clear of zero.  Every relocated lane loses: ♥ −1.09
    /// PD/board over 391 boards, ♦ −3.76 over 230, ♣ −1.28 over 144.
    ///
    /// The ladder's *arithmetic* is not in doubt — a relocated ask genuinely
    /// brings every 1430 answer to at or below five of trump.  What it costs
    /// is the faces: 4♦/4♥/4♠ are among the most common natural calls in
    /// bridge, and the room the relay buys does not pay for them back.  The
    /// obvious objection — double dummy never lets a thin slam fail, so it
    /// structurally charges the arm that *stops* — was tested with the
    /// sd-declarer row and failed.  Do not re-raise it without a scorer that
    /// fights DD's slam optimism the way sd fights its defensive optimism.
    /// Full ledger: `docs/ai-bidder/bba-kickback.md` §7.13.
    Kickback,
}

/// The keycard ask reaches agreed minors — carved in by
/// [`keycard_minors`][InstinctProfile::keycard_minors], or implied by a live
/// relocation ([`RkcbVariant`]): a ladder whose payoff is
/// the minor lanes with no minor to ask in would be "kickback only hearts", a
/// stance nobody plays.
///
/// Read off the pinned profile by *both* layers — the floor while choosing its
/// ask, and `american::slam` while wiring the minor keycard lanes.  It used to
/// have a live-cell twin for the build; the build now carries an `Agreements`,
/// so one reading serves both and the two can no longer disagree.
pub(in crate::bidding) fn minor_asks(profile: &DecisionProfile) -> bool {
    profile.instinct.keycard_minors || relocation(profile.reading) != RkcbVariant::Plain
}

/// The combined trump length at which the fit itself stands in for the trump
/// queen, matching BBA's `posiadane_karty >= 10`
/// (`docs/ai-bidder/bba-kickback.md` §3)
///
/// Ten trumps run the suit; nine do not, and a grand breaks even near 56–58%,
/// so letting nine answer "queen" would make the reply mean *honour or length*
/// — ambiguous exactly where a wrong reading is most expensive.  Nine takes the
/// other road out, [`QUEEN_BUFF_FIT`].  Every reply on this rung is therefore a
/// real queen or a suit that needs none.
///
/// Was a knob (`set_queen_fit`) while the relay was being tuned; the tuning is
/// done, and a threshold nobody varies is a constant.
pub(in crate::bidding) const QUEEN_FIT: u8 = 10;

/// The combined trump length that is a *buff* rather than a queen — the
/// answerer jumps to six of trumps instead of denying
///
/// The queen ask has three answers, not two, and this is the threshold for the
/// third: no queen, but something RKCB has no rung for and partner cannot see.
/// An asker who hears a denial holds four keycards and no queen and *will* pass
/// five — right on an eight-card fit (six makes 45.8% double-dummy, 51.9%
/// de-biased) and wrong on a nine-card fit (**76.0%** / **82.9%**,
/// `probe-trump-queen` over 120k deals at 30-plus combined points).  Six is the
/// honest bid: it never claims the honour and it never gets passed.  A
/// side-suit void rides the same rung, being worth a trick the arithmetic
/// cannot see and the ladder cannot show.
///
/// Was a knob (`set_queen_buff_fit`), retired with [`QUEEN_FIT`].
pub(in crate::bidding) const QUEEN_BUFF_FIT: u8 = 9;

/// The combined trump length that stands in for the queen (see [`QUEEN_FIT`])
pub(in crate::bidding) const fn queen_fit() -> u8 {
    QUEEN_FIT
}

/// The combined trump length that is a buff, not a queen (see
/// [`QUEEN_BUFF_FIT`])
pub(in crate::bidding) const fn queen_buff_fit() -> u8 {
    QUEEN_BUFF_FIT
}

/// Whether the strong-1NT responder's 3NT game force is allowed in the current
/// auction.  It steps aside only at responder's first turn over a double of our
/// 1NT (when
/// [`suppress_nt_gf_over_double`][InstinctProfile::suppress_nt_gf_over_double]
/// is set) — the business-XX / escape
/// runout governs instead.  Over a suit overcall it bids as usual (no XX there,
/// the opponents are not penalizing).
fn nt_game_force_3nt_allowed() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| {
        !(pinned(context).suppress_nt_gf_over_double && responder_one_nt_runout_now(context))
    })
}

/// Responder holds redouble values: raw HCP at or above
/// [`runout_xx_min`][InstinctProfile::runout_xx_min]
fn responder_has_xx_values() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, context: &Context<'_>| {
        let hcp: u8 = Suit::ASC
            .iter()
            .map(|&suit| holding_hcp::<u8>(hand[suit]))
            .sum();
        hcp >= pinned(context).runout_xx_min
    })
}

/// The gambling long-minor 3NT is armed (see
/// [`gambling_3nt_over_double`][InstinctProfile::gambling_3nt_over_double])
fn gambling_3nt_authored() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| pinned(context).gambling_3nt_over_double)
}

/// The gambling 3NT's long minor is semi-solid: it holds at least
/// [`gambling_3nt_top_honors`][InstinctProfile::gambling_3nt_top_honors] of
/// the top three honors (A/K/Q).  An eval-time
/// knob (not the build-time [`top_honors`][super::constraint::top_honors]) so the
/// A/B can flip length-only vs semi-solid per board without rebuilding.
fn gambling_3nt_semisolid(minor: Suit) -> Cons<impl Constraint + Clone> {
    described(
        "a semi-solid suit",
        move |hand: Hand, context: &Context<'_>| {
            let top = [Rank::A, Rank::K, Rank::Q]
                .into_iter()
                .filter(|&rank| hand[minor].contains(rank))
                .count() as u8;
            top >= pinned(context).gambling_3nt_top_honors
        },
    )
}

/// The gambling 3NT's long minor is headed by its own ace — the suit ace cashes
/// and buffs total tricks (the running suit loses no top trick to a missing ace).
/// Vacuously satisfied when the ace requirement is off.
fn gambling_3nt_suit_ace(minor: Suit) -> Cons<impl Constraint + Clone> {
    described("the suit ace", move |hand: Hand, context: &Context<'_>| {
        !pinned(context).gambling_3nt_require_ace || hand[minor].contains(Rank::A)
    })
}

/// The preemptive long-major 4M is armed (see
/// [`preempt_4m_over_double`][InstinctProfile::preempt_4m_over_double])
fn preempt_4m_authored() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| pinned(context).preempt_4m_over_double)
}

/// Responder holds at least
/// [`preempt_4m_floor`][InstinctProfile::preempt_4m_floor] HCP
fn preempt_4m_values() -> Cons<impl Constraint + Clone> {
    described("a modest opening", |hand: Hand, context: &Context<'_>| {
        let hcp: u8 = Suit::ASC
            .iter()
            .map(|&suit| holding_hcp::<u8>(hand[suit]))
            .sum();
        hcp >= pinned(context).preempt_4m_floor
    })
}

/// The preemptive 4M's long major is semi-solid: it holds at least
/// [`preempt_4m_top_honors`][InstinctProfile::preempt_4m_top_honors] of the
/// top three honors (A/K/Q).  The major's mirror
/// of [`gambling_3nt_semisolid`].
fn preempt_4m_semisolid(major: Suit) -> Cons<impl Constraint + Clone> {
    described(
        "a semi-solid major",
        move |hand: Hand, context: &Context<'_>| {
            let top = [Rank::A, Rank::K, Rank::Q]
                .into_iter()
                .filter(|&rank| hand[major].contains(rank))
                .count() as u8;
            top >= pinned(context).preempt_4m_top_honors
        },
    )
}

/// The preemptive 4M's long major is headed by the trump ace — a sure trump trick
/// and control that buffs total tricks.  Vacuously satisfied when off.
fn preempt_4m_trump_ace(major: Suit) -> Cons<impl Constraint + Clone> {
    described("the trump ace", move |hand: Hand, context: &Context<'_>| {
        !pinned(context).preempt_4m_require_ace || hand[major].contains(Rank::A)
    })
}

/// The universal runout is enabled (see
/// [`one_nt_runout_universal`][InstinctProfile::one_nt_runout_universal])
fn one_nt_runout_universal() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| pinned(context).one_nt_runout_universal)
}

/// Responder's `2NT` is configured to `mode` (see
/// [`unusual_2nt`][InstinctProfile::unusual_2nt])
fn unusual_2nt_is(mode: Unusual2nt) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| pinned(context).unusual_2nt == mode)
}

/// The trump-stack escape penalty is enabled (see
/// [`penalize_escape_stack`][InstinctProfile::penalize_escape_stack])
fn penalize_escape_stack_enabled() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| pinned(context).penalize_escape_stack)
}

/// The values escape penalty is enabled (see
/// [`penalize_escape_values`][InstinctProfile::penalize_escape_values])
fn penalize_escape_values_enabled() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| pinned(context).penalize_escape_values)
}

/// The UvU penalty chase is enabled (see
/// [`uvu_encircle`][InstinctProfile::uvu_encircle])
fn uvu_encircle_enabled() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| pinned(context).uvu_encircle)
}

/// The index and bid of our side's natural 1NT that anchors a runout — either
/// the auction's opening 1NT, or a 1NT overcall made immediately over the
/// opponents' 1-level suit opening.  Ignores whose turn it is; callers layer
/// their own seat check (see [`our_one_nt_runout_seat`]).
fn one_nt_anchor(auction: &[Call]) -> Option<(usize, Bid)> {
    let (open_index, opening) = opening_bid(auction)?;
    let nt = Bid::new(1, Strain::Notrump);
    if opening == nt {
        Some((open_index, nt))
    } else if opening.level.get() == 1
        && opening.strain.suit().is_some()
        && auction.get(open_index + 1) == Some(&Call::Bid(nt))
    {
        Some((open_index + 1, nt))
    } else {
        None
    }
}

/// Our side bid a natural 1NT (opening *or* overcall) that anchors a runout,
/// and the player to act relates to it as `partner` (`false` = the 1NT bidder
/// acting again, `true` = its partner).  The overcall-aware generalization of
/// [`our_strong_notrump`]`(context, 1, partner)`; returns the anchor's index.
fn our_one_nt_runout_seat(context: &Context<'_>, partner: bool) -> Option<usize> {
    let auction = context.auction();
    let (anchor, _) = one_nt_anchor(auction)?;
    // Our side owns the indices sharing the player-to-act's parity.
    if anchor % 2 != auction.len() % 2 {
        return None;
    }
    // Seats four apart are the same player; two apart are partners.
    match (auction.len() - anchor) % 4 {
        0 if !partner => Some(anchor),
        2 if partner => Some(anchor),
        _ => None,
    }
}

/// Partner bid a strong 1NT (opening or overcall), RHO doubled it, and it is
/// responder/advancer's first turn — the runout situation.  The double need not
/// be penalty: left in, any double of 1NT plays for the penalty, so a weak
/// partner escapes regardless.
fn responder_one_nt_runout_now(context: &Context<'_>) -> bool {
    let auction = context.auction();
    let n = auction.len();
    n >= 2
        && auction.last() == Some(&Call::Double)
        && our_one_nt_runout_seat(context, true) == Some(n - 2)
}

/// [`responder_one_nt_runout_now`] as a hand-ignoring [`Constraint`]
fn responder_one_nt_runout() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| responder_one_nt_runout_now(context))
}

/// We opened a strong 1NT, LHO doubled, partner ran out to a suit, and it is
/// our turn again.  Responder ran because it is weak, so it captains the
/// auction: opener passes rather than read the escape as a natural new suit.
fn opener_after_one_nt_runout_now(context: &Context<'_>) -> bool {
    let Some(anchor) = our_one_nt_runout_seat(context, false) else {
        return false;
    };
    let auction = context.auction();
    auction.get(anchor + 1) == Some(&Call::Double)
        && matches!(
            auction.get(anchor + 2),
            Some(&Call::Bid(bid)) if bid.strain.suit().is_some()
        )
}

/// [`opener_after_one_nt_runout_now`] as a hand-ignoring [`Constraint`]
fn opener_after_one_nt_runout() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| opener_after_one_nt_runout_now(context))
}

/// We opened a strong 1NT, LHO doubled, partner scrambled `2NT` (both minors),
/// and it is our turn — name the better minor at the three level.
fn opener_after_one_nt_minors_now(context: &Context<'_>) -> bool {
    let Some(anchor) = our_one_nt_runout_seat(context, false) else {
        return false;
    };
    let auction = context.auction();
    auction.get(anchor + 1) == Some(&Call::Double)
        && auction.get(anchor + 2) == Some(&Call::Bid(Bid::new(2, Strain::Notrump)))
}

/// [`opener_after_one_nt_minors_now`] as a hand-ignoring [`Constraint`]
fn opener_after_one_nt_minors() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| opener_after_one_nt_minors_now(context))
}

/// Diamonds are at least as long as clubs (the minor to name over a scramble)
fn longer_diamonds() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, _: &Context<'_>| hand[Suit::Diamonds].len() >= hand[Suit::Clubs].len())
}

/// We opened a strong 1NT, LHO doubled, partner and the doubler's partner both
/// passed, and it is our turn — the balancing seat.  Partner had no escape, so
/// it is weak: opener may run its own suit or SOS-redouble rather than sit.
fn opener_balancing_runout_now(context: &Context<'_>) -> bool {
    let Some(anchor) = our_one_nt_runout_seat(context, false) else {
        return false;
    };
    let auction = context.auction();
    auction.len() == anchor + 4
        && auction.get(anchor + 1) == Some(&Call::Double)
        && auction[anchor + 2] == Call::Pass
        && auction[anchor + 3] == Call::Pass
}

/// [`opener_balancing_runout_now`] as a hand-ignoring [`Constraint`]
fn opener_balancing_runout() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| opener_balancing_runout_now(context))
}

/// We opened one of a suit, LHO overcalled a suit, partner passed, and it is
/// back to us (RHO passed or raised) — opener's reopening seat.  Partner may be
/// sitting on a trap pass or values short of a free bid, so opener protects.
fn opener_reopening_now(context: &Context<'_>) -> bool {
    let auction = context.auction();
    let Some((index, opening)) = opening_bid(auction) else {
        return false;
    };
    opening.strain.suit().is_some()
        && auction.len() == index + 4
        && matches!(auction.get(index + 1), Some(&Call::Bid(bid)) if bid.strain.suit().is_some())
        && auction[index + 2] == Call::Pass
}

/// [`opener_reopening_now`] as a hand-ignoring [`Constraint`]
fn opener_reopening() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| opener_reopening_now(context))
}

/// Responder bid a natural 1NT over the overcall (`1X (1Y) 1NT`) and it is back
/// to opener.  A balanced 15-17 would have opened 1NT, so a suit opener's
/// balanced hands are bimodal (12-14 / 18-19); only the top range wants game
/// opposite the 6-10 response.
fn opener_over_free_1nt_now(context: &Context<'_>) -> bool {
    let auction = context.auction();
    let Some((index, opening)) = opening_bid(auction) else {
        return false;
    };
    opening.strain.suit().is_some()
        && auction.len() == index + 4
        && matches!(auction.get(index + 1), Some(&Call::Bid(bid)) if bid.strain.suit().is_some())
        && auction.get(index + 2) == Some(&Call::Bid(Bid::new(1, Strain::Notrump)))
        && auction[index + 3] == Call::Pass
}

/// RHO bid a suit at the two level over responder's free `1NT`, and it is
/// opener's turn: `P* 1x (1y) 1NT (2z)`, the seat of
/// [`free_notrump_double_floor`][InstinctProfile::free_notrump_double_floor]
fn opener_over_free_notrump_bid(auction: &[Call]) -> bool {
    let Some((index, opening)) = opening_bid(auction) else {
        return false;
    };
    opening.level.get() == 1
        && opening.strain.suit().is_some()
        && matches!(
            auction[index + 1..],
            [Call::Bid(overcall), Call::Bid(response), Call::Bid(theirs)]
                if overcall.level.get() == 1
                    && overcall.strain.suit().is_some()
                    && response == Bid::new(1, Strain::Notrump)
                    && theirs.level.get() == 2
                    && theirs.strain.suit().is_some()
        )
}

/// [`opener_over_free_1nt_now`] as a hand-ignoring [`Constraint`]
fn opener_over_free_1nt() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| opener_over_free_1nt_now(context))
}

/// Opener reopened with a natural 1NT (`1X (1Y) - - 1NT`, our 18-19 balanced)
/// and it is back to responder — the seat to raise to game with the values that
/// could not make a free bid the first time.
fn responder_over_reopening_1nt_now(context: &Context<'_>) -> bool {
    let auction = context.auction();
    let Some((index, opening)) = opening_bid(auction) else {
        return false;
    };
    opening.strain.suit().is_some()
        && auction.len() == index + 6
        && matches!(auction.get(index + 1), Some(&Call::Bid(bid)) if bid.strain.suit().is_some())
        && auction[index + 2] == Call::Pass
        && auction[index + 3] == Call::Pass
        && auction.get(index + 4) == Some(&Call::Bid(Bid::new(1, Strain::Notrump)))
        && auction[index + 5] == Call::Pass
}

/// [`responder_over_reopening_1nt_now`] as a hand-ignoring [`Constraint`]
fn responder_over_reopening_1nt() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| responder_over_reopening_1nt_now(context))
}

/// Opener SOS-redoubled (the balancing redouble) and it is back to responder:
/// pick a suit, four-card suits included — opener has none of its own.
fn responder_after_opener_sos_now(context: &Context<'_>) -> bool {
    let Some(anchor) = our_one_nt_runout_seat(context, true) else {
        return false;
    };
    let auction = context.auction();
    auction.len() >= anchor + 6
        && auction.get(anchor + 1) == Some(&Call::Double)
        && auction[anchor + 2] == Call::Pass
        && auction[anchor + 3] == Call::Pass
        && auction[anchor + 4] == Call::Redouble
        && auction[anchor + 5..].iter().all(|&call| call == Call::Pass)
}

/// [`responder_after_opener_sos_now`] as a hand-ignoring [`Constraint`]
fn responder_after_opener_sos() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| responder_after_opener_sos_now(context))
}

/// Responder answered our SOS redouble with a suit; pass it (responder captains
/// the rescue) rather than read it as a natural new suit and raise.
fn opener_after_responder_sos_now(context: &Context<'_>) -> bool {
    let Some(anchor) = our_one_nt_runout_seat(context, false) else {
        return false;
    };
    let auction = context.auction();
    auction.len() >= anchor + 8
        && auction.get(anchor + 1) == Some(&Call::Double)
        && auction[anchor + 2] == Call::Pass
        && auction[anchor + 3] == Call::Pass
        && auction[anchor + 4] == Call::Redouble
        && auction[anchor + 5] == Call::Pass
        && matches!(auction[anchor + 6], Call::Bid(bid) if bid.strain.suit().is_some())
        && auction[anchor + 7..].iter().all(|&call| call == Call::Pass)
}

/// [`opener_after_responder_sos_now`] as a hand-ignoring [`Constraint`]
fn opener_after_responder_sos() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| opener_after_responder_sos_now(context))
}

/// The opponents have escaped our doubled (or redoubled) 1NT and it is our turn
///
/// Our side bid 1NT (opening or overcall), LHO doubled, and since then we have
/// only passed or (re)doubled — never made a contract bid — so the live suit
/// contract is *theirs* (their escape), not a suit of ours.  Returns the index
/// of our 1NT when the pattern holds.  Counting our own doubles as "no contract
/// bid" is what lets the penalty chase recurse as they keep running.
fn our_doubled_one_nt_escape(context: &Context<'_>) -> Option<usize> {
    let auction = context.auction();
    let (index, _) = one_nt_anchor(auction)?;
    // Our side is to act, and bid a 1NT (opening or overcall) that LHO doubled.
    if index % 2 != auction.len() % 2 {
        return None;
    }
    if auction.get(index + 1) != Some(&Call::Double) {
        return None;
    }
    // We made no contract bid since the 1NT: the live suit contract is the
    // opponents' escape, not a suit of ours that they doubled.
    let we_only_doubled = auction
        .iter()
        .enumerate()
        .skip(index + 1)
        .filter(|(i, _)| i % 2 == index % 2)
        .all(|(_, &call)| !matches!(call, Call::Bid(_)));
    if !we_only_doubled {
        return None;
    }
    // The live contract is a suit at the three level or below.
    context
        .last_bid()
        .filter(|bid| bid.strain.suit().is_some() && bid.level.get() <= 3)?;
    Some(index)
}

/// Their escape from our (re)doubled 1NT is live and undoubled — we may double
/// it for penalty (see [`our_doubled_one_nt_escape`])
fn opp_escaped_our_nt_undoubled() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| {
        our_doubled_one_nt_escape(context).is_some() && context.penalty() == Penalty::Undoubled
    })
}

/// Their escape is undoubled *and* responder's business redouble (`1NT (X) XX`) has
/// already shown the values — combined we hold the balance, so a values double
/// is sound without a personal stack (see [`our_doubled_one_nt_escape`])
fn opp_escaped_our_business_xx() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| {
        our_doubled_one_nt_escape(context).is_some_and(|index| {
            context.penalty() == Penalty::Undoubled
                && context.auction().get(index + 2) == Some(&Call::Redouble)
        })
    })
}

/// We doubled their escape for penalty; partner leaves it in rather than read it
/// as the takeout the `advancing_a_double` default would advance (see
/// [`our_doubled_one_nt_escape`])
///
/// Only where an armed knob authored a penalty double: the stack double
/// ([`penalize_escape_stack`][InstinctProfile::penalize_escape_stack]) in any
/// escape, the values double
/// ([`penalize_escape_values`][InstinctProfile::penalize_escape_values]) after
/// responder's business redouble.  With a knob off, the double in its context
/// is the floor's takeout and is advanced as one.  Both are off by default.
fn leave_in_escape_penalty() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| {
        let Some(index) = our_doubled_one_nt_escape(context) else {
            return false;
        };
        let profile = pinned(context);
        let redoubled = context.auction().get(index + 2) == Some(&Call::Redouble);
        context.penalty() == Penalty::Doubled
            && (profile.penalize_escape_stack || redoubled && profile.penalize_escape_values)
    })
}

/// The opponents have escaped our `1NT (2NT) X` penalty double and it is our turn
///
/// Our side opened 1NT, RHO overcalled a (both-minors) 2NT, our side doubled it
/// for penalty, and since then we have only passed or doubled — so the live suit
/// contract is *theirs* (their escape from the X).  Returns the index of our
/// opening 1NT when the pattern holds; mirrors [`our_doubled_one_nt_escape`] for
/// the Unusual-vs-Unusual chase
/// ([`uvu_encircle`][InstinctProfile::uvu_encircle]).
fn our_uvu_penalty_escape(context: &Context<'_>) -> Option<usize> {
    let auction = context.auction();
    let (index, bid) = opening_bid(auction)?;
    // Our side is to act, opened 1NT, RHO overcalled 2NT, our side doubled it.
    if index % 2 != auction.len() % 2 || bid != Bid::new(1, Strain::Notrump) {
        return None;
    }
    if auction.get(index + 1) != Some(&Call::Bid(Bid::new(2, Strain::Notrump)))
        || auction.get(index + 2) != Some(&Call::Double)
    {
        return None;
    }
    // We made no contract bid since the opening: the live suit is their escape.
    let we_only_doubled = auction
        .iter()
        .enumerate()
        .skip(index + 1)
        .filter(|(i, _)| i % 2 == index % 2)
        .all(|(_, &call)| !matches!(call, Call::Bid(_)));
    if !we_only_doubled {
        return None;
    }
    // The live contract is a suit at the three level or below.
    context
        .last_bid()
        .filter(|bid| bid.strain.suit().is_some() && bid.level.get() <= 3)?;
    Some(index)
}

/// Their escape from our UvU penalty `X` is live and undoubled — we may double
/// it for penalty (see [`our_uvu_penalty_escape`])
fn opp_escaped_our_uvu_undoubled() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| {
        our_uvu_penalty_escape(context).is_some() && context.penalty() == Penalty::Undoubled
    })
}

/// We doubled their UvU escape for penalty; partner leaves it in (see
/// [`our_uvu_penalty_escape`])
fn leave_in_uvu_penalty() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| {
        our_uvu_penalty_escape(context).is_some() && context.penalty() == Penalty::Doubled
    })
}

/// Partner's takeout double is live: the auction ends `… (bid) X -`
///
/// Mechanically: the last two calls are partner's double and RHO's pass, and
/// the doubled contract is their suit bid at the three level or below —
/// doubles of notrump or of game-level contracts read as penalty, not as a
/// request to act.
fn advancing_a_double_now(context: &Context<'_>) -> bool {
    advancing_a_double_over(context, Call::Pass)
}

/// Partner doubled their low suit bid and RHO answered with `rho`
fn advancing_a_double_over(context: &Context<'_>, rho: Call) -> bool {
    let auction = context.auction();
    let n = auction.len();
    n >= 2
        && auction[n - 1] == rho
        && auction[n - 2] == Call::Double
        && context
            .last_bid()
            .is_some_and(|bid| bid.strain.suit().is_some() && bid.level.get() <= 3)
}

/// Partner's double was redoubled and the
/// [`redoubled_takeout_runout`][InstinctProfile::redoubled_takeout_runout]
/// agreement makes us advance it all the same
fn advancing_a_redoubled_double_now(context: &Context<'_>) -> bool {
    pinned(context).redoubled_takeout_runout && advancing_a_double_over(context, Call::Redouble)
}

/// [`advancing_a_double_now`] as a hand-ignoring [`Constraint`] for the
/// ladder, which also advances over their redouble under
/// [`redoubled_takeout_runout`][InstinctProfile::redoubled_takeout_runout]
fn advancing_a_double() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| {
        advancing_a_double_now(context) || advancing_a_redoubled_double_now(context)
    })
}

/// RHO passed partner's double: the settle floor may defend, which it never
/// does over a redouble
fn double_passed_to_us() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| advancing_a_double_now(context))
}

/// Partner is advancing a takeout double *we* made — a forced, weak (≈0-8)
/// response, not a constructive suit of their own.
///
/// The mirror of [`advancing_a_double_now`] from the doubler's chair: earlier we
/// (the seat to act) doubled an opponent's suit bid for takeout, and partner has
/// since named a suit — a bid they were forced to make and could hold a bust for.
/// The competitive raise/rebid ladder consults this so a *minimum* doubler does
/// not raise partner's forced advance on its own points (the double already
/// showed them) and drive to a doubled game.  A genuine maximum (17+) still acts.
fn partner_advanced_our_double_now(context: &Context<'_>) -> bool {
    let auction = context.auction();
    let len = auction.len();
    // Our own most recent double (the actor's seat: `(len - i) % 4 == 0`).
    let Some(dbl) = (0..len)
        .rev()
        .find(|&i| (len - i).is_multiple_of(4) && auction[i] == Call::Double)
    else {
        return false;
    };
    // Takeout, not penalty/SOS: the call it doubled — the last non-pass before it
    // — is an opponent's suit bid.
    let takeout = auction[..dbl]
        .iter()
        .enumerate()
        .rev()
        .find(|(_, call)| **call != Call::Pass)
        .is_some_and(|(k, call)| {
            (len - k) % 2 == 1 && matches!(call, Call::Bid(bid) if bid.strain.suit().is_some())
        });
    // Partner named a suit after the double (their forced advance).
    takeout
        && (dbl + 1..len).any(|j| {
            (len - j) % 4 == 2
                && matches!(auction[j], Call::Bid(bid) if bid.strain.suit().is_some())
        })
}

/// The `rein_advance_raise` agreement is silencing a minimum's *second* action
/// over partner's forced advance of our double — a constraint to `&`-negate into
/// the takeout-double rule (the separate 17+ rule keeps the maximum doubling).
fn minimum_reraise_blocked() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| {
        pinned(context).rein_advance_raise && partner_advanced_our_double_now(context)
    })
}

/// We already hold an eight-card fit in some suit: our length there plus the
/// minimum partner has shown ([`Inferences`]) reaches eight.
///
/// Reads the shown *minimum* (length partner cannot lack), so it fires only on a
/// fit the calls have promised.  Used by the free-bid gate to stop inventing a
/// new suit once a trump suit is already found.
fn has_fit(hand: Hand, context: &Context<'_>) -> bool {
    let inferences = context.inferences();
    let partner = inferences.partner();
    Suit::ASC
        .iter()
        .any(|&suit| hand[suit].len() + usize::from(partner.length(suit).min) >= 8)
}

/// The free-bid gate on an advance of partner's double into a new suit at `level` (see
/// [`settle_floor`][InstinctProfile::settle_floor])
///
/// A no-op unless the settle floor is on, and only ever gates the **four level**:
/// a new suit there is a *free bid* — partner's takeout double does not force us to
/// the four level, so voluntarily climbing must show values (~11+ points) and not
/// invent a suit once we already [`has_fit`].  Without them the hand stays lower (a
/// three-level take-out, the notrump escape) or defends (see [`doubled_suit_length`]).
/// One- to three-level advances are untouched: the leak was the captive `4♣x`, not
/// the cheap take-out a bust owes partner's double.
fn free_bid_gate(level: u8) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        // No fit here (`!has_fit`), so raw HCP — not `point_count`, whose
        // distributional upgrade is a ruffing value that only counts opposite a
        // trump fit (the `support_points` rule of thumb, applied to the legacy
        // upgrade too).
        let raw_hcp: u8 = Suit::ASC
            .iter()
            .map(|&suit| holding_hcp::<u8>(hand[suit]))
            .sum();
        level < 4 || !pinned(context).settle_floor || (raw_hcp >= 11 && !has_fit(hand, context))
    })
}

/// Four-plus cards in the doubled suit: a *good penalty* behind their suit
///
/// The milder sibling of [`doubled_suit_stack`] — length without the two top
/// honors.  Opposite partner's takeout double (partner is short their suit, with
/// values), sitting with four trumps behind declarer beats taking out: pass and
/// play their doubled contract.  Drives the settle floor's defend pass.
fn doubled_suit_length() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, context: &Context<'_>| {
        context
            .last_bid()
            .and_then(|bid| bid.strain.suit())
            .is_some_and(|suit| hand[suit].len() >= 4)
    })
}

/// The four-card pass is allowed by
/// [`one_level_defend_pass`][InstinctProfile::one_level_defend_pass]: always
/// above the one level, and at it by the variant's test of the hand
fn one_level_defend_pass() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, context: &Context<'_>| {
        let Some(bid) = context.last_bid().filter(|bid| bid.level.get() == 1) else {
            return true;
        };
        let Some(suit) = bid.strain.suit() else {
            return true;
        };
        let trumps = hand[suit];
        let major_over = |floor: u8| {
            [Suit::Hearts, Suit::Spades].into_iter().any(|major| {
                major != suit
                    && !context.they_bid(Strain::from(major))
                    && hand[major].len() >= 4
                    && holding_hcp::<u8>(hand[major]) >= floor
            })
        };
        match pinned(context).one_level_defend_pass {
            OneLevelDefendPass::Length => true,
            OneLevelDefendPass::Quality => {
                trumps.len() >= 5
                    || [Rank::A, Rank::K, Rank::Q, Rank::J, Rank::T]
                        .into_iter()
                        .filter(|&rank| trumps.contains(rank))
                        .count()
                        >= 2
            }
            OneLevelDefendPass::Stack => false,
            OneLevelDefendPass::Major => !major_over(0),
            OneLevelDefendPass::BetterMajor => !major_over(holding_hcp::<u8>(trumps) + 1),
            // ponytail: the double's three cards in each unbid suit are
            // assumed, not read: the ladder's takeout double reads as no
            // length at all (`has_fit` never fires here).  Read partner's
            // minimum once the double carries a reading.
            OneLevelDefendPass::Fit => !Suit::ASC.iter().any(|&side| {
                side != suit && !context.they_bid(Strain::from(side)) && hand[side].len() >= 5
            }),
        }
    })
}

/// The doubled suit's length is within `range` — the cooperative-double gate
///
/// The 2-3-card holding behind their suit that makes the latched double *optional*
/// (see [`LatchStyle::Optional`]): some length and values, but partner decides.
fn doubled_suit_len(range: core::ops::RangeInclusive<usize>) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        context
            .last_bid()
            .and_then(|bid| bid.strain.suit())
            .is_some_and(|suit| range.contains(&hand[suit].len()))
    })
}

/// A trump stack in the doubled suit: four-plus cards with two top honors
///
/// The one holding that converts partner's takeout double into penalties.
fn doubled_suit_stack() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, context: &Context<'_>| {
        context
            .last_bid()
            .and_then(|bid| bid.strain.suit())
            .is_some_and(|suit| {
                let holding = hand[suit];
                let honors = [Rank::A, Rank::K, Rank::Q]
                    .into_iter()
                    .filter(|&rank| holding.contains(rank))
                    .count();
                holding.len() >= 4 && honors >= 2
            })
    })
}

/// Our side has not bid yet (doubles and passes do not count)
///
/// The anchor for overcall-shaped actions: once we have shown a suit or
/// notrump, instinct competes by raising or doubling instead.
fn we_have_not_bid() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| {
        !Suit::ASC
            .into_iter()
            .map(Strain::from)
            .chain([Strain::Notrump])
            .any(|strain| context.we_bid(strain))
    })
}

/// The player to act has *personally* bid `suit` — the anchor for rebidding our
/// own long suit in competition (see
/// [`InstinctKnobs::competitive_rebid`][crate::bidding::agreements::InstinctKnobs::competitive_rebid]).
///
/// Seat-scoped, not side-scoped (`context.we_bid` is the union of both seats):
/// partner's artificial bid — a Jacoby transfer names our short major — must not
/// license a phantom natural "rebid" of a suit we never held.  Our own past
/// turns sit at the indices congruent to the acting seat, `(len - index) % 4 == 0`
/// (the same arithmetic `Context` uses for partner at `== 2`).
fn i_bid_suit(suit: Suit) -> Cons<impl Constraint + Clone> {
    let strain = Strain::from(suit);
    pred(move |_: Hand, context: &Context<'_>| {
        let auction = context.auction();
        let len = auction.len();
        auction.iter().enumerate().any(|(index, &call)| {
            (len - index).is_multiple_of(4)
                && matches!(call, Call::Bid(bid) if bid.strain == strain)
        })
    })
}

/// The opponents' undoubled suit bid at most `level` is the call to beat
///
/// This is the legality *and* sanity anchor for instinct doubles: the last
/// non-pass call is an opposing suit bid, not yet doubled, low enough that a
/// double still reads as takeout.
fn their_live_bid_at_most(level: u8) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| {
        context.penalty() == Penalty::Undoubled
            && context
                .last_bid()
                .is_some_and(|bid| bid.strain.suit().is_some() && bid.level.get() <= level)
            && context
                .auction()
                .iter()
                .rposition(|&call| call != Call::Pass)
                .is_some_and(|index| (context.auction().len() - index) % 2 == 1)
    })
}

/// A takeout double here clears the
/// [`second_double_floor`][InstinctProfile::second_double_floor]
///
/// The floor binds only when we have already made a non-pass call, partner
/// has only passed, and their live bid is at the three level.  In opener's
/// reopening seat over LHO's three-level overcall the
/// [`reopening_double_floor`][InstinctProfile::reopening_double_floor]
/// replaces it.
///
/// The [`two_level_double_floor`][InstinctProfile::two_level_double_floor]
/// binds instead when their live bid is at the two level and our first
/// non-pass call was a two-level suit bid, partner again silent.  The
/// [`wide_two_level_double_floor`][InstinctProfile::wide_two_level_double_floor]
/// binds there when that call was `1NT`, or when we opened one of a suit and
/// sit in the direct seat; a `1NT` overcaller in the pass-out seat below
/// [`passout_overcaller_double_below`][InstinctProfile::passout_overcaller_double_below]
/// is spared.
///
/// The
/// [`passed_opening_double_floor`][InstinctProfile::passed_opening_double_floor]
/// binds beside them at any level when partner passed our one-level suit
/// opening over LHO's pass; the higher floor applies.  From the two level up
/// [`passed_opening_double_high_floor`][InstinctProfile::passed_opening_double_high_floor]
/// joins it
/// ([`passed_opening_double_high_floor_vulnerable`][InstinctProfile::passed_opening_double_high_floor_vulnerable]
/// in its place while we are vulnerable;
/// [`passed_opening_double_high_floor_short`][InstinctProfile::passed_opening_double_high_floor_short]
/// spares a short holding in their suit at the two level), and
/// [`passed_opening_double_high_length`][InstinctProfile::passed_opening_double_high_length]
/// caps the length in their suit.
///
/// The [`free_notrump_double_floor`][InstinctProfile::free_notrump_double_floor]
/// binds over responder's free `1NT`, where the others stand aside because
/// partner has bid.
///
/// The [`three_level_double_floor`][InstinctProfile::three_level_double_floor]
/// binds on top of all of them whenever their live bid is at the three
/// level, whoever has acted, and so do the two shape gates
/// [`three_level_double_minor_support`][InstinctProfile::three_level_double_minor_support]
/// and
/// [`three_level_double_shortness`][InstinctProfile::three_level_double_shortness].
/// In the pass-out seat over their three-level opening
/// [`balancing_double_over_three`][InstinctProfile::balancing_double_over_three]
/// takes that floor's place on a hand with at most
/// [`balancing_double_over_three_shortness`][InstinctProfile::balancing_double_over_three_shortness]
/// cards in their suit.
fn second_double_floor_ok() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, context: &Context<'_>| {
        let profile = pinned(context);
        let auction = context.auction();
        let first = seat_calls(auction, 0).find(|&call| call != Call::Pass);
        let two_level_suit = |bid: Bid| bid.level.get() == 2 && bid.strain.suit().is_some();
        let one_notrump = Call::Bid(Bid::new(1, Strain::Notrump));
        let floor = match context.last_bid().map(|bid| bid.level.get()) {
            Some(3) if first.is_some() => profile
                .reopening_double_floor
                .filter(|_| auction.last() == Some(&Call::Pass) && opener_reopening_now(context))
                .or(profile.second_double_floor),
            Some(2) if matches!(first, Some(Call::Bid(bid)) if two_level_suit(bid)) => {
                profile.two_level_double_floor
            }
            Some(2)
                if first == Some(one_notrump)
                    && notrump_overcaller_in_passout_seat(auction)
                    && profile
                        .passout_overcaller_double_below
                        .is_some_and(|below| raw_hcp(hand) < below) =>
            {
                None
            }
            Some(2) if first == Some(one_notrump) || suit_opener_in_direct_seat(auction) => {
                profile.wide_two_level_double_floor
            }
            _ => None,
        };
        let high = context.last_bid().filter(|bid| bid.level.get() >= 2);
        let passed_opening = partner_passed_our_opening(auction);
        let short = context
            .last_bid()
            .filter(|bid| bid.level.get() == 2)
            .and_then(|bid| bid.strain.suit())
            .is_some_and(|suit| {
                profile
                    .passed_opening_double_high_floor_short
                    .is_some_and(|most| hand[suit].len() <= usize::from(most))
            });
        let high_floor = profile
            .passed_opening_double_high_floor_vulnerable
            .filter(|_| context.vul().contains(RelativeVulnerability::WE))
            .or(profile.passed_opening_double_high_floor)
            .filter(|_| !short);
        let floor = floor.max(
            profile
                .passed_opening_double_floor
                .max(high_floor.filter(|_| high.is_some()))
                .filter(|_| passed_opening),
        );
        let too_long = passed_opening
            && seat_calls(auction, 2).all(|call| call == Call::Pass)
            && high.and_then(|bid| bid.strain.suit()).is_some_and(|suit| {
                profile
                    .passed_opening_double_high_length
                    .is_some_and(|most| hand[suit].len() > usize::from(most))
            });
        let three_level = context.last_bid().filter(|bid| bid.level.get() == 3);
        let supports_partner_minor = |support: u8| {
            let inferences = context.inferences();
            let partner = inferences.partner();
            seat_calls(auction, 2).filter_map(call_suit).any(|suit| {
                matches!(suit, Suit::Clubs | Suit::Diamonds)
                    && partner.length(suit).min >= 3
                    && hand[suit].len() >= usize::from(support)
            })
        };
        !too_long
            && floor.is_none_or(|floor| {
                raw_hcp(hand) >= floor || seat_calls(auction, 2).any(|call| call != Call::Pass)
            })
            && profile
                .free_notrump_double_floor
                .filter(|_| opener_over_free_notrump_bid(auction))
                .is_none_or(|floor| raw_hcp(hand) >= floor)
            && three_level.is_none_or(|theirs| {
                profile
                    .balancing_double_over_three
                    .filter(|_| {
                        preempt_passed_out_seat(auction).is_some()
                            && theirs.strain.suit().is_some_and(|suit| {
                                hand[suit].len()
                                    <= usize::from(profile.balancing_double_over_three_shortness)
                            })
                    })
                    .or(profile.three_level_double_floor)
                    .is_none_or(|floor| raw_hcp(hand) >= floor)
                    && profile
                        .three_level_double_minor_support
                        .is_none_or(|support| !supports_partner_minor(support))
                    && profile.three_level_double_shortness.is_none_or(|most| {
                        theirs
                            .strain
                            .suit()
                            .is_none_or(|suit| hand[suit].len() <= usize::from(most))
                    })
            })
    })
}

/// The suit of a suit bid
fn call_suit(call: Call) -> Option<Suit> {
    match call {
        Call::Bid(bid) => bid.strain.suit(),
        _ => None,
    }
}

/// The player to act opened one of a suit and RHO has just acted
fn suit_opener_in_direct_seat(auction: &[Call]) -> bool {
    auction.last() != Some(&Call::Pass)
        && opening_bid(auction).is_some_and(|(index, bid)| {
            (auction.len() - index).is_multiple_of(4)
                && bid.level.get() == 1
                && bid.strain.suit().is_some()
        })
}

/// The player to act opened one of a suit, and LHO and partner passed it:
/// partner is short of a response
fn partner_passed_our_opening(auction: &[Call]) -> bool {
    opening_bid(auction).is_some_and(|(index, bid)| {
        (auction.len() - index).is_multiple_of(4)
            && bid.level.get() == 1
            && bid.strain.suit().is_some()
            && auction.get(index + 1) == Some(&Call::Pass)
            && auction.get(index + 2) == Some(&Call::Pass)
    })
}

/// The player to act did not open and sits in the pass-out seat
///
/// With a `1NT` first call that makes them the `1NT` overcaller of
/// `(1♠) 1NT (2♠) - -`.
fn notrump_overcaller_in_passout_seat(auction: &[Call]) -> bool {
    auction.last() == Some(&Call::Pass)
        && opening_bid(auction).is_some_and(|(index, _)| !(auction.len() - index).is_multiple_of(4))
}

/// The calls one seat has made, oldest first: `offset` 0 is the player to
/// act, 1 RHO, 2 partner, 3 LHO
fn seat_calls(auction: &[Call], offset: usize) -> impl Iterator<Item = Call> + '_ {
    let len = auction.len();
    auction
        .iter()
        .enumerate()
        .filter(move |(index, _)| (len - index) % 4 == offset)
        .map(|(_, &call)| call)
}

/// A three-level rebid of `suit` here clears the
/// [`silent_rebid_length`][InstinctProfile::silent_rebid_length]
///
/// The demand binds only when our first non-pass call was a two-level bid of
/// `suit` and partner has only passed.
fn silent_rebid_ok(suit: Suit) -> Cons<impl Constraint + Clone> {
    let first = Call::Bid(Bid::new(2, Strain::from(suit)));
    pred(move |hand: Hand, context: &Context<'_>| {
        let Some(length) = pinned(context).silent_rebid_length else {
            return true;
        };
        let auction = context.auction();
        let binds = seat_calls(auction, 0).find(|&call| call != Call::Pass) == Some(first)
            && seat_calls(auction, 2).all(|call| call == Call::Pass);
        !binds || hand[suit].len() >= usize::from(length)
    })
}

/// A three-level raise of `suit` on a minimum here clears the
/// [`reraise_fit`][InstinctProfile::reraise_fit]
///
/// The demand binds only when the player to act has personally bid `suit`
/// (so partner's bid of it, the raise ladder's anchor, was a raise or we are
/// the raiser bidding again) and an opponent has made a non-pass call.
fn reraise_fit_ok(suit: Suit, hand: Hand, context: &Context<'_>) -> bool {
    let Some(fit) = pinned(context).reraise_fit else {
        return true;
    };
    let auction = context.auction();
    let strain = Strain::from(suit);
    let binds = seat_calls(auction, 0)
        .any(|call| matches!(call, Call::Bid(bid) if bid.strain == strain))
        && seat_calls(auction, 1)
            .chain(seat_calls(auction, 3))
            .any(|call| call != Call::Pass);
    let shown = context.inferences().partner().length(suit).min;
    !binds || hand[suit].len() + usize::from(shown) >= usize::from(fit)
}

/// Three of our suit over their live undoubled suit bid clears
/// [`three_level_fit`][InstinctProfile::three_level_fit]
///
/// False while the knob is `None`, unless three is the cheapest level of
/// the suit, in a suit they bid, and over their notrump.  Not vulnerable,
/// [`three_level_fit_not_vulnerable`][InstinctProfile::three_level_fit_not_vulnerable]
/// replaces the threshold.
fn three_level_fit_now(suit: Suit, hand: Hand, context: &Context<'_>) -> bool {
    let profile = pinned(context);
    let not_vulnerable = !context.vul().contains(RelativeVulnerability::WE);
    let Some(fit) = profile
        .three_level_fit_not_vulnerable
        .filter(|_| not_vulnerable)
        .or(profile.three_level_fit)
    else {
        return false;
    };
    let shown = context.inferences().partner().length(suit).min;
    !context.they_bid(Strain::from(suit))
        && their_live_undoubled_bid(context).is_some_and(|theirs| theirs.strain.suit().is_some())
        && context
            .min_level(Strain::from(suit))
            .is_some_and(|min| min.get() == 3)
        && hand[suit].len() + usize::from(shown) >= usize::from(fit)
}

/// Three of partner's two-level overcall suit clears
/// [`overcall_raise_fit`][InstinctProfile::overcall_raise_fit]
///
/// False while the knob is `None`, unless they opened at the one level,
/// partner's two-level bid of `suit` is our side's first action and the
/// last bid, and RHO passed or doubled.  Not vulnerable,
/// [`overcall_raise_fit_not_vulnerable`][InstinctProfile::overcall_raise_fit_not_vulnerable]
/// replaces the threshold.
/// [`overcall_raise_fit_support`][InstinctProfile::overcall_raise_fit_support]
/// adds a floor on our own length.
fn overcall_raise_fit_now(suit: Suit, hand: Hand, context: &Context<'_>) -> bool {
    let profile = pinned(context);
    let not_vulnerable = !context.vul().contains(RelativeVulnerability::WE);
    let Some(fit) = profile
        .overcall_raise_fit_not_vulnerable
        .filter(|_| not_vulnerable)
        .or(profile.overcall_raise_fit)
    else {
        return false;
    };
    let auction = context.auction();
    let [.., Call::Bid(overcall), Call::Pass | Call::Double] = auction else {
        return false;
    };
    let strain = Strain::from(suit);
    let they_opened_at_one = opening_bid(auction).is_some_and(|(index, opening)| {
        opening.level.get() == 1 && !(auction.len() - index).is_multiple_of(2)
    });
    let shown = context.inferences().partner().length(suit).min;
    they_opened_at_one
        && overcall.level.get() == 2
        && overcall.strain == strain
        && !context.they_bid(strain)
        && seat_calls(auction, 0).all(|call| call == Call::Pass)
        && seat_calls(auction, 2)
            .filter(|&call| call != Call::Pass)
            .count()
            == 1
        && hand[suit].len() + usize::from(shown) >= usize::from(fit)
        && profile
            .overcall_raise_fit_support
            .is_none_or(|support| hand[suit].len() >= usize::from(support))
}

/// Three of partner's two-level overcall suit over RHO's two of the opening
/// suit clears
/// [`overcall_raise_over_raise`][InstinctProfile::overcall_raise_over_raise]
///
/// False while the knob is `None`, unless they opened a suit at the one
/// level, partner's two-level bid of `suit` is our side's only action, and
/// RHO bid two of the opening suit.  When that is opener's rebid (partner
/// overcalled in fourth or balancing seat) the count is
/// [`overcall_raise_over_rebid`][InstinctProfile::overcall_raise_over_rebid].
fn overcall_raise_over_raise_now(suit: Suit, hand: Hand, context: &Context<'_>) -> bool {
    let profile = pinned(context);
    let auction = context.auction();
    let &[.., Call::Bid(overcall), Call::Bid(raise)] = auction else {
        return false;
    };
    let Some((index, opening)) = opening_bid(auction) else {
        return false;
    };
    let rho_opened = (auction.len() - 1 - index).is_multiple_of(4);
    let Some(support) = profile.overcall_raise_over_raise.and_then(|support| {
        if rho_opened {
            profile.overcall_raise_over_rebid
        } else {
            Some(support)
        }
    }) else {
        return false;
    };
    let strain = Strain::from(suit);
    they_opened_at_one(auction)
        && opening.strain.suit().is_some()
        && raise == Bid::new(2, opening.strain)
        && overcall == Bid::new(2, strain)
        && !context.they_bid(strain)
        && seat_calls(auction, 0).all(|call| call == Call::Pass)
        && seat_calls(auction, 2)
            .filter(|&call| call != Call::Pass)
            .count()
            == 1
        && hand[suit].len() >= usize::from(support)
}

/// `level` of partner's overcall suit over RHO's cue-bid of it clears
/// [`overcall_raise_over_cue`][InstinctProfile::overcall_raise_over_cue]
///
/// False while the knob is `None`, unless they opened, partner overcalled
/// `suit` directly two levels lower, and RHO bid the same suit one level
/// lower.  At the four level the count is
/// [`overcall_raise_over_cue_four`][InstinctProfile::overcall_raise_over_cue_four].
fn overcall_raise_over_cue_now(level: u8, suit: Suit, hand: Hand, context: &Context<'_>) -> bool {
    let profile = pinned(context);
    let (Some(three), four) = (
        profile.overcall_raise_over_cue,
        profile.overcall_raise_over_cue_four,
    ) else {
        return false;
    };
    let Some(support) = (if level == 4 { four } else { Some(three) }) else {
        return false;
    };
    let &[
        ref passes @ ..,
        Call::Bid(_),
        Call::Bid(overcall),
        Call::Bid(cue),
    ] = context.auction()
    else {
        return false;
    };
    let strain = Strain::from(suit);
    passes.iter().all(|&call| call == Call::Pass)
        && overcall == Bid::new(level - 2, strain)
        && cue == Bid::new(level - 1, strain)
        && hand[suit].len() >= usize::from(support)
}

/// Three of partner's two-level overcall suit over RHO's raise of their
/// weak two clears
/// [`overcall_raise_over_weak_two_raise`][InstinctProfile::overcall_raise_over_weak_two_raise]
///
/// False while the knob is `None`, unless they opened `2♦`, `2♥` or `2♠`,
/// partner's two-level bid of `suit` is our side's only action, and RHO
/// raised the opening to three.
fn overcall_raise_over_weak_two_raise_now(suit: Suit, hand: Hand, context: &Context<'_>) -> bool {
    let Some(support) = pinned(context).overcall_raise_over_weak_two_raise else {
        return false;
    };
    let auction = context.auction();
    let &[
        ref passes @ ..,
        Call::Bid(opening),
        Call::Bid(overcall),
        Call::Bid(raise),
    ] = auction
    else {
        return false;
    };
    passes.iter().all(|&call| call == Call::Pass)
        && weak_two_suit(opening).is_some()
        && overcall == Bid::new(2, Strain::from(suit))
        && raise == Bid::new(3, opening.strain)
        && hand[suit].len() >= usize::from(support)
}

/// The seat of the raise over RHO's four-level bid: they opened, partner's
/// bid of `suit` below the four level is our side's only action, they have
/// not bid `suit`, and RHO's four-level suit bid is the last call
fn overcall_raise_over_four_seat(suit: Suit, context: &Context<'_>) -> bool {
    let auction = context.auction();
    let Some(&Call::Bid(rho)) = auction.last() else {
        return false;
    };
    let strain = Strain::from(suit);
    let mut partner = seat_calls(auction, 2).filter(|&call| call != Call::Pass);
    let overcall = partner.next();
    rho.level.get() == 4
        && rho.strain.suit().is_some()
        && opening_bid(auction).is_some_and(|(index, _)| !(auction.len() - index).is_multiple_of(2))
        && matches!(overcall, Some(Call::Bid(bid)) if bid.strain == strain && bid.level.get() < 4)
        && partner.next().is_none()
        && !context.they_bid(strain)
        && seat_calls(auction, 0).all(|call| call == Call::Pass)
}

/// Four of partner's major over RHO's four-level suit bid clears
/// [`overcall_raise_over_four`][InstinctProfile::overcall_raise_over_four]
///
/// False while the knob is `None`, for a minor, and outside
/// [`overcall_raise_over_four_seat`].
fn overcall_raise_over_four_now(suit: Suit, hand: Hand, context: &Context<'_>) -> bool {
    let Some(support) = pinned(context).overcall_raise_over_four else {
        return false;
    };
    Strain::from(suit).is_major()
        && overcall_raise_over_four_seat(suit, context)
        && hand[suit].len() >= usize::from(support)
        && raw_hcp(hand) >= pinned(context).overcall_raise_over_four_hcp
}

/// Five of partner's suit over RHO's four-level suit bid clears
/// [`overcall_raise_to_five`][InstinctProfile::overcall_raise_to_five]
///
/// False while the knob is `None` and outside
/// [`overcall_raise_over_four_seat`]; the rule's level test keeps it to the
/// auctions where four of the suit is gone.
fn overcall_raise_to_five_now(suit: Suit, hand: Hand, context: &Context<'_>) -> bool {
    let Some(support) = pinned(context).overcall_raise_to_five else {
        return false;
    };
    overcall_raise_over_four_seat(suit, context)
        && hand[suit].len() >= usize::from(support)
        && raw_hcp(hand) >= pinned(context).overcall_raise_over_four_hcp
}

/// The direct double of their `4♥` or `4♠` opening
/// ([`four_major_opening_double`][InstinctProfile::four_major_opening_double])
///
/// False while the knob is `None` and anywhere but `P* (4♥)` or `P* (4♠)`.
fn four_major_opening_double() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, context: &Context<'_>| {
        let Some(floor) = pinned(context).four_major_opening_double else {
            return false;
        };
        let &[ref passes @ .., Call::Bid(opening)] = context.auction() else {
            return false;
        };
        passes.iter().all(|&call| call == Call::Pass)
            && opening.level.get() == 4
            && opening.strain.is_major()
            && raw_hcp(hand) >= floor
    })
}

/// Opener's reopening double of a one- or two-level overcall on shortness
/// ([`opener_reopening_double`][InstinctProfile::opener_reopening_double],
/// [`opener_reopening_double_two`][InstinctProfile::opener_reopening_double_two])
///
/// False while the level's knob is `None`, unless we opened one of a suit,
/// LHO overcalled another suit at that level and both partner and RHO
/// passed.
fn opener_reopening_double() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, context: &Context<'_>| {
        let &[
            ..,
            Call::Bid(opening),
            Call::Bid(overcall),
            Call::Pass,
            Call::Pass,
        ] = context.auction()
        else {
            return false;
        };
        let (Some(ours), Some(theirs)) = (opening.strain.suit(), overcall.strain.suit()) else {
            return false;
        };
        let profile = pinned(context);
        let Some(most) = (match overcall.level.get() {
            1 => profile.opener_reopening_double,
            2 => profile.opener_reopening_double_two,
            _ => None,
        }) else {
            return false;
        };
        opener_reopening_now(context)
            && ours != theirs
            && hand[theirs].len() <= usize::from(most)
            && Suit::ASC
                .into_iter()
                .filter(|&suit| suit != ours && suit != theirs)
                .all(|suit| hand[suit].len() >= 3)
    })
}

/// The suit of a `2♦`, `2♥` or `2♠` bid
fn weak_two_suit(bid: Bid) -> Option<Suit> {
    bid.strain
        .suit()
        .filter(|&suit| bid.level.get() == 2 && suit != Suit::Clubs)
}

/// RHO's call over partner's one-level overcall in `suit`
///
/// `None` unless they opened at the one level, partner's one-level bid of
/// `suit` is our side's only action, and they have not bid `suit`.
fn rho_over_partners_one_level_overcall(suit: Suit, context: &Context<'_>) -> Option<Call> {
    let auction = context.auction();
    let &[.., Call::Bid(overcall), rho] = auction else {
        return None;
    };
    let strain = Strain::from(suit);
    (they_opened_at_one(auction)
        && overcall == Bid::new(1, strain)
        && !context.they_bid(strain)
        && seat_calls(auction, 0).all(|call| call == Call::Pass)
        && seat_calls(auction, 2)
            .filter(|&call| call != Call::Pass)
            .count()
            == 1)
        .then_some(rho)
}

/// The opponents opened this auction with a one-level bid
fn they_opened_at_one(auction: &[Call]) -> bool {
    opening_bid(auction).is_some_and(|(index, opening)| {
        opening.level.get() == 1 && !(auction.len() - index).is_multiple_of(2)
    })
}

/// Two of partner's one-level overcall suit clears
/// [`two_level_fit`][InstinctProfile::two_level_fit]
///
/// False while the knob is `None`, unless they opened at the one level,
/// partner's one-level bid of `suit` is our side's only action, and RHO
/// bid at the two level.  Over RHO's double
/// [`two_level_fit_doubled`][InstinctProfile::two_level_fit_doubled] is the
/// threshold.
fn two_level_fit_now(suit: Suit, hand: Hand, context: &Context<'_>) -> bool {
    let threshold = match rho_over_partners_one_level_overcall(suit, context) {
        Some(Call::Double) => pinned(context).two_level_fit_doubled,
        Some(Call::Bid(bid)) if bid.level.get() == 2 => pinned(context).two_level_fit,
        _ => None,
    };
    let shown = context.inferences().partner().length(suit).min;
    threshold.is_some_and(|fit| hand[suit].len() + usize::from(shown) >= usize::from(fit))
}

/// Three of partner's one-level overcall suit is the jump of
/// [`two_level_fit_jump_shortness`][InstinctProfile::two_level_fit_jump_shortness]
///
/// False while the knob is `None`, unless partner's one-level overcall is
/// our side's only action, RHO bid a suit at the two level, we have nine
/// known trumps, and a side suit is short enough.  The nine is a constant,
/// not [`two_level_fit`][InstinctProfile::two_level_fit].
fn two_level_fit_jump_now(suit: Suit, hand: Hand, context: &Context<'_>) -> bool {
    let Some(most) = pinned(context).two_level_fit_jump_shortness else {
        return false;
    };
    let rho_bid_a_suit = matches!(
        rho_over_partners_one_level_overcall(suit, context),
        Some(Call::Bid(bid)) if bid.level.get() == 2 && bid.strain.suit().is_some()
    );
    let shown = context.inferences().partner().length(suit).min;
    rho_bid_a_suit
        && hand[suit].len() + usize::from(shown) >= 9
        && Suit::ASC
            .into_iter()
            .any(|side| side != suit && hand[side].len() <= usize::from(most))
}

/// Partner's three of `suit`, our one-level overcall, is the bust jump of
/// [`two_level_fit_jump_shortness`][InstinctProfile::two_level_fit_jump_shortness]
///
/// False while the knob is `None`, unless the overcall and the jump are our
/// side's only actions and the jump was made directly over a two-level suit
/// bid that left two of `suit` available.
fn partner_jumped_on_a_bust(suit: Suit, context: &Context<'_>) -> bool {
    if pinned(context).two_level_fit_jump_shortness.is_none() {
        return false;
    }
    let auction = context.auction();
    let strain = Strain::from(suit);
    let only_action = |seat, bid| {
        seat_calls(auction, seat)
            .filter(|&call| call != Call::Pass)
            .eq([Call::Bid(bid)])
    };
    let jump = Bid::new(3, strain);
    they_opened_at_one(auction)
        && only_action(0, Bid::new(1, strain))
        && only_action(2, jump)
        && auction.windows(2).any(|pair| {
            matches!(pair, &[Call::Bid(theirs), Call::Bid(ours)]
                if ours == jump
                    && theirs.level.get() == 2
                    && theirs.strain.suit().is_some_and(|their| (their as u8) < (suit as u8)))
        })
}

/// Two of `suit`, opener's first suit, is the preference of
/// [`responder_preference`][InstinctProfile::responder_preference]
///
/// False while the knob is `None`, unless partner opened one of `suit` and
/// has just bid a lower new suit at the two level, RHO passed or doubled
/// it, an opponent has acted, and we have acted without bidding `suit`.
fn responder_preference_now(suit: Suit, hand: Hand, context: &Context<'_>) -> bool {
    let Some(surplus) = pinned(context).responder_preference else {
        return false;
    };
    let auction = context.auction();
    let [.., Call::Bid(rebid), Call::Pass | Call::Double] = auction else {
        return false;
    };
    let Some(second) = rebid.strain.suit() else {
        return false;
    };
    let first = Call::Bid(Bid::new(1, Strain::from(suit)));
    let partner_opened = opening_bid(auction).is_some_and(|(index, opening)| {
        (auction.len() - index) % 4 == 2 && Call::Bid(opening) == first
    });
    let partner_bids = seat_calls(auction, 2).filter(|&call| call != Call::Pass);
    let asked_for_it = matches!(second, Suit::Hearts | Suit::Spades)
        && seat_calls(auction, 0).any(|call| call == Call::Double);
    partner_opened
        && rebid.level.get() == 2
        && (second as u8) < (suit as u8)
        && partner_bids.eq([first, Call::Bid(*rebid)])
        && seat_calls(auction, 1)
            .chain(seat_calls(auction, 3))
            .any(|call| call != Call::Pass)
        && seat_calls(auction, 0).any(|call| call != Call::Pass)
        && !seat_calls(auction, 0).any(|call| call_suit(call) == Some(suit))
        && !asked_for_it
        && hand[suit].len() >= 2
        && hand[suit].len() >= hand[second].len() + usize::from(surplus)
}

/// Opener's minor, seen from responder's seat over opener's `1NT` rebid in a
/// contested auction: the auction half of
/// [`responder_minor_retreat`][InstinctProfile::responder_minor_retreat]
///
/// `None` unless partner's calls are one of a minor, which opened, and `1NT`,
/// RHO passed or doubled the `1NT`, an opponent has acted, and we have acted
/// without bidding the minor.  Also `None` when the opponents' only action is
/// a double directly over the opening: `1m (X) 1M - 1NT -` is the rebased XYZ
/// book, where two of a minor is artificial.
fn minor_retreat(auction: &[Call]) -> Option<Suit> {
    let notrump = Call::Bid(Bid::new(1, Strain::Notrump));
    let [.., rebid, Call::Pass | Call::Double] = auction else {
        return None;
    };
    let (index, opening) = opening_bid(auction)?;
    let suit = opening
        .strain
        .suit()
        .filter(|suit| matches!(suit, Suit::Clubs | Suit::Diamonds))?;
    let acted = |offset| seat_calls(auction, offset).filter(|&call| call != Call::Pass);
    let their_actions = acted(1).chain(acted(3)).count();
    let only_doubled_the_opening =
        their_actions == 1 && auction.get(index + 1) == Some(&Call::Double);
    (*rebid == notrump
        && (auction.len() - index) % 4 == 2
        && opening.level.get() == 1
        && acted(2).eq([Call::Bid(opening), notrump])
        && their_actions > 0
        && !only_doubled_the_opening
        && acted(0).next().is_some()
        && acted(0).all(|call| call_suit(call) != Some(suit)))
    .then_some(suit)
}

/// Two of `suit` is the retreat of
/// [`responder_minor_retreat`][InstinctProfile::responder_minor_retreat]
fn responder_minor_retreat_now(suit: Suit, hand: Hand, context: &Context<'_>) -> bool {
    pinned(context).responder_minor_retreat.is_some_and(|cap| {
        minor_retreat(context.auction()) == Some(suit)
            && hand[suit].len() >= 4
            && raw_hcp(hand) <= cap
    })
}

/// Opener's turn after the retreat of
/// [`responder_minor_retreat`][InstinctProfile::responder_minor_retreat],
/// which LHO passed or doubled
///
/// The retreat is judged on the auction before it, so a doubled XYZ relay in
/// an otherwise uncontested auction does not match.
fn opener_after_minor_retreat() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| {
        let [before @ .., Call::Bid(bid), Call::Pass | Call::Double] = context.auction() else {
            return false;
        };
        pinned(context).responder_minor_retreat.is_some()
            && minor_retreat(before).is_some_and(|minor| *bid == Bid::new(2, Strain::from(minor)))
    })
}

/// Our suit at `level` over their game or higher suit bid clears
/// [`game_level_fit`][InstinctProfile::game_level_fit]
///
/// False while the knob is `None`, at any level but the cheapest four- or
/// five-level bid of the suit, in a suit they bid, over their notrump, and
/// over their four of a minor, which is not a game.
fn game_level_fit_now(suit: Suit, level: u8, hand: Hand, context: &Context<'_>) -> bool {
    let profile = pinned(context);
    let Some(fit) = profile.game_level_fit else {
        return false;
    };
    let shown = context.inferences().partner().length(suit).min;
    // A game or higher: four of a minor is neither, notrump is out.
    let Some((their_level, their_suit)) = their_live_game_bid(context)
        .and_then(|theirs| Some((theirs.level.get(), theirs.strain.suit()?)))
        .filter(|&(their_level, their_suit)| {
            if their_level >= 5 {
                profile.game_level_fit_over_five
            } else {
                matches!(their_suit, Suit::Hearts | Suit::Spades)
            }
        })
    else {
        return false;
    };
    // Shortness in their major game's suit is worth a trump
    // (`game_level_fit_shortness`); over the five level a singleton lost.
    let short = their_level == 4
        && profile
            .game_level_fit_shortness
            .is_some_and(|most| hand[their_suit].len() <= usize::from(most));
    // With the penalty double's count the fit bid asks fewer trumps
    // (`high_level_double_fit`), never more than the plain count does.
    let plain = usize::from(fit).saturating_sub(usize::from(short));
    let need = profile
        .high_level_double_fit
        .filter(|_| their_level == 4 && high_level_double_count(hand, context))
        .filter(|_| {
            profile
                .high_level_double_fit_their_length
                .is_none_or(|most| hand[their_suit].len() <= usize::from(most))
        })
        .map_or(plain, |strong| plain.min(usize::from(strong)));
    (4..=5).contains(&level)
        && !context.they_bid(Strain::from(suit))
        && context
            .min_level(Strain::from(suit))
            .is_some_and(|min| min.get() == level)
        && hand[suit].len() + usize::from(shown) >= need + usize::from(level - 4)
}

/// The suit to run to from RHO's double of partner's artificial bid
/// ([`doubled_artificial_runout`][InstinctProfile::doubled_artificial_runout])
///
/// `None` while the knob is off, unless RHO has just doubled partner's bid,
/// when the reading leaves the bid natural, with five cards of our own in
/// the doubled suit, and when partner has shown nowhere to go.
///
/// `ponytail:` a doubled relay that shows no suit (an XYZ `2♣`, Stayman by
/// an overcaller) still passes unless a suit partner showed earlier makes a
/// seven-card fit; the floor cannot tell it from an unread natural bid.  The
/// systems-on `(X)` tail in the book is the upgrade.
fn doubled_artificial_runout_suit(hand: Hand, context: &Context<'_>) -> Option<Suit> {
    if !pinned(context).doubled_artificial_runout {
        return None;
    }
    let &[.., Call::Bid(doubled), Call::Double] = context.auction() else {
        return None;
    };
    let inferences = context.inferences();
    let partner = inferences.partner();
    let shown = |suit: Suit| usize::from(partner.length(suit).min);
    let artificial = match doubled.strain.suit() {
        Some(suit) => shown(suit) < 3 && hand[suit].len() < 5,
        None => doubled.level.get() >= 2 && Suit::ASC.into_iter().any(|suit| shown(suit) >= 5),
    };
    if !artificial {
        return None;
    }
    Suit::ASC
        .into_iter()
        .filter(|&suit| {
            Some(suit) != doubled.strain.suit()
                && !context.they_bid(Strain::from(suit))
                && (shown(suit) >= 5 || (shown(suit) >= 4 && hand[suit].len() + shown(suit) >= 7))
        })
        .filter_map(|suit| {
            let level = context.min_level(Strain::from(suit))?.get();
            (level <= 4).then_some((suit, level))
        })
        // The longest known fit; among equals the cheapest bid.
        .max_by_key(|&(suit, level)| {
            (
                hand[suit].len() + shown(suit),
                core::cmp::Reverse((level, suit as u8)),
            )
        })
        .map(|(suit, _)| suit)
}

/// Our side holds the count for a penalty double of their four- or five-level
/// suit bid ([`high_level_double`][InstinctProfile::high_level_double],
/// [`double_over_our_game`][InstinctProfile::double_over_our_game])
///
/// False while both knobs are `None`, over their notrump, over a doubled bid
/// and from the six level.  The count is our HCP plus the HCP floor partner
/// has shown, the defensive figure: support points count ruffs we will not
/// take.
fn high_level_double() -> Cons<impl Constraint + Clone> {
    pred(high_level_double_count)
}

/// The test of [`high_level_double`], shared with the fit bid it yields to
/// ([`high_level_double_fit`][InstinctProfile::high_level_double_fit])
fn high_level_double_count(hand: Hand, context: &Context<'_>) -> bool {
    let profile = pinned(context);
    let over_our_game = profile
        .double_over_our_game
        .filter(|_| our_last_bid_is_game(context.auction()));
    let Some(count) = [profile.high_level_double, over_our_game]
        .into_iter()
        .flatten()
        .min()
    else {
        return false;
    };
    let inferences = context.inferences();
    let partner = inferences.partner();
    let shown = partner
        .strength
        .hcp_floor()
        .unwrap_or_else(|| partner.strength.shown_floor());
    their_live_game_bid(context)
        .is_some_and(|theirs| theirs.strain.suit().is_some() && theirs.level.get() <= 5)
        && raw_hcp(hand) + shown >= count
}

/// Their suit when `auction` leaves us in the pass-out seat over their
/// one-level suit opening: `P* (1x) - -`
fn balancing_seat(auction: &[Call]) -> Option<Suit> {
    let &[ref passes @ .., Call::Bid(opening), Call::Pass, Call::Pass] = auction else {
        return None;
    };
    (opening.level.get() == 1 && passes.iter().all(|&call| call == Call::Pass))
        .then(|| opening.strain.suit())
        .flatten()
}

/// The light takeout double of the pass-out seat
/// ([`balancing_double`][InstinctProfile::balancing_double])
///
/// False while the knob is `None`.  Short in their suit with support for the
/// other three, so whatever partner advances has a fit.
fn balancing_double() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, context: &Context<'_>| {
        let Some(floor) = pinned(context).balancing_double else {
            return false;
        };
        balancing_seat(context.auction()).is_some_and(|theirs| {
            raw_hcp(hand) >= floor
                && Suit::ASC.into_iter().all(|suit| {
                    if suit == theirs {
                        hand[suit].len() <= 2
                    } else {
                        hand[suit].len() >= 3
                    }
                })
        })
    })
}

/// Partner's live double was a
/// [`balancing_double`][InstinctProfile::balancing_double], so our jumps
/// give back the king he borrowed
///
/// `notrump` asks for the `3NT` half, which
/// [`balancing_double_over_weak_two_notrump_give_back`][InstinctProfile::balancing_double_over_weak_two_notrump_give_back]
/// can drop facing the double of their weak two.
fn advancing_a_balancing_double(notrump: bool) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| {
        let auction = context.auction();
        let profile = pinned(context);
        auction
            .iter()
            .rposition(|&call| call == Call::Double)
            .is_some_and(|index| {
                let before = &auction[..index];
                profile.balancing_double.is_some() && balancing_seat(before).is_some()
                    || profile.balancing_double_over_raise_give_back
                        && profile.balancing_double_over_raise.is_some()
                        && raise_passed_out_seat(before).is_some()
                    || profile.balancing_double_over_response.is_some()
                        && response_passed_out_seat(before).is_some()
                    || profile.balancing_double_over_weak_two.is_some()
                        && (!notrump || profile.balancing_double_over_weak_two_notrump_give_back)
                        && preempt_passed_out_seat(before)
                            .is_some_and(|opening| opening.level.get() == 2)
            })
    })
}

/// Their major when `auction` leaves us in the pass-out seat after their
/// single raise: `P* (1M) - (2M) - -`
fn raise_passed_out_seat(auction: &[Call]) -> Option<Suit> {
    let &[
        ref passes @ ..,
        Call::Bid(opening),
        Call::Pass,
        Call::Bid(raise),
        Call::Pass,
        Call::Pass,
    ] = auction
    else {
        return None;
    };
    opening.strain.suit().filter(|major| {
        matches!(major, Suit::Hearts | Suit::Spades)
            && opening.level.get() == 1
            && raise == Bid::new(2, opening.strain)
            && passes.iter().all(|&call| call == Call::Pass)
    })
}

/// The takeout double after their raise is passed round to us
/// ([`balancing_double_over_raise`][InstinctProfile::balancing_double_over_raise])
///
/// False while the knob is `None`.  At most three cards in their major and
/// three or more in each other suit, so a flat hand qualifies.
fn balancing_double_over_raise() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, context: &Context<'_>| {
        let Some(floor) = pinned(context).balancing_double_over_raise else {
            return false;
        };
        raise_passed_out_seat(context.auction()).is_some_and(|theirs| {
            raw_hcp(hand) >= floor
                && Suit::ASC.into_iter().all(|suit| {
                    if suit == theirs {
                        hand[suit].len() <= 3
                    } else {
                        hand[suit].len() >= 3
                    }
                })
        })
    })
}

/// Their opening when `auction` leaves us in the pass-out seat over their
/// weak two or three-level suit opening: `P* (2♦) - -` to `P* (3♠) - -`
fn preempt_passed_out_seat(auction: &[Call]) -> Option<Bid> {
    let &[ref passes @ .., Call::Bid(opening), Call::Pass, Call::Pass] = auction else {
        return None;
    };
    (passes.iter().all(|&call| call == Call::Pass)
        && (weak_two_suit(opening).is_some()
            || opening.level.get() == 3 && opening.strain.suit().is_some()))
    .then_some(opening)
}

/// The takeout double after their weak two is passed round to us
/// ([`balancing_double_over_weak_two`][InstinctProfile::balancing_double_over_weak_two])
///
/// False while the knob is `None`.  The shape of
/// [`balancing_double`][InstinctProfile::balancing_double]: at most two
/// cards in their suit and three or more in each other suit.
fn balancing_double_over_weak_two() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, context: &Context<'_>| {
        let Some(floor) = pinned(context).balancing_double_over_weak_two else {
            return false;
        };
        preempt_passed_out_seat(context.auction())
            .and_then(weak_two_suit)
            .is_some_and(|theirs| {
                raw_hcp(hand) >= floor
                    && Suit::ASC.into_iter().all(|suit| {
                        if suit == theirs {
                            hand[suit].len() <= 2
                        } else {
                            hand[suit].len() >= 3
                        }
                    })
            })
    })
}

/// Their response suit and the unbid pair's complement when `auction`
/// leaves us in the pass-out seat after their one-level response:
/// `P* (1x) - (1y) - -`
fn response_passed_out_seat(auction: &[Call]) -> Option<(Suit, Suit)> {
    let &[
        ref passes @ ..,
        Call::Bid(opening),
        Call::Pass,
        Call::Bid(response),
        Call::Pass,
        Call::Pass,
    ] = auction
    else {
        return None;
    };
    (opening.level.get() == 1
        && response.level.get() == 1
        && passes.iter().all(|&call| call == Call::Pass))
    .then(|| opening.strain.suit().zip(response.strain.suit()))
    .flatten()
}

/// The takeout double after their one-level response is passed round to us
/// ([`balancing_double_over_response`][InstinctProfile::balancing_double_over_response])
///
/// False while the knob is `None`.  At most three cards in the suit they
/// play and three or more in each unbid suit.
fn balancing_double_over_response() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, context: &Context<'_>| {
        let Some(floor) = pinned(context).balancing_double_over_response else {
            return false;
        };
        response_passed_out_seat(context.auction()).is_some_and(|(opened, live)| {
            raw_hcp(hand) >= floor
                && hand[live].len() <= 3
                && Suit::ASC
                    .into_iter()
                    .filter(|&suit| suit != opened && suit != live)
                    .all(|suit| hand[suit].len() >= 3)
        })
    })
}

/// Their suit where
/// [`balancing_double_before_notrump`][InstinctProfile::balancing_double_before_notrump]
/// binds: `P* (1M) - -` and, from `Some(2)`, `P* (2M) - -`, their major
fn balancing_notrump_seat(context: &Context<'_>) -> Option<Suit> {
    let level = pinned(context).balancing_double_before_notrump?;
    let auction = context.auction();
    balancing_seat(auction)
        .or_else(|| {
            preempt_passed_out_seat(auction)
                .filter(|_| level >= 2)
                .and_then(weak_two_suit)
        })
        .filter(|theirs| matches!(theirs, Suit::Hearts | Suit::Spades))
}

/// The pass-out seat holds a double where
/// [`balancing_double_before_notrump`][InstinctProfile::balancing_double_before_notrump]
/// asks for one before `3NT`
///
/// False while the knob is `None`.  The hand is 17 HCP or the shape of
/// [`balancing_double`][InstinctProfile::balancing_double]; the caller adds
/// the `3NT` rule's own test.  Over their one of a major
/// [`balancing_double_before_notrump_one_level_length`][InstinctProfile::balancing_double_before_notrump_one_level_length]
/// caps the 17 HCP hand's length in their suit.
fn balancing_double_before_notrump() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, context: &Context<'_>| {
        balancing_notrump_seat(context).is_some_and(|theirs| {
            let too_long = pinned(context)
                .balancing_double_before_notrump_one_level_length
                .is_some_and(|most| {
                    balancing_seat(context.auction()).is_some()
                        && hand[theirs].len() > usize::from(most)
                });
            raw_hcp(hand) >= 17 && !too_long
                || Suit::ASC.into_iter().all(|suit| {
                    if suit == theirs {
                        hand[suit].len() <= 2
                    } else {
                        hand[suit].len() >= 3
                    }
                })
        })
    })
}

/// RHO doubled partner's two-level overcall of their `1NT` opening, our
/// side's only action: `P* (1NT) 2x (X)`
fn notrump_overcall_doubled_now(context: &Context<'_>) -> bool {
    matches!(
        context.auction(),
        [passes @ .., Call::Bid(opening), Call::Bid(overcall), Call::Double]
            if *opening == Bid::new(1, Strain::Notrump)
                && overcall.level.get() == 2
                && overcall.strain.suit().is_some()
                && passes.iter().all(|&call| call == Call::Pass)
    )
}

/// Four of the major we opened over RHO's four-level suit bid, facing
/// partner's cue raise
/// ([`cue_raise_game_over_four`][InstinctProfile::cue_raise_game_over_four])
///
/// False while the knob is off, for a minor, and unless our one-level
/// opening of `suit` and partner's one bid in another strain are our
/// side's only actions, partner has shown three cards in `suit`, and RHO's
/// four-level suit bid is the last call.
fn cue_raise_game_over_four_now(suit: Suit, context: &Context<'_>) -> bool {
    let auction = context.auction();
    let Some(&Call::Bid(rho)) = auction.last() else {
        return false;
    };
    let strain = Strain::from(suit);
    let mut mine = seat_calls(auction, 0).filter(|&call| call != Call::Pass);
    let mut partner = seat_calls(auction, 2).filter(|&call| call != Call::Pass);
    pinned(context).cue_raise_game_over_four
        && strain.is_major()
        && rho.level.get() == 4
        && rho.strain.suit().is_some()
        && opening_bid(auction).is_some_and(|(index, opening)| {
            opening == Bid::new(1, strain) && (auction.len() - index).is_multiple_of(4)
        })
        && mine.next().is_some()
        && mine.next().is_none()
        && matches!(partner.next(), Some(Call::Bid(bid)) if bid.strain != strain)
        && partner.next().is_none()
        && context.inferences().partner().length(suit).min >= 3
}

/// Four of the major partner preferred at the three level after our unusual
/// `2NT`
/// ([`unusual_notrump_game_raise`][InstinctProfile::unusual_notrump_game_raise])
///
/// False while the knob is `None`, for a minor, and unless they opened one
/// of a suit, our `2NT` and partner's three of `suit` are our side's only
/// actions, RHO passed, they have not bid `suit`, and we hold five cards in
/// it and five in another suit.
fn unusual_notrump_game_raise_now(suit: Suit, hand: Hand, context: &Context<'_>) -> bool {
    let Some(floor) = pinned(context).unusual_notrump_game_raise else {
        return false;
    };
    let auction = context.auction();
    let strain = Strain::from(suit);
    let two_notrump = Call::Bid(Bid::new(2, Strain::Notrump));
    let preference = Call::Bid(Bid::new(3, strain));
    strain.is_major()
        && matches!(auction, [.., Call::Pass, _, Call::Pass])
        && opening_bid(auction).is_some_and(|(index, opening)| {
            opening.level.get() == 1
                && opening.strain.suit().is_some()
                && !(auction.len() - index).is_multiple_of(2)
        })
        && seat_calls(auction, 0)
            .filter(|&call| call != Call::Pass)
            .eq([two_notrump])
        && seat_calls(auction, 2)
            .filter(|&call| call != Call::Pass)
            .eq([preference])
        && !context.they_bid(strain)
        && hand[suit].len() >= 5
        && Suit::ASC
            .into_iter()
            .any(|other| other != suit && hand[other].len() >= 5)
        && raw_hcp(hand) >= floor
}

/// Opener's redouble after `P* 1x - - (X)`
/// ([`opener_redouble`][InstinctProfile::opener_redouble])
///
/// False while the knob is `None`.
fn opener_redouble() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, context: &Context<'_>| {
        let Some(floor) = pinned(context).opener_redouble else {
            return false;
        };
        matches!(
            context.auction(),
            [passes @ .., Call::Bid(opening), Call::Pass, Call::Pass, Call::Double]
                if opening.level.get() == 1
                    && opening.strain.suit().is_some()
                    && passes.iter().all(|&call| call == Call::Pass)
        ) && raw_hcp(hand) >= floor
    })
}

/// The player to act bid `suit` before partner did
///
/// Our side's calls sit at even distances from the end of the auction, the
/// player's own at multiples of four (see [`i_bid_suit`]).
fn i_named_suit_first(suit: Suit) -> Cons<impl Constraint + Clone> {
    let strain = Strain::from(suit);
    pred(move |_: Hand, context: &Context<'_>| {
        let auction = context.auction();
        let len = auction.len();
        auction
            .iter()
            .enumerate()
            .find(|&(index, &call)| {
                (len - index).is_multiple_of(2)
                    && matches!(call, Call::Bid(bid) if bid.strain == strain)
            })
            .is_some_and(|(index, _)| (len - index).is_multiple_of(4))
    })
}

/// RHO bid at the one level over partner's takeout double of their
/// one-level suit opening: `P* (1x) X (1y)`, also after a balancing double
fn free_advance_seat(auction: &[Call]) -> bool {
    let &[ref before @ .., Call::Double, Call::Bid(rho)] = auction else {
        return false;
    };
    let mut acts = before.iter().filter(|&&call| call != Call::Pass);
    rho.level.get() == 1
        && matches!(
            acts.next(),
            Some(Call::Bid(opening)) if opening.level.get() == 1 && opening.strain.suit().is_some()
        )
        && acts.next().is_none()
}

/// The free advance of partner's takeout double
/// ([`free_advance`][InstinctProfile::free_advance])
///
/// False while the knob is `None`.  Hand-conditioned on HCP only; the rule
/// adds the five-card suit.
fn free_advance() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, context: &Context<'_>| {
        pinned(context)
            .free_advance
            .is_some_and(|floor| raw_hcp(hand) >= floor && free_advance_seat(context.auction()))
    })
}

/// The seat of the notrump advance
/// ([`overcall_notrump_advance`][InstinctProfile::overcall_notrump_advance]):
/// partner's suit and the level of the overcall
///
/// They opened in a suit, partner's non-jump suit bid at the two or three
/// level is our side's only action and the last bid, and RHO passed.
fn notrump_advance_seat(auction: &[Call]) -> Option<(Suit, u8)> {
    let &[.., Call::Bid(overcall), Call::Pass] = auction else {
        return None;
    };
    let suit = overcall.strain.suit()?;
    let level = overcall.level.get();
    let (index, opening) = opening_bid(auction)?;
    let before = auction[..auction.len() - 2]
        .iter()
        .rev()
        .find_map(|&call| match call {
            Call::Bid(bid) => Some(bid),
            _ => None,
        })?;
    // A jump is preemptive and promises no values for notrump.
    let cheapest = if Bid::new(before.level.get(), overcall.strain) > before {
        before.level.get()
    } else {
        before.level.get() + 1
    };
    (opening.strain.suit().is_some()
        && !(auction.len() - index).is_multiple_of(2)
        && (2..=3).contains(&level)
        && level == cheapest
        && seat_calls(auction, 0).all(|call| call == Call::Pass)
        && seat_calls(auction, 2)
            .filter(|&call| call != Call::Pass)
            .count()
            == 1)
        .then_some((suit, level))
}

/// The notrump advance at `level` clears
/// [`overcall_notrump_advance`][InstinctProfile::overcall_notrump_advance]
///
/// False while the knob is `None`.  The rule adds the stopper.
fn overcall_notrump_advance(level: u8) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        let Some(floor) = pinned(context).overcall_notrump_advance else {
            return false;
        };
        let Some((suit, overcall)) = notrump_advance_seat(context.auction()) else {
            return false;
        };
        let hcp = raw_hcp(hand);
        let values = match (overcall, level) {
            (2, 2) => (floor..floor.saturating_add(5)).contains(&hcp),
            (2, 3) => hcp >= floor.saturating_add(5),
            (3, 3) => hcp >= floor.saturating_add(2),
            _ => false,
        };
        values && (matches!(suit, Suit::Clubs | Suit::Diamonds) || hand[suit].len() <= 2)
    })
}

/// Our two-level overcall in `suit` faces partner's `2NT` advance
/// ([`overcall_notrump_advance`][InstinctProfile::overcall_notrump_advance])
/// and RHO passed
///
/// False while the knob is `None`.
fn answering_notrump_advance(suit: Suit, context: &Context<'_>) -> bool {
    let auction = context.auction();
    let &[
        ..,
        Call::Bid(overcall),
        Call::Pass,
        Call::Bid(advance),
        Call::Pass,
    ] = auction
    else {
        return false;
    };
    pinned(context).overcall_notrump_advance.is_some()
        && advance == Bid::new(2, Strain::Notrump)
        && overcall.strain == Strain::from(suit)
        && notrump_advance_seat(&auction[..auction.len() - 2]).is_some()
}

/// The new-suit advance of partner's simple overcall in `suit`
/// ([`advance_new_suit`][InstinctProfile::advance_new_suit])
///
/// False while the knob is `None`.  The rule adds the cheapest level and
/// that they have not bid the suit.
fn advance_new_suit(suit: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        let auction = context.auction();
        let Some(most) = pinned(context).advance_new_suit else {
            return false;
        };
        let Some((x, y, overcall_index, level)) = overcall_shape(auction) else {
            return false;
        };
        // Partner's overcall, our first turn since, and RHO did not double.
        if overcall_index + 2 != auction.len() || suit == y {
            return false;
        }
        let rho_passed = match auction[overcall_index + 1] {
            Call::Pass => true,
            Call::Bid(_) => false,
            _ => return false,
        };
        // In the Rubens band the two-level call is a transfer, not a suit.
        let transfer = context.reading_profile().rubens_advances
            && rho_passed
            && level == 1
            && (x as u8) <= (suit as u8)
            && (suit as u8) < (y as u8);
        let length = hand[suit].len();
        !transfer
            && raw_hcp(hand) >= 6
            && (length >= 6 || length == 5 && hand[y].len() <= usize::from(most))
    })
}

/// The one-level new-suit advance of partner's one-level overcall in `suit`
/// ([`advance_one_level`][InstinctProfile::advance_one_level])
///
/// False while the knob is `None`.  The rule adds the length the call
/// reads as, the level, the order among our suits and that they have not
/// bid the suit.
fn advance_one_level(suit: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        let profile = pinned(context);
        profile.advance_one_level.is_some_and(|cards| {
            advance_of_overcall(context).is_some_and(|(_, y, level)| {
                level == 1
                    && suit != y
                    && raw_hcp(hand) >= 6
                    && hand[suit].len() >= usize::from(cards)
                    && hand[y].len() <= usize::from(profile.advance_one_level_support)
            })
        })
    })
}

/// A four-card major at the one level with shortness in partner's suit
/// ([`advance_one_level_four_support`][InstinctProfile::advance_one_level_four_support])
///
/// False while either knob is `None`.  The rule adds the four cards the
/// call reads as, the level and that they have not bid the suit.
fn advance_one_level_four(suit: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        let profile = pinned(context);
        profile.advance_one_level.is_some()
            && profile
                .advance_one_level_four_support
                .is_some_and(|support| {
                    advance_of_overcall(context).is_some_and(|(_, y, level)| {
                        level == 1
                            && suit != y
                            && raw_hcp(hand) >= profile.advance_one_level_four_hcp
                            && hand[y].len() <= usize::from(support)
                    })
                })
    })
}

/// The new-suit advance of partner's overcall of their preempt in `suit`
/// ([`preempt_advance_new_suit`][InstinctProfile::preempt_advance_new_suit])
///
/// False while the knob is `None`.  The rule adds the five cards, the
/// cheapest level and that they have not bid the suit.
fn preempt_advance_new_suit(suit: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        let auction = context.auction();
        let Some(floor) = pinned(context).preempt_advance_new_suit else {
            return false;
        };
        let Some((open_index, opening)) = opening_bid(auction) else {
            return false;
        };
        // A weak two (`2♣` is strong) or a three-level suit opening.
        let preempt = match (opening.level.get(), opening.strain.suit()) {
            (2, Some(x)) => x != Suit::Clubs,
            (3, Some(_)) => true,
            _ => false,
        };
        // Partner's suit overcall, RHO's pass, and our first turn since.
        preempt
            && auction.len() == open_index + 3
            && auction[open_index + 2] == Call::Pass
            && matches!(
                auction[open_index + 1],
                Call::Bid(overcall)
                    if overcall.level.get() <= 3
                        && overcall.strain.suit().is_some_and(|y| y != suit)
            )
            && raw_hcp(hand) >= floor
    })
}

/// The overcaller's return to `suit` over partner's new-suit advance of our
/// overcall of their preempt
/// ([`preempt_advance_rebid`][InstinctProfile::preempt_advance_rebid])
///
/// False while the knob is `None`.  The rule adds the six cards and the
/// cheapest level.
fn preempt_advance_rebid(suit: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        let Some(most) = pinned(context).preempt_advance_rebid else {
            return false;
        };
        // `(preempt) overcall - advance -` to us, the overcall in `suit`.
        let [
            ..,
            Call::Bid(overcall),
            Call::Pass,
            Call::Bid(advance),
            Call::Pass,
        ] = context.auction()
        else {
            return false;
        };
        let Some((open_index, opening)) = opening_bid(context.auction()) else {
            return false;
        };
        // A weak two (`2♣` is strong) or a three-level suit opening.
        let preempt = match (opening.level.get(), opening.strain.suit()) {
            (2, Some(x)) => x != Suit::Clubs,
            (3, Some(_)) => true,
            _ => false,
        };
        // Partner's suit is a new one: their suit would be a cue-bid.
        preempt
            && context.auction().len() == open_index + 5
            && overcall.strain == Strain::from(suit)
            && advance.strain != opening.strain
            && advance.strain.suit().is_some_and(|partners| {
                partners != suit && hand[partners].len() <= usize::from(most)
            })
    })
}

/// The takeout doubler's own `suit` over partner's advance
/// ([`doubler_new_suit`][InstinctProfile::doubler_new_suit])
///
/// False while the knob is `None`.  The rule adds the five cards, the
/// cheapest level and that they have not bid the suit.
fn doubler_new_suit(suit: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        pinned(context).doubler_new_suit.is_some_and(|floor| {
            raw_hcp(hand) >= floor && doubled_then_suit_advance(context.auction(), suit)
        })
    })
}

/// The takeout double at `double` was its side's first action, of their
/// suit bid, with no notrump of theirs under it (every bid before it is
/// theirs)
fn first_takeout_double(before: &[Call]) -> bool {
    before
        .iter()
        .rev()
        .skip(1)
        .step_by(2)
        .all(|&call| call == Call::Pass)
        && before
            .iter()
            .rev()
            .find(|&&call| call != Call::Pass)
            .is_some_and(|call| matches!(call, Call::Bid(bid) if bid.strain.suit().is_some()))
        && !before
            .iter()
            .any(|call| matches!(call, Call::Bid(bid) if bid.strain == Strain::Notrump))
}

/// `auction` ends `X - NT -`: a first takeout double of their one-level suit
/// bid, LHO's pass, partner's `1NT` or `2NT` advance and RHO's pass
///
/// The shape [`doubler_new_suit_over_notrump`][InstinctProfile::doubler_new_suit_over_notrump]
/// bids in; the natural walk reads the doubler's suit off the same test.
/// Over a double of a two-level bid `2NT` is Lebensohl or a scramble, not
/// this.
pub(crate) fn doubled_then_notrump_advance(auction: &[Call]) -> bool {
    let [
        before @ ..,
        Call::Double,
        Call::Pass,
        Call::Bid(advance),
        Call::Pass,
    ] = auction
    else {
        return false;
    };
    let one_level = before
        .iter()
        .rev()
        .find(|&&call| call != Call::Pass)
        .is_some_and(|call| matches!(call, Call::Bid(bid) if bid.level.get() == 1));
    advance.strain == Strain::Notrump
        && advance.level.get() <= 2
        && one_level
        && first_takeout_double(before)
}

/// `auction` ends `X - advance -`: a first takeout double, LHO's pass,
/// partner's advance in a suit other than `suit` and RHO's pass
///
/// The shape [`doubler_new_suit`][InstinctProfile::doubler_new_suit] bids
/// in, shared with the natural walk
/// ([`ReadingProfile::doubler_suit`][super::inference::ReadingProfile::doubler_suit]).
pub(crate) fn doubled_then_suit_advance(auction: &[Call], suit: Suit) -> bool {
    let [
        before @ ..,
        Call::Double,
        Call::Pass,
        Call::Bid(advance),
        Call::Pass,
    ] = auction
    else {
        return false;
    };
    // Our side's first action, and a double of their suit bid.
    let first_action = before
        .iter()
        .rev()
        .skip(1)
        .step_by(2)
        .all(|&call| call == Call::Pass);
    let takeout = before
        .iter()
        .rev()
        .find(|&&call| call != Call::Pass)
        .is_some_and(|call| matches!(call, Call::Bid(bid) if bid.strain.suit().is_some()));
    first_action && takeout && advance.strain.suit().is_some_and(|p| p != suit)
}

/// `auction` ends `X lho partner rho` with the tail contested: a first
/// takeout double, nobody doubling since, and either LHO bid and partner
/// passed or partner bid a suit other than `suit` and an opponent bid
///
/// The shape
/// [`doubler_new_suit_contested`][InstinctProfile::doubler_new_suit_contested]
/// bids in, shared with the natural walk
/// ([`ReadingProfile::doubler_suit`][super::inference::ReadingProfile::doubler_suit]).
pub(crate) fn doubled_then_contested(auction: &[Call], suit: Suit) -> bool {
    // `X lho partner rho` to us, nobody doubling since.
    let [before @ .., Call::Double, lho, partner, rho] = auction else {
        return false;
    };
    let bid = |call: &Call| matches!(call, Call::Bid(_));
    let undoubled = |call: &Call| matches!(call, Call::Pass | Call::Bid(_));
    // Partner silent over LHO's bid, or in another suit with an
    // opponent bidding.  `X - - (bid)` was partner's penalty pass, and
    // `X - advance -` is `doubler_new_suit`.
    let contested = match partner {
        Call::Pass => bid(lho),
        Call::Bid(advance) => {
            advance.strain.suit().is_some_and(|p| p != suit) && (bid(lho) || bid(rho))
        }
        _ => false,
    };
    contested && undoubled(lho) && undoubled(rho) && first_takeout_double(before)
}

/// The takeout doubler's own suit over partner's notrump advance
/// ([`doubler_new_suit_over_notrump`][InstinctProfile::doubler_new_suit_over_notrump])
///
/// False while the knob is `None`.  The rule adds the five cards, the
/// cheapest level and that they have not bid the suit.
fn doubler_new_suit_over_notrump() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, context: &Context<'_>| {
        pinned(context)
            .doubler_new_suit_over_notrump
            .is_some_and(|floor| {
                raw_hcp(hand) >= floor && doubled_then_notrump_advance(context.auction())
            })
    })
}

/// Advancer's answer to the doubler's suit over our notrump advance
/// ([`doubler_new_suit_over_notrump`][InstinctProfile::doubler_new_suit_over_notrump]):
/// the auction ends `X - NT - y -` with `y` the `suit`, or any suit for
/// `None`
///
/// False while the knob is `None`.  The suit forces to game, so the two
/// answers (`4M` on three cards, else `3NT`) leave no pass.
fn answers_doubler_new_suit(suit: Option<Suit>) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| {
        let [before @ .., Call::Bid(rebid), Call::Pass] = context.auction() else {
            return false;
        };
        pinned(context).doubler_new_suit_over_notrump.is_some()
            && rebid.level.get() <= 3
            && rebid.strain.suit().is_some_and(|y| suit.is_none_or(|s| s == y))
            && doubled_then_notrump_advance(before)
            // Their suits are not ours to bid: `(1♣) X - 1NT - 2♣` is a cue.
            && !before
                .iter()
                .rev()
                .skip(4)
                .step_by(2)
                .any(|call| matches!(call, Call::Bid(bid) if bid.strain == rebid.strain))
    })
}

/// The takeout doubler's own `suit` once they have bid over the double
/// ([`doubler_new_suit_contested`][InstinctProfile::doubler_new_suit_contested])
///
/// False while the knob is `None`.  The rule adds the five cards, the
/// cheapest level and that they have not bid the suit;
/// [`doubler_new_suit_contested_length`][InstinctProfile::doubler_new_suit_contested_length]
/// and
/// [`doubler_new_suit_contested_major_double`][InstinctProfile::doubler_new_suit_contested_major_double]
/// narrow it here.
fn doubler_new_suit_contested(suit: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        let profile = pinned(context);
        let Some(floor) = profile.doubler_new_suit_contested else {
            return false;
        };
        // `doubler_new_suit_contested_major_double`: four cards in another
        // major nobody has bid leave the hand to the second double.
        let unbid_major = [Suit::Spades, Suit::Hearts].iter().any(|&major| {
            major != suit
                && hand[major].len() >= 4
                && !context
                    .auction()
                    .iter()
                    .any(|call| matches!(call, Call::Bid(bid) if bid.strain.suit() == Some(major)))
        });
        doubled_then_contested(context.auction(), suit)
            && hand[suit].len() >= usize::from(profile.doubler_new_suit_contested_length)
            && !(profile.doubler_new_suit_contested_major_double && unbid_major)
            && point_count_on(context.reading_profile().point_scale, hand) >= floor
    })
}

/// RHO's response to LHO's one-level opening while our side has only
/// passed: `P* (1x) - (y)`
fn rho_response(auction: &[Call]) -> Option<Bid> {
    let &[
        ref before @ ..,
        Call::Bid(opening),
        Call::Pass,
        Call::Bid(response),
    ] = auction
    else {
        return None;
    };
    (opening.level.get() == 1 && before.iter().all(|&call| call == Call::Pass)).then_some(response)
}

/// RHO's response is a suit at the two level
fn over_two_level_response(context: &Context<'_>) -> bool {
    rho_response(context.auction())
        .is_some_and(|bid| bid.level.get() == 2 && bid.strain.suit().is_some())
}

/// The simple three-level overcall on six cards
/// ([`three_level_overcall_six`][InstinctProfile::three_level_overcall_six])
///
/// False while the knob is `None`.  The rule adds the six cards the call
/// reads as, the cheapest level, the point ceiling and that they have not
/// bid the suit.
fn three_level_overcall_six(suit: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        pinned(context)
            .three_level_overcall_six
            .is_some_and(|floor| {
                over_two_level_response(context) && hand[suit].len() >= 6 && raw_hcp(hand) >= floor
            })
    })
}

/// The weak jump overcall to three
/// ([`three_level_jump_overcall`][InstinctProfile::three_level_jump_overcall])
///
/// False while the knob is `None`.  The rule adds the six cards the call
/// reads as at least, the jump, the point ceiling and that they have not
/// bid the suit.
fn three_level_jump_overcall(suit: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        pinned(context)
            .three_level_jump_overcall
            .is_some_and(|cards| {
                // Their `1NT` opening holds the balance of strength: there
                // the jump takes seven cards whatever the knob says.
                let notrump = matches!(
                    context.auction(),
                    [.., Call::Bid(opening), Call::Pass, Call::Bid(_)]
                        if opening.strain == Strain::Notrump
                );
                let cards = if notrump { cards.max(7) } else { cards };
                over_two_level_response(context) && hand[suit].len() >= usize::from(cards)
            })
    })
}

/// The strong two-level overcall over RHO's `1NT` response to their suit
/// opening
/// ([`strong_overcall_over_notrump`][InstinctProfile::strong_overcall_over_notrump])
fn strong_overcall_over_notrump() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| {
        let auction = context.auction();
        pinned(context).strong_overcall_over_notrump
            && rho_response(auction) == Some(Bid::new(1, Strain::Notrump))
            && opening_bid(auction).is_some_and(|(_, opening)| opening.strain.suit().is_some())
    })
}

/// Whether the overcall of `suit` at `level` clears
/// [`sandwich_overcall_five_vulnerable`][InstinctProfile::sandwich_overcall_five_vulnerable]
///
/// True while the knob is `None`, and for every overcall but the vulnerable
/// two-level one on exactly five cards over RHO's one-level response.
fn sandwich_overcall_five_ok(level: u8, suit: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        pinned(context)
            .sandwich_overcall_five_vulnerable
            .is_none_or(|floor| {
                level != 2
                    || hand[suit].len() != 5
                    || raw_hcp(hand) >= floor
                    || !context.vul().contains(RelativeVulnerability::WE)
                    || rho_response(context.auction()).is_none_or(|bid| bid.level.get() != 1)
            })
    })
}

/// Whether the overcall of `suit` at `level` clears
/// [`balancing_overcall_over_notrump_vulnerable`][InstinctProfile::balancing_overcall_over_notrump_vulnerable]
///
/// True while the knob is `None`, and for every overcall but the vulnerable
/// two-level one in the pass-out seat over their `1NT` opening.  The same
/// test with
/// [`balancing_overcall_over_notrump_rebid_vulnerable`][InstinctProfile::balancing_overcall_over_notrump_rebid_vulnerable]
/// over opener's `1NT` rebid, `P* (1x) - (1y) - (1NT) - -`.
fn balancing_overcall_over_notrump_ok(level: u8, suit: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        let profile = pinned(context);
        let one_notrump = Bid::new(1, Strain::Notrump);
        let all_pass = |calls: &[Call]| calls.iter().all(|&call| call == Call::Pass);
        let length = match context.auction() {
            [passes @ .., Call::Bid(opening), Call::Pass, Call::Pass]
                if *opening == one_notrump && all_pass(passes) =>
            {
                profile.balancing_overcall_over_notrump_vulnerable
            }
            [
                passes @ ..,
                Call::Bid(opening),
                Call::Pass,
                Call::Bid(response),
                Call::Pass,
                Call::Bid(rebid),
                Call::Pass,
                Call::Pass,
            ] if *rebid == one_notrump
                && opening.level.get() == 1
                && response.level.get() == 1
                && all_pass(passes) =>
            {
                profile.balancing_overcall_over_notrump_rebid_vulnerable
            }
            _ => None,
        };
        length.is_none_or(|length| {
            level != 2
                || hand[suit].len() >= usize::from(length)
                || !context.vul().contains(RelativeVulnerability::WE)
        })
    })
}

/// The four-level overcall in `major`
/// ([`four_level_overcall`][InstinctProfile::four_level_overcall])
///
/// False while the knob is `None` and unless their live undoubled bid is a
/// four-level suit bid.  The rule adds that we have not bid, the cheapest
/// level, that they have not bid the major, and the five cards the call
/// reads as.  With both majors the longer one bids (equal lengths both
/// qualify and the rule order decides, hearts first).
fn four_level_overcall(major: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        let profile = pinned(context);
        let Some(floor) = profile.four_level_overcall else {
            return false;
        };
        let Some(theirs) = their_live_undoubled_bid(context)
            .filter(|bid| bid.level.get() == 4)
            .and_then(|bid| bid.strain.suit())
        else {
            return false;
        };
        let length = hand[major].len();
        // The longer major wins: with six spades and five hearts the heart
        // rule stands aside, unless they have bid the spades.
        let other = if major == Suit::Hearts {
            Suit::Spades
        } else {
            Suit::Hearts
        };
        if hand[other].len() > length && !context.they_bid(Strain::from(other)) {
            return false;
        }
        let five = profile
            .four_level_overcall_five
            .is_some_and(|most| length == 5 && hand[theirs].len() <= usize::from(most));
        let points = point_count_on(context.reading_profile().point_scale, hand);
        length >= 6 && points >= floor
            || five && points >= profile.four_level_overcall_five_points.unwrap_or(floor)
    })
}

/// The last bid of the side to act was a game or higher
fn our_last_bid_is_game(auction: &[Call]) -> bool {
    auction
        .iter()
        .rev()
        .skip(1)
        .step_by(2)
        .find_map(|call| match call {
            Call::Bid(bid) => Some(*bid),
            _ => None,
        })
        .is_some_and(|bid| {
            bid.level.get()
                >= match bid.strain {
                    Strain::Notrump => 3,
                    Strain::Hearts | Strain::Spades => 4,
                    Strain::Clubs | Strain::Diamonds => 5,
                }
        })
}

/// Partner's natural notrump is the live bid, so their suits are his to stop
/// ([`partner_notrump_stops`][InstinctProfile::partner_notrump_stops])
///
/// False while the knob is off, unless partner's `1NT` or `2NT` was followed
/// by RHO's pass, when they have bid no suit, and when the reading shows
/// partner a five-card suit (the unusual notrump).
fn partner_notrump_stops() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, context: &Context<'_>| {
        let profile = pinned(context);
        if !profile.partner_notrump_stops {
            return false;
        }
        let &[.., Call::Bid(bid), Call::Pass] = context.auction() else {
            return false;
        };
        let inferences = context.inferences();
        let partner = inferences.partner();
        let shown = partner
            .strength
            .hcp_floor()
            .unwrap_or_else(|| partner.strength.shown_floor());
        bid.strain == Strain::Notrump
            && bid.level.get() <= 2
            && (bid.level.get() == 2
                || profile
                    .trusted_one_notrump_count
                    .is_none_or(|count| raw_hcp(hand) + shown >= count))
            && context.their_suits().next().is_some()
            && Suit::ASC
                .into_iter()
                .all(|suit| partner.length(suit).min < 5)
    })
}

/// The strain is still biddable at or below the given level
fn level_available(level: u8, strain: Strain) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| {
        context
            .min_level(strain)
            .is_some_and(|min| min.get() <= level)
    })
}

/// The opening bid (first non-pass call) and its index, if it is a bid
fn opening_bid(auction: &[Call]) -> Option<(usize, Bid)> {
    let index = auction.iter().position(|&call| call != Call::Pass)?;
    match auction[index] {
        Call::Bid(bid) => Some((index, bid)),
        _ => None,
    }
}

/// Our side opened a strong notrump of `level`, and the player to act is its
/// opener (`partner == false`) or its responder (`partner == true`)
///
/// This is one of the two conventions instinct reads (the other is the strong
/// 2♣ — see [`forcing_two_clubs_response`]): a strong notrump opening is the
/// anchor for completing transfers and refusing to pass below a forced game,
/// the deep conventional structures the book may not author.
fn our_strong_notrump(context: &Context<'_>, level: u8, partner: bool) -> bool {
    let auction = context.auction();
    let Some((index, bid)) = opening_bid(auction) else {
        return false;
    };
    // Our side owns the indices sharing the player-to-act's parity.
    if index % 2 != auction.len() % 2 {
        return false;
    }
    if bid.strain != Strain::Notrump || bid.level.get() != level {
        return false;
    }
    // Seats four apart are the same player; two apart are partners.
    match (auction.len() - index) % 4 {
        0 => !partner,
        2 => partner,
        _ => false,
    }
}

/// Partner's call immediately before ours, if it was a bid
fn partner_last_call(auction: &[Call]) -> Option<Bid> {
    match auction.len().checked_sub(2).map(|i| auction[i]) {
        Some(Call::Bid(bid)) => Some(bid),
        _ => None,
    }
}

/// The current contract is below game: no bid, or a partscore-level suit bid
fn below_game() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| below_game_now(context))
}

/// Partner's last call was a choice-of-games `3NT` we may correct to `4M`, and
/// the correction is enabled (see
/// [`correct_3nt_to_major`][InstinctProfile::correct_3nt_to_major])
///
/// Pair with a known eight-card major fit: a responder who transferred (showing
/// five) then bid `3NT` offers the choice, and opposite three-card support the
/// 5-3 fit out-scores notrump (`answer_transfer_spade_single`).  Keyed only on
/// the `3NT`, so it fires in contested auctions too (`1NT (2♦) … 3NT`).
fn correct_3nt_to_major_now() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| {
        pinned(context).correct_3nt_to_major
            && context.last_bid() == Some(Bid::new(3, Strain::Notrump))
    })
}

/// A ruffing doubleton — any suit of two cards or fewer.  For the balanced 1NT
/// opener this is exactly *not* a flat 4-3-3-3, the one shape with no ruffing
/// value: the 3NT→4M correction gains its extra trick only when the trump-short
/// hand can ruff, so opposite responder's balanced transferred five it stands
/// down on the flat hand and leaves the better game (3NT) in place.
fn has_ruffing_shortness() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, _: &Context<'_>| Suit::ASC.iter().any(|&suit| hand[suit].len() <= 2))
}

/// The current contract is below game (the predicate body of [`below_game`])
fn below_game_now(context: &Context<'_>) -> bool {
    context.last_bid().is_none_or(|bid| {
        let level = bid.level.get();
        level <= 2 || (level == 3 && bid.strain != Strain::Notrump)
    })
}

/// The current contract is below slam: nothing above the five level yet
fn below_slam() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| context.last_bid().is_none_or(|bid| bid.level.get() <= 5))
}

// ---------------------------------------------------------------------------
// M6.4: slam machinery on the floor — RKCB 1430 and control-bid signoffs
// ---------------------------------------------------------------------------

/// The agreed keycard trump: the suit maximizing our actual length plus
/// partner's shown floor, provided the total reaches an eight-card fit and we
/// hold three-plus ourselves — BWS's "an agreed suit makes 4NT keycard",
/// derived instead of installed.  Ties prefer the higher suit.
///
/// This was majors-only until 2026-08-01, on round 4 of the M6.4 A/B: at
/// combined 33 the milestone 6NT power-blast out-scored minor and thin 6-2 suit
/// slams on double-dummy.  Re-priced on the 2026-08 system, **the ask beats the
/// blast** — see [`keycard_minors`][InstinctProfile::keycard_minors], which now
/// carves *back* to majors
/// rather than lifting a carve; a live relocation lifts it too
/// ([`minor_asks_now`]).
fn keycard_trump(hand: Hand, context: &Context<'_>) -> Option<Suit> {
    let inferences = context.inferences();
    let partner = inferences.partner();
    let candidates: &[Suit] = if minor_asks(&context.decision_profile()) {
        &Suit::ASC
    } else {
        &[Suit::Hearts, Suit::Spades]
    };
    #[allow(clippy::cast_possible_truncation)]
    candidates
        .iter()
        .copied()
        .map(|suit| (hand[suit].len() as u8 + partner.length(suit).min, suit))
        .filter(|&(total, suit)| total >= 8 && hand[suit].len() >= 3)
        .max_by_key(|&(total, suit)| (total, suit as u8))
        .map(|(_, suit)| suit)
}

/// The trump a 4NT at `ask` keys on, read from the auction's face alone —
/// no hand, no readings, so every seat (and the [`forced`] rail) provably
/// lands on the one trump by keying on the same physical ask index
///
/// The dichotomy (jdh8): when 4NT is ambiguous, it is RKCB if the side's
/// last non-cue bid below the ask is a *suit*, quantitative if *notrump*.
/// Two rules, in order:
///
/// 1. **The known fit** — a suit *both* members of the asking side bid
///    below the ask, suits the opponents had named excluded (both members
///    bidding *their* suit is cue territory, not agreement), most recent
///    agreement wins.  Fit precedence is what keeps a cue or control bid
///    on the way to 4NT from masquerading as trumps (`1♠ - 3♠ - 4♣ - 4NT`
///    asks in spades, not clubs).  One carve: an agreed **minor** yields
///    when the side's last non-cue bid is notrump — that 3NT was a
///    *sign-off* re-opening the strain (`1♦ - 3♦ - 3NT - 4NT` is
///    quantitative), where over an agreed **major** the same 3NT is
///    non-serious and the fit stands.  BBA agrees the minor cell is no
///    keycard ask: probed, its own slam move there is 4♣ Gerber (ace
///    steps), and a forced 4NT draws an unconditional 6♦ — but Gerber is
///    rejected for pons (ambiguous when clubs are the strain); the
///    dichotomy already gives minors their RKCB route through a suit-last
///    auction.
/// 2. **The side's last non-cue bid is a suit** — then that suit is the
///    trump: `(2♥) X (3♥) X - 4♠ - 4NT` asks in spades, a completed transfer
///    or Stayman answer asks in the found major, `1♦ - 4NT` asks in
///    diamonds, and a cue of their suit is transparent — `1♥ (3♦) 4♦ -
///    4NT` steps back past the cue and asks in hearts.  A last bid in
///    *notrump* vetoes the rule — that 4NT is quantitative.
///
/// The final rung of [`answer_trump`]'s derivation ladder (the hand-seen
/// fit and the provable-eight readings sit above it and see through
/// transfers, where the face mislabels the artificial call).  `None` (no bid below
/// the ask, a notrump last bid, a bare cue) leaves the 4NT unrecognizable
/// from the face alone.  All four suits qualify — the asker's continuation
/// rungs are built per suit, and 1430 arithmetic is trump-agnostic.
fn face_trump(auction: &[Call], ask: usize) -> Option<Suit> {
    let mut ours = [[false; 2]; 4]; // [suit][member]
    let mut theirs = [false; 4];
    let mut agreed = None;
    let mut last = None; // the side's most recent non-cue bid below the ask
    for (index, call) in auction.iter().enumerate().take(ask) {
        let Call::Bid(bid) = call else { continue };
        if index % 2 != ask % 2 {
            if let Some(suit) = bid.strain.suit() {
                theirs[suit as usize] = true;
            }
            continue;
        }
        let Some(suit) = bid.strain.suit() else {
            last = Some(bid.strain);
            continue;
        };
        if theirs[suit as usize] {
            continue; // a cue is transparent to the face: it never becomes `last`
        }
        last = Some(bid.strain);
        let member = usize::from(index % 4 == ask % 4);
        if ours[suit as usize][1 - member] {
            agreed = Some(suit);
        }
        ours[suit as usize][member] = true;
    }
    agreed
        .filter(|&suit| {
            matches!(suit, Suit::Hearts | Suit::Spades) || last != Some(Strain::Notrump)
        })
        .or_else(|| last?.suit().filter(|&suit| !theirs[suit as usize]))
}

/// The kickback ladder for the side acting at `ask`: for each suit, the trump
/// a four-of-that-suit bid asks keycards in, indexed by `Suit` in ascending
/// order.  Face-only like [`face_trump`] — no hand, no readings — so both
/// members provably build the same table, the same guarantee that lets the
/// 4NT ask be answered at all.
///
/// Three notions, all read off the face below `ask`:
///
/// - **guarded** — a suit either member of our side named naturally, or the
///   opponents named at all.  A guarded suit keeps its natural meaning at the
///   four level (after `1♦ - 1♥ - 3♦`, responder's 4♥ is *hearts*), and their
///   suit there is a cue.  Hearts is guarded by a **spade bid** too, unless the
///   auction disproves five of them: longest first, ties to the higher rank,
///   so 5-5 majors bid spades and the spade bid alone never denies hearts —
///   after `1♦ - 1♠ - 2♦`, 4♥ is plausibly natural and the ladder must not
///   claim it (the collision that made the phase-5 re-measure a wash: the
///   natural walk bids 4♥ *meaning hearts* and both seats sign off in 5♦).
///   A member who named a **second** suit has shown 5+4 = 9 cards and can no
///   longer hold five hearts, so `1♠ - 2♦ - 3♦` keeps its relocation.
/// - **set** — a suit our side named **twice**: both members (a formal raise)
///   or one member twice (`1♦ - 1♥ - 3♦`).  One bid is no agreement, or
///   `1♦ - 4♥` would ask.
/// - the [`face_trump`] **veto** — when the face names no trump at all (the
///   notrump dichotomy: `1♦ - 3♦ - 3NT -` is quantitative), nothing relocates.
///
/// Each set suit claims **four of the next suit up, and nothing else**.  If
/// that one call is guarded or already claimed, the suit does not relocate at
/// all and asks at 4NT, whose meaning is unchanged: kickback *adds* asks, it
/// never removes one, so no auction pons already bids changes.  Two fits can
/// still carry two relocated asks — after `1♣ - 2♣ - 2♥ - 3♥ -`, 4♦ asks in
/// clubs and 4♠ in hearts.
///
/// This is BBA's rule (`docs/ai-bidder/bba-kickback.md` §1.1), adopted
/// deliberately in place of jdh8's earlier **walk-up** ladder, which kept
/// walking to the cheapest unguarded suit above the trump — so 4♠ could ask in
/// diamonds after `1♦ - 1♥ - 3♦`, where BBA reverts to 4NT.  The walk-up is
/// strictly cheaper when both sides read it, and that is the whole problem: a
/// relocated ask two suits above the trump is unrecognisable to anything that
/// has not built the same table, and one seat mistaking it for a natural bid or
/// a cue costs a slam — while the prize for being right is one or two steps of
/// room.  **The saving is always stormed by the misunderstanding** (jdh8,
/// 2026-08-02).  Falling back to 4NT is never ambiguous, because 4NT asked
/// keycards before kickback existed.
///
/// Legality is the caller's business — the table says what a bid *would* mean,
/// not that it is available over the auction so far.
///
/// Stance-scoped since Redwood: the claim loop consults [`RkcbVariant`],
/// claiming minor-trump lanes under either relocation and the hearts lane
/// under [`RkcbVariant::Kickback`] alone.  Still no hand and no readings —
/// the stance is part of the system, set per side by any harness (see
/// [`rkcb_variant`][field@crate::bidding::inference::ReadingProfile::rkcb_variant]'s two-regimes note) — and scoping *here* means every
/// recognizer and rule downstream inherits one claim table instead of
/// re-deriving the stance.
fn kickback_ladder(auction: &[Call], ask: usize, variant: RkcbVariant) -> [Option<Suit>; 4] {
    let mut ladder = [None; 4];
    if face_trump(auction, ask).is_none() {
        return ladder;
    }
    let mut ours = [[0u8; 2]; 4]; // our side's natural bids, per suit and member
    let mut theirs = [false; 4];
    for (index, call) in auction.iter().enumerate().take(ask) {
        let Call::Bid(bid) = call else { continue };
        let Some(suit) = bid.strain.suit() else {
            continue;
        };
        if index % 2 != ask % 2 {
            theirs[suit as usize] = true;
        } else if !theirs[suit as usize] {
            // A cue of a suit they have already named shows no length, exactly
            // as it stays transparent to [`face_trump`].
            ours[suit as usize][usize::from(index % 4 == ask % 4)] += 1;
        }
    }
    let bids = |suit: Suit| ours[suit as usize][0] + ours[suit as usize][1];
    // A member whose only named suit is spades can still hold five hearts, so
    // hearts is not disprovable and a later 4♥ stays plausibly natural.  A
    // second named suit is 5+4 = 9 cards and closes the hole.
    let lone_spades = |member: usize| {
        ours[Suit::Spades as usize][member] > 0
            && Suit::ASC
                .into_iter()
                .all(|suit| suit == Suit::Spades || ours[suit as usize][member] == 0)
    };
    let undisprovable_hearts = lone_spades(0) || lone_spades(1);
    let guarded = |suit: Suit| {
        bids(suit) > 0 || theirs[suit as usize] || (suit == Suit::Hearts && undisprovable_hearts)
    };
    for trump in Suit::ASC {
        if bids(trump) < 2 {
            continue;
        }
        // The stance scopes the claim per trump: the full ladder relocates
        // everything, Redwood only the minors, and no stance is a hearts-only
        // ladder.
        let claims = match variant {
            RkcbVariant::Kickback => true,
            RkcbVariant::Redwood => trump < Suit::Hearts,
            RkcbVariant::Plain => false,
        };
        if !claims {
            continue;
        }
        // Four of the *next* suit up, or nothing: an occupied rung falls back
        // to 4NT rather than walking on.  Walking was cheaper and unreadable.
        let Some(claim) = Suit::ASC.into_iter().find(|&suit| suit > trump) else {
            continue;
        };
        if !guarded(claim) && ladder[claim as usize].is_none() {
            ladder[claim as usize] = Some(trump);
        }
    }
    ladder
}

/// The trump the 4NT *answerer* counts against: the known fit if our hand
/// sees one, else a still-provable eight (partner's shown floor completing
/// our shorter holding — the 6-2 and 7-1 fits the first rung's three-card
/// bar refuses) or our own self-sufficient seven, else the auction's face
/// ([`face_trump`]: the raised suit, or the side's last bid a natural suit).
/// One hand's shown five alone never synthesizes a fit — an asker keen on
/// our suit asks *over* it, so the face carries that intent, and a shown
/// five the face cannot see was never agreed (the old either-seat shown-five
/// rung let the asker's own suit become trump with no fit evidence, and a
/// DOPI step answer got sat in a 5-2).
///
/// Once the 1430 answer is on the table (the asker decoding at `ask + 4`),
/// the natural walk reads that artificial five-of-a-major as a genuine long
/// suit — partner's heart floor jumps past five and the reading rungs flip
/// to a phantom trump the answerer never counted against, so the asker sits
/// the answer as if it were trumps (`1♦ - 1♥ (1♠) - (3♠) 4♦ - 4NT - 5♥ (X)`
/// passed out on a 4-1 "fit", −20).  The reading rungs therefore accept the
/// *answer's own suit* only when the reading as the **answerer** saw it —
/// the auction through the opponent's call over the ask — already justified
/// it by the same provable-eight-or-own-seven bar the rungs themselves
/// hold.  The prefix is read on a bare context, which under-reads authored
/// calls (a keyed prefix needs the partnership, unreachable from a rule); the
/// lanes that lean on them (transfers, Jacoby) recover through the face
/// rung, whose completion or agreement evidence survives truncation.
fn answer_trump(hand: Hand, context: &Context<'_>, ask: usize) -> Option<Suit> {
    let auction = context.auction();
    // A relocated ask carries its own trump on the face ([`kickback_trump`]),
    // so none of the derivation below runs: the ladder already pinned the suit
    // for both members, and re-deriving it from a hand could only disagree.
    let variant = relocation(context.reading_profile());
    if let Some(trump) = kickback_trump(auction, ask, variant) {
        return Some(trump);
    }
    // The in-window answer, present once the auction extends past the
    // answerer's turn (the asker decoding it, or the answerer back on the
    // respect path).
    let ask_bid = keycard_ask_bid(auction, ask, variant);
    let answer = auction.get(ask + 2).and_then(|call| match *call {
        Call::Bid(bid) if answer_step(ask_bid?, bid).is_some() => bid.strain.suit(),
        _ => None,
    });
    let pre = answer.map(|_| Inferences::read(&Context::new(context.vul(), &auction[..ask + 2])));
    // At the prefix's end the *answerer* is to act, so the caller's partner
    // is the prefix's `me` when the asker calls (decoding at `ask + 4`) and
    // its `partner` when the answerer calls back (the respect path at
    // `ask + 6`).  A suit passes if the pre-answer evidence justified it by
    // the same bar the derivation rungs hold (the provable eight, or our own
    // self-sufficient seven, which needs no reading at all).
    let corroborated = |suit: Suit| {
        answer != Some(suit)
            || hand[suit].len() >= 7
            || pre.as_ref().is_some_and(|pre| {
                let partner = if (auction.len() - ask).is_multiple_of(4) {
                    pre.me()
                } else {
                    pre.partner()
                };
                hand[suit].len() + usize::from(partner.length(suit).min) >= 8
            })
    };
    keycard_trump(hand, context)
        .filter(|&suit| corroborated(suit))
        .or_else(|| {
            let inferences = context.inferences();
            let total =
                |suit: Suit| hand[suit].len() + usize::from(inferences.partner().length(suit).min);
            [Suit::Hearts, Suit::Spades]
                .into_iter()
                .filter(|&suit| (total(suit) >= 8 || hand[suit].len() >= 7) && corroborated(suit))
                .max_by_key(|&suit| (total(suit), suit as u8))
        })
        .or_else(|| face_trump(context.auction(), ask))
}

/// The opponents' calls since `index` (exclusive) are all passes or doubles
/// — the keycard-window discipline shared by the whole M6.4 machinery and
/// the [`forced`] rail predicate, so the two can never disagree on when a
/// window is live.  A contested auction *before* the 4NT is no obstacle
/// (4NT in competition with an agreed suit is keycard, not quantitative),
/// and their double of the ask or of an answer changes nothing the 1430
/// arithmetic depends on; but their *bid* inside the window takes the
/// answer rooms away, so the machinery stands down and judgement resumes.
///
/// The anchors are always an even distance from the end (partner's ask at
/// `n − 2`, our ask at `n − 4`, partner's ask at `n − 6`), so the
/// opponents' calls are exactly the odd-from-end slots the reverse walk
/// visits.
fn opponents_quiet_since(auction: &[Call], index: usize) -> bool {
    auction[index + 1..]
        .iter()
        .rev()
        .step_by(2)
        .all(|call| matches!(call, Call::Pass | Call::Double))
}

/// Partner's off-book ask — 4NT, or the kickback ladder's relocated call
/// ([`keycard_ask_bid`]) — asks keycards: a quiet window (opponents at most
/// doubling since the ask), not an opening, not over our own notrump bid
/// (that 4NT is quantitative — BWS reads keycard only with an agreed suit),
/// and a trump derivable ([`answer_trump`], whose final rung reads the
/// auction's face).  Returns the agreed trump the 1430 answer counts against
/// and the asking bid its steps are measured from.
fn keycard_asked(hand: Hand, context: &Context<'_>) -> Option<(Suit, Bid)> {
    let ask = keycard_asked_face(context)?;
    Some((
        answer_trump(hand, context, context.auction().len() - 2)?,
        ask,
    ))
}

/// The face half of [`keycard_asked`]: every gate that reads the auction alone,
/// no hand and no reading.  The [`Rules::face`] gate the kickback arm attaches
/// to its answer rules, so bidder (`Rule::eval` consults the gate) and reader
/// (the inference consult sites skip face-dead rules) share one predicate and
/// cannot drift — the phase-5 fix for the §7.3.1 union poison.
fn keycard_asked_face(context: &Context<'_>) -> Option<Bid> {
    if !context.reading_profile().floor_rkcb {
        return None;
    }
    let auction = context.auction();
    let n = auction.len();
    let ask = keycard_ask_bid(
        auction,
        n.checked_sub(2)?,
        relocation(context.reading_profile()),
    )?;
    if !opponents_quiet_since(auction, n - 2) {
        return None;
    }
    let (opening_index, _) = opening_bid(auction)?;
    if opening_index == n - 2 {
        return None;
    }
    if n >= 4 && matches!(auction[n - 4], Call::Bid(bid) if bid.strain == Strain::Notrump) {
        return None;
    }
    Some(ask)
}

/// The 1430 answer that lands on `bid`: the rung `bid` occupies above the ask
/// ([`answer_step`]) matches our keycard count, and the queen-splitting rungs
/// 3 and 4 match our trump-queen holding
///
/// One function for the whole ladder, because the rungs are the *steps* — over
/// a 4NT ask those steps are 5♣/5♦/5♥/5♠, exactly the four rules the floor has
/// always carried, so kickback-off behaviour is unchanged.  Step 1 also covers
/// all five keycards (a 2♣ rock answering its raiser's ask; the book ladder's
/// `{1,4}` left that hand with *no* answer and round 3 passed the ask out).
fn keycard_answer(bid: Bid) -> Cons<impl Constraint + Clone> {
    use super::american::slam::count_keycards;
    described(
        "the matching 1430 keycard answer",
        move |hand: Hand, context: &Context<'_>| {
            let Some((trump, ask)) = keycard_asked(hand, context) else {
                return false;
            };
            let keycards = count_keycards(hand, trump);
            match answer_step(ask, bid) {
                Some(1) => [1, 4, 5].contains(&keycards),
                Some(2) => [0, 3].contains(&keycards),
                Some(3) => keycards == 2 && !holds_queen(hand, context, trump),
                Some(4) => keycards == 2 && holds_queen(hand, context, trump),
                _ => false,
            }
        },
    )
}

/// The next bid up the auction's ladder — the "cheapest step" the DOPI
/// answers count in
fn bid_successor(bid: Bid) -> Option<Bid> {
    let level = bid.level.get();
    Some(match bid.strain {
        Strain::Clubs => Bid::new(level, Strain::Diamonds),
        Strain::Diamonds => Bid::new(level, Strain::Hearts),
        Strain::Hearts => Bid::new(level, Strain::Spades),
        Strain::Spades => Bid::new(level, Strain::Notrump),
        Strain::Notrump => {
            if level >= 7 {
                return None;
            }
            Bid::new(level + 1, Strain::Clubs)
        }
    })
}

/// The trump a relocated four-of-a-suit keycard ask at `ask` pins, if a
/// relocation is live ([`RkcbVariant`]) and [`kickback_ladder`] claims that
/// suit
///
/// Face-only by construction: the ladder is what made the call an ask, so the
/// ask's own trump comes from the ladder and never from [`answer_trump`]'s
/// hand-and-reading derivation.  A hand-derived trump for a hand-derived ask
/// site is a phantom-trump generator — both members must land on one suit or
/// the answer counts against a different one than the ask meant.
///
/// The emission gate is `context.undisturbed()`, so the recognizer holds the
/// same bar: a four-level suit bid in a contested auction is a cue or a
/// contract, and reading it as an ask would deal exactly the phantom the
/// alert exists to prevent.  (4NT's own recognizer is looser — a contested 4NT
/// with an agreed suit is still keycard — but it has no natural meaning to
/// lose.)
fn kickback_trump(auction: &[Call], ask: usize, variant: RkcbVariant) -> Option<Suit> {
    if variant == RkcbVariant::Plain {
        return None;
    }
    let Some(&Call::Bid(bid)) = auction.get(ask) else {
        return None;
    };
    if bid.level.get() != 4 {
        return None;
    }
    if auction
        .iter()
        .take(ask)
        .enumerate()
        .any(|(index, call)| index % 2 != ask % 2 && *call != Call::Pass)
    {
        return None;
    }
    kickback_ladder(auction, ask, variant)[bid.strain.suit()? as usize]
}

/// The keycard ask made at `ask`, if any: 4NT always, plus the kickback
/// ladder's relocated four-of-a-suit call.  The whole M6.4 machinery anchors on
/// this one predicate so its five ask positions can never disagree.
///
/// One exception, and it is the whole reason a relocated ask needs its own
/// recognizer: **an answer is an answer, never a re-ask** — and neither is any
/// later rung.  [`conversation_rung`] owns that judgement whole, so the ask
/// recognizer and the conversation walker cannot disagree about whether RKCB is
/// already talking.
///
/// It matters because the relocated ladders **overlap**.  With diamonds agreed
/// 4♥ asks and 4♠ is its step 1 — but 4♠ is itself the ask bid one lane over,
/// so without the guard the *asker* sees a live ask on partner's answer and
/// answers its own question: the 1.9-weighted answer rung outbids its own 1.82
/// signoff and the auction walks into a phantom suit (`1♦ - 3♦ - 4♥ - 4♠ - 5♣`
/// doubled, singleton ♣A opposite ♣987, −1100).  The same shape one rung higher
/// is 4NT over a 4♠ ask, §7.4's −15 IMP smoke-run failure.  A plain 4NT ask can
/// never collide this way: all four of its rungs are five-level, which is why
/// the kickback-off system is untouched by any of this.
fn keycard_ask_bid(auction: &[Call], ask: usize, variant: RkcbVariant) -> Option<Bid> {
    let &Call::Bid(bid) = auction.get(ask)? else {
        return None;
    };
    // An answer is an answer, never a re-ask — and neither is any later rung.
    // [`conversation_rung`] owns that judgement whole.
    if conversation_rung(auction, ask, variant) {
        return None;
    }
    if kickback_trump(auction, ask, variant).is_some() {
        return Some(bid);
    }
    (bid == Bid::new(4, Strain::Notrump)).then_some(bid)
}

/// Whether the kickback ladder was offering a relocated ask **in `trump`** at
/// `index`
///
/// The companion to [`keycard_ask_at`] for measurement.  An ask that came out
/// as 4NT while the ladder was offering a relocation *in that very trump* is a
/// position where the convention was available and something else took the
/// seat — the authored book, which installs RKCB at absolute 4NT and has not
/// been relocated.  That difference is the size of the prize for relocating the
/// book; without it a 4NT ask is indistinguishable from a lane where the ladder
/// simply claims nothing, which is the common and entirely correct case.
///
/// Keyed to the ask's own trump on purpose.  Asking merely whether the ladder
/// claimed *something* conflates the shadowed lanes with the ones where 4NT is
/// already right: a spade ask belongs at 4NT, so a spade-trump 4NT alongside a
/// club claim elsewhere on the face is not a missed relocation at all.  The
/// same conflation — bucketing by a label that does not identify the lane — is
/// what invalidated the per-trump-by-contract-strain cut (§7.9).
///
/// `profile` is the arm whose relocation agreement produced the auction.
#[doc(hidden)]
#[must_use]
pub fn kickback_offered_at(
    profile: ReadingProfile,
    auction: &[Call],
    index: usize,
    trump: Suit,
) -> bool {
    let variant = relocation(profile);
    variant != RkcbVariant::Plain
        && kickback_ladder(auction, index, variant)[trump as usize].is_some()
}

/// The keycard ask made at `index`, if the call there is one: the asking bid
/// and the trump it asks in, plus whether the ask was **relocated** onto the
/// kickback ladder rather than made at 4NT
///
/// For measurement harnesses.  An A/B that buckets its divergent boards by the
/// strain of the *final contract* conflates two different things — the lane a
/// keycard ask was made in, and where the auction happened to land — and it
/// cannot see the boards where no ask was made at all.  That last bucket is
/// the one that matters when the floor's weights move with the knob: it is the
/// residue attributable to the net alone (`docs/ai-bidder/bba-kickback.md`
/// §7.8).
///
/// Pass the same arm's `profile` that produced the auction, or a relocated ask
/// reads as no ask.
#[doc(hidden)]
#[must_use]
pub fn keycard_ask_at(
    profile: ReadingProfile,
    auction: &[Call],
    index: usize,
) -> Option<(Bid, Suit, bool)> {
    let variant = relocation(profile);
    let ask = keycard_ask_bid(auction, index, variant)?;
    match kickback_trump(auction, index, variant) {
        Some(trump) => Some((ask, trump, true)),
        None => Some((ask, face_trump(auction, index)?, false)),
    }
}

/// Which 1430 rung `answer` sits on above `ask` — steps 1..=4 up the auction's
/// own ladder, [`bid_successor`] applied that many times
///
/// Over a 4NT ask the steps *are* the absolute rungs the floor has always used
/// (1 = 5♣, 2 = 5♦, 3 = 5♥, 4 = 5♠), so making the machinery step-relative
/// leaves the kickback-off system byte-identical.
fn answer_step(ask: Bid, answer: Bid) -> Option<usize> {
    let mut rung = ask;
    for step in 1..=4 {
        rung = bid_successor(rung)?;
        if rung == answer {
            return Some(step);
        }
    }
    None
}

/// What partner's single reply to the queen ask can say
///
/// The merged answer (`docs/ai-bidder/bba-kickback.md` §7.6): one round carries
/// the queen *and* the kings, because the space between the ask and six of
/// trump is exactly big enough to hold both.
///
/// - `weak` — five of trump: no queen, and not worth six anyway.  Always
///   present, because the ask has to sit strictly below it: the answerer reads
///   the *face*, so an ask that landed on five of trump would be indis-
///   tinguishable from the signoff and partner would raise a signoff to six.
/// - `deny` — six of trump: no queen.  With `weak` present it means the
///   stronger half, "no queen but bid it anyway" (the ninth trump, a void).
/// - `kings` — the three side suits, cheapest first: the queen, plus the king
///   of that suit.  **Skipping a step denies that king**, so the reply reads
///   "my cheapest king is this one and I hold none below it" — BBA's ladder,
///   and worth strictly more than naming one king out of a count.
/// - `no_king` — 5NT: the queen, and no side king at all.
#[derive(Clone, Copy)]
pub(in crate::bidding) struct RelayMap {
    /// The queen ask itself
    pub ask: Bid,
    /// Five of trump — no queen, no buff, and the contract
    pub weak: Bid,
    /// Six of trump — no queen
    pub deny: Bid,
    /// The three side suits, cheapest first, with the call showing that king
    pub kings: [(Suit, Bid); 3],
    /// 5NT — the queen, no side king
    pub no_king: Bid,
}

/// The queen ask over `answer`, when the merged reply fits under six of trump
///
/// The ask is one step up the auction's own ladder, and it exists exactly when
/// that step still lands **below** five of trump — 11 of the 16 ask/answer
/// lanes, every one of them a relocated ask plus the two plain-4NT spade lanes
/// and hearts after a one-or-four.  Room is the binding constraint, which is
/// the whole argument for relocating the ask in the first place.
pub(in crate::bidding) fn queen_ask_room(answer: Bid, trump: Suit) -> Option<Bid> {
    Some(relay_map(answer, trump)?.ask)
}

/// Assign every message of the merged reply to a call, or fail
///
/// Fails when a side suit's cheapest bid above the ask climbs past six of
/// trump — the cramped plain-4NT minor lanes, which the relay has never
/// served.  Every assignment is checked for collision, because that is where
/// both earlier cuts of this ladder broke.
pub(in crate::bidding) fn relay_map(answer: Bid, trump: Suit) -> Option<RelayMap> {
    let ask = bid_successor(answer)?;
    let strain = Strain::from(trump);
    let (five, six) = (Bid::new(5, strain), Bid::new(6, strain));
    let mut taken = Vec::with_capacity(6);
    let mut take = |call: Bid| -> Option<Bid> {
        (call > ask && call <= six && !taken.contains(&call)).then(|| {
            taken.push(call);
            call
        })
    };
    // Strictly below the signoff, or the answerer cannot tell the ask from it.
    let weak = take(five)?;
    let deny = take(six)?;
    let mut kings = [(trump, six); 3];
    for (slot, side) in kings
        .iter_mut()
        .zip(Suit::ASC.into_iter().filter(|&suit| suit != trump))
    {
        let call = (5..=6)
            .map(|level| Bid::new(level, Strain::from(side)))
            .find(|&call| call > ask)?;
        *slot = (side, take(call)?);
    }
    kings.sort_by_key(|&(_, call)| call);
    let no_king = take(Bid::new(5, Strain::Notrump))?;
    Some(RelayMap {
        ask,
        weak,
        deny,
        kings,
        no_king,
    })
}

/// What partner's merged reply said
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::bidding) enum Reply {
    /// Five of trump — no queen, and nothing to make up for it
    Weak,
    /// Six of trump — no queen, but a fit or a void partner cannot see
    Buff,
    /// The queen, plus the king of [`RelayMap::kings`]`[i]`, and no side king
    /// on a cheaper rung
    King(usize),
    /// The queen, and no side king at all
    NoKing,
}

/// Decode partner's reply to the queen ask
pub(in crate::bidding) fn read_reply(map: &RelayMap, call: Call) -> Option<Reply> {
    let Call::Bid(bid) = call else {
        return None;
    };
    if bid == map.weak {
        return Some(Reply::Weak);
    }
    if bid == map.deny {
        return Some(Reply::Buff);
    }
    if bid == map.no_king {
        return Some(Reply::NoKing);
    }
    map.kings
        .iter()
        .position(|&(_, rung)| rung == bid)
        .map(Reply::King)
}

/// The second relay: over a king-showing reply, ask whether partner holds one
/// of the kings *dearer* than the one already named
///
/// Two rungs are all the grand gate needs — it counts kings, it does not name
/// them — so the answer is "one more" on the cheap step and six of trump
/// otherwise, which is a contract rather than a code.  The ask is the plain
/// successor of the reply, so **kickback lowers this ask exactly as it lowers
/// the first one**: relocating the keycard ask buys room twice, once for the
/// queen and once again here.
#[derive(Clone, Copy)]
pub(in crate::bidding) struct KingRelay {
    /// The relay itself
    pub ask: Bid,
    /// At least one more side king, dearer than the one already shown
    pub more: Bid,
    /// Six of trump — no more kings, and the contract with it
    pub none: Bid,
}

/// The second relay over `reply`, when both its rungs fit under six of trump
pub(in crate::bidding) fn king_relay(reply: Bid, trump: Suit) -> Option<KingRelay> {
    let none = Bid::new(6, Strain::from(trump));
    let ask = bid_successor(reply)?;
    let more = bid_successor(ask)?;
    (more < none).then_some(KingRelay { ask, more, none })
}

/// A call that could anchor a keycard conversation on its face alone: 4NT, or
/// a kickback-relocated four-of-a-suit bid
///
/// Deliberately looser than [`keycard_ask_bid`] — it exists to *veto* reading a
/// relay rung as a fresh ask, so over-matching costs nothing while
/// under-matching would let the phantom through.
fn plausible_ask(auction: &[Call], index: usize, variant: RkcbVariant) -> Option<Bid> {
    let &Call::Bid(bid) = auction.get(index)? else {
        return None;
    };
    (bid == Bid::new(4, Strain::Notrump) || kickback_trump(auction, index, variant).is_some())
        .then_some(bid)
}

/// The call at `index` belongs to a keycard conversation already in motion —
/// the 1430 answer itself, or a queen ask, queen reply, king ask or king reply
/// above it — and so is **never an ask of its own**
///
/// The single source of truth for "is RKCB already talking here".
/// [`keycard_ask_bid`] consults it before reading any call as a fresh ask, and
/// nothing else decides the question, so the two halves cannot drift apart.
///
/// Needed because every rung lands on a call something else wants to read as an
/// ask, a cue or a contract — and worse, because the relocated ladders
/// **overlap**: a diamond ask at 4♥ is answered on 4♠, which is itself an ask
/// bid.  Reading a rung as a fresh ask sends the partnership off counting
/// keycards in a phantom suit, §7.4's −15 IMP failure and the −2.50 IMPs/board
/// the club lane bled before the answer arm below existed.
///
/// Two arms, and they are gated differently on purpose:
///
/// - **The answer**, two calls back.  Always live: the 1430 answer exists
///   whenever the ask does, with or without the relay.  Positional and
///   trump-free — the rungs are mechanical, [`answer_step`] applied to partner's
///   ask, and carry no suit of their own; only the queen and king asks *above*
///   them take our trump into account.  It does have to be one of those four
///   rungs: vetoing every call after an ask, rather than the ladder's own, turns
///   off answer windows that are legitimately live and shifts the readings that
///   depend on them (four suite failures, 2026-08-02).
/// - **The relay's rungs**, four or more calls back.  Deliberately coarse: anything above the answer
///   and at or below six of spades, the highest six of trump the relay reaches.
///   It cannot be sharper — the trump is not derivable from the face alone —
///   and need not be, since over-matching only refuses to read a call as a
///   *fresh* ask, which nothing up there wanted anyway.
///
/// Face-only and non-recursive: each arm walks *forward* from a candidate
/// anchor and consults [`plausible_ask`] rather than [`keycard_ask_bid`].
fn conversation_rung(auction: &[Call], index: usize, variant: RkcbVariant) -> bool {
    let Some(&Call::Bid(made)) = auction.get(index) else {
        return false;
    };
    let answers_partners_ask = index
        .checked_sub(2)
        .and_then(|anchor| plausible_ask(auction, anchor, variant))
        .is_some_and(|ask| answer_step(ask, made).is_some());
    if answers_partners_ask {
        return true;
    }
    [4usize, 6, 8, 10].into_iter().any(|back| {
        index
            .checked_sub(back)
            .and_then(|anchor| {
                let ask = plausible_ask(auction, anchor, variant)?;
                opponents_quiet_since(auction, anchor).then_some(())?;
                let Call::Bid(answer) = *auction.get(anchor + 2)? else {
                    return None;
                };
                answer_step(ask, answer)?;
                Some(made > answer && made <= Bid::new(6, Strain::Spades))
            })
            .unwrap_or(false)
    })
}

/// The seven calls a 1430 answer can land on, over any ask the ladder can
/// relocate to (4♦ → 4♥…5♣, 4♥ → 4♠…5♦, 4♠ → 4NT…5♥, 4NT → 5♣…5♠)
const KICKBACK_ANSWERS: [Bid; 7] = [
    Bid::new(4, Strain::Hearts),
    Bid::new(4, Strain::Spades),
    Bid::new(4, Strain::Notrump),
    Bid::new(5, Strain::Clubs),
    Bid::new(5, Strain::Diamonds),
    Bid::new(5, Strain::Hearts),
    Bid::new(5, Strain::Spades),
];

/// Every call a relay rung can land on, over any ask the ladder can relocate to
///
/// The union of [`relay_map`] over the answers that leave a relay room
/// ([`queen_ask_room`] rejects 5♥ and 5♠ answers outright — their no-queen rung
/// would already be past five of trump).  Each rule's own constraint rejects
/// the landings that are not its rung, exactly as the 1430 answers do, and
/// [`relay_lanes`] narrows each rule *class* to the rungs it can reach.
const RELAY_RUNGS: [Bid; 11] = [
    Bid::new(4, Strain::Spades),
    Bid::new(4, Strain::Notrump),
    Bid::new(5, Strain::Clubs),
    Bid::new(5, Strain::Diamonds),
    Bid::new(5, Strain::Hearts),
    Bid::new(5, Strain::Spades),
    Bid::new(5, Strain::Notrump),
    Bid::new(6, Strain::Clubs),
    Bid::new(6, Strain::Diamonds),
    Bid::new(6, Strain::Hearts),
    Bid::new(6, Strain::Spades),
];

/// The four calls a 1430 answer to a plain 4NT ask can land on — the
/// kickback-off answer set, and exactly the rules the floor has always carried
const PLAIN_ANSWERS: [Bid; 4] = [
    Bid::new(5, Strain::Clubs),
    Bid::new(5, Strain::Diamonds),
    Bid::new(5, Strain::Hearts),
    Bid::new(5, Strain::Spades),
];

/// Every relay lane the shared geometry can build — each possible 1430 answer
/// bid crossed with each trump — as `(trump, map)`
///
/// The install-time source of truth for which [`RELAY_RUNGS`] a rule class can
/// actually land on.  An alerted rule installed on a rung no lane reaches is
/// constraint-dead but face-live, and the reading's structural `alerted` bit
/// would erase the natural walk for five and six of trump at every in-window
/// placement seat — the §7.3.1 union poison, fired from *inside* the window.
/// Each rule class below therefore installs only where some lane can put it.
fn relay_lanes() -> impl Iterator<Item = (Suit, RelayMap)> {
    KICKBACK_ANSWERS.into_iter().flat_map(|answer| {
        Suit::ASC
            .into_iter()
            .filter_map(move |trump| relay_map(answer, trump).map(|map| (trump, map)))
    })
}

/// Some lane's queen ask lands on `bid`
fn queen_ask_can_land(bid: Bid) -> bool {
    relay_lanes().any(|(_, map)| map.ask == bid)
}

/// Some lane's artificial queen reply — a king rung or 5NT — lands on `bid`
fn artificial_reply_can_land(bid: Bid) -> bool {
    relay_lanes()
        .any(|(_, map)| map.no_king == bid || map.kings.iter().any(|&(_, rung)| rung == bid))
}

/// Some lane's natural queen denial — five or six of the agreed trump — lands
/// on `bid`
fn denial_can_land(bid: Bid) -> bool {
    relay_lanes().any(|(_, map)| map.weak == bid || map.deny == bid)
}

/// Some lane's second relay (the king ask above a king-showing reply) lands on
/// `bid`
fn king_ask_can_land(bid: Bid) -> bool {
    relay_lanes().any(|(trump, map)| {
        map.kings
            .iter()
            .any(|&(_, rung)| king_relay(rung, trump).is_some_and(|relay| relay.ask == bid))
    })
}

/// Some lane's second-relay reply lands on `bid`; `more` picks the rung
fn king_reply_can_land(bid: Bid, more: bool) -> bool {
    relay_lanes().any(|(trump, map)| {
        map.kings.iter().any(|&(_, rung)| {
            king_relay(rung, trump)
                .is_some_and(|relay| bid == if more { relay.more } else { relay.none })
        })
    })
}

/// Partner's off-book ask was overcalled by RHO — the DOPI/DEPO window.
/// Same recognizability gates as [`keycard_asked`]; returns the trump and
/// their bid.  (Their *double* of the ask keeps the quiet window alive and
/// is answered by the ROPI rungs through [`keycard_asked`] itself.)
fn keycard_asked_over_bid(hand: Hand, context: &Context<'_>) -> Option<(Suit, Bid)> {
    let their = keycard_asked_over_bid_face(context)?;
    let trump = answer_trump(hand, context, context.auction().len() - 2)?;
    Some((trump, their))
}

/// The face gate confining the always-present 1430 answer rules to a live ask
/// window
///
/// The 1430 answers (5♣–5♠ over a plain 4NT) and the ROPI/DOPI/DEPO rules on
/// X/XX/Pass are installed in **every** partnership and every one is alerted, so
/// without this an ordinary 5♦ with no ask anywhere on the auction reads as a
/// keycard answer: the union over rules sharing the call picks up the answer
/// rule's ⊤ projection and collapses partner's diamond floor, and the
/// structural `alerted` bit suppresses the natural walk on top.
///
/// Was a knob (`set_keycard_answer_gates`) and is now unconditional.  It
/// measured **zero divergent boards** over 1M × 2 vulnerabilities when it
/// shipped, and three boards in 200k when re-checked on 2026-08-02: the
/// off-position never changed a contract, it only broke readings.  A knob whose
/// off-position is a bug rather than an agreement is a foot-gun, and this one
/// cost an invalid A/B arm pairing before it was retired.
fn answer_window_face(context: &Context<'_>) -> bool {
    keycard_asked_face(context).is_some()
}

/// [`answer_window_face`] for the ROPI rungs — their double of the ask
fn ropi_window_face(context: &Context<'_>) -> bool {
    context.auction().last() == Some(&Call::Double) && keycard_asked_face(context).is_some()
}

/// [`answer_window_face`] for the DOPI/DEPO rungs — their bid over the ask
fn dopi_window_face(context: &Context<'_>) -> bool {
    keycard_asked_over_bid_face(context).is_some()
}

/// The face half of [`keycard_asked_over_bid`] — see [`keycard_asked_face`]
fn keycard_asked_over_bid_face(context: &Context<'_>) -> Option<Bid> {
    if !context.reading_profile().floor_rkcb {
        return None;
    }
    let auction = context.auction();
    let n = auction.len();
    keycard_ask_bid(
        auction,
        n.checked_sub(2)?,
        relocation(context.reading_profile()),
    )?;
    let Call::Bid(their) = auction[n - 1] else {
        return None;
    };
    let (opening_index, _) = opening_bid(auction)?;
    if opening_index == n - 2 {
        return None;
    }
    if n >= 4 && matches!(auction[n - 4], Call::Bid(bid) if bid.strain == Strain::Notrump) {
        return None;
    }
    Some(their)
}

/// The ROPI answer over their double of partner's ask — classic R0P1:
/// redouble 0, pass 1, the cheapest bid (step 1) 2, each with the 1430-style
/// wraparound the asker resolves arithmetically.  The queen dimension is
/// traded away, the classic price of the convention.
fn ropi_answer(counts: &'static [usize]) -> Cons<impl Constraint + Clone> {
    use super::american::slam::count_keycards;
    described(
        "the ROPI answer over their double of the ask",
        move |hand: Hand, context: &Context<'_>| {
            context.auction().last() == Some(&Call::Double)
                && keycard_asked(hand, context)
                    .is_some_and(|(trump, _)| counts.contains(&count_keycards(hand, trump)))
        },
    )
}

/// The ROPI two-keycard step: the cheapest bid over their double of the ask —
/// step 1 up the ladder, `5♣` over a plain 4NT
fn ropi_step(bid: Bid) -> Cons<impl Constraint + Clone> {
    use super::american::slam::count_keycards;
    described(
        "the ROPI step answer over their double of the ask",
        move |hand: Hand, context: &Context<'_>| {
            context.auction().last() == Some(&Call::Double)
                && keycard_asked(hand, context).is_some_and(|(trump, ask)| {
                    answer_step(ask, bid) == Some(1)
                        && [2, 5].contains(&count_keycards(hand, trump))
                })
        },
    )
}

/// The DOPI answer over their bid below five of trump — classic D0P1:
/// double 0, pass 1 (both with the wraparound), the cheapest step 2
fn dopi_answer(counts: &'static [usize]) -> Cons<impl Constraint + Clone> {
    use super::american::slam::count_keycards;
    described(
        "the DOPI answer over their bid below five of trump",
        move |hand: Hand, context: &Context<'_>| {
            keycard_asked_over_bid(hand, context).is_some_and(|(trump, their)| {
                their < Bid::new(5, Strain::from(trump))
                    && counts.contains(&count_keycards(hand, trump))
            })
        },
    )
}

/// The DOPI two-keycard step: the cheapest bid over their interference is
/// exactly `bid`
fn dopi_step(bid: Bid) -> Cons<impl Constraint + Clone> {
    use super::american::slam::count_keycards;
    described(
        "the DOPI step answer over their bid below five of trump",
        move |hand: Hand, context: &Context<'_>| {
            keycard_asked_over_bid(hand, context).is_some_and(|(trump, their)| {
                their < Bid::new(5, Strain::from(trump))
                    && bid_successor(their) == Some(bid)
                    && [2, 5].contains(&count_keycards(hand, trump))
            })
        },
    )
}

/// The DEPO answer over their bid at or above five of trump — no room for
/// steps, so parity alone: double even, pass odd
fn depo_answer(even: bool) -> Cons<impl Constraint + Clone> {
    use super::american::slam::count_keycards;
    described(
        "the DEPO answer over their bid at or above five of trump",
        move |hand: Hand, context: &Context<'_>| {
            keycard_asked_over_bid(hand, context).is_some_and(|(trump, their)| {
                their >= Bid::new(5, Strain::from(trump))
                    && count_keycards(hand, trump).is_multiple_of(2) == even
            })
        },
    )
}

/// We asked two calls ago — 4NT, or the ladder's relocated call — and partner
/// answered: decode the answer, returning the trump and the partnership's
/// combined keycard count
///
/// Their call over the *ask* picks the answering scheme — quiet keeps the
/// 1430 ladder, their double answers in ROPI, their bid in DOPI (below five
/// of trump) or DEPO (at or above).  Their bid over the *answer* stands the
/// machinery down and judgement resumes.
///
/// The ambiguous answers resolve arithmetically, and the arithmetic is
/// exact by doctrine (jdh8): a partnership that cannot assume **three
/// combined keycards should not be seeking slam at all** — the ask's
/// `combined_points(29)` floor is what buys the assumption — and inside
/// combined 3..=5 the two readings of any step differ by three, so at most
/// one fits the window.  A high reading past five means the low one; a low
/// reading under three means the high one; both at once is impossible.
/// The round-1 ask-gate A/B measured the alternative: sub-29 asks whose
/// decode had to guess, driving six off two keycards on every high guess.
fn keycard_answered(hand: Hand, context: &Context<'_>) -> Option<(Suit, usize)> {
    use super::american::slam::count_keycards;
    if !context.reading_profile().floor_rkcb {
        return None;
    }
    let auction = context.auction();
    let n = auction.len();
    let ask = keycard_ask_bid(
        auction,
        n.checked_sub(4)?,
        relocation(context.reading_profile()),
    )?;
    if matches!(auction[n - 1], Call::Bid(_)) {
        return None;
    }
    // The same derivation ladder as the answerer's, its face rung keyed on
    // the same physical ask index — sharing the function is the guarantee
    // both seats land on the one trump.  The ladder's pre-answer discipline
    // (see [`answer_trump`]) keeps that guarantee across time: the answer we
    // are decoding must not mint the trump it is counted against.
    let trump = answer_trump(hand, context, n - 4)?;
    let mine = count_keycards(hand, trump);
    let answer = auction[n - 2];
    let (low, high) = match auction[n - 3] {
        interference @ (Call::Pass | Call::Double) => {
            let doubled = interference == Call::Double;
            match answer {
                // ROPI over their double of the ask: redouble 0, pass 1,
                // the cheapest bid 2 — each with the 1430-style wraparound.
                Call::Redouble if doubled => (0, 3),
                Call::Pass if doubled => (1, 4),
                Call::Bid(bid) if doubled && answer_step(ask, bid) == Some(1) => (2, 5),
                // The 1430 ladder, counted in *steps above the ask* (an
                // off-scheme emission — the net's — decodes on the same
                // table).  Over a plain 4NT the steps are 5♣/5♦/5♥/5♠, the
                // absolute rungs this table has always held.
                Call::Bid(bid) => answer_band(answer_step(ask, bid)?),
                _ => return None,
            }
        }
        // DOPI below five of trump: double 0, pass 1, the cheapest step 2.
        Call::Bid(their) if their < Bid::new(5, Strain::from(trump)) => match answer {
            Call::Double => (0, 3),
            Call::Pass => (1, 4),
            Call::Bid(bid) if bid_successor(their) == Some(bid) => (2, 5),
            _ => return None,
        },
        // DEPO at or above: parity alone — the largest count our own hand
        // leaves possible.
        Call::Bid(_) => {
            let parities = match answer {
                Call::Double => [4, 2, 0],
                Call::Pass => [5, 3, 1],
                _ => return None,
            };
            let partners = parities.into_iter().find(|p| mine + p <= 5)?;
            return Some((trump, mine + partners));
        }
        Call::Redouble => return None,
    };
    Some((trump, resolve_total(mine, low, high)))
}

/// The two counts a 1430 rung leaves open — step 1 is "one or four", step 2
/// "none or three", and the two-keycard rungs are exact
fn answer_band(step: usize) -> (usize, usize) {
    match step {
        1 => (1, 4),
        2 => (0, 3),
        _ => (2, 2),
    }
}

/// The combined count `mine` and an ambiguous `(low, high)` answer resolve to
///
/// Exact by doctrine ([`keycard_answered`]): inside combined 3..=5 the two
/// readings differ by three, so a high reading past five means the low one was
/// meant.  Shared by every position that decodes an answer, so the relay's
/// deeper rungs can never drift from the direct one.
fn resolve_total(mine: usize, low: usize, high: usize) -> usize {
    mine + if mine + high > 5 { low } else { high }
}

/// A long enough proven trump fit stands in for the trump queen
///
/// Counted as our own length plus the *sound floor* of partner's shown length,
/// the same bound [`known_eight_card_fit`] uses, so neither seat can claim a fit
/// the auction has not shown.  The threshold is [`QUEEN_FIT`].
///
/// Why a threshold and not a constant: seeing four keycards already puts one
/// loser on the table, so the slam turns on there not being a *second* one in
/// trumps, and how likely that is depends entirely on the fit.  Measured over
/// random deals at four keycards (`probe-trump-queen`), the queen is worth
/// **+13.9pp** to a six with an eight-card fit, **+7.6pp** at nine and
/// **+3.5pp** at ten: an eight-card fit needs the honour to have a finesse to
/// take, a ten-card fit draws trumps in two rounds without it, and nine is in
/// between — which is exactly where a sweep, not a constant, belongs.
fn long_fit_for_queen(hand: Hand, context: &Context<'_>, trump: Suit) -> bool {
    let shown = hand[trump].len() + usize::from(context.inferences().partner().length(trump).min);
    shown >= usize::from(QUEEN_FIT)
}

/// We hold the trump queen, or the side has shown the ten-card fit that stands
/// in for it — the answerer's queen bit, and the asker's when it can settle the
/// question from its own hand
fn holds_queen(hand: Hand, context: &Context<'_>, trump: Suit) -> bool {
    hand[trump].contains(Rank::Q) || long_fit_for_queen(hand, context, trump)
}

/// The keycard conversation whose ask sits `back` calls behind the end, with
/// its answer on a 1430 rung and a relay that had room to exist
///
/// The shared spine of every relay position: one place derives the trump (from
/// the **original** ask's index, so all six rungs count against the one suit),
/// one place holds the recognizability gates [`keycard_asked_face`] holds, and
/// one place decides the relay existed at all.  Returns the trump and the 1430
/// answer the relay hangs off.
fn relay_window(hand: Hand, context: &Context<'_>, back: usize) -> Option<(Suit, Bid, usize)> {
    if !relay_window_face(context, back) {
        return None;
    }
    let auction = context.auction();
    let anchor = auction.len() - back;
    let ask = keycard_ask_bid(auction, anchor, relocation(context.reading_profile()))?;
    let Call::Bid(answer) = auction[anchor + 2] else {
        return None;
    };
    let step = answer_step(ask, answer)?;
    let trump = answer_trump(hand, context, anchor)?;
    queen_ask_room(answer, trump)?;
    Some((trump, answer, step))
}

/// The face half of [`relay_window`]: every gate that reads the auction alone,
/// no hand and no reading
///
/// The [`Rules::face`] gate the relay's artificial rungs attach to, so bidder
/// and reader share one predicate and cannot drift — the §7.3.1 discipline,
/// and it matters more here than anywhere: the relay's rungs land on
/// 4♠/4NT/5♣–5NT/6♣–6♥, so an ungated alerted rule would erase the natural
/// reading of those calls on every face in the game.  Necessarily looser than
/// the constraint (it cannot derive the trump), which is the right direction:
/// the gate must be *implied by* the constraint for exclusion to stay sound.
fn relay_window_face(context: &Context<'_>, back: usize) -> bool {
    if !context.reading_profile().floor_rkcb {
        return false;
    }
    let auction = context.auction();
    let Some(anchor) = auction.len().checked_sub(back) else {
        return false;
    };
    let Some(ask) = keycard_ask_bid(auction, anchor, relocation(context.reading_profile())) else {
        return false;
    };
    if !opponents_quiet_since(auction, anchor) {
        return false;
    }
    if opening_bid(auction).is_none_or(|(index, _)| index == anchor) {
        return false;
    }
    if anchor >= 2 && matches!(auction[anchor - 2], Call::Bid(bid) if bid.strain == Strain::Notrump)
    {
        return false;
    }
    matches!(auction.get(anchor + 2), Some(&Call::Bid(answer)) if answer_step(ask, answer).is_some())
}

/// The side kings we hold ourselves
fn side_kings(hand: Hand, trump: Suit) -> usize {
    Suit::ASC
        .into_iter()
        .filter(|&suit| suit != trump && hand[suit].contains(Rank::K))
        .count()
}

/// Partner's queen ask awaits our reply — the relay one round on from the 1430
/// answer we just gave.  Returns the trump and the whole reply map.
fn queen_asked(hand: Hand, context: &Context<'_>) -> Option<(Suit, RelayMap)> {
    let (trump, answer, _) = relay_window(hand, context, 6)?;
    let auction = context.auction();
    let map = relay_map(answer, trump)?;
    (auction[auction.len() - 2] == Call::Bid(map.ask)).then_some((trump, map))
}

/// Partner answered our queen ask: the trump, the combined keycard count, the
/// map the reply was read off, and the reply itself
fn queen_answered(hand: Hand, context: &Context<'_>) -> Option<(Suit, usize, RelayMap, Reply)> {
    use super::american::slam::count_keycards;
    let (trump, answer, step) = relay_window(hand, context, 8)?;
    let auction = context.auction();
    let n = auction.len();
    if matches!(auction[n - 1], Call::Bid(_)) {
        return None;
    }
    let map = relay_map(answer, trump)?;
    if auction[n - 4] != Call::Bid(map.ask) {
        return None;
    }
    let reply = read_reply(&map, auction[n - 2])?;
    let (low, high) = answer_band(step);
    Some((
        trump,
        resolve_total(count_keycards(hand, trump), low, high),
        map,
        reply,
    ))
}

/// Partner's second relay awaits our reply — we showed the queen and a king,
/// partner has the values for seven and wants one more king.  Returns the
/// trump, the index of the king we already named, and the two rungs.
fn king_asked(hand: Hand, context: &Context<'_>) -> Option<(Suit, KingRelay)> {
    let (trump, answer, _) = relay_window(hand, context, 10)?;
    let auction = context.auction();
    let n = auction.len();
    let map = relay_map(answer, trump)?;
    if auction[n - 6] != Call::Bid(map.ask) {
        return None;
    }
    let Reply::King(shown) = read_reply(&map, auction[n - 4])? else {
        return None;
    };
    let relay = king_relay(map.kings[shown].1, trump)?;
    (auction[n - 2] == Call::Bid(relay.ask)).then_some((trump, relay))
}

/// Partner answered our second relay: the trump and the side kings the
/// partnership holds (partner's cheap rung is "one more", so the total is a
/// sound floor)
fn king_answered(hand: Hand, context: &Context<'_>) -> Option<(Suit, usize)> {
    let (trump, answer, _) = relay_window(hand, context, 12)?;
    let auction = context.auction();
    let n = auction.len();
    if matches!(auction[n - 1], Call::Bid(_)) {
        return None;
    }
    let map = relay_map(answer, trump)?;
    if auction[n - 8] != Call::Bid(map.ask) {
        return None;
    }
    let Reply::King(shown) = read_reply(&map, auction[n - 6])? else {
        return None;
    };
    let relay = king_relay(map.kings[shown].1, trump)?;
    if auction[n - 4] != Call::Bid(relay.ask) {
        return None;
    }
    let partners = 1 + match auction[n - 2] {
        call if call == Call::Bid(relay.more) => 1,
        call if call == Call::Bid(relay.none) => 0,
        _ => return None,
    };
    Some((trump, side_kings(hand, trump) + partners))
}

/// The combined keycard count after partner's 1430 answer is within `range`,
/// with `trump` the agreed suit
fn keycard_total(
    trump: Suit,
    range: impl core::ops::RangeBounds<usize> + Clone + Send + Sync + 'static,
) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        keycard_answered(hand, context)
            .is_some_and(|(t, total)| t == trump && range.contains(&total))
    })
}

/// The queen question is already settled at the direct-answer position: we
/// hold it (or the ten-card fit stands in), or partner's rung was one of the
/// two-keycard ones that discloses it.  `None` when only the relay can answer.
fn queen_settled(hand: Hand, context: &Context<'_>, trump: Suit) -> Option<bool> {
    if holds_queen(hand, context, trump) {
        return Some(true);
    }
    let auction = context.auction();
    let n = auction.len();
    let ask = keycard_ask_bid(
        auction,
        n.checked_sub(4)?,
        relocation(context.reading_profile()),
    )?;
    let Call::Bid(answer) = auction[n - 2] else {
        return None;
    };
    match answer_step(ask, answer)? {
        3 => Some(false),
        4 => Some(true),
        _ => None,
    }
}

/// The queen cannot change what the asker bids
///
/// Two different questions share the trump suit and must not share a threshold:
///
/// - the **answerer** asks "is my suit as good as the queen?", and that has to
///   hold up for a grand, so it takes ten ([`QUEEN_FIT`]);
/// - the **asker** asks "can the reply change my call?", and at nine it cannot
///   — six is bid over a denial anyway (`QUEEN_BUFF_FIT`), so the round
///   is spent for nothing.
///
/// Both roads end at six; only the asker's saves a round of bidding.
fn queen_moot(hand: Hand, context: &Context<'_>, trump: Suit) -> bool {
    holds_queen(hand, context, trump) || {
        let shown =
            hand[trump].len() + usize::from(context.inferences().partner().length(trump).min);
        shown >= usize::from(QUEEN_BUFF_FIT)
    }
}

/// The relay is worth making at the direct-answer position: the queen is still
/// open and the ladder has room for the ask.  Its negation is the "no space to
/// ask" case, where the asker bets the small slam on four keycards.
fn relay_available(hand: Hand, context: &Context<'_>, trump: Suit) -> bool {
    if queen_settled(hand, context, trump).is_some() || queen_moot(hand, context, trump) {
        return false;
    }
    let auction = context.auction();
    let n = auction.len();
    // A quiet window only.  Under interference the 1430 ladder already trades
    // the queen away (ROPI/DOPI/DEPO), and the relay's rungs are exactly the
    // room their bid took.
    n >= 3
        && auction[n - 3] == Call::Pass
        && matches!(auction[n - 2], Call::Bid(answer) if queen_ask_room(answer, trump).is_some())
}

/// Our queen ask at the direct-answer position lands on `bid`
///
/// The *geometry* only — whether the queen is still open, whether the ladder has
/// room, and whether `bid` is the rung.  Whether the answer is worth a round is
/// the rule site's business ([`one_keycard_missing`] for the five-versus-six
/// lane, [`grand_zone`] for the seven lane).
///
/// Trump-free: [`keycard_answered`] derives it, so one rule per landing call
/// serves every trump — the same economy the 1430 rungs get from
/// [`answer_step`].
fn queen_ask_here(bid: Bid) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        keycard_answered(hand, context).is_some_and(|(trump, _)| {
            let auction = context.auction();
            relay_available(hand, context, trump)
                && matches!(auction[auction.len() - 2], Call::Bid(answer)
                    if queen_ask_room(answer, trump) == Some(bid))
        })
    })
}

/// Exactly one keycard missing — the count where the trump queen decides
/// between five and six, and so the count where asking pays
///
/// **Ask only when the answer changes the call.**  With all five keycards six
/// is bid whatever comes back, so unless the partnership is exploring seven the
/// relay would spend a round to learn something it will not act on — and spend
/// it at the five level, where the room it costs is the room the signoff needs.
/// The grand lane gets its own rule, conjoined with [`grand_zone`].
fn one_keycard_missing() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, context: &Context<'_>| {
        keycard_answered(hand, context).is_some_and(|(_, total)| total == 4)
    })
}

/// The queen is known good, or the position never got to ask — the conjunct
/// that turns the asker's six into "four keycards **and** the queen"
///
/// Five keycards bid six whatever the queen does (all four aces and the trump
/// king are on the table), and where the relay had no room the asker bets it
/// on four, exactly as the floor does today.
fn queen_ok(trump: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        keycard_answered(hand, context).is_some_and(|(_, total)| {
            total >= 5
                || queen_settled(hand, context, trump) == Some(true)
                || !relay_available(hand, context, trump)
        })
    })
}

/// The relay is available, so the direct grand blast stands down and lets the
/// conversation find out — RKCB is a slam veto, not a slam seeker
fn relay_pending(trump: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| relay_available(hand, context, trump))
}

/// The one reply our hand makes to partner's queen ask
///
/// Total by construction — every hand lands on exactly one message, which is
/// what lets a single rule per landing call carry the whole ladder and what
/// makes the "skipped steps deny" reading true rather than merely intended.
fn our_reply(hand: Hand, context: &Context<'_>, trump: Suit, map: &RelayMap) -> Reply {
    if !holds_queen(hand, context, trump) {
        return if queen_buff(hand, context, trump) {
            Reply::Buff
        } else {
            Reply::Weak
        };
    }
    map.kings
        .iter()
        .position(|&(suit, _)| hand[suit].contains(Rank::K))
        .map_or(Reply::NoKing, Reply::King)
}

/// Where a reply lands, or `None` for a message this lane cannot carry
fn reply_call(map: &RelayMap, reply: Reply) -> Option<Bid> {
    Some(match reply {
        Reply::Weak => map.weak,
        Reply::Buff => map.deny,
        Reply::King(index) => map.kings.get(index)?.1,
        Reply::NoKing => map.no_king,
    })
}

/// Our reply to partner's queen ask lands on `bid`
///
/// Split in two by `artificial` so the alert can be: the two denials are five
/// and six of the agreed trump — contracts, not codes — while the king rungs
/// and 5NT are artificial and must be alerted and read.  One rule cannot decide
/// that from its landing call alone, because 6♠ is the denial with spades
/// agreed and a king rung with hearts.
fn queen_reply(bid: Bid, artificial: bool) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        queen_asked(hand, context).is_some_and(|(trump, map)| {
            let reply = our_reply(hand, context, trump, &map);
            matches!(reply, Reply::King(_) | Reply::NoKing) == artificial
                && reply_call(&map, reply) == Some(bid)
        })
    })
}

/// No queen, but something the ladder has no rung for and partner cannot see:
/// the fit itself at `QUEEN_BUFF_FIT`, or a side-suit void
fn queen_buff(hand: Hand, context: &Context<'_>, trump: Suit) -> bool {
    let shown = hand[trump].len() + usize::from(context.inferences().partner().length(trump).min);
    shown >= usize::from(QUEEN_BUFF_FIT)
        || Suit::ASC
            .into_iter()
            .any(|suit| suit != trump && hand[suit].is_empty())
}

/// After the relay: the combined keycard count is in `range`, the trump is
/// `trump`, and the queen came back as `want` (or the count made it moot)
fn relay_verdict(
    trump: Suit,
    range: impl core::ops::RangeBounds<usize> + Clone + Send + Sync + 'static,
    want: bool,
) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        queen_answered(hand, context).is_some_and(|(t, total, _, reply)| {
            let queen = matches!(reply, Reply::King(_) | Reply::NoKing);
            t == trump && range.contains(&total) && (queen || total >= 5) == want
        })
    })
}

/// The side kings the partnership has shown by the queen reply alone are at
/// least `want` — our own, plus the one partner named if it named one
fn kings_so_far(trump: Suit, want: usize) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        queen_answered(hand, context).is_some_and(|(t, _, _, reply)| {
            t == trump
                && side_kings(hand, trump) + usize::from(matches!(reply, Reply::King(_))) >= want
        })
    })
}

/// Our second relay over partner's queen-and-king reply lands on `bid`
///
/// Fires only when it can change the call: partner named its cheapest king, so
/// one king of our own already makes the two the grand gate wants.  With none,
/// the second king is the whole question — and with the reply already at six of
/// trump there is nowhere to put it, so [`king_relay`] declines and the asker
/// places the small slam.  The *strength* gate rides the rule site.
fn king_ask_here(bid: Bid) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        queen_answered(hand, context).is_some_and(|(trump, total, map, reply)| {
            let Reply::King(shown) = reply else {
                return false;
            };
            total >= 5
                && side_kings(hand, trump) == 0
                && king_relay(map.kings[shown].1, trump).map(|relay| relay.ask) == Some(bid)
        })
    })
}

/// Our reply to partner's second relay lands on `bid`; `more` is whether we hold
/// a second side king (the first was named by the queen reply)
fn king_reply(bid: Bid, more: bool) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        king_asked(hand, context).is_some_and(|(trump, relay)| {
            (side_kings(hand, trump) >= 2) == more
                && bid == if more { relay.more } else { relay.none }
        })
    })
}

/// Grand-zone values: the authored point floor **and** the net's verdict
///
/// [`points_and_net`] alone is not that.  With
/// [`accountant_floor`][InstinctProfile::accountant_floor] on — the
/// default — its authored arm is dead and the net's break-even test decides by
/// itself, and the net calls a grand plausible on hands the point count puts
/// nowhere near one: probing the `1♠ - 3♠ - 4NT - 5♣` asker, *every* hand strong
/// enough to reach six also cleared it.  A gate that never says no cannot veto
/// anything, and RKCB is a slam veto.
///
/// Requiring both is what makes the relay's grand lane mean what it says: the
/// points have to be there before a round is spent looking at seven, and the
/// net still holds its veto over them.
fn grand_zone(strain: Strain) -> Cons<impl Constraint + Clone> {
    combined_points(37) & points_and_net(combined_points(37), strain, 13)
}

/// The side kings the partnership showed over our king ask are in `range`
fn king_total(
    trump: Suit,
    range: impl core::ops::RangeBounds<usize> + Clone + Send + Sync + 'static,
) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        king_answered(hand, context).is_some_and(|(t, kings)| t == trump && range.contains(&kings))
    })
}

/// Partner's 1430 answer was five of the agreed trump itself, so passing
/// plays it — the cramped-minor signoff
fn answer_is_five_of(trump: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| {
        context.last_bid() == Some(Bid::new(5, Strain::from(trump)))
    })
}

/// Their double sits directly on partner's 1430 answer — the asker is
/// looking at a doubled artificial contract, not a place to play.  Combined
/// with [`keycard_total`] (which pins the ask at `n - 4` and the answer at
/// `n - 2` inside a quiet window), a trailing double can only be theirs and
/// can only double the answer.
fn answer_doubled() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| context.auction().last() == Some(&Call::Double))
}

/// We answered partner's keycard ask and partner has since placed the
/// contract — respect the placement (the asker holds the count); never
/// milestone past it
///
/// The exception: holding the **high** reading of our own answer (four after
/// `5♣`, three after `5♦`, five after `5♥`/`5♠`), the milestone drive stays
/// live — the asker may have taken the low reading; the answerer corrects
/// with a maximum, the standard agreement.  Rounds 2–3 of the A/B lost 11
/// IMPs a board suppressing exactly those corrections.  Holding the low
/// reading, the asker's count is exact and the placement stands.  (Until
/// 2026-10 the exception was "two or more keycards", which also overruled
/// `5♥ - 5♠` on two — once a patch for the pessimistic `asker_after_5h`,
/// fixed 2026-09-30; `probe-rkcb-answerer` then priced passing there at
/// +185 / +248 IMPs per 1M deals, 160 boards.)
fn respect_keycard_signoff() -> Cons<impl Constraint + Clone> {
    use super::american::slam::count_keycards;
    pred(|hand: Hand, context: &Context<'_>| {
        if !context.reading_profile().floor_rkcb {
            return false;
        }
        let auction = context.auction();
        let n = auction.len();
        let Some(ask) = n
            .checked_sub(6)
            .and_then(|i| keycard_ask_bid(auction, i, relocation(context.reading_profile())))
        else {
            return false;
        };
        if !opponents_quiet_since(auction, n - 6) {
            return false;
        }
        let (Call::Bid(answer), Call::Bid(signoff)) = (auction[n - 4], auction[n - 2]) else {
            return false;
        };
        // Landing on a rung is the whole test: over a plain 4NT ask the rungs
        // are the four five-level suits, so the old `level 5 && is_suit` guard
        // is exactly this one — but a relocated ask's step 1 can be 4NT itself
        // (4♠ asking in hearts), which that guard would have thrown away.
        let Some(step) = answer_step(ask, answer) else {
            return false;
        };
        let trump = match signoff.strain.suit() {
            Some(trump) => trump,
            // The doubled-answer escape can land in 5NT (the asker's escape
            // rungs): respect it like any placement, deriving the trump
            // through the shared ladder.  Only when their X sits on our
            // answer — an undisturbed 5NT stays the king ask, not ours to
            // pass.
            None => {
                if signoff.level.get() != 5 || auction[n - 3] != Call::Double {
                    return false;
                }
                match answer_trump(hand, context, n - 6) {
                    Some(trump) => trump,
                    None => return false,
                }
            }
        };
        // The high reading of 1430 steps 1–4: 1-or-4, 0-or-3, 2-or-5 twice.
        count_keycards(hand, trump) != [4, 3, 5, 5][step - 1]
    })
}

/// Partner's last call reads as a control bid agreeing `trump` — the M6.4
/// classifier's own witness carried on [`Inferences`] (a to-play four-level
/// bid is also unread, so "the named suit floors nothing" cannot tell them
/// apart).  A slam try agreeing a suit is never a place to play: it must not
/// be passed out.
///
/// [`Inferences`]: super::inference::Inferences
fn partner_control_bid(trump: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| {
        if !context.reading_profile().control_bid || !context.undisturbed() {
            return false;
        }
        let n = context.auction().len();
        n >= 2
            && context
                .inferences()
                .control_bid()
                .is_some_and(|(index, agreed)| usize::from(index) == n - 2 && agreed == trump)
    })
}

/// A known eight-card fit in `suit`: our exact length plus partner's shown floor
/// reaches eight — the bridge-true test, sound because it counts partner's
/// *guaranteed* minimum ([`Inferences`]), never an overbid
///
/// This replaces a hand-rolled enumeration of length pairs (`(5,3)|(3,5)|(2,6)`)
/// that only recognised a fit when *one* hand showed five-plus, so a bare 4-4
/// (opener's jump-shift/reverse names a four-card suit; responder holds four) was
/// invisible and a known eight-card major slipped into `3NT` instead of `4M`.
/// The sole exception is a bare 4-4 opposite our own flat `4-3-3-3`: no ruffing
/// value, so notrump's nine-trick game outscores the suit's ten and it is not a
/// playing fit (a shapely partner is not 4333 and shows the fit from its own
/// seat).  A/B'd a plain-DD win at both vulnerabilities.
///
/// [`Inferences`]: super::inference::Inferences
fn known_eight_card_fit(suit: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        let mine = hand[suit].len();
        let partner = usize::from(context.inferences().partner().length(suit).min);
        mine + partner >= 8 && !bare_four_four_own_flat(hand, suit, partner)
    })
}

/// A bare 4-4 (neither hand five-plus) opposite our own flat 4-3-3-3 has no
/// ruffing value — sorted lengths [4,3,3,3] is exactly that shape.  The
/// measured carve of [`known_eight_card_fit`], shared with the RKCB ask gate
/// so a fit the machinery refuses to play never becomes its trump.
fn bare_four_four_own_flat(hand: Hand, suit: Suit, partner_min: usize) -> bool {
    hand[suit].len() == 4 && partner_min == 4 && {
        let mut lens = Suit::ASC.map(|s| hand[s].len());
        lens.sort_unstable_by(|a, b| b.cmp(a));
        lens == [4, 3, 3, 3]
    }
}

/// Our side holds at least `threshold` combined points: our exact count plus the
/// *sound floor* of partner's shown points ([`Inferences`]), so the true total
/// is never less than the test admits
///
/// This is the general game/slam trigger.  Where the special-cased forces (a
/// strong-notrump responder, a strong 2♣) encode a single auction, this fires on
/// *any* auction whose shown strength reaches a milestone — the inference floor
/// makes it sound, never an overbid on a hand that could be weaker than counted.
///
/// [`Inferences`]: super::inference::Inferences
fn combined_points(threshold: u8) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        let partner_min = context.inferences().partner().strength.shown_floor();
        let own = point_count_on(context.reading_profile().point_scale, hand);
        u16::from(own) + u16::from(partner_min) >= u16::from(threshold)
    })
}

/// Raw HCP of a whole hand — the notrump valuation, no distributional upgrade
fn raw_hcp(hand: Hand) -> u8 {
    Suit::ASC
        .iter()
        .map(|&suit| holding_hcp::<u8>(hand[suit]))
        .sum()
}

/// [`combined_points`] for notrump: both hands on raw HCP (length and shortness
/// are worthless in notrump), reading partner's crisp `hcp` gauge when populated
///
/// Edit 2 — with [`nt_hcp_read`][InstinctProfile::nt_hcp_read] off this is
/// [`combined_points`] verbatim
/// (`point_count` own, partner's length-scale `points` floor), so the notrump
/// milestones stay byte-identical until the knob flips.
fn combined_hcp(threshold: u8) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        let inferences = context.inferences();
        let partner = inferences.partner();
        let (own, partner_min) = if pinned(context).nt_hcp_read {
            (
                raw_hcp(hand),
                partner
                    .strength
                    .hcp_floor()
                    .unwrap_or_else(|| partner.strength.shown_floor()),
            )
        } else {
            (
                point_count_on(context.reading_profile().point_scale, hand),
                partner.strength.shown_floor(),
            )
        };
        u16::from(own) + u16::from(partner_min) >= u16::from(threshold)
    })
}

/// [`combined_points`] against the live
/// [`floor_slam_entry`][InstinctProfile::floor_slam_entry] floor — read at
/// classify time (not baked at construction) so an A/B harness can flip the
/// RKCB-ask threshold per call, matching the other floor knobs.
fn slam_entry_reached() -> Cons<impl Constraint + Clone> {
    pred(|hand: Hand, context: &Context<'_>| {
        // Accountant mode: enter keycarding once the small slam clears the entry
        // probability — the net analogue of the support-point floor below.
        if pinned(context).accountant_floor {
            return keycard_trump(hand, context).is_some_and(|trump| {
                let strain = Strain::from(trump);
                accountant_accepts(
                    hand,
                    context,
                    strain,
                    12,
                    AccountantThreshold::Inclusive(SLAM_ENTRY_P),
                )
            });
        }
        // Fit-known: the RKCB ask only fires on a shown trump, so count
        // shortness as support value.  Still the suit-blind scalar — the
        // trump here is dynamic (`keycard_trump`), and the migration to
        // `support_point_count_in` is a ledger follow-up with its own
        // `floor_slam_entry` resweep.
        let partner_min = partner_slam_strength(context);
        let reading = context.reading_profile();
        let own = support_point_count_on(reading.support_points, reading.point_scale, hand);
        u16::from(own) + u16::from(partner_min) >= u16::from(pinned(context).floor_slam_entry)
    })
}

/// The major-game gate that counts trump length as points (see
/// [`fit_sum_game`][InstinctProfile::fit_sum_game]).
///
/// Folds the known combined trump length — our holding in `suit` plus partner's
/// shown floor, the same sum [`known_eight_card_fit`] gates on — into the point
/// total: game once `own_points + partner_shown_floor + fit >= t` (default `t =
/// 31`; the floor is `Strength::shown_floor`, the legacy `points` floor
/// lifted by any populated support promise).  A ninth trump then buys game a
/// point cheaper, a tenth two.  Partner's
/// *minimum* length and points keep it a sound floor, never an overbid.  The
/// eight-card-fit gate still lives on the rule's [`known_eight_card_fit`]; this
/// only moves the point boundary.
///
/// `slack` lowers the threshold, so `fit_sum_game(suit, COLLAR_SLACK)` is the
/// collar arm of [`points_or_net`] at the fitted-major game.  It subtracts from
/// the live [`fit_sum_game`][InstinctProfile::fit_sum_game], so the collar
/// keeps tracking the agreement instead of pinning a second constant.
fn fit_sum_game(suit: Suit, slack: u8) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        // Fit-known (the rule pairs this with `known_eight_card_fit`), so count
        // shortness as support value — side suits only, never the own trump
        // holding; the fit length term is explicit.
        let inferences = context.inferences();
        let partner = inferences.partner();
        // Edit 1: partner's raise valued on the support scale when that gauge is
        // populated (a fit-showing raise fired), else the length-scale floor.
        let partner_pts = pinned(context)
            .fit_sum_support_read
            .then(|| partner.strength.support_floor(suit))
            .flatten()
            .unwrap_or_else(|| partner.strength.shown_floor());
        let reading = context.reading_profile();
        let own =
            support_point_count_in_on(reading.support_points, reading.point_scale, hand, suit);
        let fit = hand[suit].len() as u16 + u16::from(partner.length(suit).min);
        u16::from(own) + u16::from(partner_pts) + fit
            >= u16::from(pinned(context).fit_sum_game.saturating_sub(slack))
    })
}

/// Make probability of the small slam at which the accountant floor's RKCB ask
/// fires — deliberately below [`break_even`]'s even-money decision line,
/// because the ask buys information: inside the band the keycard answer
/// converts the guess (two keycards missing → sign off at five, at most one →
/// bid the slam).  The one accountant constant with no derivation behind it; sweep
/// it if the A/B lands close.
const SLAM_ENTRY_P: f32 = 0.35;

/// The make probability at which bidding on breaks even in IMPs against
/// stopping in the cold alternative — the economics half of the accountant floor
///
/// A gate prices a *call*, and the house scoring split prices calls under
/// perfect defense (`ns_score_bid` is the call scorer; the M3.1 7NT flood is
/// why), so the failing branch of the contemplated game is **down one
/// doubled**: non-vul risks 6 IMPs (−100 against the +140 partscore) to gain
/// 6, vul risks 8 (−200) to gain 10.  The undoubled derivation in
/// `docs/ai-bidder/evaluator-net.md` gave 5/11 and 6/16; doubling our own
/// failure is also the adverse-selection premium (the layouts where a marginal
/// game fails are the ones where the double gets found) and a hedge against
/// the estimator's winner's curse at the firing margin.  The slam and grand
/// rows keep the plain-derived values: their risk side is dominated by the
/// lost game bonus, and the doubled undertrick moves them at most one IMP
/// bucket — inside the derivation's own assumption noise.  `tricks` keys the
/// decision: ≤ 11 is a game, 12 the small slam, 13 the grand.
// ponytail: the endpoints (plain 5/11–6/16, doubled 6/12–8/18) bracket the
// truth; a q = P(doubled | we fail) dial interpolating them is the upgrade if
// neither endpoint A/Bs clean.
fn break_even(tricks: u8, strain: Strain, vul_we: bool) -> f32 {
    match (tricks, strain, vul_we) {
        (..=11, _, false) => 6.0 / 12.0,
        (..=11, _, true) => 8.0 / 18.0,
        (12, _, _) => 0.5,
        (_, Strain::Hearts | Strain::Spades, false) => 14.0 / 24.0,
        (_, Strain::Hearts | Strain::Spades, true) => 17.0 / 30.0,
        (_, _, false) => 14.0 / 25.0,
        (_, _, true) => 16.0 / 29.0,
    }
}

/// Who would declare a contract of ours in `strain`: the first of our side to
/// have named it in the auction, else the actor (bidding it now would name it
/// first).  The evaluator's trick columns are per-declarer — double-dummy
/// tricks depend on who is on lead — so the accountant gates price the seat that
/// would actually play the hand.
fn our_declarer(context: &Context<'_>, strain: Strain) -> Relative {
    let auction = context.auction();
    auction
        .iter()
        .enumerate()
        .find_map(
            |(index, &call)| match (call, relative_of(auction.len(), index)) {
                (Call::Bid(bid), who @ (Relative::Me | Relative::Partner))
                    if bid.strain == strain =>
                {
                    Some(who)
                }
                _ => None,
            },
        )
        .unwrap_or(Relative::Me)
}

/// [`our_declarer`]'s mirror: who would declare a contract of *theirs* in
/// `strain`.  The evaluator computes the opponent columns on every forward
/// pass and nothing read them before [`competitive_gate`].
fn their_declarer(context: &Context<'_>, strain: Strain) -> Relative {
    let auction = context.auction();
    auction
        .iter()
        .enumerate()
        .find_map(
            |(index, &call)| match (call, relative_of(auction.len(), index)) {
                (Call::Bid(bid), who @ (Relative::Lho | Relative::Rho)) if bid.strain == strain => {
                    Some(who)
                }
                _ => None,
            },
        )
        .unwrap_or(Relative::Rho)
}

/// `P(they double | we buy this contract and make it)` at
/// [`competitive_gate`]'s own trigger — 0.274–0.381 across the four
/// (level, vulnerability) cells
const Q_MAKE: f32 = 0.33;

/// `P(they double | we buy this contract and fail)` at the same trigger —
/// 0.613–0.698 across the same cells
///
/// The lift over [`Q_MAKE`] is only 1.6–2.5×, so **both** branches carry a
/// rate: a third of the contracts we buy here are doubled *and* make.  Read
/// marginally the lift is 4.8–7.0× and the rate itself 0.03–0.18 rather than
/// ≈0.52 — the reading that would have shipped had the calibration not been
/// conditioned on the trigger (`docs/ai-bidder/doubling-calibration.md`,
/// seed `1786488117`, sha `abdafcc`).
const Q_FAIL: f32 = 0.65;

/// How far [`competitive_gate`]'s economics must separate two calls before it
/// acts, in raw score points — about one trick at a doubled five-level
/// contract, comfortably above the estimator's per-column error priced in
/// points.  The competitive accountant's one underived constant, in the
/// [`SLAM_ENTRY_P`] idiom; sweep it if the A/B lands close.
const COMPETITIVE_MARGIN: f32 = 300.0;

/// The logit [`competitive_gate`] charges Pass when the economics prefer the
/// double.  Finite by invariant — Pass is always legal, so the missing-double
/// lever tilts the argmax instead of forcing it — and sized in the book's
/// ~3-nat convention.
const PASS_DEMOTION: f32 = 3.0;

/// The highest level at which [`competitive_gate`] will *push* a double
///
/// Above it a double is an information transfer no leaf model can price: our
/// `X` tells them their slam is off, they correct to the one that is on, and
/// the auction the economics assumed had ended runs on.  The first A/B's whole
/// loss tail was six- and seven-level doubles run out of (`7♦ X` → `7♠`), so
/// only *adding* a double is capped — masking one stays unconditional at every
/// level, since that direction removes the call the tail blames.
const DOUBLE_PUSH_CEILING: u8 = 5;

/// Expected raw score of `bid`, signed to its **declaring** side, over that
/// declarer's estimated trick distribution
///
/// The Gaussian twin of `average_ns_par`'s integer kernel (`stats.rs`): the
/// same `Σ P(T = k)·score(k)`, with the histogram replaced by half-trick
/// buckets off the fitted CDF and both tails folded into 0 and 13 so the
/// weights sum to one.  `double_rate` is `P(the contract ends doubled)` per
/// branch, taking whether the contract made — 0 or 1 for a penalty the auction
/// has already settled, [`Q_MAKE`] / [`Q_FAIL`] for one we are contemplating
/// buying.  Summing over the whole distribution rather than the mean is the
/// point: a floor that cannot see the doubled-down-three branch is a floor that
/// overbids.
fn expected_score(
    tricks: Gaussian,
    bid: Bid,
    vul_declarer: bool,
    double_rate: impl Fn(bool) -> f32,
) -> f32 {
    let needed = bid.level.get() + 6;
    let plain = Contract {
        bid,
        penalty: Penalty::Undoubled,
    };
    let doubled = Contract {
        bid,
        penalty: Penalty::Doubled,
    };
    (0..=13u8)
        .map(|taken| {
            let below = if taken == 0 {
                0.0
            } else {
                tricks.cdf(f32::from(taken) - 0.5)
            };
            let above = if taken == 13 {
                1.0
            } else {
                tricks.cdf(f32::from(taken) + 0.5)
            };
            let q = double_rate(taken >= needed);
            let score = (1.0 - q) * plain.score(taken, vul_declarer) as f32
                + q * doubled.score(taken, vul_declarer) as f32;
            (above - below) * score
        })
        .sum()
}

/// Their live undoubled bid at the four-level or higher — the trigger half of
/// [`competitive_gate`]
fn their_live_game_bid(context: &Context<'_>) -> Option<Bid> {
    their_live_undoubled_bid(context).filter(|bid| bid.level.get() >= 4)
}

/// Their live undoubled bid, at any level
fn their_live_undoubled_bid(context: &Context<'_>) -> Option<Bid> {
    let auction = context.auction();
    let acted = auction.iter().rposition(|&call| call != Call::Pass)?;
    let bid = context.last_bid()?;
    // Undoubled and last acted by an opponent, so that last action *is* the bid.
    (context.penalty() == Penalty::Undoubled && !(auction.len() - acted).is_multiple_of(2))
        .then_some(bid)
}

/// Whether their live bid is structurally natural: their side's first bid, or
/// a strain it had already named — the proxy behind
/// [`competitive_push_natural_only`][InstinctProfile::competitive_push_natural_only]
///
/// `ponytail:` a shape test, not a reading — a cue in a strain they cue-bid
/// before passes it; the alerted reading is the upgrade if the A/B asks.
fn their_bid_looks_natural(context: &Context<'_>, theirs: Bid) -> bool {
    let auction = context.auction();
    let Some(acted) = auction.iter().rposition(|&call| call != Call::Pass) else {
        return true;
    };
    let mut earlier = auction[..acted]
        .iter()
        .enumerate()
        .filter(|(i, _)| (auction.len() - i) % 2 == 1)
        .filter_map(|(_, &call)| match call {
            Call::Bid(bid) => Some(bid),
            _ => None,
        })
        .peekable();
    earlier.peek().is_none() || earlier.any(|bid| bid.strain == theirs.strain)
}

/// Reprice the contested game-level node from the accountant's economics — the
/// [`competitive_accountant`][InstinctProfile::competitive_accountant] stage of
/// the learned floor
///
/// Runs in the floor's judgement path after the legality mask, and only when
/// the last live undoubled bid is theirs at the four-level or higher and our
/// side has already named a strain.  Above the three-level the book is silent
/// by construction, so without this stage the node is decided by unpriced
/// judgement logits alone.
///
/// Three actions, every one a **demotion** — the net stays the only physics and
/// the gate never introduces a call the net did not rank:
///
/// - veto a candidate bid whose expected score trails the better of defending
///   undoubled and defending doubled (the anti-phantom-save direction);
/// - mask a phantom penalty double;
/// - charge Pass [`PASS_DEMOTION`] when the double is the better bet, and their
///   contract is no higher than [`DOUBLE_PUSH_CEILING`] — the one action that
///   adds a call, switched off alone by
///   [`competitive_pass_demotion`][InstinctProfile::competitive_pass_demotion].
///
/// Candidates are the cheapest legal bid in each strain our side has already
/// named.  Jumps and fresh strains stay the net's judgement, and three leaf
/// approximations are deliberate: the double ends the auction, we buy what we
/// bid, and nobody saves over our save.  Pricing those exactly is the
/// equilibrium loop `average_ns_par` already runs over histograms — the
/// chartered v2, after this leaf gate's A/B says the physics holds.
pub(crate) fn competitive_gate(logits: &mut Logits, hand: Hand, context: &Context<'_>) {
    let profile = pinned(context);
    if !profile.competitive_accountant {
        return;
    }
    let Some(theirs) = their_live_game_bid(context) else {
        return;
    };
    let estimates = context.trick_estimates(hand);
    let vul = context.vul();

    // Their contract is scored to them, so our side's price is its negation.
    let defence = estimates.get(theirs.strain, their_declarer(context, theirs.strain));
    let vul_them = vul.contains(RelativeVulnerability::THEY);
    let pass = -expected_score(defence, theirs, vul_them, |_| 0.0);
    let double = -expected_score(defence, theirs, vul_them, |_| 1.0);
    let defend = pass.max(double);

    let vul_we = vul.contains(RelativeVulnerability::WE);
    for strain in Strain::ASC {
        let Some(level) = context.min_level(strain).filter(|_| context.we_bid(strain)) else {
            continue;
        };
        let bid = Bid { level, strain };
        let ours = estimates.get(strain, our_declarer(context, strain));
        let offence = expected_score(ours, bid, vul_we, |made| if made { Q_MAKE } else { Q_FAIL });
        if offence < defend - COMPETITIVE_MARGIN {
            logits.0[Call::Bid(bid)] = f32::NEG_INFINITY;
            COMPETITIVE_FIRED[0].fetch_add(1, atomic::Ordering::Relaxed);
        }
    }

    if double < pass - COMPETITIVE_MARGIN {
        logits.0[Call::Double] = f32::NEG_INFINITY;
        COMPETITIVE_FIRED[1].fetch_add(1, atomic::Ordering::Relaxed);
    } else if profile.competitive_pass_demotion
        && double > pass + COMPETITIVE_MARGIN
        && theirs.level.get() <= DOUBLE_PUSH_CEILING
        && (!profile.competitive_push_natural_only || their_bid_looks_natural(context, theirs))
    {
        // Never `-∞`: a distribution must survive every stage (invariant §0.2).
        logits.0[Call::Pass] -= PASS_DEMOTION;
        COMPETITIVE_FIRED[2].fetch_add(1, atomic::Ordering::Relaxed);
    }
}

/// [`competitive_gate`]'s per-action fire counts for this process
static COMPETITIVE_FIRED: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

/// How often each `competitive_gate` action has fired in this process — bid
/// vetoes, masked doubles, demoted passes
///
/// Attribution for the gate's A/B, which sees only that an auction diverged: a
/// pooled verdict cannot say whether the vetoes carried the demotions or the
/// other way round.  One `bba-gen` shard is one process, so an arm's totals are
/// the sum over its shards.  Monotone and never reset; `Relaxed` because the
/// counts are read after the run, not raced on.
#[must_use]
pub fn competitive_counts() -> [u64; 3] {
    std::array::from_fn(|action| COMPETITIVE_FIRED[action].load(atomic::Ordering::Relaxed))
}

/// Mask the suit bids nobody has the cards for — the
/// [`new_suit_veto`][InstinctProfile::new_suit_veto] stage of the learned floor
///
/// Runs in the floor's judgement path after the legality mask.  A suit bid is a
/// phantom when we hold at most four cards in it *and* our length plus the
/// minimum partner's calls have announced there reaches at most five: nobody at
/// the table has promised a playable trump suit, so the contract is named off
/// the bare envelope.  Every action is a demotion — the net stays the only
/// physics, `Pass` is never touched, and a distribution always survives.
///
/// Deliberately hand-conditioned and free of any bid-identity term.  The strain
/// bits on [`Context`] are side-scoped and set for artificial calls, so a
/// transfer or a cue would read as "we bid that suit" and exempt the very calls
/// this rail exists for.  Reading the announced minimum instead is sound in the
/// one direction that matters (`Inferences` never over-promises length), which
/// is why an announced eight-card fit can never trip the predicate: the rail is
/// scoped off agreed fits without a second test for one.
///
/// Notrump is untouched — [`Strain::suit`] is `None` there, and a strain with
/// no suit has no length to be phantom about.
pub(crate) fn new_suit_gate(logits: &mut Logits, hand: Hand, context: &Context<'_>) {
    if !pinned(context).new_suit_veto {
        return;
    }
    let inferences = context.inferences();
    let partner = inferences.announced(Relative::Partner);
    // The net's own pick, and whether we take it away — the only count that
    // says the rail *changed* an auction.  Compared on the pre-mask logits, so
    // the loop stays single-pass.
    let mut top: Option<(f32, bool)> = None;
    let mut masked = 0;
    for (call, logit) in logits.iter_mut() {
        if !logit.is_finite() {
            continue;
        }
        let phantom = match call {
            Call::Bid(bid) => bid.strain.suit().is_some_and(|suit| {
                let own = hand[suit].len();
                own <= 4 && own + usize::from(partner.length(suit).min) <= 5
            }),
            _ => false,
        };
        if top.is_none_or(|(best, _)| *logit > best) {
            top = Some((*logit, phantom));
        }
        if phantom {
            *logit = f32::NEG_INFINITY;
            masked += 1;
        }
    }
    if masked != 0 {
        NEW_SUIT_FIRED[1].fetch_add(masked, atomic::Ordering::Relaxed);
        if top.is_some_and(|(_, phantom)| phantom) {
            NEW_SUIT_FIRED[0].fetch_add(1, atomic::Ordering::Relaxed);
        }
    }
}

/// `new_suit_gate`'s fire counts for this process
static NEW_SUIT_FIRED: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// How often the phantom-suit rail has acted in this process — decisions whose
/// top call it took away, then candidate bids it masked
///
/// The two differ by three orders of magnitude — 36,998 against 27,260,473
/// over the rail's A/B — and answer different questions.  Two factors compound:
/// a floor decision with a silent partner offers a short suit at every level,
/// so the second number counts tens of masks per decision and measures *reach*;
/// and of the decisions that mask anything, only a minority lose the call the
/// net actually wanted.  Only the first number says the rail changed what we
/// bid, which is what an A/B's divergence is made of.  One `bba-gen` shard is
/// one process, so an arm's totals are the sum over its shards.  Monotone and
/// never reset; `Relaxed` because the counts are read after the run, not raced
/// on.
#[must_use]
pub fn new_suit_counts() -> [u64; 2] {
    std::array::from_fn(|action| NEW_SUIT_FIRED[action].load(atomic::Ordering::Relaxed))
}

/// Mask our side's suit pulls of their `3NT` or game — the
/// [`their_3nt_pull_veto`][InstinctProfile::their_3nt_pull_veto] and
/// [`their_game_pull_veto`][InstinctProfile::their_game_pull_veto] stages of
/// the learned floor
///
/// Fires only when the opponents' last bid is `3NT` or a game and every call
/// our side has made is a pass, double or redouble.  Over `3NT` every suit bid
/// in a suit we hold five cards or fewer in is masked; over `4♥`, `4♠`, `5♣`
/// or `5♦`, four cards or fewer.  Longer suits, notrump, `X` and `Pass` are
/// untouched, so a distribution always survives.  With
/// [`their_3nt_unusual_veto`][InstinctProfile::their_3nt_unusual_veto] `4NT`
/// over `3NT` is masked too unless we hold two five-card suits, and with
/// [`their_2nt_unusual_veto`][InstinctProfile::their_2nt_unusual_veto] the
/// same over `2NT`.
pub(crate) fn their_contract_gate(logits: &mut Logits, hand: Hand, context: &Context<'_>) {
    let profile = pinned(context);
    if !profile.their_3nt_pull_veto
        && !profile.their_3nt_unusual_veto
        && !profile.their_game_pull_veto
        && !profile.their_2nt_unusual_veto
    {
        return;
    }
    let auction = context.auction();
    let n = auction.len();
    let Some(last) = auction.iter().rposition(|c| matches!(c, Call::Bid(_))) else {
        return;
    };
    let theirs = !(n - last).is_multiple_of(2);
    // Our calls sit an even distance back from the call about to be made.
    let we_bid = auction
        .iter()
        .rev()
        .skip(1)
        .step_by(2)
        .any(|c| matches!(c, Call::Bid(_)));
    let Call::Bid(bid) = auction[last] else {
        return;
    };
    if !theirs || we_bid {
        return;
    }
    let pull_max = match (bid.level.get(), bid.strain) {
        (3, Strain::Notrump) if profile.their_3nt_pull_veto => Some(5),
        (4, Strain::Hearts | Strain::Spades) | (5, Strain::Clubs | Strain::Diamonds)
            if profile.their_game_pull_veto =>
        {
            Some(4)
        }
        _ => None,
    };
    if let Some(max) = pull_max {
        for (call, logit) in logits.iter_mut() {
            if let Call::Bid(bid) = call
                && bid
                    .strain
                    .suit()
                    .is_some_and(|suit| hand[suit].len() <= max)
            {
                *logit = f32::NEG_INFINITY;
            }
        }
    }
    let unusual = match (bid.level.get(), bid.strain) {
        (3, Strain::Notrump) => profile.their_3nt_unusual_veto,
        (2, Strain::Notrump) => profile.their_2nt_unusual_veto,
        _ => false,
    };
    if unusual && Suit::ASC.iter().filter(|&&s| hand[s].len() >= 5).count() < 2 {
        logits[Call::Bid(Bid::new(4, Strain::Notrump))] = f32::NEG_INFINITY;
    }
}

/// Mask our silent side's double of their `2NT` opening auction — the
/// [`their_2nt_double_veto`][InstinctProfile::their_2nt_double_veto],
/// [`their_2nt_bid_veto`][InstinctProfile::their_2nt_bid_veto] and
/// [`their_2nt_short_bid_veto`][InstinctProfile::their_2nt_short_bid_veto]
/// stages of the learned floor
///
/// Fires only when the first bid of the auction is the opponents' `2NT` and
/// every call our side has made is a pass.  Then `X` is masked, with
/// 7 HCP or fewer every bid too, and every suit bid on four cards or fewer; `Pass` is untouched, so a distribution always
/// survives.
pub(crate) fn their_2nt_gate(logits: &mut Logits, hand: Hand, context: &Context<'_>) {
    let profile = pinned(context);
    let junk = profile.their_2nt_bid_veto && raw_hcp(hand) <= 7;
    if !profile.their_2nt_double_veto && !junk && !profile.their_2nt_short_bid_veto {
        return;
    }
    let auction = context.auction();
    let Some(first) = auction.iter().position(|c| matches!(c, Call::Bid(_))) else {
        return;
    };
    let theirs = !(auction.len() - first).is_multiple_of(2);
    let we_silent = auction
        .iter()
        .rev()
        .skip(1)
        .step_by(2)
        .all(|c| *c == Call::Pass);
    if !theirs || auction[first] != Call::Bid(Bid::new(2, Strain::Notrump)) || !we_silent {
        return;
    }
    if profile.their_2nt_double_veto {
        logits[Call::Double] = f32::NEG_INFINITY;
    }
    if junk {
        for (call, logit) in logits.iter_mut() {
            if matches!(call, Call::Bid(_)) {
                *logit = f32::NEG_INFINITY;
            }
        }
    }
    if profile.their_2nt_short_bid_veto {
        for (call, logit) in logits.iter_mut() {
            if let Call::Bid(bid) = call
                && bid.strain.suit().is_some_and(|suit| hand[suit].len() <= 4)
            {
                *logit = f32::NEG_INFINITY;
            }
        }
    }
}

/// Mask our silent side's action over their invitation after their `1NT` —
/// the [`their_nt_invite_double_veto`][InstinctProfile::their_nt_invite_double_veto]
/// and [`their_nt_invite_bid_veto`][InstinctProfile::their_nt_invite_bid_veto]
/// stages of the learned floor
///
/// Fires only when the first bid of the auction is the opponents' `1NT` (any
/// seat), every call our side has made is a pass, and their last bid is
/// **responder's**: either `2NT` or a three-level **major** in a strain opener
/// bid before — a true raise, below game by construction.  Opener's calls
/// (the `2NT` that completes `(1NT) - (2♠)`'s clubs transfer, a super-accept)
/// and minor "raises" (`(1NT) - (2♣) - (2♦) - (3♦)`, a raise of the Stayman
/// denial) never fire.  Then `X` is masked
/// with the double veto, and every suit bid in a suit we hold five cards or
/// fewer in with the bid veto.  `Pass`, notrump bids and six-card suit bids
/// are untouched, so a distribution always survives.  Context predicates
/// only, no exact auction.
pub(crate) fn their_nt_invite_gate(logits: &mut Logits, hand: Hand, context: &Context<'_>) {
    let profile = pinned(context);
    if !profile.their_nt_invite_double_veto && !profile.their_nt_invite_bid_veto {
        return;
    }
    let auction = context.auction();
    let Some(first) = auction.iter().position(|c| matches!(c, Call::Bid(_))) else {
        return;
    };
    // Their calls sit an odd distance back from the call about to be made,
    // ours an even one.
    let theirs = !(auction.len() - first).is_multiple_of(2);
    let we_silent = auction
        .iter()
        .rev()
        .skip(1)
        .step_by(2)
        .all(|c| *c == Call::Pass);
    if !theirs || auction[first] != Call::Bid(Bid::new(1, Strain::Notrump)) || !we_silent {
        return;
    }
    // Our side has only passed, so the last bid is theirs too.
    let Some(last) = auction.iter().rposition(|c| matches!(c, Call::Bid(_))) else {
        return;
    };
    let Call::Bid(bid) = auction[last] else {
        return;
    };
    // Opener bids at `first`, `first + 4`, …; responder at `first + 2`,
    // `first + 6`, …  Only responder invites: opener's `2NT` after
    // `(1NT) - (2♠)` completes a clubs transfer, and opener's three-level
    // bids are accepts or denials, not invitations.
    let by_responder = (last - first) % 4 == 2;
    let invite = by_responder
        && match (bid.level.get(), bid.strain) {
            (2, Strain::Notrump) => true,
            // A true major raise: opener, two, six, ten… calls back, named
            // this strain.  Responder repeating its own suit is not one, and
            // a minor "raise" is a raise of opener's artificial Stayman
            // denial (`(1NT) - (2♣) - (2♦) - (3♦)`).
            (3, strain @ (Strain::Hearts | Strain::Spades)) => auction[..last]
                .iter()
                .rev()
                .skip(1)
                .step_by(4)
                .any(|c| matches!(c, Call::Bid(b) if b.strain == strain)),
            _ => false,
        };
    if !invite {
        return;
    }
    if profile.their_nt_invite_double_veto {
        logits[Call::Double] = f32::NEG_INFINITY;
    }
    if profile.their_nt_invite_bid_veto {
        for (call, logit) in logits.iter_mut() {
            if let Call::Bid(bid) = call
                && bid.strain.suit().is_some_and(|suit| hand[suit].len() <= 5)
            {
                *logit = f32::NEG_INFINITY;
            }
        }
    }
}

/// Demote `Pass` under a Law-covered raise of partner's overcall — the
/// [`advance_law_raise`][InstinctProfile::advance_law_raise] stage of the
/// learned floor
///
/// Fires only when the opponents made the first bid, every call of ours is a
/// pass, partner's calls are passes and exactly one suit bid read as five or
/// more cards, we hold four or more of that suit, a raise to at most
/// `partner's promised length + ours − 6 − slack` is legal, and `Pass` is the
/// net's top call.  Then every call that outranks the best such raise drops
/// one logit below it.  Nothing is promoted and `Pass` stays finite.
pub(crate) fn law_raise_gate(logits: &mut Logits, hand: Hand, context: &Context<'_>) {
    let Some(slack) = pinned(context).advance_law_raise else {
        return;
    };
    let auction = context.auction();
    let Some(first) = auction.iter().position(|c| matches!(c, Call::Bid(_))) else {
        return;
    };
    // Their calls sit an odd distance back from the call about to be made,
    // so the first bid is theirs when that distance is odd.  Reversed, the
    // indices run RHO, partner, LHO, us.
    if (auction.len() - first).is_multiple_of(2) {
        return;
    }
    let mut suit = None;
    for (index, call) in auction.iter().rev().enumerate() {
        match (index % 4, call) {
            (0 | 2, _) | (_, Call::Pass) => {}
            (1, Call::Bid(bid)) if suit.is_none() => match bid.strain.suit() {
                Some(named) => suit = Some(named),
                None => return,
            },
            _ => return,
        }
    }
    let Some(suit) = suit else {
        return;
    };
    let own = hand[suit].len();
    let promised = usize::from(
        context
            .inferences()
            .announced(Relative::Partner)
            .length(suit)
            .min,
    );
    if own < 4 || promised < 5 {
        return;
    }
    let law = (promised + own).saturating_sub(6 + usize::from(slack));
    let best = logits
        .iter()
        .filter(|(call, logit)| {
            logit.is_finite()
                && matches!(call, Call::Bid(bid)
                    if bid.strain.suit() == Some(suit) && usize::from(bid.level.get()) <= law)
        })
        .map(|(_, logit)| *logit)
        .fold(f32::NEG_INFINITY, f32::max);
    let pass = logits[Call::Pass];
    if !best.is_finite() || logits.iter().any(|(_, logit)| *logit > pass) {
        return;
    }
    for (_, logit) in logits.iter_mut() {
        if *logit > best {
            *logit = best - 1.0;
        }
    }
}

/// Mask our silent side's junk cue of their suit — the
/// [`silent_cue_veto`][InstinctProfile::silent_cue_veto] stage of the learned
/// floor
///
/// Fires only when both opponents have bid and every call our side has made
/// is a pass, and we hold 8 HCP or fewer.  Then every two- or three-level bid
/// in a suit either opponent has bid is masked; `Pass`, `X`, notrump and new
/// suits are untouched, so a distribution always survives.
pub(crate) fn silent_cue_gate(logits: &mut Logits, hand: Hand, context: &Context<'_>) {
    if !pinned(context).silent_cue_veto || raw_hcp(hand) > 8 {
        return;
    }
    let auction = context.auction();
    // Our calls sit an even distance back from the call about to be made,
    // RHO's at 1 mod 4 and LHO's at 3 mod 4.
    let mut calls = auction.iter().rev().enumerate();
    let mut theirs = 0_u8;
    let (mut rho, mut lho) = (false, false);
    for (distance, call) in &mut calls {
        let distance = distance + 1;
        if distance.is_multiple_of(2) {
            if *call != Call::Pass {
                return;
            }
        } else if let Call::Bid(bid) = call {
            if distance % 4 == 1 {
                rho = true;
            } else {
                lho = true;
            }
            if let Some(suit) = bid.strain.suit() {
                theirs |= 1 << suit as u8;
            }
        }
    }
    if !(rho && lho) {
        return;
    }
    for (call, logit) in logits.iter_mut() {
        if let Call::Bid(bid) = call
            && matches!(bid.level.get(), 2 | 3)
            && bid
                .strain
                .suit()
                .is_some_and(|suit| theirs & 1 << suit as u8 != 0)
        {
            *logit = f32::NEG_INFINITY;
        }
    }
}

/// The comparison made by a accountant trick gate
///
/// Keep strict and inclusive thresholds distinct: several established rules
/// intentionally disagree at exactly 0.5, and cache plumbing must not move
/// that boundary.
#[derive(Clone, Copy)]
enum AccountantThreshold {
    Strict(f32),
    Inclusive(f32),
    BreakEven,
}

/// Evaluate one named accountant boundary from the decision-scoped forward pass
fn accountant_accepts(
    hand: Hand,
    context: &Context<'_>,
    strain: Strain,
    tricks: u8,
    threshold: AccountantThreshold,
) -> bool {
    let probability =
        context
            .trick_estimates(hand)
            .p_at_least(strain, our_declarer(context, strain), tricks);
    match threshold {
        AccountantThreshold::Strict(value) => probability > value,
        AccountantThreshold::Inclusive(value) => probability >= value,
        AccountantThreshold::BreakEven => {
            probability
                >= break_even(
                    tricks,
                    strain,
                    context.vul().contains(RelativeVulnerability::WE),
                )
        }
    }
}

/// A classification-time accountant constraint with one explicit boundary
///
/// The knob test remains ahead of the evaluator so disabled arms retain their
/// historical short-circuit behavior even though surrounding `And`/`Or`
/// constraints are eager.
fn accountant_trick_gate(
    knob: fn(&DecisionProfile) -> bool,
    want: bool,
    strain: Strain,
    tricks: u8,
    threshold: AccountantThreshold,
) -> Cons<impl Constraint + Clone> {
    pred(move |hand: Hand, context: &Context<'_>| {
        knob(&context.decision_profile())
            && want == accountant_accepts(hand, context, strain, tricks, threshold)
    })
}

/// With [`accountant_floor`][InstinctProfile::accountant_floor] on, the net likes
/// `tricks` of ours in `strain` at
/// better than even money
///
/// Unlike [`points_or_net`] this converts no authored arithmetic — it is a gate
/// that exists *only* knob-on, for a decision the point sums never priced.
fn net_makes(strain: Strain, tricks: u8) -> Cons<impl Constraint + Clone> {
    accountant_trick_gate(
        accountant_pinned,
        true,
        strain,
        tricks,
        AccountantThreshold::Strict(0.5),
    )
}

/// A **game** milestone's authored point arithmetic, which the evaluator net may
/// *accelerate* — reach below, no further than `collar`
///
/// Three states, and the first two are the shipped ones:
///
/// - Both knobs off: exactly `authored`.  The net arm is `-∞` and falls out of
///   the [`Or`][super::constraint] max without touching the net (its predicate
///   short-circuits on the thread-local); the masking arms contribute `0.0`.
/// - [`accountant_floor`][InstinctProfile::accountant_floor] on,
///   [`net_collar`][InstinctProfile::net_collar] off: exactly the net.  The
///   authored arm is masked to `-∞` and the gate is
///   `P(≥ tricks by our declarer in strain) ≥ break_even` — an unbounded reach
///   *and* an unbounded veto over hands the point sums accept.
/// - Both on: `authored | (collar & net)`.  The arithmetic decides on its own
///   above the threshold, the net gets a vote only inside the collar, and it can
///   no longer veto a hand the arithmetic accepts.
///
/// Games break even at or *below* even money in IMPs ([`break_even`]), which is
/// why the collared licence here is to add rather than to decline; the slam
/// milestones take the mirror shape, [`points_and_net`].
// The decision-scoped Context memoizes the evaluator, so every eager rule in
// this ladder observes the same one forward pass.
fn points_or_net(
    authored: Cons<impl Constraint + Clone>,
    collar: Cons<impl Constraint + Clone>,
    strain: Strain,
    tricks: u8,
) -> Cons<impl Constraint + Clone> {
    debug_assert!(tricks <= 11, "a game milestone, per break_even's own key");
    // ponytail: the `!net_collar()` legs are the legacy mask, byte-identical to
    // the shipped wiring; they die with the knob flip whichever way it lands.
    (authored & (net_collar() | !accountant_floor()))
        | ((!net_collar() | collar) & net_break_even_gate(accountant_pinned, true, strain, tricks))
}

/// A **slam** milestone's authored point arithmetic, which the evaluator net may
/// only *veto* — decline, never reach below
///
/// The mirror of [`points_or_net`]: slams break even at or *above* even money, so
/// the cheap direction is to decline rather than to add.  Knob states, as there:
/// both off is exactly `authored`;
/// [`accountant_floor`][InstinctProfile::accountant_floor] alone is exactly the net
/// (the legacy mask); both on is `authored & net`, which needs no collar because
/// it only ever shrinks the accepted set — and therefore keeps `authored`'s own
/// reading, loose in the safe direction.
fn points_and_net(
    authored: Cons<impl Constraint + Clone>,
    strain: Strain,
    tricks: u8,
) -> Cons<impl Constraint + Clone> {
    debug_assert!(tricks >= 12, "a slam milestone, per break_even's own key");
    // ponytail: as in `points_or_net`, the first two arms are the legacy mask.
    (!net_collar() & !accountant_floor() & authored.clone())
        | (!net_collar() & net_break_even_gate(accountant_pinned, true, strain, tricks))
        | (net_collar()
            & authored
            & (!accountant_floor() | net_break_even_gate(accountant_pinned, true, strain, tricks)))
}

/// The evaluator net's verdict on `tricks` of ours in `strain`, as a
/// classification-time constraint arm for a converted seam: finite only when
/// `knob()` is on **and** the break-even comparison equals `want`
///
/// The generalisation of [`points_or_net`]'s net arm over which knob gates it
/// and over the verdict's sign — the invite side of a converted force/invite
/// seam needs the *declined* half (`want == false`) so the pair stays a
/// partition.  The knob check short-circuits ahead of the forward pass (And/Or
/// constraints do not short-circuit), so knob-off never touches the net.
pub(crate) fn net_break_even_gate(
    knob: fn(&DecisionProfile) -> bool,
    want: bool,
    strain: Strain,
    tricks: u8,
) -> Cons<impl Constraint + Clone> {
    accountant_trick_gate(knob, want, strain, tricks, AccountantThreshold::BreakEven)
}

/// Partner opened a strong notrump of `level` (we are the responder)
fn partner_strong_notrump(level: u8) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| our_strong_notrump(context, level, true))
}

/// The points a *direct* three-level suit bid over our strong notrump promises
///
/// The forcing arm of the Lebensohl table gates on `points(10..)`, and the same
/// ten is the disturbed game-force floor in the milestone rules (the nine-count
/// seam beside it is guarded by `undisturbed()`).  A partner whose reading caps
/// them below this bid a limited hand, not a force.
const DIRECT_THREE_LEVEL_POINTS: u8 = 10;

/// We opened a strong notrump and partner forced past invitation with a
/// three-level suit bid — so passing below game is wrong, whatever our hand
///
/// The shape test alone cannot tell a game force from a Lebensohl **sign-off**,
/// the one three-level suit call that promises at most nine: the flag makes
/// [`forced`] take the deterministic rail (the net never runs) *and*
/// pre-satisfies the game milestone's `Or`, so `combined_hcp` never evaluates
/// and a twelve-count opener bids `3NT` opposite a hand that denied the values.
/// With [`forcing_ceiling_read`][InstinctProfile::forcing_ceiling_read] on the
/// force additionally requires partner's projected ceiling to leave game in
/// reach ([`DIRECT_THREE_LEVEL_POINTS`]).
///
/// Dropping the force cannot *bar* game: the milestone's sibling arm then
/// prices the actual hands through `combined_hcp(25)`.
fn opener_forced_past_invitation(context: &Context<'_>) -> bool {
    (our_strong_notrump(context, 1, false) || our_strong_notrump(context, 2, false))
        && partner_last_call(context.auction())
            .is_some_and(|bid| bid.level.get() == 3 && bid.strain != Strain::Notrump)
        && (!pinned(context).forcing_ceiling_read
            || context.inferences().partner().strength.points.max >= DIRECT_THREE_LEVEL_POINTS)
}

/// Our side opened a strong 2♣ and responder answered past the double negative
///
/// The artificial `2♣` promises 22+ and is forcing — but for one round only.
/// Responder's *answer* settles the game force: the 0–3 HCP double negative
/// (`2♥`) keeps open the option to stop short, while every other response — the
/// waiting `2♦` or a natural positive — commits *both* partners to at least
/// game.  So the force is read off responder's call, not off the 2♣ opening.
/// Under [`strong_two_waiting`][crate::bidding::context::DecisionProfile::strong_two_waiting]
/// the `2♦` waiting bid is the one that keeps stopping open — for responder,
/// who may hold a bust; opener stays forced — and `2♥` is a positive.
/// (Interference, where responder's seat holds a pass or double rather than a
/// response, is out of scope and reads as not forced.)
fn forcing_two_clubs_response(context: &Context<'_>) -> bool {
    let auction = context.auction();
    let Some((index, bid)) = opening_bid(auction) else {
        return false;
    };
    // The player to act must be on the opening side — opener or responder.
    if index % 2 != auction.len() % 2 {
        return false;
    }
    if bid != Bid::new(2, Strain::Clubs) {
        return false;
    }
    // Responder sits two seats past the opening; the force is on once that
    // answer is in and is any bid other than the double-negative 2♥ — or,
    // under `strong_two_waiting`, other than the 2♦ catch-all.
    // Opener, who knows the side holds 22+, stays forced after the 2♦ wait.
    let bust = if context.decision_profile().strong_two_waiting {
        if (auction.len() - index).is_multiple_of(4) {
            return matches!(auction.get(index + 2), Some(&Call::Bid(_)));
        }
        Bid::new(2, Strain::Diamonds)
    } else {
        Bid::new(2, Strain::Hearts)
    };
    matches!(
        auction.get(index + 2),
        Some(&Call::Bid(response)) if response != bust
    )
}

/// We are sitting for a penalty: the live contract is the opponents' bid
/// doubled (or redoubled) by our side
///
/// Since a side may only double the other, a doubled contract whose last bid is
/// theirs was doubled by us — passing it out is the intended penalty action.
fn penalizing(context: &Context<'_>) -> bool {
    let auction = context.auction();
    context.penalty() != Penalty::Undoubled
        && auction
            .iter()
            .rposition(|call| matches!(call, Call::Bid(_)))
            .is_some_and(|index| (auction.len() - index) % 2 == 1)
}

/// Instinct's reading of an auction: the system intent the laws-only [`Context`]
/// deliberately omits, reconstructed from the immutable auction on demand
///
/// Each flag is recovered by a short walk of the auction and memoized by a
/// classification-scoped [`Context`]. Every flag here is a function of the
/// auction alone — the calls, and what those calls *promised* under the
/// inference reading — so hand-conditioned forces (a strong-notrump responder
/// who holds game values) stay as ordinary [`Constraint`]s rather than living
/// here. Reading the auction's promises is what
/// [`forcing_ceiling_read`][InstinctProfile::forcing_ceiling_read] adds; it
/// keeps the flags independent of *our* hand, which is what the memoization
/// needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Interpretation {
    /// Our side is committed to at least game by a prior call: a strong 2♣
    /// whose response cleared the double negative, or an opener forced past
    /// invitation opposite our strong notrump.
    forced_to_game: bool,
    /// We are sitting for our own penalty double, so passing below game is the
    /// intended action rather than a missed game.
    penalizing: bool,
}

impl Interpretation {
    /// Read the auction's intent from its [`Context`]
    pub(crate) fn read(context: &Context<'_>) -> Self {
        Self {
            forced_to_game: forcing_two_clubs_response(context)
                || opener_forced_past_invitation(context)
                || two_over_one_game_force(context),
            penalizing: penalizing(context),
        }
    }
}

/// Partner answered our one-of-a-suit opening with a game-forcing two-over-one
///
/// Exactly the auctions the 2/1 game-force book registers
/// its tables over: `1♥`/`1♠` and a cheaper two-level suit, or `1♦ - 2♣`.  Both
/// partners hold the force, so the flag is read from either seat.
///
/// Uncontested only — over interference a two-level new suit is a free bid, not
/// a game force — which also matches the `Undisturbed` guard the deleted game
/// backstop carried.  Without this the floor has no idea it is forced and
/// happily passes partner's 2/1 in a partscore
/// ([`DecisionProfile::two_over_one_force`]).
fn two_over_one_game_force(context: &Context<'_>) -> bool {
    let auction = context.auction();
    if !context.decision_profile().two_over_one_force || !context.undisturbed() {
        return false;
    }
    let Some((index, opening)) = opening_bid(auction) else {
        return false;
    };
    // The player to act must be on the opening side — opener or responder.
    if index % 2 != auction.len() % 2 || opening.level.get() != 1 {
        return false;
    }
    let Some(&Call::Bid(response)) = auction.get(index + 2) else {
        return false;
    };
    response.level.get() == 2
        && match opening.strain {
            // A 2/1 sits *below* the opening; higher is a jump shift.
            Strain::Hearts | Strain::Spades => response.strain < opening.strain,
            Strain::Diamonds => response.strain == Strain::Clubs,
            _ => false,
        }
}

/// A prior call has committed our side to game (see [`Interpretation`])
fn auction_forces_game() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| context.interpretation().forced_to_game)
}

/// We are not sitting for a penalty double of our own (see [`Interpretation`])
///
/// A game force forbids passing below game — *unless* we are penalizing the
/// opponents, where passing their doubled contract out is the whole point.
/// There the forced-to-game rules step aside and let the natural defense —
/// including the [advance][advancing_a_double] of partner's penalty double —
/// govern.
fn not_penalizing() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| !context.interpretation().penalizing)
}

/// The opponents have made nothing but passes (see [`Context::undisturbed`])
fn undisturbed() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| context.undisturbed())
}

/// Our side has latched into a penalty stance: we made the natural penalty double
/// of their 1NT earlier this auction and have bid no contract since
///
/// Hand-independent — it follows from the calls alone.  Same-side only (the
/// opponents' penalty doubles do not latch us).  Once we penalty-double their 1NT
/// the penalty stance holds for the rest of the auction — "once penalty, always
/// penalty" — even after our side bids a suit of its own.  Gated on
/// [`penalty_latch`][field@crate::bidding::inference::ReadingProfile::penalty_latch].
fn penalty_latched(context: &Context<'_>) -> bool {
    if !context.reading_profile().penalty_latch {
        return false;
    }
    let auction = context.auction();
    // The pinned profile, not the default: a partnership playing DONT, Meckwell or
    // Woolsey has no natural 15+ double of their 1NT to latch on.
    let Some(double_index) =
        super::inference::penalty_x_reading_with_profile(auction, context.reading_profile())
    else {
        return false;
    };
    // The doubler shares the player-to-act's parity (our side).
    double_index % 2 == auction.len() % 2
}

/// [`penalty_latched`] as a hand-ignoring [`Constraint`] for the ladder
///
/// The generalized PDI trigger set deliberately does **not** widen this.  The
/// shipped floor is distilled from BBA, which already plays expert post-trigger
/// methods, so gating its action on the latch was a *second* inversion — the
/// P2 A/B's measured loss.  `pdi_latch` is a reading knob; `docs/pdi.md`.
fn penalty_latched_c() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| penalty_latched(context))
}

/// The doubler may make a constructive overcall: we are not in the penalty
/// stance ([`penalty_latched`])
///
/// Gates the overcall-shaped rules that fire off [`we_have_not_bid`]: a double
/// is not a bid, so without this a 15+ balanced doubler of their `1NT`
/// "competes" to `2NT`/`3NT`/a major opposite a likely-broke partner.  It stops
/// only the *bids*; the latch's double-handling is separate.  Measured against
/// BBA on the isolated 1NT-defense match (8000 we-defend boards per seed): the
/// penalty-`X` bucket went −2.312 → −1.013 IMPs per X-board vulnerable (paired
/// +0.058 IMPs/board, 95% CI [+0.030, +0.085]).  The `penalty_no_pull` knob
/// that once switched it off is gone: under the shipped net floor it moved 0 of
/// 2,457,600 boards vs BBA (issue #7, 2026-10-15).
fn may_pull_penalty() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| !penalty_latched(context))
}

/// The penalty latch is *not* in force (the takeout-double default applies)
fn not_penalty_latched() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| !penalty_latched(context))
}

/// The latched double is the cooperative *optional* style (see [`LatchStyle`])
fn latch_optional_c() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| pinned(context).latch_style == LatchStyle::Optional)
}

/// The latched double is the pure *penalty* style (the default; see [`LatchStyle`])
fn latch_penalty_c() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| pinned(context).latch_style == LatchStyle::Penalty)
}

/// Their redoubled penalty double is back to a weak advancer (`(1NT) X (XX)`) and
/// the runout is enabled — the defensive mirror of [`responder_one_nt_runout_now`]
///
/// Keyed off
/// [`penalty_x_reading_with_profile`][super::inference::penalty_x_reading_with_profile]:
/// our side penalty-doubled their 1NT, their next call was the redouble, and it is
/// now the doubler's partner (the advancer) to act for the first time.
fn advancer_xx_runout_now(context: &Context<'_>) -> bool {
    if !pinned(context).advancer_xx_runout {
        return false;
    }
    let auction = context.auction();
    let Some(x_index) =
        super::inference::penalty_x_reading_with_profile(auction, context.reading_profile())
    else {
        return false;
    };
    auction.len() == x_index + 2
        && auction.last() == Some(&Call::Redouble)
        && x_index % 2 == auction.len() % 2
}

/// [`advancer_xx_runout_now`] as a hand-ignoring [`Constraint`] for the ladder
fn advancer_xx_runout() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| advancer_xx_runout_now(context))
}

/// Their redoubled penalty double has run back to the doubler (`(1NT) X (XX) - -`)
///
/// Keyed off
/// [`penalty_x_reading_with_profile`][super::inference::penalty_x_reading_with_profile]
/// like [`advancer_xx_runout_now`], but two calls later: the business redouble,
/// then the advancer's and opener's passes, leaving the doubler to act for the
/// first time since the double. The runout flag still gates the rule at
/// construction; this predicate reads the pinned defense profile at classification.
fn doubler_xx_runout_now(context: &Context<'_>) -> bool {
    let auction = context.auction();
    let Some(x_index) =
        super::inference::penalty_x_reading_with_profile(auction, context.reading_profile())
    else {
        return false;
    };
    auction.len() == x_index + 4
        && auction[x_index + 1] == Call::Redouble
        && auction[x_index + 2] == Call::Pass
        && auction[x_index + 3] == Call::Pass
}

/// [`doubler_xx_runout_now`] as a hand-ignoring [`Constraint`] for the ladder
fn doubler_xx_runout() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| doubler_xx_runout_now(context))
}

/// The major we opened and the minor rebid they doubled, when the auction is
/// `P* 1M - 1NT - 2m (X)` plus exactly `extra` calls
///
/// Their double is for penalty: the doubler passed over `1M` and sits behind
/// opener's minor, which may be three cards long.  At the BBA anchor
/// `bc64fc7a` the doubler held five or six of the minor on 118 of 131 boards.
fn doubled_minor_rebid(auction: &[Call], extra: usize) -> Option<(Suit, Suit)> {
    let (open, opening) = opening_bid(auction)?;
    if auction.len() != open + 6 + extra || opening.level.get() != 1 {
        return None;
    }
    let major = opening
        .strain
        .suit()
        .filter(|suit| matches!(suit, Suit::Hearts | Suit::Spades))?;
    let Call::Bid(rebid) = auction[open + 4] else {
        return None;
    };
    let minor = rebid
        .strain
        .suit()
        .filter(|suit| matches!(suit, Suit::Clubs | Suit::Diamonds))?;
    (rebid.level.get() == 2
        && auction[open + 1] == Call::Pass
        && auction[open + 2] == Call::Bid(Bid::new(1, Strain::Notrump))
        && auction[open + 3] == Call::Pass
        && auction[open + 5] == Call::Double)
        .then_some((major, minor))
}

/// Responder's turn over `1M - 1NT - 2m (X)` for this major and minor
/// ([`doubled_minor_rebid`])
fn doubled_rebid_runout(major: Suit, minor: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| {
        doubled_minor_rebid(context.auction(), 0) == Some((major, minor))
    })
}

/// Opener's turn after responder bid over `1M - 1NT - 2m (X)`: the major and
/// responder's bid ([`doubled_minor_rebid`])
fn opener_after_doubled_rebid_runout_now(context: &Context<'_>) -> Option<(Suit, Bid)> {
    let auction = context.auction();
    let (major, _) = doubled_minor_rebid(auction, 2)?;
    match auction[auction.len() - 2] {
        Call::Bid(bid) => Some((major, bid)),
        _ => None,
    }
}

/// [`opener_after_doubled_rebid_runout_now`] as a hand-ignoring [`Constraint`]
fn opener_after_doubled_rebid_runout() -> Cons<impl Constraint + Clone> {
    pred(|_: Hand, context: &Context<'_>| opener_after_doubled_rebid_runout_now(context).is_some())
}

/// Responder jumped to `3M` over `1M - 1NT - 2m (X)`: the three-card limit
/// raise, which opener may accept
fn opener_after_doubled_rebid_limit(major: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| {
        opener_after_doubled_rebid_runout_now(context)
            == Some((major, Bid::new(3, Strain::from(major))))
    })
}

/// We opened the strong notrump of `nt_level` and partner just transferred with
/// the call `from` — the cue to complete the transfer
fn partner_transferred_now(context: &Context<'_>, from: Bid, nt_level: u8) -> bool {
    our_strong_notrump(context, nt_level, false)
        && partner_last_call(context.auction()) == Some(from)
}

/// [`partner_transferred_now`] as a hand-ignoring [`Constraint`] for the ladder
fn partner_transferred(from: Bid, nt_level: u8) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| partner_transferred_now(context, from, nt_level))
}

/// The transfers instinct completes opposite our own strong notrump, each
/// `(nt_level, partner's artificial call, completion)`
///
/// Standard Jacoby (2♦/2♥ over 1NT, 3♦/3♥ over 2NT) and South African Texas
/// (4♣/4♦).  Shared by the ladder's completion rules and the [`forced`] rail
/// predicate so the two never disagree on which transfers are in force.
const TRANSFERS: [(u8, Bid, Bid); 6] = [
    (
        1,
        Bid::new(2, Strain::Diamonds),
        Bid::new(2, Strain::Hearts),
    ),
    (1, Bid::new(2, Strain::Hearts), Bid::new(2, Strain::Spades)),
    (1, Bid::new(4, Strain::Clubs), Bid::new(4, Strain::Hearts)),
    (
        1,
        Bid::new(4, Strain::Diamonds),
        Bid::new(4, Strain::Spades),
    ),
    (
        2,
        Bid::new(3, Strain::Diamonds),
        Bid::new(3, Strain::Hearts),
    ),
    (2, Bid::new(3, Strain::Hearts), Bid::new(3, Strain::Spades)),
];

/// An auction-determined forced situation: partner's live takeout double, a
/// prior call committing our side to game, partner's just-made transfer over
/// our strong notrump, a live keycard conversation
/// (`keycard_conversation_now`), or — behind
/// [`xx_runout_rails`][field@InstinctProfile::xx_runout_rails], default off —
/// a runout node after their business redouble of our penalty double of their
/// `1NT` (`xx_runout_rail_now`), or — behind
/// [`one_nt_runout_rails`][field@InstinctProfile::one_nt_runout_rails],
/// default off — a runout node after their double of our `1NT`
/// (`one_nt_runout_rail_now`)
///
/// Hand-independent — it follows from the calls alone.  The neural safety shell
/// consults it to decide when to delegate to the deterministic [`instinct()`]
/// ladder instead of trusting the learned net: the net handles the judgement
/// middle, but never these forced rails.  Hand-conditioned forces (a
/// strong-notrump responder who holds game values) are deliberately excluded —
/// they are judgement the net is trusted with, measured on the harness.
///
/// Public because it is half of the *net-served* predicate: an unauthored
/// contested decision is answered by the ladder rail, not the net, exactly when
/// this returns `true`.  A census that means to price the net's own population
/// has to see the same rail the shell does
/// (`examples/probe-rollout-label.rs`, `--population net-served`).
///
/// ```
/// use contract_bridge::auction::{Call, RelativeVulnerability};
/// use contract_bridge::{Bid, Strain};
/// use pons::american;
/// use pons::bidding::agreements::Agreements;
/// use pons::bidding::instinct::forced;
///
/// let policy = american(&Agreements::default()).bind();
/// let forced_at = |auction: &[Call]| {
///     forced(&policy.prefixed_context(RelativeVulnerability::NONE, auction))
/// };
///
/// let notrump = Call::Bid(Bid::new(1, Strain::Notrump));
/// let transfer = Call::Bid(Bid::new(2, Strain::Hearts));
/// assert!(!forced_at(&[]));
/// // `1NT - 2♥ -`: opener owes the completion, so the shell hands this
/// // decision to the ladder rail rather than to the net.
/// assert!(forced_at(&[notrump, Call::Pass, transfer, Call::Pass]));
/// ```
#[must_use]
pub fn forced(context: &Context<'_>) -> bool {
    advancing_a_double_now(context)
        || context.interpretation().forced_to_game
        || TRANSFERS
            .iter()
            .any(|&(nt_level, from, _)| partner_transferred_now(context, from, nt_level))
        || keycard_conversation_now(context)
        || xx_runout_rail_now(context)
        || one_nt_runout_rail_now(context)
}

/// The doubled-`1NT` runout nodes, railed to the ladder
/// ([`one_nt_runout_rails`][field@InstinctProfile::one_nt_runout_rails],
/// default off)
///
/// Auction-determined like the other [`forced`] arms, and on only while the
/// ladder carries the runout ([`one_nt_runout`][field@InstinctProfile::one_nt_runout]):
///
/// - responder's first turn, `1NT (X) ?`;
/// - opener's next turn over responder's suit escape or `2NT`, whatever RHO
///   did (later turns stay the net's);
/// - with [`one_nt_runout_universal`][field@InstinctProfile::one_nt_runout_universal],
///   opener's balancing turn `1NT (X) - - ?`, responder's answer to the SOS
///   redouble, and opener's turn over that answer.
fn one_nt_runout_rail_now(context: &Context<'_>) -> bool {
    let profile = pinned(context);
    if !profile.one_nt_runout_rails || !profile.one_nt_runout {
        return false;
    }
    let opener_next_turn = || {
        our_one_nt_runout_seat(context, false)
            .is_some_and(|anchor| context.auction().len() == anchor + 4)
            && (opener_after_one_nt_runout_now(context) || opener_after_one_nt_minors_now(context))
    };
    responder_one_nt_runout_now(context)
        || opener_next_turn()
        || (profile.one_nt_runout_universal
            && (opener_balancing_runout_now(context)
                || responder_after_opener_sos_now(context)
                || opener_after_responder_sos_now(context)))
}

/// The redoubled-penalty-double runout nodes, railed to the ladder
/// ([`xx_runout_rails`][field@InstinctProfile::xx_runout_rails], default off)
///
/// Auction-determined like the other [`forced`] arms.  Each arm is on only
/// while the ladder actually carries its runout, so a runout turned off never
/// leaves the rail handing its node to a ladder that would only sit:
///
/// - the advancer at `(1NT) X (XX)` — [`advancer_xx_runout_now`] already reads
///   the pinned `advancer_xx_runout`, the same classify-time gate the ladder
///   rule reads;
/// - the doubler at `(1NT) X (XX) - -` — the ladder rule is gated at
///   *construction* by
///   [`InstinctKnobs::doubler_xx_runout`][super::agreements::InstinctKnobs::doubler_xx_runout],
///   which is not part of the pinned [`DecisionProfile`], so the arm reads it
///   off the partnership serving the decision: the same [`Agreements`] that
///   built the ladder the shell delegates to.  A bare context (no partnership)
///   reads the shipped default, as the ladder built from
///   [`Agreements::default`] would.
fn xx_runout_rail_now(context: &Context<'_>) -> bool {
    if !pinned(context).xx_runout_rails {
        return false;
    }
    advancer_xx_runout_now(context)
        || (doubler_xx_runout_now(context)
            && context.own_system().map_or_else(
                || super::agreements::InstinctKnobs::default().doubler_xx_runout,
                |partnership| partnership.agreements().instinct.doubler_xx_runout,
            ))
}

/// A live keycard conversation, judged from the auction alone: partner's
/// ask awaits our answer, partner's 1430 answer awaits our placement, or
/// partner has placed the contract over our answer.  Auction-determined like
/// the other [`forced`] arms — the neural shell delegates these to the
/// deterministic ladder, because a keycard window is a convention in motion,
/// not judgement: the reading-drift A/B's worst boards were the net
/// freewheeling inside one (a 4NT passed out, a 5♦ answer played, a doubled
/// 5♣ answer redoubled and left in).  Over-matching is NOT safe: every
/// shape requires the recognizable-ask gate, because a hijacked window with
/// no decodable trump has no continuation rung and strands the auction in
/// the 1430 answer — the round-2 A/B's worst boards were making minor slams
/// passed out in 5♥.  Shares [`opponents_quiet_since`] with the machinery's
/// own gates so the two never disagree.
pub(crate) fn keycard_conversation_now(context: &Context<'_>) -> bool {
    if !context.reading_profile().floor_rkcb {
        return false;
    }
    let auction = context.auction();
    let n = auction.len();
    // The ask `k` calls back, and whether a call sits on one of its 1430 rungs.
    // Over a plain 4NT ask the rungs are exactly the four five-level suits this
    // rail has always matched, so kickback-off behaviour is unchanged.
    let ask_at = |k: usize| {
        n.checked_sub(k).and_then(|index| {
            keycard_ask_bid(auction, index, relocation(context.reading_profile()))
        })
    };
    let rung =
        |ask: Bid, call: Call| matches!(call, Call::Bid(bid) if answer_step(ask, bid).is_some());
    // The window is only ours to police when the ask itself is recognizable:
    // not an opening, not over the asker's own side's notrump bid
    // (quantitative), and trump-decodable — [`face_trump`] reads one off the
    // auction alone (the known fit, or the side's last bid a natural suit),
    // or a five-card major is genuinely shown (the readings branch that sees
    // through transfers where the face mislabels).  Every shape needs this,
    // not just `asked`: an unrecognizable 4NT (quantitative, or a minor-slam
    // probe) is judgement all the way down — hijacking its five-level answer
    // leaves the ladder with no continuation rung, and the round-2 A/B's
    // worst boards were making minor slams passed out in 5♥.
    let recognizable = |ask: usize| {
        opening_bid(auction).is_some_and(|(index, _)| index != ask)
            && !(ask >= 2
                && matches!(auction[ask - 2], Call::Bid(bid) if bid.strain == Strain::Notrump))
            && (face_trump(auction, ask).is_some() || {
                let inferences = context.inferences();
                [Suit::Hearts, Suit::Spades].into_iter().any(|major| {
                    inferences
                        .me()
                        .length(major)
                        .min
                        .max(inferences.partner().length(major).min)
                        >= 5
                })
            })
    };
    // Partner just asked: answer.
    let asked = ask_at(2).is_some() && opponents_quiet_since(auction, n - 2) && recognizable(n - 2);
    // Their bid directly over partner's ask: the DOPI/DEPO window (their
    // double keeps `asked` itself alive — the ROPI rungs answer it).
    let asked_over_bid =
        ask_at(2).is_some() && matches!(auction[n - 1], Call::Bid(_)) && recognizable(n - 2);
    // We asked and partner answered on a 1430 rung: place the contract.
    let answered = ask_at(4).is_some_and(|ask| {
        rung(ask, auction[n - 2]) && opponents_quiet_since(auction, n - 4) && recognizable(n - 4)
    });
    // We asked over their double and partner answered in ROPI's non-bid
    // messages (the step-1 bid already matches `answered`): place.
    let ropi_answered = ask_at(4).is_some_and(|_| {
        auction[n - 3] == Call::Double
            && matches!(auction[n - 2], Call::Redouble | Call::Pass)
            && opponents_quiet_since(auction, n - 4)
            && recognizable(n - 4)
    });
    // We asked over their bid and partner answered in DOPI/DEPO: place.
    // Their bid over the answer stands the machinery down; the third round
    // after a non-bid answer is left to judgement — filed.  The DOPI step is
    // measured from *their* bid, not from the ask, so it needs its own arm
    // once a relocated ask lets their interference sit at the four level.
    let dopi_answered = ask_at(4).is_some_and(|ask| {
        let dopi_step_answer = matches!(auction[n - 2], Call::Bid(bid)
            if matches!(auction[n - 3], Call::Bid(their) if bid_successor(their) == Some(bid)));
        matches!(auction[n - 3], Call::Bid(_))
            && (matches!(auction[n - 2], Call::Double | Call::Pass)
                || rung(ask, auction[n - 2])
                || dopi_step_answer)
            && !matches!(auction[n - 1], Call::Bid(_))
            && recognizable(n - 4)
    });
    // We answered and partner placed: respect (or correct) the placement.
    let placed = ask_at(6).is_some_and(|ask| {
        rung(ask, auction[n - 4])
            && matches!(auction[n - 2], Call::Bid(_))
            && opponents_quiet_since(auction, n - 6)
            && recognizable(n - 6)
    });
    // The relay's own rounds: partner's queen or king ask
    // awaiting our reply, and our own ask awaiting partner's placement.  The
    // rail has to reach them for the same reason it reaches the 1430 rungs — a
    // relay is a convention in motion, and the net freewheeling inside one
    // passes the ask out or plays the artificial reply.  Every arm is
    // `relay_window_face`, so it is inert off a live relay.
    let relaying = [4usize, 6, 8, 10, 12]
        .into_iter()
        .any(|back| relay_window_face(context, back));
    asked || asked_over_bid || answered || ropi_answered || dopi_answered || placed || relaying
}

/// The opponents opened a one-level suit `X`, and our side answered with a
/// *simple* (non-jump) suit overcall `Y` — the setting for Rubens advances
///
/// Returns `(X, Y, overcall index, overcall level)`.  Only a one-level opening
/// and a non-jump overcall qualify: a jump overcall is preemptive (advance it
/// naturally, like over a preempt), and a preemptive opening leaves no room.  A
/// cue-bid (`Y == X`) is not a natural overcall.  Shared with [`Inferences`] so
/// the bidding and the reading agree on which calls are Rubens transfers.
///
/// [`Inferences`]: super::inference::Inferences
pub(crate) fn overcall_shape(auction: &[Call]) -> Option<(Suit, Suit, usize, u8)> {
    let (open_index, opening) = opening_bid(auction)?;
    let x = opening.strain.suit()?;
    if opening.level.get() != 1 {
        return None;
    }
    let opening_side = open_index % 2;
    let overcall_index =
        (open_index + 1..auction.len()).find(|&i| matches!(auction[i], Call::Bid(_)))?;
    // The first bid after the opening must be the *other* side's — an overcall,
    // not the opening side bidding on.
    if overcall_index % 2 == opening_side {
        return None;
    }
    // ... and the side's FIRST action: a double before the bid makes this an
    // advance-of-double structure, not an overcall advance — the doubler's
    // later cue of the opening is a strong raise, never a Rubens transfer
    // (A/B'd: transfer-detecting these tails died in unauthored passouts).
    if auction[open_index + 1..overcall_index].contains(&Call::Double) {
        return None;
    }
    let Call::Bid(overcall) = auction[overcall_index] else {
        return None;
    };
    let y = overcall.strain.suit()?;
    if y == x {
        return None;
    }
    // A simple overcall sits at the cheapest level: one when above the opening,
    // two when below it.  Anything higher is a (preemptive) jump.
    let simple = if (y as u8) > (x as u8) { 1 } else { 2 };
    (overcall.level.get() == simple).then_some((x, y, overcall_index, simple))
}

/// We are advancing partner's simple overcall, RHO having passed: the auction is
/// `(1X) Y -` to us
///
/// Returns `(X = the cue suit, Y = partner's overcall, overcall level)`.
fn advance_of_overcall(context: &Context<'_>) -> Option<(Suit, Suit, u8)> {
    let auction = context.auction();
    let (x, y, overcall_index, level) = overcall_shape(auction)?;
    (overcall_index + 2 == auction.len() && auction[auction.len() - 1] == Call::Pass)
        .then_some((x, y, level))
}

/// `2 source` is a Rubens transfer over partner's one-level overcall: the band
/// `X ≤ source < Y`, transferring to the next suit up
///
/// `into_partner` selects the transfer that lands in partner's suit `Y` (a
/// limit-plus raise) over a new-suit transfer (advancer's own five-card suit).
fn rubens_transfer(source: Suit, into_partner: bool) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| {
        context.reading_profile().rubens_advances
            && advance_of_overcall(context).is_some_and(|(x, y, level)| {
                level == 1
                    && (x as u8) <= (source as u8)
                    && (source as u8) < (y as u8)
                    && (source as u8 + 1 == y as u8) == into_partner
            })
    })
}

/// `2 cue` is the Rubens cue-raise over partner's simple *two-level* overcall —
/// a limit-plus raise, the cue being the opponents' suit `X`
fn rubens_cue_raise(cue: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| {
        context.reading_profile().rubens_advances
            && advance_of_overcall(context)
                .is_some_and(|(x, _, level)| level == 2 && x as u8 == cue as u8)
    })
}

/// Partner answered our simple one-level overcall with a Rubens transfer, RHO
/// passing — the cue to complete it
///
/// Returns the suit to complete into: the suit just above partner's transfer.
/// Mechanical (hand-independent), like completing a transfer over our own
/// notrump — see [`TRANSFERS`].
fn rubens_completion(context: &Context<'_>) -> Option<Suit> {
    if !context.reading_profile().rubens_advances {
        return None;
    }
    let auction = context.auction();
    let len = auction.len();
    let (x, y, overcall_index, level) = overcall_shape(auction)?;
    // Only a one-level overcall carries the transfer ladder; the sequence is
    // `overcall - transfer { - | (X) }`, then us.
    // Completing through the double matters: without it the relay dies and the
    // advancer plays the phantom suit doubled (A/B'd −14 IMPs a board).
    if level != 1
        || overcall_index + 4 != len
        || auction[overcall_index + 1] != Call::Pass
        || !matches!(auction[len - 1], Call::Pass | Call::Double)
    {
        return None;
    }
    let Call::Bid(transfer) = auction[overcall_index + 2] else {
        return None;
    };
    let source = transfer.strain.suit()?;
    (transfer.level.get() == 2 && (x as u8) <= (source as u8) && (source as u8) < (y as u8))
        .then(|| Suit::ASC[(source as u8 + 1) as usize])
}

/// [`rubens_completion`] as a [`Constraint`]: complete into `target`
fn rubens_completes(target: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| rubens_completion(context) == Some(target))
}

/// Partner answered our simple two-level overcall with the Rubens cue-raise,
/// opener passing or doubling — we must place the contract
///
/// The cue names the *opponents'* suit, so passing it out plays their suit at
/// the two level (A/B'd the dominant Rubens leak: a quarter of the divergent
/// boards died in this passout).  Returns `(X = their suit, Y = our suit)`.
fn rubens_cue_answer(context: &Context<'_>) -> Option<(Suit, Suit)> {
    if !context.reading_profile().rubens_advances {
        return None;
    }
    let auction = context.auction();
    let len = auction.len();
    let (x, y, overcall_index, level) = overcall_shape(auction)?;
    // The sequence is `overcall - cue { - | (X) }`, then us.
    if level != 2
        || overcall_index + 4 != len
        || auction[overcall_index + 1] != Call::Pass
        || !matches!(auction[len - 1], Call::Pass | Call::Double)
    {
        return None;
    }
    (auction[overcall_index + 2] == Call::Bid(Bid::new(2, Strain::from(x)))).then_some((x, y))
}

/// [`rubens_cue_answer`] as a [`Constraint`]: our overcall suit is `y`
fn rubens_cue_answers(y: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| {
        rubens_cue_answer(context).is_some_and(|(_, own)| own == y)
    })
}

/// Partner's transfer lands in our own overcall suit `y` — the limit-plus
/// raise — and we are on completion duty ([`rubens_completion`])
///
/// The seat that grades the overcall against the shown ten-plus: complete
/// `2Y` with a minimum, super-accept `3Y` in between, break to game with a
/// maximum — the separation Rubens buys over a flat natural raise is cashed
/// here or nowhere.
fn rubens_into_partner(y: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| {
        rubens_completion(context) == Some(y)
            && overcall_shape(context.auction()).is_some_and(|(_, own, _, _)| own == y)
    })
}

/// Partner mechanically completed our transfer into its own suit `y` — the
/// limit-plus raise rests at `2Y` unless we hold extras
///
/// The auction is `(1X) Y - 2S (-|X) 2Y (-|X)` back to us: the completion
/// limited partner to no super-accept, so only extras beyond our shown
/// ten-plus move again.
fn rubens_raiser_rebid(context: &Context<'_>) -> Option<Suit> {
    if !context.reading_profile().rubens_advances {
        return None;
    }
    let auction = context.auction();
    let len = auction.len();
    let (x, y, overcall_index, level) = overcall_shape(auction)?;
    if level != 1 || overcall_index + 6 != len || auction[overcall_index + 1] != Call::Pass {
        return None;
    }
    // Our transfer into partner's suit…
    let Call::Bid(transfer) = auction[overcall_index + 2] else {
        return None;
    };
    let source = transfer.strain.suit()?;
    if transfer.level.get() != 2 || (source as u8) < (x as u8) || source as u8 + 1 != y as u8 {
        return None;
    }
    // …mechanically completed (opener may have doubled either turn).
    (matches!(auction[overcall_index + 3], Call::Pass | Call::Double)
        && auction[overcall_index + 4] == Call::Bid(Bid::new(2, Strain::from(y)))
        && matches!(auction[len - 1], Call::Pass | Call::Double))
    .then_some(y)
}

/// [`rubens_raiser_rebid`] as a [`Constraint`]: partner's suit is `y`
fn rubens_raiser_rebids(y: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| rubens_raiser_rebid(context) == Some(y))
}

/// Partner mechanically completed our *new-suit* transfer into `target` — the
/// wide-yet-unlimited hand clarifies now
///
/// The auction is `(1X) Y - 2S (-|X) 2(S+1) (-|X)` back to us with
/// `S+1 ≠ Y`: the transfer showed the suit cheaply without settling forcing
/// questions, so a mild hand passes the completion and extras move again.
fn rubens_transferee_rebid(context: &Context<'_>) -> Option<Suit> {
    if !context.reading_profile().rubens_advances {
        return None;
    }
    let auction = context.auction();
    let len = auction.len();
    let (x, y, overcall_index, level) = overcall_shape(auction)?;
    if level != 1 || overcall_index + 6 != len || auction[overcall_index + 1] != Call::Pass {
        return None;
    }
    let Call::Bid(transfer) = auction[overcall_index + 2] else {
        return None;
    };
    let source = transfer.strain.suit()?;
    // Band first: `source < y` also keeps the `source + 1` index in range.
    if transfer.level.get() != 2 || (source as u8) < (x as u8) || (source as u8) >= (y as u8) {
        return None;
    }
    let target = Suit::ASC[(source as u8 + 1) as usize];
    if target == y {
        return None;
    }
    (matches!(auction[overcall_index + 3], Call::Pass | Call::Double)
        && auction[overcall_index + 4] == Call::Bid(Bid::new(2, Strain::from(target)))
        && matches!(auction[len - 1], Call::Pass | Call::Double))
    .then_some(target)
}

/// [`rubens_transferee_rebid`] as a [`Constraint`]: our shown suit is `target`
fn rubens_transferee_rebids(target: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| rubens_transferee_rebid(context) == Some(target))
}

/// Partner's transfer names a *new* suit `target` and we are on completion
/// duty ([`rubens_completion`])
///
/// The mechanical completion covers exactly the hands that would have passed a
/// natural non-forcing `2 target`; a hand good enough to bid over that makes
/// the same descriptive bid here instead of completing.
fn rubens_new_suit_completion(target: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| {
        rubens_completion(context) == Some(target)
            && overcall_shape(context.auction()).is_some_and(|(_, own, _, _)| own != target)
    })
}

/// `2 target` is a *natural* new-suit advance of partner's one-level overcall,
/// live only while [`rubens_advances`][field@crate::bidding::inference::ReadingProfile::rubens_advances] is off
///
/// The knob-off baseline: the natural five-card-suit overcall rule is anchored
/// on [`we_have_not_bid`], dead for the advancer, so without this the band
/// hands (own five-card suit between their suit and partner's) would have *no*
/// call and the A/B would measure Rubens against a pass, not against natural
/// advances.  Covers exactly the hand class of the new-suit
/// [`rubens_transfer`], at the same weight.
fn natural_new_suit_advance(target: Suit) -> Cons<impl Constraint + Clone> {
    pred(move |_: Hand, context: &Context<'_>| {
        !context.reading_profile().rubens_advances
            && advance_of_overcall(context).is_some_and(|(x, y, level)| {
                level == 1 && (x as u8) < (target as u8) && (target as u8) < (y as u8)
            })
    })
}

/// Build the instinct ladder: a sane natural action for any auction
///
/// Forced (partner's live takeout double — see the [module docs][self]):
/// penalty pass on a trump stack, a major-suit game jump or 3NT with values,
/// the longest unbid suit at the cheapest level (majors and five-card suits
/// preferred), and a cheapest-notrump escape as the guaranteed action.
///
/// Otherwise: raise partner's suit with three-card support and rising
/// strength per level, overcall notrump (15–18 balanced with stoppers) or a
/// five-card suit if we have not bid, double their low suit bid for takeout
/// on shape (or any 17+), and pass.
///
/// The unconditioned pass at weight `-5` is the absolute last resort: it
/// keeps the logits finite when every action is illegal, while sitting far
/// enough below every forced action (≥ 3 nats) that sampling drivers never
/// pass a forced auction by accident.
#[must_use]
pub fn instinct(agreements: &Agreements) -> Rules {
    let mut rules = Rules::new()
        // Forced: a trump stack sits for partner's takeout double.
        .rule(Call::Pass, 150, advancing_a_double() & doubled_suit_stack())
        // Settle floor (default on): a takeout double is not 100% forcing.  With four
        // cards behind their doubled suit, *defend* — pass plays their doubled
        // contract.  Above the advance ladder (new suit ~1.0, raises 1.2) and the
        // 0.3 notrump escape, below the trump stack 1.5 and the game jumps 1.45.
        .rule(
            Call::Pass,
            135,
            settle_floor()
                & double_passed_to_us()
                & doubled_suit_length()
                & one_level_defend_pass(),
        )
        // Over their redouble (`redoubled_takeout_runout`) four trumps run, but
        // five or more sit: the escape has nowhere better to play.
        .rule(
            Call::Pass,
            135,
            pred(|_: Hand, context: &Context<'_>| advancing_a_redoubled_double_now(context))
                & doubled_suit_len(5..=13),
        )
        // Forced: 3NT to play with game values and their suits stopped.
        .rule(
            Bid::new(3, Strain::Notrump),
            130,
            advancing_a_double()
                & hcp(13..)
                & (hcp(16..) | !advancing_a_balancing_double(true))
                & stopper_in_their_suits()
                & level_available(3, Strain::Notrump),
        )
        // Default unforced pass.  Under the settle floor it is also available in a
        // advance of partner's double (pass plays the top bid) — it still loses to every advance
        // rule, so a bust with no penalty advances as before.
        .rule(Call::Pass, 0, !advancing_a_double() | settle_floor())
        // The absolute last resort, keeping logits finite when all else is illegal.
        .rule(Call::Pass, -500, hcp(0..));

    // Forced: jump to a major-suit game with four-plus cards and values —
    // in an unbid major, never in the suit partner asked us to take out of.
    for major in [Suit::Hearts, Suit::Spades] {
        let strain = Strain::from(major);
        rules = rules.rule(
            Bid::new(4, strain),
            145,
            advancing_a_double()
                & len(major, 4..)
                & points(11..)
                & (points(14..) | !advancing_a_balancing_double(false))
                & level_available(4, strain)
                & !they_bid(strain),
        );
    }

    // The natural notrump advance of partner's two- or three-level overcall
    // (`overcall_notrump_advance`, default off), below the point-count
    // raises, and the overcaller's answer to `2NT`: game on 15 points, a
    // six-card suit below that, else the default pass.
    for level in [2u8, 3] {
        rules = rules.rule(
            Bid::new(level, Strain::Notrump),
            115,
            overcall_notrump_advance(level)
                & stopper_in_their_suits()
                & level_available(level, Strain::Notrump),
        );
    }
    let answering =
        |suit| pred(move |_: Hand, context: &Context<'_>| answering_notrump_advance(suit, context));
    for suit in Suit::ASC {
        rules = rules
            .rule(
                Bid::new(3, Strain::Notrump),
                120,
                answering(suit) & points(15..) & level_available(3, Strain::Notrump),
            )
            .rule(
                Bid::new(3, Strain::from(suit)),
                110,
                answering(suit)
                    & len(suit, 6..)
                    & points(..15)
                    & level_available(3, Strain::from(suit)),
            );
    }

    for suit in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
        let strain = Strain::from(suit);
        let major_bonus = if matches!(suit, Suit::Hearts | Suit::Spades) {
            5
        } else {
            0
        };

        // Forced: a new suit at the cheapest level; longer suits and majors
        // are preferred.  Bidding their suit would be a cue-bid — excluded.  The
        // settle floor's `free_bid_gate` (off by default) makes the four-level new
        // suit a free bid — values and no existing fit.
        for level in 1u8..=4 {
            rules = rules
                .rule(
                    Bid::new(level, strain),
                    100 + major_bonus,
                    advancing_a_double()
                        & min_level_is(level, strain)
                        & len(suit, 4..)
                        & !they_bid(strain)
                        & free_bid_gate(level),
                )
                .rule(
                    Bid::new(level, strain),
                    110 + major_bonus,
                    advancing_a_double()
                        & min_level_is(level, strain)
                        & len(suit, 5..)
                        & !they_bid(strain)
                        & free_bid_gate(level),
                );
        }

        // Raise partner's suit with three-card support; each level up asks
        // for more strength, so competitive raises terminate by themselves.
        // `partner_shown_len(suit, 3..)` makes the raise trust the *reading*, not the
        // bid suit: an artificial overcall (Woolsey 2♣ = both majors, 2♦ = a major)
        // shows its named minor short, so the floor never raises the phantom suit
        // into a doubled disaster.  A natural overcall is shown 5+, so it is
        // unaffected.  The Woolsey readings come off the alerted rules' own
        // projections (`inference::projection`, reader-retirement chops 2–5).
        //
        // The rein (`rein_advance_raise`, default on) blocks the three-level+
        // rung when partner's suit was a forced advance of *our* takeout double:
        // the double already showed our values, so a minimum re-raise double-counts
        // them into a doubled game.  A genuine maximum (17+ points) still competes.
        //
        // The three-level rung also answers to `reraise_fit` (default 9): the
        // suit partner "bid" may be our own, raised, and a minimum bidding it
        // again needs the trumps for the level.
        //
        // The four-level rung is the game raise of a major; in a minor it
        // answers to `four_level_minor_raise` (default off).  Facing the bust
        // jump of `two_level_fit_jump_shortness` (default off) it asks 17.
        let minor = matches!(suit, Suit::Clubs | Suit::Diamonds);
        for (level, threshold) in [(2u8, 6u8), (3, 10), (4, 13)] {
            let raise = partner_suit_is(suit)
                & partner_shown_len(suit, 3..)
                & min_level_is(level, strain)
                & support(3..)
                & points(threshold..)
                & pred(move |_: Hand, context: &Context<'_>| {
                    level != 4 || !minor || pinned(context).four_level_minor_raise
                });
            // Over RHO's double of partner's overcall of their `1NT` the
            // minimum may pass (`notrump_overcall_raise_doubled`, default on).
            let undoubled = pred(move |_: Hand, context: &Context<'_>| {
                level != 3
                    || pinned(context).notrump_overcall_raise_doubled
                    || !notrump_overcall_doubled_now(context)
            });
            rules = if level >= 3 {
                let reined = agreements.decision.instinct.rein_advance_raise;
                let minimum_may_raise = pred(move |hand: Hand, context: &Context<'_>| {
                    !(reined && partner_advanced_our_double_now(context))
                        && (level != 3 || reraise_fit_ok(suit, hand, context))
                        && !(level == 4 && partner_jumped_on_a_bust(suit, context))
                });
                rules.rule(
                    Bid::new(level, strain),
                    120,
                    raise & ((minimum_may_raise & undoubled) | points(17..)),
                )
            } else {
                rules.rule(Bid::new(level, strain), 120, raise)
            };
        }

        // Over their live suit bid the known fit bids three (`three_level_fit`,
        // default off) on `n` combined trumps, whatever the points and
        // whoever named the suit.  Below the point-count raises, so a hand
        // with the values still picks its own level.
        rules = rules.rule(
            Bid::new(3, strain),
            118,
            pred(move |hand: Hand, context: &Context<'_>| three_level_fit_now(suit, hand, context)),
        );

        // The same bid while partner's two-level overcall is live
        // (`overcall_raise_fit`, default `Some(10)`, nine when we are not
        // vulnerable), at the same weight.
        rules = rules.rule(
            Bid::new(3, strain),
            118,
            pred(move |hand: Hand, context: &Context<'_>| {
                overcall_raise_fit_now(suit, hand, context)
            }),
        );

        // The raise over RHO's two of the opening suit
        // (`overcall_raise_over_raise`, default 3), on our own length, at
        // the same weight.
        rules = rules.rule(
            Bid::new(3, strain),
            118,
            min_level_is(3, strain)
                & pred(move |hand: Hand, context: &Context<'_>| {
                    overcall_raise_over_raise_now(suit, hand, context)
                }),
        );

        // The raise over RHO's raise of their weak two
        // (`overcall_raise_over_weak_two_raise`, default 4), the same
        // raise a level up the opening.
        rules = rules.rule(
            Bid::new(3, strain),
            118,
            min_level_is(3, strain)
                & pred(move |hand: Hand, context: &Context<'_>| {
                    overcall_raise_over_weak_two_raise_now(suit, hand, context)
                }),
        );

        // The raise of partner's major to four over RHO's four-level bid
        // (`overcall_raise_over_four`, default 4 cards and 7 HCP):
        // `(1♥) 1♠ (4♥) 4♠`.
        rules = rules.rule(
            Bid::new(4, strain),
            118,
            min_level_is(4, strain)
                & pred(move |hand: Hand, context: &Context<'_>| {
                    overcall_raise_over_four_now(suit, hand, context)
                }),
        );

        // The raise of partner's suit to five over RHO's four-level bid
        // (`overcall_raise_to_five`, default off): `(1♠) 2♥ (4♠) 5♥`.
        rules = rules.rule(
            Bid::new(5, strain),
            118,
            min_level_is(5, strain)
                & pred(move |hand: Hand, context: &Context<'_>| {
                    overcall_raise_to_five_now(suit, hand, context)
                }),
        );

        // Opener's four of the major over RHO's four-level bid, facing
        // partner's cue raise (`cue_raise_game_over_four`, default on):
        // `1♠ (2♣) 3♣ (4♣) 4♠`, above the penalty double (85).
        rules = rules.rule(
            Bid::new(4, strain),
            118,
            min_level_is(4, strain)
                & pred(move |_: Hand, context: &Context<'_>| {
                    cue_raise_game_over_four_now(suit, context)
                }),
        );

        // Four of the major partner preferred after our unusual `2NT`
        // (`unusual_notrump_game_raise`, default 12 HCP): `(1♦) 2NT - 3♥ - 4♥`.
        rules = rules.rule(
            Bid::new(4, strain),
            118,
            min_level_is(4, strain)
                & pred(move |hand: Hand, context: &Context<'_>| {
                    unusual_notrump_game_raise_now(suit, hand, context)
                }),
        );

        // The cheapest raise over RHO's cue-bid of partner's overcall
        // (`overcall_raise_over_cue`, default off): `(1♥) 1♠ (2♠) 3♠`,
        // `(1♠) 2♥ (3♥) 4♥`.
        for level in [3u8, 4] {
            rules = rules.rule(
                Bid::new(level, strain),
                118,
                min_level_is(level, strain)
                    & pred(move |hand: Hand, context: &Context<'_>| {
                        overcall_raise_over_cue_now(level, suit, hand, context)
                    }),
            );
        }

        // Opener's own suit again over responder's free `1NT`
        // (`free_notrump_suit_rebid`, default 6): `1x (1y) 1NT - 2x`, at
        // the competitive rebid's weight.
        rules = rules.rule(
            Bid::new(2, strain),
            100,
            opener_over_free_1nt()
                & i_bid_suit(suit)
                & min_level_is(2, strain)
                & pred(move |hand: Hand, context: &Context<'_>| {
                    pinned(context)
                        .free_notrump_suit_rebid
                        .is_some_and(|length| hand[suit].len() >= usize::from(length))
                }),
        );

        // The two-level twin once RHO bids at the two level over partner's
        // one-level overcall (`two_level_fit`, default off) or doubles it
        // (`two_level_fit_doubled`, default off).
        rules = rules.rule(
            Bid::new(2, strain),
            118,
            min_level_is(2, strain)
                & pred(move |hand: Hand, context: &Context<'_>| {
                    two_level_fit_now(suit, hand, context)
                }),
        );

        // The same hand with a short side suit jumps to three over RHO's
        // two-level suit bid (`two_level_fit_jump_shortness`, default off).
        // Above the raise to two, below the point-count raises.
        rules = rules.rule(
            Bid::new(3, strain),
            119,
            min_level_is(2, strain)
                & pred(move |hand: Hand, context: &Context<'_>| {
                    two_level_fit_jump_now(suit, hand, context)
                }),
        );

        // Responder's preference to opener's first suit over the live
        // second one (`responder_preference`, default `Some(0)`).  Below the
        // raises and the game milestones, above pass.
        rules = rules.rule(
            Bid::new(2, strain),
            110,
            min_level_is(2, strain)
                & pred(move |hand: Hand, context: &Context<'_>| {
                    responder_preference_now(suit, hand, context)
                }),
        );

        // Responder's retreat to opener's minor over the `1NT` rebid
        // (`responder_minor_retreat`, default off), at the same weight: the
        // two never meet, as the preference needs a suit rebid.
        rules = rules.rule(
            Bid::new(2, strain),
            110,
            min_level_is(2, strain)
                & pred(move |hand: Hand, context: &Context<'_>| {
                    responder_minor_retreat_now(suit, hand, context)
                }),
        );

        // Over their four-level or higher suit bid, the known fit bids on
        // (`game_level_fit`, default off): the four level on `n` combined
        // trumps, the five level on `n + 1`, whoever named the suit.
        for level in 4u8..=5 {
            rules = rules.rule(
                Bid::new(level, strain),
                125,
                pred(move |hand: Hand, context: &Context<'_>| {
                    game_level_fit_now(suit, level, hand, context)
                }),
            );
        }

        // RHO doubled partner's artificial bid (`doubled_artificial_runout`,
        // default off): run to the suit partner has shown instead of passing
        // out a contract nobody has trumps for.  Above the raise ladder, below
        // the game jumps.
        for level in 2u8..=4 {
            rules = rules.rule(
                Bid::new(level, strain),
                126,
                pred(move |hand: Hand, context: &Context<'_>| {
                    doubled_artificial_runout_suit(hand, context) == Some(suit)
                }) & min_level_is(level, strain),
            );
        }

        // Preemptive jump to game: five-card support but too weak to invite —
        // the weak distributional raise, distinct from the point-showing raises
        // above.  Now that the floor owns advances of an overcall, this is the
        // weak end the book's `advances` used to cover.  A suit we named
        // first is not partner's to raise (`own_suit_preemptive_jump`).
        rules = rules.rule(
            Bid::new(4, strain),
            130,
            partner_suit_is(suit)
                & partner_shown_len(suit, 3..)
                & support(5..)
                & hcp(..6)
                & level_available(4, strain)
                & (pred(|_: Hand, context: &Context<'_>| pinned(context).own_suit_preemptive_jump)
                    | !i_named_suit_first(suit)),
        );

        // Overcall a five-card suit if we have not bid; the strength floor
        // rises with the level and stronger hands double first.  Vulnerable
        // over RHO's one-level response, five cards at the two level may
        // need HCP of their own (`sandwich_overcall_five_vulnerable`,
        // default off).  Vulnerable in the pass-out seat over their `1NT`
        // opening, the two-level overcall may need more cards
        // (`balancing_overcall_over_notrump_vulnerable`, default 6).
        for (level, floor) in [(1u8, 8u8), (2, 10), (3, 13)] {
            rules = rules.rule(
                Bid::new(level, strain),
                100 + major_bonus,
                we_have_not_bid()
                    & may_pull_penalty()
                    & min_level_is(level, strain)
                    & len(suit, 5..)
                    & points(floor..=16)
                    & !they_bid(strain)
                    & sandwich_overcall_five_ok(level, suit)
                    & balancing_overcall_over_notrump_ok(level, suit),
            );
            // The band above 16 (`overcall_ceiling`, default 16: empty;
            // `overcall_ceiling_over_preempt` over their higher openings).
            rules = rules.rule(
                Bid::new(level, strain),
                100 + major_bonus,
                we_have_not_bid()
                    & may_pull_penalty()
                    & min_level_is(level, strain)
                    & len(suit, 5..)
                    & points(17..=20)
                    & pred(|hand: Hand, context: &Context<'_>| {
                        let profile = pinned(context);
                        let ceiling = profile
                            .overcall_ceiling_over_preempt
                            .filter(|_| !they_opened_at_one(context.auction()))
                            .unwrap_or(profile.overcall_ceiling);
                        point_count_on(context.reading_profile().point_scale, hand) <= ceiling
                    })
                    & !they_bid(strain)
                    & sandwich_overcall_five_ok(level, suit)
                    & balancing_overcall_over_notrump_ok(level, suit),
            );
        }

        // Over RHO's two-level response, a six-card suit at the three level
        // short of that rule's 13 points (`three_level_overcall_six`,
        // default `Some(9)`), and the weak jump to three on a hand short of
        // the two-level overcall (`three_level_jump_overcall`, default
        // `Some(7)`).
        // Over RHO's `1NT` response, the hand above the 16-point ceiling
        // (`strong_overcall_over_notrump`, default off).  All at the
        // overcall rule's weight.
        rules = rules
            .rule(
                Bid::new(3, strain),
                100 + major_bonus,
                three_level_overcall_six(suit)
                    & len(suit, 6..)
                    & min_level_is(3, strain)
                    & points(..=16)
                    & !they_bid(strain),
            )
            .rule(
                Bid::new(3, strain),
                100 + major_bonus,
                three_level_jump_overcall(suit)
                    & len(suit, 6..)
                    & min_level_is(2, strain)
                    & points(..10)
                    & !they_bid(strain),
            )
            .rule(
                Bid::new(2, strain),
                100 + major_bonus,
                strong_overcall_over_notrump()
                    & min_level_is(2, strain)
                    & len(suit, 5..)
                    & points(17..)
                    & !they_bid(strain),
            );

        // Free advance of partner's takeout double (`free_advance`, default
        // off): RHO's one-level bid lifts the force, not the request.  At
        // the forced advance's five-card weight, above the overcall rule.
        for level in 1u8..=2 {
            rules = rules.rule(
                Bid::new(level, strain),
                110 + major_bonus,
                free_advance() & min_level_is(level, strain) & len(suit, 5..) & !they_bid(strain),
            );
        }

        // New-suit advance of partner's simple overcall (`advance_new_suit`,
        // default off), at the same weight: below every raise and the cue.
        for level in 2u8..=3 {
            rules = rules.rule(
                Bid::new(level, strain),
                110 + major_bonus,
                advance_new_suit(suit)
                    & len(suit, 5..)
                    & min_level_is(level, strain)
                    & !they_bid(strain),
            );
        }

        // The same advance at the one level (`advance_one_level`, default
        // `Some(5)`).  Four cards up the line, five cards first and the higher of
        // two five-card suits: below every raise (120).
        let spades = suit == Suit::Spades;
        for (length, weight) in [
            (4..=4usize, if spades { 115 } else { 116 }),
            (5..=13, if spades { 118 } else { 117 }),
        ] {
            rules = rules.rule(
                Bid::new(1, strain),
                weight,
                advance_one_level(suit)
                    & len(suit, length)
                    & min_level_is(1, strain)
                    & !they_bid(strain),
            );
        }

        // A four-card major with shortness in partner's suit
        // (`advance_one_level_four_support`, default off): below the
        // two-level advance (110), so it bids only where the ladder passed.
        rules = rules.rule(
            Bid::new(1, strain),
            if spades { 108 } else { 109 },
            advance_one_level_four(suit)
                & len(suit, 4..=4)
                & min_level_is(1, strain)
                & !they_bid(strain),
        );

        // New-suit advance of partner's overcall of their preempt
        // (`preempt_advance_new_suit`, default 9 HCP), the takeout
        // doubler's own suit over the advance (`doubler_new_suit`, default
        // 15 HCP) and once they have bid over the double
        // (`doubler_new_suit_contested`, default 17 points), at the same weight:
        // above the overcall rule and the second double.
        for level in 1u8..=3 {
            rules = rules.rule(
                Bid::new(level, strain),
                110 + major_bonus,
                (preempt_advance_new_suit(suit)
                    | doubler_new_suit(suit)
                    | doubler_new_suit_contested(suit))
                    & len(suit, 5..)
                    & min_level_is(level, strain)
                    & !they_bid(strain),
            );
        }

        // The doubler's suit over partner's notrump advance
        // (`doubler_new_suit_over_notrump`, default off), at the same
        // weight, and the advancer's answer to the game force: `4M` on
        // three cards, else `3NT` (below the loop).
        for level in 2u8..=3 {
            rules = rules.rule(
                Bid::new(level, strain),
                110 + major_bonus,
                doubler_new_suit_over_notrump()
                    & len(suit, 5..)
                    & min_level_is(level, strain)
                    & !they_bid(strain),
            );
        }
        if major_bonus > 0 {
            rules = rules.rule(
                Bid::new(4, strain),
                140,
                answers_doubler_new_suit(Some(suit)) & len(suit, 3..),
            );
        }

        // The overcaller's return to a six-card suit over that advance
        // (`preempt_advance_rebid`, default `Some(2)`), at the same weight:
        // below the raises (120) and the game milestones (140).
        for level in 3u8..=4 {
            rules = rules.rule(
                Bid::new(level, strain),
                110 + major_bonus,
                preempt_advance_rebid(suit) & len(suit, 6..) & min_level_is(level, strain),
            );
        }

        // The four-level overcall (`four_level_overcall`, default off): the
        // overcall rule above stops at the three level.  At its weight, so
        // above the high-level double (85).
        if matches!(suit, Suit::Hearts | Suit::Spades) {
            rules = rules.rule(
                Bid::new(4, strain),
                100 + major_bonus,
                we_have_not_bid()
                    & may_pull_penalty()
                    & four_level_overcall(suit)
                    & len(suit, 5..)
                    & min_level_is(4, strain)
                    & !they_bid(strain),
            );
        }
    }

    // The advancer's `3NT` over the doubler's suit
    // (`doubler_new_suit_over_notrump`, default off): the notrump advance
    // showed the stopper and the suit forces to game.  Below `4M` on three
    // cards.
    rules = rules.rule(
        Bid::new(3, Strain::Notrump),
        130,
        answers_doubler_new_suit(None),
    );

    // Runout after our 1NT is doubled (default on; `one_nt_runout`).  A weak
    // responder escapes to its longest five-plus-card suit rather than sit for
    // the (effectively penalty) double; the values end redoubles and opener
    // passes the escape — both rules below.  The run/XX boundary is the
    // `runout_xx_min` agreement (raw HCP), measured best near 7.
    //
    // The both-minor 2NT action (`unusual_2nt`) and the penalty double of
    // the opponents' escape (`penalize_escape_stack` / `_values`) are
    // authored below as A/B knobs; see the `ab-one-nt-runout --compare` axes.
    for suit in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
        let strain = Strain::from(suit);
        let major_bonus = if matches!(suit, Suit::Hearts | Suit::Spades) {
            5
        } else {
            0
        };
        rules = rules
            .rule(
                Bid::new(2, strain),
                100 + major_bonus,
                one_nt_runout_enabled()
                    & responder_one_nt_runout()
                    & len(suit, 5..)
                    & hcp(..RUNOUT_MAX_HCP),
            )
            .rule(
                Bid::new(2, strain),
                110 + major_bonus,
                one_nt_runout_enabled()
                    & responder_one_nt_runout()
                    & len(suit, 6..)
                    & hcp(..RUNOUT_MAX_HCP),
            );
    }

    // Advancer's runout from their redoubled penalty double (`(1NT) X (XX)`,
    // default on; `advancer_xx_runout`).  Their XX is business, so a weak
    // advancer escapes to its longest five-plus-card suit instead of sitting for a
    // making `1NTxx` — the defensive mirror of the responder runout above.  A
    // values advancer (>= `RUNOUT_MAX_HCP`) passes to defend `1NTxx` instead.
    // ponytail: five-plus suits only; a 4-4 bust still sits — add the both-minors
    // escape (cf. the `2NT` rule below) if the A/B asks for it.
    for suit in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
        let strain = Strain::from(suit);
        let major_bonus = if matches!(suit, Suit::Hearts | Suit::Spades) {
            5
        } else {
            0
        };
        rules = rules
            .rule(
                Bid::new(2, strain),
                100 + major_bonus,
                advancer_xx_runout() & len(suit, 5..) & hcp(..RUNOUT_MAX_HCP),
            )
            .rule(
                Bid::new(2, strain),
                110 + major_bonus,
                advancer_xx_runout() & len(suit, 6..) & hcp(..RUNOUT_MAX_HCP),
            );
    }

    // Doubler's runout once the redouble runs back around (`(1NT) X (XX) - -`,
    // on by default; `InstinctKnobs::doubler_xx_runout`).  Unlike the advancer, the doubler is
    // the 15+ penalty hand, so there is *no* HCP cap — a doubler holding a five-plus
    // suit (a 5332 under the default balanced gate) escapes the redoubled `1NTxx`
    // rather than defend it; a 4-3-3-3/4-4-3-2 bust has nowhere to run and sits.
    // Construction-gated so the off arm of a duplicate A/B never carries the rule.
    if agreements.instinct.doubler_xx_runout {
        for suit in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
            let strain = Strain::from(suit);
            let major_bonus = if matches!(suit, Suit::Hearts | Suit::Spades) {
                5
            } else {
                0
            };
            rules = rules
                .rule(
                    Bid::new(2, strain),
                    100 + major_bonus,
                    doubler_xx_runout() & len(suit, 5..),
                )
                .rule(
                    Bid::new(2, strain),
                    110 + major_bonus,
                    doubler_xx_runout() & len(suit, 6..),
                );
        }
    }

    // Responder's runout from opener's doubled minor rebid (`1M - 1NT - 2m (X)`,
    // default off; `InstinctKnobs::doubled_rebid_runout`).  The double is a
    // penalty double behind a minor that may be three cards long, and without
    // these rules the ladder passes it out on every hand.  Priced double-dummy
    // on the 120 boards the ladder passed out at the BBA anchor `bc64fc7a`:
    // `2m` doubled took 5.99 tricks on average and `2M` 7.62; the preference
    // on two-plus cards beat the pass by 8 IMPs a board, and with a singleton
    // or void in the major a six-card suit of responder's own did the same.
    // Five of the minor sits.  Weights sit above the natural raise (120) so a
    // ten-count prefers the major to raising the doubled minor, and below the
    // game milestones (140).
    // ponytail: no invitational `2NT` and no redouble; add them if the A/B's
    // worst boards ask.
    if agreements.instinct.doubled_rebid_runout {
        for major in [Suit::Hearts, Suit::Spades] {
            for minor in [Suit::Clubs, Suit::Diamonds] {
                let run = doubled_rebid_runout(major, minor) & len(minor, ..5);
                rules = rules
                    // The preference: a known seven-card fit, undoubled.
                    .rule(
                        Bid::new(2, Strain::from(major)),
                        125,
                        run.clone() & len(major, 2..),
                    )
                    // The three-card limit raise that went through `1NT`.
                    .rule(
                        Bid::new(3, Strain::from(major)),
                        132,
                        run.clone() & len(major, 3..) & hcp(10..=12),
                    );
                for own in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
                    if own == major || own == minor {
                        continue;
                    }
                    let level = if (own as u8) > (minor as u8) { 2 } else { 3 };
                    let bid = Bid::new(level, Strain::from(own));
                    let bonus = i16::from(own == Suit::Hearts);
                    // Responder's own suit: seven cards always, six when short
                    // in the major, and five at the two level when short in
                    // both of opener's suits.
                    rules = rules
                        .rule(bid, 130 + bonus, run.clone() & len(own, 7..))
                        .rule(
                            bid,
                            128 + bonus,
                            run.clone() & len(own, 6..) & len(major, ..2),
                        );
                    if level == 2 {
                        rules = rules.rule(
                            bid,
                            126 + bonus,
                            run.clone() & len(own, 5..) & len(major, ..2) & len(minor, ..4),
                        );
                    }
                }
            }
            // Opener accepts the limit raise on 14+ points, as in the
            // undoubled book (`1M - 1NT - 2m - 3M -`).
            let strain = Strain::from(major);
            rules = rules.rule(
                Bid::new(4, strain),
                160,
                opener_after_doubled_rebid_limit(major) & points(14..) & level_available(4, strain),
            );
        }
        // Otherwise opener passes the runout: responder has placed the
        // contract.  Outranks the natural raise and the game milestones, as
        // the `1NT` runout's pass does.
        // ponytail: always pass; an 18-count moving over the preference is
        // deferred.
        rules = rules.rule(Call::Pass, 155, opener_after_doubled_rebid_runout());
    }

    // Opener passes responder's retreat to the opened minor
    // (`responder_minor_retreat`, default off): a weak hand has placed the
    // contract.  Outranks the raise and the game milestones, which read the
    // retreat as unlimited.
    rules = rules.rule(Call::Pass, 155, opener_after_minor_retreat());

    // Runout, the values end: responder redoubles to play 1NT-XX rather than
    // run.  Outranks the escape so a values hand with a long suit still sits for
    // the (re)double; stays below the 1.40 game milestone so a game-going hand
    // bids it instead.  Opener then passes (1NT-XX) or bids game off the floor.
    rules = rules.rule(
        Call::Redouble,
        120,
        one_nt_runout_enabled() & responder_one_nt_runout() & responder_has_xx_values(),
    );

    // Runout, the accountant end: 1NT redoubled is a *contract*, and a making one
    // outscores the slam the milestones would otherwise reach — 1NT×× +5 is
    // 160 + 100 insult + 300 game + five redoubled overtricks ≈ 2560 non-vul,
    // against 990 for 6NT=.  So when the net likes our seven tricks at better
    // than even money the business redouble outranks every game and slam
    // milestone (max 1.75) instead of sitting below them at 1.2 — but stays
    // under the forcing keycard answers at 1.80+, which are not ours to pull.
    // Knob-off `net_makes` is `-∞` and this rule never fires.
    //
    // The `hcp(15..)` is what keeps this narrow.  "1NT rates to make" is nearly
    // always true opposite a 15–17 opener, so `net_makes` alone would promote
    // the redouble over the *runout* rules too — and an eight-count with a
    // six-card major wants to play 4M, not 1NT××.  The only hands that ever
    // needed rescuing are the ones a milestone was about to pull to slam, and
    // those take 15+ opposite the opening to fire at all.
    rules = rules.rule(
        Call::Redouble,
        178,
        one_nt_runout_enabled()
            & responder_one_nt_runout()
            & responder_has_xx_values()
            & hcp(15..)
            & net_makes(Strain::Notrump, 7),
    );

    // Runout, the both-minors end: 2NT = unusual, four-four in the minors with
    // no five-card suit to run to (a 5+ suit prefers the natural escape, which
    // outweighs this; a five-card major is excluded).  Opener picks the better
    // minor.  Weight below the suit escape, above Pass — a 4-4 minor bust escapes
    // 1NT-X to a known eight-card fit rather than sit.  Opt-in only: the default
    // `Direct` mode runs straight to a minor (below); A/B'd the relay a loser.
    rules = rules.rule(
        Bid::new(2, Strain::Notrump),
        50,
        one_nt_runout_enabled()
            & responder_one_nt_runout()
            & !unusual_2nt_is(Unusual2nt::Direct)
            & hcp(..RUNOUT_MAX_HCP)
            & len(Suit::Clubs, 4..)
            & len(Suit::Diamonds, 4..)
            & len(Suit::Hearts, ..5)
            & len(Suit::Spades, ..5),
    );

    // Runout, 2NT extended (`unusual_2nt = FiveFiveAdd`): a five-five-minors
    // hand bids 2NT too, above the natural minor escape (1.0/1.1), so opener
    // picks the better fit instead of responder guessing a minor.  A five-five
    // hand cannot hold a five-card major, so no major guard is needed.
    rules = rules.rule(
        Bid::new(2, Strain::Notrump),
        115,
        one_nt_runout_enabled()
            & responder_one_nt_runout()
            & unusual_2nt_is(Unusual2nt::FiveFiveAdd)
            & hcp(..RUNOUT_MAX_HCP)
            & len(Suit::Clubs, 5..)
            & len(Suit::Diamonds, 5..),
    );

    // Runout, the direct escape (`unusual_2nt = Direct`, the default): no 2NT
    // relay — a weak four-four-minors bust bids its longer minor (ties to
    // diamonds) at the two level, one double-exposure instead of the relay's two.
    // Opener passes it like any escape (`opener_after_one_nt_runout`, above).
    let direct_bust = one_nt_runout_enabled()
        & responder_one_nt_runout()
        & unusual_2nt_is(Unusual2nt::Direct)
        & hcp(..RUNOUT_MAX_HCP)
        & len(Suit::Clubs, 4..)
        & len(Suit::Diamonds, 4..)
        & len(Suit::Hearts, ..5)
        & len(Suit::Spades, ..5);
    rules = rules
        .rule(
            Bid::new(2, Strain::Diamonds),
            100,
            direct_bust.clone() & longer_diamonds(),
        )
        .rule(
            Bid::new(2, Strain::Clubs),
            100,
            direct_bust & !longer_diamonds(),
        );

    // Opener passes partner's runout: responder ran because it is weak, so it
    // captains the auction.  Weight outranks the natural raise *and* the 1.5
    // transfer completion — without it a 2♦/2♥ escape is misread as a Jacoby
    // transfer and opener "completes" it into responder's short suit.
    // ponytail: always pass; pulling to a better suit on a misfit is deferred.
    rules = rules.rule(
        Call::Pass,
        155,
        one_nt_runout_enabled() & opener_after_one_nt_runout(),
    );

    // Opener answers partner's 2NT minors-scramble with the better minor (longer,
    // ties to diamonds).  Weight outranks the 1.5 transfer completion — the floor
    // reads 2NT as a diamond transfer, which would force a club-longer hand to 3♦.
    rules = rules
        .rule(
            Bid::new(3, Strain::Diamonds),
            160,
            one_nt_runout_enabled() & opener_after_one_nt_minors() & longer_diamonds(),
        )
        .rule(
            Bid::new(3, Strain::Clubs),
            160,
            one_nt_runout_enabled() & opener_after_one_nt_minors() & !longer_diamonds(),
        );

    // Universal runout, opener's balancing seat (`one_nt_runout_universal`).
    // The double came back to opener with a weak partner (it had no escape), so
    // 1NT-X rates to fail: opener runs its own five-plus-card suit rather than
    // sit — but only minimum-ish, since a maximum still rates to make 1NT-X.
    for suit in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
        let strain = Strain::from(suit);
        let major_bonus = if matches!(suit, Suit::Hearts | Suit::Spades) {
            5
        } else {
            0
        };
        rules = rules
            .rule(
                Bid::new(2, strain),
                100 + major_bonus,
                one_nt_runout_enabled()
                    & one_nt_runout_universal()
                    & opener_balancing_runout()
                    & len(suit, 5..)
                    & hcp(..17),
            )
            .rule(
                Bid::new(2, strain),
                110 + major_bonus,
                one_nt_runout_enabled()
                    & one_nt_runout_universal()
                    & opener_balancing_runout()
                    & len(suit, 6..)
                    & hcp(..17),
            );
    }

    // Balancing redouble = SOS: no five-card suit to run to and not a maximum —
    // ask partner to pick a suit, four-card suits included.
    rules = rules.rule(
        Call::Redouble,
        100,
        one_nt_runout_enabled()
            & one_nt_runout_universal()
            & opener_balancing_runout()
            & hcp(..17)
            & len(Suit::Clubs, ..5)
            & len(Suit::Diamonds, ..5)
            & len(Suit::Hearts, ..5)
            & len(Suit::Spades, ..5),
    );

    // Responder answers the SOS redouble with its longest suit (four-card OK).
    for suit in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
        let strain = Strain::from(suit);
        let major_bonus = if matches!(suit, Suit::Hearts | Suit::Spades) {
            5
        } else {
            0
        };
        for (length, weight) in [(4usize, 100i16), (5, 110), (6, 120)] {
            rules = rules.rule(
                Bid::new(2, strain),
                weight + major_bonus,
                one_nt_runout_enabled()
                    & one_nt_runout_universal()
                    & responder_after_opener_sos()
                    & len(suit, length..),
            );
        }
    }

    // Opener passes responder's SOS answer — responder captains the rescue.
    // Outranks the natural raise and the transfer completion, as elsewhere.
    rules = rules.rule(
        Call::Pass,
        155,
        one_nt_runout_enabled() & one_nt_runout_universal() & opener_after_responder_sos(),
    );

    // Encircling: the opponents ran from our doubled (or redoubled) 1NT.  We
    // hold the balance, so double their escape for penalty — and keep doubling
    // as they keep running — rather than let them buy it cheaply.  Two arms,
    // each an A/B knob: a trump stack in their suit (sound in any seat), or
    // general values once responder's business redouble has shown them.  Weight
    // outranks the floor's takeout double of the same suit (<=0.9).
    rules = rules
        .rule(
            Call::Double,
            160,
            one_nt_runout_enabled()
                & penalize_escape_stack_enabled()
                & opp_escaped_our_nt_undoubled()
                & doubled_suit_stack(),
        )
        .rule(
            Call::Double,
            160,
            one_nt_runout_enabled()
                & penalize_escape_values_enabled()
                & opp_escaped_our_business_xx()
                & hcp(7..),
        );

    // Partner leaves in our penalty double of their escape: it is penalty by
    // agreement, not the takeout the `advancing_a_double` default would advance.
    // Outranks every advance action (<=1.5).
    rules = rules.rule(
        Call::Pass,
        155,
        one_nt_runout_enabled() & leave_in_escape_penalty(),
    );

    // Penalty latch: once our side has penalty-doubled their 1NT, leave in any
    // later double of ours rather than advance it — "once penalty, always
    // penalty".  Outranks every advance action (<=1.5); the mirror of the runout
    // leave-in above, gated on its own A/B knob (`ReadingProfile::penalty_latch`).  The
    // optional latch style suppresses this forced sit: partner instead cooperates
    // (sit on a fit, run when short) via the general advance-a-double machinery.
    rules = rules.rule(
        Call::Pass,
        155,
        penalty_latched_c() & latch_penalty_c() & advancing_a_double(),
    );

    // UvU encircling: the opponents ran from our 1NT (2NT) X.  Double their
    // escape with a trump stack — and keep doubling as they keep running — by
    // agreement; partner leaves in.  Mirrors the doubled-1NT escape chase above,
    // gated on its own A/B agreement (`uvu_encircle`), independent of the runout.
    rules = rules
        .rule(
            Call::Double,
            160,
            uvu_encircle_enabled() & opp_escaped_our_uvu_undoubled() & doubled_suit_stack(),
        )
        .rule(
            Call::Pass,
            155,
            uvu_encircle_enabled() & leave_in_uvu_penalty(),
        );

    for level in 1u8..=4 {
        // Forced: the notrump escape guarantees an action — no fit, no
        // stopper, no four-card suit outside theirs still has a call.
        rules = rules.rule(
            Bid::new(level, Strain::Notrump),
            30,
            advancing_a_double() & min_level_is(level, Strain::Notrump),
        );
    }

    for level in 1u8..=3 {
        // Notrump overcall: 15–18 balanced with their suits stopped.  Over
        // their notrump it answers to `notrump_overcall_over_notrump`
        // (default off).
        rules = rules.rule(
            Bid::new(level, Strain::Notrump),
            105,
            we_have_not_bid()
                & may_pull_penalty()
                & min_level_is(level, Strain::Notrump)
                & balanced()
                & hcp(15..=18)
                & stopper_in_their_suits()
                & pred(|_: Hand, context: &Context<'_>| {
                    pinned(context).notrump_overcall_over_notrump
                        || !context.they_bid(Strain::Notrump)
                }),
        );
    }

    // Opposite our own strong notrump: complete partner's transfer.  Standard
    // Jacoby (2♦/2♥, 3♦/3♥ over 2NT) and South African Texas (4♣/4♦); the book
    // authors these where it can, so this only catches off-book and competitive
    // continuations.  Bid the suit just above partner's artificial call.
    for (nt_level, from, to) in TRANSFERS {
        rules = rules.rule(
            to,
            150,
            partner_transferred(from, nt_level) & level_available(to.level.get(), to.strain),
        );
    }

    // Game values.  Three strands force game regardless of the point estimate:
    // the hand-conditioned strong-notrump responder forces (10+ opposite a 15–17
    // 1NT, 5+ opposite a 20–21 2NT), and the hand-independent forces from the
    // auction interpretation — a strong 2♣ past the double negative, or an opener
    // forced past invitation.  A fourth strand is *general*: our own count plus
    // the sound floor of partner's shown points reaching 25 (the inference makes
    // it sound, never an overbid).  Below game we take the cheapest milestone — a
    // known major fit, else 3NT with their suits stopped, dropping to the minor
    // game only when their suit is unstopped — but step aside when penalizing the
    // opponents.  The 3NT stopper guard is vacuous uncontested (no suit of theirs
    // to stop), so it changes only competitive auctions: never a notrump game bid
    // into an unstopped enemy suit.
    // The strength-independent game forces (a strong-notrump responder past
    // invitation, a strong 2♣, an auction already forced to game).  Split out so
    // each game rule can price its own strand — the fitted major-game rule swaps
    // the plain `combined_points(25)` for the fit-length-adjusted
    // [`fit_sum_game`], and every milestone wraps its points in [`points_or_net`]
    // (the accountant knob prices that contract's own strain and trick target) —
    // while these forces still apply untouched.
    let game_forces = (partner_strong_notrump(1)
        & (hcp(10..)
            | (hcp(agreements.decision.instinct.nt_responder_game_floor..) & undisturbed())))
        | (partner_strong_notrump(2) & hcp(5..))
        | auction_forces_game();
    let notrump_count = points_or_net(
        combined_hcp(25),
        combined_hcp(25 - COLLAR_SLACK),
        Strain::Notrump,
        9,
    );
    let notrump_gates = not_penalizing()
        & below_game()
        & (stopper_in_their_suits() | partner_notrump_stops())
        & nt_game_force_3nt_allowed()
        & level_available(3, Strain::Notrump);
    // In the pass-out seat the hand with the count may double first
    // (`balancing_double_before_notrump`, default off), one step above.
    // No force reaches that seat, so the double leaves `game_forces` out.
    rules = rules
        .rule(
            Bid::new(3, Strain::Notrump),
            140,
            (game_forces.clone() | notrump_count.clone()) & notrump_gates.clone(),
        )
        .rule(
            Call::Double,
            141,
            balancing_double_before_notrump() & notrump_count & notrump_gates,
        );
    // Gambling 3NT over a double of our 1NT (opt-in; `gambling_3nt_over_double`).
    // A long (6+) minor, semi-solid, with an outside ace by default — responder runs
    // its suit opposite the 15–17 opener rather than defend the redouble or escape.
    // Split per minor so the build-time `len(minor, 6..)` floors the *named* suit in
    // the projection; `.alert(GAMBLING_3NT)` marks the call artificial so the reader
    // suppresses the natural balanced-3NT reading and the sampler stops dealing
    // responder flat.  Weight 1.45 outranks the business XX (1.2) and the escapes
    // (≤1.1); a balanced strong hand holds no 6-card minor and still redoubles.
    for minor in [Suit::Clubs, Suit::Diamonds] {
        rules = rules
            .rule(
                Bid::new(3, Strain::Notrump),
                145,
                one_nt_runout_enabled()
                    & responder_one_nt_runout()
                    & gambling_3nt_authored()
                    & len(minor, 6..)
                    & gambling_3nt_semisolid(minor)
                    & gambling_3nt_suit_ace(minor)
                    & level_available(3, Strain::Notrump),
            )
            .alert(GAMBLING_3NT);
    }
    for minor in [Suit::Clubs, Suit::Diamonds] {
        let strain = Strain::from(minor);
        // 3NT is the milestone of choice; reach for the minor game only when
        // notrump is unsafe (a suit they bid is unstopped) and we hold a known
        // eight-card fit.  Uncontested, their suits are vacuously stopped, so
        // this never fires and 3NT plays.
        let known_minor_fit = known_eight_card_fit(minor);
        rules = rules.rule(
            Bid::new(5, strain),
            142,
            (game_forces.clone()
                | points_or_net(
                    combined_points(25),
                    combined_points(25 - COLLAR_SLACK),
                    strain,
                    11,
                ))
                & not_penalizing()
                & below_game()
                & inference_aware()
                & known_minor_fit
                & !stopper_in_their_suits()
                & level_available(5, strain),
        );
    }
    for major in [Suit::Hearts, Suit::Spades] {
        let strain = Strain::from(major);
        // A *known* eight-card major fit outranks 3NT: our length plus partner's
        // shown floor reaches eight (a transferred suit jumped or raised to game,
        // a jump-shift's four opposite our four — see [`known_eight_card_fit`]).
        // The shown lengths come from the auction interpretation, so this fires
        // only on a fit the calls have promised.
        let known_major_fit = known_eight_card_fit(major);
        rules = rules.rule(
            Bid::new(4, strain),
            145,
            (game_forces.clone()
                | points_or_net(
                    combined_points(25),
                    combined_points(25 - COLLAR_SLACK),
                    strain,
                    10,
                ))
                & not_penalizing()
                & below_game()
                & len(major, 6..)
                & level_available(4, strain),
        );
        // Preemptive 4M over a double of our 1NT (opt-in; `preempt_4m_over_double`).
        // The major's mirror of the gambling 3NT: a *quality* long (6+) major —
        // semi-solid and headed by the trump ace (a sure trump trick that buffs total
        // tricks) — on a modest hand, partly preemptive and partly to make opposite the
        // strong notrump.  Natural (the bid major reads as 6+), so unalerted; the
        // game-values arm above still governs undisturbed and over an overcall.
        rules = rules.rule(
            Bid::new(4, strain),
            145,
            one_nt_runout_enabled()
                & responder_one_nt_runout()
                & preempt_4m_authored()
                & len(major, 6..)
                & preempt_4m_semisolid(major)
                & preempt_4m_trump_ace(major)
                & preempt_4m_values()
                & below_game()
                & level_available(4, strain),
        );
        // A ninth or tenth trump counts as points here: `fit_sum_game` reaches
        // game once own points + partner's shown floor + the combined trump length
        // clear the `fit_sum_game` threshold (default 31).
        rules = rules.rule(
            Bid::new(4, strain),
            150,
            (game_forces.clone()
                | points_or_net(
                    fit_sum_game(major, 0),
                    fit_sum_game(major, COLLAR_SLACK),
                    strain,
                    10,
                ))
                & not_penalizing()
                & below_game()
                & inference_aware()
                & known_major_fit.clone()
                & level_available(4, strain),
        );
        // Correct partner's choice-of-games 3NT to a known eight-card major fit —
        // but only undisturbed and with a ruffing doubleton.  Game is already
        // agreed, so this is a pure strain choice (no strength gate); opposite
        // responder's *balanced* transferred five the 5-3 fit out-scores notrump
        // only when the trump-short hand can ruff, so a flat 4-3-3-3 opener leaves
        // it in 3NT (`has_ruffing_shortness`).  `undisturbed` keeps it off contested
        // auctions, where the pull to the four level walks into a penalty double.
        rules = rules.rule(
            Bid::new(4, strain),
            150,
            correct_3nt_to_major_now()
                & undisturbed()
                & inference_aware()
                & known_major_fit.clone()
                & has_ruffing_shortness()
                & level_available(4, strain),
        );
        // Slam is a milestone too: with a known major fit and the combined
        // minimum in the small- (33) or grand- (37) slam zone, bid it.
        rules = rules.rule(
            Bid::new(6, strain),
            165,
            points_and_net(combined_points(33), strain, 12)
                & not_penalizing()
                & below_slam()
                & inference_aware()
                & known_major_fit.clone()
                & level_available(6, strain),
        );
        rules = rules.rule(
            Bid::new(7, strain),
            175,
            points_and_net(combined_points(37), strain, 13)
                & not_penalizing()
                & below_slam()
                & inference_aware()
                & known_major_fit
                & level_available(7, strain),
        );
    }
    // Notrump slam when no major fit is known: small at 33, grand at 37, with
    // their suits stopped (vacuous when uncontested).
    rules = rules
        .rule(
            Bid::new(6, Strain::Notrump),
            160,
            points_and_net(combined_hcp(33), Strain::Notrump, 12)
                & not_penalizing()
                & below_slam()
                & stopper_in_their_suits()
                & level_available(6, Strain::Notrump),
        )
        .rule(
            Bid::new(7, Strain::Notrump),
            170,
            points_and_net(combined_hcp(37), Strain::Notrump, 13)
                & not_penalizing()
                & below_slam()
                & stopper_in_their_suits()
                & level_available(7, Strain::Notrump),
        );

    // ------------------------------------------------------------------
    // M6.4: slam machinery on the floor — RKCB 1430 (instinct decoding
    // instinct on both sides) and control-bid signoffs.
    // ------------------------------------------------------------------
    // The ask: with a known eight-card fit and combined small-slam values,
    // ask for keycards before committing — outweighing the direct milestone
    // slams (1.65), because RKCB's point is staying *out* of the
    // two-keycards-missing slam.  Not over partner's notrump bid (partner
    // would read that 4NT quantitative), mirroring the answerer's gate; the
    // grand-zone 37 keeps bidding sevens directly (1.75 outweighs the ask).
    // The ask must also be *decodable*: partner proves the eight from their
    // hand plus our shown floor, and their hand is at least their own shown
    // floor — so an eight provable on the table (the two floors sum to
    // eight) is decodable by construction; otherwise the hand-independent
    // face must key the same trump, the fiat every seat derives identically
    // (an 8-count fit against a four-card Puppet answer used to be known
    // only to us, and round 2 lost 11 IMPs a board on the passed-out ask —
    // the face rung reads that lane now, and the book's quantitative 4NT
    // shadows the 1NT lanes anyway).  Only a beyond-doubt trump converts
    // 4NT from the dual-exit quant — six-of-major or the misfit 6NT, both
    // still open — into an ask that forfeits the notrump exit.
    rules = rules
        .rule(
            Bid::new(4, Strain::Notrump),
            168,
            pred(|hand: Hand, context: &Context<'_>| {
                context.reading_profile().floor_rkcb
                    && context.undisturbed()
                    && keycard_trump(hand, context).is_some_and(|trump| {
                        let inferences = context.inferences();
                        let partner = inferences.partner().length(trump).min;
                        let on_table = inferences.me().length(trump).min + partner;
                        // A fit the fit-sum machinery refuses to play is no
                        // RKCB trump either (the measured flat-4333 carve of
                        // `known_eight_card_fit`) — the initiation site only;
                        // an answerer's flatness is irrelevant once asked.
                        !bare_four_four_own_flat(hand, trump, usize::from(partner))
                            && (on_table >= 8
                                || face_trump(context.auction(), context.auction().len())
                                    == Some(trump))
                    })
                    && partner_last_call(context.auction())
                        .is_none_or(|bid| bid.strain != Strain::Notrump)
            }) & inference_aware()
                // The strength floor that makes the decode exact (jdh8's
                // doctrine): a side without slam-seeking values cannot
                // assume three combined keycards, and outside combined
                // 3..=5 the 1430 steps are guesses — the round-1 A/B's
                // worst boards were ~26-27-combined asks over limited
                // raises, decoded high and six off two.  The accountant entry
                // prices tricks; this floor prices the *conversation*.
                & combined_points(29)
                & slam_entry_reached()
                & not_penalizing()
                & below_slam()
                & level_available(4, Strain::Notrump),
        )
        .alert(RKCB_FLOOR);
    // The 1430 answers — forcing, so they outweigh every milestone.  The rung
    // is the *step above the ask*, so one rule per landing call serves every
    // ask: over a plain 4NT the four steps are 5♣/5♦/5♥/5♠, exactly the rules
    // the floor has always carried, in the order it carried them.  Step 1 also
    // covers all five keycards (a 2♣ rock answering its raiser's ask; the book
    // ladder's {1,4} left that hand with *no* answer and round 3 passed the
    // ask out).
    //
    // The knob gates rule *presence*, not just the constraint: the reading's
    // `alerted` test is structural — it asks whether any rule on the made call
    // carries an alert (evaluating only the face gate) — so an always-present
    // alerted rule on 4♥/4♠ would suppress the natural reading of every
    // floor-classified 4♥/4♠ even with kickback off.  Build one partnership per arm.
    //
    // ROPI's two-keycard step and DOPI's ride the same landing set: both are
    // "the cheapest bid", one counted from the ask and one from their
    // interference, and their constraints reject every landing that is not the
    // right one.  Off the knob that leaves 5♣ ROPI and 5♦/5♥/5♠ DOPI — the
    // rules the floor has always carried, plus two that can never fire (a 5♣
    // DOPI step would need their bid to *be* the 4NT ask).
    if relocating(&agreements.decision) {
        // The relocated arms' landings include the 4-level, where the alert
        // collides with natural games — so each rule is face-gated on its
        // recognizer's face half: on faces where no ask window is live the
        // rule is as-if-absent and the natural reading of 4♥/4♠/4NT stands
        // (the §7.3.1 union poison).  Redwood rides the same answer set; the
        // ladder's claim scope is what narrows its lanes.  The plain arm
        // below stays ungated — byte-identical to the shipped default.
        for &landing in &KICKBACK_ANSWERS {
            rules = rules
                .rule(landing, 190, keycard_answer(landing))
                .alert(RKCB_FLOOR)
                .shared_face(FACE_RKCB_ANSWER, |context: &Context<'_>| {
                    keycard_asked_face(context).is_some()
                })
                .rule(landing, 192, ropi_step(landing))
                .alert(RKCB_FLOOR)
                .shared_face(FACE_RKCB_ROPI, |context: &Context<'_>| {
                    context.auction().last() == Some(&Call::Double)
                        && keycard_asked_face(context).is_some()
                })
                .rule(landing, 190, dopi_step(landing))
                .alert(RKCB_FLOOR)
                .shared_face(FACE_RKCB_DOPI, |context: &Context<'_>| {
                    keycard_asked_over_bid_face(context).is_some()
                });
        }
    } else {
        // The plain arm's gates: the same §7.3.1 cure reaches the default
        // system's five-level answers, confining them to a live ask window.
        for &landing in &PLAIN_ANSWERS {
            rules = rules
                .rule(landing, 190, keycard_answer(landing))
                .alert(RKCB_FLOOR)
                .shared_face(FACE_RKCB_ANSWER, answer_window_face)
                .rule(landing, 192, ropi_step(landing))
                .alert(RKCB_FLOOR)
                .shared_face(FACE_RKCB_ROPI, ropi_window_face)
                .rule(landing, 190, dopi_step(landing))
                .alert(RKCB_FLOOR)
                .shared_face(FACE_RKCB_DOPI, dopi_window_face);
        }
    }
    // The relay: the queen ask one step above partner's
    // 1430 answer, its merged reply, then the second relay and its two rungs —
    // all derived from the answer by [`relay_map`] and [`king_relay`], so one
    // rule per landing call serves every trump and every ask position.
    //
    // These landings are the ordinary contracts of the game and the `alerted`
    // bit is structural, so every rule here carries its window's face gate: on
    // faces with no relay in motion the rule is as-if-absent and 5♥ reads as
    // hearts again.  (Was `if queen_ask_now()`; the relay is unconditional now
    // — BBA relays for the queen with no toggle, so a floor distilled from it
    // asks whatever we do, and an off-arm would bid what it cannot read.)
    {
        for &landing in &RELAY_RUNGS {
            // The artificial half of the merged reply — the king rungs and
            // 5NT.  The denials are five and six of the agreed trump:
            // contracts, not codes, so they carry no alert.  Every class is
            // installed only where some lane's geometry can land it — a
            // constraint-dead alerted rule would still be face-live, and its
            // structural `alerted` bit would erase the natural reading of the
            // most common placements in the window ([`relay_lanes`]).
            if artificial_reply_can_land(landing) {
                rules = rules
                    .rule(landing, 190, queen_reply(landing, true))
                    .alert(RKCB_FLOOR)
                    .shared_face(rkcb_relay_face(6), |context: &Context<'_>| {
                        relay_window_face(context, 6)
                    });
            }
            if denial_can_land(landing) {
                rules = rules
                    .rule(landing, 190, queen_reply(landing, false))
                    .shared_face(rkcb_relay_face(6), |context: &Context<'_>| {
                        relay_window_face(context, 6)
                    });
            }
            // The second relay's rungs: "one more king" is a code, "none"
            // is six of the agreed trump and places the contract.
            if king_reply_can_land(landing, true) {
                rules = rules
                    .rule(landing, 190, king_reply(landing, true))
                    .alert(RKCB_FLOOR)
                    .shared_face(rkcb_relay_face(10), |context: &Context<'_>| {
                        relay_window_face(context, 10)
                    });
            }
            if king_reply_can_land(landing, false) {
                rules = rules
                    .rule(landing, 190, king_reply(landing, false))
                    .shared_face(rkcb_relay_face(10), |context: &Context<'_>| {
                        relay_window_face(context, 10)
                    });
            }
            if queen_ask_can_land(landing) {
                rules = rules
                    .rule(
                        landing,
                        185,
                        queen_ask_here(landing) & one_keycard_missing() & slam_entry_reached(),
                    )
                    .alert(RKCB_FLOOR)
                    .shared_face(rkcb_relay_face(4), |context: &Context<'_>| {
                        relay_window_face(context, 4)
                    });
            }
        }
    }
    rules = rules
        // ROPI over their double of the ask — classic R0P1, outweighing the
        // 1430 answers (whose quiet window tolerates the double) so the
        // doubled ask answers in scheme: redouble 0, pass 1, step 1 is 2.
        .rule(Call::Redouble, 192, ropi_answer(&[0, 3]))
        .alert(RKCB_FLOOR)
        .shared_face(FACE_RKCB_ROPI, ropi_window_face)
        .rule(Call::Pass, 192, ropi_answer(&[1, 4]))
        .alert(RKCB_FLOOR)
        .shared_face(FACE_RKCB_ROPI, ropi_window_face)
        // DOPI over their bid below five of trump — classic D0P1: double 0,
        // pass 1, the cheapest step 2.  The machinery used to stand down on
        // their bid over the ask (the card declared DOPI with nothing
        // behind it); these rungs are that window's authored floor.
        .rule(Call::Double, 190, dopi_answer(&[0, 3]))
        .alert(RKCB_FLOOR)
        .shared_face(FACE_RKCB_DOPI, dopi_window_face)
        .rule(Call::Pass, 190, dopi_answer(&[1, 4]))
        .alert(RKCB_FLOOR)
        .shared_face(FACE_RKCB_DOPI, dopi_window_face)
        // DEPO at or above five of trump: no room for steps — double even,
        // pass odd.
        .rule(Call::Double, 190, depo_answer(true))
        .alert(RKCB_FLOOR)
        .shared_face(FACE_RKCB_DOPI, dopi_window_face)
        .rule(Call::Pass, 190, depo_answer(false))
        .alert(RKCB_FLOOR)
        .shared_face(FACE_RKCB_DOPI, dopi_window_face)
        // After our answer the asker holds the count: respect the placement.
        .rule(Call::Pass, 188, respect_keycard_signoff());
    // The relocated ask (`ReadingProfile::rkcb_variant`): the cheapest unguarded suit above
    // the trump, so every 1430 answer lands at or below five of trump instead
    // of blowing past it — 4♦ and 4♥ over the minors are Redwood, 4♠ over
    // hearts is the Kickback proper.  Same gate as the 4NT ask, keyed on the
    // face-only [`kickback_ladder`] instead of a derived trump, and a notch
    // heavier so the asker takes the cheaper ask where the ladder offers one.
    // 4NT keeps its own meaning: kickback *adds* asks, it never removes one.
    //
    // Rule *presence* is what the knob gates, not just the constraint: the
    // reading's `alerted` test is structural, so an always-present alerted
    // rule on 4♠ would suppress the natural reading of every floor-classified
    // 4♠ even with the knob off.  Build one partnership per arm.  Within the arm,
    // the face-only conjuncts live in the `Rules::face` gate — `Rule::eval`
    // consults it, so the bidder is unchanged, and the reader skips the rule
    // on faces where the ladder claims nothing, so a natural 4♠ keeps its
    // natural reading (the §7.3.1 union poison).
    if relocating(&agreements.decision) {
        for target in [Suit::Diamonds, Suit::Hearts, Suit::Spades] {
            let strain = Strain::from(target);
            rules = rules
                .rule(
                    Bid::new(4, strain),
                    169,
                    pred(move |hand: Hand, context: &Context<'_>| {
                        let auction = context.auction();
                        keycard_trump(hand, context).is_some_and(|trump| {
                            let inferences = context.inferences();
                            let partner = inferences.partner().length(trump).min;
                            let on_table = inferences.me().length(trump).min + partner;
                            kickback_ladder(
                                auction,
                                auction.len(),
                                relocation(context.reading_profile()),
                            )[target as usize]
                                == Some(trump)
                                && !bare_four_four_own_flat(hand, trump, usize::from(partner))
                                && (on_table >= 8
                                    || face_trump(auction, auction.len()) == Some(trump))
                        })
                    }) & inference_aware()
                        & combined_points(29)
                        & slam_entry_reached()
                        & not_penalizing()
                        & below_slam()
                        & level_available(4, strain),
                )
                .alert(RKCB_FLOOR)
                .shared_face(
                    rkcb_relocated_ask_face(target),
                    move |context: &Context<'_>| {
                        let auction = context.auction();
                        relocation(context.reading_profile()) != RkcbVariant::Plain
                            && context.undisturbed()
                            && kickback_ladder(
                                auction,
                                auction.len(),
                                relocation(context.reading_profile()),
                            )[target as usize]
                                .is_some()
                            && partner_last_call(auction)
                                .is_none_or(|bid| bid.strain != Strain::Notrump)
                    },
                );
        }
    }
    // The asker's continuations, per possible trump.
    for trump in Suit::ASC {
        let strain = Strain::from(trump);
        rules = rules
            // All five keycards and grand-zone strength: bid seven — unless
            // the relay is live, in which case the blast stands down and lets
            // the conversation find out.  Seven off a missing trump queen is
            // the loss the relay exists to prevent, and a round of bidding is
            // cheap against it.  [`relay_pending`] is false wherever the
            // relay has no room, so the blast is unchanged in those lanes.
            .rule(
                Bid::new(7, strain),
                186,
                keycard_total(trump, 5..)
                    & points_and_net(combined_points(37), strain, 13)
                    & !relay_pending(trump)
                    & level_available(7, strain),
            )
            // At most one keycard missing AND the values that justify an
            // ask: small slam.  The entry gate re-checks what the ladder's
            // own ask verified before bidding 4NT — but the *net* also asks
            // (contested lanes, where its 4NT is judgement), and decoding an
            // unvetted ask into an automatic six converts every frivolous
            // 4NT into a slam; without the entry, the signoff below wins.
            //
            // [`queen_ok`] is what makes this "four keycards **and** the
            // queen": five keycards bid six whatever the queen does, a settled
            // queen bids it, and where the relay had no room the asker bets it
            // on four exactly as before.
            .rule(
                Bid::new(6, strain),
                184,
                keycard_total(trump, 4..)
                    & slam_entry_reached()
                    & queen_ok(trump)
                    & level_available(6, strain),
            )
            // Sign off at five while it is still available — the catch-all
            // placement (weighted below the vetted six, so "one missing and
            // entry values" still bids the slam)...
            .rule(
                Bid::new(5, strain),
                182,
                keycard_total(trump, ..) & level_available(5, strain),
            )
            // ...pass when partner's answer already is five of the trump...
            .rule(
                Call::Pass,
                180,
                keycard_total(trump, ..) & answer_is_five_of(trump),
            )
            // ...and with no room below slam (a cramped minor, or a 5♠ answer
            // over hearts) accept six rather than strand the phantom answer —
            // the book's `no_room_six` policy.
            .rule(
                Bid::new(6, strain),
                30,
                keycard_total(trump, ..) & level_available(6, strain),
            )
            // The cramped doubled answer: their X sits on partner's answer
            // past five of trump — we never play a suit we have no fit in,
            // so the doubled artificial suit is always escaped (`… 4♦ - 4NT
            // - 5♥ (X)` passed out on a 4-1, −20).  Below the true signoffs
            // (five of trump still available bids it at 1.82; the answer
            // itself our trump sits at 1.80), the rungs order the landing
            // spots by trust: the hand-seen fit, a stopped 5NT a level
            // cheaper, another seen fit (below, outside the loop), and the
            // derived trump as the last resort.
            .rule(
                Bid::new(6, strain),
                173,
                keycard_total(trump, ..)
                    & answer_doubled()
                    & known_eight_card_fit(trump)
                    & level_available(6, strain),
            )
            .rule(
                Bid::new(5, Strain::Notrump),
                172,
                keycard_total(trump, ..)
                    & answer_doubled()
                    & stopper_in_their_suits()
                    & level_available(5, Strain::Notrump),
            )
            .rule(
                Bid::new(6, strain),
                170,
                keycard_total(trump, ..) & answer_doubled() & level_available(6, strain),
            );
        // The asker's continuations one and two rounds further on — after the
        // queen reply, and after the king reply.  Same shape and same weights
        // as the direct placements above, because the decision is the same
        // decision with one more fact in it.  All natural contracts, so no
        // alert and no face gate; the artificial rungs they answer carry both.
        {
            for &landing in &RELAY_RUNGS {
                // All five keycards: six is already decided, so the queen
                // is only worth a round when seven is live — and seven is
                // live only on grand-zone values.  Without them this rule
                // is dead and the asker simply bids the slam, which is the
                // whole point of asking only what you will act on.  Both
                // classes install only on the rungs some lane can reach —
                // a dead alerted rule erases readings ([`relay_lanes`]).
                if queen_ask_can_land(landing) {
                    rules = rules
                        .rule(
                            landing,
                            185,
                            queen_ask_here(landing)
                                & keycard_total(trump, 5..)
                                & grand_zone(strain),
                        )
                        .alert(RKCB_FLOOR)
                        .shared_face(rkcb_relay_face(4), |context: &Context<'_>| {
                            relay_window_face(context, 4)
                        });
                }
                // Explore seven only when the values are already there:
                // RKCB is a slam veto, not a slam seeker, so a partnership
                // short of the grand zone never spends the round.
                if king_ask_can_land(landing) {
                    rules = rules
                        .rule(
                            landing,
                            185,
                            king_ask_here(landing)
                                & relay_verdict(trump, 5.., true)
                                & grand_zone(strain),
                        )
                        .alert(RKCB_FLOOR)
                        .shared_face(rkcb_relay_face(8), |context: &Context<'_>| {
                            relay_window_face(context, 8)
                        });
                }
            }
            rules = rules
                // Two of the three side kings on top of all five keycards and
                // the queen: bid seven.  The merged reply can show them by
                // itself — partner named its cheapest king and we hold one —
                // which is the round the second relay no longer has to spend.
                .rule(
                    Bid::new(7, strain),
                    186,
                    relay_verdict(trump, 5.., true)
                        & kings_so_far(trump, 2)
                        & grand_zone(strain)
                        & level_available(7, strain),
                )
                // ...or the second relay found the second one.
                .rule(
                    Bid::new(7, strain),
                    186,
                    king_total(trump, 2..) & level_available(7, strain),
                )
                // The queen came back (or five keycards made it moot): six.
                .rule(
                    Bid::new(6, strain),
                    184,
                    relay_verdict(trump, 4.., true) & level_available(6, strain),
                )
                // The second relay answered short of two kings — six.
                .rule(
                    Bid::new(6, strain),
                    184,
                    king_total(trump, ..) & level_available(6, strain),
                )
                // The queen came back denied on four keycards — one keycard
                // *and* the queen missing.  Stop at five while we still can...
                .rule(
                    Bid::new(5, strain),
                    182,
                    relay_verdict(trump, .., false) & level_available(5, strain),
                )
                // ...and pass when partner's reply already **is** the contract.
                // The merged ladder puts both denials on the agreed trump — five
                // of it flat, six of it with the fit or the void we could not see
                // — and the second relay's "no more kings" on six as well, so
                // every one of them is a place to play rather than a rung to
                // rescue.
                .rule(Call::Pass, 180, relay_verdict(trump, .., false))
                .rule(Call::Pass, 180, king_total(trump, ..));
        }
        // Fleeing the face-derived trump to a fit we can actually see: the
        // face's agreement rule is both-bid-it, not eight cards, so a seen
        // eight-card fit elsewhere outranks an unseen trump (1.71 sits
        // between the seen-fit six above and the last-resort six).  Never
        // into the answer's own suit: its floor in the live reading is the
        // answer's natural mis-read (the very pollution [`answer_trump`]
        // corroborates away), not a fit.
        for other in Suit::ASC {
            if other == trump {
                continue;
            }
            let other_strain = Strain::from(other);
            rules = rules.rule(
                Bid::new(6, other_strain),
                171,
                keycard_total(trump, ..)
                    & answer_doubled()
                    & !answer_is_five_of(other)
                    & known_eight_card_fit(other)
                    & !known_eight_card_fit(trump)
                    & level_available(6, other_strain),
            );
        }
    }
    // Never pass out partner's control bid — it agrees a suit and forces.
    // Return to the agreed suit at the cheapest level; with slam-zone values
    // the ask above (or the direct milestones) outweighs this signoff, and
    // the control bidder keeps captaining over it.
    for trump in Suit::ASC {
        let strain = Strain::from(trump);
        for level in 4..=6 {
            rules = rules.rule(
                Bid::new(level, strain),
                155,
                partner_control_bid(trump)
                    & inference_aware()
                    & known_eight_card_fit(trump)
                    & min_level_is(level, strain),
            );
        }
    }

    // Rubens advances of partner's simple overcall.  Over a one-level overcall
    // the calls from the cue up to just below a two-level raise are transfers to
    // the next suit: a new-suit transfer shows a five-card suit and 10+ upgraded
    // points — a *good* 9 and all 10+, since the transfer commits partner to the
    // two-level — and the transfer into partner's suit is a limit-plus raise.
    // Over a two-level overcall the cue itself is the limit-plus raise.  Both halves are read in [`Inferences`]
    // (the transfer/cue suit is a relay, not a holding), so partner's instinct
    // completes the transfer and the milestone never misreads it as natural.
    //
    // [`Inferences`]: super::inference::Inferences
    for source in [Suit::Clubs, Suit::Diamonds, Suit::Hearts] {
        let source_strain = Strain::from(source);
        let target = Suit::ASC[(source as u8 + 1) as usize];
        rules = rules
            .rule(
                Bid::new(2, source_strain),
                135,
                rubens_transfer(source, false)
                    & len(target, 5..)
                    & points(10..)
                    & min_level_is(2, source_strain),
            )
            .rule(
                Bid::new(2, source_strain),
                145,
                rubens_transfer(source, true)
                    & support(3..)
                    & points(10..)
                    & min_level_is(2, source_strain),
            );
    }
    for cue in [Suit::Diamonds, Suit::Hearts, Suit::Spades] {
        let cue_strain = Strain::from(cue);
        rules = rules.rule(
            Bid::new(2, cue_strain),
            145,
            rubens_cue_raise(cue) & support(3..) & points(10..) & min_level_is(2, cue_strain),
        );
    }
    // Complete partner's transfer into the suit just above it — mechanical, like
    // completing a transfer over our own notrump.
    for target in [Suit::Diamonds, Suit::Hearts, Suit::Spades] {
        rules = rules.rule(
            Bid::new(2, Strain::from(target)),
            155,
            rubens_completes(target),
        );
    }
    // Grade the into-partner completion: the transfer showed a limit-plus
    // raise (10+ with support), so the completion `2Y` denies extras, a 13–14
    // hand super-accepts `3Y` (an invite the raiser carries on with 13+, via
    // the raise ladder), and a 15+ maximum places the game outright — the
    // acceptance that cashes the transfer's separation over a flat natural
    // raise (cf. the 1NT invite-acceptance win).  The minor maximum is `3NT`
    // behind a stopper; only diamonds can be an into-partner target at the one
    // level (nothing transfers into clubs).
    // ponytail: help-suit trials, a minor super-accept, and rebids after a
    // NEW-SUIT transfer are the named ceiling — author them if the A/B still trails.
    for y in [Suit::Hearts, Suit::Spades] {
        rules = rules
            .rule(
                Bid::new(4, Strain::from(y)),
                160,
                rubens_into_partner(y) & points(15..),
            )
            .rule(
                Bid::new(3, Strain::from(y)),
                158,
                rubens_into_partner(y) & points(13..15),
            );
    }
    rules = rules.rule(
        Bid::new(3, Strain::Notrump),
        160,
        rubens_into_partner(Suit::Diamonds) & points(15..) & stopper_in_their_suits(),
    );
    // The overcaller breaks a NEW-SUIT completion, too, exactly when it would
    // have bid over a natural non-forcing `2 target`: the fit raise with
    // values, graded like the into-partner break (invite 13–14, game 15+; the
    // diamond maximum is `3NT` behind a stopper).
    for target in [Suit::Diamonds, Suit::Hearts] {
        rules = rules.rule(
            Bid::new(3, Strain::from(target)),
            158,
            rubens_new_suit_completion(target) & len(target, 3..) & points(13..15),
        );
    }
    rules = rules
        .rule(
            Bid::new(4, Strain::from(Suit::Hearts)),
            160,
            rubens_new_suit_completion(Suit::Hearts) & len(Suit::Hearts, 3..) & points(15..),
        )
        .rule(
            Bid::new(3, Strain::Notrump),
            160,
            rubens_new_suit_completion(Suit::Diamonds) & points(15..) & stopper_in_their_suits(),
        );

    // The raiser's rebid over the minimum completion: extras beyond the shown
    // ten drive to game opposite even a minimum overcall.
    for y in [Suit::Hearts, Suit::Spades] {
        rules = rules.rule(
            Bid::new(4, Strain::from(y)),
            150,
            rubens_raiser_rebids(y) & points(14..),
        );
    }
    rules = rules.rule(
        Bid::new(3, Strain::Notrump),
        150,
        rubens_raiser_rebids(Suit::Diamonds) & points(14..) & stopper_in_their_suits(),
    );
    // The new-suit transferee's rebid: the transfer was wide yet unlimited —
    // it subsumes both the non-forcing and the forcing natural treatments,
    // because the rest/continue split happens *after* the cheap completion.  A
    // mild hand has already rested; 12–13 re-raises the suit as the invite;
    // 14+ clarifies to game — the six-card major, or `3NT` behind a stopper.
    rules = rules.rule(
        Bid::new(4, Strain::from(Suit::Hearts)),
        152,
        rubens_transferee_rebids(Suit::Hearts) & len(Suit::Hearts, 6..) & points(14..),
    );
    for target in [Suit::Diamonds, Suit::Hearts] {
        rules = rules
            .rule(
                Bid::new(3, Strain::Notrump),
                150,
                rubens_transferee_rebids(target) & points(14..) & stopper_in_their_suits(),
            )
            .rule(
                Bid::new(3, Strain::from(target)),
                150,
                rubens_transferee_rebids(target) & len(target, 6..) & points(12..14),
            );
    }

    // Answer partner's two-level cue-raise — the cue must never play their
    // suit.  Retreat to our overcall suit as the guaranteed action; with a
    // maximum (14+, opposite the cue's 10+) place the game instead: `4♥` on
    // the heart fit, `3NT` over a minor with their suit stopped.
    for y in [Suit::Clubs, Suit::Diamonds, Suit::Hearts] {
        rules = rules.rule(Bid::new(3, Strain::from(y)), 150, rubens_cue_answers(y));
    }
    rules = rules.rule(
        Bid::new(4, Strain::from(Suit::Hearts)),
        155,
        rubens_cue_answers(Suit::Hearts) & points(14..),
    );
    for y in [Suit::Clubs, Suit::Diamonds] {
        rules = rules.rule(
            Bid::new(3, Strain::Notrump),
            155,
            rubens_cue_answers(y) & points(14..) & stopper_in_their_suits(),
        );
    }
    // Knob-off natural new-suit advance — the fair baseline for the Rubens A/B
    // (see `natural_new_suit_advance`); dormant while the transfers are on.
    for target in [Suit::Diamonds, Suit::Hearts] {
        let target_strain = Strain::from(target);
        rules = rules.rule(
            Bid::new(2, target_strain),
            135,
            natural_new_suit_advance(target)
                & len(target, 5..)
                & points(10..)
                & min_level_is(2, target_strain),
        );
    }

    // Competitive long-suit rebid (opt-in; see `InstinctKnobs::competitive_rebid`).  Once
    // `we_have_not_bid` is false the floor competes only by raising partner or
    // doubling, so a hand with a suit of its own — the opener's rebiddable
    // six-bagger, an overcaller's — is stuck doubling.  Rebid that suit at the
    // cheapest legal level, outranking the 0.9 takeout double below, and the
    // existing raise ladder carries responder to game.  The natural reading
    // already reads a repeated suit as 6+ (`inference.rs`).
    //
    // Capped at the three level: over their three-level bid the cheapest rebid of
    // a lower-ranking suit is game (4♣ over 3♦, 4♥ over 3♠), and this rule carries
    // no strength — a minimum must not blast game unilaterally.
    //
    // The A/B split the two live levels sharply: the 2-level rebid (balancing
    // seat, low overcaller rebids) is a clean win at both vulnerabilities on both
    // scorers, so it stays unconditional; the blanket 3-level rebid lost —
    // marginal non-vul, clearly negative vulnerable under perfect defense — so it
    // now demands a genuine source of tricks: seven cards, or a good six (two of
    // the top three honors).  A ragged six-bagger competing to the three level
    // stays home (double or pass).
    if agreements.instinct.competitive_rebid {
        for suit in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
            let strain = Strain::from(suit);
            rules = rules.rule(
                Bid::new(2, strain),
                100,
                their_live_bid_at_most(3)
                    & i_bid_suit(suit)
                    & min_level_is(2, strain)
                    & len(suit, 6..)
                    & !they_bid(strain)
                    & not_penalty_latched(),
            );
            rules = rules.rule(
                Bid::new(3, strain),
                100,
                their_live_bid_at_most(3)
                    & i_bid_suit(suit)
                    & min_level_is(3, strain)
                    & len(suit, 6..)
                    & (len(suit, 7..) | top_honors(suit, 2..))
                    & !they_bid(strain)
                    & not_penalty_latched()
                    & silent_rebid_ok(suit),
            );
        }
    }

    // Opener's notrump actions in a contested auction the floor otherwise
    // passes out (author both sides).  A suit opener who is balanced is bimodal
    // — 15-17 opens 1NT, 20-21 opens 2NT — so the balanced 18-19 surfaces here
    // wanting game and, until now, could only make a lone takeout double.
    //
    //  * Reopening 1NT (`1X (1Y) - -`): partner passed the overcall, back to
    //    us — natural, their suit stopped, the invite-to-game a takeout double
    //    of a balanced hand cannot make.  Outranks the 0.9 double below.
    //  * 3NT over responder's free 1NT (`1X (1Y) 1NT -`): responder already
    //    promised 6-10 with a stopper, so a balanced 18-19 raises to game.
    //  * Responder raises the reopening 1NT to game with the trapped values.
    if agreements.instinct.reopening_notrump {
        rules = rules
            .rule(
                Bid::new(1, Strain::Notrump),
                95,
                opener_reopening()
                    & min_level_is(1, Strain::Notrump)
                    & balanced()
                    & stopper_in_their_suits()
                    & hcp(18..=19)
                    & not_penalty_latched(),
            )
            .rule(
                Bid::new(3, Strain::Notrump),
                100,
                opener_over_free_1nt() & balanced() & hcp(18..=19) & not_penalty_latched(),
            )
            .rule(
                Bid::new(3, Strain::Notrump),
                100,
                responder_over_reopening_1nt() & hcp(6..),
            );
    }

    // Penalty double of their four- or five-level suit bid on the combined
    // count (`high_level_double`, `double_over_our_game`).
    // Below the raise ladder and the known fit (120, 125), which still bid
    // on; the takeout doubles stop at the three level, so nothing overlaps.
    rules = rules.rule(Call::Double, 85, high_level_double());

    // Light takeout double in the pass-out seat (`balancing_double`), at the
    // shape double's weight.
    rules = rules.rule(Call::Double, 90, balancing_double());

    // The same double once their major-suit raise is passed round to us
    // (`balancing_double_over_raise`, default 11), at the same weight.
    rules = rules.rule(Call::Double, 90, balancing_double_over_raise());

    // And once their weak two is passed round to us
    // (`balancing_double_over_weak_two`, default 10).
    rules = rules.rule(Call::Double, 90, balancing_double_over_weak_two());

    // And once their one-level response is passed round to us
    // (`balancing_double_over_response`, default off).
    rules = rules.rule(Call::Double, 90, balancing_double_over_response());

    // The direct double of their `4♥` or `4♠` opening
    // (`four_major_opening_double`, default 15), at the penalty double's
    // weight.
    rules = rules.rule(Call::Double, 85, four_major_opening_double());

    // Opener's reopening double of a one-level overcall on shortness
    // (`opener_reopening_double`, default 2), and of a two-level one
    // (`opener_reopening_double_two`, default off), at the shape double's
    // weight and under the same latch.
    rules = rules.rule(
        Call::Double,
        90,
        opener_reopening_double() & not_penalty_latched(),
    );

    // Opener's redouble of the reopening double (`opener_redouble`, default
    // 19): `1x - - (X) XX`, above the six-card rebid (100).
    rules = rules.rule(Call::Redouble, 105, opener_redouble());

    // Takeout double of their low suit bid: shape with opening values, or
    // any strong hand planning to bid again.  The penalty latch steps these
    // aside — once we own the auction for penalty, a double is not takeout.
    rules
        .rule(
            Call::Double,
            90,
            their_live_bid_at_most(3)
                & short_in_their_suits()
                & hcp(12..)
                & not_penalty_latched()
                & takeout_double_shape_ok(agreements.defense)
                & !minimum_reraise_blocked()
                & second_double_floor_ok(),
        )
        .rule(
            Call::Double,
            80,
            their_live_bid_at_most(3)
                & points(17..)
                & not_penalty_latched()
                & second_double_floor_ok(),
        )
        // Penalty latch: double their runout for penalty on a trump stack instead
        // of takeout on shortness.  Weight matches the runout penalty doubles.
        .rule(
            Call::Double,
            160,
            their_live_bid_at_most(3)
                & penalty_latched_c()
                & latch_penalty_c()
                & doubled_suit_stack(),
        )
        // Optional latch: double their runout cooperatively on 2-3 cards and
        // values — partner decides (sit on a fit, run when short).  The defensive
        // mirror of the we-open optional double; same weight as the penalty stack.
        .rule(
            Call::Double,
            160,
            their_live_bid_at_most(3)
                & penalty_latched_c()
                & latch_optional_c()
                & doubled_suit_len(2..=3)
                & hcp(6..),
        )
}

#[cfg(test)]
mod tests;
