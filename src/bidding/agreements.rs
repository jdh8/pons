//! What the partnership has agreed to play — the value a book is built from
//!
//! The knob layer's single source. A build receives one value and threads
//! `&Agreements` to everything that reads a knob, instead of readers consulting
//! ambient thread state.
//!
//! That join is the point. Four readers must agree about what we play —
//! [`american_book`],
//! [`instinct`][crate::bidding::instinct()],
//! [`ConventionCard::capture`][crate::bidding::features::ConventionCard::capture]
//! and the [`ReadingProfile`] — and
//! until this value existed nothing but call-site discipline made them. Two defects were paid
//! for by that gap: the forced rail froze into a process-wide `LazyLock` built
//! by whichever system came first, and a card disclosed rows the rules were not
//! playing. Both become unrepresentable once one capture feeds all four.
//!
//! # Layout
//!
//! One field per area of the system — `competition`, `defense`, `notrump`,
//! `opening`, `response`, `rebid`, `game_force`, `instinct` — plus `decision`.
//! No field appears twice; that is the "one knob, one home" invariant, and
//! `no_knob_lives_in_two_homes` enforces it by scanning this source.
//!
//! `decision` holds the settings read **per decision**, at classify time,
//! rather than while the books are built.
//! It is split out only because it is the snapshot a
//! [`Partnership`] pins at
//! [`System::bind`], so a partnership decides
//! identically on any thread; the eight build-time areas are baked into the
//! rules a build returns and need no such pin.  A setting read at *both* times
//! lives in `decision` and is read from there at build time too.

use super::american::{
    Competitive4333, DoubleShape, DoubleStyle, FreeBidStyle, LebensohlStyle, MultiStopperAsk,
    NegativeDoubleShape, NotrumpShape, SizeAskEight, TakeoutSupport, TwoOverOneGate, WeakTwoEval,
    XxMajorFirst,
};
use super::context::DecisionProfile;

/// The competitive book's build-time knobs
///
/// Each field is one build-time setting; *derived* readings
/// (`free_bids_engaged`, the natural-floor pair) stay functions of the module
/// that owns them rather than becoming fields, so the "one knob, one home"
/// invariant stays explicit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CompetitionKnobs {
    // --- competition/cue_raise.rs
    /// Answer partner's cue-raise of their major overcall
    ///
    /// **Default on** (`--no-ns-cue-raise-answer` in `bba-gen` for the off
    /// arm).  Without it the cue-raise (`1M (ovc) cue -`) falls through to the
    /// keyless floor, which cannot act on a bid whose *named* suit (the cue)
    /// differs from its *shown* suit (the major), so opener passes and the
    /// cuebid is left in as the contract.
    pub cue_raise_answer: bool,
    /// Answer partner's cue-raise of their minor overcall
    ///
    /// The minor twin of [`cue_raise_answer`][Self::cue_raise_answer]
    /// (`1m (ovc) cue -`), kept as its own cell so the A/B can isolate the
    /// minor contribution over the already-shipped major answer.  **Default
    /// on** (`--no-ns-cue-minor-raise-answer` in `bba-gen` for the off arm).
    pub cue_minor_raise_answer: bool,
    // --- competition/modern_answer.rs
    /// Opener's authored answer to the Modern negative double of a one-level
    /// major overcall (`1m (1♥) X -`, `1m (1♠) X -`)
    ///
    /// **Default on** — shipped 2026-10-03, won 4/4 cells vs BBA (plain
    /// +0.0019 / +0.0023, PD +0.0059 / +0.0065 IMPs/board, none / both).
    /// Off, the instinct floor answers, reading the double as game values: `4M` on any fit from 11 points, `3NT` on 13
    /// with a stopper, and a penalty pass with four of their suit.  Anchor
    /// `46d0dc14` vs BBA, per 409,600 boards: 507 rows, −1,323 plain / −2,726
    /// PD.  On, the table raises by strength (`1♠`/`2M`/`3M`/`4M`), completes
    /// the major on three, bids `1NT` 12–14 / `2NT` 18–19 with a stopper,
    /// rebids a long minor, and never passes.  Only under
    /// [`NegativeDoubleShape::Modern`].
    /// `bba-gen --no-ns-modern-double-answer` for the off arm.
    pub modern_double_answer: bool,
    /// The same table at the both-majors double `1♣ (1♦) X -`, and the
    /// doubler's second turn over it
    ///
    /// **Default on** — shipped 2026-10-03, plain wash / PD win in both cells
    /// vs BBA (plain +0.0002 / +0.0002, PD +0.0007 / +0.0008 IMPs/board, none
    /// / both; 56 fired per 204,800).  Off, the floor answers: `4♠`/`4♥` on
    /// minimum fits and `3NT` on 13; over its answers the doubler raised `2♠`
    /// to `3♠` on 7 HCP and bid notrump with no diamond stopper.  On, opener
    /// raises a four-card major by strength (`2M`/`3M`/`4M`, spades on a 4-4
    /// tie), completes the cheaper major on three, bids `1NT` 12–14 / `2NT`
    /// 18–19 with a diamond stopper, `2♣` on five clubs, and never passes;
    /// the doubler signs off, invites or bids game over `1M`/`2M`/`1NT`/`2♣`.
    /// Only under [`NegativeDoubleShape::Modern`].
    /// `bba-gen --no-ns-modern-double-both-majors` for the off arm.
    pub modern_double_both_majors: bool,
    /// Responder's double when the overcall is the other major — `1♥ (1♠)`,
    /// `1♥ (2♠)`, `1♠ (2♥)` — as a takeout for the minors
    ///
    /// **Default on** — shipped 2026-11-09, won 2/2 vs BBA (plain +0.0219 /
    /// +0.0241, PD +0.0284 / +0.0284 IMPs per accepted board, none / both;
    /// density 0.0974, 5,766 / 5,892 fired per 409,600 accepted).  Off, the
    /// double keeps its shape from the opening alone: four-plus of *their*
    /// suit, 8+ HCP.  On, 3+♣ 3+♦, ≤2 in opener's suit, ≤4 of theirs, 7+ HCP
    /// over `(1♠)` and 10+ at the two level (BBA's book), with opener's
    /// answers, the doubler's second turn and the contested tails authored.
    /// Five-plus of their suit passes.
    /// `bba-gen --no-ns-other-major-takeout-double` for the off arm.
    pub other_major_takeout_double: bool,
    /// Bid (not merely recognize) the delayed cue — 2NT relay, then their suit
    ///
    /// Larry Cohen's fast-denies / slow-shows, adapted to our Transfer
    /// Lebensohl: the *direct* cue of their suit denies a stopper, while a
    /// *delayed* cue (relay through `2NT`, then their suit) is Stayman *with* a
    /// stopper.  It also denies a 5-card unbid major (Smolen / Leaping Michaels
    /// handle those).  Only the single-unbid-major contexts — over `(2♥)` and
    /// `(2♠)` — are affected.  **Off by default**, gated for A/B measurement.
    pub delayed_cue: bool,
    // --- competition/free_bids.rs
    /// Author the free bids directly, rather than only as a negative-double outlet
    ///
    /// Responder's natural free bids over an overcall: 1-level new suit 5+ &
    /// 6+, 2-level non-jump 5+ & 10+, `1NT` 6–10 / `2NT` 11–12 with a stopper.
    /// **Default off** as a *direct* toggle (`--ns-free-bids` in `bba-gen` for
    /// the on arm), but the shipped [`NegativeDoubleShape::Modern`] shape
    /// implies them (with opener's forcing answers) — the default system plays
    /// free bids.
    pub free_bids: bool,
    /// Minimum points/HCP for the 1-level free bids
    ///
    /// Gates the 1-level free *suit* bids (new-suit 5+, plus the Sputnik
    /// natural 4+ majors).  **Default 6** — the shipped floor
    /// (`--ns-free-bid-floor` in `bba-gen`).  The vul-PD leak of the whole
    /// free-bid family lives here; raising it trims that leak — sweep to 8+ and
    /// re-measure.  The free `1NT` has its own floor
    /// ([`free_1nt_floor`][Self::free_1nt_floor]): a forcing suit bid finds a
    /// fit cheaply and is safe light, a limited non-forcing `1NT` is not.
    pub free_bid_floor: u8,
    /// Minimum HCP for the free `1NT`, decoupled from the suit floor
    ///
    /// The free `1NT` of `1X (1Y) 1NT` is a limited, non-forcing commitment to
    /// notrump values; raising this trims light `1NT`s without touching the
    /// forcing 1-level suit bids.  **Default 6**
    /// (`--ns-free-1nt-floor` in `bba-gen`) — byte-identical to the historical
    /// value shared with [`free_bid_floor`][Self::free_bid_floor].
    pub free_1nt_floor: u8,
    /// Require a quality suit for a free bid
    ///
    /// On, a *vulnerable* 1-level free bid demands two of the top three honors
    /// in the bid suit and the free `1NT` is not authored vulnerable;
    /// non-vulnerable rules and the 2-level/`2NT` free bids are unchanged.  The
    /// P3b′ floor sweep named the family's vulnerable leak as plain-DD-visible
    /// and strength-independent — a suit-quality gate, not a floor.  **Default
    /// off** while the A/B runs (`--ns-free-bid-quality` in `bba-gen` for the
    /// on arm).
    pub free_bid_quality: bool,
    /// Whether a free bid is forcing, one-round forcing, or a transfer
    ///
    /// The **2-level** free-bid style — [`FreeBidStyle::Forcing`] (the shipped
    /// default), classic negative free bids, or Cachalot-style transfers.  The
    /// 1-level free bids stay forcing in every style.  `--ns-free-bid-style` in
    /// `bba-gen` for the other arms.
    pub free_bid_style: FreeBidStyle,
    // --- competition/high_overcall.rs
    /// Author responder's structure over their jump / 3-level overcalls
    ///
    /// Covers `2NT < bid ≤ 3♠`, where responder has one round and no room: the
    /// shipped direct-seat package stops at `2♠` (one exact table per overcall
    /// through there, plus their `1NT`) and everything higher falls to the
    /// floor.  **Default off** while the A/B runs (`--ns-high-overcall` in
    /// `bba-gen` for the on arm).
    pub high_overcall_responses: bool,
    // --- competition/nt_high_overcall.rs
    /// Author responder's structure over their three-level overcall of our `1NT`
    ///
    /// The `(3♣)`–`(3♠)` lane, floor-only before this and the 1NT census's top
    /// loser (`docs/one-notrump-competitive.md` §N3): responder's forcing
    /// three-level suit, the four-level natural bids, the takeout `X`, `3NT`,
    /// and opener's one answer to each.  Their calls there are natural
    /// seven-card preempts, so this is an ordinary competitive scheme, not a
    /// counter-defense.  **Shipped default-on 2026-08-18** — owned plain
    /// **+0.0021/+0.0029 IMPs/board** (NV/vul, both CI-clear) with perfect
    /// defense +0.0008/+0.0018 and single-dummy agreeing in sign on all four
    /// cells; `--ns-nt-high-overcall false` for the pre-ship arm.
    pub nt_high_overcall_responses: bool,
    /// Require a stopper for responder's direct `3NT` over their *three-level*
    /// overcall of our `1NT`
    ///
    /// The three-level table's own copy of
    /// [`direct_3nt_stopper`][Self::direct_3nt_stopper], which it cannot share:
    /// the paired arm that dropped the shared bit won this lane
    /// (**+2.20/+1.62 plain IMPs per fired**, perfect defense +0.66/+0.38) and
    /// lost the *other* lane it also governs — advancing partner's takeout
    /// double of a weak two, where `2M X - 3NT` came in at **−1.23/−1.92 PD per
    /// fired**.  Its own arm then confirmed it: **default `false` since
    /// 2026-08-18** — responder's direct `3NT` over a three-level preempt needs
    /// no stopper of its own, because partner opened `1NT`.  Pooled over two
    /// seeds (460,800 bd/vul), plain **+0.00065 ±0.00036** NV / **+0.00052
    /// ±0.00047** vul and perfect defense **+0.00043 ±0.00041** / +0.00016
    /// ±0.00053, with `probe-divergence --gate-opener ours` passing at **0
    /// foreign** on all four seed × vulnerability cells.  Pass
    /// `--ns-nt-high-overcall-3nt-stopper true` for the pre-flip arm.
    pub nt_high_overcall_3nt_stopper: bool,
    /// Play transfers over their `(3♣)` overcall of our `1NT`
    ///
    /// The minority expert treatment of "systems on over `3♣`" — the one
    /// three-level overcall that leaves steps below `3NT`: `3♦`/`3♥` transfer
    /// to the majors (INV+, completed at game), `3♠` to 6+ diamonds (GF;
    /// `3NT` with a club stopper, otherwise `5♦`).  Rides on
    /// [`nt_high_overcall_responses`][Self::nt_high_overcall_responses] and
    /// does nothing without it.  BBA plays all three naturally
    /// (`docs/ai-bidder/bba-1nt-counter-defense.md`), so the arm is judged on
    /// its own merit.  **Measured wash; default off**
    /// (`--ns-nt-3c-transfers` in `bba-gen`).
    pub nt_3c_transfers: bool,
    /// Opener answers the takeout double in the shown major at its **cheapest
    /// legal** level, even when that is the four level
    ///
    /// Only their `(3♠)` has such a level: hearts sit *below* their suit, so
    /// `nt_answer_double`'s cheap `3M` rung does not exist there and the ladder
    /// runs `4♥` (four hearts **and** 17+ points), `3NT` on one stopper, then
    /// the three-card tolerance.  Opener with four hearts and 15–16 therefore
    /// answers `3NT` and buries the 4-4 fit responder's double promised — the
    /// `(3♠) X - 3NT` cell is 20 boards and −94 plain / −123 PD on the
    /// fresh-seed anchor, N3's largest single loss
    /// (`docs/one-notrump-competitive.md` §N3).  This knob adds the one missing
    /// rung, `4♥` at 140 with four hearts, above `3NT`.  Rides on
    /// [`nt_high_overcall_responses`][Self::nt_high_overcall_responses].
    ///
    /// **Shipped default-on 2026-08-19**: seed `1787145997`, 716,800
    /// bd/arm/vulnerability under `--filter-preempt`, plain **+0.0018 ±0.0007**
    /// NV / **+0.0032 ±0.0009** vulnerable and perfect defense **+0.0034
    /// ±0.0008** / **+0.0062 ±0.0011** — four of four CI-clear, +1.14/+2.18 and
    /// +1.69/+3.32 IMPs per fired, sd-lead positive in all four cells, and
    /// `probe-divergence --gate-opener ours` at 0 foreign of 1103 / 1340.  Pass
    /// `--ns-nt-high-overcall-x-major-at-four false` in `bba-gen` for the
    /// pre-ship arm.
    pub nt_high_overcall_x_major_at_four: bool,
    /// Opener may **leave in** responder's takeout double of their three-level
    /// overcall
    ///
    /// The double is takeout, so passing it converts it to penalty.  Probed
    /// 2026-08-19: BBA's advancer sits for that double on **88%** of hands over
    /// a minor preempt and ~50% over a major, and its preemptor never bids
    /// again (`docs/ai-bidder/bba-1nt-counter-defense.md`), so the leave-in
    /// really does buy a doubled contract.  Priced above `3NT` and below the
    /// four-card-major rungs: a fit is still bid, a stopperless punt is not.
    /// Rides on
    /// [`nt_high_overcall_responses`][Self::nt_high_overcall_responses].
    ///
    /// **v1 — `top_honors(their suit, ..=1)` — measured 2026-08-19 and
    /// REFUTED.**  That gate passed on at most one of A/K/Q in their suit, i.e.
    /// on essentially every no-major hand, and read: double dummy split by
    /// vulnerability (plain **−0.0048 ±0.0019** NV, **+0.0072 ±0.0026**
    /// vulnerable; perfect defense +0.0078 ±0.0021 / +0.0295 ±0.0028) while the
    /// **sd-lead** tie-breaker was CI-clear negative in all four cells
    /// (−0.0263/−0.0184 NV, −0.0257/−0.0099 vulnerable — **−1.75 to −2.06 IMPs
    /// per fired**).  The PD-only half is the doubling artifact
    /// `docs/measurement.md` names: with 15-17 opposite a takeout double's 8+
    /// we hold 23+ and belong in game, not defending a doubled three-level
    /// partscore for +200.
    ///
    /// **v2 (this gate) — `len(their suit, 4..)`, measured 2026-08-20 and
    /// SHIPPED DEFAULT-ON.**  v1's refutation says the *absence of a stopper*
    /// is not a reason to defend; it says nothing about the hand that can
    /// actually beat them.  The gate is now **trump tricks**: four cards in a
    /// suit they have shown seven of.  Round 7
    /// (`docs/one-notrump-competitive.md` §N3) is CI-clear positive in **all
    /// eight cells** — plain **+0.0071 ±0.0009** NV / **+0.0104 ±0.0012**
    /// vulnerable (+2.38 / +3.41 IMPs per fired), PD +0.0085 / +0.0125, sd-lead
    /// +0.0017 / +0.0025 and +0.0025 / +0.0038 — against v1's CI-clear sd
    /// *loss* in all four.  Isolation is clean: **0 foreign boards** at both
    /// vulnerabilities.  It fires on ~0.30% of `--filter-preempt` boards.
    ///
    /// The strongest cells are `len4+` with **two or more** of A/K/Q in their
    /// suit (+4.21 / +4.63 plain per fired) — the cell v1's `top_honors(..=1)`
    /// gate structurally excluded, so no earlier measurement could see it.
    /// That resolves the apparent contradiction with
    /// [`nt_high_overcall_x_leave_in_three`][Self::nt_high_overcall_x_leave_in_three]:
    /// at *three* cards an honor in their suit is the stopper that makes `3NT`
    /// playable, so passing spends a real game; at *four* they cannot run the
    /// suit against us anyway, so the same honors are pure defensive tricks.
    pub nt_high_overcall_x_leave_in: bool,
    /// Extend the leave-in to three cards headed by two of the top three
    ///
    /// Adds `len(their suit, 3..=3) & top_honors(their suit, 2..)` to
    /// [`nt_high_overcall_x_leave_in`][Self::nt_high_overcall_x_leave_in]'s
    /// gate, making it the full candidate the v2 plan proposed.  Inert unless
    /// that knob is on, and it stays a **separate** knob because the evidence
    /// points the other way: the re-slice of v1's dumps shows that at fixed
    /// length every measured honor step in their suit *costs* — `len3 hon0`
    /// reads +0.62 / +1.85 plain IMPs per fired against `len3 hon1`'s −0.75 /
    /// +0.37, and `len2` repeats it (+0.15 / +0.88 against −1.05 / −0.46).
    ///
    /// `hon2+` was never passed by v1's `top_honors(..=1)` gate, so it is
    /// genuinely unmeasured rather than refuted — but the extrapolation makes
    /// this the *worst* three-card cell, not the best.  The mechanism is
    /// [`stopper_in_their_suits`][crate::bidding::constraint::stopper_in_their_suits]:
    /// at three cards an A/K/Q in their suit **is** the stopper, so honors
    /// there mark the boards where the `3NT` we are giving up was a real
    /// stopper-backed game rather than a punt.  Bundling this into the length
    /// gate would let a win ship the bad half and a loss bury the good one,
    /// hence the split.
    ///
    /// **Measured 2026-08-20 and REFUTED; kept opt-in.**  Round 7 priced it in
    /// isolation against the shipped length gate: sd-lead plain **−0.0041
    /// ±0.0007** NV / **−0.0054 ±0.0009** vulnerable (**−2.44 / −2.99 IMPs per
    /// fired** — v1's own headline magnitude, reproduced on fresh seeds), with
    /// double dummy a graze-zero loss NV (−0.405/fired) and a dead wash
    /// vulnerable (+0.012).  Its DD signature is `plain wash | PD win`
    /// (+0.0019 ±0.0009 vulnerable), which the standard decision table would
    /// ship — the domain addendum blocks it, because a double-dummy defender
    /// never misdefends the doubled contracts this knob creates.  Added to the
    /// length gate it *inverts the package*: `three` vs `base` is a CI-clear
    /// sd loss at both vulnerabilities where `length` vs `base` is a CI-clear
    /// win.  Retained as a single-dummy re-measure candidate.
    pub nt_high_overcall_x_leave_in_three: bool,
    /// No leave-in when we are unfavourable (we vulnerable, they not)
    ///
    /// Wraps [`nt_high_overcall_x_leave_in`][Self::nt_high_overcall_x_leave_in]'s
    /// `Pass` (and its `_three` extension) in
    /// [`except_at`][crate::bidding::constraint::except_at]`(WE, …)`, so
    /// at unfavourable opener answers the double from the pre-leave-in ladder:
    /// a doubled non-vulnerable three-level partscore pays +300/+500 against
    /// our vulnerable game.  The other three cells are byte-identical.
    ///
    /// **On by default — measured 2026-10-17** (`scripts/ab-nt-high-overcall.sh`
    /// `ROUND=11`, `SEED_BASE 1792236493237230273`, 2 400 000 boards at `ns`,
    /// byte-identical at the other three cells by preflight): plain DD
    /// −0.0002 ±0.0005 (non-inferior), sd-plain +0.0055 ±0.0005, SD-PD
    /// +0.0030 IMPs per board over the ungated leave-in; DD-PD −0.0031 is the
    /// double-blind column.  Built from the four-cell confirmation
    /// (docs/archive/research-method-review-closed.md §6), where at `ns` the
    /// leave-in read plain DD non-inferior but lost both sd-lead columns.
    pub nt_high_overcall_x_leave_in_unless_unfavourable: bool,
    // --- competition/lebensohl.rs
    /// Require a stopper for the direct `3NT` over their overcall
    ///
    /// **Default `true`** (status quo): responder's *direct* `3NT` over the
    /// overcall needs its own stopper in their suit.  With `false` a
    /// game-values hand bids `3NT` without a guaranteed stopper, leaning on
    /// opener's `1NT` for the stop — the A/B knob for "does direct `3NT` really
    /// need a stopper, or does `X` show it?".
    pub direct_3nt_stopper: bool,
    /// `(hcp_floor, points_floor)` on responder's weak natural 2-level escape
    ///
    /// The direct natural `2♦`/`2♥`/`2♠` over the overcall is the same weak
    /// 5-card-suit hand as the relay-then-correct sign-off (`2NT`→`3♣`→`3M`),
    /// one level lower — but with no floor it carries no strength gate and
    /// opener cannot raise it.  A non-zero floor makes the two symmetric: it
    /// gates the natural escape (an HCP floor *or* a total-points floor — being
    /// a level lower than the relay, the 2X floor can be lower or
    /// playing-strength oriented) and registers opener's sign-off raise over a
    /// natural *major* escape, so a maximum with a fit stretches to game.
    /// `(hcp, 0)` is an HCP floor, `(0, points)` a points floor, `(0, 0)` no
    /// floor.
    ///
    /// **Default `(5, 0)`** — a 5-HCP floor, with opener's game-raise.  A floor
    /// of any kind beats none by `+0.012`/`+0.016` IMPs/board (none/both), and
    /// — once `(2♣)` went systems-on, leaving the natural escape all *majors*
    /// (every one game-raisable, no raise-less minor) — `5` HCP beats the
    /// relay's `6` by `+2.5`/`+2.3` IMPs/divergent (none/both), all-positive.
    /// `4` HCP is too loose: the raises turn negative (overbidding).  One lower
    /// than the relay's `6`, matching the 2X sitting one level lower.
    pub natural_floor: (u8, u8),
    /// The floor on the weak `2NT` relay to `3♣`, as `(hcp, points)` like
    /// [`Self::natural_floor`]
    ///
    /// **Default `(6, 0)`**, the PD-distilled 6-HCP floor (see
    /// `lebensohl_relay_shape`).  Strawberry sweeps it opposite its 17+
    /// opener (`scripts/ab-strawberry-outlets.sh`).
    pub relay_floor: (u8, u8),
    /// Which Lebensohl package the competitive book carries
    ///
    /// Section 5 of the competitive book; default [`LebensohlStyle::Transfer`].
    pub lebensohl_style: LebensohlStyle,
    /// Let a maximum 1NT opener stretch responder's weak relay sign-off in a
    /// major to game (`1NT (2♠) 2NT - 3♣ - 3♥ -` → `4♥`), at a combined
    /// target `(white, red)`
    ///
    /// Opener raises when its points plus the relay's 6-HCP floor reach the
    /// target with three trumps, one point less per trump beyond three.
    /// `None`: opener passes every sign-off.
    ///
    /// **`Some((24, 23))` by default since 2026-10-16** (0.10.0 shipped
    /// `23` at both colours on one seed's "positive in every cell", no CI).
    /// Re-measured, `23` against off read plain DD win | PD loss on two seeds
    /// (`scripts/ab-lebensohl-signoff-raise.sh`): white, PD −0.71 and −0.82
    /// IMPs per fired board.  `scripts/ab-lebensohl-signoff-target.sh`
    /// (fresh seed, 384k `--filter-lebensohl-raise` boards per arm per
    /// vulnerability), `24` against `23`, IMPs per fired, white/red: plain
    /// +0.18/**−0.85**, PD +1.33/+0.80, SD-PD +0.37/−0.48.  White is
    /// non-inferior | win, so `24` ships there, and against off it is win |
    /// non-inferior with SD-PD a win.  Red is PD's loss | win artifact row, so
    /// red keeps `23`: win | non-inferior against off on both seeds, SD-PD a
    /// win, a recorded trade-off
    /// (docs/archive/research-method-review-closed.md § Issue #9).
    /// Both seeds drew balanced openers only; a third, widened to the
    /// 5m422/6m322 1NT openers, confirmed both colours.
    pub lebensohl_signoff_raise: Option<(u8, u8)>,
    /// Add the game-forcing minor cues to the Landy counter (N1b)
    ///
    /// `2♥` = GF 5+ clubs, `2♠` = GF 5+ diamonds — cues of their shown majors
    /// naming the corresponding unshown minor (Cohen's counter-majors scheme;
    /// the Unusual-vs-Unusual cue shape with the raise half re-spent on the
    /// notrump ladder).  The full skeleton on top of the counter-defense that
    /// [`TheirDisclosures::two_clubs_landy`] engages: the cues carry *every*
    /// GF minor one-suiter (six-carders included) and the direct `3♣`/`3♦`
    /// flip to natural weak escapes, as in the Michaels twin
    /// (`uvu_over_minors`).  This one *is* our choice — given their `2♣` is
    /// Landy, which counter structure we play is an agreement — so it stays a
    /// knob while the Landy fact itself lives in the disclosure channel.
    ///
    /// **Off by default** — measured 2026-08-14 (the third arm of
    /// `scripts/ab-landy-counter.sh`): wash in all six cells, leaning
    /// negative, so the base counter ships without it.  No effect while
    /// their `2♣` is undeclared or natural.
    pub defense_2c_landy_cues: bool,
    /// Re-rung the Landy counter's minors around a club transfer (N1c)
    ///
    /// Implies [`Self::defense_2c_landy_cues`] — the `2♥`/`2♠` cues are kept
    /// verbatim — and re-spends the two rungs below them on the evidence
    /// `probe-divergence` extracted from N1b's aggregate wash:
    ///
    /// - `2NT` = **transfer to clubs**, weak 6+.  N1b's weak `3♣` was the
    ///   package's biggest earner, and their `2♣` is artificial, so clubs are
    ///   ours to transfer into — one level cheaper, and right-sided into the
    ///   `1NT` opener's hand.  The natural `2NT` invite it replaces is already
    ///   all but dead: the values double outranks it on every 8+ hcp hand.
    /// - `3♣`/`3♦` = **invitational**, 6+.  N1b's weak `3♦` measured negative
    ///   and was redundant with the weak `2♦` below it, so the whole rung is
    ///   re-spent on the invitational six-carder the cue handles clumsily.
    /// - `4♣`/`4♦` over opener's minimum rebids = a slam try on the six-card
    ///   source of tricks, which the cue skeleton had no rung for.
    ///
    /// **Default on since 2026-08-14**, as part of the N1c+N1d/e/f stack: the
    /// stack vs the base counter measured plain-DD **win** + PD **win** pooled
    /// over two seeds (460.8k bd/vul; NV plain +0.00068 ±0.00062, vul plain
    /// +0.00085 ±0.00072 / PD +0.00100 ±0.00087, every SD cell positive) —
    /// the decision table's `win | win` row.  No effect while their `2♣` is
    /// undeclared or natural, so the default *system* is unchanged; the arm
    /// engages exactly where the disclosure does.
    pub defense_2c_landy_transfer: bool,
    /// Raise the Landy cues' floor from `points(8..)` to `points(10..)` (N1d)
    ///
    /// Implies [`Self::defense_2c_landy_transfer`].  The per-bid decomposition
    /// of N1c against the shipped counter found the cue poaching the values
    /// double: at `points(8..)` and weight 173/172 against the double's 145,
    /// the cue takes **every** 8+ point hand with a five-card minor, and every
    /// hand that migrated `X` → cue measured −0.92 PD NV / −2.53 PD vul per
    /// fired board.  The floor returns the 8-9 five-card-minor hands to the
    /// double; sub-8-hcp shapely hands fall to `2♦`/the transfer/Pass, which is
    /// where a values double's doctrine wants them.
    ///
    /// **Default on since 2026-08-14.**  The increment alone measured plain
    /// wash + PD CI-clear win at both vulnerabilities (d↔xfer, 230.4k bd/vul:
    /// PD +0.0009 ±0.0008 NV / +0.0015 ±0.0009 vul; our-opened subset
    /// stronger still), the cue→X migration carrying +2.0…+5.1 PD per fired —
    /// the poached-double rows reversed, exactly as the per-bid decomposition
    /// predicted.  No effect while their `2♣` is undeclared or natural.
    ///
    /// **Settled — do not probe this floor again.**  N1h and N1i both lowered
    /// it (to 9 on `points`, then to 9 on `hcp`) and both measured the
    /// `cue ← X` migration negative (−1.80, then −2.96/−4.04 PD per fired).
    /// Three experiments, two directions, one answer.
    pub defense_2c_landy_cue_floor: bool,
    /// Price the Landy counter's minor rungs one point lower (N1h)
    ///
    /// Implies [`Self::defense_2c_landy_transfer`].  The `2♥`/`2♠` cues drop
    /// from [`Self::defense_2c_landy_cue_floor`]'s `points(10..)` to
    /// `points(9..)`, and the `3♣`/`3♦` invitational six-carders from
    /// `points(8..=9)` to `points(7..=8)` — the whole band, so the 9-count
    /// six-carder falls to the cue rather than overlapping it.  The floor
    /// arithmetic subtracts from whichever cue floor is in force, so the two
    /// knobs compose.
    ///
    /// **Measured 2026-08-15, REFUTED, opt-in** (`plain wash | PD loss`, vul
    /// PD −0.00081 ±0.00074 over three seeds).  Its `cue ← X` migration cost
    /// −1.80 PD per fired across 96 boards — N1d's win run backwards.  See
    /// `docs/one-notrump-competitive.md` §N1h/N1i for the full decompose; the
    /// lane is closed.
    pub defense_2c_landy_low_minors: bool,
    /// Grade the Landy counter's minor rungs on **`hcp`**, not `points` (N1i)
    ///
    /// Implies [`Self::defense_2c_landy_transfer`] and supersedes
    /// [`Self::defense_2c_landy_low_minors`] on every rung it touches.  The
    /// minor structure is re-cut on the scale the values `X` already uses,
    /// into three non-overlapping bands: cue `hcp(9..)`, `3♣`/`3♦`
    /// `hcp(7..=8)`, weak `2♦` and the `2NT` club transfer `hcp(..=6)`.  The
    /// motive was that every rung competing with the double floored on
    /// `points`, so shape alone could pull a hand off it.
    ///
    /// **Measured 2026-08-15, REFUTED, opt-in** (no CI-clear cell, all eight
    /// leaning negative).  Notable: the 7-8 hcp five-card-diamond hand it
    /// drops from the weak `2♦` reaches neither rung and passes, and that
    /// `2♦ → Pass` row was the largest *positive* in either arm (+2.40 PD per
    /// fired over 52 boards, per-seed +4.50/+1.33/−1.09 — a lead, not a
    /// result).  See `docs/one-notrump-competitive.md` §N1h/N1i; the lane is
    /// closed.
    pub defense_2c_landy_hcp_rungs: bool,
    /// Answer a Landy cue in notrump on doubleton support (N1e)
    ///
    /// Implies [`Self::defense_2c_landy_transfer`].  The base
    /// `landy_cue_answer` catch-all raises the cue's minor on **two** — by
    /// design ("opener is balanced, so it never lands on fewer than two") —
    /// and the fit forensic priced the resulting 5-2 finals at −10.0/−8.2 PD
    /// per fired board (docs/one-notrump-competitive.md, the fit forensic).
    /// With this on, the notrump rungs take doubleton hands at both strength
    /// levels — `3NT`/`2NT` become *(both majors stopped, or ≤2-card
    /// support)*, keeping level-as-strength — and every raise and ask
    /// therefore promises 3+.  A stopper is only guaranteed when opener also
    /// holds a fit; responder places the final contract knowing which.
    ///
    /// **Default on since 2026-08-14**, riding the stack's `win | win`
    /// verdict.  Its own increment was a 1-3 board wash after the cue floor
    /// (N1d already removes most doubleton-raise cues), shipped on the
    /// naturalness tiebreak: raises promising 3+ support is the established
    /// doctrine, and the alternative was a priced −10.0/−8.2 PD per fired
    /// 5-2.  No effect while their `2♣` is undeclared or natural.
    pub defense_2c_landy_fit_answers: bool,
    /// Author the Landy counter's interfered tails (N1f)
    ///
    /// Implies [`Self::defense_2c_landy_transfer`].  Every registered suffix
    /// of the counter ends in `-`, so an opponent call over a cue or an ask
    /// drops the auction to a floor with no forcing channel — the priced
    /// interference hole (−4.68 PD/fired vul; a doubled ask passed out in
    /// `3♥x`; the floor bidding 3-5 card majors at the four level for
    /// −14…−18).  With this on: their `X` of a cue or an ask is stripped by
    /// the systems-on rebase (it takes no room, so the whole clean subtree
    /// answers verbatim), their raise over a cue gets opener's compressed
    /// answer (`landy_cue_overcalled`), and the doubled club transfer is
    /// still completed.
    ///
    /// **Default on since 2026-08-14**, riding the stack's `win | win`
    /// verdict; its own increment (17/11 fired) is a wash, shipped as
    /// convention-completion — the iron rule's interfered tails, whose
    /// absence was priced at −4.68 PD/fired vul.  Known residue: their
    /// *second* call (a re-raise over opener's answer) still drops to the
    /// floor, which can bid a phantom major one level deeper on freak boards;
    /// that fix is floor discipline, not more nodes.  No effect while their
    /// `2♣` is undeclared or natural.
    pub defense_2c_landy_competition: bool,
    /// Play the BBA-ladder Landy counter (N1j) — the anchor-aligned table
    ///
    /// Re-shapes responder's whole table over their Landy `2♣` to the
    /// structure BBA itself plays as a 1NT opener facing Landy
    /// (`docs/ai-bidder/bba-1nt-counter-defense.md`): the notrump ladder plus
    /// **wide** forced minor transfers (`2NT`→♣ 6+, `3♣`→♦ 6+, weak sign-off
    /// through game force), with the one-minor cues and the INV `3♣`/`3♦`
    /// rungs deleted.  Two deliberate deviations, both evidence-backed: the
    /// values `X` stays byte-identical (BBA never doubles Landy; three
    /// experiments defended the row), and a low-frequency game-forcing
    /// both-minors family occupies the cues' former slots — `2♥`/`2♠` = 4+♦
    /// 4+♣ with exactly a doubleton in the bid major (2-2 bids `2♥`, so `2♠`
    /// promises three hearts), `3♥`/`3♠` = the same hand with 0-1 there.
    /// Opener answers a takeout/splinter in notrump with the bid (short)
    /// major stopped or no four-card minor, else picks a minor.
    ///
    /// When on, the N1b–N1i structure knobs ([`Self::defense_2c_landy_cues`]
    /// through [`Self::defense_2c_landy_hcp_rungs`]) are **inert** — this
    /// table replaces the one they modify.  No effect while their `2♣` is
    /// undeclared or natural.  **Default on since 2026-08-15**, at the
    /// non-inferiority gate its rationale set (structural alignment with the
    /// anchor rather than IMPs — a wash ships): pooled three seeds at 230.4k
    /// bd/vul, **all eight DD cells lean positive with zero CI-clear
    /// negatives** (plain +0.00083 ±0.00085 NV / +0.00080 ±0.00100 vul, PD
    /// +0.00083 / +0.00073), sd sign-agreed, and the `2M ← X` guard passed
    /// **vacuously** — not one hand left the values double for the takeout
    /// family, so the three-experiments finding stays untouched.  See
    /// `docs/one-notrump-competitive.md` §N1j.
    pub defense_2c_landy_bba: bool,
    /// Cap the BBA ladder's weak natural `2♦` at `hcp(..=6)` (N1j's 2♦ arm)
    ///
    /// Read only under [`Self::defense_2c_landy_bba`].  The N1i decompose's
    /// one positive lead was `2♦ → Pass` (+2.40 PD per fired over 52 boards,
    /// per-seed +4.50/+1.33/−1.09): the 7-9 point five-card-diamond escape
    /// may be worth less than passing.  This is that lead isolated — the
    /// shipped `points(..=9)` band narrows to `hcp(..=6)` and the dropped
    /// hands pass.  **Default on since 2026-08-15** — and on the *standard*
    /// gate, not the bundle's relaxed one: plain wash + PD CI-clear win at
    /// both vulnerabilities (NV +0.00037 ±0.00033, vul +0.00050 ±0.00035;
    /// +2.6 to +4.5 PD per fired), the isolation gate at **zero foreign
    /// boards**, and every divergence the predicted `2♦ → Pass` row.
    pub defense_2c_landy_weak_2d_cap: bool,
    // --- competition/negative_double.rs
    /// Which negative-double school the minor openings play
    ///
    /// The **minor** openings only — the major-opening double (4+ in the other
    /// major, 8+) is common to all three schools.
    ///
    /// **Default [`NegativeDoubleShape::Modern`]** — shipped default-on
    /// 2026-07-10 together with the forcing free-bid answers: plain +0.0213 NV
    /// / +0.0074 vul (CI>0), sd arbiter +0.42/+0.29 per divergent board (CI>0,
    /// sd>plain, disclosure-corrected); the vul-PD −0.026 is the
    /// perfect-defense doubling artifact on thin vul games.  Pass
    /// `--ns-negative-double-shape both-majors` in `bba-gen` for the old rule.
    pub negative_double_shape: NegativeDoubleShape,
    /// Author the Cachalot answers when the auction is contested
    ///
    /// Opener's raise of a Cachalot `X` transfer when LHO competes over it
    /// ([`NegativeDoubleShape::Cachalot`] only).  **Default on**; off restores
    /// the floored continuation for the A/B (`--no-ns-cachalot-contested-x` in
    /// `bba-gen`).
    pub cachalot_contested_x: bool,
    // --- competition/our_preempts.rs
    /// Author continuations when they contest our weak two
    ///
    /// Responder over their takeout double (business `XX`, systems-on Ogust)
    /// and over their overcall (Ogust-when-legal, values `X`, preemptive
    /// raises).  **Default off** while the A/B runs (`--ns-weak-two-comp` in
    /// `bba-gen` for the on arm).
    pub weak_two_competition: bool,
    /// Author continuations when they contest our strong two
    ///
    /// Our contested `2♣`: systems-on over their double, and over their
    /// overcall a natural-GF / values-`X` / waiting-pass structure backed by
    /// opener's forced reopening.  Without it responder's `X` falls to the
    /// floor's *takeout* reading — with a 22+ opener behind it.
    ///
    /// **Default on** — measured vs BBA 2/1 (204.8k boards/arm/vul): plain DD
    /// +1.86/+2.79 IMPs/fired NV/vul, perfect-defense +2.00/+2.93; all four
    /// cells' CIs exclude 0 (~0.05% fired).  `--no-ns-strong-two-comp` in
    /// `bba-gen` for the off arm.
    pub strong_two_competition: bool,
    // --- competition/over_our_*.rs
    /// Author continuations when they contest our `2NT` diamond transfer
    ///
    /// Opener's replies after they double or overcall `1NT - 2NT` (6+♦, or
    /// 5♦-4♣).  Only the Puppet scheme (the default) plays `2NT` as the diamond
    /// transfer, so the block no-ops under European, where `2NT` is the
    /// balanced size-ask.
    ///
    /// Their `(X)` is lead-directing diamonds; the double frees `Pass` to be
    /// the catch-all "no fit" call, which lets opener's `3♣` shed its
    /// uncontested relay-denies-a-fit meaning and become **natural** (4+♣,
    /// finding responder's 5♦-4♣ club fit): `3♦` = accept with a diamond fit
    /// (3+♦), `3♣` = no fit but 4+♣, `XX` = maximum values without a fit
    /// (penalty-oriented), `Pass` = minimum catch-all.  After a fit-showing
    /// `3♦`/`3♣` responder's rebids match the uncontested tree (strip the `X`
    /// to a Pass); after `Pass`/`XX` (no fit) responder always holds 5+♦ and
    /// signs off in `3♦`.  An overcall is handled naturally: `3♣` leaves room
    /// to complete `3♦` with a fit (else `X` = penalty, Pass = minimum); a
    /// higher overcall keeps `3NT` (max + stopper) / `X` (their suit) / Pass.
    ///
    /// **On by default** (off-switch `--no-ns-comp-over-diamond-transfer` in
    /// `bba-gen`): a paired A/B vs BBA over 1 000 000 `--filter-1nt` boards
    /// (410 fired, 0.04 %) measured a plain-DD **wash** (+0.24 IMPs/board it
    /// fires on, CI straddling 0) and a clear perfect-defense gain (+3.40 PD).
    /// Unlike the `2♠` minor (which won on *both* scorers), the honest-DD
    /// signal is a wash — but it never *loses* on plain DD, and the PD gain is
    /// real value the day the opponents punish the floor's
    /// `X`-then-pull-to-`3NT` overreach, so it ships on.
    pub competition_over_diamond_transfer: bool,
    /// Responder is captain after they overcall our `2NT` diamond transfer
    /// above `3♣`
    ///
    /// A sub-knob of [`competition_over_diamond_transfer`][Self::competition_over_diamond_transfer]
    /// (inert without it).  The shipped table lets opener bid `3NT` with 17+
    /// and a stopper over `1NT - 2NT (3♦/3♥/3♠)` — "to play" opposite a
    /// transfer that is uncapped *downwards*, so a 3-count responder sits in
    /// `3NT` — and leaves responder's answer to opener's penalty `X`
    /// unauthored, where the floor pulls a weak diamond hand to `3NT`.  Both
    /// were every worst board of the 2026-10-15 #7 re-measure (loss inside δ,
    /// −1.3 to −9.3 IMPs per fired board).  On: the `3NT` rung is gone, opener
    /// only doubles (4+ in their suit, penalty) or passes, and over the `X`
    /// responder passes (the default: opener holds their suit) or pulls to
    /// `4♦` with six diamonds and at most one card in their suit, which opener
    /// passes.  Responder after opener's pass stays with the floor, as today.
    ///
    /// **On by default** (shipped 2026-10-15 on a three-arm A/B: win | win
    /// over the old table, non-inferior | non-inferior over the package off;
    /// `--no-ns-diamond-transfer-captain` in `bba-gen` is the off arm).
    pub diamond_transfer_responder_captain: bool,
    /// Author continuations when they contest our Jacoby transfer
    ///
    /// Over a `(X)` opener completes the transfer with three-card support, jump
    /// super-accepts with four and a maximum, passes with a doubleton
    /// (declining — responder's `XX` then re-asks, forcing), or redoubles with
    /// the doubled transfer suit as its own.  Over an overcall opener
    /// super-accepts the major with a fit, doubles for cards, else passes.
    ///
    /// **Off by default** (`--ns-comp-over-transfer` in `bba-gen` for the on
    /// arm): unlike the contested `2♣` Stayman, which won +3.5 IMPs/fired, a
    /// paired A/B vs BBA over 640 000 boards found these continuations a DD
    /// **loss** (plain −0.94, PD −0.33 IMPs/board it fires on) — the
    /// super-accept and forcing re-ask drive us into failing contracts the
    /// floor's lower bids avoid.
    pub competition_over_transfer: bool,
    /// Author continuations when they contest our `2♠` minor transfer
    ///
    /// Opener's replies after they double or overcall the two-way `2♠`
    /// (clubs-or-balanced-invite) response.  Only the Puppet `2♠` — a club
    /// one-suiter *or* the balanced invite that asks opener's size — has a
    /// min/max answer to protect, so the block no-ops under the European
    /// pure-transfer scheme.
    ///
    /// Their `(X)` of `2♠` is lead-directing spades, so opener re-encodes its
    /// size-ask answer *and* a spade stopper across four calls: `2NT` = minimum
    /// **with** a stopper, `3♣` = maximum **with** one, `Pass` = minimum **no**
    /// stopper, `XX` = maximum **no** stopper.  After a stopper-showing bid
    /// responder's rebids match the uncontested tree (strip the `X` to a Pass);
    /// after a no-stopper reply responder signs off in `3♣` with clubs.  A
    /// `(2NT)`/`(3♣)` overcall (which steals the size-ask steps) keeps the
    /// signal alive — `3NT` = maximum + stopper, `X` = maximum no stopper, Pass
    /// = minimum; any higher overcall is systems-off (a `X` showing their suit,
    /// else Pass).
    ///
    /// **On by default** (off-switch `--no-ns-comp-over-minor-transfer`).  Like
    /// the contested `2♣` Stayman this is a **constructive** win: a paired A/B
    /// vs BBA over 640 000 boards measured **+4.80 IMPs/board it fires on** on
    /// plain double-dummy (+5.63 under perfect-defense — *higher*, so it is a
    /// sound contract-finding gain, not a doubling artifact), CI excluding 0.
    /// Rare (it fired on 0.03 %): BBA seldom contests our `2♠`.
    pub competition_over_minor_transfer: bool,
    /// Author continuations when they contest our Stayman
    ///
    /// Opener's replies after they double or overcall `1NT - 2♣`.  Over a `(X)`
    /// (lead-directing clubs) opener answers in the *pass-denies-stopper* coded
    /// scheme: a major or `2♦` promises a club stopper, Pass denies one, `XX`
    /// is business clubs; responder's `XX` after opener's pass re-asks Stayman
    /// (forcing).  Over a `(2♦)`/`(2♥)`/`(2♠)` overcall opener bids a 4-card
    /// major naturally if it outranks their suit, doubles for cards, else
    /// passes.
    ///
    /// **On by default** (off-switch `--no-ns-comp-over-stayman`); recorded in
    /// the Jacoby-transfer A/B as winning +3.5 IMPs/fired.
    pub competition_over_stayman: bool,
    // --- competition/over_their_double.rs
    /// Jordan/Truscott `2NT` over their takeout double
    ///
    /// The whole of responder's structure over their takeout double of our
    /// 1-suit opening: Jordan/Truscott `2NT`, the value redouble, the
    /// preemptive jump-raise flip, and weak non-forcing 2-level suits — with
    /// the shipped systems-on rebase surviving below it as the catch-all for
    /// every deeper continuation.
    ///
    /// **Default on** — the campaign's largest per-board win vs BBA 2/1 (204.8k
    /// boards/arm/vul): plain DD +0.0041/+0.0067 IMPs/board NV/vul,
    /// perfect-defense +0.0049/+0.0065; all four cells' CIs exclude 0
    /// (+0.5…+0.8 IMPs/fired, ~0.8% fired).  `--no-ns-jordan-truscott` in
    /// `bba-gen` for the off arm.
    pub jordan_truscott: bool,
    /// Responder's second turn after the weak new suit over their double —
    /// `1o (X) 2y - 3y -`, opener's 15+ raise
    ///
    /// Strong hands with no fit redouble, so the 2-level new suit is weak
    /// (6–9, five-plus) and the auction is not a 2/1 game force.  Off, the
    /// systems-on rebase replays the uncontested 2/1 tree, whose tables
    /// reject most of these hands (a Pass by accident) and offer an illegal
    /// `3♣` over `1♥ (X) 2♣ - 3♣ -`.  On, game on a maximum (`4♥` on 8+
    /// points, `3NT` on 8+ HCP over a minor), else pass.
    ///
    /// **Default on** — shipped 2026-10-04 on the naturalness tiebreak: vs
    /// BBA (seed 1791047769, 409,600 boards/arm/vul) the two arms bid every
    /// board identically — our side reached the node 5–6 times per vul,
    /// always on a minimum both arms pass.
    /// `bba-gen --no-ns-weak-new-suit-rebid` for the off arm.
    pub weak_new_suit_rebid: bool,
    /// Opener's strong hands over the weak new suit, `1o (X) 2y -`
    ///
    /// Off, opener raises on 15+ with four and otherwise passes — including
    /// 16+ hands with a six-card suit and balanced 18–19s.  On: `4M` on a
    /// six-card major and 18+ points, `3o` on a six-card suit and 16+, `3y`
    /// on three-card support and 17+, `2NT` on a balanced 18–19, with
    /// responder's natural answers (game on 8+, else pass).
    ///
    /// **Default on** — shipped 2026-10-04: vs BBA (seed 1791050732,
    /// 819,200 boards/arm/vul) plain +0.0002/+0.0003, PD +0.0003/+0.0003
    /// IMPs/board none/both, all four CIs > 0; +2.5…+3.0 IMPs/fired, 0.01%
    /// fired.  `bba-gen --no-ns-weak-new-suit-extras` for the off arm.
    pub weak_new_suit_extras: bool,
    /// Minimum length of responder's weak new suit at the two level over
    /// their double, `1o (X) 2y`
    ///
    /// At 5 the call is any five-card suit on 6–9 points; BBA's book wants
    /// six (`probe-bba-book --prefix "1♠ (X)"`), and reaches the call about
    /// a tenth as often.  At 6 the five-card hands fall through to the
    /// natural `1NT` (6–9 HCP) or pass.  The mirror pins 5, so the knob
    /// moves only boards we open.
    ///
    /// **Default 6** — shipped 2026-10-04: vs BBA (seed 1791055789, 819,200
    /// boards/arm/vul) plain +0.0006/+0.0008, PD +0.0009/+0.0011 IMPs/board
    /// none/both, all four CIs > 0; 0.08% fired.  Both replacement calls
    /// gain: `1NT` +0.7…+1.1 IMPs/fired, pass +0.6…+3.9.
    /// `bba-gen --ns-weak-new-suit-length 5` for the five-card arm
    /// (`scripts/ab-weak-new-suit-length.sh`).
    pub weak_new_suit_length: u8,
    /// Opener passes the natural `1NT` over their double with a balanced
    /// non-maximum, `1M (X) 1NT -`
    ///
    /// Responder's `1NT` is 6–9 and non-forcing, but the systems-on rebase
    /// replays `1M - 1NT`, the uncontested forcing notrump, so opener rebids
    /// a three-card minor on a balanced 12-count.  On: a balanced hand of
    /// at most 17 HCP passes; every other hand still rides the rebase
    /// (a six-card major rebids it, 18–19 bids `2NT`).  Over a minor the
    /// uncontested `1NT` is already non-forcing, so the knob moves only
    /// major openings.  The mirror pins it off.
    ///
    /// **Default on** — shipped 2026-10-04: vs BBA (seed 1791059766, 819,200
    /// boards/arm/vul) plain +0.0001/+0.0001, PD +0.0002/+0.0002 IMPs/board
    /// none/both, all four CIs > 0; 0.01% fired, +0.7…+1.8 IMPs/fired.
    /// `bba-gen --no-ns-doubled-notrump-pass` for the off arm
    /// (`scripts/ab-doubled-notrump-pass.sh`).
    pub doubled_notrump_pass: bool,
    /// Longest suit responder's natural `1NT` over their double may hold,
    /// `1o (X) 1NT`
    ///
    /// At 13 the call is any 6–9 HCP hand the rows above it decline; at 4 a
    /// five-card suit below opener's passes instead.  BBA has no natural
    /// `1NT` here (its `1NT` is a three-card raise) and passes those hands.
    /// The mirror pins 13.
    ///
    /// **Default 4** — shipped 2026-10-04: vs BBA (seed 1791062049, 819,200
    /// boards/arm/vul) plain −0.0001 ±0.0003 / +0.0006 ±0.0004, PD +0.0012
    /// ±0.0004 / +0.0023 ±0.0006 IMPs/board none/both; 0.10% fired.
    /// `bba-gen --ns-doubled-notrump-max-length 13` for the ungated arm
    /// (`scripts/ab-doubled-notrump-max-length.sh`).
    pub doubled_notrump_max_length: u8,
    /// Author answers to partner's redouble
    ///
    /// Opener's rebid over the value redouble, `1x (X) XX -`; a no-op unless
    /// [`jordan_truscott`][Self::jordan_truscott] is on, since that authors the
    /// redouble itself.  The authored node is pass-only — a long-suit minimum
    /// sits for the redoubled make, and a `2M` escape rung measured −11
    /// IMPs/fired before deletion.
    ///
    /// **Default on** (fix-vs-shipped, 1M boards/vul, 24.pdd 16.3M–18.3M: plain
    /// DD +0.0056 ± 0.0005 NV / +0.0078 ± 0.0007 vul, PD +0.0058/+0.0080,
    /// ≈ +11..+14 IMPs per divergent board).  Off, the systems-on rebase strips
    /// both the double and the redouble, so opener replays onto the uncontested
    /// tree with responder's shown 10+ unseen, and the floor blasts stopperless
    /// `3NT`s / thin games off shaped minimums — the point-count remnant's
    /// single worst per-board family (−16..−17 IMPs/board vulnerable).
    pub redouble_answer: bool,
    /// Rebase to systems-on when they double our splinter
    ///
    /// A splinter (`1M - double-jump`) is game-forcing, but the double reroutes
    /// opener's rebid to the competitive book, where — unauthored — it fell to
    /// the floor and *passed*, leaving the game force doubled at the four level
    /// (the anchor's Constructive/book/round-1 bucket #4 tail: our monster
    /// opener passing a doubled `4♣` splinter while the field bids `7♠`).  This
    /// rebases the double back onto the undisturbed splinter continuation (`4M`
    /// sign-off floor, RKCB with slam values).
    ///
    /// **Default on** — measured vs BBA 2/1 (204.8k bd/arm/vul, SEED_BASE
    /// 1783439089): plain DD +0.0059/+0.0079 IMPs/board NV/vul, perfect-defense
    /// +0.0059/+0.0079, all four CIs exclude 0, +15.4/+17.6 IMPs/fired (0.04%
    /// fired).  Off-switch `--no-ns-splinter-doubled`.
    pub splinter_doubled: bool,
    // --- competition/penalty_double.rs
    /// Whether a double of their overcall is takeout, optional, or penalty
    ///
    /// Default [`DoubleStyle::Optional`] (2-3 in their suit, 8+); the A/B
    /// verdict that ranks **Optional > Penalty > Takeout** is recorded on
    /// [`DoubleStyle`] itself.
    pub double_style: DoubleStyle,
    /// Opener may leave in responder's penalty double
    ///
    /// Opener sits for `1NT (2X) X -`, defending the doubled natural overcall,
    /// rather than letting the floor read `… X -` as a takeout advance and pull
    /// it — responder's penalty double promised the trumps.  Off restores the
    /// bare floor.
    ///
    /// **On by default**, but a no-op unless the active [`DoubleStyle`] is
    /// `Penalty`/`PenaltyLight`: this is the A/B knob for the "opener pulls
    /// responder's penalty double" leak, the book dual of the penalty latch.
    pub penalty_double_leave_in: bool,
    /// `(min_len, max_len, hcp_floor)` override on responder's penalty double
    ///
    /// An explicit `(min_len, max_len, min_hcp)` in their suit, superseding
    /// [`DoubleStyle`] so an A/B can sweep the penalty/takeout boundary as a
    /// continuum instead of the four discrete styles.  `None` (the default)
    /// uses the named [`DoubleStyle`].
    pub double_override: Option<(usize, usize, u8)>,
    /// `(min_diamond_len, min_diamond_hcp, hcp_floor)` redefining responder's
    /// double of a `(2♦)` overcall of our 1NT as a **diamond penalty double**
    ///
    /// `None` (the default) leaves the [`DoubleStyle`] double in place — over
    /// `(2♦)` that is `len(♦, 2..=3) & hcp(8..)`, a *cooperative* double asking
    /// opener to decide.  Against the reference opponent that gate is keyed on a
    /// suit nobody holds: BBA's `2♦` over our 1NT is a **Multi**, a single-suited
    /// six-card major of about 12-15 (`docs/ai-bidder/bba-multi-2d.md`), so the
    /// diamonds the double claims to cooperate about sit in *our* hands, not
    /// theirs.  Meanwhile the shipped `(2♦)` structure spends `3♦` on a Jacoby
    /// transfer to hearts, leaving responder with **no way to bid diamonds below
    /// `3NT`** — the double is the only channel.
    ///
    /// Armed, the double instead promises `min_diamond_len`+ diamonds with
    /// `min_diamond_hcp`+ high-card points *in the suit* and `hcp_floor`+ overall,
    /// and opener sits (`opener_leaves_in_penalty_double`).  Sound either way:
    /// over a *natural* `2♦` it is a textbook penalty double, and over the Multi
    /// they cannot sit — so the disclosure migration
    /// [`TheirDisclosures::two_clubs_landy`] got is not needed here.
    ///
    /// A **replacement**, not an addition: every 2-3-diamond eight-count that
    /// doubles today stops doubling and has nowhere else to go (`2♥`/`2♠` want a
    /// five-card major, the `2NT` relay wants a long suit, `3♦` is the transfer),
    /// so it passes.  That orphaning is the sweep's chief risk, not an artifact
    /// — see `docs/convention-tuning.md`.
    pub two_diamond_double: Option<(usize, u8, u8)>,
    /// `(min_club_len, min_club_hcp, convert_over_major)` on the stolen-Stayman pass
    ///
    /// After `1NT (2♣) X -` — where the systems-on double is the stolen `2♣`
    /// Stayman — opener with this club holding *passes*, defending `2♣` doubled
    /// instead of answering Stayman.  `convert_over_major` decides whether good
    /// clubs outrank a `2♥`/`2♠` major fit (`true`) or yield to it (`false`);
    /// `None` restores the prior flaw, where opener could never convert.
    ///
    /// **Default `Some((4, 4, true))`:** 4+ clubs with 4+ club HCP (an ace or
    /// two honors sitting over the overcaller), converting even with a major
    /// fit.  A/B'd a clear win at every gate tested (`ab-landy`, 2M, Landy off
    /// both arms): **+5.35/+7.28 IMPs/divergent (none/both) on plain DD,
    /// +5.32/+7.09 under perfect defense** — the conversion is a pure penalty
    /// decision, so the two scorers agree.  A looser gate captures more total
    /// IMPs (every gate down to `(4, 0, true)`, and even 3-card clubs, stays
    /// net positive on DD) at lower per-conversion quality; the default trades
    /// a little frequency for a genuine "good clubs" holding.  The A/B knob is
    /// `ab-landy --ns-penalty-pass LEN:HCP[:major]`.
    pub penalty_pass: Option<(usize, u8, bool)>,
    /// Author the trap pass
    ///
    /// Responder *traps* with a too-good stopper: a direct `3NT` additionally
    /// denies **5+ HCP in the overcall suit**, so a strong holding (AQ, KQ,
    /// AKJ…) passes instead — waiting for opener to reopen with a takeout
    /// double and converting it to penalty.  Strong honors in the overcaller's
    /// suit defend better than they declare.
    ///
    /// The `5`-HCP threshold is **distilled from a per-board double-dummy
    /// oracle** (`ab-lebensohl --pd-3nt --log-relay`): comparing `3NT` against
    /// trapping over sampled layouts, the trap rate rises monotonically with
    /// HCP *in their suit* (hcp 4 → 53%, 5 → 77%, 6+ → ~100%) and is
    /// **independent of length** — a long weak holding (e.g. ♠A9642, 4 HCP) is
    /// a running source that wants `3NT`, while a short strong one (♥AQ, 6 HCP)
    /// defends.  The earlier length-based gate (4+ cards) got this backwards
    /// and lost; this honor gate is the fix.
    ///
    /// **On by default** (A/B vs off, isolated, 200k plain DD: the
    /// `1NT`-Lebensohl responder gains `+172`/`+185` IMPs — the original
    /// `resp 3NT` losers, −22/−20, are erased — at a near-wash in the shared
    /// advance-of-takeout-double context; net `+155`/`+230`).
    pub trap_pass: bool,
    /// Waive the trap pass at unfavourable vulnerability
    ///
    /// With [`trap_pass`][Self::trap_pass] on, the direct `3NT` keeps its
    /// stopper but no longer denies 5+ HCP in their suit when we are
    /// vulnerable and they are not: converting partner's takeout double of a
    /// white partscore collects +300/+500, less than our red game.  The other
    /// three cells are byte-identical.  It gates every `3NT` the trap shapes —
    /// over their overcall of our `1NT` and in the advance of partner's
    /// takeout double of their weak two (`advance_sohl`).
    ///
    /// **On by default.**  Built from the four-cell confirmation
    /// (`scripts/ab-nt-doubling-4cell.sh`, 2026-10-18, 2 400 000 boards): trap
    /// pass vs none, plain DD −0.0005 ±0.0001 (loss) at `ns`, +0.0008 ±0.0002
    /// (win) at `ew`, the `(2M) X` advance lane carrying the sign flip.
    /// Confirmed on fresh deals (`scripts/ab-trap-pass-colour.sh`, `ns`,
    /// 2 400 000 boards, seed 1792337712783260436): gate − none, plain DD
    /// +0.0005 ±0.0001, PD +0.0003 ±0.0001, sd-plain +0.0007, SD-PD +0.0005,
    /// all wins; 0 divergent boards at `none`, `both` and `ew` (96 000 each).
    pub trap_pass_unless_unfavourable: bool,
    // --- competition/rubensohl.rs
    /// How a flat 4-3-3-3 cue-Staymans when our `1NT` is overcalled
    ///
    /// Default [`Competitive4333::Suppress`]; `--ns-competitive-4333` in
    /// `bba-gen` for the other arms.
    pub competitive_4333: Competitive4333,
    /// Responder's `3♠` stopper ask after the Multi corrects to spades
    ///
    /// The ask is available only in the two `ran=true` N4 auctions.  [`Off`]
    /// preserves shipped v7; [`FitSearch`] lets responder search after opener
    /// names a side suit, while [`OpenerPlaces`] has opener choose the game
    /// immediately.  **Off by default**: both modes measured `plain win | PD
    /// wash` in the aligned N4 residue A/B, the repository's doubling-artifact
    /// row.  Their direct comparison was a statistical tie.
    ///
    /// [`Off`]: MultiStopperAsk::Off
    /// [`FitSearch`]: MultiStopperAsk::FitSearch
    /// [`OpenerPlaces`]: MultiStopperAsk::OpenerPlaces
    pub multi_stopper_ask: MultiStopperAsk,
    /// Minimum suit length that may escape their Multi with **no HCP floor**
    ///
    /// Over a declared `(2♦)` Multi, `None` leaves both weak outlets floored —
    /// the natural `2♥`/`2♠` wants a five-card major and `hcp 5+`
    /// ([`Self::natural_floor`]), the `2NT` relay a five-card suit and the
    /// PD-distilled `hcp 6+` — so **below 5 HCP `Pass` is the only finite row
    /// in responder's table**.  The census
    /// (`docs/one-notrump-competitive.md` §N4) prices that pass at −3.92 plain
    /// / −4.84 PD per board on the `≤5 hcp, 6+ suit` class, the worst per-board
    /// cell in the campaign; the relay lane those hands want measures −0.08
    /// plain / +0.14 PD.
    ///
    /// `Some(n)` adds a floorless `len(suit, n..)` rung to both outlets — a
    /// natural two-level major, or the relay for a long minor or diamond suit,
    /// the only outlet those hold — drops opener's sign-off raise to the
    /// matching floor so the reading and the game bar move together, and
    /// authors the escape's interfered tail (`1NT (2♦) 2M (X/2♠/2NT/3x)`),
    /// which the shipped lane leaves to the floor.
    ///
    /// `Some(6)` is the six-card arm: a six-card major is itself evidence their
    /// Multi is the *other* major, which is what makes a two-level escape safer
    /// here than over a natural overcall.  `Some(5)` additionally frees the
    /// five-card band — the half the relay's PD-distilled floor was distilled
    /// against — so it gets its own arm rather than riding along.
    ///
    /// **Default `Some(6)`, shipped 2026-08-22** on `plain wash | PD win`
    /// replicated over two seeds — pooled DD plain +0.00028 ±0.00039, **PD
    /// +0.00063 ±0.00049**, SD-PD **+0.00052 ±0.00049**, all four PD cells and
    /// all four SD-PD cells non-negative (921,600 bd/cell-set,
    /// `SEED_BASE` 1787340263 / 1787341972).  `Some(5)` is **refuted as a
    /// default** and stays opt-in: it wins plain (+0.00085 ±0.00051) and PD
    /// erases it (−0.00030 ±0.00069), the doubling-artifact row, and paired
    /// against `Some(6)` it is CI-clear worse on PD (−0.00095 ±0.00048).  No
    /// effect while their `2♦` is undeclared or natural, so the default system
    /// is byte-identical.
    pub multi_weak_escape: Option<u8>,
    /// Opener's balancing double when responder passes their declared Multi
    ///
    /// `1NT (2♦) - (2M) ?` — responder passed, the advancer named a major,
    /// opener to act — is this lane's one seat with **no book node at all**:
    /// 57% of the `(2♦)` bucket (253 bd, −426 plain, −199 PD on the
    /// `1e9a47e2` arms), where the floor sells out at the two level.
    ///
    /// `true` authors a two-rule table — `X` with **five** cards in the major
    /// they named (penalty, trump length, not takeout), else pass — plus
    /// responder's sits over it, quiet and over their runout.
    ///
    /// The shape is the anchor's own, probed rather than borrowed:
    /// `probe-bba-constraints --mode custom --seat 0 --calls "1NT 2♦ - 2♥"
    /// --filter-call 1NT` reads Pass 94.2% / `X` 5.8% over `(2♥)` and Pass
    /// 92.7% / `X` 7.3% over `(2♠)`, with the double distilling to
    /// `hcp(15..=17) & len(M, 5..) & balanced()` and no natural rung at any
    /// share.  It is [`Self::penalty_pass`]'s sibling reasoning one seat over:
    /// `multi_penalty_answer` doubles with four trumps when responder doubled
    /// first, and partner passing instead is what raises the gate to five.
    ///
    /// **Off by default, unmeasured.** BBA acting on only ~6% of hands caps
    /// the package's reach far below the bucket's headline, so it owes its own
    /// arm before any claim.  Inert while their `2♦` is undeclared or natural,
    /// so the default system is byte-identical.
    pub multi_balance: bool,
    /// Play the **Kokish–Kraft** counter-defense to their declared `(2♦)` Multi
    ///
    /// A *whole-table* swap of responder's `1NT (2♦)` subtree and its
    /// continuations (`competition::rubensohl::kokish_kraft_responder`),
    /// registered instead of the shipped v7 lane rather than over it — the two
    /// disagree on `2NT`, `3♣`, `3♠` and both delayed doubles, so an overlay
    /// would leave v7's rows shadowing these.
    ///
    /// The Eric Kokish–Beverly Kraft notes (January 2008, printed p. 163) carry
    /// a table for exactly this object — `2♦` as one unknown six-card major —
    /// and it is the most complete published package the survey in
    /// `docs/ai-bidder/multi-landy-2d-counter-defense-research.md` found.  What
    /// moves: `X` becomes invitational-plus values with **no shape promise**
    /// (`hcp 8+`, against v6's BBA-mimic `hcp 6+`), so the 6–7 band takes a
    /// designed **neutral pass** with its own delayed table; `2NT` and `3♣`
    /// become **floorless** transfers to clubs and diamonds, replacing the weak
    /// `2NT` relay; `3♠` becomes both minors game-forcing; and the *repeated*
    /// double reverts to v4's trump penalty while the double after the neutral
    /// pass is takeout — the delayed-double split every exact-object source in
    /// the survey makes.
    ///
    /// `3NT` **keeps** its both-majors stopper gate, against the source's
    /// stopperless letter and against the design sketch: bare, the rule
    /// contains every other constructive gate in the table, which collapses
    /// the values double to `points 8..9` (contradicting the same source's
    /// "invitational *or better*") and re-runs at maximum frequency the
    /// stopperless blast perfect defense priced at −3.7/−4.3 a board in N4
    /// v2/v3.  Dropping it is a recorded one-line sub-arm — see
    /// `competition::rubensohl::kokish_kraft_responder` and
    /// `docs/one-notrump-competitive.md` §N4-KK.
    ///
    /// `3♦`/`3♥`, the weak `2♥`/`2♠` escapes and Leaping Michaels `4♣`/`4♦` are
    /// unchanged, and `4♥`/`4♠` copy the uncontested direct slam-try tier —
    /// which caps at `hcp 15` under the shipped `NotrumpKnobs::texas_slam_drive`,
    /// because uncontested a 17+ six-card major takes Texas at `4♣`/`4♦`
    /// instead.  Those calls are Leaping Michaels here, so the 16+ hand keeps
    /// the shipped `3♦`/`3♥` transfer route with its slam try floored — no
    /// regression (v7 routes it identically), and widening to `15..=18` is a
    /// second recorded sub-arm.
    ///
    /// Composes with [`Self::multi_weak_escape`] (its `2M` rung and interfered
    /// tail stay live; its `2NT`-relay rung dies structurally) and with
    /// [`Self::multi_balance`] (a different seat).  It makes
    /// [`Self::multi_stopper_ask`] inert — the `3♠` that carried the ask is the
    /// both-minors call here.
    ///
    /// **On by default, measured 2026-08-25** (`SEED_BASE 1787615025`, 230 400
    /// boards per arm per vul, isolation gate 0 foreign at both vuls): the
    /// decision table's `win | win` row at both-vul — plain **+0.0019 ±0.0013**,
    /// PD **+0.0023 ±0.0017** — over a `wash | wash` NV, with all eight
    /// readings non-negative and both sd-lead columns agreeing.  Still inert
    /// while their `2♦` is undeclared or natural, so the default system stays
    /// byte-identical; the flag chooses K–K over the v7 subtree only once the
    /// disclosure engages the counter.
    pub multi_kokish_kraft: bool,
    /// The `4m` slam try above a completed Kokish–Kraft minor transfer
    ///
    /// Gated on [`Self::multi_kokish_kraft`]: it authors two rungs of that
    /// table and nothing else.  Without it a completed minor transfer tops out
    /// at `3NT`, and those transfers are floorless *and* uncapped — a 21-count
    /// with six clubs transfers, opener completes unconditionally, the ladder
    /// ends at `3NT`, and the quantitative `4NT` behind the values double is
    /// out of reach because the transfer out-ranked the double (`docs/minor-transfer-slam.md`).
    ///
    /// Two rungs, one arm, because the second is the first's interfered tail:
    ///
    /// - `competition::rubensohl::kokish_kraft_transfer_rebid` gains `4m` on
    ///   `points(N..) & len(minor, 6..)` at weight 151, between the lowest
    ///   two-suiter step and `3NT`, where `N` is this knob's payload.  `13` is
    ///   `competition::lebensohl::landy_bba_transfer_rebid`'s rung verbatim —
    ///   the engine's one existing slam channel above a minor transfer.  It is
    ///   a *payload*, not a constant, because Landy's rung is shadowed by
    ///   stopper cues at weight 150/149 that this table does not have, so the
    ///   same number fires on a materially wider class here; `15` is the
    ///   narrow arm.  There is no room below `3NT`, so every rung above it
    ///   gives `3NT` up — which is what the floor is choosing.
    /// - `competition::rubensohl::kokish_kraft_transfer_overcalled` gains `4m`
    ///   on `len(major, ..=1) & len(minor, 6..) & points(10..)` at weight 145,
    ///   between its `3NT` and its penalty `X`: the shortness hand that wants
    ///   to play our minor and should not be doubling with a void (§N4-KK
    ///   residue 6, where jdh8 chose this over the `5m` first proposed —
    ///   eleven tricks become ten).
    ///
    /// Opener's answer over the slam try **is** authored, against the N1
    /// slam-exploration doctrine ("a `4m` suit contract lets the floor cue-bid
    /// on to slam").  That doctrine does not survive probing here: at
    /// `1NT (2♦) 2NT - 3♣ - 4♣ -` with the rung live, the floor's whole
    /// vocabulary is `{6NT, 4♥, Pass}` — `4♥` being a bid in the suit their
    /// Multi showed — and it can never keycard, because `instinct`'s `4NT` ask
    /// is gated on `Context::undisturbed` and this lane is disturbed by
    /// construction.  So opener asks (`4NT`, RKCB via `american::slam::rkcb_rows`)
    /// on a maximum and declines to `5m` otherwise.  The **contested** `4m` of
    /// the second rung is a placement, not a try, and opener sits on it.
    ///
    /// **`Some(13)` by default since 2026-10-16** (shipped 2026-08-25 at
    /// `Some(15)`).  Two rounds of the three-arm A/B
    /// (`scripts/ab-2d-multi-slam.sh`, round 2 at 2.3M bd per arm per
    /// vulnerability) showed both floors beating off but could not separate
    /// them: the head-to-head is exactly the 13–14 slice, 55 fired boards.
    /// `scripts/ab-2d-multi-slam-floor.sh` enriched the deal scan
    /// (`bba-gen --filter-multi-slam`) to buy that slice on two fresh seeds,
    /// 573/316 and 1203/670 fired: `13` over `15` is `win | win` on plain DD
    /// and PD in all eight cells, +0.72 to +1.54 IMPs/fired plain and +0.92
    /// to +1.78 PD, sd-lead agreeing (docs/minor-transfer-slam.md Round 3).
    /// The 13–14 hand that bypasses `3NT` finds cold slams.  Inert while
    /// their `2♦` is undeclared or natural and inert without
    /// [`Self::multi_kokish_kraft`].
    pub multi_minor_slam_try: Option<u8>,
    /// Give the Kokish–Kraft doubler a **natural bid of the other major**
    /// once their pass-or-correct has resolved theirs
    ///
    /// §N4-KK residue 4, and the largest single hole the lane's census found.
    /// [`Self::multi_kokish_kraft`]'s values `X` is `hcp 8+` with no shape
    /// promise, and
    /// `competition::rubensohl::kokish_kraft_doubler_rebid` answers the
    /// resolution with `4NT` / a trump-length penalty `X` / `3NT` / `2NT` and
    /// nothing natural.  So a hand with four of the *other* major and no
    /// stopper in theirs fails every gate and takes the weight-0 Pass — and
    /// measured on the shipped arms (`ab-results/2d-multi-kk-gated`,
    /// 230 400 bd/vul), that pass is where the branch bleeds: responder passes
    /// the resolved partscore on 293 of ~560 boards for **−824 IMPs plain**,
    /// while the boards where responder *does* act read +182.  Dumped, five of
    /// the sixteen worst `X (2♥) - -` boards and seven of the twelve worst
    /// `X (2♥) X (2♠)` boards are a 4-4 major fit we never find while BBA bids
    /// and makes `4M`.
    ///
    /// The rung is the cheapest bid of the other major — `2♠` over their
    /// `(2♥)`, `3♥` over their `(2♠)` — on `len(other, 4..)` at **weight 100**,
    /// below every existing rung and above the catch-all.  The low weight is
    /// the design: it fires *only* on hands that pass today, so the arm cannot
    /// move a call the shipped table already makes.  No shortness conjunct is
    /// needed either — four of *their* major already doubles at weight 155, so
    /// the ordering supplies the cap.
    ///
    /// **Two of the four resolved paths.**  What decides a path is what
    /// opener's own action said about the *other* major, and
    /// `multi_penalty_answer` makes that a hard fact — it doubles their `(2M)`
    /// on `len(major, 4..)` at weight 150 against a weight-0 catch-all, so a
    /// pass over `(2♥)` **denies** four hearts and a double of it **shows**
    /// four.  So `X (2♥) X (2♠)` gets `3♥` as a *known* 4-4 and is the
    /// strongest rung of the package, while `X (2♥) - (2♠)` is excluded
    /// because `3♥` there could only ever find a 4-3.  §N4-KK residue 4's own
    /// text says "the two `ran` shapes" have the 4-4; that is true of exactly
    /// one of them.
    ///
    /// `X (2♠) - -` is **withheld pending a ruling** rather than excluded on a
    /// mechanism: opener said nothing about hearts there, so `3♥` is a
    /// four-card suit at the three level opposite unknown support, firing only
    /// when the spade stopper is missing — the misfits.  Residue 4 named the
    /// leg at `points(10..)`; the census gives it 25 boards NV+both worth −30
    /// IMPs plain and +8 PD, i.e. no measured loss to repair.  One token in
    /// `kokish_kraft_entries` re-arms it.
    ///
    /// Opener answers (`kokish_kraft_doubler_major_answer`): game in the fit
    /// from the top of the range, the invitational raise when there is room
    /// below game, else pass.
    ///
    /// **SHIPPED DEFAULT-ON 2026-08-26** on jdh8's ruling.  Measured
    /// (`ab-results/2d-multi-doubler`, `SEED_BASE=1787740671`, 2.304M
    /// bd/arm/vul, isolation gate **0 foreign** at both vulnerabilities), IMPs
    /// per fired board:
    ///
    /// | vul | fired | plain DD | PD | sd plain | sd PD |
    /// | --- | ---: | ---: | ---: | ---: | ---: |
    /// | none | 787 | +3.344 | +0.610 | +4.412 | +2.168 |
    /// | both | 510 | +1.927 | **−1.737** | +3.399 | +0.243 |
    ///
    /// The divergence profile is the design claim, confirmed: **100%** of the
    /// 1 297 divergent boards are "bid where the baseline passed" and 0% the
    /// other way, so the rung never moved a call the shipped table already
    /// made; 336 of 787 no-vul pass-outs became games the baseline never
    /// reached.
    ///
    /// **The both-vulnerable PD cell is a known negative and is owed a
    /// follow-up** — the decision table's `win | loss` row, shipped anyway on
    /// the ruling.  The worst boards trace to opener's answer table, not to
    /// the rung: `competition::rubensohl::kokish_kraft_doubler_major_answer`
    /// has no notrump rung and no escape, so a 15-17 balanced hand with a
    /// stopper and two or three cards in responder's major must **pass** `2♠`
    /// and play a 4-2.  See `docs/multi-doubler-answer-handoff.md`.
    ///
    /// Inert while their `2♦` is undeclared or natural and inert without
    /// [`Self::multi_kokish_kraft`], so the default *system* is unchanged.
    pub multi_doubler_major: bool,
    /// Split responder's `P`/`X` over their `(2♦)` Multi by *information*, not
    /// by strength alone
    ///
    /// [`Self::multi_kokish_kraft`]'s values double is `hcp 8+` with no shape
    /// promise, which leaves the doubler's rebid table
    /// (`competition::rubensohl::kokish_kraft_doubler_rebid`) with nothing to
    /// say on a large slice of its own population — and §N4-KK's census says
    /// that is where the branch bleeds: responder passes the resolved
    /// partscore on 293 of ~560 `X` boards for **−824 IMPs plain**, while the
    /// pass branch's own pass-outs read **+1230 PD** on 987 boards.
    ///
    /// On, the double becomes
    /// `hcp(10..) | (hcp(8..=9) & (len(♥, 4..) | len(♠, 4..)))` — forcing-to-game
    /// values, *or* an invitation that carries a four-card major.  The hands
    /// that actually **move** are the complement of that: `hcp 8..=9` with
    /// **no** four-card major, which now take the **neutral pass** and its
    /// delayed table (`competition::rubensohl::kokish_kraft_delayed`), the
    /// branch the census measures positive.  The slice is narrower still,
    /// because every other 8–9 hand already outranks the double at 130 — a
    /// five-card major escapes at 140 or transfers at 180, a six-card minor
    /// takes the floorless transfer at 176/178, and an 8–9-HCP hand with 10+
    /// *points* on distribution takes `3NT`@150 or `3♠`@152.
    ///
    /// Two things follow structurally, and both ride this knob:
    ///
    /// - The doubler's natural other major becomes **required** rather than
    ///   optional ([`Self::multi_doubler_major`]'s rung) and is re-weighted
    ///   from `100` to **`148`**, above the natural invitational `2NT` — an
    ///   8–9 doubler now always holds a four-card major, so showing it is the
    ///   whole point of having doubled.  The `X (2♠) - -` leg, withheld under
    ///   [`Self::multi_doubler_major`], is **re-armed**: under the split a
    ///   hearts-only hand at that node is exactly the population that used to
    ///   sell out.  The two knobs emit one rung, not two.
    /// - The delayed `2NT` in the pass branch stops being a `hcp == 7` relic —
    ///   the 8–9-no-major band lands there — so opener answers it with
    ///   `kokish_kraft_invite_answer` (game on `hcp 16+`) instead of sitting.
    ///
    /// **Off by default — a measured loss**, kept as an opt-in knob.
    /// `scripts/ab-2d-multi-px.sh`, `SEED_BASE 1787804916`, 230 400 bd/arm/vul,
    /// isolation gate 0 foreign at both vuls: per fired NV plain **−0.980** /
    /// PD **−1.780**, both-vul plain **−1.861** / PD **−2.083**, against a
    /// resolution of 1.49 and 1.76 — three resolved losses and one negative
    /// wash, with `sddiff` flat.  The surface came in ~40× thinner than
    /// designed for (0.02%): after the exclusions above, 8–9 with no four-card
    /// major is nearly empty.  Inert while their `2♦` is undeclared or natural
    /// and inert without [`Self::multi_kokish_kraft`].
    pub multi_px_split: bool,
    /// Opener's **notrump out** over the K–K doubler's natural other major
    /// (`1NT (2♦) X (2♥) - - 2♠ -` and its siblings)
    ///
    /// [`Self::multi_doubler_major`] shipped default-on 2026-08-26 with a
    /// negative both-vulnerable perfect-defense cell (−1.737 IMPs/fired), and
    /// the trace says the rung is not at fault: four of the five worst boards
    /// are `2♠` played in a **4-2 or 4-3** because
    /// `competition::rubensohl::kokish_kraft_doubler_major_answer` has no
    /// notrump rung and no escape, so a maximum with a stopper in *their*
    /// major and two or three cards in *ours* must pass.
    ///
    /// On, that table gains `3NT`@135 on `hcp(16..) & stopper_in(major)` —
    /// below the `4M`@140 game in a known 4-4 and above the `3♠`@130 invite,
    /// so it fires on exactly the hands that pass today.  It is the same rung
    /// [`Self::multi_px_split`] already carries, unbundled from the split so
    /// it can be priced against the shipped default; the two emit one rung.
    ///
    /// **On by default** since 2026-08-27: its A/B
    /// (`scripts/ab-2d-multi-doubler-nt.sh`, 4.608M boards per cell) reads a
    /// win in every cell on every scorer — no vulnerability +2.910 plain /
    /// +2.096 perfect-defense IMPs per fired board over 167, both vulnerable
    /// +4.264 / +3.264 over 106, and the 16-world single-dummy tie-breaker
    /// agrees (+3.508 / +2.933 and +5.477 / +4.729).  Both isolation gates
    /// passed with zero foreign boards, every divergence is a bid where the
    /// baseline passed, and 270 of the 273 reach a game the baseline never
    /// bid.  That the both-vulnerable cell is the *larger* one is the point:
    /// [`Self::multi_doubler_major`]'s negative there was this missing rung,
    /// not the rung it shipped.  Turn it off to recover that behaviour.
    /// Inert without [`Self::multi_doubler_major`] and inert while their `2♦`
    /// is undeclared or natural.
    pub multi_doubler_notrump: bool,
    /// Extend opener's notrump out over the K–K doubler's natural other major
    /// down to the **15-count**, as `2NT` on the `2♠` leg
    ///
    /// [`Self::multi_doubler_notrump`] floors at `hcp(16..)`, so a 15-count
    /// with their major stopped and fewer than four of ours still passes `2♠`
    /// into a 4-2 or 4-3 — board 1 of that A/B's worst tail
    /// (`A82.A53.KJ75.K74`) is exactly that hand, and
    /// `kk_doubler_notrump_repairs_the_answer_table` pins it as *unrepaired*.
    ///
    /// On, `competition::rubensohl::kokish_kraft_doubler_major_answer` gains
    /// `2NT`@120 on `hcp(15..) & stopper_in(major)`, below the `3♠`@130 invite
    /// so four-card support still raises, plus responder's acceptance
    /// (`3NT`@140 on `hcp(10..)`, the 25 opposite a known 15).
    ///
    /// **It is one leg only.**  `2NT` outranks spades at the same level, so
    /// the rung exists over `2♠`; over the `3♥` leg there is nothing below
    /// `3NT`, and its 15-count keeps passing.  That asymmetry is why this is
    /// not a one-point relaxation of [`Self::multi_doubler_notrump`]'s floor
    /// but its own knob with its own seed.
    ///
    /// **On by default** since 2026-08-27: its A/B
    /// (`scripts/ab-2d-multi-doubler-min-nt.sh`, 4.608M boards per cell) reads
    /// a win in every cell on every scorer — no vulnerability +2.007 plain /
    /// +1.597 perfect-defense IMPs per fired board over 144, both vulnerable
    /// +2.011 / +1.413 over 92, and the 16-world single-dummy tie-breaker
    /// agrees (+1.986 / +1.816 and +2.617 / +2.160).  Against 0.449 and 0.562
    /// SE that is 4.5 / 3.6 and 3.6 / 2.5, so no cell is near resolution.  Both
    /// isolation gates passed with zero foreign boards and every divergence is
    /// a bid where the baseline passed.
    ///
    /// The designed-for risk is real but paid for: a 15-count opposite `hcp 8+`
    /// is 23 combined, so the invitation *is* sometimes wrong in both
    /// directions — the worst boards are `2NT` and accepted `3NT` going down —
    /// but 48% of divergences reach a game the baseline never bid.  A bonus the
    /// design did not predict and double-dummy under-counts: on 8 boards the
    /// baseline's pass let the opponents balance into a game of *their* own
    /// that `2NT` shut out.  Turn it off to recover the `hcp(16..)` floor.
    ///
    /// Inert without [`Self::multi_doubler_notrump`] (or
    /// [`Self::multi_px_split`]) and [`Self::multi_doubler_major`], and inert
    /// while their `2♦` is undeclared or natural.
    pub multi_doubler_minimum_notrump: bool,
    /// Author opener's answer to the N1j Landy `4m` slam try
    ///
    /// The rung itself (`competition::lebensohl::landy_bba_transfer_rebid`,
    /// `4m` on `points(13..) & len(minor, 6..)`) has shipped default-on since
    /// N1 and is **not** what this switches; only the seat above it is.  That
    /// seat has been the floor's for the rung's whole life, on the N1 doctrine
    /// that "opener's continuation is deliberately the floor's — a `4m` suit
    /// contract lets the floor cue-bid on to slam".
    ///
    /// The doctrine does not survive probing, for a reason it could not have
    /// known: `instinct`'s `4NT` keycard ask is gated on
    /// `Context::undisturbed`, so **the floor can never keycard in any lane the
    /// opponents have bid in** — and this one is disturbed by construction.
    /// The unauthored `4m` also reads as nothing, which zeroes partner's shown
    /// floor and buries the ask's `combined_points(29)` independently.  Two
    /// gates, one cause (`docs/minor-transfer-slam.md`).
    ///
    /// On, `competition::lebensohl::landy_slam_answer` asks keycard (`4NT`,
    /// RKCB via `american::slam::rkcb_rows`) on `hcp(16..)` and declines to
    /// `5m` otherwise, at both the quiet seat and their double of the try.  The
    /// `16` is a constant, not a payload: the arm prices the answer, and the
    /// responder floor is not in question here.
    ///
    /// **On by default since 2026-08-25.** `scripts/ab-landy-minor-slam.sh`
    /// measured eight positive plain/PD/sd-lead cells at seed `1787662790`;
    /// the isolation gate found zero foreign boards.  The off state preserves
    /// the former floor-owned answer for comparison.
    pub landy_minor_slam_answer: bool,
    /// The Landy doubler's own rebid once their advance has named the major
    ///
    /// `1NT (2♣) X (2♥) - -`, `X (2♠) - -`, and the two legs where their
    /// artificial `2♦` escape was pulled to a major.  The seat is the floor's
    /// today on every hand (`probe-decision` prints `fallback: Some(0)` across
    /// the band), and the 2026-08-27 census says it is where the `X` branch
    /// bleeds: 67 bd, −75 IMPs plain, the auction dying after our values
    /// double.
    ///
    /// On, `competition::lebensohl::landy_doubler_rebid` claims it with
    /// [`Self::multi_kokish_kraft`]'s ladder ported one suit down — `4NT`@160
    /// quantitative, the penalty `X`@155 on four of their major, `3NT`@150,
    /// the `2NT`@145 invitation, natural `3♣`/`3♦`@100/99 on a five-card
    /// minor, `Pass`@0 — plus opener's three answers (sit over the repeated
    /// double, [`Self::multi_kokish_kraft`]'s invite and quantitative tables).
    /// Two structural differences from the twin, both probe-driven: there is
    /// **no correction leg**, because the Landy overcaller passes the
    /// preference 94.5%/96.7% of the time rather than pulling it, and the
    /// twin's natural other-major rung becomes a natural *minor*, because this
    /// opponent holds both majors.
    ///
    /// The polarity this authors — a double after our own double is penalty, a
    /// double after our *pass* stays the floor's takeout — is **not** mechanised
    /// anywhere.  `inference::readers::penalty_x_reading_with_profile` requires
    /// *their* 1NT opening, so [`penalty_latch`][field@crate::bidding::inference::ReadingProfile::penalty_latch] cannot fire in
    /// this lane whatever its setting; the alert and the `.penalty()` tag are
    /// the whole mechanism, exactly as the `1NT (2♦)` twin does it.
    ///
    /// `X (2NT)` and opener's own `X (2M)` seat are left to the floor on
    /// purpose — after that advance the overcaller jumps to `4M` 54.3% of the
    /// time and to slam another 13.5%, and BBA never doubles at either seat
    /// (`probe-bba-constraints --mode opener-c-x2h`, no `X` bucket over 0.5%).
    ///
    /// **Off by default — measured mixed on 2026-08-28** and kept for the
    /// comparison arm (`scripts/ab-landy-doubler-rebids.sh`; §N1l).  The
    /// per-rung split is what [`Self::landy_doubler_px`] and
    /// [`Self::landy_doubler_white`] act on.  Inert while their `2♣` is
    /// undeclared or natural.
    pub landy_doubler_rebids: bool,
    /// The Landy doubler's rebid ladder cut down to the **penalty `X` alone**
    ///
    /// [`Self::landy_doubler_rebids`]'s four nodes with every constructive rung
    /// deleted: `X`@155 on four of their major, `Pass`@0, nothing else.  This
    /// is the §N1l measurement's own conclusion turned into an arm — the
    /// per-rung split priced the `X` at **+7.489 (none) / +9.196 (both)**
    /// IMPs/fired on plain DD, which is the *entire* vulnerable plain win of
    /// the full ladder, while every constructive rung dragged vulnerable.
    ///
    /// A pure doubling knob, so it is arbitrated on plain DD: perfect defense
    /// doubles the same failing contracts by fiat and is structurally blind to
    /// what a real penalty double buys (docs/measurement.md's domain addendum).
    /// Its `2NT -` and `4NT -` answer tables are **not** registered — an answer
    /// to a question no arm asks is dead registration.
    ///
    /// **Shipped default-on 2026-08-29** (`scripts/ab-landy-doubler-flip.sh`,
    /// fresh `SEED_BASE=1787942099`, 4.608M boards per arm per vulnerability,
    /// both isolation gates 0 foreign).  Against the floor it reads plain
    /// **+0.0107 [±0.0004]** non-vulnerable / **+0.0142 [±0.0004]**
    /// vulnerable, PD +0.0039 / +0.0061, sd-plain +0.0061 / +0.0100, SD-PD
    /// +0.0000 [±0.0003] / +0.0028 [±0.0003] IMPs/board — a win on every
    /// column except the one non-vulnerable SD-PD wash.  Off-switch:
    /// `--no-ns-landy-doubler-px`.
    ///
    /// The re-measure retired the selection worry outright: split by first
    /// differing call on the fresh stream, the `X` rung prices **+7.554**
    /// (none, n=8,341) / **+9.189** (both, n=7,007) IMPs/fired against the
    /// **+7.489 / +9.196** that selected it — inside 1%, so the rung is not a
    /// seed artifact.  Its PD row stays flat (−0.129 / −0.188), the domain
    /// addendum's signature.
    ///
    /// **Caveat — the `Pass`@0 catch-all is measured wrong and kept anyway.**
    /// It gives this node finite mass at three trumps or fewer, so it shadows
    /// a floor that was *already acting* there, and the suppression costs
    /// **−14,171 IMPs plain non-vulnerable** (+889 vulnerable, a wash) —
    /// enough to take the white cell from +0.0107 to roughly +0.0138.  What
    /// the floor does there is not a penalty double: at two trumps it is
    /// pulled by opener to `3NT` **49.5%** of the time (`2NT` 11.0%, `3♦`
    /// 7.7%) and converted for penalties only 16.7%, at three trumps pulled
    /// 49.6% / 17.3% / 11.3% and converted ~4%.  It is a takeout-shaped values
    /// double that opener answers by declaring notrump — independently what
    /// `probe-landy-opener-oracle`'s third reading says is right
    /// (`@op` beats `@dbl` in all 36 buckets).  Deleting the catch-all is the
    /// owed follow-up arm; it is **not** shipped here because the same `X` at
    /// the same seat would then be book-penalty at four-plus and
    /// floor-takeout at three or fewer, under one published
    /// `comp:landy-penalty` reading that claims four-plus.  That is a
    /// disclosure question, not an arithmetic one.
    ///
    /// Inert while their `2♣` is undeclared or natural, and shadowed by
    /// [`Self::landy_doubler_rebids`] when both are set.
    pub landy_doubler_px: bool,
    /// The Landy doubler's rebid ladder with every constructive rung
    /// **vulnerability-gated to non-vulnerable**
    ///
    /// [`Self::landy_doubler_px`] plus `3NT`@150 on `points(10..) &
    /// stopper_in` (ungated: it is the only game rung, and it fires 28 times in
    /// 9.2M boards) and, conjoined with `!vulnerable()`, the `2NT`@145
    /// invitation and the natural `3♣`@100 / `3♦`@99.  Only the `4NT`@160
    /// quantitative is deleted outright — it never fired once in either
    /// measured cell, because responder's ungated `3NT`@168 caps this double at
    /// nine points.
    ///
    /// **The axis is vulnerability, not the rung.**  A re-read of the
    /// 2026-08-28 divergence stream grouped by first differing call says the
    /// constructive family splits by colour, not by kind — non-vulnerable
    /// `2NT` +1.888 plain / −1.667 PD, `3♣` +1.953 / −0.797, `3♦` +1.696 /
    /// −0.607 per fired; vulnerable the same three are +0.733 / −3.695, +0.338
    /// / −3.071, +0.183 / −2.481.  Every rung flips with colour, and the
    /// natural minors are the *better* half white, not the drag: gating the
    /// family is therefore the cut the data draws, and deleting the minors
    /// (§N1l's first sketch) would have thrown away the two rungs with the
    /// smallest white PD cost while keeping the largest.
    ///
    /// Keeping them obliges the two answer tables §N1l never built
    /// ([`crate::bidding`]'s completeness rule): opener now answers `3♣`/`3♦`
    /// with `3NT` on a maximum holding their suit, else a pass.
    ///
    /// **Measured NOT A WIN 2026-08-29, stays off** (same run and seed as
    /// [`Self::landy_doubler_px`]).  Against the floor non-vulnerable: plain
    /// +0.0409 [±0.0006] but **DD-PD −0.0091 [±0.0007]** — the decision
    /// table's `win | loss` row, "don't ship on this evidence".  Isolated
    /// against `px` on the same boards the sign pattern is the same and
    /// sharper (plain +0.0302, **DD-PD −0.0132**), so the constructive family
    /// is what carries it, not the `3NT`.  Vulnerable the two arms are
    /// byte-identical in effect — `white vs px` fires on **0** boards, because
    /// the gate leaves only `3NT` between them and responder's ungated
    /// `3NT`@168 caps this double at nine points.
    ///
    /// **The loss is one rung.**  Split by the rung `white` bids and `px`
    /// passes (61,651 divergences): `2NT` is 44.0% of traffic at plain +2.048
    /// / **DD-PD −1.921** per fired, **85.6% of the entire −60,805 IMP PD
    /// deficit**, against `3♣` +2.407 / −0.381 and `3♦` +2.442 / −0.115.  The
    /// natural minors are plain-positive and PD-neutral; the invitation is the
    /// drag, and it is also the rung that declares notrump from the wrong
    /// hand.  Deleting it projects to plain ≈ +0.0182 / DD-PD ≈ −0.0019 —
    /// still `win | loss`, still not shippable, but the arm the data points at.
    ///
    /// The sd bracket dissents (sd-plain +0.0547, **SD-PD +0.0140
    /// [±0.0007]**), which is not nothing in a 1NT lane — DD's killing lead is
    /// the one documented bias here, and it runs against the arm that
    /// *declares* notrump.  It is a conflict, not a clearance, and the arm
    /// does not ship on it.
    ///
    /// **Two caveats bound any retry.**  *Colour is the wrong axis as
    /// spelled*: `!vulnerable()` reads **our own** vulnerability only, and the
    /// A/B spans just the symmetric diagonal (none, both).  Favourable and
    /// unfavourable are unmeasured, and are exactly where a constructive /
    /// doubling split should diverge most; a refined gate must be relative,
    /// and needs the two asymmetric cells run.  *And the rungs may be
    /// right-siding backwards*: they declare `3NT`/`2NT` from the **doubler**,
    /// while the floor this node shadows reaches the same games from
    /// **opener** — pulled there 49.5% of the time at two trumps — which
    /// `probe-landy-opener-oracle` scores better in all 36 buckets.  Same
    /// contract, wrong hand on lead is a plausible mechanism for the DD-PD
    /// row, and it is untested.
    ///
    /// Inert while their `2♣` is undeclared or natural, and shadowed by
    /// [`Self::landy_doubler_rebids`] when both are set.
    pub landy_doubler_white: bool,
    /// **Opener's** own rebid once their advance has named the major
    ///
    /// `1NT (2♣) X (2♥)` and `X (2♠)` — the seat one call *before*
    /// [`Self::landy_doubler_px`]'s, and the seat §N1k authored a `3NT` at,
    /// lost, and gave back to the floor.  On, opener doubles for penalty with
    /// **four-plus of the major their advance named** (`X`@150,
    /// `comp:landy-penalty`, `.penalty()`), and passes otherwise; opener sits
    /// over the double at `{path} X -`.
    ///
    /// The gate is the oracle's
    /// (`probe-landy-opener-oracle`, 103,653 + 81,023 seat boards off the §N1l
    /// base arms).  Priced against the contract our live method actually
    /// reaches, `2Mx` wins **every** four-plus-trump bucket at both
    /// vulnerabilities — +2.8…+6.8 IMPs/board non-vulnerable and +3.8…+8.1
    /// vulnerable, rising with opener's HCP — while its perfect-defense column
    /// stays flat (−1.2…+0.3), which is the doubling knob's signature.  On a
    /// doubleton it loses at every strength (−0.7…−4.5); on three trumps it is
    /// negative at 15, marginal at 16, and positive only at 17, where `3NT`
    /// matches or beats it given a stopper.  So `4..` is the whole gate: no HCP
    /// floor, no stopper test.  The one cell that buys — three trumps, 17, *no*
    /// stopper, +1.96 white / +2.94 red on ~1.3% of the seat — is left alone on
    /// purpose: `comp:landy-penalty` publishes four-plus of that major, so a
    /// three-card double under it would make the alert false.  Nothing else in the lane needs
    /// one either, because the ordering does the work — a four-trump maximum
    /// doubles instead of declaring, and that is precisely the length-blind
    /// `has_stopper` hole that refuted §N1k.
    ///
    /// The floor owns this seat today and passes it 98.5% / 99.5% of the time.
    /// Authoring it also repairs a flagged instinct-floor defect: that floor's
    /// takeout double here reads to partner as penalty.
    ///
    /// **On by default — measured 2026-09-16** (`scripts/ab-landy-opener.sh`,
    /// `SEED_BASE 1789547524`, 4 608 000 boards/arm/vul), but **only together
    /// with [`Self::landy_opener_rungs`]**, which is the shipped unit: the
    /// package reads +0.0140 / +0.0220 IMPs/board plain DD and +0.0095 /
    /// +0.0135 SD-PD (none / both).  This knob **alone** wins plain DD at both
    /// colours (+0.0099 / +0.0249) and loses the single-dummy bracket
    /// non-vulnerable (−0.0234 sd-plain, −0.0075 SD-PD), because without the
    /// rungs above it the `Pass`@0 rail silences the floor on 85.8% of the
    /// divergent boards.  Do not turn it on by itself.
    /// Inert while their `2♣` is undeclared or natural.
    pub landy_opener_px: bool,
    /// Opener's two notrump rungs below the penalty double
    ///
    /// Only effective with [`Self::landy_opener_px`]: a constructive rung
    /// without the `X` above it re-creates §N1k, whose `3NT` on `hcp(16..) &
    /// has_stopper` fired on the four-trump hands where the oracle prices it
    /// −1.1…−4.5 and shadowed the floor's delayed penalty double.
    ///
    /// `3NT`@135 on `hcp(16..) & stopper_in(major)` and `2NT`@120 on
    /// `hcp(15..) & stopper_in(major) & !vulnerable()`; opener's partner passes
    /// both (the ordering caps the `2NT` at fifteen, so it is a sign-off, not
    /// an invitation).  Every rung the plan sketched and the oracle then
    /// rejected is absent: a natural `3m` is dominated by notrump on the same
    /// boards at both vulnerabilities (+1.86 against `2NT`'s +1.99 and `3NT`'s
    /// +2.19 white, +0.29 against +1.13 red), and the unnamed major's `3OM` is
    /// the **worst** of all seven candidates on its own 2.7% surface (−0.78
    /// plain, −4.5 PD) — they hold four-plus of it.
    ///
    /// The colour gate is the same one [`Self::landy_doubler_white`] carries,
    /// for the same reason: declaring notrump from this seat is a
    /// non-vulnerable idea.  Red, the whole declaring family collapses (`3NT`
    /// +0.008, `2NT` −0.583 IMPs/board over the direct leg) except the 16–17
    /// with a stopper, which is exactly what `3NT`@135 keeps.
    ///
    /// **On by default — measured 2026-09-16** (`scripts/ab-landy-opener.sh`,
    /// `SEED_BASE 1789547524`).  Against [`Self::landy_opener_px`] alone the
    /// rungs are the half that carries the package on the honest-lead scorers:
    /// +1.819 / +1.923 IMPs per fired sd-plain and +1.261 / +0.939 SD-PD (none
    /// / both), while DD reads ≈0.  That answers the runner's falsifier 3 —
    /// §N1k's geometry is genuinely repaired by putting the `X` above the
    /// rungs, rather than the ≤3-trump cap having been the whole story.
    pub landy_opener_rungs: bool,
    /// Drop opener's notrump rungs when we are favourable (they vulnerable,
    /// we not)
    ///
    /// Gates [`Self::landy_opener_rungs`]: both rungs are wrapped in
    /// [`except_at`][crate::bidding::constraint::except_at]`(THEY, …)`, so at
    /// favourable opener doubles on four trumps and otherwise passes,
    /// collecting 100 a trick from their vulnerable `2M`.  The other three
    /// cells are byte-identical, readings included (`except_at` keeps every
    /// projection fold there; a `they_vulnerable()` term would not).
    ///
    /// **On by default — measured 2026-10-17** (`scripts/ab-landy-opener.sh`
    /// `GATE=1`, `SEED_BASE 1792221503542310373`, 4 608 000 accepted
    /// boards at `ew`, byte-identical at the other three cells by preflight):
    /// plain DD +0.0318 ±0.0009, PD +0.0520, sd-plain +0.0117, SD-PD +0.0316
    /// IMPs per accepted board over the ungated package.  Built from the
    /// four-cell confirmation (docs/archive/research-method-review-closed.md
    /// §6), where the package lost every scorer at `ew`, every top bucket a
    /// rung against a pass, while the same `3NT` wins at `ns`.
    pub landy_opener_rungs_unless_favourable: bool,
    /// `3NT` over their Landy denies a four-card major (§N1p)
    ///
    /// `landy_bba_responder` carries an **ungated**
    /// `3NT`@168 on bare `points(10..)`, and it outranks the values `X`@145.
    /// So every ten-plus-point hand bids `3NT` and never doubles, which caps
    /// the double at nine points — verified, not assumed: `probe-call-reading
    /// --their-2c-landy` reads partner back as `points 8..9`.  On, both `3NT`
    /// rungs gain `len(♥, ..=3) & len(♠, ..=3)`, so the game hands holding
    /// four-plus of a major they showed fall through to the double instead.
    ///
    /// Short stoppers stay welcome — the `stopper_in` terms are untouched, and
    /// nothing else in the table moves, so the 6+ minor transfers @174/173 and
    /// the game-forcing both-minors family @178-175 still outrank the `X`.
    ///
    /// The reading follows for free.  `reading.bid_exclusion` intersects each
    /// rule with what its strictly heavier siblings deny, so restricting `3NT`
    /// widens the double's published reading from `points 8..9` to *8+ hcp,
    /// and with game values four-plus of a major* without a new slug, a new
    /// alert or a `.bbsa` row.
    ///
    /// Why the double and not the notrump: N1d measured taking eight-to-nine
    /// point hands *off* this double at −0.92/−2.53 PD per fired and flipping
    /// them back at +2.0…+5.1, and §N1m's oracle prices defending their major
    /// **doubled** at +3.5…+8.1 IMPs/board in every four-plus-trump bucket at
    /// both vulnerabilities, minimum or maximum, stopper or none.
    ///
    /// Reaches the live BBA table only ([`Self::defense_2c_landy_bba`], on by
    /// default); the stack arm's own ungated `3NT`@170 is left alone.
    ///
    /// **Off by default — measured 2026-08-30 and lost at both colours**
    /// (`scripts/ab-landy-notrump-shape.sh`): −0.0124 non-vulnerable /
    /// −0.0076 vulnerable on plain DD, −0.0012 on the SD-PD arbiter, with the
    /// positive DD-PD column an auto-double artifact.  Kept as an opt-in knob,
    /// not deleted, because it is a single-dummy re-measure candidate.  Inert
    /// while their `2♣` is undeclared or natural.  Re-measured per colour
    /// 2026-09-21 (§N1r step 0): only favourable wins, and that cell ships as
    /// [`Self::landy_notrump_no_major_favourable`].
    pub landy_notrump_no_major: bool,
    /// [`Self::landy_notrump_no_major`] at favourable vulnerability only (§N1r)
    ///
    /// The same restriction on both `3NT` rungs, applied only when they are
    /// vulnerable and we are not — `3NT` is 400 there and down two doubled is
    /// 500.  Inert when [`Self::landy_notrump_no_major`] is on (that knob
    /// applies the restriction at every colour).
    ///
    /// **On by default — measured 2026-09-21** (`scripts/ab-landy-nt-vs-x.sh`,
    /// the all-colour knob priced per vulnerability): at favourable plain DD
    /// +0.0147, PD +0.0127, sd-lead +0.0042 / +0.0023 IMPs/board, every CI
    /// excluding zero; the other three colours lose on sd-lead, so they keep
    /// the ungated `3NT`.
    pub landy_notrump_no_major_favourable: bool,
    /// §N1r row 1 — responder's rebids over opener's answer to our Landy
    /// both-minors splinter (`1NT (2♣) 3♥/3♠ - 3NT -` and `… - 4m -`)
    ///
    /// The splinter table authors opener's answer and its doubled twin and
    /// nothing for responder afterwards, so both nodes were the floor's.  The
    /// row 1 census (`examples/probe-landy-splinter-oracle`, 2026-09-23) found
    /// the floor rebidding **`4♠` over `3NT` on a spade void or singleton** —
    /// the suit responder just splintered in, read as spades bid because the
    /// floor's vector carries no alert column (lia3's phantom-suit class) —
    /// on 2,234 boards at none and 1,140 at both, and passing opener's `4m`
    /// game-force answer on 518 more.  This knob authors the two nodes:
    /// `Pass` over `3NT` (a catch-all — the game is reached, and the floor's
    /// `5♣` pulls priced net negative, its `6♦` pulls roughly break-even), and
    /// the raise to `5m` over `4m` (the game force's completion in an
    /// eight-plus fit).  The `(X)` twins of both nodes carry the same tables.
    /// Contract-level oracle price of the pass alone: +0.0063 / +0.0082
    /// IMPs/board plain / PD at none, +0.0036 / +0.0045 at both.
    ///
    /// The alternative was a `Trie::tombstone` on `4♠` leaving the floor the
    /// rest; the census priced the whole-node pass higher, so the node is
    /// authored (a finite catch-all shadows the floor entirely there).
    ///
    /// **On by default — measured 2026-09-23** (`scripts/ab-landy-splinter-rebids.sh`,
    /// seed 1789977169, 4.608M boards per arm per colour, gates 0 foreign):
    /// none **+0.0055 plain / +0.0078 PD**, both **+0.0039 / +0.0047**
    /// IMPs/board, every CI ±0.0003–0.0004; +3.0 / +3.0 IMPs per fired board.
    /// Residual tails the pass exposes, both floor-owned: their balancing
    /// `(4M)` over the passed `3NT` (≈ 4,400 boards at none, the floor sits
    /// or bids `5m`, never doubles) and their double of it (≈ 1,100 at both,
    /// the floor redoubles on half).  Inert while their `2♣` is undeclared or
    /// natural.
    pub landy_splinter_rebids: bool,
    /// §N1r row 1 arm 2 — opener's `3NT` over our Landy splinter needs a
    /// **double** stopper in the short major (two of A-K-Q), or no four-card
    /// minor; a single stopper with a four-card minor answers `4m`
    ///
    /// The row 1 census (`examples/probe-landy-splinter-oracle`, 2026-09-23)
    /// reversed the sign of the "wastage" idea: two top honours opposite the
    /// splinter's shortness are where `3NT` is *best* (+1.21 / +1.26 IMPs per
    /// seat board over live at none), and the one bucket where `5m` beats
    /// `3NT` is a single stopper with a four-card minor (+0.50 / +0.93 per
    /// seat board at none, +0.69 / +1.18 at both — ≈ +0.002 / +0.003 per
    /// board).  Only the splinter answers move; N1j's two-level takeout
    /// answers keep the plain stopper.  Rides on
    /// [`Self::landy_splinter_rebids`]: responder raises the `4m` to game.
    ///
    /// **Off by default — measured 2026-09-23 as a non-win**
    /// (`scripts/ab-landy-splinter-stopper.sh`, seed 1789977169, 4.608M
    /// boards per arm per colour, gates 0 foreign): DD plain / PD **+0.0020 /
    /// +0.0022** at none and **+0.0019 / +0.0029** at both, every CI clear —
    /// and sd-lead **−0.0003 / −0.0004** and **−0.0008 / −0.0002**, two of the
    /// four CIs touching zero.  The DD win is the clairvoyant-lead seam
    /// against the `3NT` the knob stops declaring — §N1-lia D's mechanism
    /// exactly — so by this lane's rule sd-lead arbitrates and the knob stays
    /// opt-in.  Refinement candidate: the census class is A-K-Q count, so a
    /// bare `A`, `Kx`, `Qxx` and `Jxxx` share a bucket; a cut by exact stopper
    /// type is the next arm if the seat is reopened.  Inert while their `2♣`
    /// is undeclared or natural.
    pub landy_splinter_stopper: bool,
    /// §N1r row 1 item 1–2 — our side's calls when they act over the passed
    /// `3NT` answer to our Landy splinter (`1NT (2♣) 3♥/3♠ - 3NT - - …`)
    ///
    /// - **Their `(X)`**: opener passes; responder runs to five of its longer
    ///   minor (clubs on a tie) on a **void** in the splintered major, else
    ///   passes; opener passes the run.  The floor redoubled half of these at
    ///   both vulnerable.
    /// - **Their `(4M)`** (either major): opener doubles for penalty,
    ///   responder passes it; responder also doubles `(4M)` when the
    ///   overcaller pulls the double (`… (X) - (4M)`).  The floor sat or bid
    ///   `5m` and never doubled a sacrifice against our game force.
    ///
    /// The tails census (`examples/probe-landy-splinter-tails`, 2026-09-23)
    /// priced, IMPs per seat board over live, plain / PD: sitting `3NTx`
    /// +0.96 / +2.01 (none), +1.90 / +2.85 (both); the void run over sitting
    /// +2.9 / +1.5 (none), +2.1 / +0.2 (both); doubling `4M` +2.5 to +3.5
    /// plain in every bucket.  Rides on [`Self::landy_splinter_rebids`].
    ///
    /// **On by default — measured 2026-09-23** (`scripts/ab-landy-splinter-tails.sh`,
    /// seed 1789977169, 4.608M boards per arm per colour, gates 0 foreign):
    /// DD plain / PD **+0.0030 / +0.0024** at none and **+0.0006 / +0.0007**
    /// at both, sd-lead **+0.0009 / +0.0003** and **+0.0003 / +0.0004**
    /// IMPs/board, every CI clear.  Inert while their `2♣` is undeclared or
    /// natural.
    pub landy_splinter_tails: bool,
    /// §N1r row 9 — the values doubler's game rebid over their `(2M)` runout
    /// (`1NT (2♣) X (2♥) - -` and its three siblings)
    ///
    /// At favourable vulnerability [`Self::landy_notrump_no_major_favourable`]
    /// sends the ten-plus hand holding a four-card major through the values
    /// `X` instead of `3NT`.  Over their runout the penalty `X` takes it when
    /// the major is theirs; with a short one it had no authored rebid, so the
    /// floor bid the 8–9 hand's `3♣` with it and opener, reading `X – 3♣` as
    /// `8..11`, jumped to `5♣` (§N1r step 0b's tax census).  On, `3NT`@150 on
    /// `points(10..)` claims those hands and opener passes it; the floor's
    /// `3♣` reads `8..9` again by sibling exclusion.  Dead everywhere but
    /// favourable, where `3NT`@168 caps the double at nine.  The 8–9 hand's
    /// natural `3♣`/`3♦` are authored too, since the floor's own call reads
    /// no sibling exclusion; opener answers them.  All face-gated on
    /// favourable, and only under [`Self::landy_doubler_px`]'s ladder.
    ///
    /// **On by default — measured 2026-09-23** (`scripts/ab-landy-doubler-game.sh`,
    /// seed 1790142988, 4.608M boards per arm at `ew`, gate 0 foreign): DD
    /// plain / PD **+0.0085 / +0.0117**, sd-lead **+0.0078 / +0.0103**
    /// IMPs/board, every CI clear.  Other colours byte-identical by face
    /// gate.  Inert while their `2♣` is undeclared or natural.
    pub landy_doubler_game: bool,
    /// §N1s — a game-forcing Wilkosz `3♦` over their Landy (`1NT (2♣) 3♦`)
    ///
    /// Two five-card suits, at least one a major, `points(10..)`, at `3♦`@181
    /// above both `3NT` rungs.  Opener names a three-card major (the longer,
    /// hearts on a tie) or bids `3NT`; responder raises the right major or
    /// retreats to `3NT` over the wrong one, and opener then bids `4` of the
    /// other major with three of it — so opener declares every 5-3 fit and
    /// every `3NT`.  Their raise over `3♦` (`(3♥)`/`(3♠)`) and their double
    /// are authored.  Dead at favourable by face gate: there the values `X`
    /// already takes these hands, and the census priced it above every
    /// Wilkosz candidate, the per-board oracle included.
    ///
    /// The census (`examples/probe-landy-wilkosz-oracle`, 2026-09-24) priced
    /// the scheme over the live `3NT` at **+0.00061 / +0.00068** plain / PD
    /// IMPs/board at none and **+0.00058 / +0.00074** at both (0.075% /
    /// 0.056% of boards), against a per-board ceiling of +0.0010.
    ///
    /// **On by default — measured 2026-09-24** (`scripts/ab-landy-wilkosz.sh`,
    /// seed 1789977169, 4.608M boards per arm per colour, gates 0 foreign):
    /// DD plain / PD **+0.0005 / +0.0007** at none and **+0.0004 / +0.0006**
    /// at both, sd-lead **+0.0003 / +0.0004** and **+0.0002 / +0.0003**
    /// IMPs/board, every CI clear.  Inert while their `2♣` is undeclared or
    /// natural.
    pub landy_wilkosz: bool,
    /// Jump to `4M` on a strong six-card major over their Landy (§N1p)
    ///
    /// Independent of [`Self::landy_notrump_no_major`] since 2026-08-30.  It
    /// used to be conjoined with it, under a doc claim that the rung "never
    /// fires" alone because the ungated `3NT`@168 swallows the hands — which
    /// was false: `4M`@172/@171 *outranks* 168, so it is the conjunct and not
    /// the weight ladder that suppressed it.  Dropping the conjunct is
    /// behaviour-preserving with both knobs on, so §N1p's measurement is
    /// unaffected.
    ///
    /// What the two settings measure is **not the same experiment**.  With
    /// `landy_notrump_no_major` on, `3NT`@168 denies four-plus of a major and
    /// six of one is four-plus, so `4M` substitutes for the **`X`** — that is
    /// §N1p's `jam vs nt` pair, +5.541 IMPs/fired sd-plain on 1,567 boards,
    /// riding an arm that lost.  Alone, `3NT`@168 is ungated and `4M`
    /// substitutes for the **game** instead — that is what shipped, and the
    /// +5.541 does not transfer to it.
    ///
    /// `4♠`@172 on `len(♠, 6..) & points(10..)` and `4♥`@171 on the heart
    /// twin — natural game bids that jam the whole auction, placed above the
    /// restricted `3NT`@168 and below the transfers so "the transfers still
    /// outrank the double" keeps holding.  Spades outranks hearts because with
    /// 6-6 the better game is `4♠`; no other hand satisfies both.  Weak
    /// six-carders keep defending through the `X`@145 — only the strong ones
    /// jam.
    ///
    /// Opener sits at `4♥ -` / `4♠ -` (`multi_signoff_pass`).  That node is
    /// insurance against a *measured* floor defect — §N1o's forensic caught the
    /// floor cue-bidding this lane's four-level to `6♥` doubled — and it does
    /// forgo slam on the fifteen-plus slice, so it is the first thing to relax
    /// if the arm reads mixed.
    ///
    /// **Default on** — the standalone arm swept every cell
    /// (`scripts/ab-landy-major-jam.sh`, 2026-08-30, SEED_BASE=1788033942,
    /// 4.6M boards/vul, 0.02%/0.03% fired): DD plain +1.443/+1.611
    /// IMPs/fired NV/vul, DD perfect-defense +1.635/+1.957, SD plain
    /// +1.435/+1.600, SD-PD +1.558/+1.866 — eight of eight positive, every
    /// CI excluding 0, isolation gate passed at both vulnerabilities.  The
    /// divergences are purely `3NT` → `4M`; no board gains or loses an
    /// action.  `--no-ns-landy-major-jam` in `bba-gen` for the off arm.
    pub landy_major_jam: bool,
    /// Lia's counter-defense ladder over their Landy `2♣` (§N1-lia, package B)
    ///
    /// Lia is **IntoBridge's AI**, probed by hand on cuebids.com — no code, so
    /// the table below is a reading of her play, and the first reading was
    /// **wrong**.  It had the ladder inverted (weak transfers at the two
    /// level, natural invitations at the three) and both the 2026-08-31
    /// measured loss and its 2026-09-01 repair were built on that misreading;
    /// this knob was **redefined in place** 2026-09-01 to what she actually
    /// plays, since it never shipped and its off state is byte-identical.  The
    /// superseded semantics are pinned by sha in the campaign doc.
    ///
    /// That corrected build then **measured a loss** on 2026-09-01
    /// (`ab-landy-lia2.sh`, SEED_BASE 1788264406, control sha `32242d63`,
    /// 4.608M boards/arm/vul): plain DD **−0.0077 ±0.0009** NV and **−0.0059
    /// ±0.0010** BV, PD −0.0127 / −0.0172, both isolation gates 0-foreign.
    /// The forensic split it by leg — the **club** leg won (+0.0126 NV /
    /// +0.0137 BV per board) and the **diamond** leg lost (−0.0201 /
    /// −0.0181) — so the ladder below is the refinement that keeps the first
    /// and re-cuts the second, and it owes its own arm.
    ///
    /// Her rungs, and our band for each (she states shape, not strength, so
    /// the bands are ours):
    ///
    /// * `2♠` / `2NT` — **six-card minors**, invitational or better and
    ///   uncapped (`comp:landy-minor`; clubs and diamonds respectively).
    ///   Responder names the step below its suit and opener answers off one
    ///   three-rung table: the step below the completion is a **super-accept**
    ///   (`comp:landy-super`, maximum with three-card support), `3NT` is the
    ///   maximum without one, and the completion is the minimum default — so
    ///   opener declares on the common branch, which is the half of the N1h
    ///   right-siding trade the lia2 arm proved was worth keeping (its
    ///   same-contract-other-seat bucket cost −0.0014 / −0.0023 per board).
    /// * `X` — the shared values double, **narrowed** to two-plus in each
    ///   major.  With the takeout below it, this is the both-minors hand that
    ///   has defense in their suits.
    /// * `2♥` — the one both-minors takeout, in two bands and with **no major
    ///   term**: 4+♣ 4+♦ invitational-or-better at @144, and a weak 5+♣ /
    ///   exactly-4♦ band at @143 for the 4-7 hand no other rung reaches.
    ///   Below the double, so what arrives here at strength is the hand with
    ///   a *short* major; the answer priority reverses (a four-card minor
    ///   before notrump, `2NT` = spade stopper, `2♠` = neither, `3NT` = the
    ///   maximum accepting).  Lia's shape contains the splinters', so under
    ///   this knob the splinters outrank the takeout instead of being
    ///   disjoint from it.
    /// * `3♦`@142 / `3♣`@141 — six-card **sign-offs** at most seven points,
    ///   ranked over the weak `2♦`@140, whose ceiling rises to eight HCP to
    ///   take everything they leave.  `3♦` is re-gated to **excessive**
    ///   diamonds — seven, or six with two of the top three — because the
    ///   arm's two worst cells were both a merely-long diamond sign-off
    ///   against the base arm's wide transfer (`3♣ → 2♦` −36,875 plain NV,
    ///   `3♣ → 3♦` −36,119).
    ///
    /// Both `3NT` rungs and the jam are untouched, and
    /// [`Self::defense_2c_landy_weak_2d_cap`] keeps governing the base arm
    /// only — it caps a rung this ladder has re-cut.  The `4m` slam try and
    /// [`Self::landy_minor_slam_answer`]'s answer re-hang on every leg, and
    /// on the `3NT` acceptance too — the uncapped rungs owe it
    /// (`docs/minor-transfer-slam.md`).
    ///
    /// Read only under [`Self::defense_2c_landy_bba`] (the shipped ladder it
    /// modifies).  **Off by default — measured a loss 2026-09-01 and the
    /// refinement's own A/B is owed**; a permutation, so it cannot be
    /// decomposed.  Inert while their `2♣` is undeclared or natural.
    pub defense_2c_landy_lia: bool,
    /// Sort the Landy counter's two-level majors by **strength**, not by
    /// major shortness (§N1q)
    ///
    /// The N1j table gives the both-minors hand two game-forcing takeouts
    /// (`2♥`/`2♠`, 4+♦ 4+♣ with *exactly* a doubleton in the bid major) and two
    /// game-forcing splinters (`3♥`/`3♠`, 0-1 there).  A **weak** both-minor
    /// hand has no call at all, and an **invitational** 4-4 hand has none
    /// either.  This knob re-sorts the two two-level rungs by how much the hand
    /// holds instead:
    ///
    /// * `2♥`@141 — 4+♦ 4+♣ **five-four or better**, at most seven points, in
    ///   the low block beside the `2♦` escape it outranks (so 5♦-4♣ takes out
    ///   and single-suited diamonds keep the escape).  Carries the escape's
    ///   `natural_floor` bounds.  Opener answers with a minor only — the weak
    ///   band has no notrump rung.
    /// * `2♠`@177 — 4+♦ 4+♣, four-four allowed, invitational or better
    ///   (`points(8..)`), above the transfers so a 6-4 hand shows the picture.
    ///   Opener answers `2NT`/`3♣`/`3♦`/`3NT`, and responder's rebid carries
    ///   the game force; there is no shortness left to ask about, so both
    ///   answer tables are new.
    /// * `3♥`/`3♠` — the N1j splinters unchanged, re-weighted to 179/178 above
    ///   `2♠` (the strength rung's shape contains theirs, as under
    ///   [`Self::defense_2c_landy_lia`]).
    ///
    /// The census that sized it (4.608M boards of the lia3 control arm,
    /// `1NT (2♣)` reached at responder on 17.8%): the weak 5-4 band is
    /// **1.77% of all boards** and passes 59.6% of the time today, and the
    /// invitational-or-better 4-4 band is **2.67%**, of which 28.0% doubles
    /// today and 12.8% passes.
    ///
    /// Read only under [`Self::defense_2c_landy_bba`] and **inert** under
    /// [`Self::defense_2c_landy_lia`], which re-cuts the same two rungs.  **On
    /// by default since 2026-09-20** (third arm, below).  The first build (the whole 8+ band at `2♠`, opener's
    /// `3NT`@160 accept, `5m` on ten over the pick) measured a loss 2026-09-18
    /// (−0.0029 plain both-vul); the flip arm — a short major and no six-card
    /// minor at 8-9, no accept, `5m` on thirteen — is what the knob now
    /// switches on, and it measured a **non-win** 2026-09-19: plain +0.0067
    /// NV / +0.0006 both-vul, PD −0.0031 / −0.0076 (the win|loss doubling-
    /// artifact row NV, wash|loss vulnerable).  The scored re-solve puts the
    /// deficit in three families of floor phantoms at unauthored nodes (our
    /// `3NT` in the weak rung's contested tails, opener's `4♣` over the making
    /// `3NT` raise, responder's `3NT` at 8-9 over their raise) — sat, the arm
    /// reads +0.0075 / +0.0055 NV — plus the vulnerable 8-9 takeout losing to
    /// §N1m's penalty double of their advance.  The third arm authored those
    /// nodes — `Pass` rails at the phantoms, and opener's `3NT` over their
    /// raise of `2♠` gated at seventeen with a stopper `Pass` below — and won
    /// all four cells 2026-09-20 (4.608M boards/arm/vul): plain **+0.0078 NV /
    /// +0.0050 both-vul**, PD **+0.0070 / +0.0026**, sd-lead +0.0096 / +0.0075
    /// plain and +0.0087 / +0.0054 PD.  The vulnerable 8-9 takeout is still a
    /// losing cell inside that win (−8,563 IMPs plain); a colour gate on the
    /// band is the next arm (`docs/one-notrump-competitive.md` §N1q).
    pub defense_2c_landy_strength_majors: bool,
    /// Opener's later double in the §N1q lane: takeout after the weak `2♥`,
    /// penalty after the strong `2♠`
    ///
    /// A modifier of [`Self::defense_2c_landy_strength_majors`], measured as
    /// its own arm.  Over their cheap `(2♠)` raise of our weak `2♥`, opener's
    /// `X`@120 is **takeout** — three-plus in each minor and no spade stopper,
    /// so responder picks a minor; over their raise of our strong `2♠`,
    /// opener's `X`@140 is **penalty** (`comp:landy-penalty`, `.penalty()`),
    /// four-plus of the major they raised.  The polarity is the lane's house
    /// rule and nothing mechanises it, so both are authored as explicit rules
    /// (`docs/pdi.md`).  Off, both seats keep only the picks and the `Pass`@0.
    /// **On by default since 2026-09-21**: with its two tails authored
    /// (`2♥ (2♠) X (XX)` and opener's seat at `2♥ (2♠) X - 3m (3♠)`) it read
    /// plain +0.00010 ±0.00010 NV and +0.00004 ±0.00010 both-vul, sd-lead
    /// positive in all four cells (run 4, `ab-results/landy-strength4`).
    pub defense_2c_landy_strength_doubles: bool,
    /// Gate the 8-9 half of the §N1q `2♠` to non-vulnerable
    ///
    /// A modifier of [`Self::defense_2c_landy_strength_majors`], measured as
    /// its own arm.  Run 3's vulnerable `X → 2♠` cell read −8,563 plain on
    /// 9,625 boards: vulnerable, the 8-9 short-major hand is worth more as the
    /// values `X` feeding §N1m's penalty conversion than as a both-minors
    /// takeout.  On, that half of the rule carries `!vulnerable()` and the
    /// hand falls back to the ladder's `X`; ten-plus is unchanged at both
    /// colours, and so is a hand under 8 HCP, which the `X` (`hcp(8..)`)
    /// would refuse — run 4 gated on `points` alone and the `2♠ → X` cell's
    /// +9,238 plain was cancelled by 9,529 seven-counts falling to `Pass`.
    /// **On by default since 2026-09-21**: the repaired arm read plain +0.0018
    /// ±0.0003 both-vul on 9,623 boards, PD a wash, sd-lead plain +0.0013
    /// ±0.0004 (run 5, `ab-results/landy-strength5`).  Re-measured
    /// 2026-10-16 with `--wide-1nt`: plain DD win at `both` (+0.0009 ±0.0003),
    /// loss at `ns` (−0.0008 ±0.0003); kept on as a recorded trade-off
    /// (`docs/archive/research-method-review-closed.md` §6).
    pub defense_2c_landy_strength_nv_invite: bool,
    /// Responder sits opener's `3NT` answer to its stopper cue
    /// (`1NT (2♣) 2NT - 3♣ - 3M - 3NT -`, and the diamond twin)
    ///
    /// The seat is unauthored, and with §N1q's majors on (the default since
    /// 2026-09-20) the floor pulls the `3NT` to `4♣` — 426 / 510 boards at
    /// −3,099 / −2,882 plain, identical across §N1q's three runs.  The knob is
    /// not in the book there: the floor reads it through its regime input
    /// (`docs/ai-bidder/card-manifold.md`).  On, a `Pass` rail owns the seat:
    /// responder cued the stopper it holds and opener supplied the other.
    /// **On by default since 2026-09-21**: plain +0.0012 both-vul / +0.0009 NV,
    /// PD +0.0013 / +0.0012, sd-lead agreeing (run 4).
    pub landy_recue_signoff: bool,
    /// Keep the `Pass`@0 catch-all on the Landy doubler's rebid ladder
    /// (§N1-lia, package A — **on** preserves the shipped `px` arm)
    ///
    /// The catch-all is measured wrong and shipped anyway
    /// ([`Self::landy_doubler_px`]'s caveat): it gives the node finite mass at
    /// three trumps or fewer, shadowing a floor that was already acting there
    /// at a cost of **−14,171 IMPs plain non-vulnerable** (+889 vulnerable).
    /// Off, the short hands fall through to the floor's takeout-shaped values
    /// double, which opener pulls to `3NT` ~49.5% of the time — the working
    /// mechanism nobody authored.
    ///
    /// The deletion was blocked on disclosure, not arithmetic: the same `X`
    /// at the same seat would be book-penalty at four-plus and floor-takeout
    /// below it under one `comp:landy-penalty` tag that claimed four-plus.
    /// §N1-lia re-words the tag to **"length or honour strength in their
    /// major"** — one claim across every cell, so the arms differ only in the
    /// rule, never in disclosure — which is what unblocks this arm.
    ///
    /// **Off by default — measured 2026-08-30** (`ab-landy-lia-doubler.sh`,
    /// 4.6M boards/vul): deleting the catch-all won **+0.0036 ±0.0002**
    /// plain NV / **+0.0014 ±0.0003** BV IMPs/board, sd-lead confirming
    /// (+0.0032 / +0.0009); the PD loss (−0.0027 / −0.0044) is the
    /// pre-registered doubling artifact.  On preserves the historical `px`
    /// arm.  Read wherever [`Self::landy_doubler_rebids`] /
    /// [`Self::landy_doubler_px`] / [`Self::landy_doubler_white`] build the
    /// seat.
    pub landy_doubler_catchall: bool,
    /// The Landy doubler re-doubles on exactly three trumps to **two of the
    /// top three honors** (§N1-lia, package A)
    ///
    /// `X`@154 on `len(major, 3..=3) & top_honors(major, 2..)`, under the
    /// same `comp:landy-penalty` tag and `.penalty()` as the `X`@155 above
    /// it.  The sibling lane's re-slice priced `len3 hon1` at −0.75/+0.37
    /// plain per fired (the lone honor *is* the stopper that made `3NT`
    /// real) but `hon2+` is genuinely unmeasured — at KQx or better the
    /// holding is trump tricks, not a stopper spent on defense.
    ///
    /// **On by default — measured 2026-08-30** (`ab-landy-lia-doubler.sh`,
    /// adjacent pair vs the no-catch-all arm): **+0.0008 ±0.0001** plain
    /// IMPs/board at *both* vulnerabilities, and the sd-lead tie-break keeps
    /// +2.0–2.3 IMPs/fired — at KQx or better the holding really is trump
    /// tricks.  The sibling lane's lone-honor caveat did not carry over.
    pub landy_doubler_three_honors: bool,
    /// The Landy doubler re-doubles on exactly three **small** trumps
    /// (§N1-lia, package A)
    ///
    /// `X`@153 on `len(major, 3..=3) & top_honors(major, ..=1)` — the
    /// complement cell of [`Self::landy_doubler_three_honors`], mirroring the
    /// sibling pair `nt_high_overcall_x_leave_in` / `_three`.  The sibling
    /// re-slice priced `len3 hon0` **positive** (+0.62/+1.85 plain per
    /// fired): with nothing wasted in their suit the double is pure values,
    /// and partner's pull lands somewhere real.
    ///
    /// **On by default — measured 2026-08-30** (`ab-landy-lia-doubler.sh`,
    /// adjacent pair vs the honors cell): **+0.0104 ±0.0005** plain NV /
    /// **+0.0118 ±0.0006** BV IMPs/board.  Most of the per-fired margin is
    /// the DD-lead artifact — sd-lead shrinks it to +0.0007 ±0.0005 NV /
    /// +0.0020 ±0.0006 BV — but the tie-break stays above zero at both
    /// vulnerabilities, so the cell ships.
    pub landy_doubler_three_small: bool,
    /// South African Texas at the four level over their Landy `2♣`
    /// (§N1-lia, package C)
    ///
    /// The `4♣`/`4♦` seat is floor-owned today, so the jam declares from the
    /// wrong side and a 16+ hand cannot look for slam.  On, the
    /// [`Self::landy_major_jam`] rung rides a transfer instead: `4♦`@170 → ♠
    /// / `4♣`@169 → ♥ (`4♦` outranks `4♣` as `4♠`@172 outranks `4♥`@171
    /// today — 6-6 wants spades), carrying the jam's gate
    /// (`points(landy_texas_floor..) & len(major, 6..)`), opener completing
    /// via the uncontested `complete_texas`.  The freed direct `4♥`/`4♠`
    /// become the uncontested NF slam-try tier verbatim
    /// (`hcp(15..=direct_4m_max)`, `slam_try_answer` + the RKCB ladder
    /// above), and a 16+ hand transfers
    /// and drives its own `4NT` (`texas_slam_drive_rebid`).  The drive seat
    /// carries a `Pass`@0 sit rail the uncontested twin does not need: there
    /// `instinct()` never pulls a completed transfer, but this lane's floor is
    /// the learned one §N1o caught cue-bidding a dead four-level to `6♥`
    /// doubled.
    ///
    /// **Default on since 2026-08-31** — the A/B swept all eight cells
    /// (`scripts/ab-landy-texas.sh`, +0.616 / +0.711 IMPs per fired plain,
    /// +0.816 / +0.996 PD).  It won for the half the design expected to be
    /// unmeasurable: 96% of divergent boards are the *same* contract played
    /// from the other seat, and the slam reroute reaches the five level on 5
    /// of 2211.  Double dummy is blind to right-siding's *concealment*, not to
    /// its *lead direction* — a different declarer puts a different defender
    /// on lead, and the solver prices that.  sd-lead, where the leader is
    /// blind, keeps the sign at a third the size (+0.220 / +0.352).
    ///
    /// Read only under [`Self::landy_major_jam`] (it moves that rung's call).
    /// Inert while their `2♣` is undeclared or natural.
    pub landy_texas: bool,
    /// The points floor on the four-level game rungs over their Landy `2♣`
    /// (the jam's `points(10..)`, and [`Self::landy_texas`]'s transfers)
    ///
    /// Default `10` — the shipped jam gate verbatim.  Exists so the floor can
    /// be swept as its own arm later; §N1-lia's package C does **not** sweep
    /// it (that package changes only which call carries the hand).
    pub landy_texas_floor: u8,
    // --- competition/support_double.rs
    /// Support doubles/redoubles for the majors
    ///
    /// Extends opener's support double/redouble to the major-major auction
    /// `1♥ - 1♠ (X)` — or an overcall below `2♠`.  The minor-opening pairs are
    /// always on (shipped).
    ///
    /// **Default on** — measured vs BBA 2/1 (204.8k boards/arm/vul): plain DD
    /// wash (−0.0004/+0.0004, CIs straddle 0), perfect-defense +0.97/+1.69
    /// IMPs/fired NV/vul (vul CI excludes 0) — the plain-wash + PD-gain ship
    /// row (~0.10% fired).  `--no-ns-major-support-double` in `bba-gen` for the
    /// off arm.
    pub major_support_double: bool,
    // --- competition/two_suiters.rs
    /// Unusual-vs-unusual over their two-suiter showing both majors
    ///
    /// Responder's structure over the opponents' two-suiters over our `1♥`/`1♠`
    /// opening — their both-minors `(2NT)` and their Michaels cue of our own
    /// major.
    ///
    /// **Default on** — measured vs BBA 2/1 (204.8k boards/arm/vul): plain DD
    /// +0.0019/+0.0018 IMPs/board NV/vul (both CIs exclude 0; +1.43/+1.58
    /// IMPs/fired, ~0.12% fired), perfect-defense the same sign.
    /// `--no-ns-uvu-over-majors` in `bba-gen` for the off arm.
    ///
    /// Book construction only.  This cell once *also* gated the inference
    /// walk's hand-written two-suiter reading; that reader was retired in
    /// favour of the authored rules' own projection (chop 1 of
    /// `docs/reader-retirement.md`), so the reading is now owned by
    /// [`table_alerts`][field@crate::bidding::ReadingProfile::table_alerts].
    pub uvu_over_majors: bool,
    /// Unusual-vs-unusual over their both-majors Michaels of our **minor**
    /// opening (`1♣ (2♣)` / `1♦ (2♦)`)
    ///
    /// The minor twin of [`Self::uvu_over_majors`]: `2♥` = limit-plus raise of
    /// our minor, `2♠` = GF with 5+ in the unbid minor, `X` = values with a
    /// major we can punish, naturals in the minors.  Also retires the generic
    /// table's negative double at this node, which asks for 4-4 majors
    /// against a cue that *shows* both majors.
    ///
    /// **Off by default, and unmeasurable against the anchor** — the live
    /// EPBot never bids a Michaels cue over a minor opening (`def1-c`/`def1-d`
    /// probes, 2026-08-14, zero cues in 5000 hands each; the MB.TXT row is
    /// 2009 legacy), so no A/B has a trigger.  Authored for coherence with
    /// `defense_2c_landy_cues` (the same cue skeleton over our 1NT) and for
    /// non-BBA fields, where Michaels over a minor is common.
    pub uvu_over_minors: bool,
    // --- competition/uvu.rs
    /// Author unusual-vs-unusual at all
    ///
    /// The Unusual-vs-Unusual structure over our `1NT` when an opponent
    /// overcalls a both-minors `2NT` (Section 5d).  Responder's `X` is penalty
    /// ("I can beat ≥1 of their suits"); the constructive answers are cue-bids
    /// — `3♣` = INV+ Stayman or 5+♠, `3♦` = INV+ 5+♥, `4♣`/`4♦` = FG+
    /// 5-5-majors splinters — with symmetric Smolen after the `3♣`→`3♦` denial.
    /// `3NT` is to play, and Pass is the finite catch-all.
    ///
    /// **Default on**: the constructive cues are DD-robust (A/B +0.6–2.6
    /// IMPs/board per call vs the passing floor) and the auction was previously
    /// unauthored.
    pub uvu: bool,
    /// HCP floor on the unusual-vs-unusual double
    ///
    /// Responder's penalty-double HCP floor over `1NT (2NT)` — the A/B sweep
    /// knob for "I can penalize one of their suits".  **Default 9**, the A/B
    /// best.
    pub uvu_x_floor: u8,
    /// Points floor on the unusual-vs-unusual cue
    ///
    /// Responder's INV+ cue-bid floor over `1NT (2NT)`, in points.  **Default
    /// 8**, the A/B best.
    pub uvu_cue_floor: u8,
    /// Length floor on the natural escape over their two-suiter
    ///
    /// Responder's weak natural `3♥`/`3♠` escape over `1NT (2NT)`.  **Default
    /// 6** — a clean six-bagger; `5` lets a five-card major escape when
    /// defending the both-minors overcall looks bad, and is the A/B sweep knob.
    pub uvu_natural_floor: u8,
}

impl Default for CompetitionKnobs {
    fn default() -> Self {
        Self {
            cue_raise_answer: true,
            modern_double_answer: true,
            modern_double_both_majors: true,
            other_major_takeout_double: true,
            cue_minor_raise_answer: true,
            delayed_cue: false,
            free_bids: false,
            free_bid_floor: 6,
            free_1nt_floor: 6,
            free_bid_quality: false,
            free_bid_style: FreeBidStyle::Forcing,
            high_overcall_responses: false,
            nt_high_overcall_responses: true,
            nt_high_overcall_3nt_stopper: false,
            nt_3c_transfers: false,
            nt_high_overcall_x_major_at_four: true,
            nt_high_overcall_x_leave_in: true,
            nt_high_overcall_x_leave_in_three: false,
            nt_high_overcall_x_leave_in_unless_unfavourable: true,
            direct_3nt_stopper: true,
            natural_floor: (5, 0),
            relay_floor: (6, 0),
            lebensohl_style: LebensohlStyle::Transfer,
            lebensohl_signoff_raise: Some((24, 23)),
            defense_2c_landy_cues: false,
            defense_2c_landy_transfer: true,
            defense_2c_landy_cue_floor: true,
            defense_2c_landy_low_minors: false,
            defense_2c_landy_hcp_rungs: false,
            defense_2c_landy_fit_answers: true,
            defense_2c_landy_competition: true,
            defense_2c_landy_bba: true,
            defense_2c_landy_weak_2d_cap: true,
            negative_double_shape: NegativeDoubleShape::Modern,
            cachalot_contested_x: true,
            weak_two_competition: false,
            strong_two_competition: true,
            competition_over_diamond_transfer: true,
            diamond_transfer_responder_captain: true,
            competition_over_transfer: false,
            competition_over_minor_transfer: true,
            competition_over_stayman: true,
            jordan_truscott: true,
            weak_new_suit_rebid: true,
            weak_new_suit_extras: true,
            weak_new_suit_length: 6,
            doubled_notrump_pass: true,
            doubled_notrump_max_length: 4,
            redouble_answer: true,
            splinter_doubled: true,
            double_style: DoubleStyle::Optional,
            penalty_double_leave_in: true,
            double_override: None,
            two_diamond_double: None,
            penalty_pass: Some((4, 4, true)),
            trap_pass: true,
            trap_pass_unless_unfavourable: true,
            competitive_4333: Competitive4333::Suppress,
            multi_stopper_ask: MultiStopperAsk::Off,
            multi_weak_escape: Some(6),
            multi_balance: false,
            multi_kokish_kraft: true,
            multi_minor_slam_try: Some(13),
            multi_doubler_major: true,
            multi_px_split: false,
            multi_doubler_notrump: true,
            multi_doubler_minimum_notrump: true,
            landy_minor_slam_answer: true,
            landy_doubler_rebids: false,
            landy_doubler_px: true,
            landy_doubler_white: false,
            landy_opener_px: true,
            landy_opener_rungs: true,
            landy_opener_rungs_unless_favourable: true,
            landy_notrump_no_major: false,
            landy_notrump_no_major_favourable: true,
            landy_splinter_rebids: true,
            landy_splinter_stopper: false,
            landy_splinter_tails: true,
            landy_doubler_game: true,
            landy_wilkosz: true,
            landy_major_jam: true,
            defense_2c_landy_lia: false,
            defense_2c_landy_strength_majors: true,
            defense_2c_landy_strength_doubles: true,
            defense_2c_landy_strength_nv_invite: true,
            landy_recue_signoff: true,
            landy_doubler_catchall: false,
            landy_doubler_three_honors: true,
            landy_doubler_three_small: true,
            landy_texas: true,
            landy_texas_floor: 10,
            major_support_double: true,
            uvu_over_majors: true,
            uvu_over_minors: false,
            uvu: true,
            uvu_x_floor: 9,
            uvu_cue_floor: 8,
            uvu_natural_floor: 6,
        }
    }
}

/// The defensive book's build-time knobs
///
/// Each field is one build-time setting; *derived* readings stay functions of
/// the module that owns them rather than becoming fields, so the "one knob, one
/// home" invariant stays explicit.  The Landy/Woolsey strength band is *not*
/// here: one band serves both families and lives on
/// [`convention_points`][field@crate::bidding::inference::ReadingProfile::convention_points],
/// where the sampler's readers can also reach it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DefenseKnobs {
    // --- defense.rs
    /// Prefer the longest suit when advancing partner's takeout double
    ///
    /// The suit discipline of the flat advance of partner's takeout double of a
    /// one-of-a-suit opening (`(1t) X - ?`).  **On by default** (the shipped
    /// behavior): the natural-advance weight climbs with suit length, so the
    /// advancer bids the **longest** suit and breaks equal-length ties toward
    /// the higher-ranking one (a major over a minor, spades over hearts) —
    /// standard takeout-double advancing.
    ///
    /// Off (`bba-gen --no-ns-longest-advance`) every eligible 4+ suit scores
    /// alike, so the advance is a single flat rule and the classifier's argmax
    /// tie-break bids the **highest-ranking** suit regardless of length —
    /// holding five clubs and four spades it advances `1♠`, not `2♣`.
    pub longest_first_advance_enabled: bool,
    /// Let a weak penalty pass yield to a four-card unbid major
    ///
    /// **Off by default.**  On (`bba-gen --ns-advance-pass-yield`), the penalty
    /// pass's trump-stack legs yield when the hand is *below the cue band*
    /// (`hcp ≤ 9`) **and** holds a 4+ unbid major: a weak advancer with a major
    /// has a constructive home the penalty conversion would bury, so instead of
    /// converting the double it advances on the normal longest-first ladder
    /// (which may still land in a longer minor).
    ///
    /// Strong sits (10+) stand regardless — restricting *them* is the refuted
    /// cap migration (`ab-results/advance-penalty-pass/`, −2 IMPs/fired on both
    /// scorers).  The A/B knob for `scripts/ab-advance-pass-yield.sh`.
    pub advance_pass_yield_major_enabled: bool,
    // --- defense/overcall.rs
    /// Shape gate for the natural penalty double of their `1NT`
    ///
    /// Which shapes earn the natural penalty double of their `1NT`.
    /// **[`DoubleShape::Balanced`] by default** — a flat 15+; shapely hands
    /// would rather declare.  [`DoubleShape::SemiBalanced`] adds 5422/6322/7222
    /// and [`DoubleShape::Any`] doubles every 15+ hand regardless of shape; the
    /// HCP floor is untouched (it lives in
    /// [`natural_double_floor`][field@crate::bidding::inference::ReadingProfile::natural_double_floor],
    /// 15), so this only widens the *shape* gate.  An A/B knob
    /// (`examples/ab-landy --ns-double-shape balanced|semibal|any`).
    pub natural_double_shape: DoubleShape,
    /// Logit weight of the natural penalty double of their `1NT`
    ///
    /// In centinats; **130 by default** — 1.3, above the 1.0 suit overcall, so a
    /// strong one-suiter doubles.  Drop it below 100 to make suit overcalls
    /// outrank the double: the realistic "strong suit vs `X`" test.  An A/B knob
    /// (`bba-match --ns-double-weight`).
    pub natural_double_weight: i16,
    /// Support gate on the takeout double's 12+ tier
    ///
    /// **[`TakeoutSupport::Strict`] by default** (the shipped fix — the
    /// takeout-support A/B, see `docs/ai-bidder/21gf-ledger.md`): 3+ cards in
    /// every unbid suit, so off-shape one-suiters overcall — or wait for the
    /// shape-free 17+ tier — instead of doubling and pulling to the three level.
    /// [`TakeoutSupport::Off`] reproduces the historical book;
    /// [`TakeoutSupport::Lenient`] tolerates one doubleton.  An A/B knob
    /// (`bba-gen --ns-takeout-support off|lenient|strict`).
    pub takeout_support: TakeoutSupport,
    /// Suppress a takeout double on a weak flat 4-3-3-3
    ///
    /// **Shipped default-on**: a flat 4-3-3-3 has no ruffing value, so a
    /// takeout double on 12–14 HCP overbids.  The shape gate rejects those
    /// hands so they route to Pass instead.  A paired BBA A/B (409.6k
    /// boards/arm/vulnerability, seed 1783443667) scored it a plain-DD **and**
    /// perfect-defense win at both vulnerabilities, every 95% CI excluding
    /// zero: plain +0.0187 (NV) / +0.0385 (vul), PD +0.0566 / +0.0755
    /// IMPs/board; about 1.2% fired.  `false` restores the old double.
    ///
    /// Read once while the defensive books and deterministic floor are built;
    /// the resulting constraint closure captures the value.
    pub suppress_flat_4333_takeout: bool,
    /// Suppress a takeout double on a weak 5-3-3-2
    ///
    /// **Shipped default-on.**  A 12–13 HCP 5-3-3-2 has no four-card suit, so
    /// the double cannot find a 4-4 fit and instead buries the unbid five-card
    /// suit.  The hand routes to its natural overcall.  A paired BBA A/B
    /// (409.6k boards/arm/vulnerability, seed 1783451581) scored a plain-DD
    /// and perfect-defense win at both vulnerabilities, every 95% CI excluding
    /// zero: plain +0.0191 (NV) / +0.0401 (vul), PD +0.0601 / +0.0773
    /// IMPs/board; about 1.2% fired.  `false` restores the old double.
    pub suppress_5332_takeout: bool,
    /// Suppress a weak 4-4-3-2 takeout double over a major opening
    ///
    /// A 12–13 HCP 4-4-3-2 short in the opponents' suit is a takeout shape,
    /// but the anchor split shows the loss over **major** openings: −3.2 to
    /// −3.8 IMPs/divergence whether or not we hold the one unbid four-card
    /// major.  The opponents have announced a fit and the minimum double is
    /// outgunned, forcing partner to the two level.  **Default off** pending
    /// the opener-suit A/B; on routes the hand to Pass.
    pub suppress_4432_vs_major: bool,
    /// Suppress a weak 4-4-3-2 takeout double over a minor opening
    ///
    /// The mildest 4-4-3-2 slice (−1.39 IMPs/divergence; the 4-4-major subset
    /// is a wash) is the classic takeout of a minor showing the majors.  It is
    /// likely kept and remains available for the opener-suit A/B.  **Default
    /// off**; on routes the hand to Pass.
    pub suppress_4432_vs_minor: bool,
    /// Suppress a takeout double with an unbid five-card major
    ///
    /// Show the major directly rather than doubling and risking partner
    /// bidding our short suit.  Over a weak two, the 12+ shapely double would
    /// otherwise outscore the natural major overcall; only the 12–16 HCP tier
    /// is redirected because 17+ reaches the separate strong-double rule.
    /// **Shipped default-on.**  A paired BBA A/B (409.6k
    /// boards/arm/vulnerability, seed 1783631820) won on plain DD,
    /// perfect-defense, and single-dummy lead at both vulnerabilities, every
    /// 95% CI excluding zero: plain +0.0190 (NV) / +0.0493 (vul), PD +0.0892 /
    /// +0.1129, sd-lead +0.0124 / +0.0413 IMPs/board; about 2% fired.  `false`
    /// restores the old double.
    pub suppress_5card_major_takeout: bool,
    /// Suppress a takeout double with an unbid six-card minor
    ///
    /// The generalization of [`suppress_5card_major_takeout`]: bar the double
    /// whenever we hold a suit long enough to overcall naturally — five for a
    /// major, six for a minor.  `TakeoutSupport::Strict` demands three cards in
    /// every unbid suit, so a 6-3-3-1 sails through the shape gate and buries
    /// its long minor; 45 of the 69 boards in the BEN `X` → `2♦` residue
    /// (−119 plain / −157 PD) hold exactly such a suit.  **Default off**
    /// pending its A/B; on routes the hand to its natural overcall.
    ///
    /// [`suppress_5card_major_takeout`]: Self::suppress_5card_major_takeout
    pub suppress_long_minor_takeout: bool,
    /// Split the overcall/double seam by level, and author the doubler's rebids
    ///
    /// A hand too strong for a natural overcall has to double whatever its
    /// shape — a strength problem, not a fitting one — but "too strong" is
    /// cheaper at the one level than at the two.  `true` drops the strong
    /// double's floor (and the **2-level** overcall's ceiling with it) by one
    /// HCP while the 1-level ceiling stays put, so at the seam the cheap
    /// 1-level overcall still outscores the double and only the awkward
    /// two-level one-suiter moves.  Composes with the HCP-gauged partition
    /// ([`strong_double_hcp`]) only; the legacy `points` path ignores it.
    ///
    /// The same switch authors the doubler's rebids over a minimum advance
    /// (the `doubler-rebid` package), because routing those hands into a node
    /// with no authored continuation is measuring an incomplete convention.
    /// **Default off** pending its A/B.
    ///
    /// [`strong_double_hcp`]: Self::strong_double_hcp
    pub defensive_seam_split: bool,
    /// Use disciplined strength bands for natural suit overcalls
    ///
    /// `true` (the **default**, the shipped fix) raises the 1-level cap to 17
    /// and sets the 2-level band to `points(11..=17)` — opening values before a
    /// below-their-suit 2-level overcall, the standard discipline.  `false`
    /// reproduces the flat `points(8..=16)` at both levels.  An A/B knob
    /// (`bba-gen --ns-overcall-discipline on|off`).
    pub overcall_discipline: bool,
    /// Use a weak single-jump overcall in an unbid major
    ///
    /// **On by default.**  An exactly six-card major with
    /// `points(8..)` and at most 11 HCP jumps one level over their one-of-a-suit
    /// opening instead of making the cheapest natural overcall.  The bands are
    /// disjoint: stronger six-card hands and every five-card hand retain the
    /// simple overcall, while seven-card preempts remain the floor's separate
    /// decision.  The jump is natural, weak, and non-forcing; its advance uses
    /// the existing natural-preempt floor rather than an artificial relay.
    ///
    /// Shipped after the shared BEN/BBA `Defensive/book/round-1` residual won
    /// or washed against both references and SD-PD did not refute it. `false`
    /// restores the historical simple `1M` overcall; see
    /// `scripts/ab-direct-weak-jump-overcall.sh`.
    pub direct_weak_jump_overcall: bool,
    /// Extend the weak single-jump treatment to `(1♣) 2♦`
    ///
    /// **On by default.**  An exactly six-card diamond suit with
    /// `points(8..)` and at most 11 HCP jumps to `2♦` over their `1♣`
    /// opening.  Five-card and 12+ HCP diamond hands retain the simple `1♦`
    /// overcall.  No other minor-opening/overcall pair is affected. `false`
    /// restores the simple `1♦` overcall.
    pub direct_minor_weak_jump_overcall: bool,
    /// The point floor of both weak single jumps (`2M`, `(1♣) 2♦`)
    ///
    /// **4 by default** (8 until 2026-11-30, 5 until 2026-12-01).  A lower
    /// floor lets the six-card hand that would otherwise pass jump instead;
    /// BBA jumps on six cards and 5–7 HCP (BBA anchor `bc64fc7a`, lead 6).
    /// Floor 5 won plain against floor 8 in all four cells, +0.0012 to
    /// +0.0030 IMPs/board (`scripts/ab-weak-jump-floor.sh`); floor 4 wins
    /// only with partner reading 5
    /// ([`weak_jump_overcall_read_points`](Self::weak_jump_overcall_read_points)).
    pub weak_jump_overcall_points: u8,
    /// The point floor partner *reads* on the weak single jumps
    ///
    /// **`Some(5)` by default** (since 2026-12-01; `None` reads the
    /// bidding floor, [`weak_jump_overcall_points`](Self::weak_jump_overcall_points)).
    /// `Some(n)` keeps the jump's trigger at that floor but declares and
    /// projects `points(n..)`, so advancer competes as over the `n` floor.
    /// Floor 4 washed against 5 because advancer, reading the lower floor,
    /// stopped raising (`scripts/ab-weak-jump-floor4.sh`); floor 4 read as 5
    /// keeps the new jumps and the old raises and won plain against floor 5
    /// (`scripts/ab-weak-jump-read-floor.sh`).  Knob-on, the reading is an
    /// approximation of the live gate ([`reads_as`](crate::bidding::constraint::reads_as)).
    pub weak_jump_overcall_read_points: Option<u8>,
    /// A seven-card suit below the double jump's HCP floor makes the weak
    /// single jump (`(1♦) 2♥` on seven hearts and 0–4 HCP)
    ///
    /// **On by default** (since 2026-12-02; off, such a hand passes).  BBA
    /// jumps to `2M` there
    /// (anchor `bc64fc7a` lead 6: seven cards on 0–4 HCP, 123 rows,
    /// −521 plain / −405 PD, about three times the six-card rows' cost a
    /// row).  The hand has fewer points than the floor, so it takes the
    /// extra card instead.  Partner reads the six-card jump
    /// ([`reads_as`](crate::bidding::constraint::reads_as)): read as itself
    /// (six or seven cards, no point floor) it measured a plain loss, as
    /// advancer stopped competing over the ordinary jump
    /// (`scripts/ab-weak-jump-read-floor.sh`); read as six it won plain in
    /// all four cells vs BBA (`scripts/ab-weak-jump-seven-hidden.sh`).
    pub weak_jump_seven_card: bool,
    /// The seven-card double jump overcall (`(1♣) 3♦`, `(1♦) 3♥`)
    ///
    /// **On by default** (since 2026-11-30).  An exactly seven-card suit
    /// with 5–10 HCP jumps to the three level where the cheapest overcall is
    /// at the one level, instead of overcalling at the one level
    /// (docs/defensive-overcalls.md O6; BBA anchor `bc64fc7a`, lead 7).  It
    /// won plain in all four cells, +0.0024 to +0.0052 IMPs/board; see
    /// `scripts/ab-double-jump-overcall.sh`.  `false` restores the simple
    /// overcall.
    pub double_jump_overcall: bool,
    /// Allow a good four-card natural overcall
    ///
    /// A natural direct overcall on exactly four cards when the suit holds at
    /// least five HCP.  Opt-in; the default `false` is byte-identical.
    pub overcall_four_card: bool,
    /// Let a passed hand make the disciplined two-level overcall lighter
    ///
    /// `true` (the **default**, folded into base in the A5 pass) relaxes the
    /// floor to 9+ for a passed hand only: it cannot hold opening values anyway,
    /// so the 11+ floor would all but forbid the safe, useful light overcall
    /// (partner is a limited captain).  Wash-positive on every scorer.  `false`
    /// applies the opening-values 11+ floor to every seat.
    ///
    /// Only affects the disciplined 2-level overcall
    /// ([`overcall_discipline`][Self::overcall_discipline] on); the 1-level
    /// floor is untouched.  An A/B knob
    /// (`bba-gen --no-ns-passed-hand-overcall` to disable).
    pub passed_hand_overcall: bool,
    /// Demand extra strength for a two-level minor overcall
    ///
    /// `false` (the **default**) keeps the disciplined 11+ 2-level band for
    /// minors.  `true` raises it to `15..=17` — a strong single-suiter —
    /// stranding the losing 11–14 single-suited minor overcalls into Pass
    /// (partner reopens); majors and the 1-level are untouched.
    ///
    /// An A/B candidate: the anchor bleeds on the 2-level minor overcall across
    /// every points/shape/vul band, and sd-lead confirms the loss is real, not
    /// obstruction the blind lead recovers.  `bba-gen
    /// --ns-two-level-minor-overcall-tight`.
    pub two_level_minor_overcall_tight: bool,
    /// Demand extra strength for a two-level minor overcall **only when
    /// vulnerable**
    ///
    /// `false` (the **default**) keeps the disciplined band at every
    /// vulnerability.  `true` raises the floor to 15 vulnerable only —
    /// non-vul is byte-identical by construction, so the non-vul plain-DD
    /// veto that refuted the all-vulnerability
    /// [`two_level_minor_overcall_tight`][Self::two_level_minor_overcall_tight]
    /// arm (its profitable non-vul sacrifices vs a reference that never
    /// penalty-doubles) cannot recur.  That arm's vulnerable cells measured
    /// plain-wash / SD-PD-win, and the BEN anchor charges the same
    /// vulnerable slice on both scorers; see docs/defensive-overcalls.md
    /// §O4.  Ignored while the all-vulnerability knob is on; the opt-in
    /// four-card variant ([`overcall_four_card`][Self::overcall_four_card])
    /// is not gated.  `bba-gen --ns-two-level-minor-overcall-vul-tight`.
    pub two_level_minor_overcall_vul_tight: bool,
    /// Use suit quality in the two-level natural-overcall gate
    ///
    /// **Off by default.**  Reserved for the O4 quality-gate experiment; the
    /// rule builder deliberately leaves it inert until that constraint and its
    /// calibrated formula land.
    pub two_level_overcall_quality: bool,
    /// Bar an unbid five-card major from the natural `1NT` overcall
    ///
    /// `false` (the **default**) lets a 15–18 balanced hand with a five-card
    /// major overcall `1NT`, burying the suit.  `true` caps each **unbid** major
    /// at four cards, so length in opener's major remains allowed but the other
    /// major is shown naturally even when that requires a two-level overcall.
    ///
    /// An A/B candidate: the anchor shows 5-card majors buried in the `1NT`
    /// overcall missing the major game BBA reaches.  `bba-gen
    /// --ns-nt-overcall-no-major`.
    pub nt_overcall_no_major: bool,
    /// Prefer a one-level major overcall to `1NT`
    ///
    /// **Off by default.**  Like [`nt_overcall_no_major`][Self::nt_overcall_no_major],
    /// but caps an unbid five-card major only when it can be bid at the one
    /// level.  Thus a five-card heart suit is still allowed in `1NT` over
    /// `(1♠)`.  The stricter knob wins when both are set.
    pub nt_overcall_prefer_one_level_major: bool,
    /// Confine the `1NT` overcall's major denial to 15–17 HCP
    ///
    /// **Off by default**, and inert unless
    /// [`nt_overcall_no_major`][Self::nt_overcall_no_major] or
    /// [`nt_overcall_prefer_one_level_major`][Self::nt_overcall_prefer_one_level_major]
    /// is set.  On, an 18-count keeps `1NT` with a five-card major.  The
    /// 2026-08-13 forensic (docs/defensive-overcalls.md, O1 trigger) found the
    /// 15–17 cell carries 80% of the node's loss while 18 HCP is its least
    /// lossy cell, so a full-band denial dilutes itself.  Measured a
    /// non-replicating wash vs BBA 2026-10-12 (the advancer under-reads the
    /// overcall; see the doc's O1 section).  `bba-gen
    /// --ns-nt-overcall-major-band`.
    pub nt_overcall_major_band: bool,
    /// Allow the natural `1NT` overcall without a stopper
    ///
    /// **Off by default.**  On, the balanced 15–18 HCP arm drops
    /// `stopper_in_their_suits()` while retaining the configured major-suit
    /// preference.
    pub nt_overcall_without_stopper: bool,
    /// Optional HCP seam between natural overcalls and the strong double
    ///
    /// When `Some(n)`, the "too strong to overcall" partition edge is gauged in
    /// raw HCP: the strong-tier double of their suit opening becomes `hcp(n..)`
    /// and every natural-overcall band trades its `points` top for `hcp(..n)`,
    /// so no strength is orphaned between "overcall" and "double first, then
    /// bid".  `None` restores the legacy `points(17..)` tier and
    /// `points(..=17)` tops.
    ///
    /// The strong tier exists to promise partner *defensive tricks* — a
    /// high-card statement.  Its legacy `points(17..)` was HCP-flavored under
    /// the legacy scale, but rule-of-N+8 reads a 5-4 fourteen-count 17+: the
    /// shaped 14–16 HCP hands then double first (or overflow the overcall band
    /// top into the tier) and lose to the natural overcall — the point-count
    /// remnant's X↔bid seam, both mirror directions CI-clear.  `Some(18)` keeps
    /// 17-HCP shaped hands overcalling, the forensic winners.
    ///
    /// **Default `Some(18)`** (fix-vs-shipped, 1M boards/vul + 50k sd/vul,
    /// 24.pdd 12.3M–14.3M + 22.3M: plain DD +0.0105 ± 0.0012 NV / +0.0115 ±
    /// 0.0016 vul, PD +0.0114/+0.0126, **sd-lead +0.0159 ± 0.0054 / +0.0115 ±
    /// 0.0072** — every bracket, both vuls, CIs clear).
    pub strong_double_hcp: Option<u8>,
    // --- defense/nt_dont.rs
    /// Minimum length for direct DONT's one-suiter
    ///
    /// The `X` for ♣/♦/♥ and the natural `2♠` for spades; **5 by default**.  Set
    /// it to 6 to bid only with a six-card suit, passing five-card one-suiters —
    /// the `X` bucket is the DD loser, so insisting only with real shape trades
    /// action for safety, toward the always-pass optimum.  An A/B knob; no
    /// effect unless
    /// [`NotrumpDefense::DirectDont`][crate::bidding::american::NotrumpDefense::DirectDont]
    /// is the active system.
    pub direct_dont_one_suiter_min: u8,
    /// Allow four-four two-suiters in direct DONT
    ///
    /// Whether DONT's two-suiters (`2♣`/`2♦`/`2♥`) accept a flat 4-4, else 5-4+;
    /// **on by default** — DONT is traditionally a 4-4 method (M6.2d).  Off,
    /// only 5-4+ two-suiters compete: tighter, fewer auctions.  An A/B knob, no
    /// effect unless DONT is on.
    pub direct_dont_four_four: bool,
    /// Raw points-floor cell for direct DONT's double
    ///
    /// **This is the raw cell, not the effective floor**: `0` is a sentinel the
    /// module resolves to the natural-overcall floor
    /// ([`natural_overcall_points`][field@crate::bidding::inference::ReadingProfile::natural_overcall_points],
    /// 8).  **0 by default**, therefore byte-identical to inheriting 8.
    ///
    /// Raise it so only strong one-suiters double and 8–11 hands pass — the `X`
    /// bucket is the DD loser, so this trades action for safety exactly as
    /// [`direct_dont_one_suiter_min`][Self::direct_dont_one_suiter_min] does for
    /// length.  An A/B knob, no effect unless DONT is on.
    pub direct_dont_x_floor: u8,
    // --- defense/nt_woolsey.rs
    // --- defense/weak_two_nt_advance.rs
    /// Author advances of our `2NT` overcall of their weak two
    ///
    /// Advancer's Gladiator structure over our `2NT` overcall of their weak two
    /// in a **major**.  **Off by default** — measured null and faintly negative.
    ///
    /// Before this, the `2NT` overcall had **no continuations at all**: the book
    /// authors advances of the takeout double and of Leaping Michaels, but
    /// nothing at `(2M) 2NT - ?`, so advancer dropped to the instinct floor.
    /// That is the same structural hole that voided the
    /// [`weak_two_cue`][Self::weak_two_cue] measurement, except this call is a
    /// shipped default rather than an opt-in.
    ///
    /// The scheme is Gladiator lifted one level, minus its invitational tier —
    /// at 16–17 opposite there is no room to invite, so it is `3♣` or game:
    ///
    /// ```text
    /// (2♥) 2NT - 3♣    relay: weak, 5+ ♦, wants a 3-level partscore
    /// (2♥) 2NT - 3♦    game-forcing, 5+ ♦
    /// (2♥) 2NT - 3♥    cue = Stayman: exactly 4 ♠, game values, not flat
    /// (2♥) 2NT - 3♠    game-forcing, 5+ ♠
    /// (2♥) 2NT - 3NT   balanced game, to play
    ///
    /// (2♥) 2NT - 3♣ - 3♦        forced, pass-or-correct, says nothing about diamonds
    /// (2♥) 2NT - 3♣ - 3♦ - 3♥  cue = 6+ ♦, long enough that 4♦ is safe
    /// (2♥) 2NT - 3♣ - 3♦ - -   play 3♦
    /// ```
    ///
    /// Two deliberate gaps, both `for now`.  Advancer's `3♠` and above in the
    /// relay auction are unauthored, which means a *weak* hand with the other
    /// major has no landing spot and passes `2NT` — its correction would be
    /// exactly that `3♠`.  And over their `2♠` the delayed cue *is* `3♠`, so
    /// that whole rebid node is omitted rather than half-authored.
    ///
    /// The structure's game threshold tracks
    /// [`weak_two_notrump_points`][Self::weak_two_notrump_points]'s floor, so a
    /// widened band raises it instead of silently keeping a tierless structure
    /// calibrated for 16.  A/B knob (`bba-gen --ns-weak-two-nt-advances`).
    pub weak_two_notrump_advances_enabled: bool,
    // --- defense/advance_minor_jump.rs
    /// Author invitational minor jumps after partner's takeout double
    ///
    /// **On by default**, and a no-op unless
    /// [`rich_advance_double_enabled`][Self::rich_advance_double_enabled] is on.
    /// A three-level jump in a *minor* (`(1♥) X - 3♣`, `(1♠) X - 3♦`, …) shows
    /// an invitational one-suiter — a real 5-card suit, 10–12, **denying a
    /// 4-card unbid major** (with one the advancer cues opener's suit to find
    /// the 4-4 major fit).
    ///
    /// It ranks *below* the notrump ladder, so a stopper still prefers
    /// `1NT`/`2NT`/`3NT`; the jump is the residual for the no-stopper shapely
    /// invite that would otherwise have to cue.  Game-forcing minors (13+) are
    /// capped out and still cue or bid a stopped `3NT`.  The doubler, strong but
    /// stopperless, re-asks for a stopper by cueing their suit (a Western cue);
    /// the advancer bids the right-sided `3NT` with a stopper, else the minor
    /// game.
    ///
    /// Two-seed A/B: SIG+ in all four cells (plain ≥ PD → constructive).  Turn
    /// off with `bba-gen --no-ns-advance-minor-jump`.
    pub advance_minor_jump_enabled: bool,
    // --- defense/nt_defense.rs
    /// Extend the notrump defense to the balancing seat
    ///
    /// Whether the natural defense to their `1NT` is also authored in the
    /// *balancing* seat, `(1NT) - - ?`.  **Off by default** (opt-in A/B): off
    /// leaves the balancing seat to the instinct floor — the source of the toxic
    /// balancing doubles.  On, the balancing seat reuses `defense_to_notrump`
    /// instead.  An A/B knob (`bba-match --ns-balancing`).
    pub notrump_balancing_enabled: bool,
    /// Raw-HCP floor under the natural two-level overcall of their `1NT`
    ///
    /// **M1** of the `(1NT) 2♦` mirror forensic
    /// ([defensive-overcalls.md](../../docs/defensive-overcalls.md)).  The four
    /// natural two-level overcalls are gated `points(8..=14)`, and `point_count`
    /// is HCP **plus distribution**, so a 5-5 six-count reaches the floor: the
    /// ≤7-HCP tail is 12.3% of the lane and the only slice in the forensic that
    /// is negative on **both** scorers at **both** vulnerabilities (264 bd,
    /// −120 plain / −158 PD).
    ///
    /// **Default `0` (off) since 2026-10-16**, after shipping at `8` on
    /// 2026-08-23 as one package with
    /// [`natural_overcall_advance_enabled`][Self::natural_overcall_advance_enabled].
    /// With the advance on in both arms, the floor on its own loses on every
    /// scorer: floor 8 − floor 0 read plain DD −0.0071 to −0.0076 IMPs per
    /// accepted 1NT board in the bisect and −0.0074 to −0.0085 in the sweep,
    /// PD and SD-PD negative too; floors 7 and 9 lose as well, and the loss
    /// grows with the floor.  The package's win was the advance.  Floors 1–6
    /// bid as `0`: the points band already holds every overcall to 6+ HCP.
    /// `0` reissues the rule with no HCP term at all, rather than an inert
    /// `hcp(0..)`.  It does **not** touch
    /// [`natural_overcall_points`][field@crate::bidding::inference::ReadingProfile::natural_overcall_points],
    /// which is a *reading* knob shared with the DONT and Meckwell one-suiter
    /// floors.  An A/B knob (`bba-gen --ns-nt-overcall-hcp-floor`).
    pub natural_overcall_hcp_floor: u8,
    /// Author the advance of our natural two-level overcall of their `1NT`
    ///
    /// **M2** of the same forensic: `(1NT) 2x - ?` has no authored node, so
    /// the advance is the instinct floor — whose `2NT` rung fired on 33 boards
    /// of the `2♦` lane at −4.09 IMPs/board plain, failing 26 times (the worst
    /// board bids `2NT` into a 15–17 opener on 17 combined HCP and plays it
    /// four down).  On, the advance is a book node: `Pass` as the finite
    /// catch-all, a constructive raise, a game raise of a major, and a natural
    /// non-forcing new suit at the two level — **no notrump rung at all**,
    /// since our side is capped near 25 HCP opposite a strong `1NT`.
    ///
    /// **Shipped default-on 2026-08-23** as one package with
    /// [`natural_overcall_hcp_floor`][Self::natural_overcall_hcp_floor] — its own
    /// effect (~−0.0013 IMPs/board of an arm across all four suits) is below a
    /// single A/B's resolution, so it is a correctness fix riding a measured
    /// win, never separately confirmed.  No effect unless
    /// [`NotrumpDefense::Natural`][crate::bidding::american::NotrumpDefense::Natural]
    /// is the active system.  An A/B knob (`bba-gen --ns-nt-overcall-advance`).
    pub natural_overcall_advance_enabled: bool,
    // --- defense/nt_xx_runout.rs
    /// Author a DONT-style runout after their redouble of our penalty `X` of their `1NT`
    ///
    /// `(1NT) X (XX)`, direct seat, natural defense only.  **On by default**
    /// with [`xx_dont_major_first`][Self::xx_dont_major_first] =
    /// [`XxMajorFirst::Longer`], shipped 2026-10-21 on a win in every cell on
    /// [plain DD, PD-P] (`scripts/ab-xx-dont-major-first.sh` at 2×,
    /// `scripts/ab-xx-dont-pdp.sh`).
    /// Their `1NT` and our `X` are both 15+, so the advancer is broke and a
    /// values pass has no hands: the advancer's pass is **forcing** and DONT's
    /// escapes apply — `2♣` = ♣ + a higher suit, `2♦` = ♦ + a major, `2♥` =
    /// both majors (all 4-4+, alerted), `2♠` = five-plus spades, and the pass
    /// = a 5+ one-suiter in ♣/♦/♥ or any 4-3-3-3, after which the doubler
    /// relays `2♣` (never passes) and the advancer names the suit.  The
    /// doubler answers the two-suiters pass-or-correct, an SOS redouble
    /// rescues a doubled two-suiter, and every later double of theirs is sat.
    /// Off, both nodes belong to the floor (the net).  Scheme, sources and
    /// tables: `docs/defensive-overcalls.md` § "The DONT-style runout after
    /// `(1NT) X (XX)`"; code in `american/defense/nt_xx_runout.rs`.
    ///
    /// **An alternative to
    /// [`xx_runout_rails`][crate::bidding::instinct::InstinctProfile::xx_runout_rails],
    /// not a complement:** a book node with finite mass shadows the floor, so
    /// with both on this package answers at every node it keys — `(1NT) X
    /// (XX)` and `(1NT) X (XX) - -` among them — and the rails never fire there.
    /// Reading-active: its alerted calls and forcing pass publish their shapes.
    /// An A/B knob (`bba-gen`/`ben-gen --no-ns-xx-dont-runout`, `ab-dump-sd
    /// --on-no-ns-xx-dont-runout`/`--off-no-ns-xx-dont-runout`).
    pub xx_dont_runout: bool,
    /// Which weak two-suiters at `(1NT) X (XX)` run to a five-card major first
    ///
    /// Default [`XxMajorFirst::Longer`] (shipped 2026-10-21 with
    /// [`xx_dont_runout`][Self::xx_dont_runout]; `AtLeastAsLong` measured the
    /// same to 10⁻⁴ and moves more hands).  [`XxMajorFirst::Off`] is the
    /// package as first built.  The two other modes send a five-plus major with a shorter four-plus minor (or, under
    /// [`XxMajorFirst::AtLeastAsLong`], an equal one) to `2♠` or the forcing
    /// pass instead of the `2♣`/`2♦` two-suiter.  Inert unless
    /// [`xx_dont_runout`][Self::xx_dont_runout] is on, so the undeclared mirror
    /// needs no pin of its own.  Reading-active.  An A/B knob (`bba-gen
    /// --ns-xx-dont-major-first`, `ab-dump-sd
    /// --on-ns-xx-dont-major-first`/`--off-ns-xx-dont-major-first`).
    pub xx_dont_major_first: XxMajorFirst,
    // --- defense/nt_doubled_runout.rs
    /// Author the natural runout after they double our `1NT` overcall
    ///
    /// **Default on** (shipped 2026-11-05: won 4/4 cells plain and PD vs
    /// BBA, +0.0012…+0.0024 plain IMPs/board, `scripts/ab-nt-doubled-runout.sh`;
    /// `docs/defensive-overcalls.md`).  At `(1t) 1NT (X)` the advancer
    /// runs to a five-plus suit or the longer minor of a 4-4 bust under 8
    /// HCP, redoubles on 7+, else passes; the overcaller passes the escape,
    /// sits for their double of it, and runs to its own five-plus suit in the
    /// balancing seat.  The mirror of the instinct floor's runout of our
    /// doubled `1NT` opening, which the net-floored defensive lane never
    /// reaches (the BBA-relabel net bids a phantom `3♦` there).  Off, every
    /// node belongs to the floor.  Reading-active: the escapes and the
    /// redouble publish their constraints.  An A/B knob (`bba-gen`/`ben-gen
    /// --no-ns-nt-doubled-runout`, `ab-dump-sd --on-no-ns-nt-doubled-runout`/
    /// `--off-no-ns-nt-doubled-runout`).  Code in
    /// `american/defense/nt_doubled_runout.rs`.
    pub nt_overcall_doubled_runout: bool,
    // --- defense/nt_stayman_doubled.rs
    /// Author systems on after they double the Stayman of our `1NT` overcall
    ///
    /// `(1t) 1NT - 2♣ (X)` and `(1t) 1NT - 2♣ - 2♦/2♥/2♠ (X)`, by the same
    /// entries as our `1NT` opening
    /// ([`competition_over_stayman`][CompetitionKnobs::competition_over_stayman],
    /// which this does not read).  The overcaller bids a four-card major or
    /// `2♦` with a club stopper, redoubles on five good clubs, and passes
    /// without a stopper; the Stayman bidder then re-asks with `XX` or plays
    /// the uncontested tree.
    ///
    /// **Default on** (jdh8, 2026-12-18); off, no rows compile and every node
    /// belongs to the floor.  Why: the ladder reads `2♣` as no suit at all and passes, so we play
    /// `2♣` doubled.  The trace found 78 such boards of 409,600, net minus
    /// ladder +450 plain / +330 PD IMPs.  Read 2026-12-18 against BBA
    /// (`scripts/ab-nt-overcall-stayman-doubled.sh`): the ladder wins plain
    /// 4/4 (+0.0009 to +0.0012 IMPs/board) and `american()` is non-inferior
    /// 4/4.
    ///
    /// Ours alone: an undeclared opponent's answer keeps the floor's reading.
    /// Inert unless
    /// [`nt_overcall_systems_on`][field@crate::bidding::ReadingProfile::nt_overcall_systems_on]
    /// grafts the tree it rebases onto, and over a major while
    /// [`nt_overcall_gladiator`][field@crate::bidding::ReadingProfile::nt_overcall_gladiator]
    /// is on, where `2♣` is a relay.  Reading-active.  A book node, so it
    /// moves `american()` as well as the ladder arm.  An A/B knob (`bba-gen
    /// --no-ns-nt-overcall-stayman-doubled`).
    pub nt_overcall_stayman_doubled: bool,
    // --- defense/leaping_michaels.rs
    /// Author Leaping Michaels over their weak two
    ///
    /// Over their weak two, a jump to `4♣`/`4♦` names a 5-5 two-suiter with
    /// game-forcing values: over a major it is a minor plus the *other* major;
    /// over `2♦` the `4♦` cue shows both majors and `4♣` shows clubs plus a
    /// major.
    ///
    /// **On by default** — the authored advances make it a clear DD win
    /// (+1.090/+1.452 IMPs/board, none/both), and the inference reading lets the
    /// live-search bidder price the advance (and reach slam) on top; see
    /// `docs/ai-bidder/21gf-ledger.md`.  Off recovers the pre-Leaping-Michaels
    /// weak-two defense.
    pub leaping_michaels_enabled: bool,
    // --- defense/weak_two_defense.rs
    /// Author the weak-two pass as the complement of stronger actions
    ///
    /// On, `defense_to_weak_two`'s Pass rule reads `points(..17)` — the negative
    /// inference of declining the shape-free `points(17..)` takeout double,
    /// exactly as `defense_to_suit` already documents its own tier.  Off
    /// restores the `hcp(0..)` catch-all, which projects ⊤ on all five axes the
    /// nets read.
    ///
    /// Argmax-inert at the node itself (a 17+ hand already scored 1.2 for the
    /// double against 0.0 for the pass), but the reading feeds
    /// [`push_inference`][crate::bidding::features], so the neural floor sees
    /// different inputs downstream.  The ceiling is sound only because that tier
    /// is **shape-free**: it accepts every 17+ hand, so no hand that could have
    /// passed is excluded.  A shaped tier would leave holes at every strength
    /// and no ceiling would be authorable — which is why the analogous `1NT -`
    /// (90.7% ⊤ on all five axes in the census) cannot be fixed this way.
    ///
    /// **Default off — REFUTED** (204.8k bd/vul, `SEED_BASE` 1785083246: plain
    /// DD **−0.0028 ± 0.0017** NV / −0.0012 ± 0.0022 vul, PD +0.0005 ± 0.0022 /
    /// +0.0015 ± 0.0026, 0.45%/0.38% fired).  A sounder reading that bids worse:
    /// plain DD loses NV with a CI clear of zero and PD washes, and
    /// `loss | wash` never ships default-on.  The mechanism is the C1 encoding
    /// failure, not the bridge — capping the passer should make us *more*
    /// cautious, yet every one of the five worst boards is the ON arm
    /// overbidding into a double (6NT-X, 7♦-X, 5♦-X).  `push_inference` hands
    /// the net the raw `{min, max}` pair, so `max/37` moves 1.00 → 0.43 on a
    /// seat it was trained to see as ⊤ and it answers out of distribution.
    ///
    /// Kept opt-in as a single-dummy and post-retrain **re-measure candidate**:
    /// the reading itself is strictly sounder, and an F2b-style evaluator twin
    /// selected on this knob would price it fairly.
    pub weak_two_pass_gate: bool,
    /// Require the `2NT` overcall to have the wide-notrump shape
    ///
    /// Widens the `2NT` overcall of their weak two from strict `balanced()`
    /// shape to `two_notrump_wide_shape` (2–4 majors, 2–6 minors).
    /// `balanced()` in this crate is exactly 4333/4432/5332, so today a 6322
    /// with a solid six-card minor and their suit stopped has **no** `2NT` — it
    /// doubles or passes.  BBA's own `2NT` bucket is 88–94% balanced with minors
    /// running to five, so the rejected tail is real hands.
    ///
    /// **Default off — WASH over two seeds** (204.8k bd/arm/vul; seed 1785085719
    /// plain +0.0008 ± 0.0008 NV / +0.0008 ± 0.0009 vul, PD +0.0010/+0.0011;
    /// seed 1785086925 plain +0.0002 ± 0.0008 / −0.0001 ± 0.0008, PD
    /// +0.0005/+0.0002).  Seed 1 came back positive in all four cells (+0.77 to
    /// +1.63 IMPs/fired) and seed 2 did not replicate it (one cell mildly
    /// negative); pooled, every CI still straddles zero.  The `wash | wash`
    /// tiebreak is naturalness, and it argues the *other* way here: Cohen,
    /// kwbridge and the St Andrews notes all specify **balanced** for this bid,
    /// so the narrow rule is the textbook one and this widening is the trial.
    /// Opt-in.
    pub weak_two_notrump_shape: bool,
    /// Author jump overcalls over their weak two
    ///
    /// A jump in a new suit below `3NT`: one trick higher than the cheapest
    /// overcall, so one trick more of hand — **six-plus cards and three more
    /// points** than the natural band, natural, non-forcing, strongly
    /// invitational.  Only three such calls exist below `3NT` (`3♥`/`3♠` over
    /// `2♦`, `3♠` over `2♥`); BBA authors none of them, so this is an addition
    /// rather than a catch-up.
    ///
    /// **Default off — LOST 4/4** (204.8k bd/vul, seed 1785085719: plain
    /// −0.0008 ± 0.0007 NV / −0.0010 ± 0.0008 vul, PD −0.0012/−0.0011; −1.05 to
    /// −1.61 IMPs/fired).  The trace is the classic case against *strong* jump
    /// overcalls: the jump eats the room the strength wanted.
    ///
    /// ```text
    /// on:  (2♦) 3♥ - 4♦ - 4♥ - - -     off: (2♦) 2♥ - 6♥ - - -
    /// on:  (2♦) 3♥ - 4♥ - - -          off: (2♦) 2♥ - 3♣ - 3♥ - 5♣ - - -
    /// ```
    ///
    /// The authoring makes it worse than it needs to be: `points(13..=19)` at
    /// weight 1.1 **overlaps** the natural `points(10..=16)` at weight 1.0, so
    /// every 13–16 six-carder stops overcalling cheaply and jumps — precisely
    /// the hands that wanted advancer to have room.  A retry should make the
    /// bands disjoint (jump 17+, or cap the natural at 12 on six-card hands)
    /// before concluding anything about jump overcalls as such.
    pub weak_two_jump_overcall: bool,
    /// Use disciplined bands for suit overcalls of their weak two
    ///
    /// On, the natural suit overcall of their weak two demands more when **we**
    /// are vulnerable: 12–17 at the two level and 15–17 at the three.
    /// Non-vulnerable keeps the flat band
    /// ([`weak_two_overcall_points`][Self::weak_two_overcall_points], default
    /// 10–16); off, the flat band applies at every vulnerability.
    ///
    /// **Default on**, shipped on a `win | win`, 8/8 cells over two seeds
    /// (`SEED_BASE` 1785092622 / 1785093604, 204.8k bd/arm/vul vs BBA 2/1),
    /// pooled:
    ///
    /// | `-v` | fired | plain DD | PD |
    /// | --- | --- | --- | --- |
    /// | none | 0.00% | **0.0000 ± 0.0000** | 0.0000 ± 0.0000 |
    /// | ns | 0.62% | **+0.0026 ± 0.0018** | +0.0136 ± 0.0022 |
    /// | both | 0.67% | **+0.0029 ± 0.0020** | +0.0182 ± 0.0024 |
    ///
    /// The `none` row is a free null control rather than a result: with nobody
    /// vulnerable the rule reduces to the same `points(lo..=hi)` it replaced, so
    /// it *must* read exactly zero on zero divergences, and a non-zero there
    /// would have meant the vulnerability conjunct was miswired and the other
    /// two rows meaningless.
    ///
    /// The vulnerability conjunct is not a guess — it is what separated the
    /// earlier exploratory measurement.  Run flat at 12:17:15:17 against the
    /// shipped band, two seeds, 204.8k bd/arm/vul (`SEED_BASE` 1785088050 /
    /// 1785088953):
    ///
    /// | `-v` | we vulnerable? | plain DD | PD |
    /// | --- | --- | --- | --- |
    /// | none | no | −0.0024 / −0.0029 | +0.0136 / +0.0132 |
    /// | ns | **yes** | **+0.0048 / +0.0026** | +0.0165 / +0.0137 |
    /// | both | **yes** | **+0.0063 / +0.0032** | +0.0223 / +0.0172 |
    ///
    /// `none` and `both` are symmetric vulnerabilities and cannot tell our risk
    /// from theirs; `ns` (we vulnerable, they not) is the cell that can, and
    /// plain DD splits monotonically on **our** vulnerability with nothing left
    /// over — so `vulnerable()` is the predicate and `they_vulnerable()` is
    /// refuted.
    ///
    /// Note the PD column wins everywhere, including the cell plain DD loses.
    /// That is PD doing what PD does to a light overcall the field would never
    /// double, and on its own it is the doubling artifact; the plain-DD half is
    /// the one that flips, and it flips the way bridge says it should.  A/B knob
    /// (`bba-gen --ns-weak-two-overcall-discipline`).
    pub weak_two_overcall_discipline: bool,
    /// Author the natural cue-bid over their weak two
    ///
    /// The direct cue of their *major* weak two as Michaels: `3♥` over `2♥` /
    /// `3♠` over `2♠` = the other major plus an unspecified minor, 5-5.  This is
    /// what BBA bids there (`probe-bba-constraints --mode def2-h`: ♠ 5–6,
    /// longest minor 5–6, ♥ 0–2, 0% balanced) and what
    /// [`cue`][field@crate::bidding::ReadingProfile::cue] already *reads* a
    /// direct cue as — so knob-off the book authors a call the reader is waiting
    /// for.
    ///
    /// Deliberately **not** extended to `3♦` over their `2♦`: BBA never bids it
    /// (no `3♦` bucket at all in `--mode def2-d`), the cheap `2♥`/`2♠` overcalls
    /// already carry a major, and `4♦` Leaping Michaels covers the strong
    /// both-majors hand.
    ///
    /// **Default off, and its A/B is VOID** — not a verdict on Michaels.  The
    /// advancer has no node: the seat-fanned rows wire continuations for the
    /// takeout double and Leaping Michaels only, so `(2♠) 3♠ -` drops to the
    /// floor, which *redoubles the cue* — the phantom-suit disaster in the
    /// flesh.
    ///
    /// ```text
    /// on:  - (2♠) 3♠ (X) XX - - -
    ///      (playing 3♠ redoubled — in their suit)
    /// on:  (2♠) 3♠ (X) 4♥ (4♠) - - X (XX) - - 4NT (X) 5♦ - 5♥ - 6♥ (X) - - -
    /// ```
    ///
    /// Measured −0.78 to −2.63 IMPs/fired, which is the missing continuation
    /// talking.  Author advancer's structure (pick the major, relay for the
    /// minor, and an SOS/pass-or-correct after their double) before
    /// re-measuring.
    pub weak_two_cue: bool,
    /// Inclusive HCP band for the `2NT` overcall of their weak two
    ///
    /// **(16, 17) by default** — 15-counts pass and 18-counts double, two
    /// disjoint wins that compose.  The literature splits — Cohen and the Bridge
    /// Bulletin say 15–18, kwbridge 14–18, the St Andrews notes 16–18 — and
    /// BBA's own direct-seat bucket is **15–17, median 16**
    /// (`probe-bba-constraints --mode def2-h`).  Measurement says both edges of
    /// the old 15–18 were wrong, and *independently* so.  The two one-point
    /// trims act on disjoint hand classes, so each diverges from 15–18 only at
    /// its own end — and a 15-count is some three times as common as an
    /// 18-count, which is why trimming the floor moves twice the mass:
    ///
    /// | band | trims | fired | plain NV/vul | PD NV/vul |
    /// | --- | --- | --- | --- | --- |
    /// | 15–17 | 18s → double | 0.06% | +0.0009 / +0.0004 | +0.0014 / +0.0007 |
    /// | 16–18 | 15s → pass | 0.09% | +0.0006 / +0.0007 | +0.0024 / +0.0018 |
    /// | **16–17** | both | 0.16% | **+0.0015 / +0.0011** | **+0.0037 / +0.0025** |
    ///
    /// (IMPs/board, mean of seeds 1785088050 and 1785088953, 204.8k bd/arm/vul
    /// vs BBA 2/1; pooled CI ±0.0008 plain, ±0.0009 PD.)  The 16–17 row is the
    /// sum of the two above it to within noise on every cell, which is the tell
    /// that they compose rather than compete.
    ///
    /// The hands land where the system already wants them: an 18-count meets the
    /// takeout double's `points(17..)`, and *that* is the classic
    /// double-then-notrump auction.  A balanced 15 with a stopper has no home
    /// and passes — facing a preempt with a partner who has not spoken, `2NT`
    /// was buying a bad `3NT`.  A/B knob
    /// (`bba-gen --ns-weak-two-nt-points LO:HI`).
    pub weak_two_notrump_points: (u8, u8),
    /// Points bands for two- and three-level overcalls of their weak two
    ///
    /// Inclusive `points` bands of the natural suit overcall, by the level the
    /// call lands on: `(two_lo, two_hi, three_lo, three_hi)`.  **(10, 16, 10,
    /// 16) by default** — the shipped flat band at both levels.
    ///
    /// A weak two leaves an overcall at either level depending on rank: over
    /// `2♥` a spade overcall is `2♠` but a club overcall is `3♣`, and the flat
    /// band charges both the same.  The one-opening defense already grades by
    /// level ([`overcall_discipline`][Self::overcall_discipline]: 1-level 8–17,
    /// 2-level 11–17), and the extra trick has to be paid for somewhere.  BBA
    /// grades only slightly (10–16 at the two level, 11–16 at the three).  A/B
    /// knob (`bba-gen --ns-weak-two-overcall LO2:HI2:LO3:HI3`).
    pub weak_two_overcall_points: (u8, u8, u8, u8),
    // --- defense/advance_rubens.rs
    /// Author Rubens advances of partner's takeout double
    ///
    /// The **jump-cue Rubens transfer** layer on top of the rich advance.  **Off
    /// by default**, and a no-op unless
    /// [`rich_advance_double_enabled`][Self::rich_advance_double_enabled] is
    /// also on.  When on, the advancer's jump-cue (and, over `(1♠)`, a natural
    /// `3♥`) becomes a **transfer to a 5+ unbid major**
    /// (invitational-or-better) — the doubler completes and *declares*,
    /// right-siding the strong hand.
    ///
    /// Right-siding is invisible to double-dummy (the trick count is the same
    /// whoever declares), so its value shows up under the single-dummy lead
    /// scorer, not the DD A/B; this knob (`bba-gen --ns-advance-rubens`) exists
    /// to confirm no DD *regression* and as an **sd-lead re-measure candidate**.
    /// See `docs/ai-bidder/21gf-ledger.md`.
    pub advance_rubens_enabled: bool,
    // --- defense/nt_landy.rs
    /// Escape thresholds after their double of Landy `2♣`
    ///
    /// `(min_minor, max_major)`.  After `(1NT) 2♣ (X)` the advancer may run to a
    /// long minor — `Pass` to play `2♣` doubled with clubs, `2♦` to play
    /// diamonds — but only with `min_minor`+ in that minor and at most
    /// `max_major` in *each* major (a longer major has an 8-card fit opposite
    /// the overcaller's 5-carder worth more than a doubled minor).
    ///
    /// **Default `(6, 2)`**, the A/B-tuned shipped gate; the knob is
    /// `examples/landy-ab --ns-doubled-escape MIN:MAJ`.  Only reachable when
    /// Landy is on ([`landy`][field@crate::bidding::inference::ReadingProfile::landy]), so the
    /// convention stays opt-in.
    pub doubled_landy_escape: (usize, usize),
    /// Gauge the Landy band in HCP rather than points
    ///
    /// A 5-4/5-5 two-suiter earns a distributional bonus, so `points` runs ~2
    /// above HCP — letting thin hands clear the floor.  `true` gauges the
    /// `2♣`/`2NT` range on raw `hcp` (tighter); `false` (the **default**) keeps
    /// `points`.  An A/B knob (`examples/landy-ab --strength hcp`).
    pub landy_use_hcp: bool,
    /// Raw four-four-shape cell for direct Landy's double
    ///
    /// Whether the direct-Landy both-majors `X` accepts a flat 4-4, else 5-4+.
    /// **This is the raw cell**: it is the payload of the former
    /// `set_direct_landy_double(Option<bool>)`, and the module reads it only
    /// when the active system is
    /// [`NotrumpDefense::DirectLandy`][crate::bidding::american::NotrumpDefense::DirectLandy]
    /// (selected via
    /// [`notrump_defense`][field@crate::bidding::inference::ReadingProfile::notrump_defense]) —
    /// under any other system it has no meaning at all.  **Default `false`**
    /// (5-4+).
    ///
    /// Under `DirectLandy` the penalty double is dropped entirely (a 15+
    /// balanced hand passes or overcalls), the four natural two-level suit
    /// overcalls are kept, and the advancer answers through the Landy machinery.
    /// It covers the passed seat too, and is mutually exclusive with the natural
    /// penalty-`X` arm and the Landy `2♣` overlay.  The A/B knob is
    /// `examples/ab-landy --ns-landy-x`.
    pub direct_landy_four_four: bool,
    /// Points floor for direct Landy's double
    ///
    /// The `points` floor for the direct-seat both-majors double; **15 by
    /// default** — the clean partition just above the natural-overcall ceiling
    /// (14), so an intermediate both-majors hand overcalls a major (8–14) and
    /// the `X` is reserved for the strong hands too good to overcall (15+).
    ///
    /// Competing less (fewer thin doubles to be punished) and carrying more
    /// defense when we act both helped on the A/B sweep, which peaked near
    /// 15–16; 15 captures it with no orphaned point-count.  The advancer's
    /// invite/game thresholds track it.  No effect unless the active system is
    /// `DirectLandy`.  The A/B knob is `examples/ab-landy --ns-landy-x-floor`.
    pub direct_landy_double_floor: u8,
    /// Author the direct-Landy penalty pass
    ///
    /// Whether the advancer may **pass the both-majors `X` for penalty** (defend
    /// `1NTx`) at `(1NT) X -`; **off by default**.  On, a hand with no major fit
    /// (both majors ≤2) and enough defense — gauged as raw HCP or upgraded
    /// points per [`landy_use_hcp`][Self::landy_use_hcp] — converts the takeout
    /// double to penalties rather than running to a 5-2 major; the threshold
    /// tracks the `X` floor (a stronger `X` needs less from the advancer).
    ///
    /// No effect unless the active system is `DirectLandy`.  The A/B knob is
    /// `examples/ab-landy --ns-landy-x-penalty`.
    pub direct_landy_penalty_pass: bool,
    // --- defense/nt_woolsey.rs
    /// Sit a doubled Woolsey Muiderberg unless void or singleton in its major
    ///
    /// Three nodes of the doubled Muiderberg `(1NT) 2M (X)`; **on by default**
    /// (shipped 2026-10-20), and a no-op unless the active system is
    /// [`NotrumpDefense::Woolsey`][crate::bidding::american::NotrumpDefense::Woolsey],
    /// itself opt-in — so the default system is byte-identical either way.
    /// `scripts/ab-woolsey-complete.sh` vs BBA (`--isolate-defense`, 102,400
    /// kept boards per cell): plain +0.0355 to +0.0557, PD +0.0589 to +0.0796
    /// IMPs per kept board, a `win | win` in every cell (≈ +0.002 to +0.003
    /// per random deal).
    ///
    /// - The advancer's `2NT` minor-ask escape needs a void or singleton in
    ///   the overcaller's major (`len(M, ..=1)`); a doubleton now sits `2Mx`
    ///   (a 5-2 fit) instead of the old any-strength escape on `..=2`.  The
    ///   `3M`/`4M` raises are unchanged.
    /// - The overcaller's `(1NT) 2M (X) - -` — the advancer sat, opener
    ///   passed — is authored `Pass`: the structure defines no escape for
    ///   the overcaller, so it sits `2Mx` too.
    /// - The overcaller's `(1NT) 2M (X) - (bid)` — the advancer sat, they ran
    ///   out — is authored `Pass` over every bid they can make, so the floor
    ///   no longer re-competes in the major.  Muiderberg is exactly five in
    ///   the major, so there is no "rebid with six" clause to author.
    ///
    /// Forensics (isolate-defense Woolsey run at `f8286a5a`, none vul, 204,800
    /// kept, table B all-BBA): the escape cost −0.0109 plain / −0.0178 PD per
    /// kept board gross, all of it from `3♣x`/`3♦x`, 94% of it escaping on a
    /// doubleton.  BBA escapes on a void or singleton in ~82% of its escapes
    /// (128 of 156 over `2♥`, 126 of 151 over `2♠`) — mostly, not only.
    /// Sitting does **not** buy `2Mx`: E/W left it in on only 3 of 735
    /// boards and bid on every time both tables passed (751 of 751, mostly
    /// opener's `3♦`).  The gain is avoiding our `3♣x`/`3♦x` and then
    /// passing their run-out, which the floor re-competed after
    /// `(1NT) 2M (X) - (3♦)` at −0.0023/−0.0065 on the 235 boards where BBA
    /// passed.  Net forensic estimate, pre-A/B: ≈ +0.009 plain / +0.012 PD
    /// per kept board (the gross escape cost less the run-out boards those
    /// passes then meet).
    ///
    /// The disarming flag is `bba-gen --no-ns-woolsey-muiderberg-sit`
    /// (`ab-dump-sd --{on,off}-no-ns-woolsey-muiderberg-sit`).
    pub woolsey_muiderberg_sit: bool,
    /// Author the Woolsey tails the instinct floor owned
    ///
    /// **On by default** (shipped 2026-10-20), and a no-op unless the active
    /// system is
    /// [`NotrumpDefense::Woolsey`][crate::bidding::american::NotrumpDefense::Woolsey].
    /// On, it authors these nodes, each with a finite `Pass` (or relay)
    /// catch-all:
    ///
    /// - **Woolsey `2♣` advance catch-all.**  The shared Landy advance has no
    ///   finite catch-all: an invitational hand (`20 − lo ..` up to `22 − lo`
    ///   points) with no four-card major in the longer major falls to the
    ///   floor.  The catch-all follows the table's own weak arms: equal majors
    ///   go through the `2♦` relay (the overcaller names its five-carder), else
    ///   the longer major.  Undoubled and doubled (`Redouble` is the equal-majors
    ///   relay there).  Gated on Woolsey, so the Landy overlay and direct Landy
    ///   keep their table.
    /// - **`(1NT) 2♦ {-|(X)} 2♥ - - (X)`** and **`(1NT) 2♦ {-|(X)} 2♥ (X) - -`**
    ///   — the advancer over their double (reopening or direct) of the weak
    ///   pass-or-correct, after the overcaller passed with exactly six hearts:
    ///   `2♠` only with six spades, else sit `2♥x` (even a singleton heart is
    ///   a 6-1 fit).
    /// - **`(1NT) 2♦ (2♥)`** — their `2♥` is natural (BBA: 5+ hearts, 4–9
    ///   HCP).  `X` = values with game interest (`22 − lo`+ points; near-dead
    ///   at this point of the auction), `2♠` = pass-or-correct on three-card
    ///   spade tolerance, else `Pass`; the overcaller answers the `2♠` (pass
    ///   spades / `3♥` hearts, near-dead) and the `X` (`2♠` with spades, else
    ///   sit `2♥x`).  After `(1NT) 2♦ (2♥) - -` the overcaller balances a
    ///   natural `2♠` with the spade Multi, else passes.
    /// - **`(1NT) 2♦ (2♠)`** — `3♥` = pass-or-correct on three-card heart
    ///   tolerance, else `Pass`; the overcaller passes hearts or corrects to
    ///   `3♠` (near-dead).  After `(1NT) 2♦ (2♠) - -` the overcaller bids a
    ///   natural `3♥` only with seven hearts (six plays a 6-2 at best), else passes.
    ///
    /// Forensics (the same run as
    /// [`woolsey_muiderberg_sit`][Self::woolsey_muiderberg_sit]): the
    /// reopening-double node cost −0.0017 plain / −0.0026 PD per kept board
    /// over 96 boards (the floor ran to `2♠` on 59 where BBA passed), the
    /// `(1NT) 2♦ (2♥)`/`(2♠)` nodes −0.0022/−0.0010 over 172 (BBA bids the
    /// pass-or-correct).
    ///
    /// Dropped from the completion spec on purpose (forensics price them at
    /// ≈ 0): the doubled asks and relays (`(1NT) X - 2NT (X)`,
    /// `(1NT) 2M - 2NT (X)`, `(1NT) 2♣ - 2♦ (X)`, `(1NT) 2♣ - 2NT (X)` — 25
    /// boards, all at `(1NT) 2♣ - 2♦ (X)`, −0.0002), and their bids over our
    /// `X` (`(1NT) X (2x)` — 255 boards, +0.0003 plain / −0.0006 PD: the
    /// floor already scores on par with BBA there, so authoring risks it).
    ///
    /// The disarming flag is `bba-gen --no-ns-woolsey-tails`
    /// (`ab-dump-sd --{on,off}-no-ns-woolsey-tails`).  `scripts/ab-woolsey-complete.sh`
    /// vs BBA (102,400 kept boards per cell): plain +0.0054 to +0.0069, PD
    /// +0.0063 to +0.0083 IMPs per kept board, a `win | win` in every cell;
    /// with the sit on too the gains add (no interaction).
    pub woolsey_tails: bool,
    /// Lift the unusual `2NT`'s ceiling inside Woolsey
    ///
    /// Woolsey has no home for a strong both-minors hand: its `X` needs a
    /// four-card major or a minor one-suiter, its `2♣`/`2♦` are artificial, and
    /// the unusual `2NT` stops at the
    /// [`unusual_notrump_range`][Self::unusual_notrump_range] ceiling (13
    /// points), so a 12+ HCP 5-5 in the minors passes.  On, `2NT` keeps that
    /// range's floor and drops its ceiling (BBA's Unusual 2NT over 1NT is
    /// 9–25 HCP); the advancer still names the longer minor at the three
    /// level and the strong hand bids again.  The reading follows the rule.
    /// No effect outside Woolsey or with the unusual `2NT` off.  **Off by
    /// default**; flag `bba-gen --ns-woolsey-wide-2nt`.
    pub woolsey_wide_unusual_2nt: bool,
    // --- defense/michaels.rs
    /// Optional strength band for the unusual `2NT`
    ///
    /// The both-minors `2NT` overcall of their `1NT`: `None` = off (the floor's
    /// natural — and near-useless — `2NT`); `Some((lo, hi))` = both minors (5-5)
    /// on `points(lo..=hi)`.  Independent of
    /// [`landy`][field@crate::bidding::inference::ReadingProfile::landy]: a natural `2NT` over
    /// their strong `1NT` is nearly worthless, so this repurposes the bid as a
    /// two-suiter — purely additive, it sacrifices no natural call.
    ///
    /// **On by default at `Some((8, 13))`**: A/B'd vs the floor
    /// (`examples/landy-ab --ns-minors`) it is a vulnerability-dependent wash on
    /// plain double-dummy (≈+0.0001 IMPs/board non-vul, ≈−0.0001 vul), shipped
    /// on because it is additive and its obstruction/lead-direction value is
    /// invisible to the DD measure.  The `8`-floor `13`-ceiling and the 5-5
    /// shape were the best-measured settings — capping strong hands and
    /// requiring 5-5 both helped.
    pub unusual_notrump_range: Option<(u8, u8)>,
    /// Optional HCP floor for defensive two-suiters
    ///
    /// When `Some(n)`, the Michaels cue-bid and the Unusual `2NT` require
    /// `hcp(n..)` on top of the shipped `points(8..)`; `None` restores the bare
    /// `points(8..)` gate.
    ///
    /// Both rules are documented "8+ HCP" but were gauged in `points`;
    /// rule-of-N+8 reads a 5-HCP 6-5 freak 8–9, and those garbage two-suiters
    /// cue at weight 2.0 straight into −800 penalty doubles (the point-count
    /// remnant's Michaels family, −17..−21 IMPs a board).  `Some(8)` restores
    /// the documented floor.
    ///
    /// **Default `Some(8)`** (fix-vs-shipped, 1M boards/vul + 50k sd/vul, 24.pdd
    /// 14.3M–16.3M + 22.4M: plain DD +0.0023 ± 0.0008 NV / +0.0031 ± 0.0010 vul,
    /// PD +0.0028/+0.0036, sd-lead +0.0024 ± 0.0035 / +0.0046 ± 0.0043 — no wall
    /// inversion).
    pub two_suiter_hcp_floor: Option<u8>,
    // --- defense/advance_sohl.rs
    /// Which sohl advance structure partner's takeout double uses
    ///
    /// The package the **advancer** carries after partner's takeout double of a
    /// weak two (`(2X) X -`), reusing [`LebensohlStyle`]: `Off` keeps the flat
    /// [`advance_double`][crate::bidding::american::advance_double] ladder;
    /// `Plain` adds the weak `2NT` relay vs a forcing 3-level suit; `Transfer`
    /// (the **default**) adds Larry Cohen's transfers-through + cue-Stayman,
    /// plus, over `(2♦)`, `3♣`-Stayman + Smolen + Leaping Michaels.
    ///
    /// The geometry matches Lebensohl after our overcalled `1NT` (the opponents'
    /// suit is at the two level in both), so the Section-5 builders are reused
    /// verbatim under the `(2X) X -` prefix.  `Transfer` is the default because
    /// it is a clear perfect-defense win over the flat ladder (+0.145/+0.227
    /// IMPs/board none/both, 200k filtered); see `docs/ai-bidder/21gf-ledger.md`
    /// for the full A/B numbers.
    pub advance_sohl_style: LebensohlStyle,
    /// Advancer of a takeout double of a weak two passes only with a trump stack
    ///
    /// **On by default** (since 2026-12-01).  The Sohl advance tables are the
    /// `1NT (2x)` responder's, whose weak catch-all is `Pass`; after partner's
    /// takeout double that pass converts the double.  On, only four of their
    /// suit with two top honors and 6+ HCP sits, every other hand left over
    /// relays `2NT`, and over the `3♣` completion a four-card unbid major bids
    /// it (BBA anchor `bc64fc7a`, lead 8).  Over a third-seat weak two (two
    /// leading passes) the converting pass stays: BBA's light third-seat
    /// preempts are the ones to penalize, and forcing there too lost plain
    /// (`scripts/ab-advance-sohl-forced.sh`).  This gated form won plain in
    /// all four cells vs BBA, +0.0010 to +0.0030 IMPs/board; see
    /// `scripts/ab-advance-sohl-seat.sh`.  `false` restores the converting
    /// pass everywhere.
    pub advance_sohl_forced: bool,
    /// Play the Sohl relay through their double of it or of the `3♣` puppet
    ///
    /// **Off by default**, unmeasured (`scripts/ab-advance-sohl-doubled.sh`).
    /// The Sohl advance tables are registered on the clean auction, so once
    /// they double the `3♣` puppet the floor answers: the ladder's advancer
    /// passes `(2♦) X - 2NT - 3♣ (X)` on `JT8763.T42.843.5` and the doubler
    /// sits (BBA anchor `4f8f485a`: 30 boards of 409,600, +402 plain IMPs
    /// for the net, which runs).  On, the relay is completed over their
    /// double of `2NT`, advancer's rebid table stays in force over their
    /// double of `3♣` (a forced relay also bids four diamonds with fewer
    /// than four clubs), and the puppeteer then sits for advancer's pass
    /// unless it holds a six-card suit beside at most one club.  Covers both
    /// users of the tables: the advance of our double of a weak two and the
    /// Gladiator `(1M) 1NT (2Y)` advance.
    pub advance_sohl_doubled: bool,
    // --- defense/nt_meckwell.rs
    /// Allow four-four in Meckwell's minor-major calls
    ///
    /// Whether Meckwell's `2♣`/`2♦` (a minor plus a major) accept a flat 4-4,
    /// else 5-4+; **off by default** (5-4).  A **probe** knob — the 5-4-vs-4-4
    /// boundary is measured, not fixed by theory.  No effect unless Meckwell is
    /// the active system.
    pub meckwell_minor_major_44: bool,
    /// Allow a four-four two-suiter in Meckwell's double
    ///
    /// Whether Meckwell's both-majors `X` accepts a flat 4-4, else 5-4+; **on by
    /// default** (4-4, the standard weak Meckwell takeout double).  A **probe**
    /// knob.  No effect unless Meckwell is the active system.
    pub meckwell_x_four_four: bool,
    /// Raw points floor cell for Meckwell's double
    ///
    /// **This is the raw cell, not the effective floor**: `0` is a sentinel the
    /// module resolves to the natural-overcall floor
    /// ([`natural_overcall_points`][field@crate::bidding::inference::ReadingProfile::natural_overcall_points],
    /// 8).  **0 by default**, therefore byte-identical to inheriting 8.
    ///
    /// Raise it — e.g. 12, the Woolsey `X` floor
    /// ([`woolsey_double_floor`][field@crate::bidding::inference::ReadingProfile::woolsey_double_floor])
    /// — so only strong hands make the broad two-way double and 8–11
    /// both-majors / single-minor hands pass: fewer sacrificial doubles over a
    /// strong `1NT`.  A **probe** knob, and the tournament's dominant Meckwell
    /// loss is exactly the low-floor `X`.  No effect unless Meckwell is the
    /// active system.
    pub meckwell_x_floor: u8,
    // --- defense/advance_2nt.rs
    /// Author the continuation after advancer's invitational `2NT`
    ///
    /// **On by default**, and a no-op unless
    /// [`rich_advance_double_enabled`][Self::rich_advance_double_enabled] is on.
    /// The advancer's `2NT` (`(1t) X - 2NT`) is a limited balanced 11–12 invite
    /// with a stopper, but with no authored continuation the doubler falls to
    /// the instinct floor, which treats `2NT` as non-forcing and *passes it even
    /// holding a game*.
    ///
    /// On, the doubler answers the invite naturally: **Pass** declines with a
    /// minimum, **`3NT`** accepts to play, and a **new 5-card major** accepts
    /// game-forcing so the advancer can pick the 4-4/5-3 major game.  Fixing
    /// this floor-pass measured wash-positive on all four cells (NV/vul ×
    /// plain/PD), which earns the default-on flip.  Off-switch `bba-gen
    /// --no-ns-advance-2nt-continuation`.
    pub advance_2nt_continuation_enabled: bool,
    // --- defense/nt_their_conventions.rs
    /// Defend their Stayman convention
    ///
    /// Our defense to the opponents' `2♣` Stayman — after `(1NT) - (2♣)`, before
    /// our call.  Authors only `X` = lead-directing clubs (5+ with values);
    /// every other hand falls through to the floor, which keeps its natural
    /// overcalls.  **On by default** since 2026-12-07: against BBA it is
    /// non-inferior on plain DD and on perfect defense in all four
    /// vulnerability cells, and the lead it asks for wins single-dummy
    /// (`scripts/ab-stayman-defense.sh`).  Off-switch `bba-gen
    /// --no-ns-defense-to-their-stayman`.
    pub stayman_defense_enabled: bool,
    /// Defend their major-suit transfers
    ///
    /// Our defense to the opponents' Jacoby transfers — after `(1NT) - (2♦/2♥)`,
    /// before our call.  **Off by default.**  `X` = lead-directing the bid
    /// (transfer) suit, *not* takeout; a cue of the suit they showed = the other
    /// major + a minor (Michaels 5-5); natural one-suiter overcalls (six-card,
    /// `points(14..)`, the A/B-searched Stayman-defense floor); the floor passes
    /// everything else.  Matches BBA's distilled defense (probe modes
    /// `xfer-h`/`xfer-s`).
    ///
    /// Opt-in: like the Stayman defense its value is mostly lead-directing
    /// (invisible to the double-dummy harness), and a paired A/B vs BBA over
    /// 640 000 boards confirms a PD **wash** (+0.006 IMPs/board it fires on, CI
    /// straddles 0); the plain-DD loss is the light-sacrifice artifact PD prices
    /// away.
    pub transfer_defense_enabled: bool,
    /// Defend their minor-suit transfer
    ///
    /// Our defense to the opponents' two-way `2♠` minor response — their
    /// clubs-or-size-ask, after `(1NT) - (2♠)`, before our call.  **Off by
    /// default.**  `X` = lead-directing spades (the bid suit — not takeout);
    /// `2NT` = the two lowest unbid suits (diamonds + hearts, 5-5); `3♣` (a cue
    /// of their shown-clubs anchor) = the top-and-bottom two-suiter (spades +
    /// diamonds, 5-5), weighted above the `X` so the two-suiter shows rather
    /// than lead-directs; natural `3♦`/`3♥` one-suiters; the floor passes
    /// everything else.
    ///
    /// Opt-in like the Stayman/transfer defenses: the value is mostly
    /// lead-directing (invisible to the double-dummy harness), so it ships off
    /// for A/B measurement.
    pub minor_transfer_defense_enabled: bool,
    /// Defend their diamond transfer
    ///
    /// Our defense to the opponents' `2NT` diamond transfer — after
    /// `(1NT) - (2NT)`, before our call.  **Off by default.**  `X` =
    /// lead-directing diamonds (the shown suit — not takeout); `3♦` (a cue of
    /// their diamond anchor) = both majors (5-5, Michaels), weighted **above**
    /// the `X` so a genuine two-suiter shows rather than lead-directs; natural
    /// `3♣`/`3♥`/`3♠` six-card one-suiters (`points(14..)`); the floor passes
    /// everything else.
    ///
    /// Like the Stayman/transfer defenses the value is mostly lead-directing
    /// (invisible to the double-dummy harness), but here it is not merely
    /// unmeasurable: a paired A/B vs BBA over 1 000 000 `--filter-1nt` boards
    /// (387 fired, 0.04 %) measured a clear **loss** on both scorers (−1.91
    /// IMPs/board it fires on plain, −2.32 PD) — the light-sacrifice cost of
    /// doubling/cueing into a strong-`1NT` auction — so it ships off.
    pub diamond_transfer_defense_enabled: bool,
    // --- defense/gladiator.rs
    // --- defense/advance_rich.rs
    /// Author the rich advance of partner's takeout double
    ///
    /// The advance of partner's takeout double of a one-of-a-suit opening
    /// (`(1t) X - ?`).  **On by default** (the shipped behavior); off (`bba-gen
    /// --no-ns-rich-advance`) drops back to the flat
    /// [`advance_double`][crate::bidding::american::advance_double] ladder.
    ///
    /// The advancer gets a rich ladder: a cue of opener's suit asking for a
    /// 4-card major (invitational 10–11 — the Stayman-ask; game hands blast
    /// `4M`), a notrump ladder (`1NT` 7–10 / `2NT` 11–12 / `3NT` 13+), weak
    /// shapely game jumps, and a forced 3-card-suit response when broke —
    /// filling the invite/force gap the flat floor leaves.  Measured a
    /// constructive win vs the flat book (see `docs/ai-bidder/21gf-ledger.md`).
    ///
    /// It is the gate the rest of the advance layer hangs off:
    /// [`advance_rubens_enabled`][Self::advance_rubens_enabled],
    /// [`advance_minor_jump_enabled`][Self::advance_minor_jump_enabled] and
    /// [`advance_2nt_continuation_enabled`][Self::advance_2nt_continuation_enabled]
    /// are all no-ops without it.
    pub rich_advance_double_enabled: bool,
    /// Optional HCP gate on advancer's penalty pass
    ///
    /// Swaps the advancer's **4-card penalty-pass quality gate** over partner's
    /// takeout double (`(1t) X - ?`) to a per-suit HCP floor.  **`None` by
    /// default** (the shipped behavior): a 4-card trump stack sits with two of
    /// the top three honors.  `Some(n)` (`bba-gen --ns-advance-sit-hcp N`)
    /// replaces that gate with `suit_hcp(t, n..)` in the **rich** advance only —
    /// the flat book, which is also the weak-two advance node, keeps the honor
    /// gate.
    ///
    /// The candidate gates nest, {6+} ⊂ {top2} ⊂ {5+}:
    /// - `Some(5)` admits exactly one new class, **AJxx** — KQ = 5 is the
    ///   cheapest two of A/K/Q, so nothing is removed (the same subset relation
    ///   probed for BBA's Ogust "good suit"; see
    ///   [`suit_hcp`][crate::bidding::constraint::suit_hcp]);
    /// - `Some(6)` instead drops exactly **bare KQxx** (no jack ⇒ 5) while
    ///   keeping KQJx/AKxx/AQxx; AJxx stays out (5 is the most a single top
    ///   honor can carry).
    ///
    /// Composes with
    /// [`advance_pass_yield_major_enabled`][Self::advance_pass_yield_major_enabled]:
    /// the yield wraps whichever sit gate is live (both default-off, so the
    /// default system is untouched).  The sweep knob for
    /// `scripts/ab-advance-sit-hcp.sh`.
    pub advance_sit_hcp_gate: Option<u8>,
    // --- defense/responsive.rs
    /// Author responsive doubles after partner's takeout double
    ///
    /// The responsive double after partner's **takeout double** and their raise
    /// (`(1t) X (2t) ?`): advancer's double of the raise shows the two unbid
    /// suits with 8+.  **On by default** (the shipped behavior); off drops the
    /// node to the instinct floor — the A/B knob for `examples/responsive-ab
    /// --conv takeout`.  This is the canonical "responsive double" (BBA's single
    /// `Responsive double` toggle, on in `21GF.bbsa`); see
    /// `docs/ai-bidder/21gf-ledger.md`.
    pub responsive_takeout_enabled: bool,
    /// Author responsive doubles after partner's natural overcall
    ///
    /// The responsive double after partner's **overcall** and their raise
    /// (`(1t) overcall (2t) ?`): advancer's double of the raise shows the two
    /// suits unbid by opener and partner with 8+, and overcaller's answer is
    /// authored.  **On by default** since 2026-11-29: vs BBA a plain win in
    /// three cells, non-inferior in the fourth
    /// (`scripts/ab-responsive-overcall.sh`, round 2); off drops the auction
    /// to the instinct floor.
    ///
    /// BBA's `Responsive double` is only the takeout version, and the nearest
    /// overcall toggle, `Snapdragon Double`, is off in `21GF.bbsa` and over a
    /// *new suit*, not a raise, so the card cannot disclose it; see
    /// `docs/ai-bidder/21gf-ledger.md`.
    pub responsive_overcall_enabled: bool,
    /// The responsive double after an overcall denies three cards in
    /// partner's suit
    ///
    /// Off by default.  With three or more the hand is the floor's, which
    /// raises.  In round 2 against BBA (`scripts/ab-responsive-overcall.sh`)
    /// the 3+ holder was the double's worst slice: flat plain and −0.5 to
    /// −1.0 PD a board, where two cards won +0.4 to +1.0 plain.  An A/B knob
    /// (`bba-gen --ns-responsive-overcall-deny-three`).
    pub responsive_overcall_deny_three: bool,
    /// Raw-HCP floor under the responsive double after an overcall, on top of
    /// its `points(8..)` band
    ///
    /// `0` (the default) reissues the rule with no HCP term.  In round 2 the
    /// doubles on 6–7 HCP were flat plain and −0.8 to −2.9 PD a board.  An
    /// A/B knob (`bba-gen --ns-responsive-overcall-hcp`).
    pub responsive_overcall_hcp_floor: u8,
}

impl Default for DefenseKnobs {
    fn default() -> Self {
        Self {
            longest_first_advance_enabled: true,
            advance_pass_yield_major_enabled: false,
            natural_double_shape: DoubleShape::Balanced,
            natural_double_weight: 130,
            takeout_support: TakeoutSupport::Strict,
            suppress_flat_4333_takeout: true,
            suppress_5332_takeout: true,
            suppress_4432_vs_major: false,
            suppress_4432_vs_minor: false,
            suppress_5card_major_takeout: true,
            suppress_long_minor_takeout: false,
            defensive_seam_split: false,
            overcall_discipline: true,
            direct_weak_jump_overcall: true,
            direct_minor_weak_jump_overcall: true,
            weak_jump_overcall_points: 4,
            weak_jump_overcall_read_points: Some(5),
            weak_jump_seven_card: true,
            double_jump_overcall: true,
            overcall_four_card: false,
            passed_hand_overcall: true,
            two_level_minor_overcall_tight: false,
            two_level_minor_overcall_vul_tight: false,
            two_level_overcall_quality: false,
            nt_overcall_no_major: false,
            nt_overcall_prefer_one_level_major: false,
            nt_overcall_major_band: false,
            nt_overcall_without_stopper: false,
            strong_double_hcp: Some(18),
            direct_dont_one_suiter_min: 5,
            direct_dont_four_four: true,
            direct_dont_x_floor: 0,
            weak_two_notrump_advances_enabled: false,
            advance_minor_jump_enabled: true,
            notrump_balancing_enabled: false,
            natural_overcall_hcp_floor: 0,
            natural_overcall_advance_enabled: true,
            xx_dont_runout: true,
            xx_dont_major_first: XxMajorFirst::Longer,
            nt_overcall_doubled_runout: true,
            nt_overcall_stayman_doubled: true,
            leaping_michaels_enabled: true,
            weak_two_pass_gate: false,
            weak_two_notrump_shape: false,
            weak_two_jump_overcall: false,
            weak_two_overcall_discipline: true,
            weak_two_cue: false,
            weak_two_notrump_points: (16, 17),
            weak_two_overcall_points: (10, 16, 10, 16),
            advance_rubens_enabled: false,
            doubled_landy_escape: (6, 2),
            landy_use_hcp: false,
            direct_landy_four_four: false,
            direct_landy_double_floor: 15,
            direct_landy_penalty_pass: false,
            woolsey_muiderberg_sit: true,
            woolsey_tails: true,
            woolsey_wide_unusual_2nt: false,
            unusual_notrump_range: Some((8, 13)),
            two_suiter_hcp_floor: Some(8),
            advance_sohl_style: LebensohlStyle::Transfer,
            advance_sohl_forced: true,
            advance_sohl_doubled: false,
            meckwell_minor_major_44: false,
            meckwell_x_four_four: true,
            meckwell_x_floor: 0,
            advance_2nt_continuation_enabled: true,
            stayman_defense_enabled: true,
            transfer_defense_enabled: false,
            minor_transfer_defense_enabled: false,
            diamond_transfer_defense_enabled: false,
            rich_advance_double_enabled: true,
            advance_sit_hcp_gate: None,
            responsive_takeout_enabled: true,
            responsive_overcall_enabled: true,
            responsive_overcall_deny_three: false,
            responsive_overcall_hcp_floor: 0,
        }
    }
}

/// The notrump book's build-time knobs
///
/// Each field is one build-time setting; *derived* readings stay functions of
/// the module that owns them rather than becoming fields.  The three settings
/// also read at classify time live only in `DecisionProfile`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NotrumpKnobs {
    // --- notrump.rs
    // --- notrump/size_ask.rs
    /// How a balanced eight with no four-card major handles the size ask
    ///
    /// **Default [`SizeAskEight::Shipped`]** — the flat 4-3-3-3 subset passes
    /// (a shape with no ruff and no long suit is its high cards and nothing
    /// more, so it plays a level too high) and the shapelier eights invite via
    /// the `2♠`/`2NT` size ask.
    ///
    /// A throwaway measurement knob: [`Invite`][SizeAskEight::Invite]
    /// un-suppresses the flat 4-3-3-3 eight so the whole class size-asks,
    /// [`Pass`][SizeAskEight::Pass] sends the whole class to Pass.  Comparing
    /// the two poles under the single-dummy perfect-defense scorer
    /// ([`ns_score_pd_tricks`][crate::scoring::ns_score_pd_tricks]) re-prices
    /// the flat-4333 carve — decided on plain double dummy, which is
    /// level-dependently pessimistic on the low contracts in play (very on
    /// `1NT`, slightly on `3NT`) — and the still-live shapelier eights with
    /// realistic tricks.  The default is byte-identical to the shipped system.
    pub size_ask_eight: super::american::SizeAskEight,
    /// Opener's HCP floor for accepting the balanced-eight size ask
    ///
    /// Over the size ask (`2♠` Puppet max-signal `3♣`, or European `2NT`→`3NT`),
    /// a maximum accepts game and a minimum declines to `2NT`.  Shipped floor is
    /// **16** (accept the 24-HCP game): the earlier double-dummy probe rejected
    /// accept-16, but DD over-punishes the accepted `3NT` with doubled failures
    /// a realistic blind lead dodges.  Re-priced under the single-dummy
    /// perfect-defense scorer
    /// ([`ns_score_pd_tricks`][crate::scoring::ns_score_pd_tricks]) accept-16
    /// wins both vulnerabilities (SD-PD −0.85 NV / −2.16 vul IMPs/divergent,
    /// plain-DD non-negative), so 16 is default-on.  In the Puppet scheme this
    /// signal is shared with the club one-suiter; the club buckets measured
    /// benign.  Raise to 17 to restore the pre-2026-07-25 conservative accept.
    ///
    /// The meaningful sweep is `{15, 16, 17}` (opener's `1NT` range).  Floor 15
    /// is a **falsification control**, not a shippable setting: accepting on
    /// `15 + 8 = 23` turns the invite into a game force, so 15 *should* decline
    /// — the harness is expected to price accept-15 as a clear loss, and a
    /// measured *win* there is a warning that the scorer (not the treatment) is
    /// wrong.  It priced accept-15 at SD-PD +1.11 NV / +0.99 vul (a clear
    /// decline), validating the scorer.
    pub size_ask_accept_floor: u8,
    // --- notrump/both_majors.rs
    /// Show both four-card majors in response to Stayman
    ///
    /// Opener jumps to `2NT` over `1NT - 2♣` holding *both* four-card majors and
    /// a *maximum* (16-17); a minimum (15) bids `2♥` naturally.  Responder then
    /// names own major (`3♣` = hearts, `3♦` = spades) and opener completes
    /// (`3♥`/`3♠`), so the strong concealed hand declares the known 4-4 fit
    /// (right-siding) instead of responder declaring after a direct raise.
    ///
    /// **On by default** — a paired DD A/B vs BBA (320k boards/arm, vul none)
    /// measured +2.18 IMPs/fired plain (+0.0035/board, 95% CI excl 0) and +2.29
    /// PD *with garbage on*, +2.68/+2.87 with garbage off — a win in every
    /// regime, unlike the earlier strength-step scheme it replaces.
    pub stayman_both_majors: bool,
    /// Show a five-card major when answering Stayman with a maximum
    ///
    /// Opener jumps `3♥`/`3♠` over `1NT - 2♣` holding a *five-card* major and a
    /// maximum (16-17), showing the 5-3/5-4 fit plus extras.  **On by default**
    /// — the cleanest of the three: +3.45 IMPs/fired plain (+0.0007/board, 95%
    /// CI excl 0) and +3.33 PD, holding up at +1.47/+0.90 even with garbage on.
    pub stayman_5card_max: bool,
    // --- notrump/transfer_gf.rs
    /// Route minimum game-forcing minor side suits directly to `3NT`
    ///
    /// Within the GF structure, a minimum five-card-spade game force holding a
    /// four-card minor takes the choice-of-games `3NT` (the floor) rather than
    /// showing the minor, so `3♣`/`3♦` are reserved for slam tries.  **Off by
    /// default** — the losing arm B of the gf-majors A/B; the show-the-minor
    /// default beat it.  No-op unless `transfer_gf_majors` is on.
    pub minor_min_to_3nt: bool,
    // --- notrump/transfers.rs
    /// Author super-accepts of Jacoby transfers
    ///
    /// With four-card support for responder's major and a maximum (17), opener
    /// jumps to the three-level instead of merely completing the transfer, so
    /// the nine-card fit and the extra values are shown in one call.
    ///
    /// **Opt-in, off by default**: a paired double-dummy A/B vs BBA over 640 000
    /// boards found the jump a DD wash leaning negative (−0.055 IMPs/board it
    /// fires on) — opposite a transfer that may hold nothing, committing to the
    /// three-level overbids.
    pub transfer_super_accept: bool,
    /// Prefer the longer major when both majors can transfer
    ///
    /// The Jacoby transfer names the longer major (a 6♠5♥ hand transfers to
    /// spades, whatever its strength).  With **equal** lengths (5-5, 6-6) the
    /// route splits by strength: weak transfers to *hearts* (the safe partscore
    /// — nothing shows the spades below it anyway), invitational and minimum
    /// game force bid the both-majors `3♦` (which this discipline also restricts
    /// to equal lengths — a 6-5 hand prefers naming its longer suit first), and
    /// a slam try (17+) transfers to *spades* for the `1NT - 2♥ - 2♠ - 3♥`
    /// natural game-force structure.
    ///
    /// **On by default**; off restores the legacy guards for the A/B (a 6♠5♥
    /// hand could tie into the heart transfer, and `3♦` fired on any 5-5+).
    pub transfer_longer_major: bool,
    /// Direct `6NT` above each quantitative `4NT`, and the quantitative pair
    /// after 2NT-strength Stayman is denied
    ///
    /// Every notrump lane authored a `4NT` invite but nothing above it, so a
    /// responder past the invite band bid `3NT`: 14+ opposite the 18–19 `2NT`
    /// rebid, 18+ opposite a 1NT opening once Stayman found no fit, 13+ opposite
    /// a 2NT-strength opening.  On, each of those bids `6NT` (32+ combined),
    /// and `2NT - 3♣ - 3♦` gets the `4NT` (11–12) / `6NT` (13+) pair the direct
    /// `2NT` responses already have.  Found by the 2026-09-30 round-2 `3NT`
    /// census (docs/next-steps.md item 2).  **Shipped default-on 2026-09-30**:
    /// `scripts/ab-quantitative-6nt.sh` won all four cells, +0.0031 (none) /
    /// +0.0036 (both) IMPs/board on both scorers, 82 fired per 204,800.
    pub quantitative_six_notrump: bool,
    /// Every quantitative notrump lane bids `6NT` on a certain 32 HCP,
    /// invites only when one point short of that, and accepts on anything
    /// above a minimum
    ///
    /// **Default on — measured win 2026-11-21**
    /// (`scripts/ab-quantitative-thirty-two.sh`, vs BBA, 1,638,400 boards per
    /// cell): plain +0.0025 / +0.0030 / +0.0025 / +0.0030 IMPs/board for none
    /// / ns / ew / both, PD and SD-PD the same, 821–865 fired.  The `2NT`
    /// rebid row alone is a wash (983 fired over the four cells, −84 IMPs
    /// plain / +10 PD).  Off, the invite bands are
    /// two points wide and opener accepts only on a maximum, so 32 and 33
    /// combined stop in `4NT`: 16–17 facing a `1NT` opener that holds 15–16,
    /// 12 facing a 20-count `2NT`.  On the BBA anchor `0772f1c4` that is 58
    /// rows (29 deals) per 409,600 boards, −408 IMPs plain / −399 PD
    /// (docs/bba-gap-campaign.md, round-2 cut, lead 2).  On:
    ///
    /// | opener | `4NT` | `6NT` | opener accepts on |
    /// | --- | --- | --- | --- |
    /// | `1NT` 15–17, direct and after Stayman | 16 | 17+ (direct: 17–20) | 16+ |
    /// | `1NT`, five-card major after the transfer | 16 | 17+ | 16+ |
    /// | `2NT` 20–21, direct and after `3♣ - 3♦` | 11 | 12+ | 21 |
    /// | `2♣ - 2x - 2NT` 22–24 (shifted bands) | 9 | 10+ | 23+ |
    /// | the 18–19 `2NT` rebid | 13 | 14+ | 19 |
    ///
    /// The direct `1NT - 6NT` exists only under this knob: off, a balanced
    /// 18+ with no major to show bids `3NT`.  The `2NT` rebid row only drops the 12-count invite
    /// (31 facing 19; [notrump-slam.md](../../../docs/notrump-slam.md) makes
    /// 31 a coin flip).
    pub quantitative_thirty_two: bool,
    /// Jump to `4M` over a three-level transfer with four-card support
    ///
    /// Over `2NT - 3♦ -` / `2NT - 3♥ -` (and the `2♣ - 2x - 2NT` lanes that
    /// share the structure), opener with four or more trumps jumps to game
    /// instead of completing at the three level, as BBA does.  Responder's
    /// weak transfer then plays the nine-card-fit game it would pass below:
    /// on the `0772f1c4` anchor 57 of lead 4's 114 rows were responder passing
    /// our `3M` on 0–4 HCP while BBA's `4M` made (−302 plain).
    ///
    /// Responder passes the jump or asks keycards on 11+ support points (9+
    /// in the `2♣` lanes), reading a `5♣` answer as four keycards unless
    /// holding two.
    ///
    /// **On by default** since 2026-11-23
    /// (`scripts/ab-two-notrump-super-accept.sh` round 3, vs BBA, 1,638,400
    /// boards per cell): plain +0.0007 / +0.0010 / +0.0006 / +0.0010
    /// IMPs/board for none / ns / ew / both (±0.0003), a win in all four
    /// cells on plain, PD and SD-PD.  The `3M` completion now denies four
    /// trumps, and its slam rows are the one losing bucket (−117 to −155
    /// plain IMPs per cell, untraced).
    pub two_notrump_super_accept: bool,
    /// Author responder's rebid over the plain `3M` completion of a `2NT`
    /// transfer
    ///
    /// Off, the seat falls to the floor, whose slam milestones there run on
    /// the evaluator net alone: `6NT` on a five-card 10-count, `6M` on six
    /// trumps and 6–8 HCP.  That is the one losing bucket of the super-accept
    /// A/B (round 3: −117 to −155 plain IMPs per cell; traced 2026-11-24, the
    /// `3M` reading `2..=3` trumps tips the net about a point earlier).  On,
    /// five trumps bid the notrump ladder of the direct responses a point
    /// lower (`3NT` 4–9, quantitative `4NT` on 10, `6NT` 11–13; `4NT` 10–11
    /// and `6NT` 12–13 with `quantitative_thirty_two` off; 14+ stay with the
    /// floor) and six place `4M`, or `6M` on 11+ support points; opener
    /// passes the `4M`.  **Off by default**: round 1, on the direct bands,
    /// lost 4/4 vs BBA (2026-11-24); round 2 is non-inferior 4/4 with every
    /// point estimate negative (2026-11-25, −26 to −85 plain IMPs per
    /// 1,638,400 boards), so it stays opt-in:
    /// `scripts/ab-two-notrump-transfer-rebid.sh`.
    pub two_notrump_transfer_rebid: bool,
    /// Checkback and forcing majors over the 18–19 `2NT` rebid (`1m - 1M - 2NT`)
    ///
    /// Off, responder's only calls are `3NT`, the quantitative `4NT` and
    /// `6NT`, so a 5-3 or 6-2 major fit is never found and a 14+ hand with a
    /// long major bids notrump.  On, the four minor–major lanes get BBA's
    /// structure: **three of the new minor** is an alerted checkback (exactly
    /// five of the major, 8+) that opener answers with three-card support,
    /// four of the other major, or `3NT`; **`3M`** is six-plus and forcing
    /// (opener, balanced, always raises); and `3♠` over a `1♥` response shows
    /// four spades, which the `2NT` rebid did not deny.  A found fit keycards
    /// at 14+ (12+ after the six-card route); no fit falls back to the
    /// `4NT`/`6NT` quantitative pair.  The anchor's round-2 census
    /// (2026-09-30) prices the missing structure at about −1.8k PD per
    /// 409,600 boards.  **Shipped default-on 2026-09-30**:
    /// `scripts/ab-rebid-checkback.sh` won all four cells, +0.0015 / +0.0015
    /// plain DD and +0.0016 / +0.0017 PD IMPs/board (none / both), 269 / 287
    /// fired per 204,800.  Owed: the doubled checkback (`3x (X)`) still drops
    /// to the floor.
    pub rebid_checkback: bool,
    /// Count the checkback's keycard gates in support points, not raw HCP
    ///
    /// Under [`rebid_checkback`][Self::rebid_checkback] responder asks
    /// keycards once the fit is found: on 14+ HCP after `3m - 3M` (a 5-3
    /// fit), on 12+ after the forcing `3M` is raised (6-2).  On, the gates are
    /// 13+ and 12+ support points in the agreed major, where the `.pdd`
    /// census (`probe-drury-slam --checkback`) first prices the ask above the
    /// game; a short suit counts, and `Q9753.AQT4.KQ5.8` asks where it used
    /// to bid `4♠`.  The anchor
    /// `a0977ce9` prices the two sign-offs at −269 plain IMPs on 37 rows
    /// (round-2 lead 3b, BBA in slam).  **Shipped default-on 2026-11-25**:
    /// `scripts/ab-rebid-checkback-shape-keycard.sh` vs BBA won all four
    /// cells on plain DD (+1128 / +1438 / +1130 / +1432 IMPs per 1,638,400
    /// boards, none / ns / ew / both, 432–478 fired), PD and both
    /// single-dummy scorers.  Our reading of the opponents' own `4NT` there
    /// stays on HCP.
    pub rebid_checkback_shape_keycard: bool,
    /// Responder's floors over the 22–24 `2NT` rebid after `2♣`
    ///
    /// `2♣ - 2♦ - 2NT` and `2♣ - 2♥ - 2NT` reuse the `2NT`-opening response
    /// table, whose bands are set for a 20–21 opener: Stayman on 5+, `3NT` on
    /// 5–10, pass below 5.  Opposite 22–24 game needs two points fewer, so
    /// responder passed 3–4 counts where BBA bids `3♣` Stayman (3+) or `3NT`.
    /// On, every HCP band of that table (Stayman, `3NT`, pass, `4NT`, `6NT`,
    /// and the quantitative pair after `3♣ - 3♦`) is lowered by two over the
    /// `2♣` rebid; the direct `2NT` opening is untouched.  The 2026-09-30
    /// anchor prices the hole at 138 rows, −0.7k plain / −0.7k PD per 409,600
    /// boards (docs/next-steps.md item 2, the strong `2♣` lane).  **Shipped
    /// default-on 2026-10-01**: `scripts/ab-strong-two-notrump.sh` won all
    /// four cells, plain +0.0009 / +0.0016 and PD +0.0006 / +0.0013
    /// IMPs/board (none / both), 79 / 83 fired per 204,800.
    pub strong_two_notrump_floors: bool,
    // --- notrump/crawling_stayman.rs
    // --- notrump/sixcard_invitation.rs
    /// Raw strength floor for inviting with a six-card major
    ///
    /// The `point_count + trump length` floor at which a six-card-major
    /// responder *invites* game — transfer at the two level, then jump to `3M` —
    /// instead of resting in the passed two-level partscore.  **Default 13**
    /// (on): the invitational band is
    /// `[13, `[`texas_game_floor`][Self::texas_game_floor]`)`, i.e. the
    /// just-below-blast sixes route through a `3M` invite; opener accepts on
    /// [`sixcard_accept_floor`][Self::sixcard_accept_floor].  Raise it to
    /// [`texas_game_floor`][Self::texas_game_floor] (14) to empty the band and
    /// turn the invite *off*.
    ///
    /// On by default as standard, expected major-suit bidding.  A paired A/B vs
    /// BBA (1.536M boards/arm, `--filter-1nt`, floor 13 over 14, accept floor
    /// 18; 1607 fired, 0.10%) measured **plain +0.619 IMPs/fired vul none,
    /// +1.820 both (CI excl 0); PD −0.211 / +0.561** — perfect-defense doubling
    /// trims the vul-none edge (the 3-level tax: the decline branch rests in
    /// `3M`), but a 6-card-fit `3M` partscore is not realistically doubled into a
    /// penalty at IMPs, so the PD-none figure overstates the downside.
    /// Double-dummy can't see the invite's real edge anyway — the `3M` brake on
    /// the thin games real defenders beat — so the conventional invite is kept
    /// on.  `probe-jacoby-invite-eval` experiment I has the opener-threshold
    /// sweep.
    pub sixcard_invite_floor: u8,
    /// Raw strength floor for accepting a six-card-major invitation
    ///
    /// Opener's accept floor for the six-card-major invite (`…3M → 4M`) on
    /// `point_count + trump length`; below it opener passes `3M`.  **Default
    /// 18**: a flat 15 with a doubleton in the major (15 + 2) declines, a 15 with
    /// three-card support (15 + 3) or any 16+ accepts — the ≈15% decline the
    /// probe's opener sweep found optimal.  Consulted only when the invite is on
    /// ([`sixcard_invite_floor`][Self::sixcard_invite_floor] <
    /// [`texas_game_floor`][Self::texas_game_floor]).
    pub sixcard_accept_floor: u8,
    // --- notrump/transfer_slam.rs
    /// Author the transfer slam-try structure
    ///
    /// After a Jacoby transfer completes (`1NT - 2♦ - 2♥` / `1NT - 2♥ - 2♠`), a
    /// single-suited five-card major with slam-invitational values (16+ HCP,
    /// opposite the 15–17 opener) bids the *other* major (`3♠` / `3♥`) as an
    /// artificial slam try agreeing the transfer major; opener launches RKCB with
    /// a maximum (`4NT`) or signs off in the major game (`4M`), and the `slam`
    /// 1430 ladder places the slam.  Mirrors the Stayman `3OM` slam try, which
    /// the transfer path lacked — so a strong balanced five-card-major responder
    /// used to rest in `3NT` while a major slam was cold (the dominant
    /// double-dummy leak in our `1NT` opening vs BBA).
    ///
    /// **On by default** — a paired on/off A/B (320k boards, shared seed, vs the
    /// BBA reference) measured **plain +0.0012 IMPs/board (95% CI ±0.0004), PD
    /// +0.0012 — +1.42 IMPs/fired in both regimes** (275 fired, 0.09%), every CI
    /// excluding 0.  Inert while the default-on GF-majors structure owns the same
    /// slot; it is that structure's fallback.
    pub transfer_slam_try: bool,
    // --- notrump/invitational_majors.rs
    /// Author the invitational five-card-major structure
    ///
    /// 5♠4♥ at invitational+ values keeps off the spade transfer and bids
    /// Stayman, inviting with a `2♠` rebid over opener's `2♦` (non-forcing) or
    /// `2♥` (forcing); 5♥4♠ transfers to hearts and rebids `2NT` (showing the
    /// four spades) or `2♠` (an artificial relay denying them).  A Muppet-style
    /// swap brought down to the two-level over `1NT`.
    ///
    /// **On by default** — a paired A/B vs BBA (1.28M boards/arm, `--filter-1nt`,
    /// vul none) measured **+0.375 IMPs/fired plain (+0.0020/board, 95% CI
    /// ±0.0004) and +0.134 PD (+0.0007/board, 95% CI ±0.0005)**, both excl 0.
    /// The win needed the doubled-`2♦` escape (`1NT - 2♣ - 2♦ (X)` systems-on
    /// rebase in `competition.rs`): without it the reroute walked 5♠4♥ into a
    /// doubled artificial `2♦` it passed out, and PD was a wash (−0.0001).
    pub invitational_5card_majors: bool,
    // --- notrump/texas.rs
    /// Route strong Texas hands through the slam-drive continuations
    ///
    /// The direct `1NT - 4♥/4♠` is a *non-forcing* slam try — opener moves only
    /// with a maximum, else passes the major game.  That strands the strong
    /// responder: a 16+ six-card-major hand opposite a *minimum* `1NT` (the
    /// majority) has a cold slam the opener vetoes by passing.  When on, the
    /// direct `4♥/4♠` is capped at the bare 15 invitational cusp (opener-decides
    /// is right there), and a 16+ hand instead Texas-transfers (`4♣/4♦`) and,
    /// over opener's completion, drives its own RKCB (`4NT`) — reaching the slam
    /// regardless of opener's minimum, exactly as the reference bidder does.
    ///
    /// **On by default** — a paired on/off A/B (320k boards, shared seed, vs the
    /// BBA reference) measured **plain +0.0024 IMPs/board (95% CI ±0.0006), PD
    /// +0.0024 — +5.87 IMPs/fired in both regimes** (131 fired, 0.04%), every CI
    /// excluding 0.
    pub texas_slam_drive: bool,
    /// Raw strength floor for the Texas game transfer
    ///
    /// The `point_count + trump length` floor at which a 6-card-major responder
    /// blasts game via South African Texas (`4♣/4♦`) instead of transferring at
    /// the two level.  **Default 14** (a 6-bagger needs 8 points, a 7-bagger 7).
    /// Below the floor the hand transfers at the two level (and passes the
    /// partscore).  No explicit upper cap: the slam-try `4♥/4♠` (weight 2.6)
    /// outranks the game blast (2.5) for the 15-18 band, so a slam-interested
    /// hand takes the direct slam try regardless.
    ///
    /// The book inherited a *raw-HCP* floor of **9** verbatim from the old
    /// transfer-then-game route (only the 15-18 slam edge was ever measured).  A
    /// double-dummy screen (`probe-jacoby-invite-eval`) found that 7-8 HCP 6-card
    /// hands score far better in `4M` than the partscore they stop in, that
    /// opener should *never decline* (so an invite degenerates to a blast), and
    /// that the `3M` invite-landing is a *worse* contract than `2M` at every
    /// strength (these one-suiters make 8 or 10 tricks, rarely 9) — so the choice
    /// is binary, pass-`2M` or blast-`4M`, with no invitational band.  At this
    /// *fit-rich* boundary distribution is a real trick (the 6th trump, ruffs),
    /// so the screen (experiments F/G) ranked `point_count + length` > CCCC >
    /// points > raw HCP for the blast decision — unlike the no-fit invite line
    /// (`probe-nt-invite-eval`) and the slam edge (`probe-texas-slam-eval`) where
    /// honors dominate and HCP won.
    ///
    /// Paired A/Bs vs BBA (1.024M boards/arm, `--filter-1nt`):
    /// `point_count+len≥14` over the old HCP-9 baseline measured **plain
    /// +0.0102/board vul none, +0.0171 both; PD +0.0082 / +0.0141**, and over a
    /// raw-HCP≥7 floor (the same aggressiveness) **plain +0.0013 / +0.0018; PD
    /// +0.0014 / +0.0019** — every regime a win, all 95% CI excl 0.  `14` matches
    /// the HCP≥7 blast rate while promoting shapely sixes (a 6-4 makes the cut at
    /// a bare 6) and demoting wasted-honor sevens.
    pub texas_game_floor: u8,
    // --- notrump/stayman.rs
    // --- notrump/splinter.rs
    /// Responder's HCP floor for the `1NT` splinter
    ///
    /// **Default 9** — BBA's measured floor for the same slot, and BWS's
    /// "strong".  Exists so the 8-versus-9 sweep is a flag rather than a rebuild;
    /// the eight is the marginal case, since a `3-1-4-5` eight currently *passes*
    /// `1NT`.  Consulted only while the splinter itself is authored
    /// (`nt_splinter`).
    pub nt_splinter_floor: u8,
    // --- notrump/stayman_slam.rs
    /// Author the Stayman cue-bid continuation
    ///
    /// Responder's continuation after opener cue-bids in cooperation with the
    /// `3OM` slam try (`1NT - 2♣ - 2M - 3OM - 4x`).  Opener's cue shows a control
    /// below the trump major with a maximum; without a responder node the floor
    /// *passed the cue* — often below game.  On, responder keycards (`4NT` RKCB)
    /// with slam values or signs off in the major game.
    ///
    /// **On by default** — the cue dead-end was the dominant Stayman leak vs BBA
    /// (≈20% of the tail-loss IMPs, `bba-gen --isolate-opening bba`).
    pub stayman_cue_continuation: bool,
    /// Author the Stayman minor-slam try
    ///
    /// Over opener's Stayman answer, responder's jump-free `3♣`/`3♦` shows a
    /// *natural* 5+ minor with slam values (14+) and no fit for opener's major —
    /// the 5-4 two-suiter whose four-card major (the reason for the `2♣` detour)
    /// missed.  Opener cooperates by raising the minor with a fit + maximum (else
    /// `3NT`), and responder keycards over the raise.
    ///
    /// **On by default** — the A/B landed +3.29/+4.02 IMPs/fired (none/both,
    /// plain DD; PD identical, no doubling artifact) across 151 fired boards,
    /// zero losses.
    pub stayman_minor_slam_try: bool,
    // --- notrump/long_minor.rs
    /// Author the source-of-tricks-eight long-minor force
    ///
    /// Whether a *source-of-tricks eight* forces `3NT` over `1NT` instead of
    /// transferring.  The hand: 8 HCP, no four- or five-card major (so it uses
    /// neither Stayman nor Jacoby), and a long minor that runs — a **7+ card
    /// minor**, or a **6-card minor headed by two of the top three honors**.
    ///
    /// **Off by default — measured a LOSS and kept only as an A/B instrument.**
    /// An analytic screen (`probe-force-eight`, 16M deals) looked positive —
    /// forcing `3NT` beat a *notrump* invite/pass by +0.2 to +0.5 IMPs/board —
    /// but that baseline is a fiction: these hands do not stop in notrump, they
    /// *transfer*, and the transfer reaches the suit game.  The live A/B against
    /// the real routing (`ab-long-minor-force`, 8M deals, plain DD, vul none)
    /// measured **−7.12 IMPs/fired** (club source −7.07: the `2♠` transfer drives
    /// to a *making 5♣* that `3NT` throws away; diamond source is a wash — the
    /// `2NT` transfer already reaches `3NT`).  So no shape forces; the transfer
    /// machinery bids these hands strictly better.
    pub long_minor_force: bool,
    // --- notrump/minor_transfers.rs
    /// Author responder's diamond splinters after the `2NT` transfer
    ///
    /// Over opener's `3♦` (fit) or `3♣` (short diamonds), responder's `3♥`/`3♠`
    /// shows a game-forcing diamond hand with a void or low singleton in the bid
    /// major, so opener places the game — `3NT` with the short suit stopped, else
    /// `5♦`.  Without it the hand bids a blind `3NT`.  Mirrors the club side's
    /// long-shipped splinter lane (`club_splinter`).
    ///
    /// The fit is assured differently at each node: after `3♦` opener holds 3+♦,
    /// so both members of the `2NT` class (6+♦ and 5♦4♣) qualify; after `3♣`
    /// there is no fit, so the splinter needs a self-sufficient 6+♦.
    ///
    /// **On by default.**  `ab-nt-splinter --diamond`, 6M boards per vulnerability,
    /// seed 1786613240, 5103 fired (0.085%) / 650 divergent: plain DD
    /// **+1.01/+1.23 IMPs/fired** (+0.0009/+0.0010 per board) NV/vul, PD
    /// **+1.20/+1.44** (+0.0010/+0.0012 per board) — a win on both scorings, so
    /// no doubling artifact.  The sd-lead bracket agrees (+0.0007/+0.0008
    /// plain, +0.0008/+0.0010 PD per board, 95% CI ±0.0001).  Self-play: BBA
    /// has no counterpart toggle, so a measurement against it would price
    /// misinformation rather than the treatment.
    pub diamond_splinter: bool,
    /// The `4m` slam try above a completed Puppet minor transfer
    ///
    /// `Some(N)` authors the rung on `points(N..) & len(minor, 6..)`. The
    /// supported diamond completion instead uses the full `2NT` class when
    /// [`Self::minor_transfer_slam_fit`] is on. The shipped default is
    /// `Some(13)`; `None` restores the former slamless lane.
    ///
    /// Without it **every** Puppet minor lane tops out at `3NT` or a `5m`
    /// opener places unasked, and the transfer is uncapped at the top: the
    /// game/partscore boundary is a hardcoded `8` at every site and there is no
    /// boundary above it, so a 17-count with six clubs to the AKQJ facing a
    /// 16-17 notrump — 33-34 combined — takes the same `3NT` an 8-count takes.
    /// The direct quantitative `4NT` is not the escape hatch it looks like: it
    /// is weight 120 against the transfers' 130 and the classes overlap, so the
    /// long-minor hand transfers (`docs/minor-transfer-slam.md`).
    ///
    /// Four rungs, one base treatment — the same call in the four seats a
    /// Puppet minor transfer can reach
    /// (`notrump::minor_transfers::minor_slam_try`, weight 95):
    ///
    /// - `1NT - 2♠ - 2NT -` and `1NT - 2♠ - 3♣ -`, the club lane over opener's
    ///   minimum and maximum;
    /// - `1NT - 2NT - 3♦ -` and `1NT - 2NT - 3♣ -`, the diamond lane over the
    ///   completion and over the pass-or-correct denial.
    ///
    /// Weight 95 is **below** the splinters (100) and **above** `3NT` (90), so
    /// a slam hand holding a shortness still splinters — the more informative
    /// call — and only the flat slam hand gives `3NT` up.  That is the trade
    /// the arm prices: there is no room under `3NT`, so every rung above it is
    /// bought with the notrump game.
    ///
    /// Opener's answer **is** authored
    /// (`notrump::minor_transfers::minor_slam_answer`) — asking keycard
    /// (`4NT`, RKCB via `american::slam::rkcb_rows`) on
    /// [`Self::size_ask_accept_floor`], else declining to `5m`.  Leaving it to
    /// the floor does not work, and this lane is where that was proved:
    /// probed at `1NT - 2♠ - 3♣ - 4♣ -` with the rung unauthored, opener's
    /// whole vocabulary is `{4♥ 1.500, Pass 0.000}` and a balanced 16 takes the
    /// `4♥`.  `Context::undisturbed` holds here, so the keycard ask is
    /// nominally available — but an unauthored `4♣` reads as nothing, partner's
    /// *shown* floor is zero, and the ask's `combined_points(29)` sums a
    /// 16-count to 16.  The reading gate and the points gate are one gate.
    ///
    /// Mirrors [`CompetitionKnobs::multi_minor_slam_try`], which is the same
    /// treatment in the contested `(2♦)` Multi lane and shipped `Some(15)`.
    /// This quiet lane ships `Some(13)`: two independent 8M-board seeds made
    /// every DD, PD, and sd-lead cell positive, and the nested 13–14 slice was
    /// positive in all eight DD/PD cells (`docs/minor-transfer-slam.md`).
    pub minor_transfer_slam_try: Option<u8>,
    /// Let the exactly-5♦, 4+♣ member of the `2NT` transfer class use the
    /// `4♦` slam try after opener completes to `3♦`
    ///
    /// This changes only the supported completion: after opener's `3♣`
    /// pass-or-correct denial, responder still needs six diamonds.
    ///
    /// **On by default.** Two independent 8M-board seeds made all eight
    /// plain-DD/perfect-defense cells positive at the shipped 13-point floor:
    /// +0.99/+1.40 then +1.40/+1.88 IMPs/fired plain (none/both vulnerable),
    /// with perfect defense +1.00/+1.40 then +1.34/+1.83. See
    /// `docs/minor-transfer-slam.md`.
    pub minor_transfer_slam_fit: bool,
}

impl Default for NotrumpKnobs {
    fn default() -> Self {
        Self {
            size_ask_eight: SizeAskEight::Shipped,
            size_ask_accept_floor: 16,
            stayman_both_majors: true,
            stayman_5card_max: true,
            minor_min_to_3nt: false,
            transfer_super_accept: false,
            transfer_longer_major: true,
            quantitative_six_notrump: true,
            quantitative_thirty_two: true,
            two_notrump_super_accept: true,
            two_notrump_transfer_rebid: false,
            rebid_checkback: true,
            rebid_checkback_shape_keycard: true,
            strong_two_notrump_floors: true,
            sixcard_invite_floor: 13,
            sixcard_accept_floor: 18,
            transfer_slam_try: true,
            invitational_5card_majors: true,
            texas_slam_drive: true,
            texas_game_floor: 14,
            nt_splinter_floor: 9,
            stayman_cue_continuation: true,
            stayman_minor_slam_try: true,
            long_minor_force: false,
            diamond_splinter: true,
            minor_transfer_slam_try: Some(13),
            minor_transfer_slam_fit: true,
        }
    }
}

/// The opening book's build-time knobs
///
/// Each field is one build-time setting; *derived* readings stay functions of
/// the module that owns them rather than becoming fields.  `two_notrump_wide` is
/// read at classify time as well and so lives only in `DecisionProfile`,
/// deliberately absent here.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct OpeningKnobs {
    // --- openings/one_notrump.rs
    /// Open our strong `1NT` at all — **default on**
    ///
    /// Off, a strong balanced 15-17 opens a minor instead, so a diagnostic can
    /// isolate our *defense* to an opponent's `1NT` without our own `1NT`
    /// openings polluting the duplicate (`bba-match --no-our-1nt`).
    pub open_one_notrump: bool,
    /// Gauge the `1NT` range in Andrews' fifths rather than plain HCP
    ///
    /// **Default off.**  On restores the legacy `fifths(14.5..17.5)`, centre-matched
    /// to plain HCP 15-17; the shipped plain-HCP gauge opens `1NT` a touch more
    /// often.
    pub one_notrump_fifths: bool,
    /// Which balanced shapes the strong `1NT` opening admits
    ///
    /// **Default [`NotrumpShape::Wide6322`].**  The web Settings shape radio.
    pub notrump_shape: NotrumpShape,
    /// Admit the off-shape `1NT` (a singleton honour in 4441/5431)
    ///
    /// **Default off** (byte-identical); on also admits 5422.  Read by the
    /// generated convention card as well as by the rules.
    pub one_notrump_offshape: bool,
    // --- openings/weak_two.rs
    /// Optional raw-HCP band gauging the weak-two opening
    ///
    /// **Default `None`** — the shipped rule-of-N+8 `points(5..=10)`.  `Some`
    /// gauges `lo..=hi` in raw HCP instead.  The opening is *fit-unknown*, so a
    /// preempt's length is already pinned by the six-card requirement and
    /// gauging its *strength* in shape-crediting `points` double-counts that
    /// length: a six-card suit reads `+max(0, L2−8)`, +0 on 6-2-2-3 up to +2 on
    /// 6-4-2-1, so no single `points` shift restores a clean cutoff.  Only the
    /// fit-unknown *opening* moves — the Ogust min/max answers stay on `points`
    /// because responder's `2NT` promises support, mirroring the 2/1 gate's
    /// hcp/support-points fit-split.
    ///
    /// **Rejected default-on**: `hcp(5..=10)` measured a wash on the sd-lead
    /// scorer (−0.0045 NV / −0.0018 vul, CIs span 0) — a weak two is a preempt,
    /// and the plain-DD remnant the point-count campaign priced here is the
    /// obstruction/disclosure wall, not a fixable gauge.  A major-only carve
    /// measured strictly worse (sd-vul −0.0113).  Retained as a single-dummy
    /// re-measure candidate (`docs/point-count-threshold-campaign.md`).
    pub weak_two_hcp: Option<(u8, u8)>,
    /// Optional honour-location evaluator gauging the weak-two opening
    ///
    /// **Default `None`**; wins over [`weak_two_hcp`][Self::weak_two_hcp] when
    /// both are armed.  Tests the follow-up to the rejected raw-HCP re-gauge:
    /// that *where the honours sit* — concentrated in the six-card suit versus
    /// scattered through the short suits — separates the weak twos worth their
    /// disclosure from the rest.  Like the HCP knob, only the fit-unknown
    /// opening moves.
    pub weak_two_eval: Option<WeakTwoEval>,
    /// Open wild weak twos (five- or six-card suit, `points(3..=12)`)
    ///
    /// **Default off** (byte-identical).
    pub weak_two_wild: bool,
    // --- weak_twos.rs
    /// Prefer a good five-card major to the Ogust ask over a weak `2♦`
    ///
    /// **Default on.**  The old node ranked Ogust `2NT` (weight 2.0) above every
    /// new suit (1.5), so ♠AKT862 ♥AKJ92 ♦xx asked about diamond quality rather
    /// than showing eleven cards in the majors — the major only escaped when
    /// responder was short enough in diamonds to fail Ogust's `support(2..)`.
    /// On, the two major rules outrank Ogust **over `2♦` only**: there `2♥`/`2♠`
    /// is *cheaper* than `2NT` and forcing, so the ask is deferred rather than
    /// lost.  Over `2♥`/`2♠` a new suit costs `2♠` or the three level, so Ogust
    /// keeps priority.
    ///
    /// Expressed as a weight, not as a gate on the Ogust rule: `top_honors` is
    /// part of the new-suit gate, so excluding "any five-card major" from Ogust
    /// would strand 14+ hands like ♠QJxxx ♦xx, which have no new-suit rule at
    /// all.  The cost is that `2NT`'s projected reading still promises only
    /// "14+, 2+♦" and does not deny a major.
    ///
    /// Default-on on measurement: the enriched probe
    /// (`examples/probe-weak-two-major --mode ogust`, 20 000 accepted deals,
    /// 0.069% trigger density, 85% divergent) scored **+3.048 IMPs/accepted
    /// deal** under perfect defense, CI [+2.911, +3.184], and **+1.668** under
    /// plain DD, CI [+1.563, +1.773] — ≈+0.0021 IMPs/board.
    pub weak_two_major_priority: bool,
    /// Answer partner's weak two with the longest suit first
    ///
    /// **Default on**; off restores the pre-repair argmax race.  The new-suit
    /// rules all carry weight 1.5, so before the repair the winner was decided
    /// by `Table::next_call`'s tie-break — descending sort, first *legal* call,
    /// i.e. the **cheapest** bid.  ♠AKT862 ♥AKJ92 therefore responded `2♥` to a
    /// weak `2♦`, suppressing the longer and higher suit.  On, each rule gains
    /// `longest_unbid`, making the choice a constraint: longest first, an
    /// equal-length tie to the higher rank.  Same doctrine as
    /// [`longest_first_advance`][DefenseKnobs::longest_first_advance_enabled] on the
    /// advance side, and like it the condition is a `shapes` partition, so the
    /// *reading* also pins the relative length.
    ///
    /// Default-on as a doctrine repair, not a measured win: the collision needs
    /// two qualifying five-card suits opposite a weak two, roughly one board in
    /// 10⁴, so a random-deal A/B cannot resolve it.  The knob exists to ablate
    /// it in the enriched probe (`examples/probe-weak-two-major --mode tie`).
    pub weak_two_longest_first: bool,
    // --- openings.rs
    /// Open **5542**: `1♦` promises four-plus diamonds, `1♣` two-plus clubs
    ///
    /// **Default off** (better minor: the longer minor, `1♦` on 4-4, `1♣` on
    /// 3-3, so `1♦` can be three cards).  On, every hand without a five-card
    /// major opens `1♦` with four-plus diamonds and `1♣` otherwise — so a
    /// 4=4=3=2 opens a doubleton `1♣`, and a (xx)45 opens `1♦` as a canapé
    /// (the Watermelon Dutch Doubleton plugin's host precondition,
    /// <https://jdh8.github.io/watermelon-dutch/>).  Nothing else moves: the
    /// response and rebid tables are american's.  The opening call itself
    /// still reads as better minor (`1♦` 3+), but a later decision reads our
    /// `1♦` off the rule as 4+ (the default reads 0–13 there), so the knob moves
    /// the neural floor's input.  **Measured loss 2026-09-24** (`673d2d05`, seed
    /// 1790272207, 204,800 boards/cell): plain −0.0067/−0.0154, PD
    /// −0.0145/−0.0220 IMPs/board (none/both).  About two thirds of it comes
    /// from boards where the auctions were identical up to the divergence, from
    /// that input shift, so a fair re-measure needs a floor retrained on a 5542
    /// corpus.
    pub five_five_four_two: bool,
    /// Open `1M` on **every** 11-HCP five-card major in first/second seat
    ///
    /// **Default off.**  The base band is `points(12..=21) & hcp(10..)`, so an
    /// 11-count opens only when its shape upgrades it — unbalanced with no
    /// wasted short honour.  On, the flat 5-3-3-2 and the wasted-doubleton
    /// 11-counts open too.  Nothing else moves: responses read the wider
    /// opening off the rule.  Third/fourth seat already open `points(11..)`.
    /// `bba-gen --ns-eleven-count-majors` (`scripts/ab-eleven-count-majors.sh`).
    pub eleven_count_majors: bool,
    /// Open `1M` on a 10-HCP **5-4-3-1** with no wasted short honour in
    /// first/second seat
    ///
    /// **Default off.**  Such a hand reads 11 points, one short of the base
    /// band; BBA opens it.  Other 10-counts — 5-4-2-2, 5-4-4-0, 6-3-2-2, or any
    /// wasted holding — still pass.  Independent of
    /// [`eleven_count_majors`][Self::eleven_count_majors]; the two together
    /// copy BBA's light major openings.  `bba-gen --ns-ten-count-majors`
    /// (`scripts/ab-ten-count-majors.sh`).  Measured 2026-10-05: a plain wash
    /// and a PD loss alone, a doubling artifact with the 11-count knob.
    pub ten_count_majors: bool,
    /// Open the **longer suit** on a five-card major under a longer suit:
    /// `1m` on six or more in the minor, `1♥` on five spades and six or more
    /// hearts
    ///
    /// **Default off**, measurement queued 2026-11-25
    /// (`scripts/ab-longer-suit-first.sh`).  Off, a five-card major always
    /// opens `1M` and 5-5 or longer in the majors opens `1♠`, so a 1=5=1=6
    /// opens `1♥` and a 5=6=1=1 opens `1♠`.  BBA opens the long suit: on
    /// anchor `a0977ce9` that pair is 1,787 rows per 409,600 boards, −2,878
    /// plain / −2,406 PD (a first-call pair, so it prices BBA's continuations
    /// too).  On, three rules above the majors take the hand at the base
    /// band (12+ points, 10+ HCP); a third- or fourth-seat 11-point hand
    /// still opens the major.  Nothing else is authored: opener's rebids are
    /// the natural ones (the major at the one level, a reverse on extras, the
    /// minor again on a minimum).  `bba-gen --ns-longer-suit-first`,
    /// `PROBE_LONGER_SUIT_FIRST=1` in `probe-decision`.
    pub longer_suit_first: bool,
    /// The heart half of [`longer_suit_first`][Self::longer_suit_first]
    /// alone: `1♥` on five spades and six or more hearts, the minors
    /// untouched
    ///
    /// **Default on** since 2026-11-27 (`scripts/ab-longer-hearts-first.sh`
    /// vs BBA, 1,638,400 boards a cell, 717–775 fired: plain +376 / +366 /
    /// +507 / +432 IMPs none / ns / ew / both, PD +471 / +512 / +603 / +531;
    /// plain win at none and ew, non-inferior at ns and both, PD win 4/4).
    /// The whole knob lost on its `1m` half and on the reading drift the
    /// widened `1m` causes; this half alone wins.  Off:
    /// `bba-gen --no-ns-longer-hearts-first`, `PROBE_LONGER_HEARTS_FIRST=0`
    /// in `probe-decision`.
    pub longer_hearts_first: bool,
    /// The HCP floor from which a **six-card major** opens the strong `2♣`
    ///
    /// **Default `None`**, measurement queued 2026-11-25
    /// (`scripts/ab-strong-two-six-major.sh`, arm `Some(20)`).  `None`: `2♣`
    /// needs 22 points, so a 20-count 6322 opens `1M` and plays there when
    /// responder passes on 0–5.  BBA opens `2♣` on it: on anchor `a0977ce9`
    /// our `1M` against its `2♣` is 954 rows per 409,600 boards, −1,429 plain
    /// / −1,141 PD, and the 20–21 HCP hands with a six-card major and no
    /// second suit are 366 of them, −661 plain (a first-call pair, so it
    /// prices BBA's continuations too).  `Some(floor)`: one more `2♣` rule,
    /// `floor`+ HCP with six or more in a major.  Nothing else is authored:
    /// the strong-`2♣` lane's answers still count opener for 22.  Not under
    /// the wide `1♣`.  `bba-gen --ns-strong-two-six-major HCP`,
    /// `PROBE_STRONG_TWO_SIX_MAJOR=HCP` in `probe-decision`.
    pub strong_two_six_major: Option<u8>,
    /// Play the **wide, non-forcing `1♣`** with its `1♦!` catch-all relay —
    /// the Watermelon Dutch Doubleton plugin (<https://jdh8.github.io/watermelon-dutch/>)
    ///
    /// **Default off.**  On, both minor openings run 11–23 HCP and host the
    /// strong hands that are neither a five-card major nor a six-card minor
    /// nor 24+ (those open the strong `2♣!`, narrowed from american's 22+ to
    /// the book's "21+ with a five-card major or six-card minor, or any 24+");
    /// american's 20–21 `2NT` stays.  Responder's `1♦!` relay holds every hand
    /// with no other call — the weak short-club hands, the 6–11 no-major hands
    /// the notrump ladder does not take, and the 16+ balanced hands too strong
    /// for `3NT` — and opener's rebid ladder over it sorts the range: cheap
    /// naturals at 11–17, `1NT`/`2M`/`2NT!` at 18–20, the artificial `2♦!`
    /// at 21–23.  `2♣` is a natural invite-or-better and `2♦` a natural game
    /// force, both five-plus in the minor with no four-card major, each with
    /// opener's answers and responder's game placement authored.  Independent
    /// of [`five_five_four_two`][Self::five_five_four_two] (the plugin is
    /// written for a 5542 host; over better minor it merely reads `1♣` as
    /// three-plus).  The deep tails after opener's rare `1NT` (18–20) and
    /// `2♦!` (21–23) rebids are **not** authored — american's natural-`1♦`
    /// nodes sit there and misread the relay; measure before authoring.  The
    /// card discloses the wide `1♣` through the WJ header (no `.bbsa` row
    /// expresses it), which is also what the compact floor input reads.  The
    /// package lives in `american/wide_one_club.rs`.  **Measured
    /// 2026-09-24, stays off**: the whole-arm A/B wins every cell (plain
    /// +0.0184/+0.0171, PD +0.0195/+0.0163 IMPs/board, none/both), but the
    /// boards *they* open carry most of it: the regime slot this knob sets
    /// stops the default floor pulling their `3NT` (now
    /// `InstinctProfile::their_3nt_pull_veto`).  On boards we open it is a
    /// plain-DD win and a PD wash (+580/−570 IMPs over 204,800 boards).  The
    /// historical Dutch-system measurements are in
    /// `docs/archive/dutch-system.md`.
    pub wide_one_club: bool,
    // --- multi.rs
    /// Open a **Multi `2♦`** — one artificial `2♦!` replacing all three weak twos
    ///
    /// **Default off.**  On, `2♦!` is 4-10 HCP with exactly one six-card major,
    /// weak only, never in fourth seat, and the natural weak `2♦`/`2♥`/`2♠` are
    /// deleted.  A six-card *diamond* suit then has no opening and passes, and
    /// [`weak_two_hcp`][Self::weak_two_hcp],
    /// [`weak_two_eval`][Self::weak_two_eval], [`weak_two_wild`][Self::weak_two_wild],
    /// [`weak_two_major_priority`][Self::weak_two_major_priority] and
    /// [`weak_two_longest_first`][Self::weak_two_longest_first] all go inert
    /// under this gate.  (The Polish two-suiter `2♥`/`2♠` that would re-house
    /// the weak majors are unauthored.)
    ///
    /// The base table is BBA's Multi book copied verbatim
    /// (`docs/ai-bidder/bba-multi-2d-opening.md`) so our rows and the WJ teacher
    /// net share a system; [`multi_two_diamonds_champion`][Self::multi_two_diamonds_champion]
    /// swaps responder's table for the champion spec.  Measured on the retired
    /// Dutch system 2026-08-24 as a plain-DD loss against natural weak twos
    /// (`docs/archive/dutch-system.md` §Phase 3).  **Measured on american
    /// 2026-09-25, stays off**: a loss in every cell, single-dummy included
    /// (`scripts/ab-multi-2d.sh`, SEED_BASE 1790278480), as expected of the
    /// Multi alone — with `2♥`/`2♠` left unused it gives up the natural weak
    /// `2♦` for concealment only.  A fair fight needs the two-suiters above
    /// authored alongside it.
    ///
    /// Not to be confused with `TheirDisclosures::two_diamonds_multi`, which is
    /// the *opponents'* Multi `2♦` **overcall of our 1NT** (Woolsey Multi-Landy)
    /// — a different lane, a different call, and an intermediate rather than a
    /// weak hand.
    pub multi_two_diamonds: bool,
    /// Play the **champion** Multi `2♦` structure rather than BBA's
    ///
    /// Read only under [`multi_two_diamonds`][Self::multi_two_diamonds].
    /// **Default on** — the pre-registered flip condition (a measured win over
    /// the BBA-verbatim base) was met twice: +0.0080 plain NV on the aborted
    /// 2026-08-24 run (SEED_BASE 1787570257) and +0.0064/+0.0097 plain,
    /// +0.0069/+0.0099 SD-PD (NV/vul, 204 800 bd/vul, SEED_BASE 1787574574)
    /// on the post-repair rerun.  Anchor runs pin the base by setting this
    /// `false` explicitly.
    ///
    /// The champion is jdh8's own spec (<https://polish.club/2D.html>): `2♠` a
    /// plain pass-or-correct rather than a banded 12-17, `2NT` an
    /// invitational-or-better ask rather than 16+, `3♣`/`3♦` natural **forcing**
    /// rather than a natural to-play club bid and an artificial try, `3♥`/`3♠`
    /// competitive pass-or-correct rather than natural, the natural `4M` floor
    /// widened to 10+ to re-house the displaced seven-card hands, and `XX` over
    /// their double an ask for the major opener does *not* hold.
    ///
    /// It is **not `.bbsa`-expressible**: BBA reads a champion `3♥` as natural.
    /// That is why the verbatim base exists and stays pinned for anchor runs.
    pub multi_two_diamonds_champion: bool,
}

impl Default for OpeningKnobs {
    fn default() -> Self {
        Self {
            open_one_notrump: true,
            one_notrump_fifths: false,
            notrump_shape: NotrumpShape::Wide6322,
            one_notrump_offshape: false,
            weak_two_hcp: None,
            weak_two_eval: None,
            weak_two_wild: false,
            weak_two_major_priority: true,
            weak_two_longest_first: true,
            five_five_four_two: false,
            eleven_count_majors: false,
            ten_count_majors: false,
            longer_suit_first: false,
            longer_hearts_first: true,
            strong_two_six_major: None,
            wide_one_club: false,
            multi_two_diamonds: false,
            multi_two_diamonds_champion: true,
        }
    }
}

/// The response and raise books' build-time knobs
///
/// Each field is one build-time setting; *derived* readings stay functions of
/// the module that owns them rather than becoming fields.
/// `longer_major_response` is read at classify time as well — the M6.4
/// control-bid classifier reads the same discipline the response rule authors —
/// and so lives only in `DecisionProfile`, deliberately absent here.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ResponseKnobs {
    // --- responses/two_over_one.rs
    /// Author the fit leg of the major 2/1 game force
    ///
    /// **Default on** — shipped 2026-07-15 jointly with the `Hcp13` gate
    /// (alone a vul-only plain win; the pair plain +0.0033/+0.0048, PD
    /// +0.0070/+0.0087 NV/vul — the fit leg re-admits with support what the
    /// hcp gate demotes).  Off-switch `--no-ns-two-over-one-fit` in `bba-gen`.
    ///
    /// On: a hand with exactly three-card support and a biddable side suit
    /// enters the 2/1 on `support_points(13..)` — the 2/1 is a preparation for
    /// `4M`, and the fit is privately known (opener promised five), so
    /// shortness counts.  Off: every 2/1 is gauged by the no-fit gate alone.
    pub two_over_one_fit: bool,
    /// The gauge for the no-fit leg of the major 2/1 game force
    ///
    /// **Default [`TwoOverOneGate::Points13`]** — shipped 2026-07-25 under the
    /// PointCount scale (277059f): `points(13..)` re-admits the shapely 11-12
    /// HCP hands that the raw-HCP `Hcp13` gate demoted to a forcing 1NT.
    /// `Hcp13` (shipped 2026-07-15) is the shape-indifferent opt-out.
    /// `--ns-two-over-one-gate` in `bba-gen`.
    pub two_over_one_gate: TwoOverOneGate,
    /// Name natural per-call suit lengths in the major 2/1 game force
    ///
    /// **Default off** (uniform four, book byte-identical).  Measured
    /// 2026-12-16 vs BBA on `american()`: non-inferior in all eight cells and
    /// no plain win (−0.0002 / −0.0003 / −0.0002 / −0.0003 IMPs/board, about
    /// 590 boards a cell), so it stays opt-in.  The three-card `2♣` outranks
    /// a five-card heart suit, which costs more than the catch-all earns
    /// (`scripts/ab-two-over-one-natural-lengths.sh`).
    /// `--ns-two-over-one-natural-lengths` in `bba-gen`.
    ///
    /// On: `1♠ - 2♥` promises five (a 2/1 into a major is a real five-card
    /// suit) and `1♠ - 2♣` allows three (the cheapest 2/1 is the catch-all);
    /// every other 2/1 keeps its 4+ floor.
    pub two_over_one_natural_lengths: bool,
    /// Force game on a flat twelve with five hearts on `1♠ - 2♥`
    ///
    /// **Default off**; measured via `ab-point-count --fix
    /// two-over-one-heart-light`.
    ///
    /// On: the no-fit leg of `1♠ - 2♥` becomes `len(♥,5..) & hcp(12..)` (from
    /// the default `points(13..)` at `min_len` four), banking its **ensured
    /// five-card heart suit** — admitting the flat 5=3=3=2 twelve-counts the
    /// `points` scale leaves at a forcing 1NT (they carry no `upgrade`).  The
    /// bet: unlike the minor 2/1s' thin 3NT, a five-card major finds a `4♥`
    /// landing whenever opener holds three — the strain-location fix, not the
    /// upgrade.  The fit leg (exactly-three-card spade support on
    /// `support_points(13..)`) is unchanged.  This overrides the `Points*`
    /// default directly.
    ///
    /// **Refuted 2026-07-25** (default stays off): the admitted flat twelves do
    /// not settle in the intended `4♥` on the 5-3 fit — the floor's slam
    /// machinery overshoots to `6♥`/`7♥` because the 2/1 response reads
    /// `0..=37` (the deferred fit-split `Or` erasure; see
    /// `docs/ai-bidder/sampled-projection.md`), so opener cannot see responder
    /// is a minimum.  A/B `ab-point-count --fix`: plain −0.0007/−0.0005, PD
    /// −0.0010/−0.0009 IMPs/board NV/vul.  A **reading-cap** re-measure
    /// candidate — capping the 2/1 reading (a ceiling, not just
    /// `InstinctProfile::two_over_one_slam_strength`'s floor) is the prerequisite.
    pub two_over_one_heart_light: bool,
    /// Bid `2♥` over `1♠` whenever hearts are the longest new suit
    ///
    /// **Default off** (book byte-identical); measured wash 2026-10-05, opt-in.
    /// `bba-gen --ns-two-over-one-hearts-first`
    /// (`scripts/ab-two-over-one-hearts-first.sh`).
    ///
    /// Off: the 2/1s race on weight, clubs before diamonds before hearts, so
    /// `1♠ - 2♣` is bid on 2=5=2=4 and `1♠ - 2♦` on 1=6=4=2.  On: a minor 2/1
    /// over `1♠` yields to `2♥` when hearts are the longest of the three, a
    /// four-card tie going up the line and a five-card tie to hearts — BBA's
    /// order.  The minors keep clubs first between themselves: BBA's full
    /// longest-first order also bids `2♦` on 5-5 and longer diamonds, and that
    /// half lost (2026-10-05, seed 1791188672: −393 plain IMPs on 210 boards
    /// over both vulnerabilities, against +229 on 244 for the heart half).  The
    /// hands that respond with a 2/1 at all are the same; only the suit moves.
    pub two_over_one_hearts_first: bool,
    /// Raise `1M` to `2M` on **three trumps and at most 9 HCP** even when
    /// shape lifts the hand past the single raise's 9 support points
    ///
    /// **Default off**, measurement queued 2026-11-26
    /// (`scripts/ab-single-raise-gap.sh`).  The single raise is 6–9 support
    /// points and the three-card limit raise through the forcing `1NT` is
    /// 10–12 *HCP*, so three trumps on 9 HCP with a doubleton (10+ support
    /// points) fits neither: off, it bids `1NT` and then only takes a
    /// preference.  BBA raises.  Anchor `4592d0a3`: our `1NT` where BBA bids
    /// `2♠` over `1♠` is 325 rows per 409,600 boards, −462 plain / −532 PD,
    /// of which the 9-HCP hands are 147 rows, −298; the heart sibling reads
    /// +46 on 146.  On, the `2M` reading widens to those hands and responder
    /// accepts opener's game tries on 8+ support points, not 8–9.  `bba-gen --ns-single-raise-gap`,
    /// `PROBE_SINGLE_RAISE_GAP=1` in `probe-decision`.
    pub single_raise_gap: bool,
    /// The HCP floor of a **strong jump shift** `1♥ - 2♠` by an unpassed
    /// hand
    ///
    /// **Default `Some(15)` since 2026-11-29**: non-inferior vs BBA in all
    /// four cells on both scorers, plain +361 / +505 / +360 / +403 IMPs per
    /// 1,638,400 boards (none / ns / ew / both), and 15 beat 16 in every
    /// cell (`scripts/ab-strong-jump-shift.sh`); shipped on that and on
    /// being the natural agreement (BWS 2017, BBA).
    /// `None`: `2♠` is the weak jump shift, six spades and 2–5 points.  `Some(floor)`: five
    /// or more spades, at most two hearts and `floor`+ HCP, game-forcing,
    /// with opener's rebid and responder's placement authored
    /// (`responses/strong_jump_shift.rs`); a passed hand keeps the weak one
    /// and the unpassed weak hand goes back to pass or `1♠`.  BBA plays it
    /// from 15.  Anchor `4592d0a3`: our `1♠` where BBA bids `2♠` is 303 rows
    /// per 409,600 boards, −442 plain / −456 PD, the 15-counts a wash (118
    /// rows, −19) and 16–17 the loss (130 rows, −354).  The `.bbsa` card
    /// still declares weak two-level jump shifts: EPBot has one row for all
    /// of them and the minor openings' stay weak.  `bba-gen
    /// --ns-heart-spade-strong-jump-shift off|N`,
    /// `PROBE_HEART_SPADE_STRONG_JUMP_SHIFT=off|N` in `probe-decision`.
    pub heart_spade_strong_jump_shift: Option<u8>,
    /// Over `1♥`, a game force with four spades and a longer minor bids the
    /// minor first
    ///
    /// **Default on**, shipped 2026-10-05: two seeds (1791196825, 1791197349;
    /// 409,600 boards/vul pooled, 213 / 218 fired), plain +0.00025 / +0.00046,
    /// PD +0.00022 / +0.00042 IMPs/board (none / both), all eight cells
    /// positive but inside their CIs — a wash/wash that ships on naturalness
    /// (longer suit first on a game force is standard 2/1).  Off-switch
    /// `bba-gen --no-ns-two-over-one-minor-before-spades`
    /// (`scripts/ab-two-over-one-minor-before-spades.sh`).
    ///
    /// Off: `1♠` (weight 1.7) outbids every 2/1, so 4=1=3=5 with 15 HCP
    /// responds `1♠` and the game force waits for the next round.  On: `1♠`
    /// yields on exactly four spades, `points(13..)`, and five or more clubs
    /// (or five or more diamonds with at most three clubs, so the 2/1 weight
    /// race lands on the long minor), and responder's rebid after `1♥ - 2m -
    /// 2♦/2♥` bids a natural `2♠` (`2NT` already denies four spades) — BBA's
    /// order (anchor `46d0dc14`: 419 rows, −535 plain / −474 PD per
    /// 409,600 boards).
    pub two_over_one_minor_before_spades: bool,
    // --- responses/longer_major.rs
    /// Complete the natural minor tree up the line
    ///
    /// **Default on**, shipped **jointly with
    /// [`xyz`][field@crate::bidding::inference::ReadingProfile::xyz]**
    /// (`ab-minor-continuations`, 300k boards: plain +0.0382/+0.0559
    /// IMPs/board NV/vul, PD +0.0289/+0.0407).  Alone it is a measured **loss**
    /// (plain −0.91/−1.28 per divergent) — the `1♦` response reroutes hands
    /// into auctions only the XYZ round continues; don't enable it with XYZ
    /// off.  Off-switch `--no-ns-up-the-line` in `bba-gen`.
    ///
    /// On: responder bids `1♦` over `1♣` on four-plus diamonds without a
    /// four-card major (off, those hands squeeze into the notrump ladder or
    /// fall to the floor), opener rebids `1♠` over `1m - 1♥` on four spades
    /// (off, the 4-4 spade fit is lost to a 1NT rebid), and opener rebids a
    /// natural `2♣` after `1♣ - 1♦` on six-plus clubs (off, a misdescribed 1NT
    /// catch-all).
    pub up_the_line: bool,
    // --- responses/choice_of_games.rs
    /// Author `1M - 3NT` as a choice of games
    ///
    /// **Default on** — shipped default-on 2026-07-15 (isolated: plain
    /// +0.0006/+0.0011 NV/vul, PD +0.0005/+0.0010, all CIs clear; perfectly
    /// additive atop the 2/1 fit-split, full-package numbers on that knob).
    /// Off-switch `--no-ns-major-choice-of-games` in `bba-gen`.
    ///
    /// On: `3NT` over `1♥`/`1♠` shows 3-4 card support, exactly (4333) and
    /// 12-15 HCP (over `1♥` it also denies four spades — that hand bids `1♠`
    /// first).  Opener passes with a balanced hand and corrects to `4M` with
    /// shape; the alerted reading pins responder's three-card support so later
    /// floor decisions know the fit.  Off: the flat hand routes through its
    /// lone four-card suit as a 2/1 (or Jacoby 2NT / limit raise with four
    /// trumps).
    pub major_choice_of_games: bool,
    /// Opener's keycard ask over the choice-of-games `1M - 3NT`
    ///
    /// `None`: opener only chooses the game, `4M` unbalanced or a pass.
    /// `Some(n)`: on `n`+ support points opener bids `4NT`, RKCB in the
    /// major, before that choice.  Responder is 12–15 HCP with three or four
    /// trumps and no ruffing value.  The anchor `a0977ce9` prices the missing
    /// ask at −216 plain IMPs on 38 rows (round-2 lead 6: BBA cue-bids to
    /// `6♠`).  **`Some(18)` by default since 2026-11-24**: won 4/4 vs BBA on
    /// plain, PD and both SD scorers, +4.4 to +5.5 plain IMPs per fired board
    /// on 340–370 boards per 1.6M (`scripts/ab-choice-of-games-keycard.sh`).
    pub choice_of_games_keycard: Option<u8>,
    // --- raises/game_try.rs
    /// Author the long-suit and general game tries after `1M - 2M`
    ///
    /// **Default on** (+0.042/+0.065 IMPs/board NV/vul, silenced-opponent A/B,
    /// 200k boards/vul, plain-DD + perfect-defense both winning).
    /// `--no-ns-major-game-tries` in `bba-gen` for the off arm.
    ///
    /// Responder's single raise promises three-plus trumps and 6–9 points, so
    /// opener needs real extras to move: a long-suit try, the general re-raise,
    /// or a keycard-asking maximum.
    pub major_game_tries: bool,
    /// Opener's slam try over `1M - 2M` goes through a long-suit game try
    ///
    /// **Default on (shipped 2026-10-02)**; `--no-ns-major-raise-slam-try` in
    /// `bba-gen` for the off arm.  Needs
    /// [`major_game_tries`][Self::major_game_tries].  Off, opener asks `4NT`
    /// on 22+ support points whatever the shape.  On, a 22+ opener with a
    /// four-card side suit makes the long-suit try there instead — the same
    /// call a 16–18 hand makes — and bids on over the answer: game over a
    /// decline (the existing 18+ rule), the floor's slam judgement over an
    /// accept.  A one-suited 22+ hand still asks.  The reading mirror pins it
    /// off.
    ///
    /// Found by `examples/probe-seam-lookahead --trace 4NT` (600,000
    /// self-play deals, 378 such hands): through `4NT` they play `5M` going
    /// down about one time in five or `6M` making 58%.
    ///
    /// Vs BBA (`scripts/ab-major-raise-slam-try.sh`, three seeds, 614,400
    /// boards/vul pooled), IMPs/board none / both: plain +0.00038 ±0.00040 /
    /// +0.00044 ±0.00049, PD +0.00044 ±0.00041 / +0.00052 ±0.00050, all twelve
    /// per-seed cells positive, about 60 / 66 fired per 204,800.  The whole
    /// gain is the declined try (+2.7 plain / +3.0 PD per board); after an
    /// accept the try and the ask come out even.
    pub major_raise_slam_try: bool,
    // --- raises/limit_raise.rs
    /// Author opener's acceptance ladder after `1M - 3M`
    ///
    /// **Default on** (+0.002/+0.002 IMPs/board NV/vul — the whole win being
    /// the keycard ask at +4.4/+5.2 IMPs/divergent).
    /// `--no-ns-limit-raise-acceptance` in `bba-gen` for the off arm.
    ///
    /// Opener accepts, asks for keycards, or declines.
    pub limit_raise_acceptance: bool,
    // --- raises/preemptive_minor.rs
    /// Opener's rebid over the preemptive minor raise `1m - 3m`: pass at or
    /// below this HCP ceiling, `3NT` on a balanced 17+, or `None` for the floor
    ///
    /// **Default `Some(16)` (shipped 2026-10-03).**  Off, the instinct floor's
    /// raise rung bids `4m` on any 13+ hand.  Anchor `46d0dc14` vs BBA, per
    /// 409,600 boards: `1♣ - 3♣ - 4♣` where BBA passes or bids `3NT` 155 rows
    /// (−658 plain / −886 PD), `1♦ - 3♦ - 4♦` 136 rows (−278 plain / −454
    /// PD).  BBA passes on 11–16, bids `3NT` on 17–21 balanced and `4m` on
    /// 16–20.  Unbalanced hands above the ceiling still fall to the floor.
    /// Vs BBA, two seeds pooled, IMPs/board none / both: plain +0.0016 /
    /// +0.0020, PD +0.0022 / +0.0030; the 15 ceiling won 8/8 cells too and 16
    /// edged it in each.  `bba-gen --ns-preemptive-minor-raise-pass off` for
    /// the control arm.
    pub preemptive_minor_raise_pass: Option<u8>,
    // --- raises/drury.rs
    /// **Reverse Drury**: a passed hand's `2♣!` over a third- or fourth-seat
    /// `1M` is the limit raise (three-plus trumps, 10+ support points)
    ///
    /// **Default on (shipped 2026-10-01)**; `--no-ns-drury` in `bba-gen`
    /// for the off arm.  Opener answers `2M` on a minimum (≤12 support
    /// points), `2♦!` on a full opening (13–15), `4M` on 16–18 and `4NT`
    /// RKCB on 19+; responder then signs off in `2M` or bids game, and
    /// re-raises a minimum to `3M` on 12+.  Their double of the `2♣!` or of
    /// the relay is systems on; their overcall gets a small natural ladder.
    /// With the knob on the `1M - 2♣` game-force tree keys only under an
    /// unpassed responder, so a passed hand's `2♣` is never a 2/1.
    ///
    /// Vs BBA (`scripts/ab-drury.sh`, 204,800 boards/arm/vul per seed): the
    /// finished build (seed 1790801205) plain +0.0013 ±0.0012 / +0.0024
    /// ±0.0017, PD +0.0010 ±0.0013 / +0.0020 ±0.0019 IMPs/board (none /
    /// both); pooled over four clean seeds (819,200 boards/vul) plain
    /// +0.0010 ±0.0006 / +0.0019 ±0.0009, PD +0.0007 ±0.0007 / +0.0017
    /// ±0.0010 — all sixteen cells non-negative.
    ///
    /// We play the *reverse* form (the de facto standard, and what BEN's card
    /// declares); BBA's own side plays the original (`Drury`, id 55) by
    /// default, and reads ours through the `Reverse drury` card row (id 126)
    /// exactly as authored: `2♣` 9–11 with 3+, `2♦!` 12–14, `2M` 11–12.
    pub drury: bool,
    /// Opener's **splinters** over Reverse Drury: after `- - 1M - 2♣! -`, a
    /// jump in a new suit (`3♦`, the other major at the three level, `4♣`)
    /// shows a singleton or void there and 16–20 support points (21+ keeps `4NT`)
    ///
    /// **Default on (shipped 2026-10-01)**; `--no-ns-drury-splinters` in
    /// `bba-gen` for the off arm.  Needs [`drury`][Self::drury].  Outranks the `4M` / `4NT` rungs on a short
    /// hand.  Responder bids `4M`, or the next step (not the trump suit) with
    /// no king, queen or jack in the short suit and 10+ HCP; over that opener asks `4NT`
    /// on 19+.  Their double of the splinter or the step is systems on.
    ///
    /// Vs BBA (`scripts/ab-drury-splinters.sh`, 204,800 boards/arm/vul per
    /// seed), pooled over two seeds (409,600 boards/vul): plain +0.0004
    /// ±0.0004 / +0.0006 ±0.0006, PD +0.0005 ±0.0004 / +0.0007 ±0.0006
    /// IMPs/board (none / both), all eight per-seed cells non-negative.
    pub drury_splinters: bool,
    /// Opener's **keycard floor** over Reverse Drury: after `- - 1M - 2♣! -`,
    /// `4NT` RKCB needs this many support points (default `20`; `19` is the
    /// earlier ladder); below it opener bids `4M` on 16+
    ///
    /// **Shipped at `20` 2026-11-23** (`--ns-drury-keycard 19` in `bba-gen`
    /// is the control).  A short hand on 16–20 splinters first, so the floor
    /// moves only a hand without a singleton or void.  The `.pdd` census
    /// (`examples/probe-drury-slam.rs`, ~100M deals) prices the ask against
    /// `4M` opposite a 9–11 passed hand: on exactly 19 it loses for every
    /// opener shape (−1.9 IMPs/case balanced, −0.5 semi-balanced, not vul),
    /// on 20 it wins (+1.3 / +2.7).  A/B vs BBA
    /// (`scripts/ab-drury-keycard.sh`, 1,638,400 boards per cell, 148–187
    /// fired): plain DD +252 / +431 / +242 / +457 IMPs (none / ns / ew /
    /// both), PD +289 / +503 / +277 / +529, a win in every cell; single-dummy
    /// −116 / −117 / −81 / −105, non-inferior.  Our reading of *their*
    /// `1M - 2♣ - 4NT` stays 19+ (`mirror_agreements`), as measured.
    pub drury_keycard: u8,
    // --- strong_two.rs
    /// BBA's looser positive to the strong `2♣`: any five-card suit, or a
    /// balanced hand, on 7+ HCP
    ///
    /// **Default on (shipped 2026-10-01)** together with
    /// [`strong_two_positive`][RebidKnobs::strong_two_positive];
    /// `--no-ns-strong-two-loose-positive` in `bba-gen` for the off arm.
    /// Off, a suit positive needs two of the top three honors and 8+ points,
    /// the `2NT` positive 8+ HCP, and everything else waits with `2♦`.  The
    /// 2026-09-30 anchor prices our `2♦` against BBA's positive at 769 rows,
    /// −2.0k plain / −2.2k PD per 409,600 boards — the one-honor five-card
    /// suits on 8–9 HCP alone are 221 rows at −4.5 per row
    /// (docs/next-steps.md item 2, the strong `2♣` lane).
    ///
    /// Vs BBA (`scripts/ab-strong-two-loose-positive.sh`, three seeds,
    /// 614,400 boards/vul pooled, IMPs/board none / both): alone, plain
    /// +0.0008 ±0.0009 / +0.0011 ±0.0012 and PD +0.0007 ±0.0010 / +0.0011
    /// ±0.0012 (one seed of three negative); with `strong_two_positive`,
    /// plain +0.0017 ±0.0009 / +0.0022 ±0.0012 and PD +0.0016 ±0.0010 /
    /// +0.0021 ±0.0012, all twelve per-seed cells positive.  The reading
    /// mirror pins it off, like `strong_two_waiting`.
    pub strong_two_loose_positive: bool,
}

impl Default for ResponseKnobs {
    fn default() -> Self {
        Self {
            two_over_one_fit: true,
            two_over_one_gate: TwoOverOneGate::Points13,
            two_over_one_natural_lengths: false,
            two_over_one_heart_light: false,
            two_over_one_hearts_first: false,
            single_raise_gap: false,
            heart_spade_strong_jump_shift: Some(15),
            two_over_one_minor_before_spades: true,
            up_the_line: true,
            major_choice_of_games: true,
            choice_of_games_keycard: Some(18),
            major_game_tries: true,
            major_raise_slam_try: true,
            limit_raise_acceptance: true,
            preemptive_minor_raise_pass: Some(16),
            drury: true,
            drury_splinters: true,
            drury_keycard: 20,
            strong_two_loose_positive: true,
        }
    }
}

/// The rebid book's build-time knobs
///
/// Each field is one build-time setting; *derived* readings stay functions of
/// the module that owns them rather than becoming fields.  Three of the area's
/// twelve settings are read at classify time as well — `opener_extras_ladder`,
/// `opener_major_jump_rebid` and `xyz` — and so live only in `DecisionProfile`,
/// deliberately absent here.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RebidKnobs {
    // --- rebids.rs
    /// Rebid `1NT` rather than a natural `2m` on a balanced 12-14
    ///
    /// **Default on** (shipped: +0.0093 plain / +0.0101 PD IMPs/board vs BBA,
    /// both vuls).  After `1m - 1M`, a 5332 balanced minimum with the five-card
    /// minor otherwise rebids a natural `2m` (weight 0.9) that outranks the
    /// balanced `1NT` (0.5), misdescribing the hand and losing the `1NT`-based
    /// game placement BBA finds (the largest lever in the
    /// Constructive/book/round-2 anchor bucket).
    ///
    /// Natural and folded into base per `docs/bidding-options.md`; retained
    /// only as a measurement off-switch, not a user-facing toggle (dropped from
    /// the `web` settings registry).
    pub balanced_1nt_rebid: bool,
    /// Rebid `1NT` on a minimum with five of the minor and four hearts over
    /// `1m - 1♠`
    ///
    /// **Default on**, shipped 2026-10-05 on naturalness (jdh8's call: BBA's
    /// treatment) from a measured wash with a positive lean.
    /// Two seeds (1791213731, 1791214349; 204,800 boards/arm/vul), plain
    /// +0.0005 / +0.0004 and +0.0008 / +0.0006, PD +0.0001 / +0.0001 and
    /// +0.0005 / +0.0002 IMPs/board (none / both), all eight cells positive
    /// inside their CIs.  Off-switch `bba-gen --no-ns-unbalanced-1nt-rebid`
    /// (`scripts/ab-unbalanced-1nt-rebid.sh`).
    /// Off, `1♦ - 1♠ - 2♦` and `1♣ - 1♠ - 2♣` promise only five, so the
    /// 4=5 red or 4=5 clubs minimum rebids its minor and responder's floor
    /// never shows four hearts over it (a weak 5♠4♥ passes, a game force bids
    /// `3NT`).  On, a minimum (`fifths(..15.0)`) with exactly five of the minor and
    /// four hearts rebids `1NT` (weight 0.93, above the minor rebid and the
    /// new lower suit), whatever its spade length — BBA's book, where `2♦`
    /// promises six and `1NT` is 11–16 on 0–3 spades.  The shipping anchor at
    /// `46d0dc14` prices our `2♦` against BBA's `1NT` at 760 rows, −817 plain
    /// / −1,097 PD, and `2♣` against `1NT` at 995 rows, −453 / −540, per
    /// 409,600 boards; the lost 4-4 heart fit is −504 / −294 plain of it.
    /// Also on: after XYZ's `1m - 1♠ - 1NT - 2♦ - 2NT` responder shows four
    /// hearts with `3♥` on at most five spades (the floor bids `3NT` there),
    /// opponents silent throughout.
    pub unbalanced_1nt_rebid: bool,
    /// Rebid a new lower suit after `1♦ - 1M`
    ///
    /// **Default off — measured wash.**  On, opener's `1♦ - 1M - 2♣` shows
    /// four-plus clubs with at most five diamonds (non-forcing, the standard
    /// 2/1 minimum new-suit rebid), ahead of the `2♦` rebid, and responder's
    /// weak hand with diamonds at least as long as clubs gives `2♦`
    /// preference (every other responder hand falls through to the floor).
    /// Off, the book has no `2♣` here, so a 5♦-4♣ minimum rebids `2♦` (read
    /// as six) where BEN and BBA both bid `2♣` — the largest shared cell of
    /// the BEN Tier-S Constructive/book/round-2 trace (2026-09-27).  Natural,
    /// so unalerted; the generic new-suit reading (four-plus) already matches.
    ///
    /// The bare rebid lost vs BBA (plain −0.0025 / PD −0.0036 IMPs/board at
    /// vul none): the floor passed `2♣` on diamond preference.  With the
    /// preference authored it is a wash on every scorer (409,600 boards/vul,
    /// seed 1790504533): plain +0.0002 ±0.0008 / +0.0007 ±0.0011 none/both,
    /// PD +0.0001 / +0.0007, SD-PD −0.0003 / +0.0000.  The anchor's gain was
    /// the misread `2♦` (six) buying free diamond slams on DD.
    pub one_diamond_two_clubs: bool,
    /// Pass a passed hand's `1M` response on a balanced minimum with exactly
    /// three-card support: the HCP ceiling, or `None` for the forcing table
    ///
    /// **Default `Some(14)` (shipped 2026-09-30).**  A passed hand's new suit
    /// is not forcing.  After `- - 1x - 1M -` (third or fourth seat, so
    /// partner has passed) the forcing table rebids `1NT` and responder drives
    /// on; BBA passes — three-card support on 1,040 of its 1,042 divergent
    /// passes, 12–13 HCP on most and about a third of its 14s (anchor
    /// `494f0c4b`, −1,766 plain / −2,683 PD per 409.6k).  Four spades over
    /// `1♥` still bid `1♠` up the line, four-card support still raises, and
    /// an unbalanced hand keeps its natural rebid.  The pass is natural and
    /// reads through its own gate (the pass reading).
    ///
    /// Won all four cells vs BBA (`scripts/ab-passed-hand-pass.sh`, seed
    /// 1790771281, 204,800 boards/arm/vul): plain +0.0031 / +0.0041, PD
    /// +0.0043 / +0.0067 IMPs/board (none / both).  `Some(13)`, BBA's own
    /// band, won less (plain +0.0023 / +0.0037, PD +0.0031 / +0.0056); 14 is
    /// every balanced hand under the `1NT` opening.  `bba-gen
    /// --ns-passed-hand-major-pass off` restores the forcing table.
    pub passed_hand_major_pass: Option<u8>,
    // --- rebids/odwrotka.rs
    /// **Odwrotka**: `1♣ - 1M - 2♦!` is an artificial reverse — game-forcing,
    /// or invitational with exactly three-card support — answered by
    /// reverse-445566 steps
    ///
    /// **Default off.**  The Watermelon Dutch Doubleton plugin's second gadget
    /// (<https://jdh8.github.io/watermelon-dutch/1C/1M.html>), independent of
    /// the wide `1♣`.  On, opener's `2♦` over a one-level major response is
    /// `points(19..)`, or `16–18` with exactly three trumps (the natural
    /// reverse into diamonds leaves the extras ladder; the `3♦` jump shift
    /// stays).  The three-trump band sits one point above the four-trump
    /// `3M` (15–16 in both majors) on purpose: one trump is one point
    /// (`docs/major-game-threshold.md`), and where the invite ends is the
    /// floor's call in the continuation, not this rule's.  Responder answers
    /// in steps that pin the major's length and
    /// the strength: `2OM!` game-forcing four, `2M!` minimum four, `2NT!`
    /// game-forcing five, `3♣!` minimum five, `3♦!` game-forcing six-plus, `3M`
    /// minimum six-plus — the strong step below the weak at each length, so the
    /// weak hand never declares notrump.  Opener's continuation after a step is
    /// the floor's.  **Measured 2026-09-25, stays off**: a wash in every cell
    /// (plain +0.0000/+0.0008, PD −0.0000/+0.0006 IMPs/board none/both,
    /// single-dummy alike, all CIs through zero; 204,800 bd/vul, seed
    /// 1790317338).  That A/B ran `NO_GATE`: with the knob on
    /// we also read *their* natural `1♣ - 1M - 2♦` as Odwrotka (46 foreign
    /// divergent boards, −100/−96 plain/PD IMPs at vul none).  Fixed since —
    /// the mirror book resets every Watermelon overlay.
    pub odwrotka: bool,
    // --- rebids/major_tails.rs
    /// Author the full continuations after `1♥ - 1♠`
    ///
    /// **Default on** (measured +0.016/+0.023 IMPs/board NV/vul plain DD;
    /// `--no-ns-major-rebid-tails` in `bba-gen` for the off arm).  Below each
    /// of opener's four rebids (`2♠`, `3♠`, `2♥`, `2♣`/`2♦`) both sides are
    /// authored to game, and — for the two spade-raise auctions — to slam via
    /// RKCB.  Two sub-agreements ride it:
    /// [`fourth_suit_forcing`][Self::fourth_suit_forcing] and
    /// [`nt_invite_hcp`][Self::nt_invite_hcp].
    pub major_rebid_tails: bool,
    /// Author fourth-suit forcing in the `1♥ - 1♠` tail
    ///
    /// **Default on** (measured +0.002 IMPs/board on top of the tails, both
    /// scorers, both vulnerabilities; `--no-ns-fourth-suit-forcing` in
    /// `bba-gen` for the off arm).  At `1♥ - 1♠ - 2♣`, responder's `2♦` becomes
    /// an artificial game force (the fourth suit) instead of natural diamonds.
    ///
    /// This continuation *rides* the major-rebid-tails adjunct — with
    /// [`major_rebid_tails`][Self::major_rebid_tails] off, enabling this knob
    /// registers nothing.
    pub fourth_suit_forcing: bool,
    /// Gauge responder's notrump invitation in raw HCP
    ///
    /// **Default on** (fix-vs-shipped, 1M boards/vul, 24.pdd 18.3M–20.3M:
    /// plain DD +0.0018 ± 0.0003 NV / +0.0022 ± 0.0005 vul, PD
    /// +0.0028/+0.0032); `false` restores the shipped `points` gauge.
    ///
    /// The 2NT rung after opener shows two suits (`1♥ - 1♠ - 2m`) is the
    /// table's one no-fit call — the hand denied a heart preference and a minor
    /// raise, so its long-suit `points` credit prices ruffs that a notrump
    /// part-score never takes (the quantitative-6NT reasoning one level down).
    /// Rule-of-N+8 reads a shaped 9-count 10+, invites, and loses both mirror
    /// directions (the point-count remnant's 2NT-invite seam).  The
    /// fit-showing rungs (`3♥`/`3m` invites) keep `points`, mirroring the 2/1
    /// hcp/support-points split.
    pub nt_invite_hcp: bool,
    // --- rebids/meckstroth.rs
    /// Author the complete Meckstroth adjunct
    ///
    /// **Default off** since 2026-09-27: the natural
    /// [`forcing_nt_jump_shifts`][Self::forcing_nt_jump_shifts] beat it on every
    /// bracket.  On, it wins the 18+ seam over them.  After `1M - 1NT` (the forcing notrump), opener's `2NT`
    /// is an artificial 18+ game force of *any* shape (responder relays `3♣`,
    /// opener shape-describes toward game or slam) instead of the natural 18–19
    /// balanced rebid; the invitational `3m` jumps (5+ minor, 15–17) ride
    /// [`meckstroth_minor_jumps`][Self::meckstroth_minor_jumps], off by
    /// default.  The `ab-meckstroth-2nt` A/B builds a baseline arm with it off.
    ///
    /// The artificial `2NT` measured a plain-DD win (`ab-meckstroth-2nt`,
    /// 200k×2 seeds: plain +0.0075/+0.013, PD +0.006/+0.011, sd-lead
    /// +0.010/+0.017 NV/vul, all CI-clean).
    pub meckstroth_adjunct: bool,
    /// Author the adjunct's invitational `3m` jumps
    ///
    /// **Default off** since 2026-09-26; ignored when
    /// [`meckstroth_adjunct`][Self::meckstroth_adjunct] is off — the jumps live
    /// inside the adjunct.  The isolated `3m` leg lost on every bracket on two
    /// seeds (SD-PD −0.0025/−0.0021 and −0.0029/−0.0021 NV/vul, all CI-clear);
    /// kept opt-in as a single-dummy re-measure candidate.
    pub meckstroth_minor_jumps: bool,
    // --- rebids/two_suiter.rs
    /// Author opener's two-suiter rebids over the forcing `1NT`
    ///
    /// **Default on**, sd-vindicated (`ab-forcing-nt-two-suiter`, 1M×2 seeds×2
    /// vuls): plain wash-NV/+0.0012-vul, PD −0.0017/−0.0010 (over-punished),
    /// sd-lead **+0.0012/+0.0028** NV/vul — all four sd cells CI-clean
    /// positive.  The A/B builds a baseline arm with it off.
    /// The fresh vs-BBA re-measure (2026-10-14, #7) **loses** on every DD
    /// cell (plain −0.0003 ±0.0003, PD −0.0009 ±0.0003 both-vul); the trace
    /// blames responder's `4♠` over a 5-2 heart fit
    /// (`archive/research-method-review-closed.md`).
    /// With the reverse floored at 15 HCP and five hearts (2026-10-15) it is
    /// non-inferior vs off on both scorers (plain +0.0000 ±0.0002 / +0.0002
    /// ±0.0002, PD −0.0002 ±0.0002 / −0.0001 ±0.0003) and wins SD-PD
    /// both-vul (+0.0003 ±0.0003).
    ///
    /// Over the forcing 1NT, opener with 15–17 and a second major suit has no
    /// invitational rebid — a 5-4 or 5-5 hand underbids as a minimum natural
    /// call.  This adds `1♥ - 1NT - 2♠` (reverse: 5+ hearts, 4+ spades) and
    /// `1♠ - 1NT - 3♥` (jump: 5-5 majors), both 15–17, with responder's
    /// continuations — the seam between the minimum natural rebids and the 18+
    /// game force ([`meckstroth_adjunct`][Self::meckstroth_adjunct]).
    pub forcing_nt_two_suiter: bool,
    /// Show four hearts before the sixth spade after `1♠ - 1NT`
    ///
    /// **Default on** (shipped 2026-11-06).  Off, opener's six-card `2♠` (weight 1.0)
    /// outranks the new-suit `2♥` (0.9), so a minimum 6♠4♥ or 6♠5♥ rebids
    /// spades and responder's four hearts are never found.  On, a hand with
    /// six-plus spades and four-plus hearts that would rebid `2♠` bids `2♥`
    /// instead (weight 1.01); the invitational `3♠` jump and the `3♥` rungs
    /// keep their hands.  BBA's book: at the `07864122` anchor BBA rebid
    /// `2♥` on every ≤14-HCP 6♠4♥ (298/298) and 6♠5♥ (83/83); the shipping
    /// rows price our `2♠` against its `2♥` at 200 boards, −377 plain /
    /// −257 PD (jdh8 picked BBA's style, 2026-11-06).  Natural, so
    /// unalerted; responder's tables over `2♥` already exist, and opener's
    /// third call is authored: over `2♥ - 2NT` six spades bid `4♠` on 14+
    /// points or `3♠`, over `2♥ - 2♠` they pass on ≤14 HCP.  Without those
    /// two rows the rebid lost about 0.4 IMPs/fired.  Vs BBA (819,200 boards
    /// per cell, `SEED_BASE` 1793929388758490793) plain DD +0.0002 / +0.0003
    /// / +0.0002 / +0.0003 IMPs/board none/ns/ew/both, each a win; PD
    /// +0.0002 to +0.0003 (a win at ew, non-inferior elsewhere).  Off-switch
    /// `bba-gen --no-ns-forcing-nt-six-four-hearts`
    /// (`scripts/ab-forcing-nt-six-four.sh`).
    pub forcing_nt_six_four_hearts: bool,
    /// The **semiforcing** `1NT`: opener passes `1M - 1NT` on a balanced
    /// minimum
    ///
    /// **Default on since 2026-11-27**: arm `sf` of `scripts/ab-bws.sh` vs
    /// BBA (819,200 boards a cell, 0.13–0.15% fired) won 4/4, plain +202 /
    /// +326 / +204 / +286 IMPs none/ns/ew/both, PD +418 / +658 / +431 /
    /// +600.  The mirror and the declared EPBot book keep the opponents'
    /// `1M - 1NT - Pass` on the forcing reading.  Off, the notrump is forcing: a 5-3-3-2 bids its three-card
    /// minor ([`forcing_nt_three_card_minor`][crate::bidding::inference::ReadingProfile::forcing_nt_three_card_minor])
    /// and a 4=5=2=2 rebids `2♥`.  On, opener passes with at most 12 HCP and
    /// either shape, which is Bridge World Standard 2017's agreement
    /// (IV.G: "opener may pass with 5-3-3-2 or 4=5=2=2 and a hand deemed no
    /// stronger than 12 high-card points"); every other hand rebids as
    /// before, so `1NT` stays 6-12 and its three-card limit raise can be
    /// passed in `1NT`.  The `.bbsa` card moves from `Forcing 1NT` to
    /// `Semi forcing 1NT` with it.  Off-switch `bba-gen --no-ns-semiforcing-notrump`;
    /// part of [`Agreements::bws`] (`docs/bws-2017.md`).
    pub semiforcing_notrump: bool,
    /// Let responder's `4♥` over the `1♥ - 1NT - 2♠` reverse take a doubleton
    ///
    /// **Default off** (measuring).  Off, `4♥` needs three hearts, so a hand
    /// with three spades and two hearts bids `4♠` into a 4-3 fit when the
    /// 5-2 heart fit is on offer; the #7 trace of
    /// [`forcing_nt_two_suiter`][Self::forcing_nt_two_suiter] finds −733 plain
    /// IMPs there, more than its −641 total
    /// (`archive/research-method-review-closed.md`).
    /// On, `4♥` takes 2+ hearts and keeps its weight above `4♠`.  Opt-in
    /// `--ns-forcing-nt-reverse-heart-game` in `bba-gen`.
    ///
    /// **Measured a loss** (2026-10-14, repair − shipped vs BBA, 1,228,800
    /// boards per cell): DD non-inferior but negative in every cell (plain
    /// −0.0001 ±0.0002 both-vul), plain SD and SD-PD both-vul CI-clear
    /// negative (−0.0003 ±0.0003 SD-PD); −0.35 to −0.99 IMPs per fired
    /// board.  The trace's `4♠` bucket was priced against the auctions
    /// without the reverse, not against `4♥`.  Stays opt-in.
    pub forcing_nt_reverse_heart_game: bool,
    /// Cap opener's `1♥ - 1NT - 2♠` reverse at five hearts
    ///
    /// **Default on** since 2026-10-15.  Off, a 6-4 with 15 points reverses
    /// (16+ takes the `3♥` jump rebid), and responder's answers land it in
    /// the 4-3 spade game or `3NT` instead of hearts: −451 plain IMPs on 150
    /// boards in the #7 trace of
    /// [`forcing_nt_two_suiter`][Self::forcing_nt_two_suiter]
    /// (`archive/research-method-review-closed.md`).  On, the reverse
    /// takes exactly five hearts and the 6-4 rebids `2♥`.  Alone it wins vs the old reverse
    /// (plain +0.0002 / +0.0003, PD +0.0004 / +0.0005 none/both) but still
    /// loses PD to no reverse; with
    /// [`forcing_nt_reverse_hcp_floor`][Self::forcing_nt_reverse_hcp_floor]
    /// it adds +8 / +22 plain IMPs on 9 boards per 1,228,800.  Off-switch
    /// `--no-ns-forcing-nt-reverse-five-hearts` in `bba-gen`.
    pub forcing_nt_reverse_five_hearts: bool,
    /// Floor opener's `1♥ - 1NT - 2♠` reverse at 15 HCP
    ///
    /// **Default on** since 2026-10-15.  Off, the reverse's `points(15..=17)`
    /// counts length, so a 13–14 HCP 5-4 reverses and pushes a minimum
    /// responder to the three level: −539 plain IMPs on 330 boards in the #7
    /// trace of [`forcing_nt_two_suiter`][Self::forcing_nt_two_suiter]
    /// (`archive/research-method-review-closed.md`).  On, the reverse
    /// also needs 15+ HCP, and the lighter hand rebids naturally.  With
    /// [`forcing_nt_reverse_five_hearts`][Self::forcing_nt_reverse_five_hearts],
    /// vs the old reverse (1,228,800 boards per cell vs BBA): plain +0.0003
    /// ±0.0001 / +0.0004 ±0.0002, PD +0.0006 / +0.0007, SD-PD +0.0003 /
    /// +0.0004 none/both, all wins, +2.2 to +4.4 IMPs per fired board.
    /// Off-switch `--no-ns-forcing-nt-reverse-hcp-floor` in `bba-gen`.
    pub forcing_nt_reverse_hcp_floor: bool,
    // --- rebids/jump_shifts.rs
    /// Natural strong jump shifts over the forcing `1NT` instead of Meckstroth
    ///
    /// **Default on** since 2026-09-27 — beat the Meckstroth `2NT` on every
    /// bracket (`ab-meckstroth-2nt --jump-shifts`, 400k/vul × 2 seeds: SD-PD
    /// +0.0016/+0.0012 NV, +0.0011/+0.0009 vul).  The fresh vs-BBA
    /// re-measure (2026-10-14, #7) reads non-inferior on both scorers, not a
    /// win; it stays on the naturalness tiebreak.  Ignored
    /// while [`meckstroth_adjunct`][Self::meckstroth_adjunct] is on — the two
    /// are rival designs for the same 18+ seam.  With Meckstroth off and this
    /// on, opener's 18+ rebids after `1M - 1NT` become: `2NT` = 18+ balanced
    /// (uncapped), `3x` = natural jump shift (4+ cards, 18+, game-forcing),
    /// `3NT!` = 18+ with a 6+ card major and no side suit.  The
    /// [`forcing_nt_two_suiter`][Self::forcing_nt_two_suiter] `1♠ - 1NT - 3♥`
    /// leg is displaced (that call is now the 18+ jump shift; the 5-5 15–17
    /// rebids `2♥` and invites with a delayed `3♥`); its `1♥ - 1NT - 2♠`
    /// reverse stays.
    pub forcing_nt_jump_shifts: bool,
    // --- xyz.rs
    /// Let opener judge the checkback invitation rather than falling to the floor
    ///
    /// **Default on** (the shipped behavior).  The table is two rules —
    /// `points(14..)` bids the game, else `Pass` — with no shape, fit or
    /// vulnerability term, the same signature as the retired 2/1 game backstop.
    /// Off, it becomes an empty table, which is all-−∞ and so falls through to
    /// `instinct()` by the documented escape hatch.
    ///
    /// The most-*reached* candidate of the constructive book re-audit
    /// (`probe-node-reach`: 0.114% on one key, and the table is registered once
    /// per invite per prefix).  Only the crude `accept_or_decline` copies are
    /// gated; the shaped acceptances (three-card support, the 5♠4♥ hand) always
    /// author.
    pub xyz_invite_judgment: bool,
    /// After `1m - 1♠ - 1NT`, show four hearts before rebidding five spades
    ///
    /// **Default on** since 2026-10-14: won every cell on all four scorers
    /// (repair − shipped vs BBA, 1,228,800 boards per cell; plain DD
    /// +0.0010 ±0.0002 / +0.0014 ±0.0002, PD +0.0014 ±0.0002 / +0.0018
    /// ±0.0003, SD-PD +0.0011 / +0.0015 none/both; +1.6 to +2.6 IMPs per
    /// fired board).  Off-switch `--no-ns-xyz-second-major-first` in
    /// `bba-gen`.  Off, XYZ's weak `2♠` (1.1) and
    /// invitational `2♠` after the relay (1.2) outrank the 5♠4♥ `2♥` (1.05 /
    /// 1.1), so a 5-4 or 5-5 responder never shows hearts and the 4-4 or 5-4
    /// heart fit is lost — the #7 trace of the longer-major response
    /// (`archive/research-method-review-closed.md`).  On, a hand with
    /// 4+ hearts and at most five spades bids `2♥` in both rounds, and opener answers the weak `2♥`:
    /// `2♠` with three spades and a doubleton heart (three hearts too under
    /// [`Self::xyz_weak_spade_preference`]), else pass.
    pub xyz_second_major_first: bool,
    /// Prefer spades over the invitational 5♠4♥ `2♥` with a minimum
    ///
    /// **Default on** since 2026-10-15 (split off
    /// [#7](https://github.com/jdh8/pons/issues/7)): won every cell on all
    /// four scorers (repair − shipped vs BBA, 1,228,800 boards per cell;
    /// plain DD +0.0002 ±0.0000 / +0.0002 ±0.0001, PD +0.0002 ±0.0001 /
    /// +0.0003 ±0.0001, SD-PD +0.0002 / +0.0003 none/both; 0.01% fired,
    /// +1.8 to +2.9 IMPs per fired board).  Off-switch
    /// `--no-ns-xyz-invite-spade-preference` in `bba-gen`.  Off, after
    /// `1m - 1♠ - 1NT - 2♣ - 2♦ - 2♥` opener's answer table has only game
    /// rungs and `Pass`, so a minimum with three spades passes `2♥` in a 4-2
    /// or 4-3 heart fit when the 5-3 spade fit is there.  On, opener bids
    /// `2♠` with 3+ spades, at most three hearts and at most 13 points (a
    /// minimum with two spades still passes), and responder passes it.
    pub xyz_invite_spade_preference: bool,
    /// Prefer spades over XYZ's weak 5♠4♥ `2♥` with three cards in each major
    ///
    /// **Default on** since 2026-10-16
    /// ([#10](https://github.com/jdh8/pons/issues/10)): won every cell on all
    /// four scorers (repair − shipped vs BBA, 1,228,800 boards per cell;
    /// plain DD +0.0001 ±0.0000 both cells, PD +0.0001 / +0.0002 ±0.0001,
    /// SD-PD +0.0001 / +0.0002 none/both; 0.01% fired, +1.6 to +3.6 IMPs per
    /// fired board).  Off-switch `--no-ns-xyz-weak-spade-preference` in
    /// `bba-gen`.  Off, after
    /// `1m - 1♠ - 1NT - 2♥`, opener corrects to `2♠` with three spades and a
    /// doubleton heart, so 3-3 in the majors passes `2♥` in a 4-3 heart fit
    /// when the 5-3 spade fit is there (a `1♠` response with four hearts is
    /// almost always 5♠4♥).  On, the correction takes three hearts too,
    /// matching [`Self::xyz_invite_spade_preference`]'s invitational rung, and
    /// responder passes it — off, the floor jumps to `4♠` on a weak hand with
    /// an ace and a shortness (`97652.A854.J54.T`), after either correction.
    pub xyz_weak_spade_preference: bool,
    /// Responder's points floor for inviting through the relay after `1x - 1y - 1NT`
    ///
    /// **Default 11** since 2026-11-06 (10 is the old relay, `points(10..=12)`).
    /// Above 10, a hand
    /// under the floor relays only when it has a suit invite to show after
    /// `2♣ - 2♦` (a five-card major, the 5♠4♥ `2♥`, a minor); the rest, which
    /// would land on the `2NT` catch-all, pass `1NT`.  The suit rebids
    /// (`1x - 1y - 1z`, `z` a suit) keep the 10 floor: passing there plays a
    /// one-level suit contract.  The 2026-11-06 re-anchor priced the 10-count
    /// `2NT` invite at −1,441 plain over 1,125 boards vs BBA, which passes
    /// `1NT` on 90% of them.  Swept {10, 11} × [`Self::xyz_notrump_accept`]
    /// {13, 14} vs BBA by `scripts/ab-xyz-2nt-invite.sh` (204,800 boards per
    /// cell): 11 alone won 4/4 (plain +0.0015..+0.0020, PD +0.0027..+0.0039),
    /// with accept 13 won 4/4 on every scorer (plain +0.0021 / +0.0042 / +0.0021
    /// / +0.0040 none/ns/ew/both, PD +0.0019..+0.0037, SD-PD +0.0026..+0.0051),
    /// shipped as the pair.  `--ns-xyz-notrump-invite-floor 10` in `bba-gen` is
    /// the old arm.
    pub xyz_notrump_invite_floor: u8,
    /// Opener's points floor for accepting XYZ's `2NT` invite with `3NT`
    ///
    /// **Default 13** since 2026-11-06 (14 is the old
    /// [`Self::xyz_invite_judgment`] table).  Moves
    /// only the `2NT` invite's acceptance; the suit invites keep 14.  Inert when
    /// [`Self::xyz_invite_judgment`] is off.  The 25-combined gate
    /// (docs/notrump-game-threshold.md) says 13 facing a 12-count bids game;
    /// declining cost −520 plain over 217 boards vs BBA (2026-11-06 re-anchor).
    /// Alone, 13 lost PD in every cell (−0.0018..−0.0021, plain wash/win): it
    /// accepted the 10-count invites.  It ships only with
    /// [`Self::xyz_notrump_invite_floor`] 11, which removes them.
    /// `--ns-xyz-notrump-accept 14` in `bba-gen` is the old arm.
    pub xyz_notrump_accept: u8,
    /// After XYZ's `2♦` game force, responder places `6m` in opener's minor
    ///
    /// Arms in `scripts/ab-xyz-minor-slam.sh` (`bba-gen
    /// --no-ns-xyz-minor-slam` turns it off).  Off, the placement is the floor's,
    /// which has no call for a fit in opener's minor: `4NT` is barred over
    /// partner's notrump bid and its direct sixes need a major fit, so 16-20
    /// points bid `3NT` (or `6NT` at the top).
    ///
    /// On, with exactly four cards in the minor and 18-20 points, or five and
    /// 16-20, and two of its keycards, responder bids a natural `6m` over:
    ///
    /// - `1m - 1M - 1NT - 2♦ - 2NT`;
    /// - `1♦ - 1M - 1NT - 2♦ - 2M`, on exactly four cards in the major (five
    ///   is a known 5-3 fit; over `1♣` the raise can hold three clubs);
    /// - `1m - 1♥ - 1♠ - 2♦ - 2NT`, on at most three spades (four is a known
    ///   4-4 fit).
    ///
    /// Opponents silent throughout.  Opener holds four of the minor on all
    /// three.  **Default on** (jdh8, 2026-12-18): A/B `xyz-minor-slam` vs BBA,
    /// 819,200 boards a cell, read +0.0005 / +0.0007 plain IMPs/board at
    /// none / both on `american()` and on the ladder alike (a win in both
    /// cells, PD the same; `docs/fourth-suit.md`).  The keycard test and the
    /// 20-point cap price neutral and stay for their bridge reasons.  CLI:
    /// `bba-gen --no-ns-xyz-minor-slam`.  The table yields
    /// the `1m - 1M - 1NT` slots to
    /// [`new_minor_forcing`][Self::new_minor_forcing] with the rest of XYZ.
    pub xyz_minor_slam: bool,
    // --- nmf.rs
    /// Author New Minor Forcing on the four `1m - 1M - 1NT` slots
    ///
    /// **Default off** — the shipped system uses XYZ.  Off-switch
    /// `--no-ns-new-minor-forcing` in `bba-gen`, opt-in `--nmf` in
    /// `ab-minor-continuations`.  When on it overrides XYZ on those four
    /// prefixes only — XYZ still owns the other six one-level auctions.
    pub new_minor_forcing: bool,
    // --- strong_two/positive.rs
    /// Author the major fit after a natural positive to the strong `2♣`
    ///
    /// **Default on (shipped 2026-10-01)** together with
    /// [`strong_two_loose_positive`][ResponseKnobs::strong_two_loose_positive];
    /// `--no-ns-strong-two-positive` in `bba-gen` for the off arm.  Off,
    /// opener's rebid over `2♣ - 2NT`, `2♣ - 2M` and `2♣ - 3m` is the
    /// floor's.  On, opener asks `4NT` RKCB with three-card support for a
    /// major positive, else shows a five-card major at the cheapest level;
    /// responder raises it to game with three (opener then asks), else bids
    /// `6NT` on 9+ HCP and `3NT` below, over which opener bids `6NT` on 23+,
    /// `4M` on six, or passes.  Hands with neither stay with the floor —
    /// except over their double of `2♣`, where the node is total (`3NT`),
    /// and over the `2NT` positive under
    /// [`strong_two_positive_notrump`][RebidKnobs::strong_two_positive_notrump].
    ///
    /// Vs BBA, IMPs/board none / both: alone
    /// (`scripts/ab-strong-two-loose-positive.sh` header, round 3, one seed)
    /// a wash, plain +0.0001 / +0.0002, PD +0.0001 / +0.0001, 99 / 106
    /// fired; on top of the looser positive, which reaches it about twice as
    /// often (three seeds, 614,400 boards/vul pooled), plain +0.0009 ±0.0006
    /// / +0.0010 ±0.0008, PD +0.0009 ±0.0006 / +0.0010 ±0.0008, all twelve
    /// per-seed cells positive.  Two earlier cuts that also authored the
    /// *level* (a 22–24 `3NT` and a quantitative ladder) lost or washed: the
    /// floor's own level is at par.  The reading mirror pins it off.
    pub strong_two_positive: bool,
    /// The grand rung below a natural positive to the strong `2♣`
    ///
    /// **Default on (shipped 2026-10-01)**; `--no-ns-strong-two-grand` in
    /// `bba-gen` for the off arm.  Needs
    /// [`strong_two_positive`][RebidKnobs::strong_two_positive].  On, every
    /// keycard ask below a positive bids seven on **two** of the three side
    /// kings once the asker knows of all five keycards and the trump queen —
    /// at once with two side kings of its own, else through `5NT`, which
    /// partner raises to seven with the kings that make two — where the
    /// classic ladder wants all three; and the same ladder answers the
    /// floor's `4NT` over a minor positive, whose own minor ladder has no
    /// king ask (a minor asker with only three trumps still wants all three
    /// kings).  Their double of the `5NT` or of a king answer is systems
    /// on.  The reading mirror pins it off.
    ///
    /// Vs BBA (`scripts/ab-strong-two-grand.sh`, three seeds, 614,400
    /// boards/vul pooled), IMPs/board none / both: plain +0.0009 ±0.0005 /
    /// +0.0012 ±0.0006, PD +0.0009 ±0.0005 / +0.0011 ±0.0006, all twelve
    /// per-seed cells positive, about 50 / 54 fired per 204,800; 71% of the
    /// new grands make double-dummy.
    pub strong_two_grand: bool,
    /// Count notrump over the balanced `2NT` positive to the strong `2♣`
    ///
    /// **Default on (shipped 2026-10-03)**;
    /// `--no-ns-strong-two-positive-notrump` in `bba-gen` for the off arm.
    /// Needs [`strong_two_positive`][RebidKnobs::strong_two_positive].  Off, a hand
    /// with no five-card major falls to the floor, whose `6NT` over `2♣ -
    /// 2NT` is the evaluator net's and is bid on as little as 22 opposite the
    /// positive's 7.  On, opener bids `3NT` on up to 24 HCP, `6NT` on 25–29
    /// and `7NT` on 30+; responder raises the `3NT` to six on 9+ and to seven
    /// on 14+, and the `6NT` to seven on 11+.  The same tables answer over
    /// their double of `2♣`.  The reading mirror pins it off.
    ///
    /// `probe-strong-two-grand` (8M uncontested self-play deals, seed
    /// 20261003, 6,314 boards in `2♣ - 2NT -` without a five-card major):
    /// `6NT` makes double-dummy on 19% / 36% / 57% / 77% of the boards where
    /// opener holds at most 24 and responder 7 / 8 / 9 / 10; the tables price
    /// at +0.0006 / +0.0007 IMPs/board (none / both) against the floor, nine
    /// tenths of it the 1,435 slams no longer bid.
    ///
    /// Vs BBA (`scripts/ab-strong-two-positive-notrump.sh`, three seeds,
    /// 614,400 boards/vul pooled), IMPs/board none / both: plain +0.0005
    /// ±0.0004 / +0.0005 ±0.0005, PD +0.0006 ±0.0004 / +0.0006 ±0.0006,
    /// eleven of twelve per-seed cells positive, about 52 / 55 fired per
    /// 204,800.
    pub strong_two_positive_notrump: bool,
    /// Responder's natural invitational jump to `3♥` on a six-card suit after
    /// `1♠ - 1NT` (`1♠ - 1NT - 2♣ - 3♥`)
    ///
    /// **Default on**, shipped 2026-10-05: two seeds (1791193528, 1791194031;
    /// 409,600 boards/vul pooled, 174 / 192 fired), plain +0.0005 / +0.0007,
    /// PD +0.0005 / +0.0006 IMPs/board (none / both), all eight cells positive.
    /// Off-switch `bba-gen --no-ns-forcing-notrump-suit-invite`
    /// (`scripts/ab-forcing-notrump-suit-invite.sh`).
    ///
    /// Off: responder's table after `1M - 1NT - 2x` has no long-suit
    /// invitation — the two-level runout is `≤9 HCP` — so 10–12 with six
    /// hearts passes `2♣` or bids `2NT` / `3NT`.  On: `3♥` on six hearts and
    /// 10–12 HCP over every rebid but `2♥`, below the three-card limit raise
    /// and above the `2NT` invite; opener bids `4♥` with two-card support on
    /// 14+ points, `3NT` on 15+ HCP, and passes the rest.  BBA reaches these
    /// hands with its invitational `1♠ - 3♥` (9–11, six hearts); at anchor
    /// `46d0dc14` our forcing `1NT` there is 438 rows, −1,046 plain / −924 PD
    /// per 409,600 boards.  The same jump in a minor (and over `1♥`) lost
    /// (2026-10-05, seed 1791192543: −225 plain / −233 PD IMPs on 405 boards,
    /// against +233 / +275 on 147 for the heart jump): opener passes `3m` on a
    /// minimum where the `2NT` invite found `3NT`.
    pub forcing_notrump_suit_invite: bool,
    /// Responder's `3M` limit raise over opener's six-card `2M` rebid after
    /// the forcing `1NT` accepts a doubleton (`1♠ - 1NT - 2♠ - 3♠` on ♠xx)
    ///
    /// **Default on**, shipped 2026-10-06: two seeds (1791218827, 1791219358;
    /// 409,600 boards/vul pooled, 499 / 566 fired), plain +0.0020 / +0.0034,
    /// PD +0.0021 / +0.0033 IMPs/board (none / both), all eight cells positive
    /// outside their CIs; +1.5 to +2.5 IMPs per fired.  Off-switch
    /// `bba-gen --no-ns-forcing-notrump-doubleton-raise`
    /// (`scripts/ab-forcing-notrump-doubleton-raise.sh`).
    ///
    /// Off: the raise wants three cards, so
    /// 10–12 with a doubleton bids the `2NT` invite (11–12) or passes, and
    /// opener's `3NT` acceptance plays the 6-2 fit in notrump.  On: two cards
    /// suffice over `2M` only, as BBA bids it (`3♠` 10–12 on 2–3 spades).  At
    /// anchor `46d0dc14` our `2NT` where BBA bids `4♠` is 136 rows, −576 plain
    /// / −564 PD per 409,600 boards.
    pub forcing_notrump_doubleton_raise: bool,
    /// Responder raises opener's `2♥` after `1♠ - 1NT`: `3♥` on four hearts
    /// and 10–12 HCP, and the `2♠` preference denies four hearts
    ///
    /// **Default on**, shipped 2026-10-06: two seeds (1791221520, 1791222320;
    /// 409,600 boards/vul pooled, 238 / 263 fired), plain +0.0012 / +0.0018,
    /// PD +0.0014 / +0.0021 IMPs/board (none / both), all eight cells positive
    /// outside their CIs; +2.0 to +3.4 IMPs per fired.  Off-switch
    /// `bba-gen --no-ns-forcing-notrump-heart-raise`
    /// (`scripts/ab-forcing-notrump-heart-raise.sh`).
    ///
    /// Off: no heart raise exists, so 10–12 with four hearts bids the `2NT`
    /// invite (11–12), passes, or gives false preference to `2♠` on a doubleton.
    /// On: the 4-4 fit is raised, as BBA bids it (`3♥` 9–12 on 4+ hearts, `4♥`
    /// on shape).  At anchor `46d0dc14` our `2NT` vs BBA's `4♥` is 31 rows, −256
    /// plain / −268 PD per 409,600 boards.
    pub forcing_notrump_heart_raise: bool,
    // --- game_force.rs
    /// Opener's jump to `3M` after a 2/1 denies a four-card side suit
    ///
    /// **Default on**, shipped 2026-10-05: two seeds (1791200237, 1791200766;
    /// 409,600 boards/vul pooled, 199 / 206 fired), plain +0.00034 / +0.00053,
    /// PD +0.00029 / +0.00049 IMPs/board (none / both), all eight cells
    /// positive but inside their CIs — a wash/wash that ships on naturalness
    /// (BBA and BEN both bid `2♠` on 4♠6♥ with 15+, never the jump).  A
    /// third seed on the shipped build (1791204922) confirms the wash: plain
    /// +0.0001 / −0.0001, PD +0.0001 / −0.0002.
    /// Off-switch `bba-gen --no-ns-two-over-one-side-suit-first`
    /// (`scripts/ab-two-over-one-side-suit-first.sh`).
    ///
    /// Off: after `1M - 2x`, six of the major and `points(15..)` jumps to `3M`
    /// (weight 1.7) whatever else the hand holds, and responder's table over
    /// the jump has only `4M` and `3NT` — so `1♥ - 2m - 3♥ - 4♥` buries a 4-4
    /// spade fit that
    /// [`ResponseKnobs::two_over_one_minor_before_spades`] left for the second
    /// round.  On: the same hand with a four-card suit outside the two bid
    /// shows it first (`2♠`, or a three-level new suit below responder's), at
    /// the jump's weight so it also outranks the simple `2M` rebid; the jump
    /// is left one-suited.  A raise of responder's suit is not affected
    /// (weight 1.6, below both).
    ///
    /// The gain is `2♥` over `1♠` (+102 / +151 plain IMPs on 46 / 48 boards)
    /// and the minors (+77 / +123 on 102 / 104); `2♠` over `1♥` loses on both
    /// seeds (−42 / −61 on 25 / 26).  There a raise to `3♠` meets
    /// [`GameForceKnobs::second_suit_agreement`]'s keycard ask on
    /// `points(15..)`, which this hand holds by construction, so every fit
    /// found is driven to the five level or higher (6 boards, −44 both).
    pub two_over_one_side_suit_first: bool,
    /// Opener's reverse after a 2/1 promises extras
    ///
    /// **Default on**, shipped 2026-10-05 on a measured null: two seeds
    /// (1791202644, 1791203151; 409,600 boards/vul pooled, 226 / 230 fired)
    /// disagree in sign on every cell — plain +0.0002 / +0.0002 then −0.0003 /
    /// −0.0004, pooled −0.00006 / −0.00010; PD pooled −0.00008 / −0.00014
    /// IMPs/board (none / both); a third seed on the shipped build
    /// (1791205422) reads plain +0.0002 / +0.0003, PD +0.0002 / +0.0003.  It
    /// ships on naturalness, jdh8's call: it is what the other natural
    /// bidders play (below).  Off-switch `bba-gen
    /// --no-ns-two-over-one-reverse-extras`
    /// (`scripts/ab-two-over-one-reverse-extras.sh`).
    ///
    /// Off: a new suit after a 2/1 is shape only, so `1♥ - 2m - 2♠` is any
    /// opening with four spades.  On: a two-level new suit above the opened
    /// suit — `1♥ - 2m - 2♠`, `1♦ - 2♣ - 2M` — needs `points(15..)`.  After
    /// `1♥ - 2m` the minimum with four spades rebids `2NT` (weight 0.85, below
    /// every other descriptive rebid), and under
    /// [`ResponseKnobs::two_over_one_minor_before_spades`] responder shows
    /// four spades over it with a natural `3♠`; after `1♦ - 2♣` the minimum
    /// falls to the diamond rebid or the `2NT` fallback.
    ///
    /// BBA and BEN both play it: `1♥ - 2m - 2♠` is 15–20 in BBA's book, and in
    /// their own auctions (183 by BBA in 409,600 boards, 80 by BEN) none is
    /// below 15 HCP; their minimum 4♠5♥ rebids `2NT` 61% of the time, `2♥` on
    /// five 26% (BBA) / 18% (BEN).
    pub two_over_one_reverse_extras: bool,
    /// Show four hearts before the sixth spade after `1♠ - 2m`
    ///
    /// **Default on** (shipped 2026-11-06).  Off, opener's six-card `2♠` (weight 1.4)
    /// outranks the new-suit `2♥` (1.0), so a 6♠4♥ or 6♠5♥ that neither
    /// raises responder's minor nor jumps rebids spades and responder's four
    /// hearts are never found.  On, that hand bids `2♥` (weight 1.41); the
    /// 15+ side-suit-first `2♥` and the minor raise keep their hands.  The
    /// 2/1 sibling of [`forcing_nt_six_four_hearts`][Self::forcing_nt_six_four_hearts]:
    /// node #3 of the `07864122` anchor priced our `2♠` against BBA's `2♥`
    /// over `1♠ - 2♣/2♦` at 74 boards, −212 plain / −232 PD.  Opener's third
    /// call over `2♥ - 3NT` is authored: six spades bid `4♠`, the contract the
    /// `2♠` route reached facing a doubleton.  Natural, so unalerted.  Vs
    /// BBA (819,200 boards per cell, `SEED_BASE` 1793933900766892928) plain
    /// DD +0.0004 / +0.0005 / +0.0004 / +0.0005 IMPs/board none/ns/ew/both,
    /// PD +0.0004 to +0.0006, each a win.  Off-switch `bba-gen
    /// --no-ns-two-over-one-six-four-hearts`
    /// (`scripts/ab-two-over-one-six-four.sh`).
    pub two_over_one_six_four_hearts: bool,
    /// Responder's quantitative `4NT` instead of `3NT` on 18+ HCP after a 2/1
    ///
    /// **Default on — measured win 2026-11-11.**  Off, responder's default game in the
    /// no-fit 2/1 continuations (`1M - 2x - R -` and `1♦ - 2♣ - R -`) is
    /// `3NT` on 13+ HCP with no cap, so a 20-count facing an opener bids
    /// `3NT` and a 31+ HCP slam is passed out.  The `7f3d57bd` anchor prices
    /// that node at 600 rows, −802 plain / −796 PD per 409,600 boards, all of
    /// it on 18+ HCP (134 rows, −920 plain, −6.9 per board); at ≤ 17 the
    /// `3NT` nets +111.  On, `3NT` keeps 13–17, `4NT` (natural, quantitative)
    /// takes 18–20 and `6NT` 21+.  Opener answers `4NT` with `6M` on a sixth
    /// card of the major and 13+ HCP, `6NT` on 13+ (31 combined, the
    /// [notrump-slam](../../docs/notrump-slam.md) threshold), else passes.
    /// Vs BBA (819,200 boards per cell, `SEED_BASE` 1794339913594442018)
    /// plain DD +0.0010 / +0.0012 / +0.0009 / +0.0012 IMPs/board
    /// none/ns/ew/both (±0.0005), PD the same to the fourth decimal, SD-PD
    /// +0.0012 to +0.0017, each a win.  The capped `3NT` also reads as 13–17,
    /// so opener no longer raises it to `6NT` (64 of 471 divergent boards,
    /// none vul); opener's own invite over it is unauthored.  Off-switch
    /// `bba-gen --no-ns-two-over-one-quantitative`
    /// (`scripts/ab-two-over-one-quantitative.sh`).
    pub two_over_one_quantitative: bool,
    /// Opener's quantitative raise of responder's capped `3NT` after a 2/1
    ///
    /// **Default on — measured win 2026-11-11.**  Needs
    /// [`two_over_one_quantitative`][Self::two_over_one_quantitative], whose
    /// `3NT` reads 13–17 HCP: off, the floor passes it on opener's 16–18
    /// where it raised the uncapped `3NT` to `6NT` (64–66 boards per 819,200,
    /// −154 to −205 IMPs plain in that run; combined 31+ loses, 29–30 gains).
    /// On, opener bids `6NT` on 18+ HCP and a natural `4NT` on 16–17, which
    /// responder raises to `6NT` on 15+ (31 combined, the
    /// [notrump-slam](../../docs/notrump-slam.md) threshold) and otherwise
    /// passes.  3,276,800 boards per cell vs BBA: plain +0.0003 IMPs/board
    /// in every cell (±0.0002), PD the same, SD-PD +0.0003 to +0.0004, all
    /// wins.  The off arm is `bba-gen --no-ns-two-over-one-opener-invite`
    /// (`scripts/ab-two-over-one-opener-invite.sh`).
    pub two_over_one_opener_invite: bool,
    /// Lower responder's quantitative bands after opener's reverse in a 2/1
    ///
    /// **Default on — measured win 2026-11-12**
    /// (`scripts/ab-two-over-one-reverse-quantitative.sh`).  Needs
    /// [`two_over_one_quantitative`][Self::two_over_one_quantitative] and
    /// [`two_over_one_reverse_extras`][Self::two_over_one_reverse_extras],
    /// under which `1♥ - 2m - 2♠` and `1♦ - 2♣ - 2M` show `points(15..)`: 14+
    /// HCP on 95% of the 1,359 such boards per 3,276,800 in
    /// `ab-results/two-over-one-opener-invite`.  Off, responder's bands are
    /// flat (`3NT` 13–17, `4NT` 18–20, `6NT` 21+) and a 16–17 count bids
    /// `3NT`, which opener passes below 16.  On, after a reverse `3NT` is
    /// 13–15, `4NT` exactly 16 and `6NT` 17+ (31 combined facing 14, the
    /// [notrump-slam](../../docs/notrump-slam.md) threshold); opener raises
    /// the `4NT` on 15+.  Rewriting that run's auctions and pricing them
    /// with `probe-divergence --imps` puts the neighbouring "`4NT` 16–17,
    /// accept on 15+" at +107 / +125 IMPs plain none/both over the 63
    /// moved boards of one table (PD +100 / +116), and "accept on 14+" at
    /// +148 / +171.  6,553,600 boards per cell vs BBA: plain +277 / +328 /
    /// +255 / +328 IMPs none/ns/ew/both on 132–140 fired boards (+0.00004 to
    /// +0.00005 IMPs/board), PD +250 to +319, SD-PD +408 to +675, all wins.
    /// The off arm is `bba-gen --no-ns-two-over-one-reverse-quantitative`.
    pub two_over_one_reverse_quantitative: bool,
    /// Responder's `4NT` is RKCB for its minor after opener raises it in a
    /// 2/1 (`1M - 2m - 3m`, `1♦ - 2♣ - 3♣`)
    ///
    /// **Default on — measured win 2026-11-20.**  Needs the minor keycard
    /// ([`keycard_minors`][crate::bidding::instinct::InstinctProfile::keycard_minors]).
    /// Off, the raise takes the no-fit bands of
    /// [`two_over_one_quantitative`][Self::two_over_one_quantitative], so an
    /// 18–20 count bids a natural `4NT` holding a nine-card fit and opener
    /// passes it on 12, or bids `6NT`.  On the BBA anchor `b13dd9fe` those
    /// three prefixes carry 25 of the node's 141 rows and −284 of its −385
    /// IMPs plain (BBA bids `4m`, cues, keycards and plays `6m`).  On,
    /// `3NT` keeps 13–17 and every 18+ bids `4NT` RKCB for the minor (the
    /// [suit-slam](../../docs/suit-slam.md) checked `6m` gate is 28
    /// `point_count`), answered by the book's RKCB ladder.  Against BBA
    /// (`scripts/ab-two-over-one-minor-raise-keycard.sh`, 3,276,800 boards
    /// per cell) plain +755 / +1047 / +737 / +990 IMPs for none / ns / ew /
    /// both (+0.0002 to +0.0003 IMPs/board), PD +745 to +1064, SD-PD +787 to
    /// +1113, all wins on 261–296 fired boards.  The off arm is
    /// `bba-gen --no-ns-two-over-one-minor-raise-keycard`.
    pub two_over_one_minor_raise_keycard: bool,
    /// Opener's balanced 18–19 `2NT` outranks `1M` after `1♣ - 1♦`
    ///
    /// **Default on — measured win 2026-11-21.**  Needs
    /// [`up_the_line`][ResponseKnobs::up_the_line], whose `1♦` denies a
    /// four-card major: opener's `1M` there can never find a 4-4 fit.  Off,
    /// `1M` (weight 1.30) outranks `2NT` (1.10), so a balanced 18–19 with a
    /// four-card major rebids `1M` and responder passes it on a minimum.  On
    /// the BBA anchor `0772f1c4` that is 288 rows (149 deals) per 409,600
    /// boards, −618 IMPs plain / −517 PD; responder passes `1M` on 150 of
    /// them with BBA in `3NT` on 130.  On, the `2NT` weighs 1.40: above
    /// `1M`, still below the `3♦` raise (1.50).  Against BBA
    /// (`scripts/ab-one-club-one-diamond-two-notrump.sh`, 1,638,400 boards
    /// per cell) plain +1434 / +2629 / +1416 / +2568 IMPs for none / ns /
    /// ew / both (+0.0009 to +0.0016 IMPs/board), PD +1172 to +2232, SD-PD
    /// +1892 to +3266, all wins on 742–815 fired boards.  The off arm is
    /// `bba-gen --no-ns-one-club-one-diamond-two-notrump-first`.
    pub one_club_one_diamond_two_notrump_first: bool,
    /// Jump to `3NT` over `1m - 1x` on a six-card minor and 18+ HCP
    ///
    /// **Default on — measured win 2026-10-06.**  Off, every 16+ six-card
    /// minor jumps to `3m`, which has no upper bound, and responder passes it
    /// on 5–7 HCP with game on.  On, opener's `3NT` (weight 1.55: above the
    /// `3m` jump, below the reverse and jump shift) takes 18+ HCP and reads
    /// 18–21 with six of the minor, so `3m` keeps 16–17 — BBA's book, where
    /// `1♦ - 1♠ - 3♦` is 15–18 and `3NT` 18–21 on six diamonds.  The shipping
    /// anchor at `46d0dc14` prices our `3m` against BBA's `3NT` at 667 rows,
    /// −1,148 plain / −979 PD per 409,600 boards over `1♦ - 1♠`, `1♦ - 1♥`,
    /// `1♣ - 1M` and `1♣ - 1♦`.  Pooled over two seeds, IMPs/board none /
    /// both: plain +0.0011 / +0.0011, PD +0.0009 / +0.0009, every cell
    /// outside its CI.  Off-switch `bba-gen --no-ns-minor-jump-notrump`
    /// (`scripts/ab-minor-jump-notrump.sh`).
    pub minor_jump_notrump: bool,
    /// Responder's `4m` slam try over `1m - 1x - 3NT`: its HCP floor
    ///
    /// **Default `Some(9)` — measured 2026-10-06.**  Opener's
    /// [`minor_jump_notrump`][Self::minor_jump_notrump] shows six of the minor
    /// and 18–21; the floor answers it with `6NT` on 13+ and passes everything
    /// else, so a 9–12 count with a fit plays `3NT` when the minor slam is on.
    /// BBA raises to `4m` there (`8-22, 2+` support).  `Some(n)`: responder
    /// raises to `4m` on 2+ support, `n..=12` HCP and no six-card suit of its
    /// own; opener asks keycards (`4NT`, RKCB) on 20+, else signs off in `5m`.
    /// Pooled over two seeds, IMPs/board none / both: plain +0.0002 / +0.0005,
    /// PD +0.0002 / +0.0005 (both-vul outside its CI, none-vul a positive
    /// wash); `Some(11)` and `Some(8)` each measured smaller.  Inert unless
    /// `minor_jump_notrump` is on.  Off-switch `bba-gen
    /// --ns-minor-jump-notrump-slam-try off`
    /// (`scripts/ab-minor-jump-notrump-slam.sh`).
    pub minor_jump_notrump_slam_try: Option<u8>,
    /// Opener accepts responder's `3♥` invite over `1♥ - 1♠ - 2♥` on the
    /// floor's fit-sum game gate: 13+ points, or 12+ with seven hearts
    ///
    /// **Default on**, shipped 2026-10-07: two seeds (1791317756, 1791318376;
    /// 409,600 boards/vul pooled, 87 / 90 fired), plain +0.0005 / +0.0010, PD
    /// +0.0004 / +0.0007 IMPs/board (none / both), every pooled cell outside
    /// its CI; +1.3 to +4.5 IMPs per fired.  Off-switch
    /// `bba-gen --no-ns-heart-rebid-invite-accept`
    /// (`scripts/ab-heart-rebid-invite-accept.sh`).
    ///
    /// Off: opener accepts on 14+ points whatever its length, so a six-card
    /// minimum with 13 passes `3♥` opposite 10–12 and two-plus hearts.  On:
    /// own points + responder's minimum (10) + the eight-plus trumps ≥ 31, the
    /// gate the floor uses everywhere else
    /// ([major-game-threshold.md](../../docs/major-game-threshold.md)).  At
    /// anchor `25aea82c` our `3♥` vs BBA's `4♥` there is 97 rows, −364 plain /
    /// −306 PD per 409,600 boards, nearly all a vulnerable game left in `3♥`.
    pub heart_rebid_invite_accept: bool,
    /// Pass `1♥ - 1♠ - 2♥` on a misfit 10–11 instead of inviting with `2NT`
    ///
    /// The `3♥` raise takes every 10–12 with two hearts, so responder's `2NT`
    /// is a singleton or void.  Opener declines it with `3♥`, a level higher
    /// on the same misfit: on the anchor `a0977ce9` that is 112 of the 149
    /// `2NT` rows for −242 plain / −394 PD, where BBA passed `2♥` (round-2
    /// lead 7).  On, `2NT` needs 12 HCP and a lighter misfit passes.
    /// **Default on**, shipped 2026-11-25 (`scripts/ab-heart-spade-tails.sh`,
    /// seed 1795499692299080341, 1,638,400 boards/cell vs BBA, 833–916 fired):
    /// plain +1074 / +1352 / +1100 / +1375 IMPs (none/ns/ew/both), PD +1948 /
    /// +2725 / +1979 / +2758, win 4/4 on every scorer.  Off-switch
    /// `bba-gen --no-ns-heart-rebid-misfit-pass`.
    pub heart_rebid_misfit_pass: bool,
    /// Responder's own spade suit over `1♥ - 1♠ - 2♥` on a misfit (at most
    /// one heart)
    ///
    /// The residue of [`Self::heart_rebid_misfit_pass`]: the table over `2♥`
    /// has no spade call, so six spades pass `2♥` or bid notrump.  On: `2♠`
    /// to play (6+ spades, ≤9 HCP; opener passes), `3♠` invitational (six
    /// spades, 10–12 HCP; opener answers as over `1♥ - 1♠ - 2m - 3♠`), `4♠`
    /// to play (seven spades and 10+ HCP, or six and 13+).  Two or more
    /// hearts still raise.  Sized on the shipped `misfit` arm (1,638,400
    /// boards vs BBA, 437 misfit boards with 6+ spades), DD against today's
    /// contract, none / both: the `3♠` invite +243 / +312 plain IMPs on 139
    /// boards, the flat `4♠` on six spades and 13+ +109 / +124 on 113, `2♠`
    /// on six a wash (+9 / +6 on 97).  **Default on**, shipped 2026-11-25
    /// (`scripts/ab-heart-rebid-spade-rebid.sh`, seed 1795562137919430161,
    /// 1,638,400 boards/cell vs BBA, 455–503 fired): plain +729 / +951 / +725
    /// / +946 IMPs (none/ns/ew/both), PD +832 / +1063 / +834 / +1057, win 4/4
    /// on every scorer.  Every hand bucket is positive on plain (`2♠` on six
    /// +122 / +139); the weak one is the `3♠` invite on 10–11 where the old
    /// book passed `2♥` (+16 plain / −40 PD on 79 boards non-vulnerable).
    /// Off-switch `bba-gen --no-ns-heart-rebid-spade-rebid`.
    pub heart_rebid_spade_rebid: bool,
    /// Raise opener's `2m` rebid in `1♥ - 1♠ - 2m` on four cards, not five
    ///
    /// The invitational `3m` (10–12) needs five-card support today, so a 4-4
    /// minor fit invites with `2NT`.  On the anchor `a0977ce9` BBA raises
    /// `2♦` on four where we bid `2NT`: 60 rows, −148 plain / −202 PD
    /// (round-2 lead 7).  **Default on**, shipped 2026-11-25
    /// (`scripts/ab-heart-spade-tails.sh`, 424–464 fired): plain +140 / +306 /
    /// +147 / +306 IMPs (none/ns/ew/both), PD +197 / +365 / +204 / +365; a win
    /// vulnerable, non-inferior non-vulnerable.  Off-switch
    /// `bba-gen --no-ns-minor-rebid-four-card-raise`.
    pub minor_rebid_four_card_raise: bool,
    /// Responder's invitational `3♠` (six spades) and `4♠` (seven) over
    /// `1♥ - 1♠ - 2m`
    ///
    /// Today a 10–12 hand with long spades has only `2NT`.  On, six spades
    /// jump to `3♠` (opener raises on three-card support or a doubleton and
    /// 13+, bids `3NT` on a short spade and 15+ HCP, else passes) and seven
    /// bid `4♠`.  On the anchor `a0977ce9` the `2NT` rows where BBA bid `3♠`
    /// or `4♠` are 68 rows, −146 plain / −137 PD (round-2 lead 7).  **Default
    /// on**, shipped 2026-11-25 (`scripts/ab-heart-spade-tails.sh`, 298–322
    /// fired): plain +605 / +856 / +605 / +825 IMPs (none/ns/ew/both), PD +696
    /// / +979 / +696 / +949, win 4/4 on every scorer.  Over the `2♥` rebid the
    /// spade calls are [`Self::heart_rebid_spade_rebid`].  Off-switch
    /// `bba-gen --no-ns-spade-jump-rebid-invite`.
    pub spade_jump_rebid_invite: bool,
    /// Responder asks keycards for hearts over `1♥ - 1♠ - 2♥` (2+ hearts, 16+
    /// points) and `1♥ - 1♠ - 3♥` (2+ hearts, 14+ points)
    ///
    /// **Default on**, shipped 2026-10-07: two seeds (1791323769, 1791324314;
    /// 409,600 boards/vul pooled, 147 / 152 fired), plain +0.0017 / +0.0020,
    /// PD +0.0017 / +0.0020 IMPs/board (none / both), every cell of both seeds
    /// outside its CI; +4.1 to +5.8 IMPs per fired.  Off-switch
    /// `bba-gen --no-ns-heart-rebid-keycard`
    /// (`scripts/ab-heart-rebid-keycard.sh`).
    ///
    /// Off: both nodes top out at `4♥` / `3NT`, so a 16–22 count with a
    /// heart fit signs off in game.  On: the `4NT` ask and its RKCB tree,
    /// on the thresholds of the two spade-raise nodes beside them (16+ over
    /// the 12–15 raise, 14+ over the 16–18 jump).  At anchor `25aea82c` our
    /// `4♥` there with BBA in slam is 146 boards, −1,045 plain / −1,040 PD
    /// per 409,600 (BBA's slam in hearts on 122).  Half the win is the ask;
    /// the rest is the capped `4♥`, which opener now passes where the floor
    /// raised it blind to `6♥` (seed 1, plain: 104 asks +504, 57 passes +353).
    pub heart_rebid_keycard: bool,
    /// Over `1♥ - 1♠ - 2♦` responder's `3♣` is the fourth-suit game force
    /// for every 13+ HCP hand except the two fast arrivals — the three-card
    /// heart raise on 13–15 bids `4♥`, a 13–15 minimum with no major fit (at
    /// most two hearts and four spades) bids `3NT`; through `3♣` heart
    /// support is 16+ and asks keycards.  Opener answers `3♠` (three spades), `3♥` (six),
    /// `3NT` (clubs stopped), `3♦` (five), else `3♥`; responder places at
    /// game or asks
    ///
    /// **Default on**, shipped 2026-10-07: two seeds (1791356713, 1791357256;
    /// 409,600 boards/vul pooled, 196 / 202 fired), plain +0.0007 / +0.0009,
    /// PD +0.0008 / +0.0009 IMPs/board (none / both), eight of eight cells
    /// positive, every seed-2 cell outside its CI; +1.4 to +2.0 IMPs per
    /// fired.  The `4♥` fast arrival carries half; the `3♣` path's slams the
    /// rest.  Its recurring loser was `3♣ - 3NT` passed when opener holds a
    /// 19-count, now the [`heart_spade_jump_shift`][Self::heart_spade_jump_shift].
    ///
    /// Off: the node's only game rung is `3NT` (13+ HCP), so every 13+ hand
    /// bids it whatever the fit.  At anchor `25aea82c` three hearts and 13+
    /// alone are 88 boards, −561 plain per 409,600 (BBA's slam in hearts on
    /// 34).  BBA's structure there: `3♣` fourth suit 14+, `3♥` a
    /// game-forcing raise (12+), `4♥` fast arrival (12–22).  Our `3♥` stays
    /// the 10–12 invite.  Off-switch `bba-gen --no-ns-diamond-rebid-fourth-suit`
    /// (`scripts/ab-diamond-rebid-fourth-suit.sh`).
    pub diamond_rebid_fourth_suit: bool,
    /// Over opener's answer to the fourth suit in `1♥ - 1♠ - 2♣ - 2♦`,
    /// responder asks keycards on 16+ points with a known fit — spades over
    /// the `2♠` delayed raise (5+ spades), hearts over every other answer
    /// (3+ hearts)
    ///
    /// **Default off** — a measured wash (2026-10-07; two seeds 1791372729,
    /// 1791373228, 204,800 boards/arm/vul: plain +0.0001 / +0.0001 then
    /// +0.0002 / +0.0003 IMPs/board none / both, PD the same, every cell
    /// positive and inside its CI, ~14 fired per vul).  A convention on a
    /// wash stays opt-in.  The ask also requires two keycards: a
    /// one-keycard asker hearing `5♠` over hearts has no `5♥` sign-off and
    /// the RKCB tree bids `6♥` off two.  Off: responder's placement table
    /// tops out at game, the `2♦` sibling's `3♣` path the only one with a
    /// slam try.  At anchor `25aea82c` (shipping arm) the lane is 757
    /// boards, −1,114 plain per 409,600; our game against BBA's slam or grand
    /// is 104 of them, −909 (BBA's slam in hearts on 14 deals, spades on 8,
    /// clubs on 17 — clubs out of reach of a `4NT` that names one suit per
    /// node).  Rides [`fourth_suit_forcing`][Self::fourth_suit_forcing].
    pub fourth_suit_keycard: bool,
    /// Opener's natural jump shift over `1♥ - 1♠`: `3♣` / `3♦` on exactly
    /// five hearts, 4+ in the minor and 18+ points, game-forcing, plus
    /// responder's whole answer table (`4NT` heart keycards, `4♥`, the
    /// `4m` slam raise opener answers with minor keycards, `3♠`, `5m`, `3NT`)
    ///
    /// **Default on**, shipped 2026-10-08: two seeds (1791443084,
    /// 1791443608; 409,600 boards/vul pooled, 260 / 264 fired), plain
    /// +0.0008 / +0.0013, PD +0.0005 / +0.0010 IMPs/board (none / both),
    /// eight of eight cells positive, every seed-1 cell outside its CI.
    /// Six hearts keep the `3♥` jump rebid: the 5+ cut was a wash, the
    /// six-heart hands it took losing −66 / −62 on 35 / 37 boards.
    ///
    /// Off: `rebid_one_heart_one_spade` has no jump shift, so its `2♣` /
    /// `2♦` is 12–19+ and a 19-count that answers the fourth suit `3NT` is
    /// passed — the recurring loser of
    /// [`diamond_rebid_fourth_suit`][Self::diamond_rebid_fourth_suit].  The
    /// floor would pass the jump shift itself with a weak responder, so the
    /// answer table is not optional.  Off-switch
    /// `bba-gen --no-ns-heart-spade-jump-shift`
    /// (`scripts/ab-heart-spade-jump-shift.sh`).
    pub heart_spade_jump_shift: bool,

    // --- rebids/minor_jump_shift.rs
    /// Responder's answers to opener's `1m - 1M - 3x` jump shift (the extras
    /// ladder's 18+ game force) and opener's rebids over them
    ///
    /// **On by default (2026-11-07, naturalness — jdh8):** the repaired
    /// round 2 read non-inferior on both scorers in both cells (plain
    /// +0.0004 ±0.0016 / ±0.0020 IMPs/board, none / both), so the flip is a
    /// recorded trade-off accepting a worst-cell lower bound of −0.0016;
    /// authored natural answers that never pass a game force are the move
    /// toward established theory.  Off, the node is the floor's, which
    /// passes the jump shift on a weak hand and bids `3NT` on a singleton,
    /// and opener's `3NT` pass is the floor's too — the `6141cdb2` anchor's
    /// `3♦` cluster (321 boards, −1.90/bd).  On, `4m` (13+, 4+ support: a
    /// keycard ask follows), `4NT` (11+, 4+ in a major second suit), `4s`,
    /// the own-major rebid, `5m`, `3NT`; opener raises the major on 3+ and
    /// pulls `3NT` to `4m` on a 6-5.  Off-switch
    /// `bba-gen --no-ns-minor-jump-shift-answers`.
    pub minor_jump_shift_answers: bool,

    /// The slam rungs over [`minor_jump_shift_answers`][Self::minor_jump_shift_answers]
    /// (round 3 of the strong-jump-rebids lane; inert without it)
    ///
    /// **On by default (2026-11-07):** won 4/4 against BBA
    /// (`scripts/ab-strong-jump-rebids.sh` round 3, seed 1794063398144400977,
    /// 102,400 boards per cell, 28 fired), plain +0.0015 ±0.0011 / +0.0018
    /// ±0.0013 IMPs/board (none / both) with PD agreeing.  Opener's HCP at the jump shift runs 16–21 (median 18,
    /// 32% at 16–17), so on: responder's direct `6NT` and the `6NT` pull of
    /// opener's `3NT` both start at 14 HCP (32 on average, `docs/notrump-slam.md`
    /// wants 31); the `4m` raise and a minor second suit's `4s` start at 11
    /// points, not 13 (18 + 11 = 29, the minor census's 28–29); a flat 4333
    /// with 11–12 bids `3NT`, not the `4NT` major raise; opener asks keycards
    /// over responder's `3M` on 3+ support and 21+ points instead of raising,
    /// and opener's keycard ask over a raise carries the grand rung
    /// (`slam::grand_rkcb_rows`).  Opener passes responder's `6NT`.
    /// Off-switch `bba-gen --no-ns-minor-jump-shift-slam`.
    pub minor_jump_shift_slam: bool,

    // --- rebids/major_jump_rebid.rs
    /// Shape over strength on opener's `3M` jump rebid: a seven-card major
    /// jumps straight to `4M`, and a six-card major with a singleton pulls
    /// responder's `3NT` to `4M`
    ///
    /// **On by default (2026-11-07):** won 2/2 cells in self-play, plain
    /// +0.0018 / +0.0027 IMPs/board (none / both, 102,400 boards each, lower
    /// bounds above 0) with PD agreeing.  Off, a 7-card `1♥ - 1♠ - 3♥` is
    /// passed below game (100 boards) or corrected to `3NT` on responder's
    /// singleton and passed there (174 boards, −361 plain on the `6141cdb2`
    /// anchor; BBA bids `4♥` on the same hands).  Off-switch
    /// `bba-gen --no-ns-major-jump-rebid-shape`.
    pub major_jump_rebid_shape: bool,

    // --- rebids/spade_raise_ladder.rs
    /// Opener's spade raises after `1♣` / `1♦` / `1♥ - 1♠` move down a rung:
    /// `2♠` 12–14, `3♠` 15–16, `4♠` 17+ points (default 12–15 / 16–18 / 19+)
    ///
    /// **On by default (2026-11-08)** on non-inferiority: *Open work* item 9
    /// of `docs/bba-gap-campaign.md`, `scripts/ab-spade-raise-ladder.sh`
    /// round 2 (seed 1794073969209614479, 102,400 boards per cell, 87 / 91
    /// fired), plain +0.0007 ±0.0015 / +0.0013 ±0.0018 IMPs/board (none /
    /// both) with PD agreeing (+0.0008 / +0.0011).  BBA raises on ≤14 /
    /// 15–16 / 17+ of our points (89.9% of 38k sampled hands), and the
    /// double-dummy census over 5.4M raises puts the IMP optimum there.
    /// Hearts over `1m - 1♥` play the same ladder through their own cuts,
    /// [`Self::heart_raise_invite`] and [`Self::heart_raise_game`].  Off-switch
    /// `bba-gen --no-ns-spade-raise-ladder`.
    pub spade_raise_ladder: bool,

    /// Responder's `3♠` (`4♠` on 7+, RKCB on 14+) and `4♠` (RKCB on 12+)
    /// nodes after `1♣` / `1♦` / `1♥ - 1♠`, `-` and `(X)` tails, and `4♠`
    /// over their overcall of `3♠`
    ///
    /// Off by default: the second half of [`Self::spade_raise_ladder`]'s
    /// arm, split off to attribute its first A/B (none cell −0.0017 plain,
    /// the responder calls about −110 of the −175 IMPs).  Alone, over the
    /// old ranges, it read −0.0009 / −0.0013 plain (inconclusive): its slam
    /// asks (12+ over `4♠`, 14+ over `3♠`) are too high opposite 19+ and
    /// 16–18.  With the ranges it washed (−0.0003 / +0.0001).  Off, the minor
    /// lanes are the instinct floor's and `1♥ - 1♠ - 3♠` keeps
    /// `responder_after_spade_jump`.  On-switch
    /// `bba-gen --ns-spade-raise-answers`.
    pub spade_raise_answers: bool,

    /// Responder's points floor for `4NT` RKCB over opener's 15–16 `3♠`
    /// after `1x - 1♠`; below it, 7+ bids `4♠`
    ///
    /// Inert unless [`Self::spade_raise_answers`] is on.  **Default 14** (the
    /// first authoring).  Round 3 of `scripts/ab-spade-raise-ladder.sh`,
    /// bucketed in points, lost `4♠` vs the floor's `6♠` at 11–13 (−34 /
    /// −110 / −198 IMPs on 11 / 26 / 64 boards, none cell); round 4 swept
    /// {11, 12, 13} and every value LOST 2/2 (plain −0.0150 / −0.0083 /
    /// −0.0066 per accepted board, none cell), worse the lower the ask: the
    /// RKCB auctions we add lose too.  `bba-gen --ns-spade-raise-three-ask N`.
    pub spade_raise_three_ask: u8,

    /// Responder's points floor for `4NT` RKCB over opener's 17+ `4♠` after
    /// `1x - 1♠`; below it, pass
    ///
    /// Inert unless [`Self::spade_raise_answers`] is on.  **Default 12** (the
    /// first authoring).  Round 3, bucketed in points: passing lost to the
    /// floor's `6♠` at 10 / 11 (−114 / −914 on 173 / 328 boards, none cell)
    /// and won at 8 / 9 (+50 / +22); round 4 swept {10, 11} and both LOST
    /// 2/2 (plain −0.0096 / −0.0050, none cell): asking where we passed
    /// loses as much as passing did.  `bba-gen --ns-spade-raise-four-ask N`.
    pub spade_raise_four_ask: u8,

    /// `1♥ - 1♠ - 2♠`: responder's game moves down to 11+ points, or 10+
    /// with a fifth spade (default 12+)
    ///
    /// **On by default (2026-11-09)**: *Open work* item 9 (d) of
    /// `docs/bba-gap-campaign.md`, `scripts/ab-spade-raise-game.sh` round 2
    /// (seed 1794157576022267568, 409,600 `--filter-spade-raise` boards per
    /// cell, density 0.0946), plain +0.0017 ±0.0005 / +0.0046 ±0.0009 per
    /// accepted board (none / both), PD +0.0012 / +0.0035.  The book's `3♠`
    /// invite is accepted only on 14+ opposite a 12–14 raise.  The same gate
    /// after `1m - 1♠ - 2♠` measured a loss in round 1: the floor's invite
    /// there is better than game.  Off-switch
    /// `bba-gen --no-ns-spade-raise-game`.
    pub spade_raise_game: bool,

    /// Opener's splinter raise after `1x - 1♠`: a double jump in a new suit
    /// (`4♦` / `4♥` after `1♣`, `4♣` / `4♥` after `1♦`, `4♣` / `4♦` after
    /// `1♥`) on four spades, the `4♠` raise's points and a singleton or void
    /// holding at most this many HCP; responder asks keycards on points
    /// against the K/Q/J wasted there, a fifth spade worth two, else signs
    /// off in `4♠`, and the keycard tree bids `7♠` on all five keycards, the
    /// trump queen and the side kings (`rebids/major_raise_splinter.rs`)
    ///
    /// **Default `Some(4)`**, any singleton, since round 3 (2026-11-10,
    /// `scripts/ab-spade-raise-splinter.sh`, 409,600 filtered boards per
    /// cell): `Some(4)` wins 4/4 over the blind `4♠`, plain +0.0057 ±0.0016 /
    /// +0.0071 ±0.0020 per accepted board (none / both), PD +0.0057 /
    /// +0.0070, and wins 4/4 over `Some(1)`, plain +0.0018 ±0.0010 / +0.0020
    /// ±0.0012.  `Some(1)` is BBA's rule — a small singleton or a void, never
    /// a singleton K, rarely an A or Q (its 38k-hand probe) — and wins 4/4
    /// too, plain +0.0040 ±0.0012 / +0.0051 ±0.0015.  Rounds 1 and 2 (a loss,
    /// then non-inferior without a win) had a fit-blind gate and no grand
    /// rung; *Open work* item 9 (b) of `docs/bba-gap-campaign.md` holds the
    /// traces.  `None` raises to `4♠` as before; `bba-gen
    /// --ns-spade-raise-splinter off|N`.
    pub spade_raise_splinter: Option<u8>,

    /// Opener's splinter raise after `1m - 1♥`, the mirror of
    /// [`Self::spade_raise_splinter`]: `3♠` / `4♦` after `1♣`, `3♠` / `4♣`
    /// after `1♦` (BBA's book) on four hearts, the `4♥` raise's points and a
    /// singleton or void holding at most this many HCP; responder's gate and
    /// grand rung are the spade lane's (`rebids/major_raise_splinter.rs`)
    ///
    /// **Default `Some(4)`**, any singleton, since 2026-11-11
    /// (`scripts/ab-heart-raise-splinter.sh` round 1, seed
    /// 1794327526422590351, 409,600 `--filter-heart-raise` boards per cell,
    /// density 0.0835): wins 4/4 over the blind `4♥`, plain +0.0038 ±0.0014 /
    /// +0.0054 ±0.0017 per accepted board (none / both), PD +0.0038 /
    /// +0.0053.  *Open work* item 9 (b) of `docs/bba-gap-campaign.md`.
    /// `None` raises to `4♥` as before; `bba-gen --ns-heart-raise-splinter
    /// off|N`.
    pub heart_raise_splinter: Option<u8>,

    /// Points floor of opener's `3♥` raise after `1♣` / `1♦ - 1♥`; `2♥` is
    /// 12 up to it (**default 15**, the spade ladder's cut; 16 before
    /// 2026-11-10)
    ///
    /// **Default flipped 2026-11-10** with [`Self::heart_raise_game`] on
    /// non-inferiority, for one raise ladder in both majors, as
    /// [`Self::spade_raise_ladder`] shipped.  *Open work* item 9 (e) of
    /// `docs/bba-gap-campaign.md`,
    /// `scripts/ab-heart-raise-ladder.sh` (2026-11-10, vs BBA, 409,600
    /// `--filter-heart-raise` boards per cell, density 0.0837).  The spade
    /// ladder's pair, 15 with [`Self::heart_raise_game`] 17, read
    /// non-inferior with no win on two seeds vs the old 16 / 19: plain +0.0015 ±0.0023 / +0.0006
    /// ±0.0030 and +0.0018 ±0.0023 / +0.0027 ±0.0030 per accepted board
    /// (none / both), PD agreeing.  15 alone washed (−0.0007 / −0.0004):
    /// responder passes a 15–18 `3♥` where game makes opposite 17–18.
    /// Old ladder: `bba-gen --ns-heart-raise-invite 16
    /// --ns-heart-raise-game 19`.
    pub heart_raise_invite: u8,

    /// Points floor of opener's `4♥` raise after `1♣` / `1♦ - 1♥`; `3♥` is
    /// [`Self::heart_raise_invite`] up to it (**default 17**, the spade
    /// ladder's cut; 19 before 2026-11-10)
    ///
    /// Measured only together with the invite at 15; see there.
    /// `bba-gen --ns-heart-raise-game N`.
    pub heart_raise_game: u8,

    /// `1♠ - 1NT - 2♥`: responder bids `4♥` on four hearts and 10–12, and
    /// the `3♥` raise moves down to 8–9
    ///
    /// **On by default (2026-11-09)**: lane (b) of
    /// `docs/bba-gap-campaign.md`, `scripts/ab-forcing-notrump-heart-game.sh`
    /// round 2 vs BBA (seed 1794216015315708893, 409,600 boards per cell,
    /// 222 / 247 fired), plain +0.0010 ±0.0004 / +0.0021 ±0.0006, PD +0.0008
    /// / +0.0017 IMPs/board (none / both), win 4/4; round 1 agrees.  At
    /// anchor `ce114214` our `3♥` vs BBA's `4♥` was −403 plain per 409,600
    /// boards, opener's 11–12 passing an invite whose game makes 84% of the
    /// time.  Needs `forcing_notrump_heart_raise`.  Opener passes the game.
    /// The same move in spades (`4♠` on three) measured a wash in round 1 and
    /// is not built.  Off-switch `bba-gen --no-ns-forcing-notrump-heart-game`.
    pub forcing_notrump_heart_game: bool,

    /// `1♠ - 1NT - 2♥`: responder also bids `4♥` on five hearts and 9 HCP,
    /// which otherwise invite with `3♥`
    ///
    /// **Off by default (2026-11-09)**: a wash too rare to read.
    /// `scripts/ab-forcing-notrump-heart-game.sh` round 3 vs BBA (seed
    /// 1794229005590113046, 409,600 boards per cell) fired on 2 / 3 boards,
    /// plain −7 / +1 IMPs, PD −11 / −5 (none / both), non-inferior by size
    /// alone.  The anchor's 12 losing rows (BBA's `4♥` vs our pass at
    /// `ce114214`) are already answered by the 8–9 invite.  Needs
    /// `forcing_notrump_heart_game`.
    /// `bba-gen --ns-forcing-notrump-heart-game-five`.
    pub forcing_notrump_heart_game_five: bool,
}

impl Default for RebidKnobs {
    fn default() -> Self {
        Self {
            balanced_1nt_rebid: true,
            unbalanced_1nt_rebid: true,
            one_diamond_two_clubs: false,
            passed_hand_major_pass: Some(14),
            odwrotka: false,
            major_rebid_tails: true,
            fourth_suit_forcing: true,
            nt_invite_hcp: true,
            meckstroth_adjunct: false,
            meckstroth_minor_jumps: false,
            forcing_nt_two_suiter: true,
            forcing_nt_six_four_hearts: true,
            semiforcing_notrump: true,
            forcing_nt_reverse_heart_game: false,
            forcing_nt_reverse_five_hearts: true,
            forcing_nt_reverse_hcp_floor: true,
            forcing_nt_jump_shifts: true,
            xyz_invite_judgment: true,
            xyz_second_major_first: true,
            xyz_invite_spade_preference: true,
            xyz_weak_spade_preference: true,
            xyz_notrump_invite_floor: 11,
            xyz_notrump_accept: 13,
            xyz_minor_slam: true,
            new_minor_forcing: false,
            strong_two_positive: true,
            strong_two_grand: true,
            strong_two_positive_notrump: true,
            forcing_notrump_suit_invite: true,
            forcing_notrump_doubleton_raise: true,
            forcing_notrump_heart_raise: true,
            two_over_one_side_suit_first: true,
            two_over_one_reverse_extras: true,
            two_over_one_six_four_hearts: true,
            two_over_one_quantitative: true,
            two_over_one_opener_invite: true,
            two_over_one_reverse_quantitative: true,
            two_over_one_minor_raise_keycard: true,
            one_club_one_diamond_two_notrump_first: true,
            minor_jump_notrump: true,
            minor_jump_notrump_slam_try: Some(9),
            heart_rebid_invite_accept: true,
            heart_rebid_misfit_pass: true,
            heart_rebid_spade_rebid: true,
            minor_rebid_four_card_raise: true,
            spade_jump_rebid_invite: true,
            heart_rebid_keycard: true,
            diamond_rebid_fourth_suit: true,
            fourth_suit_keycard: false,
            heart_spade_jump_shift: true,
            minor_jump_shift_answers: true,
            minor_jump_shift_slam: true,
            major_jump_rebid_shape: true,
            spade_raise_ladder: true,
            spade_raise_answers: false,
            spade_raise_three_ask: 14,
            spade_raise_four_ask: 12,
            spade_raise_game: true,
            spade_raise_splinter: Some(4),
            heart_raise_splinter: Some(4),
            heart_raise_invite: 15,
            heart_raise_game: 17,
            forcing_notrump_heart_game: true,
            forcing_notrump_heart_game_five: false,
        }
    }
}

/// The game-forcing book's build-time knobs
///
/// All three gate a *whole table* past round two of a two-over-one auction, and
/// all three trade against the floor rather than against another agreement: off
/// means the node falls through, not that a different rule fires.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GameForceKnobs {
    // --- game_force/backstop.rs
    /// Re-register the retired wildcard game backstop over uncovered nodes
    ///
    /// **Off by default**: every 2/1 continuation the three authored rounds do
    /// not cover falls through to the floor rather than to this table's three
    /// crude rules.
    ///
    /// The backstop was authored against the deterministic `instinct()` ladder;
    /// the floor became the BBA-distilled net on 2026-07-19, and the table
    /// stopped earning its keep.  Deleting it measures **+0.0117/+0.0142 plain,
    /// +0.0132/+0.0160 PD** IMPs/board NV/vul vs BBA (409,600×2, all CI>0)
    /// *paired with*
    /// [`DecisionProfile::two_over_one_force`][crate::bidding::context::DecisionProfile::two_over_one_force],
    /// which restores by rule the game force this node used to hold by
    /// omission.  On alone the deletion is worth only +0.005, because the floor
    /// then abandons partner's 2/1 on 24% of the boards it touches.
    ///
    /// Deleting it also cured a replay-sampler starvation: the table is
    /// *partial*, so every call it does not name sat at −∞ while its
    /// unconditional 3NT kept the node's best finite, and the gate rejected
    /// those calls for every hand (`sample_layouts_replay` returned 0%).  With
    /// no node the floor answers, `authored_at` is false, and the gate
    /// abstains.  Kept as a knob so the table can be re-measured if the floor
    /// changes again.
    pub game_backstop: bool,
    // --- game_force/opener_third.rs
    /// Author opener's third call after responder sets trump at `1M - 2r - R - 3M`
    ///
    /// **On by default** — but see the caveat, it is a deletion candidate
    /// blocked on a floor capability, not a settled node.
    ///
    /// Two rules — 4NT RKCB on `points(15..)`, else an unconditional `4M` — the
    /// retired game backstop's signature: a raw point threshold, no shape or
    /// control term, and every cue-bid and five-level call at −∞ at depth 4.
    ///
    /// Deleting it *measures* **+0.437/+0.527 plain, +0.524/+0.637 PD** IMPs
    /// per divergent board NV/vul (`ab-major-continuations`, 2,000,000 boards
    /// per arm per vulnerability, seed 1784484826, 971 divergent = 0.05%) —
    /// +0.0002/+0.0003 per board, the same sign on all four arms.
    ///
    /// **It is not shipped anyway.** With the node gone the floor never asks
    /// keycards here at all: it signs off in `4M` on a 26-count opposite a
    /// game-forcing two-over-one, so slam becomes unreachable at this node.
    /// That is the backstop lesson again — deleting a node deletes the
    /// invariant it held by omission, and here the invariant is "opener can
    /// still try for slam". A +0.0003 IMPs/board gain does not buy a total
    /// capability loss.
    ///
    /// The architecturally correct fix, if this is ever resumed, is the
    /// [`DecisionProfile::two_over_one_force`][crate::bidding::context::DecisionProfile::two_over_one_force]
    /// pattern: delete the node *and* teach `instinct()` to ask keycards on a
    /// controls-and-fit test at an agreed-trump game force, which should beat
    /// both arms. Only the raw point threshold is obviously wrong; the ask
    /// itself is load-bearing.
    ///
    /// The RKCB answer rows (`slam::rkcb_rows`) are independent of this knob.
    pub opener_third: bool,
    // --- game_force/second_suit.rs
    /// Author opener's third call after responder raises opener's second suit
    ///
    /// **On by default** — shipped (+0.0012 plain / +0.0014 PD NV, +0.0015 /
    /// +0.0018 vul IMPs/board vs BBA).  `1M - 2r - 2x - 3x` gets an opener
    /// rebid (RKCB on extras, else sign off) instead of falling through to the
    /// floor (it fell to the game backstop until that was deleted).
    ///
    /// The `points(15..)` ask is the measured optimum (2026-10-05, CHANGELOG):
    /// 17 and 18 lose on every lane but the reverse, because opener's sign-off
    /// leaves a 16+ responder to the floor, which passes `4M`; responder's own
    /// `4NT` over the sign-off on 16+ is a wash that fires on 0.003% of boards.
    pub second_suit_agreement: bool,
    // --- game_force/heart_raise.rs
    /// Agree hearts at `1♠ - 2♥ - 3♥`: responder's keycard ask from this many
    /// points, else `4♥`
    ///
    /// **Off by default (`None`) — measurement owed**
    /// (`scripts/ab-heart-raise-keycard.sh`).  Off, responder's table has no
    /// heart call facing the raise: it bids `3♠` on three spades or the
    /// no-fit notrump ladder, and the node scores −1.6 to −1.9 plain IMPs per
    /// board reached against BBA (640–674 boards per 3,276,800, the
    /// `ab-results/two-over-one-opener-invite` on-arm), mostly slams and
    /// grands BBA stays out of.  On, the node is `4NT` RKCB on `Some(n)`+
    /// points and `4♥` below; opener asks over the sign-off on 17+.
    pub heart_raise_keycard: Option<u8>,
}

impl Default for GameForceKnobs {
    fn default() -> Self {
        Self {
            game_backstop: false,
            opener_third: true,
            second_suit_agreement: true,
            heart_raise_keycard: None,
        }
    }
}

/// The deterministic floor's build-time knobs
///
/// The floor's *other* knobs are read while it classifies and live in
/// `InstinctProfile` alongside the rest of the decision half; these are read
/// inside [`instinct`][crate::bidding::instinct()]'s table builder, so they
/// are baked into the ladder that comes back.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InstinctKnobs {
    /// Author the competitive long-suit rebid
    pub competitive_rebid: bool,
    /// Author opener's balanced-18-19 notrump actions in a contested auction
    pub reopening_notrump: bool,
    /// Author the doubler's runout after their redoubled penalty double
    ///
    /// `(1NT) X (XX) - -`: a doubler with a five-plus-card suit escapes the
    /// redoubled `1NTxx`.  Measured and shipped default-on in June 2026
    /// (`c1545636`) when the ladder was the floor.  **Inert under the shipped
    /// net floor unless
    /// [`xx_runout_rails`][crate::bidding::instinct::InstinctProfile::xx_runout_rails]
    /// is on:** the node is not a forced rail, so the v6 net answers there
    /// and this rule is never consulted.  It still gates the rule for the
    /// instinct-floored system and, with the rail on, the rail's doubler arm.
    pub doubler_xx_runout: bool,
    /// Author responder's runout from opener's doubled minor rebid
    ///
    /// `1M - 1NT - 2m (X)`: their double is for penalty behind a minor that
    /// may be three cards long.  Responder gives preference to `2M` on two or
    /// more cards, runs to a long suit of their own when short in the major,
    /// jumps to `3M` on the three-card limit raise, and sits on five of the
    /// minor; opener passes the runout and accepts the limit raise on 14+
    /// points.  Off, the ladder passes the double out on every hand.
    /// **Inert under the shipped net floor:** the node is contested, so the
    /// net answers there.  Default on since 2026-12-02: won 4/4 on the ladder
    /// arm against BBA (`scripts/ab-doubled-rebid-runout.sh`).
    pub doubled_rebid_runout: bool,
}

impl Default for InstinctKnobs {
    fn default() -> Self {
        Self {
            competitive_rebid: true,
            reopening_notrump: true,
            doubler_xx_runout: true,
            doubled_rebid_runout: true,
        }
    }
}

/// What the opponents' disclosed methods say — facts about **them**, not
/// choices of ours
///
/// Every area of [`Agreements`] is something the partnership *chose*; fields
/// here are set from the opponents' declaration (their convention card, their
/// alerts) and default to *undeclared*, under which every reading falls back
/// to natural.  A harness that knows its opponent derives them — `bba-gen`'s
/// `their_2c_landy` reads the declared conventions with one documented
/// behavior correction — and a bidder facing an unknown field leaves them
/// alone.  Putting a fact about the opponents into our own knob space was the
/// original sin of `competition.defense_2c_landy` (deleted 2026-08-14, the
/// day after it shipped); this channel is its replacement.
///
/// Lives in [`DecisionProfile`] rather than as an [`Agreements`] area: the
/// book reads it while building (`1NT (2♣)` routing) **and** the reading walk
/// consults it while classifying (what their `2♣` *means*), and the house
/// rule for dual-read settings is one home — the classify profile — with the
/// book reading it from there.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct TheirDisclosures {
    /// Their `2♣` overcall of our `1NT` shows **both majors** (the
    /// Landy / Multi-Landy family)
    ///
    /// Routes `1NT (2♣)` to the counter-defense instead of the systems-on
    /// rebase, and reads their `2♣` as **4-4+ in the majors with no strength
    /// claim** — which is what the live reader publishes
    /// (`probe-decision … "1NT (2♣) X (2♥) - -"` prints `♥ 4..13 ♠ 4..13,
    /// hcp 0..37`).
    ///
    /// *Which* counter it routes to is a separate question, answered by the
    /// `defense_2c_landy_*` knobs and settled at build time in
    /// `competition::lebensohl::lebensohl_package`: the shipped default since
    /// 2026-08-15 is the N1j BBA-ladder hybrid
    /// ([`CompetitionKnobs::defense_2c_landy_bba`]), with the legacy
    /// cue/transfer stack (that knob off, plus its own sub-knobs) as the other
    /// arm.  The values `X` and the weak natural `2♦` are common to both;
    /// nothing else is, so this comment deliberately does not describe a
    /// table.  Undeclared (`false`)
    /// keeps systems-on, which is right over a *natural* `2♣`: it steals no
    /// room, so every transfer and relay still sits above it, while against
    /// a both-majors overcall it would keep the one useless call (Stayman,
    /// as the stolen `X`) and turn the Jacoby transfers into bids of *their*
    /// suits.
    ///
    /// Measured 2026-08-14 vs the EPBot 2/1 reference (whose `2♣` **is**
    /// Landy in behavior, its own card notwithstanding): plain wash + PD
    /// CI-clear +0.0032/+0.0043 NV/vul, 76.8k bd/arm/vul — the first A/B
    /// lost every cell on unauthored opener answers.  See
    /// `docs/one-notrump-competitive.md`.
    pub two_clubs_landy: bool,
    /// Their `2♦` overcall of our `1NT` is a **Multi** — a single six-card
    /// major, unknown which (Woolsey Multi-Landy; the 2/1 reference bids
    /// `hcp 9-18`, median 13, and its advancer answers `2♥` weak / `2♠`
    /// invitational pass-or-correct)
    ///
    /// Routes `1NT (2♦)` to the Multi table (campaign package N4, see
    /// `docs/one-notrump-competitive.md`): the Transfer-Lebensohl leg keeps
    /// its Stayman/Smolen/Jacoby/Leaping-Michaels calls, but every gate that
    /// named *diamonds* — the cooperative double, the `3NT` stopper, the
    /// relay shape, the clubs-transfer completion — is re-keyed, `X` becomes
    /// invitational-plus values (`hcp 8+`), the `2NT` relay adds a natural
    /// `3♦` sign-off, and opener answers the double by sitting over their
    /// pass and doubling their pass-or-correct major with four trumps.
    /// Undeclared (`false`) keeps the natural-diamonds leg, byte-identical.
    ///
    /// Sound only when their `2♦` is a Multi: against a natural `2♦` the
    /// diamond-keyed leg is right, so this must never be inferred from a
    /// silent card — `bba-gen`'s `their_2d_multi` derives it from an explicit
    /// `Multi-Landy` row and otherwise leaves it undeclared until N4 ships.
    pub two_diamonds_multi: bool,
}

/// Everything the partnership has agreed to play
///
/// Constructed once per build and threaded down by reference. Cloning is cheap
/// but pointless: the whole design is that one capture serves a whole build.
///
/// One field per area of the system, plus `decision` for the settings read while
/// classifying rather than while building.  That last split is by *when* a
/// value is read, not by what it means — a build-time area and `decision` are
/// equally "what we agreed" — so it buys the `Partnership` a small `Copy` snapshot
/// to pin and nothing else.  The opponents' disclosures
/// ([`TheirDisclosures`]) ride `decision.their`: both the book and the
/// reading walk consult them.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Agreements {
    /// The classify-time settings, pinned into the partnership at `System::bind`
    pub decision: DecisionProfile,
    /// What we play when they contest our auction
    pub competition: CompetitionKnobs,
    /// What we play when they open the auction
    pub defense: DefenseKnobs,
    /// What we play after our notrump openings and rebids
    pub notrump: NotrumpKnobs,
    /// What we open, and how partner answers a weak two
    pub opening: OpeningKnobs,
    /// How partner answers our one-level opening, and how the raises continue
    pub response: ResponseKnobs,
    /// What opener rebids, and the checkback machinery over it
    pub rebid: RebidKnobs,
    /// Which continuations the game-forcing auction authors past round two
    pub game_force: GameForceKnobs,
    /// Which rules the deterministic floor's ladder authors
    pub instinct: InstinctKnobs,
}

impl Default for Agreements {
    /// The shipped system — what `american_default()` plays
    fn default() -> Self {
        Self {
            decision: DecisionProfile::default(),
            competition: CompetitionKnobs::default(),
            defense: DefenseKnobs::default(),
            notrump: NotrumpKnobs::default(),
            opening: OpeningKnobs::default(),
            response: ResponseKnobs::default(),
            rebid: RebidKnobs::default(),
            game_force: GameForceKnobs::default(),
            instinct: InstinctKnobs::default(),
        }
    }
}

/// The named profiles of the system (`docs/system-variants.md`,
/// `docs/bws-2017.md`)
///
/// A variant is an `Agreements` value, not a second factory: `advanced` is
/// the shipped default under its IntoBridge name, `basic` the same system
/// with the gadget layer switched to each knob's natural *authored* state,
/// `bws` the same system on Bridge World Standard 2017's agreements.
/// An unauthored off-state falls to the floor, which is not "natural", so a
/// hole (Puppet vs a natural `1NT - 3m`, the 1NT runout family) stays as
/// shipped and is recorded in the document, not flipped here.
impl Agreements {
    /// The champion: every convention that measured a win, i.e. [`Default`]
    #[must_use]
    pub fn advanced() -> Self {
        Self::default()
    }

    /// A beginner's system played by an ace: 2/1 with the gadget layer off,
    /// every other call natural, the same floor and judgement as `advanced`
    ///
    /// Measured 2026-10-14 (`docs/system-variants.md` §5a): the simple card
    /// trails the champion by ~0.02 IMPs/board plain, while the judgement
    /// engine under either card is worth fifteen times that.
    ///
    /// Stayman (8+), transfers, Texas, Jacoby 2NT, splinters, inverted minors,
    /// XYZ, Jordan 2NT, support doubles, limit-raise acceptance,
    /// Ogust, negative and takeout doubles, cue raises, Michaels and the
    /// unusual 2NT, RKCB, `2♣` with `2♦` waiting, the lead-directing double
    /// of their Stayman all stay; the alert set is
    /// pinned by `basic_alert_set_is_the_whitelist`, and
    /// `basic_differs_from_default_only_on_the_listed_fields` pins the flips.
    #[must_use]
    pub fn basic() -> Self {
        let mut a = Self::default();
        // Lebensohl stays plain: `Off` is a floor hole, not a natural table.
        a.competition.lebensohl_style = LebensohlStyle::Plain;
        a.defense.advance_sohl_style = LebensohlStyle::Plain;
        // The 1NT gadget layer: Stayman promises a major, transfers complete,
        // no slam tries, splinters or two-suited relays over it.
        a.decision.reading.garbage_stayman = false;
        a.decision.reading.crawling_stayman = false;
        a.decision.transfer_gf_majors = false;
        a.decision.transfer_gf_hearts = false;
        a.notrump.stayman_both_majors = false;
        a.notrump.stayman_cue_continuation = false;
        a.notrump.stayman_minor_slam_try = false;
        a.notrump.transfer_longer_major = false;
        a.notrump.invitational_5card_majors = false;
        a.notrump.diamond_splinter = false;
        a.notrump.minor_transfer_slam_try = None;
        a.notrump.transfer_slam_try = false;
        a.notrump.texas_slam_drive = false;
        a.competition.competition_over_stayman = false;
        a.competition.competition_over_minor_transfer = false;
        a.competition.competition_over_diamond_transfer = false;
        // Their Multi and Landy: the natural legs, no slam machinery.
        a.competition.multi_kokish_kraft = false;
        a.competition.multi_minor_slam_try = None;
        a.competition.landy_minor_slam_answer = false;
        // Intermediate structure.  XYZ, Jordan 2NT, support doubles and the
        // limit-raise acceptance ladder stay (standard modern bidding, jdh8
        // 2026-10-14), as do `splinter_doubled` and `second_suit_agreement`:
        // each exists to stop a fall-through to the floor, not to add a gadget.
        a.response.two_over_one_fit = false;
        a.response.major_choice_of_games = false;
        a.rebid.forcing_nt_two_suiter = false;
        // Advance structure beyond a first course.
        a.defense.leaping_michaels_enabled = false;
        a.defense.responsive_takeout_enabled = false;
        a.defense.responsive_overcall_enabled = false;
        a.defense.rich_advance_double_enabled = false;
        a.defense.longest_first_advance_enabled = false;
        a.defense.advance_minor_jump_enabled = false;
        a.defense.advance_2nt_continuation_enabled = false;
        // The DONT-style rescue after `(1NT) X (XX)` (shipped 2026-10-21):
        // a gadget, so basic keeps the floor's runouts there, as before.
        a.defense.xx_dont_runout = false;
        // The doubled Stayman after our `1NT` overcall follows its opening
        // twin, `competition_over_stayman`.
        a.defense.nt_overcall_stayman_doubled = false;
        // Passed-hand gadgets.  Opener's jump shift over the forcing 1NT
        // stays natural and strong (`forcing_nt_jump_shifts` on, Meckstroth
        // off is already the default).
        a.response.drury = false;
        a.response.drury_splinters = false;
        a
    }

    /// Bridge World Standard 2017, as far as the authored book reaches
    /// (`docs/bws-2017.md`)
    ///
    /// [`Default`] with every knob moved to the state BWS prescribes, where
    /// that state is authored.  The default is the *measured* card and BWS
    /// the *polled* one, so most flips here undo a measured verdict: the
    /// preset prices expert consensus, it is not a claim to beat `advanced`.
    /// What BWS states and no knob can say (0314 keycard replies, `4♦`/`4♥`
    /// Texas with Gerber, Kokish `2♥`, the feature ask over a weak two, XYZ
    /// confined to the `1NT` rebid) stays as shipped and is listed in the
    /// document; numeric ranges are untouched.  Section numbers are BWS's.
    /// `bws_differs_from_default_only_on_the_listed_fields` pins the flips.
    #[must_use]
    pub fn bws() -> Self {
        let mut a = Self::default();
        // IV.F(d): opener answers Stayman `2♦`/`2♥`/`2♠` only, hearts with
        // both majors; no `2NT` or `3M` maximum jumps.
        a.notrump.stayman_both_majors = false;
        a.notrump.stayman_5card_max = false;
        // V.C(m): over their double of a transfer opener accepts on three,
        // redoubles on the doubled suit, and superaccepts "as had intervenor
        // passed", which presumes the uncontested superaccept.
        a.notrump.transfer_super_accept = true;
        a.competition.competition_over_transfer = true;
        // IV.D: a positive to `2♣` needs a strong suit or notrump shape.
        a.response.strong_two_loose_positive = false;
        // IV.G(a): the `1NT` response to a major is semiforcing.
        a.rebid.semiforcing_notrump = true;
        // V.C(a)-(c): over their overcall of our `1NT`, a negative double,
        // plain lebensohl and forcing three-level suits.
        a.competition.lebensohl_style = LebensohlStyle::Plain;
        a.competition.double_style = DoubleStyle::Takeout;
        // V.D, V.E: negative doubles through `3♠`.
        a.competition.high_overcall_responses = true;
        // V.A: over their double of our weak two a strength redouble and
        // forcing new suits, over their overcall a forcing `2NT`.
        a.competition.weak_two_competition = true;
        // VI.A: against their `1NT`, double = a four-card major and a longer
        // minor, `2♣` majors, `2♦` one major, `2M` that major and a minor,
        // `2NT` minors at any strength.
        a.decision.reading.notrump_defense = super::american::NotrumpDefense::Woolsey;
        a.defense.woolsey_wide_unusual_2nt = true;
        // VI.A: a double of their Stayman or transfer shows the suit doubled
        // (the Stayman half is the crate default), a bid of the suit a
        // transfer shows is takeout.
        a.defense.transfer_defense_enabled = true;
        // VI.F: lebensohl advances of a takeout double of their weak two.
        a.defense.advance_sohl_style = LebensohlStyle::Plain;
        a
    }
}

#[cfg(test)]
mod tests;
