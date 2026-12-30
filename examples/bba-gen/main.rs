//! AI-bidder **Side-track S.1** — the external eval anchor, *generation* half.
//!
//! Bids a duplicate A/B match of our deterministic [`american`] floor against
//! **BBA's own 2/1 Game Force card**, driven natively through EPBot's C ABI
//! (`libEPBot.so`, no Wine).  Each board is bid twice — our pair North/South at
//! table A, East/West at table B — and the two auctions are written out as a
//! `Dump` of [`Board`]s.  **No double-dummy, no scoring**: the EPBot bidding is
//! single-threaded by design (a fresh native bot per decision, FFI thread-safety
//! not assumed), so this half is CPU-light and latency-bound — run it on one
//! thread alongside a saturating self-play sweep, and hand the boards to
//! [`bba-score`](../bba-score/main.rs) for the parallel DD scoring.  Caching the
//! boards also lets a tuning loop re-score them many ways (plain vs PD) without
//! paying the slow FFI bidding again.
//!
//! To use every core anyway, parallelize across **processes** (not threads — the
//! FFI is thread-unsafe): `scripts/bba-gen-parallel.sh` runs one shard per core
//! with a distinct `--seed`, and `bba-score` merges the shard files back into one
//! match.  Each process gets its own address space, `.so`, and thread-locals, so
//! there is no shared state to race on.
//!
//! ```text
//! # pipe the whole match through in one line (today's one-shot behaviour)
//! cargo run --release --features serde --example bba-gen -- --count 1000 \
//!   | cargo run --release --features serde --example bba-score
//! # or cache the boards, then score them several ways
//! cargo run --release --features serde --example bba-gen -- --count 6000 \
//!   --isolate-defense -o boards.json
//! cargo run --release --features serde --example bba-score -- boards.json --score pd
//! ```
//!
//! EPBot ships in the `vendor/bba` git submodule; `git submodule update --init
//! vendor/bba` resolves the default library path, or point `BBA_LIB` elsewhere.
//! `--our-system <index>` swaps our side for a *second* EPBot card (BBA-vs-BBA).

use clap::Parser;
use contract_bridge::deck::full_deal;
use contract_bridge::{AbsoluteVulnerability, Seat};
use pons::bidding::Bidder;
use pons::bidding::agreements::Agreements;
use pons::bidding::american::DoubleShape;
use rand::SeedableRng;
use rand::rngs::StdRng;
use std::ffi::{CString, c_int};

#[path = "../common/mod.rs"]
#[allow(dead_code)]
mod common;
use common::filters::Filter;
use common::oracle::{BbaOracle, DEFAULT_LIB, EpbotCard, SYSTEM_2_OVER_1, bid_out, load_bbsa};
use common::{
    Board, Dump, NtDefenseArg, ReadingScopeArg, XxMajorFirstArg, blinded, deviant_floor,
    european_minors_opponents, floor_card, opening_1nt, seat_floor, seat_floor_vs,
};

/// Bid our 2/1 floor against BBA's 2/1 and write the boards (the generation half
/// of the A/B duplicate match; `bba-score` scores them)
#[derive(Parser)]
struct Args {
    /// Number of boards in the match (dealer rotates per board)
    #[arg(short, long, default_value = "200")]
    count: usize,

    /// Write the bid boards as JSON here; default is stdout (pipe into
    /// `bba-score`, or save to re-score many ways without re-bidding)
    #[arg(short, long)]
    output: Option<String>,

    /// Print the files whose bytes decide a run, one `role path` per line,
    /// and exit without bidding: `exe` (the image this code was mapped from),
    /// `lib` (the EPBot library) and one `weights` per `PONS_FLOOR_WEIGHTS`
    /// blob.  `scripts/ab-lib.sh` fingerprints each A/B arm by them.
    #[arg(long)]
    provenance: bool,

    /// Check that FILE is a complete shard and exit without bidding: it must
    /// parse, hold exactly `--count` boards and, if `--seed` is given, have
    /// been dealt from that seed.  Exits non-zero otherwise.  The shard check
    /// `scripts/bba-gen-parallel.sh --verify` runs on every shard of an arm.
    #[arg(long, value_name = "FILE")]
    verify: Option<String>,

    /// Vulnerability the boards are bid at: none, ns, ew, both
    #[arg(short, long, default_value = "none")]
    vulnerability: AbsoluteVulnerability,

    /// EPBot system index for *their* side (0 = 2/1 Game Force, 2 = WJ)
    #[arg(short, long, default_value_t = SYSTEM_2_OVER_1)]
    system: c_int,

    /// Drive *our* side with EPBot at this system index too (BBA-vs-BBA
    /// experiment); unset = our authored `american` floor
    #[arg(long)]
    our_system: Option<c_int>,

    /// Which of our authored systems to seat: `american` (default), the
    /// deterministic `american-instinct` pre-swap baseline, `bba-constructive`
    /// (`american` with the BBA net flooring the constructive book too),
    /// `neural-v3` (the restrictive disclosable distilled floor; requires the
    /// `neural-floor` feature), the explicit `american-v6` alias of the
    /// shipped default, `american-v8` (the v6 net's inputs plus the
    /// artificial block), or `american-file` (a logit mean over the v6 blobs
    /// in `PONS_FLOOR_WEIGHTS`, the floor sweep's arm). Ignored when `--our-system` selects
    /// an EPBot card.
    #[arg(long, default_value = "american")]
    our_floor: String,

    /// Tell our net the card the **opponents actually hold**, instead of our own
    ///
    /// Phase 2a of docs/declarative-rows.md.  Off (the default) our partnership is
    /// built by `american()`, whose `Config::symmetric` declares that
    /// the opposition plays our card — against EPBot, simply false.  On, the
    /// opponents' half of the config is read back off their own bot
    /// (`BbaOracle::card`), so this is a **bidding change**: it moves the net's
    /// inputs on every board and wants a full A/B, not a spot check.
    ///
    /// Books are untouched either way — this is the floor channel alone.
    /// Requires `--our-floor american` (the one with a net to declare to).
    /// With `--their-floor` the opponents are a pons book, so their card is the
    /// one that name generates; the `--their-dial`/`--their-*` perturbations
    /// are refused, since no card row expresses them.
    #[arg(long)]
    declare_opponents: bool,

    /// Read the opponents' calls off **their** books, not ours — the reading
    /// half of a declared opponent (`Partnership::with_opponents`, rows Phase 2b)
    ///
    /// The reader's twin of `--declare-opponents`, and deliberately separate:
    /// that one moves the net's card inputs, this one moves the deterministic
    /// reading of their alerted calls and passes.  Requires `--their-floor` —
    /// a pons book is the only opponent we have books *for*, so this cannot be
    /// run against EPBot.
    ///
    /// Asymmetric on purpose: only our side reads better, so a paired A/B
    /// attributes its IMPs to our decisions alone.
    #[arg(long)]
    declare_their_book: bool,

    /// Let both pons partnerships read the other's books and pinned profile
    ///
    /// The reciprocal form of `--declare-their-book`, for an honest mixed-card
    /// self-play table. Requires `--their-floor`; external bots have no pons
    /// book to attach.
    #[arg(long, requires = "their_floor", conflicts_with = "declare_their_book")]
    declare_books_mutually: bool,

    /// Seat a **pons** book as the opponents instead of EPBot — the deviation
    /// panel's B/C axes (docs/deviation-panel.md).  Takes the same names as
    /// `--our-floor`; the `--their-dial` / `--their-overcall-four-card` /
    /// `--their-offshape-1nt` / `--their-wild-weak-two` knobs then perturb
    /// *that* book only, simulating a natural bidder who deviates from our
    /// card.  Mutually exclusive with `--isolate-*` and `--our-system`.
    #[arg(long, value_name = "NAME")]
    their_floor: Option<String>,

    /// Antisymmetric strength dial for `--their-floor`: their openings and
    /// overcalls are this many points lighter, their responses and advances
    /// the same amount heavier (pair calibration preserved).  0 = off.
    #[arg(long, default_value_t = 0, value_name = "POINTS")]
    their_dial: u8,

    /// `--their-floor` overcalls on a good four-card suit
    #[arg(long)]
    their_overcall_four_card: bool,

    /// `--their-floor` opens 1NT off-shape
    #[arg(long)]
    their_offshape_1nt: bool,

    /// `--their-floor` opens undisciplined (five-card, wide-range) weak twos
    #[arg(long)]
    their_wild_weak_two: bool,

    /// The opponent seat's **own** `--ns-*` flags, as one quoted string, e.g.
    /// `--their-ns "--no-ns-garbage-stayman"`
    ///
    /// Parsed as a second `bba-gen` command line and applied with the same
    /// `arm_knobs` that arms ours, so the whole `--ns-*` surface is available
    /// to the opposing seat without a mirrored flag per knob.  Requires
    /// `--their-floor` (only a pons book has knobs), and the opponent's card is
    /// read under these, so `--declare-opponents` discloses what they really
    /// play.
    #[arg(long, value_name = "FLAGS", allow_hyphen_values = true)]
    their_ns: Option<String>,

    /// Declare the opponents as playing *this* command line rather than what
    /// `--their-ns` actually gives them — the wrong-declared arm
    ///
    /// Separates "reading them correctly helps" from "reading them as anything
    /// other than ourselves helps": their book is unchanged, only the card our
    /// net is handed moves.  Requires `--declare-opponents`.
    #[arg(long, value_name = "FLAGS", allow_hyphen_values = true)]
    declare_as: Option<String>,

    /// Blank the two opponent seats' readings on **our** side — the `blind`
    /// arm of the deviation panel.  The paired `seen − blind` score is what
    /// reading their calls is worth against one perturbed opponent.
    #[arg(long)]
    ns_blind_opponent_reading: bool,

    /// Force a named BBA convention on/off on *our* side (repeatable), e.g.
    /// `--our-conv "Rubensohl after 1m=1"`.  Only meaningful with `--our-system`.
    #[arg(long = "our-conv", value_parser = parse_override, value_name = "NAME=0|1")]
    our_conv: Vec<(CString, c_int)>,

    /// Force a named BBA convention on/off on *their* side (repeatable), e.g.
    /// `--their-conv "Rubensohl after 1m=0"`.  Pair with `--our-conv` to isolate
    /// one toggle in a BBA-vs-BBA A/B.
    #[arg(long = "their-conv", value_parser = parse_override, value_name = "NAME=0|1")]
    their_conv: Vec<(CString, c_int)>,

    /// Load a full `.bbsa` convention card for *our* side (implies
    /// `--our-system` from the card's `System type` header); `--our-conv`
    /// singles apply on top.  E.g. BEN's declared card
    /// `vendor/ben/BEN-21GF.bbsa`.
    #[arg(long = "our-card", value_name = "FILE.bbsa")]
    our_card: Option<String>,

    /// Load a full `.bbsa` convention card for *their* side; its `System type`
    /// must match `--system`, and `--their-conv` singles apply on top.  Use
    /// `--their-card vendor/ben/BEN-21GF.bbsa` so the exploit guard plays
    /// BEN's declared system rather than stock BBA defaults.
    #[arg(long = "their-card", value_name = "FILE.bbsa")]
    their_card: Option<String>,

    /// Declare *our* system to the BBA seats, so they read our calls correctly:
    /// `off`, `generated`, or a `FILE.bbsa` path.
    ///
    /// `generated` builds the card from the live system — `--our-floor`'s system
    /// read through every `--ns-*` knob this run set — so an arm that flips a
    /// knob discloses what it actually plays (see [`pons::bidding::card`]).  A
    /// path discloses that file verbatim instead; `--disclose-conv` singles
    /// apply on top of either.
    ///
    /// Not to be confused with `--our-card`, which configures a *separate* BBA
    /// oracle to play our side in a BBA-vs-BBA A/B.  This one leaves our side as
    /// pons and changes only what BBA believes pons plays, via the per-seat
    /// convention setters on the seats we occupy.
    ///
    /// `generated` by default: a BBA that takes us for a BBA misreads our
    /// conventions, and a gap measured that way is partly its confusion rather
    /// than our bidding.  It costs IMPs — BBA defends better when it knows what
    /// our calls mean — which is the price of a fair fight, not a regression.
    /// Pass `off` to reproduce the blind series measured before 2026-07-28.
    #[arg(
        long = "disclose",
        value_name = "off|generated|FILE.bbsa",
        default_value = "generated"
    )]
    disclose: String,

    /// Override one disclosed convention row, e.g.
    /// `--disclose-conv "1N-3M splinter=0"`; repeatable, applied after
    /// `--disclose`.
    ///
    /// The escape hatch for rows the generator holds constant — a treatment with
    /// no knob, or a row whose BBA semantics we have not pinned down.
    #[arg(long = "disclose-conv", value_parser = parse_override, value_name = "NAME=0|1")]
    disclose_conv: Vec<(CString, c_int)>,

    /// Only keep deals with a balanced 15-17 HCP hand somewhere (a 1NT-opener
    /// candidate), to raise the yield of 1NT boards.  Cheap shape gate, no
    /// bidding; `--count` then means *kept* boards.
    #[arg(long, default_value_t = false)]
    filter_1nt: bool,

    /// Draw `--filter-1nt`, `--filter-landy` and `--filter-preempt`'s 1NT
    /// candidate wide: 15–17 HCP with no suit shorter than two, a superset of
    /// the default `NotrumpShape::Wide6322` opener (`--filter-multi-slam` and
    /// `--filter-lebensohl-raise` always do).
    ///
    /// Off, the candidate is balanced with at most one doubleton, so the
    /// 5m422/6m322 hands the default opens 1NT are never scanned and a verdict
    /// says nothing about them.  Off stays the default only so the persisted
    /// seeds of runs from before 2026-10-16 reproduce their accepted sets; new
    /// runs pass it (docs/measurement.md, coverage).
    #[arg(long, default_value_t = false)]
    wide_1nt: bool,

    /// `--filter-1nt`, and additionally require that candidate's **LHO** to
    /// hold a Landy-shaped hand (5-4+ majors, 8+ HCP) — the seat that would
    /// overcall `2♣` over our 1NT.
    ///
    /// LHO, not RHO: bidding moves clockwise, so the hand that acts *over* a
    /// 1NT opening is the opener's left-hand opponent.  Until 2026-08-19 this
    /// paired on `rho()`, which is the seat that acts one call *before* the
    /// opener — a Landy-shaped hand there opens the bidding itself, so our
    /// candidate never opened 1NT and, when it did (dealer = the candidate),
    /// the Landy hand was in the balancing seat.  Measured on 2,000 accepted
    /// boards at seed 424242: the direct `1NT (2♣)` lane was **0.00%** of
    /// accepted boards under `rho()` — *below* the 0.50% of a plain
    /// `--filter-1nt` run — against **17.8%** under `lho()`.
    ///
    /// The contested-`(2♣)` lane fires on ~0.1% of unfiltered boards,
    /// which is below the resolution of any band sweep (docs/one-notrump-competitive.md).
    /// Pairing the two raw-hand tests raises the yield by orders of magnitude
    /// for pure scan cost — still no bidding, no FFI, no solver.  Deliberately
    /// **looser** than either `convention_points` band (9-18 / 8-19) and
    /// uncapped above: the overcaller here is BBA, whose band we do not
    /// control, and a gate tighter than the trigger would bias the accepted
    /// set rather than merely shrink it.
    ///
    /// Still enrichment, not isolation: the balanced seat may never open 1NT
    /// and the Landy-shaped seat may never overcall, so the headline stays
    /// IMPs per *accepted* deal, rescaled by trigger density.  Changing the
    /// acceptance predicate changes the accepted set, so arms under this flag
    /// pair only with each other — never with a `--filter-1nt` run at the same
    /// seed.
    #[arg(long, default_value_t = false)]
    filter_landy: bool,

    /// `--filter-1nt`, and additionally require that candidate's **LHO** to
    /// hold a preempt-shaped hand (a seven-card suit, no more than 12 HCP) —
    /// the seat that would overcall our 1NT at the three level.
    ///
    /// The twin of [`Args::filter_landy`] for the `1NT (3x)` lane
    /// (docs/one-notrump-competitive.md §N3), whose four buckets together are
    /// 410 boards out of 204,800 per vulnerability in the anchor — 0.2%, below
    /// the resolution of any per-suit read.  Measured on 2,000 accepted boards
    /// at seed 424242: **14.8%** of them reach `1NT (3x)` against 0.60% under
    /// a plain `--filter-1nt` run, for 179 scanned deals per accepted board.  BBA's three-level overcalls of a
    /// 1NT opening are natural **seven-card** preempts at `hcp 4–10`
    /// (docs/ai-bidder/bba-1nt-counter-defense.md), and the cap here is
    /// deliberately above that band for the same reason `--filter-landy` is
    /// looser than `convention_points`: this gates a *scan*, not a call, and
    /// must not reject a hand the opponents' own band would preempt on.
    ///
    /// Enrichment, not isolation: the balanced seat may never open 1NT and the
    /// preempt-shaped seat may never overcall, so the headline stays IMPs per
    /// *accepted* deal.  Changing the acceptance predicate changes the accepted
    /// set, so arms under this flag pair **only with each other** — never with
    /// a `--filter-1nt` or `--filter-landy` run at the same seed.
    #[arg(long, default_value_t = false)]
    filter_preempt: bool,

    /// A wide 1NT candidate (15–17 HCP, no suit shorter than two: the default
    /// Wide6322 opener and a little more), whose **LHO** holds a six-card
    /// major and whose **partner** a six-card minor with 9+ HCP
    /// — the `1NT (2♦)` Multi lane with a responder who could make the `4m`
    /// slam try above a completed Kokish–Kraft minor transfer
    /// (`competition.multi_minor_slam_try`, docs/minor-transfer-slam.md).
    ///
    /// That rung fires on 0.004% of `--filter-1nt` boards, so separating its
    /// `13` and `15` floors unfiltered needs some 20M boards per arm per vul.
    /// Their Multi shows an unknown six-card major at any strength we do not
    /// control, so the LHO gate is uncapped; the responder gate is HCP, not
    /// the rung's upgraded `points`, and deliberately below either floor —
    /// this gates a *scan*, not a call (see `--filter-landy`).
    ///
    /// Enrichment, not isolation: the headline stays IMPs per *accepted*
    /// deal, and arms under this flag pair **only with each other**.  Until
    /// 2026-10-16 the candidate was `--filter-1nt`'s strict balanced hand,
    /// which missed the 5m422/6m322 openers; runs from before then pair only
    /// with each other.
    #[arg(long, default_value_t = false)]
    filter_multi_slam: bool,

    /// A wide 1NT candidate (15–17 HCP, no suit shorter than two: the default
    /// Wide6322 opener and a little more) with three-plus hearts, whose **LHO**
    /// holds five-plus spades and whose **partner** five-plus hearts with at
    /// most 11 HCP: the `1NT (2♠) 2NT - 3♣ - 3♥ -` lane where a maximum
    /// opener may stretch the weak sign-off to game
    /// (`competition.lebensohl_signoff_raise`).  Loose on purpose: it gates a
    /// *scan*, not a call (see `--filter-landy`).
    ///
    /// Enrichment, not isolation: the headline stays IMPs per *accepted*
    /// deal, and arms under this flag pair **only with each other**.  Until
    /// 2026-10-16 the candidate was `--filter-1nt`'s strict balanced hand,
    /// which missed the 5m422/6m322 openers; runs from before then pair only
    /// with each other.
    #[arg(long, default_value_t = false)]
    filter_lebensohl_raise: bool,

    /// Some seat holds exactly four spades and 11+ HCP (not the strict 1NT
    /// opener) opposite a partner with four-plus spades and 5+ HCP: the
    /// `1x - 1♠` raise lane (docs/bba-gap-campaign.md item 9), which fires
    /// on 0.09% of unfiltered boards.  Loose on purpose: it gates a *scan*,
    /// not a call (see `--filter-landy`).
    ///
    /// Enrichment, not isolation: the headline stays IMPs per *accepted*
    /// deal, and arms under this flag pair **only with each other**.
    #[arg(long, default_value_t = false)]
    filter_spade_raise: bool,

    /// Keep only deals where some seat holds exactly four hearts, fewer than
    /// five spades and 11+ HCP outside the strict 1NT opener, and its partner
    /// four-plus hearts and 5+ HCP: the `1m - 1♥` raise lane, the heart
    /// sibling of `--filter-spade-raise`.  Loose on purpose; enrichment, not
    /// isolation, so arms under this flag pair **only with each other**.
    #[arg(long, default_value_t = false)]
    filter_heart_raise: bool,

    /// Keep only deals where some seat holds a five-card major opener, its
    /// LHO five-plus of the other major and its partner 7+ HCP (the
    /// other-major negative double, 0.18% of unfiltered boards).  Loose on
    /// purpose: it gates a *scan*, not a call (see `--filter-landy`).
    ///
    /// Enrichment, not isolation: the headline stays IMPs per *accepted*
    /// deal, and arms under this flag pair **only with each other**.
    #[arg(long, default_value_t = false)]
    filter_other_major_double: bool,

    /// Disable our Unusual-vs-Unusual structure over 1NT (2NT) — BBA overcalls our
    /// 1NT with a both-minors 2NT (Multi-Landy), so this is the live test.  On by
    /// default (it ships): the responder structure + the encircling chase.
    #[arg(long, default_value_t = false)]
    no_uvu: bool,

    /// Responder's penalty-double HCP floor for UvU
    #[arg(long, default_value_t = 9)]
    uvu_x_floor: u8,

    /// Responder's INV+ cue-bid points floor for UvU
    #[arg(long, default_value_t = 8)]
    uvu_cue_floor: u8,

    /// Deal seed for reproducible boards (pairs a `--no-uvu` on/off comparison so
    /// the boards UvU does not touch are identical and cancel); unset = random
    #[arg(long)]
    seed: Option<u64>,

    /// Redefine responder's double of a `(2♦)` overcall of our 1NT as a diamond
    /// penalty double, `LEN:SUITHCP:HCP` (e.g. `5:4:9` — five-plus diamonds, four
    /// HCP in the suit, nine overall).  Unset keeps the shipped cooperative
    /// double, whose 2-3 diamond gate names a suit BBA's Multi `2♦` never holds.
    #[arg(long)]
    ns_2d_double: Option<String>,

    /// Override the derived reading of their `2♣` overcall of our 1NT:
    /// `true`/bare = Landy (both majors, engage the counter-defense),
    /// `false` = natural (keep the systems-on rebase).  Unset, the reading is
    /// **derived from their declaration** (`their_2c_landy`): explicit
    /// `--their-conv`/`--their-card` Landy-family rows are honored at face
    /// value, and with no declaration the 2/1 reference defaults to Landy —
    /// its measured behavior (551-board census) — because its own card
    /// mis-declares (21GF.bbsa: Cappelletti=1, Landy=0, Multi-Landy=0).
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    their_2c_landy: Option<bool>,

    /// Override the derived reading of their `2♦` overcall of our 1NT:
    /// `true`/bare = Multi (one unknown six-card major, engage the N4
    /// Multi table), `false` = natural diamonds (the Transfer-Lebensohl
    /// leg).  Unset, the reading is **derived from their declaration**
    /// (`their_2d_multi`): an explicit `Multi-Landy` row is honored at face
    /// value, and with no declaration the reading stays *undeclared/natural*.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    their_2d_multi: Option<bool>,

    /// Read the opponents' disclosed Multi `2♦` as the exact union `6+♥ |
    /// 6+♠`, suppressing the natural-diamond and first pass-or-correct
    /// readings.  Unset tracks the shipped engine default (on); pass `false`
    /// for the pre-reader arm.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    ns_their_multi_read: Option<bool>,

    /// Read their Multi *advance* as the whole pass-or-correct ladder
    /// (`2♥/2♠/3♥/3♠/4♣/4♦/4♥/4♠`), suppressing the phantom suit each names,
    /// and claim `♥3+ & ♠3+` on the jump rungs (default off; opt-in A/B).
    /// Requires `--ns-their-multi-read`.
    #[arg(long)]
    ns_their_multi_advance_read: bool,

    /// Read our values double of their declared Multi at its authored
    /// `hcp(6..)` floor instead of the generic `DoubleStyle` 8+
    /// (default off; opt-in A/B).
    #[arg(long)]
    ns_their_multi_double_read: bool,

    /// Add the GF minor cues to the Landy counter (`2♥` = 5+ clubs, `2♠` = 5+
    /// diamonds, both game-forcing) — the third arm of the Landy A/B.  Does
    /// nothing without --defense-2c-landy.
    #[arg(long, default_value_t = false)]
    defense_2c_landy_cues: bool,

    /// N1c: re-rung the Landy counter's minors around a club transfer (`2NT` =
    /// weak 6+ clubs, `3♣`/`3♦` = INV 6+, `4♣`/`4♦` = slam try).  Implies
    /// --defense-2c-landy-cues; does nothing without --their-2c-landy.
    /// **Engine default ON since 2026-08-14** (the stack's win|win); pass
    /// `false` for the pre-stack arm.  Unset = the engine default.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    defense_2c_landy_transfer: Option<bool>,

    /// N1d: raise the Landy cues' floor to `points(10..)`, returning the 8-9
    /// five-card-minor hands to the values double.  Implies
    /// --defense-2c-landy-transfer; does nothing without --their-2c-landy.
    /// **Engine default ON since 2026-08-14**; pass `false` for the pre-N1d
    /// arm.  Unset = the engine default.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    defense_2c_landy_cue_floor: Option<bool>,

    /// N1h: price the Landy counter's minor rungs a point lower — the `2♥`/`2♠`
    /// cues to `points(9..)`, the `3♣`/`3♦` invitational six-carders to
    /// `points(7..=8)`.  Implies --defense-2c-landy-transfer; does nothing
    /// without --their-2c-landy.  Opt-in, pending its A/B.
    #[arg(long, default_value_t = false)]
    defense_2c_landy_low_minors: bool,

    /// N1i: grade the Landy counter's minor rungs on `hcp` instead of
    /// `points` — cue `hcp(9..)`, `3♣`/`3♦` INV `hcp(7..=8)`, weak `2♦` and
    /// the `2NT` club transfer `hcp(..=6)`.  Implies
    /// --defense-2c-landy-transfer and supersedes --defense-2c-landy-low-minors;
    /// does nothing without --their-2c-landy.  Opt-in, pending its A/B.
    #[arg(long, default_value_t = false)]
    defense_2c_landy_hcp_rungs: bool,

    /// N1e: answer a Landy cue in notrump on doubleton support (the notrump
    /// rungs become "both majors stopped, or ≤2-card support"; raises and asks
    /// promise 3+).  Implies --defense-2c-landy-transfer; does nothing without
    /// --their-2c-landy.  **Engine default ON since 2026-08-14**; pass `false`
    /// for the pre-N1e arm.  Unset = the engine default.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    defense_2c_landy_fit_answers: Option<bool>,

    /// N1f: author the Landy counter's interfered tails (their X of a cue/ask
    /// answered as if undoubled via the systems-on rebase, their raise over a
    /// cue answered by the compressed ladder, the doubled transfer still
    /// completed).  Implies --defense-2c-landy-transfer; does nothing without
    /// --their-2c-landy.  **Engine default ON since 2026-08-14**; pass `false`
    /// for the pre-N1f arm.  Unset = the engine default.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    defense_2c_landy_competition: Option<bool>,

    /// N1j: play the BBA-ladder Landy counter — responder's whole table over
    /// their `2♣` re-shaped to the anchor's own counter structure (notrump
    /// ladder + wide 6+ minor transfers, `2NT`→♣ / `3♣`→♦), keeping the
    /// values X verbatim and adding the GF both-minors takeout/splinter
    /// family on `2♥`/`2♠` and `3♥`/`3♠`.  The N1b–N1i stack knobs are inert
    /// under it.  Does nothing without --their-2c-landy.  **Engine default ON
    /// since 2026-08-15** (non-inferiority ship, zero CI-clear negatives);
    /// pass `false` for the pre-N1j stack arm.  Unset = the engine default.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    defense_2c_landy_bba: Option<bool>,

    /// N1j's third arm: cap the BBA ladder's weak natural `2♦` at `hcp(..=6)`
    /// (the N1i `2♦ → Pass` lead, isolated — the dropped 7-9 point hands
    /// pass).  Read only under --defense-2c-landy-bba.  **Engine default ON
    /// since 2026-08-15** (standard gate: plain wash | PD win, 0 foreign);
    /// pass `false` for the uncapped ladder.  Unset = the engine default.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    defense_2c_landy_weak_2d_cap: Option<bool>,

    /// Suppress our *own* 1NT opening (those 15-17 balanced hands open a minor),
    /// so every 1NT in the match is BBA's and our pair is purely the defender.
    #[arg(long, default_value_t = false)]
    no_our_1nt: bool,

    /// Turn OFF decoding fallback-authored conventions (contested transfers, Leaping
    /// Michaels, the Lebensohl cue) in the floor's projection, leaving only
    /// exact-node calls; on by default (the A/B off-switch — measured plain +0.0006,
    /// PD +0.0014 IMPs/board, both CIs exclude 0).
    #[arg(long, default_value_t = false)]
    no_ns_fallback_projection: bool,

    /// Turn OFF the envelope-union reading for our side (`ReadingProfile::envelope_union`,
    /// crate default ON since chop F2b — docs/dnf-migration.md): fall back to
    /// hulling every disjunction to its bounding box, the legacy reading and
    /// the F2b A/B's off arm.
    #[arg(long, default_value_t = false)]
    no_ns_envelope_union: bool,

    /// Also give the strength gauges membership teeth for our side
    /// (`ReadingProfile::gauge_membership`, crate default off): samplers reject hands
    /// outside the raw-HCP / support-points bands.  Measured WASH on sd-lead;
    /// independent kill-switch. It reads envelope-union boxes, so it wants that
    /// reading live — which is the default, i.e. pass no `--no-ns-envelope-union`.
    #[arg(long, default_value_t = false)]
    ns_gauge_membership: bool,

    /// Narrow our side's read suit lengths by `Σ len = 13` (`ReadingProfile::sum_closure`,
    /// crate default off): a both-majors box stops claiming 13 spades.  Exact
    /// and membership-inert, so only hulls and term counts move.  DNF-ledger
    /// chop C1 (docs/dnf-migration.md).
    #[arg(long, default_value_t = false)]
    ns_sum_closure: bool,

    /// Turn OFF the learned accountant floor for our side
    /// (`InstinctProfile::accountant_floor`, crate default on): the converted game and
    /// slam gates fall back to authored point arithmetic instead of asking the
    /// `evaluator_v2` net.  The isolation arm for any reading change suspected
    /// of putting the evaluator out of distribution (chop F1's mechanism) —
    /// run it on BOTH arms of the pair, so the delta that survives is the one
    /// the *authored* gates see.
    #[arg(long, default_value_t = false)]
    no_ns_accountant: bool,

    /// Collar the accountant net for our side instead of letting it replace the
    /// point arithmetic (`InstinctProfile::net_collar`, crate default off).  The
    /// shipped wiring masks the authored gate off and hands the net the whole
    /// criterion; with this on the arithmetic decides and the net rules on it in
    /// one direction only — accelerating at game (reaching at most 2 points
    /// below the threshold) and vetoing at slam, the split `break_even`'s own
    /// key implies.  Pair it with `--no-ns-accountant` on neither arm: this is a
    /// treatment of the net's licence, not of the net's presence.
    #[arg(long, default_value_t = false)]
    ns_net_collar: bool,

    /// Turn OFF the contested game-level pricing for our side
    /// (`InstinctProfile::competitive_accountant`, crate default on — shipped
    /// 2026-08-12, plain +0.0088/+0.0140 by vul with PD a wash).  On, when they
    /// buy a game or higher and a strain of ours is already named, the floor's
    /// judgement logits are repriced against the score table — the candidate
    /// bid, the penalty double and Pass, all three from the same forward pass
    /// the constructive gates read.  Demotions only; off restores the unpriced
    /// judgement logits, the `off` arm of `scripts/ab-competitive-accountant.sh`.
    #[arg(long, default_value_t = false)]
    no_ns_competitive_accountant: bool,

    /// Turn OFF the accountant's Pass demotion alone
    /// (`InstinctProfile::competitive_pass_demotion`, crate default on): the
    /// bid veto and the double mask stay, no double is *pushed* — arm 2 of
    /// `docs/ai-bidder/competitive-accountant.md`.
    #[arg(long, default_value_t = false)]
    no_ns_competitive_pass_demotion: bool,

    /// Let the accountant push its double over any bid of theirs — a cue, a
    /// splinter or Blackwood included — not only their side's first bid or a
    /// strain it already named (`InstinctProfile::competitive_push_natural_only`
    /// off, crate default on).  The `control` arm of
    /// `scripts/ab-competitive-demotion.sh`.
    #[arg(long, default_value_t = false)]
    no_ns_competitive_push_natural_only: bool,

    /// Veto the floor's phantom suit bids for our side
    /// (`InstinctProfile::new_suit_veto`, crate default off, under
    /// measurement).  On, every suit bid the net ranks in a suit where we hold
    /// at most four cards and our length plus partner's announced minimum
    /// reaches at most five is masked — the auction has promised no playable
    /// trump suit there.  Demotions only, no bid-identity term, notrump
    /// untouched.  The `veto` arm of `scripts/ab-new-suit-veto.sh`.
    #[arg(long, default_value_t = false)]
    ns_new_suit_veto: bool,

    /// Turn OFF the rail that vetoes the floor's suit pull of their `3NT`
    /// while our side has only passed or doubled
    /// (`InstinctProfile::their_3nt_pull_veto`, crate default on).  The
    /// `plain` arm of `scripts/ab-3nt-pull-veto.sh`.
    #[arg(long, default_value_t = false)]
    no_ns_3nt_pull_veto: bool,

    /// Turn OFF the rail that vetoes our silent side's double over their `2NT`
    /// opening auction (`InstinctProfile::their_2nt_double_veto`, crate
    /// default on).  The `plain` arm of `scripts/ab-2nt-double-veto.sh`.
    #[arg(long, default_value_t = false)]
    no_ns_2nt_double_veto: bool,

    /// Turn OFF the rail that vetoes our silent side's `4NT` over their `3NT`
    /// without two five-card suits (`InstinctProfile::their_3nt_unusual_veto`,
    /// crate default on).  The `plain` arm of `scripts/ab-3nt-unusual-veto.sh`.
    #[arg(long, default_value_t = false)]
    no_ns_3nt_unusual_veto: bool,

    /// Turn OFF the rail that vetoes our silent side's suit pull of their game
    /// into a suit of four cards or fewer (`InstinctProfile::their_game_pull_veto`,
    /// crate default on).  The `plain` arm of `scripts/ab-game-pull-veto.sh`.
    #[arg(long, default_value_t = false)]
    no_ns_game_pull_veto: bool,

    /// Turn ON the rail that vetoes our silent side's `4NT` over their `2NT`
    /// without two five-card suits (`InstinctProfile::their_2nt_unusual_veto`,
    /// crate default off).  The `on` arm of `scripts/ab-2nt-unusual-veto.sh`.
    #[arg(long, default_value_t = false)]
    ns_2nt_unusual_veto: bool,

    /// Turn ON the rail that vetoes our silent side's two- or three-level cue
    /// of their suit on 8 HCP or fewer after both opponents have bid
    /// (`InstinctProfile::silent_cue_veto`, crate default off).  The `on` arm
    /// of `scripts/ab-silent-cue-veto.sh`.
    #[arg(long, default_value_t = false)]
    ns_silent_cue_veto: bool,

    /// Turn ON the rails that hand `(1NT) X (XX)` and `(1NT) X (XX) - -` to
    /// the deterministic ladder's runouts instead of the net
    /// (`InstinctProfile::xx_runout_rails`, crate default off).  The `on` arm
    /// of `scripts/ab-xx-runout-rails.sh`.
    #[arg(long, default_value_t = false)]
    ns_xx_runout_rails: bool,

    /// Turn OFF the rails that hand the doubled-`1NT` runout nodes
    /// (`1NT (X) ?`, opener's next turn, the balancing seat and the SOS
    /// answers) to the deterministic ladder instead of the net
    /// (`InstinctProfile::one_nt_runout_rails`, crate default on since
    /// 2026-12-10).  The `base` arm of `scripts/ab-one-nt-runout-rails.sh`.
    #[arg(long, default_value_t = false)]
    ns_no_one_nt_runout_rails: bool,

    /// HCP floor of responder's business redouble of a doubled `1NT`
    /// (`InstinctProfile::runout_xx_min`, crate default 7); 38 means never.
    /// A ladder rule: under the net floor it needs `--ns-one-nt-runout-rails`.
    #[arg(long)]
    ns_runout_xx_min: Option<u8>,

    /// The Law-raise rail's slack: with four or more trumps for partner's
    /// overcall, the floor raises within the Law of Total Tricks less this
    /// many levels instead of passing (`InstinctProfile::advance_law_raise`,
    /// crate default 0); `off` disarms it.  The arms of
    /// `scripts/ab-law-raise.sh`.
    #[arg(long, default_value = "0", value_name = "off|LEVELS")]
    ns_law_raise: String,

    /// HCP floor for a second takeout double facing a silent partner at the
    /// three level (`InstinctProfile::second_double_floor`, crate default
    /// 18); `0` is no floor, `38` never doubles there.  The arms of
    /// `scripts/ab-second-double-floor.sh`.
    #[arg(long, value_name = "HCP")]
    ns_second_double_floor: Option<u8>,

    /// HCP floor for opener's reopening double of LHO's three-level
    /// overcall (`InstinctProfile::reopening_double_floor`, crate default
    /// 15; `18` is the second-double floor it replaced).  An arm of
    /// `scripts/ab-reopening-double.sh`.
    #[arg(long, value_name = "HCP")]
    ns_reopening_double_floor: Option<u8>,

    /// HCP floor for a two-level bidder's takeout double of their two-level
    /// bid, facing a silent partner
    /// (`InstinctProfile::two_level_double_floor`, crate default 15); `0` is
    /// no floor, `38` never doubles there.  The arms of
    /// `scripts/ab-two-level-double-floor.sh`.
    #[arg(long, value_name = "HCP")]
    ns_two_level_double_floor: Option<u8>,

    /// HCP floor for the second takeout double of their two-level bid, facing
    /// a silent partner, by a one-of-a-suit opener in the direct seat or a
    /// `1NT` bidder (`InstinctProfile::wide_two_level_double_floor`, crate
    /// default 19); `0` is no floor, `38` never doubles there.  The arms of
    /// `scripts/ab-wide-two-level-double-floor.sh`.
    #[arg(long, value_name = "HCP")]
    ns_wide_two_level_double_floor: Option<u8>,

    /// HCP floor for the takeout double by an opener whose partner passed
    /// the opening (`InstinctProfile::passed_opening_double_floor`, crate
    /// default 18); `38` never doubles there.  The arms of
    /// `scripts/ab-passed-opening-double.sh`.
    #[arg(long, value_name = "HCP")]
    ns_passed_opening_double_floor: Option<u8>,

    /// HCP floor for that double when their live bid is at the two level or
    /// higher (`InstinctProfile::passed_opening_double_high_floor`, crate
    /// default off); the higher of the two floors applies.  The arms of
    /// `scripts/ab-passed-opening-double-high.sh`.
    #[arg(long, value_name = "HCP")]
    ns_passed_opening_double_high_floor: Option<u8>,

    /// `--ns-passed-opening-double-high-floor` while we are vulnerable
    /// (`InstinctProfile::passed_opening_double_high_floor_vulnerable`,
    /// crate default 20).  An arm of
    /// `scripts/ab-passed-opening-double-length.sh`.
    #[arg(long, value_name = "HCP")]
    ns_passed_opening_double_high_floor_vulnerable: Option<u8>,

    /// Most cards in their last suit at which that double is spared the
    /// high floors at the two level
    /// (`InstinctProfile::passed_opening_double_high_floor_short`, crate
    /// default 1).  The arm of
    /// `scripts/ab-passed-opening-double-short.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_passed_opening_double_high_floor_short: Option<u8>,

    /// Most cards in their last suit for that double when their live bid is
    /// at the two level or higher
    /// (`InstinctProfile::passed_opening_double_high_length`, crate default
    /// 3).  An arm of `scripts/ab-passed-opening-double-length.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_passed_opening_double_high_length: Option<u8>,

    /// Spare a `1NT` overcaller in the pass-out seat the wide two-level
    /// double floor below this many HCP
    /// (`InstinctProfile::passout_overcaller_double_below`, crate default
    /// none).  The arm of `scripts/ab-passout-overcaller-double.sh`.
    #[arg(long, value_name = "HCP")]
    ns_passout_overcaller_double_below: Option<u8>,

    /// Suit length for a three-level rebid of a suit first bid at the two
    /// level, facing a silent partner
    /// (`InstinctProfile::silent_rebid_length`, crate default 7); `0` is no
    /// demand, `14` never rebids there.  An arm of `scripts/ab-three-level-overbid.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_silent_rebid_length: Option<u8>,

    /// Known combined trumps for a minimum to bid our own raised suit again
    /// at the three level in a contested auction
    /// (`InstinctProfile::reraise_fit`, crate default 9, the Law); `0` is no
    /// demand, `14` never.  An arm of `scripts/ab-three-level-overbid.sh`.
    #[arg(long, value_name = "TRUMPS")]
    ns_reraise_fit: Option<u8>,

    /// HCP floor for any takeout double of their three-level bid
    /// (`InstinctProfile::three_level_double_floor`, crate default 15); `0`
    /// is no floor, `38` never doubles.  An arm of
    /// `scripts/ab-three-level-double-floor.sh`.
    #[arg(long, value_name = "HCP")]
    ns_three_level_double_floor: Option<u8>,

    /// Turn ON the weak jump to game in a suit the bidder named first
    /// (`InstinctProfile::own_suit_preemptive_jump`, crate default off since
    /// 2026-12-13).  The `base` arm of `scripts/ab-own-suit-jump.sh`.
    #[arg(long)]
    ns_own_suit_preemptive_jump: bool,

    /// Turn ON the four-level raise of partner's minor on three-card
    /// support and 13 points (`InstinctProfile::four_level_minor_raise`,
    /// crate default off since 2026-12-10).  The `base` arm of
    /// `scripts/ab-ladder-overbids.sh`.
    #[arg(long)]
    ns_four_level_minor_raise: bool,

    /// Turn ON the natural notrump overcall over their notrump
    /// (`InstinctProfile::notrump_overcall_over_notrump`, crate default off
    /// since 2026-12-09).  The `base` arm of `scripts/ab-ladder-overbids.sh`.
    #[arg(long)]
    ns_notrump_overcall_over_notrump: bool,

    /// Turn OFF trusting partner's live natural notrump for the stoppers
    /// when raising it to `3NT` (`InstinctProfile::partner_notrump_stops`,
    /// crate default on since 2026-12-10).  The `base` arm of
    /// `scripts/ab-partner-notrump-stops.sh`.
    #[arg(long)]
    ns_no_partner_notrump_stops: bool,

    /// Known combined trumps for bidding our suit at the three level over
    /// their live suit bid (`InstinctProfile::three_level_fit`, crate default
    /// off; 9 is the Law).  An arm of `scripts/ab-three-level-fit.sh`.
    #[arg(long, value_name = "TRUMPS")]
    ns_three_level_fit: Option<u8>,

    /// Known combined trumps for bidding our suit at the four level over
    /// their suit game or higher (`4♥`, `4♠`, the five level), one more at
    /// the five level (`InstinctProfile::game_level_fit`, crate default 10, the
    /// Law; `14` never bids).  An arm of `scripts/ab-game-level-fit-game.sh`.
    #[arg(long, value_name = "TRUMPS")]
    ns_game_level_fit: Option<u8>,

    /// Length in partner's bid minor that bars the takeout double of their
    /// three-level bid (`InstinctProfile::three_level_double_minor_support`,
    /// crate default 3 since 2026-12-11; `14` never bars).  An arm of
    /// `scripts/ab-three-level-double-shape.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_three_level_double_minor_support: Option<u8>,

    /// Most cards in their suit for the takeout double of their three-level
    /// suit bid (`InstinctProfile::three_level_double_shortness`, crate
    /// default 2 since 2026-12-11; `13` never bars).  An arm of
    /// `scripts/ab-three-level-double-shape.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_three_level_double_shortness: Option<u8>,

    /// Turn OFF the fit bid over their five-level suit bid
    /// (`InstinctProfile::game_level_fit_over_five`, crate default on).  The
    /// `cut` arm of `scripts/ab-game-level-fit-five.sh`.
    #[arg(long)]
    ns_no_game_level_fit_over_five: bool,

    /// Most cards in their suit for the fit bid over their game to bid on
    /// one known trump fewer (`InstinctProfile::game_level_fit_shortness`,
    /// crate default 1 since 2026-12-13).  Overrides only when given.  An
    /// arm of `scripts/ab-game-level-fit-shortness.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_game_level_fit_shortness: Option<u8>,

    /// Turn OFF the shortness discount of the fit bid over their game
    /// (`InstinctProfile::game_level_fit_shortness = None`; `0` is the
    /// void, so it cannot spell off).  The `base` arm of
    /// `scripts/ab-game-level-fit-shortness.sh`.
    #[arg(long, conflicts_with = "ns_game_level_fit_shortness")]
    ns_no_game_level_fit_shortness: bool,

    /// Known trumps for bidding our suit over their major game on the
    /// high-level double's count
    /// (`InstinctProfile::high_level_double_fit`, crate default 8 since
    /// 2026-12-14).  Overrides only when given.  An arm of
    /// `scripts/ab-high-level-double-fit.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_high_level_double_fit: Option<u8>,

    /// Turn OFF the fit bid on the high-level double's count
    /// (`InstinctProfile::high_level_double_fit = None`).  The `base` arm
    /// of `scripts/ab-high-level-double-fit.sh`.
    #[arg(long, conflicts_with = "ns_high_level_double_fit")]
    ns_no_high_level_double_fit: bool,

    /// Most cards in their suit for the fit bid on the high-level double's
    /// count (`InstinctProfile::high_level_double_fit_their_length`, crate
    /// default none).  An arm of
    /// `scripts/ab-high-level-double-fit-length.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_high_level_double_fit_their_length: Option<u8>,

    /// `--ns-three-level-fit` while we are not vulnerable
    /// (`InstinctProfile::three_level_fit_not_vulnerable`, crate default
    /// off).  An arm of `scripts/ab-three-level-fit-split.sh`.
    #[arg(long, value_name = "TRUMPS")]
    ns_three_level_fit_not_vulnerable: Option<u8>,

    /// HCP for a light takeout double in the pass-out seat
    /// (`InstinctProfile::balancing_double`, crate default 8).  Overrides
    /// only when given; `0` turns the light double off.  An arm of
    /// `scripts/ab-balancing-double.sh`.
    #[arg(long, value_name = "HCP")]
    ns_balancing_double: Option<u8>,

    /// HCP for a free advance of partner's takeout double over RHO's
    /// one-level bid (`InstinctProfile::free_advance`, crate default off).
    /// An arm of `scripts/ab-free-advance.sh`.
    #[arg(long, value_name = "HCP")]
    ns_free_advance: Option<u8>,

    /// Most cards in partner's suit for a five-card new-suit advance of
    /// their simple overcall (`InstinctProfile::advance_new_suit`, crate
    /// default 0 since 2026-12-14).  Overrides only when given.  An arm of
    /// `scripts/ab-advance-new-suit.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_advance_new_suit: Option<u8>,

    /// HCP for a new-suit advance of partner's overcall of their preempt
    /// (`InstinctProfile::preempt_advance_new_suit`, crate default 9).  An
    /// arm of `scripts/ab-three-level-new-suit.sh`.
    #[arg(long, value_name = "HCP")]
    ns_preempt_advance_new_suit: Option<u8>,

    /// HCP for the takeout doubler's own suit over partner's advance
    /// (`InstinctProfile::doubler_new_suit`, crate default 15).  An arm of
    /// `scripts/ab-three-level-new-suit.sh`.
    #[arg(long, value_name = "HCP")]
    ns_doubler_new_suit: Option<u8>,

    /// Points for the takeout doubler's own suit once they have bid over the
    /// double (`InstinctProfile::doubler_new_suit_contested`, crate default
    /// 17); `0` turns it off.  The arms of
    /// `scripts/ab-doubler-new-suit-contested.sh`.
    #[arg(long, value_name = "POINTS")]
    ns_doubler_new_suit_contested: Option<u8>,

    /// HCP for the takeout doubler's own suit over partner's `1NT` advance,
    /// with its reading and the advancer's answer
    /// (`InstinctProfile::doubler_new_suit_over_notrump`, crate default
    /// off).  The arms of `scripts/ab-doubler-new-suit-over-notrump.sh`.
    #[arg(long, value_name = "HCP")]
    ns_doubler_new_suit_over_notrump: Option<u8>,

    /// Keep the second double with four cards in an unbid major instead of
    /// the doubler's contested suit
    /// (`InstinctProfile::doubler_new_suit_contested_major_double`, crate
    /// default on); the bare flag is `true`, `false` turns it off.  An arm
    /// of `scripts/ab-doubler-new-suit-contested-major.sh`.
    #[arg(long, value_name = "BOOL", num_args = 0..=1, default_missing_value = "true")]
    ns_doubler_new_suit_contested_major_double: Option<bool>,

    /// Fewest cards in the doubler's contested suit
    /// (`InstinctProfile::doubler_new_suit_contested_length`, crate default
    /// 5).  An arm of `scripts/ab-doubler-new-suit-contested-major.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_doubler_new_suit_contested_length: Option<u8>,

    /// Most cards in partner's suit for the overcaller's return to a
    /// six-card suit over partner's new-suit advance of our overcall of
    /// their preempt (`InstinctProfile::preempt_advance_rebid`, crate
    /// default 2).  An arm of `scripts/ab-preempt-advance-rebid.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_preempt_advance_rebid: Option<u8>,

    /// Known combined trumps for raising partner's two-level overcall to
    /// three on any strength (`InstinctProfile::overcall_raise_fit`, crate
    /// default 10).  An arm of `scripts/ab-overcall-raise-fit.sh`.
    #[arg(long, value_name = "TRUMPS")]
    ns_overcall_raise_fit: Option<u8>,

    /// `--ns-overcall-raise-fit` while we are not vulnerable
    /// (`InstinctProfile::overcall_raise_fit_not_vulnerable`, crate default
    /// 9).  `--ns-overcall-raise-fit` alone leaves this threshold in place.  An arm of `scripts/ab-overcall-raise-fit-split.sh`.
    #[arg(long, value_name = "TRUMPS")]
    ns_overcall_raise_fit_not_vulnerable: Option<u8>,

    /// Cards of our own that raise also asks for
    /// (`InstinctProfile::overcall_raise_fit_support`, crate default 4).
    /// An arm of `scripts/ab-overcall-raise-support.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_overcall_raise_fit_support: Option<u8>,

    /// Known combined trumps for raising partner's one-level overcall to two
    /// on any strength once RHO bids at the two level
    /// (`InstinctProfile::two_level_fit`, crate default off).  An arm of
    /// `scripts/ab-two-level-fit-bid.sh`.
    #[arg(long, value_name = "TRUMPS")]
    ns_two_level_fit: Option<u8>,

    /// The same raise once RHO doubles
    /// (`InstinctProfile::two_level_fit_doubled`, crate default off).  With
    /// `--ns-two-level-fit 9`, arm `t9` of `scripts/ab-two-level-fit.sh`.
    #[arg(long, value_name = "TRUMPS")]
    ns_two_level_fit_doubled: Option<u8>,

    /// Longest short side suit for the jump to three of partner's one-level
    /// overcall suit on nine known trumps once RHO bids a suit at the two
    /// level (`InstinctProfile::two_level_fit_jump_shortness`, crate default
    /// off).  An arm of `scripts/ab-two-level-fit-jump.sh`.
    #[arg(long, value_name = "LENGTH")]
    ns_two_level_fit_jump_shortness: Option<u8>,

    /// Extra length in opener's first suit for responder's preference over
    /// opener's live two-level second suit in a contested auction
    /// (`InstinctProfile::responder_preference`, crate default 0).  An
    /// arm of `scripts/ab-responder-preference.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_responder_preference: Option<u8>,

    /// Most HCP for responder's retreat to two of opener's minor over
    /// opener's `1NT` rebid in a contested auction
    /// (`InstinctProfile::responder_minor_retreat`, crate default off).  The
    /// arms of `scripts/ab-responder-minor-retreat.sh`.
    #[arg(long, value_name = "HCP")]
    ns_responder_minor_retreat: Option<u8>,

    /// Turn OFF the new-suit advance of partner's simple overcall
    /// (`InstinctProfile::advance_new_suit = None`).  The `base` arm of
    /// `scripts/ab-advance-new-suit.sh`.
    #[arg(long, conflicts_with = "ns_advance_new_suit")]
    ns_no_advance_new_suit: bool,

    /// Advance partner's one-level overcall in a new suit at the one level
    /// on 6 HCP and this many cards (`InstinctProfile::advance_one_level`,
    /// crate default 5).  The arms of `scripts/ab-advance-one-level.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_advance_one_level: Option<u8>,

    /// Most cards in partner's suit for that advance
    /// (`InstinctProfile::advance_one_level_support`, crate default 2).
    #[arg(long, value_name = "CARDS")]
    ns_advance_one_level_support: Option<u8>,

    /// Most cards in partner's suit for a four-card major in that advance
    /// (`InstinctProfile::advance_one_level_four_support`, crate default
    /// 1).  The arm of `scripts/ab-advance-one-level-four.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_advance_one_level_four_support: Option<u8>,

    /// Fewest HCP for that four-card advance
    /// (`InstinctProfile::advance_one_level_four_hcp`, crate default 9).
    /// The arm of `scripts/ab-advance-one-level-four-hcp.sh`.
    #[arg(long, value_name = "HCP")]
    ns_advance_one_level_four_hcp: Option<u8>,

    /// Points for a six-card `4♥`/`4♠` overcall of their four-level suit
    /// bid (`InstinctProfile::four_level_overcall`, crate default 10).
    /// An arm of `scripts/ab-four-level-overcall.sh`.
    #[arg(long, value_name = "POINTS")]
    ns_four_level_overcall: Option<u8>,

    /// HCP for a simple three-level overcall on six cards over RHO's
    /// two-level response (`InstinctProfile::three_level_overcall_six`,
    /// crate default 9).  An arm of `scripts/ab-three-level-overcall.sh`.
    #[arg(long, value_name = "HCP")]
    ns_three_level_overcall_six: Option<u8>,

    /// Cards for a weak jump overcall to three over RHO's two-level response
    /// (`InstinctProfile::three_level_jump_overcall`, crate default 6; at
    /// least seven over their `1NT` opening).  The arms of
    /// `scripts/ab-three-level-overcall.sh` and
    /// `scripts/ab-three-level-jump-six.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_three_level_jump_overcall: Option<u8>,

    /// Overcall at the two level above 16 points over RHO's `1NT` response
    /// (`InstinctProfile::strong_overcall_over_notrump`, crate default
    /// off).  An arm of `scripts/ab-strong-overcall-over-notrump.sh`.
    #[arg(long, default_value_t = false)]
    ns_strong_overcall_over_notrump: bool,

    /// HCP for a vulnerable five-card two-level overcall over RHO's
    /// one-level response
    /// (`InstinctProfile::sandwich_overcall_five_vulnerable`, crate default
    /// 14).  The arms of `scripts/ab-sandwich-overcall.sh`.
    #[arg(long, value_name = "HCP")]
    ns_sandwich_overcall_five_vulnerable: Option<u8>,

    /// Cards of our own to raise partner's two-level overcall to three over
    /// RHO's two of the opening suit
    /// (`InstinctProfile::overcall_raise_over_raise`, crate default 3).  The arms of
    /// `scripts/ab-overcall-raise-over-raise.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_overcall_raise_over_raise: Option<u8>,

    /// Cards for the same raise over opener's rebid of his suit
    /// (`InstinctProfile::overcall_raise_over_rebid`, crate default 4).  `0`
    /// never makes it.
    #[arg(long, value_name = "CARDS")]
    ns_overcall_raise_over_rebid: Option<u8>,

    /// Length of opener's suit to rebid it over responder's free `1NT`
    /// (`InstinctProfile::free_notrump_suit_rebid`, crate default 6).  The arms of
    /// `scripts/ab-free-notrump-rebid.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_free_notrump_suit_rebid: Option<u8>,

    /// Cards for a vulnerable two-level overcall of their `1NT` opening in the
    /// pass-out seat
    /// (`InstinctProfile::balancing_overcall_over_notrump_vulnerable`, crate default 6).  The arms of
    /// `scripts/ab-balancing-over-notrump.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_balancing_overcall_over_notrump_vulnerable: Option<u8>,

    /// Cards for a vulnerable two-level overcall in the pass-out seat over
    /// opener's `1NT` rebid
    /// (`InstinctProfile::balancing_overcall_over_notrump_rebid_vulnerable`,
    /// crate default off).  The arms of
    /// `scripts/ab-balancing-over-notrump-rebid.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_balancing_overcall_over_notrump_rebid_vulnerable: Option<u8>,

    /// HCP floor for opener's takeout double of their two-level bid over
    /// responder's free `1NT`
    /// (`InstinctProfile::free_notrump_double_floor`, crate default off).
    /// The arms of `scripts/ab-free-notrump-double.sh`.
    #[arg(long, value_name = "HCP")]
    ns_free_notrump_double_floor: Option<u8>,

    /// HCP for the takeout double after their major-suit raise is passed round
    /// to us
    /// (`InstinctProfile::balancing_double_over_raise`, crate default 11).  `0`
    /// turns it off, the double and the advancer's give-back.  The arms of
    /// `scripts/ab-balancing-double-over-raise.sh`.
    #[arg(long, value_name = "HCP")]
    ns_balancing_double_over_raise: Option<u8>,

    /// Advancer bids game facing the double after their major-suit raise as
    /// facing any takeout double, with no king given back
    /// (`InstinctProfile::balancing_double_over_raise_give_back`, crate default
    /// on).  An arm of `scripts/ab-balancing-double-give-back.sh`.
    #[arg(long)]
    ns_no_balancing_double_over_raise_give_back: bool,

    /// Advancer bids `3NT` facing the double after their weak two as facing
    /// any takeout double, with no king given back; four of a major keeps
    /// the give-back
    /// (`InstinctProfile::balancing_double_over_weak_two_notrump_give_back`,
    /// crate default off since 2026-12-26, so this is now a no-op kept for
    /// `scripts/ab-weak-two-notrump-give-back.sh`).
    #[arg(long)]
    ns_no_balancing_double_over_weak_two_notrump_give_back: bool,

    /// Advancer gives a king back on `3NT` too facing the double after
    /// their weak two: `3NT` asks 16 HCP, not 13 (the crate default until
    /// 2026-12-26).
    #[arg(
        long,
        conflicts_with = "ns_no_balancing_double_over_weak_two_notrump_give_back"
    )]
    ns_balancing_double_over_weak_two_notrump_give_back: bool,

    /// Cards of our own for the cheapest raise of partner's overcall over
    /// RHO's cue-bid of it
    /// (`InstinctProfile::overcall_raise_over_cue`, crate default off).  The arms of
    /// `scripts/ab-overcall-raise-over-cue.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_overcall_raise_over_cue: Option<u8>,

    /// Cards of our own for the four-level form of that raise, over a
    /// two-level overcall
    /// (`InstinctProfile::overcall_raise_over_cue_four`, crate default 5).  `0`
    /// never raises to four; `4` with `--ns-overcall-raise-over-cue 4` is
    /// the form `scripts/ab-overcall-raise-over-cue.sh` measured.
    #[arg(long, value_name = "CARDS")]
    ns_overcall_raise_over_cue_four: Option<u8>,

    /// Cards of our own to raise partner's two-level overcall of their weak
    /// two to three over RHO's raise
    /// (`InstinctProfile::overcall_raise_over_weak_two_raise`, crate default 4).  `0`
    /// turns it off.  The arms of
    /// `scripts/ab-overcall-raise-over-weak-two-raise.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_overcall_raise_over_weak_two_raise: Option<u8>,

    /// HCP for the takeout double after their weak two is passed round to us
    /// (`InstinctProfile::balancing_double_over_weak_two`, crate default 10).  `0`
    /// turns it off, the double and the advancer's give-back.  An arm of
    /// `scripts/ab-balancing-double-over-preempt.sh`.
    #[arg(long, value_name = "HCP")]
    ns_balancing_double_over_weak_two: Option<u8>,

    /// HCP for the takeout double after their three-level opening is passed
    /// round to us
    /// (`InstinctProfile::balancing_double_over_three`, crate default 12).  `0`
    /// turns it off.  An arm of
    /// `scripts/ab-balancing-double-over-preempt.sh`.
    #[arg(long, value_name = "HCP")]
    ns_balancing_double_over_three: Option<u8>,

    /// Most cards in their suit for that lighter double
    /// (`InstinctProfile::balancing_double_over_three_shortness`, crate
    /// default 1).  `2` with `--ns-balancing-double-over-three 12` is the
    /// form `scripts/ab-balancing-double-over-preempt.sh` measured.
    #[arg(long, value_name = "CARDS")]
    ns_balancing_double_over_three_shortness: Option<u8>,

    /// Cards of our own to raise partner's major-suit overcall to four over
    /// RHO's four-level bid
    /// (`InstinctProfile::overcall_raise_over_four`, crate default 4).  `0`
    /// turns it off.  The arms of `scripts/ab-overcall-raise-over-four.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_overcall_raise_over_four: Option<u8>,

    /// HCP floor for that raise
    /// (`InstinctProfile::overcall_raise_over_four_hcp`, crate default 7).
    /// The `h7` arm of `scripts/ab-overcall-raise-over-four-hcp.sh`.
    #[arg(long, value_name = "HCP")]
    ns_overcall_raise_over_four_hcp: Option<u8>,

    /// Cards of our own to raise partner's overcall to five over RHO's
    /// four-level bid (`InstinctProfile::overcall_raise_to_five`, crate
    /// default off), on `--ns-overcall-raise-over-four-hcp` HCP.  The arms
    /// of `scripts/ab-overcall-raise-to-five.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_overcall_raise_to_five: Option<u8>,

    /// HCP for the direct double of their `4♥` or `4♠` opening
    /// (`InstinctProfile::four_major_opening_double`, crate default 15).  `0`
    /// turns it off.
    /// The arms of `scripts/ab-four-major-opening-double.sh`.
    #[arg(long, value_name = "HCP")]
    ns_four_major_opening_double: Option<u8>,

    /// Most cards in LHO's suit for opener's reopening double of a one-level
    /// overcall
    /// (`InstinctProfile::opener_reopening_double`, crate default 2).  The
    /// arms of `scripts/ab-opener-reopening-double.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_opener_reopening_double: Option<u8>,

    /// Most cards in LHO's suit for opener's reopening double of a two-level
    /// overcall (`InstinctProfile::opener_reopening_double_two`, crate
    /// default off).  The arms of
    /// `scripts/ab-opener-reopening-double-two.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_opener_reopening_double_two: Option<u8>,

    /// Turn OFF opener's reopening double on shortness
    /// (`InstinctProfile::opener_reopening_double = None`).
    #[arg(long, conflicts_with = "ns_opener_reopening_double")]
    ns_no_opener_reopening_double: bool,

    /// Turn OFF the point-count raise to three of partner's overcall of
    /// their `1NT` once RHO doubles it
    /// (`InstinctProfile::notrump_overcall_raise_doubled = false`).  The
    /// `pass` arm of `scripts/ab-notrump-overcall-raise-doubled.sh`.
    #[arg(long)]
    ns_no_notrump_overcall_raise_doubled: bool,

    /// Highest opening level at which the pass-out seat doubles before
    /// jumping to `3NT`
    /// (`InstinctProfile::balancing_double_before_notrump`, crate default
    /// 2): `1` their one of a major, `2` their weak two in a major as
    /// well, `0` turns it off.
    /// The arms of `scripts/ab-balancing-double-before-notrump.sh`.
    #[arg(long, value_name = "LEVEL")]
    ns_balancing_double_before_notrump: Option<u8>,

    /// Most cards in their suit for the 17 HCP double before `3NT` over
    /// their one of a major
    /// (`InstinctProfile::balancing_double_before_notrump_one_level_length`,
    /// crate default off).  The `n3` arm of
    /// `scripts/ab-balancing-double-notrump-length.sh`.
    #[arg(long, value_name = "CARDS")]
    ns_balancing_double_before_notrump_one_level_length: Option<u8>,

    /// HCP for the double once their one-level response is passed round to
    /// us (`InstinctProfile::balancing_double_over_response`, crate default
    /// 9).  `0` turns it off.  The arms of
    /// `scripts/ab-balancing-double-over-response.sh`.
    #[arg(long, value_name = "HCP")]
    ns_balancing_double_over_response: Option<u8>,

    /// What the four-card pass of partner's takeout double asks at the one
    /// level (`InstinctProfile::one_level_defend_pass`, crate default
    /// `length`).  The arms of `scripts/ab-one-level-defend-pass.sh`.
    #[arg(long, value_enum, default_value = "length")]
    ns_one_level_defend_pass: DefendPassArg,

    /// Opener bids four of the major over RHO's four-level bid facing
    /// partner's cue raise
    /// (`InstinctProfile::cue_raise_game_over_four = true`, the crate
    /// default since 2026-12-27, so this is now a no-op kept for the
    /// `game` arm of `scripts/ab-cue-raise-game-over-four.sh`).
    #[arg(long)]
    ns_cue_raise_game_over_four: bool,

    /// Most points for a simple overcall
    /// (`InstinctProfile::overcall_ceiling`, crate default 16).  The arms
    /// of `scripts/ab-overcall-ceiling.sh`.
    #[arg(long, value_name = "POINTS")]
    ns_overcall_ceiling: Option<u8>,

    /// The overcall ceiling once they opened at the two level or higher
    /// (`InstinctProfile::overcall_ceiling_over_preempt`, crate default
    /// off: one ceiling everywhere).  The arms of
    /// `scripts/ab-overcall-ceiling-over-preempt.sh`.
    #[arg(long, value_name = "POINTS")]
    ns_overcall_ceiling_over_preempt: Option<u8>,

    /// HCP for a natural notrump advance of partner's two- or three-level
    /// overcall (`InstinctProfile::overcall_notrump_advance`, crate default
    /// off).  The arms of `scripts/ab-overcall-notrump-advance.sh`.
    #[arg(long, value_name = "HCP")]
    ns_overcall_notrump_advance: Option<u8>,

    /// HCP to raise partner's three-level major preference to game after
    /// our unusual `2NT` (`InstinctProfile::unusual_notrump_game_raise`,
    /// crate default 12).  `0` turns it off.  The arms of
    /// `scripts/ab-unusual-notrump-game-raise.sh`.
    #[arg(long, value_name = "HCP")]
    ns_unusual_notrump_game_raise: Option<u8>,

    /// Opener leaves RHO's four-level bid facing partner's cue raise to
    /// the penalty double (`cue_raise_game_over_four = false`, the crate
    /// default until 2026-12-27).  The `base` arm of
    /// `scripts/ab-cue-raise-game-over-four.sh`.
    #[arg(long, conflicts_with = "ns_cue_raise_game_over_four")]
    ns_no_cue_raise_game_over_four: bool,

    /// HCP for opener's redouble after `1x - - (X)`
    /// (`InstinctProfile::opener_redouble`, crate default 19).  The arms of
    /// `scripts/ab-opener-redouble.sh` and `scripts/ab-opener-redouble-19.sh`.
    #[arg(long, value_name = "HCP")]
    ns_opener_redouble: Option<u8>,

    /// Turn OFF the four-level overcall
    /// (`InstinctProfile::four_level_overcall = None`).  The `base` arm of
    /// `scripts/ab-four-level-overcall.sh`.
    #[arg(long, conflicts_with = "ns_four_level_overcall")]
    ns_no_four_level_overcall: bool,

    /// Most cards in their suit for the same overcall on a five-card major
    /// (`InstinctProfile::four_level_overcall_five`, crate default 1).
    #[arg(long, value_name = "CARDS")]
    ns_four_level_overcall_five: Option<u8>,

    /// Points for the five-card four-level overcall
    /// (`InstinctProfile::four_level_overcall_five_points`, crate default
    /// off: the six-card floor).  The `q13` arm of
    /// `scripts/ab-four-level-overcall-five.sh`.
    #[arg(long, value_name = "POINTS")]
    ns_four_level_overcall_five_points: Option<u8>,

    /// Six cards only for the four-level overcall
    /// (`InstinctProfile::four_level_overcall_five = None`).
    #[arg(long, conflicts_with = "ns_four_level_overcall_five")]
    ns_no_four_level_overcall_five: bool,

    /// Combined HCP for raising partner's live `1NT` to `3NT` on his
    /// stoppers (`InstinctProfile::trusted_one_notrump_count`, crate default
    /// off).  An arm of `scripts/ab-trusted-notrump-count.sh`.
    #[arg(long, value_name = "HCP")]
    ns_trusted_one_notrump_count: Option<u8>,

    /// Combined HCP for a penalty double of their four- or five-level suit
    /// bid (`InstinctProfile::high_level_double`, crate default 19).
    /// Overrides only when given; `0` turns the double off.  An arm of
    /// `scripts/ab-high-level-double.sh`.
    #[arg(long, value_name = "HCP")]
    ns_high_level_double: Option<u8>,

    /// Combined HCP for a penalty double of their bid over our game
    /// (`InstinctProfile::double_over_our_game`, crate default 14).
    /// Overrides only when given; `0` turns the count off.  An arm of
    /// `scripts/ab-high-level-double.sh`.
    #[arg(long, value_name = "HCP")]
    ns_double_over_our_game: Option<u8>,

    /// Turn OFF the run from RHO's double of partner's artificial bid to a
    /// suit partner has shown (`InstinctProfile::doubled_artificial_runout`,
    /// crate default on).  The `base` arm of
    /// `scripts/ab-doubled-artificial-runout.sh`.
    #[arg(long)]
    no_ns_doubled_artificial_runout: bool,

    /// Turn OFF the rail that vetoes our silent side's bids over their `2NT`
    /// opening auction on 7 HCP or fewer (`InstinctProfile::their_2nt_bid_veto`,
    /// crate default on).  The `plain` arm of `scripts/ab-2nt-bid-veto.sh`.
    #[arg(long, default_value_t = false)]
    no_ns_2nt_bid_veto: bool,

    /// Turn OFF the rail that vetoes our silent side's suit bids on four cards
    /// or fewer over their `2NT` opening auction
    /// (`InstinctProfile::their_2nt_short_bid_veto`, crate default on).  The
    /// `plain` arm of `scripts/ab-2nt-short-bid-veto.sh`.
    #[arg(long, default_value_t = false)]
    no_ns_2nt_short_bid_veto: bool,

    /// Turn OFF the rail that vetoes our silent side's double once their `1NT`
    /// auction reaches an invitation — their last bid responder's `2NT` or
    /// three-level true major raise
    /// (`InstinctProfile::their_nt_invite_double_veto`, crate default on,
    /// shipped 2026-10-20).  With `--no-ns-nt-invite-bid-veto`, the `off` arm
    /// of `scripts/ab-nt-invite-rail.sh`.
    #[arg(long, default_value_t = false)]
    no_ns_nt_invite_double_veto: bool,

    /// Turn OFF the rail that vetoes our silent side's suit bids of five cards
    /// or fewer over the same invitation
    /// (`InstinctProfile::their_nt_invite_bid_veto`, crate default on, shipped
    /// 2026-10-20).  Alone, the `dx` arm of `scripts/ab-nt-invite-rail.sh`.
    #[arg(long, default_value_t = false)]
    no_ns_nt_invite_bid_veto: bool,

    /// Read EPBot's `1NT` minor-suit responses as our own system, the
    /// **Puppet** scheme, instead of the **European** one it plays — the
    /// pre-2026-10-20 harness default
    ///
    /// By default our partnership declares an opponent book that is
    /// `american()` under our own knobs with
    /// `reading.notrump_minors = EUROPEAN` (`2♠` clubs transfer, `2NT`
    /// invitation, `3♣` diamonds transfer) and the shipped default defense (our
    /// `--ns-*` defense knobs never move the book we read them off) — the same
    /// declaration `ben-gen` makes (`common::european_minors_opponents`).
    /// EPBot's stock system-0 and BEN both play the European scheme, and at
    /// the table their card says so: reading their natural `(1NT) - (2NT)`
    /// invitation as our Puppet diamond transfer is a misreading honest bridge
    /// does not allow.  Measured (`scripts/ab-nt-invite-rail.sh`, the `read`
    /// arm vs the symmetric reading, 196,608 accepted `--filter-1nt
    /// --wide-1nt` boards per cell): plain win in three cells and
    /// non-inferior at ns, PD win in all four.  Reading only
    /// (`Partnership::with_opponents`): the net's card inputs and both bidding
    /// tables are untouched, but a declared opponent decodes **every** one of
    /// their calls through that book (the legacy full-auction reader, not the
    /// undeclared mirror), so it moves more readings than the minors: their
    /// `(1♣) - (1♠) - (2NT)` and a direct `X` of our `1NT` read differently
    /// too.  The declaration does not apply — the symmetric reading is used,
    /// as with this flag — where there is no EPBot opponent for it to
    /// describe: `--their-floor` (a pons opponent, read off its own books or
    /// our mirror), `--isolate-opening pons`, `--our-system` / `--our-card`
    /// (EPBot on our side) and `--ns-blind-opponent-reading` (no reading to
    /// move).  Each dump records whether it applied
    /// (`Dump::declared_european_minors`).
    #[arg(long, default_value_t = false)]
    no_declare_their_european_minors: bool,

    /// Turn OFF the v3 calls-tail evaluator for our side
    /// (`DecisionProfile::eval_auction`, crate default on — shipped 2026-07-27,
    /// `win | win`, plain +0.018/+0.028 by vul).  The accountant game/slam gates
    /// read trick estimates from the v3 artifact, whose input is the hull
    /// vector plus the last four call identities — the 0.038-NLL win of the
    /// auction-input ablation, served. Only honoured in the envelope-union reading
    /// regime the twin was trained on (`--no-ns-envelope-union` makes it inert); off,
    /// the hull-only `evaluator_v2_dnf` serves as before.
    #[arg(long, default_value_t = false)]
    no_ns_eval_auction: bool,

    /// Serve the v4 shape-reading evaluator for our side
    /// (`DecisionProfile::eval_shape`, crate default off).  Replaces each hidden
    /// seat's four suit-length `{min, max}` pairs with its shape distribution
    /// — `E[len]`, `sd[len]` per suit plus a log-mass column — over the
    /// 560-shape lattice.  NLL-par with the v3 hull vector by construction;
    /// what it buys is invariance — pairing it with `--ns-sum-closure` recovers
    /// +0.018 plain / +0.028 PD of that lossless re-hull's cost, but on its own
    /// it measured −0.0037 plain / −0.0034 PD, so it stays off and is kept as
    /// the reference invariant reading.  Supersedes
    /// `--no-ns-eval-auction` (v4 carries the calls tail) and is only honoured
    /// in the envelope-union reading regime it was trained on.
    #[arg(long, default_value_t = false)]
    ns_eval_shape: bool,

    /// Split disclosure from projection for our side
    /// (`ReadingProfile::announced`, crate default off).  A call decided
    /// by the evaluator net projects ⊤ and always will — a net accepts hands no
    /// box contains — so it reads as nothing.  On, every rule also contributes
    /// an *agreement* overlay, which the nets' feature vectors consume while the
    /// sampler keeps the sound projection.  Today one site takes the split: the
    /// floor's 4NT RKCB ask, the one converted milestone that is not a final
    /// contract (`instinct::RKCB_ASK_ANNOUNCE`).  Reading-only — no criterion
    /// moves, so a divergence here is the nets reacting to a tighter box.
    #[arg(long, default_value_t = false)]
    ns_announced_reading: bool,

    /// Read the opponents' *declared* Landy `2♣` over our `1NT` as both majors
    /// (4-4+), and their advances as preferences, instead of the natural
    /// walk's 5+ clubs and 8+.  The read-side half of the `two_clubs_landy`
    /// disclosure — a no-op unless that declaration is in force
    /// (`--their-2c-landy` or the derived default).  **Engine default ON
    /// since the 2026-08-14 N1g ship**; the pre-ship arm is
    /// `--ns-their-landy-read false`.  Unset = the engine default.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    ns_their_landy_read: Option<bool>,

    /// Alert the forced `3♣` completion of a Lebensohl `2NT` relay, so the
    /// reading suppresses the natural walk's club holding on a puppet (shared
    /// by plain/transfer Lebensohl, advance-sohl, and the N1c club transfer).
    /// **Engine default ON since the 2026-08-14 ship** (pooled 3 seeds:
    /// vul plain/PD CI-clear, NV positive); the pre-ship arm is
    /// `--ns-completion-alerts false`.  Unset = the engine default.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    ns_completion_alerts: Option<bool>,

    /// With the opponents declared (the default, see
    /// `--no-declare-their-european-minors`), keep their unalerted calls on
    /// the natural walk and decode only their alerted calls in their book, as
    /// an undeclared opponent is read (`reading.declared_natural_walk`).
    /// **Engine default ON since 2026-10-27** (fresh seed: +0.0157 / +0.0160
    /// plain vs declared-all, PD non-inferior / inconclusive); the
    /// declared-all arm, where every call of a declared opponent decodes in
    /// their book, is `--ns-declared-natural-walk false`.  Unset = the
    /// engine default.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    ns_declared_natural_walk: Option<bool>,

    /// How much of the authored book our projection decodes
    /// (`ReadingProfile::scope`, crate default `all` since 2026-08-16;
    /// `alerted` is the pre-Phase-2 arm and the frozen nets' view).
    ///
    /// `alerted` decodes a call when its rule alerts it; `none` is the
    /// pre-alert arm, where a strength-showing artificial reads as a natural
    /// suit; `all` also projects **unalerted** authored calls, whose rules —
    /// `len(♦, 5..) & points(10..)` — otherwise contribute nothing while the
    /// natural walk's guess from auction shape stands unchecked beside them.
    /// Under `all` the rule's own union is intersected into the reading
    /// *without* suppressing the walk.  Reading-only for the authored layer,
    /// but not bid-inert: the nets eat inference features, so expect
    /// divergence.  See `docs/reading-drift-handoff.md`.
    ///
    /// One flag because the two bools this replaced had four cells for three
    /// partnerships — the natural half short-circuited the alerted one.
    #[arg(long, value_enum)]
    ns_reading_scope: Option<ReadingScopeArg>,

    /// Blank every reading our nets see (`DecisionProfile::blind_inference`, crate
    /// default off — diagnostic, never ship it on).  The reading program's
    /// negative control: each generator of readings tightens a box and measures
    /// the *derivative*, which keeps landing in the noise.  This deletes the
    /// boxes outright, so the arm's loss is a **ceiling** on what any generator
    /// can be worth.  Only the nets' feature vectors go blind — the sampler's
    /// containment test, `admits`, and the opening-lead sampling read the
    /// `Inferences` directly and are untouched.
    #[arg(long, default_value_t = false)]
    ns_blind_inference: bool,

    /// Read our side's made bids with sibling-gate exclusion
    /// (`ReadingProfile::bid_exclusion`, crate default on).  The made-bid
    /// selection is argmax over `weight/100 + eval`, so a bid made through one
    /// rule proves the hand
    /// outside every sibling rule on another call whose weight strictly beats
    /// it.  The book's non-Pass `hcp(0..)` catch-alls then read what the
    /// heavier tiers denied instead of nothing at all (Jacoby `1M - 2NT - 4M`
    /// stops reading opener as `points 16..21` off the natural walk).
    /// Phase 4 of docs/authored-reading-handoff.md.  **Engine default ON since
    /// 2026-08-17** (A/B wash on both scorers, three seeds); pass `false` for
    /// the pre-fold arm.  Unset = the engine default.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    ns_bid_exclusion: Option<bool>,

    /// Probe our partnership's behavior over this many self-play boards at startup
    /// and read with the probed boxes on (`Partnership::probe` +
    /// `ReadingProfile::probed`, crate default off).  Fixed probe seed, so every
    /// shard of an arm carries the identical probed map.  0 = off.
    #[arg(long, default_value_t = 0)]
    ns_probe: usize,

    /// Prior strength κ of the probed boxes (`ReadingProfile::probed_kappa`,
    /// crate default 200; 0 is the sample cliff the 2026-07-31 arms ran under)
    #[arg(long)]
    ns_probe_kappa: Option<u32>,

    /// Serve the probed boxes through the vacuous-scoped fold instead of the
    /// full one (`ReadingProfile::probed_vacuous`, crate default off): own-side
    /// calls only, and only onto axes the symbolic reading left fully open —
    /// the coverage slice of the probed reading, without the tightening that
    /// refuted the full fold.  Requires `--ns-probe`.
    #[arg(long, default_value_t = false, requires = "ns_probe")]
    ns_probe_vacuous: bool,

    /// Close our side's read `hcp` against `points` through the shape upgrade
    /// (`ReadingProfile::upgrade_closure`, crate default **on** since
    /// 2026-08-16): balanced hands never upgrade, so a balanced box reads
    /// `points == hcp` instead of carrying the scale's global slack.  DNF-ledger
    /// chop C2; the pre-ship arm is `--ns-upgrade-closure false`.  Unset = the
    /// engine default.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    ns_upgrade_closure: Option<bool>,

    /// The scale our side's strength gauges count on
    /// (`ReadingProfile::point_scale`): `point-count` (raw HCP + the capped
    /// shape upgrade), `rule-of-n-floored` (rule of N+8, flat 4-3-3-3 at raw
    /// HCP), `rule-of-n` or `hcp`.  Unset = the engine default (`point-count`).
    /// The #7 re-measure's off arm is `rule-of-n-floored`, the scale it deposed.
    #[arg(long, value_name = "point-count|rule-of-n-floored|rule-of-n|hcp")]
    ns_point_scale: Option<String>,

    /// Our side reads every made call for its strength **ceilings**, not just its
    /// floors (`ReadingProfile::strength_ceilings`, crate default on): `points`,
    /// `hcp` and `support_points` each project their two-sided band instead of
    /// `floor..=37`, so a weak sign-off stops reading as *unlimited* — the N2
    /// `2NT` relay gates on `points(..=8)` and opener blasts `3NT` opposite it
    /// anyway, because nothing downstream ever saw the eight.  Reading, not
    /// disclosure: the alerts and the `.bbsa` cards are untouched, and under the
    /// shipped `ReadingScope::Alerted` the ceilings reach **alerted** calls only.
    ///
    /// It tightens how we read *their* calls too, and there our meanings are an
    /// approximation of a system they are not playing: `probe-reading-sound`
    /// measured LHO/RHO exclusions up 0.41/0.37pp against our own side's rate
    /// going *down* (40k boards, seed 20260816).  Phase 1 of
    /// docs/authored-reading-handoff.md; `--ns-legacy-view` is its nets-side
    /// hedge.  **Engine default ON since 2026-08-16**; pass `false` for the
    /// pre-ceilings arm.  Unset = the engine default.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    ns_strength_ceilings: Option<bool>,

    /// The instinct floor forces to game off any three-level suit bid over our
    /// strong notrump, which cannot tell a game force from a Lebensohl sign-off.
    /// On, the force also requires partner's read `points` ceiling to reach ten.
    /// **Engine default ON since 2026-08-16**; pass `false` for the
    /// shape-only-force arm.  Unset = the engine default.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    ns_forcing_ceiling_read: Option<bool>,

    /// Value the floor's notrump milestones on raw HCP — our own hand plus
    /// partner's crisp `hcp` gauge — instead of the length-upgraded
    /// `point_count`, whose long-suit bonus is a ruffing value worth nothing in
    /// notrump.  Rides `hcp_floor()`, so it only bites where the ceilings
    /// populate that gauge.  **Engine default OFF**; unset = the engine default.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    ns_nt_hcp: Option<bool>,

    /// In the fit-sum game gate, take partner's shown strength from the
    /// dedicated `support_points` gauge instead of the length-scale `points`.
    /// The slot min is at most `shown_floor()`, so this gate gets *more*
    /// conservative.  **Engine default OFF**; unset = the engine default.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    ns_fit_sum_support: Option<bool>,

    /// Open the strong 2NT (20-21) on the wide-minor shape `{M 2..=4, m 2..=6}`
    /// for our side (`ReadingProfile::two_notrump_wide`, crate default off): drops the
    /// 5M(332) balanced hands (they open one-of-a-major) and adds the wide
    /// minors (5m422/6m322).  DNF-ledger chop G0 (docs/dnf-migration.md).
    #[arg(long, default_value_t = false)]
    ns_two_nt_wide: bool,

    /// Turn **off** the 1NT-opening gate on the notrump-structure relay blanket
    /// for our side (`ReadingProfile::nt_structure_opening_gate`, default on
    /// since 2026-10-02): `1♠ - 2♠` then reads with no spade length again, and
    /// the calls after a third-call `2♠`/`2NT` outside 1NT read as relays.
    #[arg(long, default_value_t = false)]
    no_ns_nt_structure_opening_gate: bool,

    /// Turn **off** the side gate on the notrump-structure relay blanket
    /// (`ReadingProfile::nt_structure_side_gate`, default on since
    /// 2026-10-02): after `1NT - 2♠`/`2NT`/`3♣` the defenders' suit bids then
    /// read as relays again.
    #[arg(long, default_value_t = false)]
    no_ns_nt_structure_side_gate: bool,

    /// Cleanly isolate our DEFENSE to BBA's 1NT.  Keep only boards where BBA (E/W)
    /// opens 1NT and our pair (N/S) defends, and bid table B as an ALL-BBA
    /// reference — same BBA opener and responses, only the defender differs (ours
    /// vs BBA).  The swing is then pure defense quality.  `--count` means kept
    /// (we-defend) boards.
    #[arg(long, default_value_t = false)]
    isolate_defense: bool,

    /// Cleanly isolate our 1NT OPENING (mirror of `--isolate-defense`).  Keep only
    /// boards where our pair (N/S) opens 1NT, and hold the DEFENDER constant across
    /// both arms so the swing is pure opening quality (ours vs BBA).  `bba` = BBA
    /// defends both arms (table B is the all-BBA reference); `pons` = our defense
    /// both arms (table A all-pons, table B BBA-opens / we-defend); `off` = disabled.
    /// `--count` means kept (we-open) boards.
    #[arg(long, default_value = "off", value_name = "off|bba|pons")]
    isolate_opening: String,

    /// Restore the legacy fifths gauge for our 1NT opening (default = plain HCP
    /// 15-17).
    #[arg(long, default_value_t = false)]
    nt_fifths: bool,

    /// Open a Multi `2♦` on american, replacing all three natural weak twos
    /// with one artificial 4-10 six-card-major `2♦!` (default off; see
    /// `opening.multi_two_diamonds`).
    #[arg(long, default_value_t = false)]
    ns_multi_2d: bool,

    /// Play BBA's verbatim Multi `2♦` book rather than the champion structure
    /// — read only under `--ns-multi-2d` (champion is the default; see
    /// `opening.multi_two_diamonds_champion`).  Anchor runs pin this.
    #[arg(long, default_value_t = false)]
    no_ns_multi_2d_champion: bool,

    /// Open 5542: `1♦` promises four-plus diamonds, `1♣` two-plus clubs
    /// (default off; see `opening.five_five_four_two`).
    #[arg(long, default_value_t = false)]
    ns_5542: bool,

    /// Open `1M` on every 11-HCP five-card major in first/second seat
    /// (default off; see `opening.eleven_count_majors`).
    #[arg(long, default_value_t = false)]
    ns_eleven_count_majors: bool,

    /// Open `1M` on a 10-HCP 5-4-3-1 with no wasted short honour in
    /// first/second seat (default off; see `opening.ten_count_majors`).
    #[arg(long, default_value_t = false)]
    ns_ten_count_majors: bool,

    /// Open the longer suit on a five-card major under a six-card minor or
    /// five spades under six hearts (default off; see
    /// `opening.longer_suit_first`).
    #[arg(long, default_value_t = false)]
    ns_longer_suit_first: bool,

    /// Open `1♠`, not `1♥`, on five spades under six hearts
    /// (`opening.longer_hearts_first`, **shipped default-on 2026-11-27**; the
    /// base arm of `scripts/ab-longer-hearts-first.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_longer_hearts_first: bool,

    /// Open the strong `2♣` on a six-card major from this many HCP (default
    /// off; see `opening.strong_two_six_major`).
    #[arg(long)]
    ns_strong_two_six_major: Option<u8>,

    /// Play the wide, non-forcing `1♣` with its `1♦!` relay (default off; see
    /// `opening.wide_one_club`).
    #[arg(long, default_value_t = false)]
    ns_wide_1c: bool,

    /// Play Odwrotka, the artificial `1♣ - 1M - 2♦!` reverse (default off; see
    /// `rebid.odwrotka`).
    #[arg(long, default_value_t = false)]
    ns_odwrotka: bool,

    /// Rebid the new lower suit `1♦ - 1M - 2♣` on four-plus clubs (default off;
    /// see `rebid.one_diamond_two_clubs`).
    #[arg(long, default_value_t = false)]
    ns_one_diamond_two_clubs: bool,

    /// Opener's pass of a passed hand's `1M` response on a balanced hand
    /// with exactly three-card support: the HCP ceiling (default `14`), or
    /// `off` for the forcing table (`rebid.passed_hand_major_pass`,
    /// **shipped default-on 2026-09-30**).
    #[arg(long, default_value = "14", value_name = "off|HCP")]
    ns_passed_hand_major_pass: String,

    /// Opener's rebid over the preemptive `1m - 3m`: pass at or below this
    /// HCP ceiling (default `16`), `3NT` on a balanced 17+, or `off` for the
    /// floor (`response.preemptive_minor_raise_pass`, **shipped default-on
    /// 2026-10-03**).
    #[arg(long, default_value = "16", value_name = "off|HCP")]
    ns_preemptive_minor_raise_pass: String,

    /// Withhold Reverse Drury — a passed hand's `2♣!` limit raise of a
    /// third/fourth-seat `1M`, opener's answers and the contested tails
    /// (`response.drury`, **shipped default-on 2026-10-01**; this is the
    /// disarming flag and the control arm of `scripts/ab-drury.sh`).
    #[arg(long, default_value_t = false)]
    no_ns_drury: bool,

    /// Withhold opener's splinters over Reverse Drury
    /// (`response.drury_splinters`, **shipped default-on 2026-10-01**; the
    /// control arm of `scripts/ab-drury-splinters.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_drury_splinters: bool,

    /// Opener's support-point floor for the direct `4NT` keycard ask over
    /// Reverse Drury (`response.drury_keycard`, default `20`, shipped
    /// 2026-11-23; `19` is the control arm of `scripts/ab-drury-keycard.sh`).
    #[arg(long, default_value_t = 20, value_name = "POINTS")]
    ns_drury_keycard: u8,

    /// Disable the three-card-minor rebid over the forcing `1NT` — a 5-3-3-2
    /// rebids its five-card major again (shipped default-on; see
    /// `ReadingProfile::forcing_nt_three_card_minor`).
    #[arg(long, default_value_t = false)]
    no_ns_forcing_nt_three_card_minor: bool,

    /// Disable our continuations after the opponents contest our 2♣ Stayman
    /// (`1NT - 2♣ (X)` / `1NT - 2♣ (2♦/2♥/2♠)`); on by default. Off-switch for the A/B.
    #[arg(long, default_value_t = false)]
    no_ns_comp_over_stayman: bool,

    /// How a flat 4-3-3-3 cue-Staymans when the opponents overcall our 1NT:
    /// `suppress` (default — never cue, the A/B winner), `allow` (the old
    /// baseline), or `suppress-stopper` (suppress only with a stopper).
    #[arg(
        long,
        default_value = "suppress",
        value_name = "suppress|allow|suppress-stopper"
    )]
    ns_competitive_4333: String,

    /// Responder's `3♠` stopper ask after their Multi corrects to spades:
    /// `off` (shipped default), `search` (responder searches after opener names
    /// a side suit), or `place` (opener places the game immediately).
    #[arg(long, default_value = "off", value_name = "off|search|place")]
    ns_multi_stopper_ask: String,

    /// Minimum suit length responder may escape their declared `(2♦)` Multi on
    /// with no HCP floor: `6` (shipped default), `5` (refuted as a default,
    /// opt-in), or `off` for the pre-2026-08-22 floored lane.  Also authors
    /// the escape's interfered tail (`1NT (2♦) 2M (X/2♠/2NT/3x)`).
    #[arg(long, default_value = "6", value_name = "off|6|5")]
    ns_multi_weak_escape: String,

    /// Author opener's balancing double at `1NT (2♦) - (2M)` — five cards in
    /// the major they named, penalty; else pass (default off; opt-in A/B).
    #[arg(long)]
    ns_multi_balance: bool,

    /// Fall back to the v7 subtree against their declared `(2♦)` Multi
    ///
    /// Turns *off* the Kokish–Kraft whole-table counter, shipped default-on
    /// 2026-08-25 (`competition.multi_kokish_kraft`), which is what gives
    /// responder `X` invitational-plus with no shape promise, a neutral pass
    /// with its own delayed takeout double, floorless `2NT`→♣ / `3♣`→♦
    /// transfers, `3♠` both minors GF, a penalty repeated double, and the
    /// uncontested direct `4M` slam-try tier.  v7 instead has the weak `2NT`
    /// relay, `3♣` Stayman, a `hcp 6+` double and one takeout second double.
    /// This is the control arm of `scripts/ab-2d-multi-kk.sh`.
    #[arg(long, default_value_t = false)]
    no_ns_multi_kokish_kraft: bool,

    /// The `points` floor of the `4m` slam try above a completed Kokish–Kraft
    /// minor transfer: a `points` floor (default `13`), or `off` — `13` is
    /// `landy_bba_transfer_rebid`'s own rung, `15` the narrow arm it replaced
    ///
    /// Also authors opener's answer (`4NT` RKCB on a maximum, else `5m`) and,
    /// on the same switch, the shortness `4m` when they compete over the
    /// completion (§N4-KK residues 3 and 6, `docs/minor-transfer-slam.md`).
    /// Needs the Kokish–Kraft counter and their declared `(2♦)` Multi to do
    /// anything.
    #[arg(long, default_value = "13", value_name = "off|13|15")]
    ns_multi_minor_slam_try: String,

    /// Withhold the Kokish–Kraft doubler's **natural bid of the other major**
    /// once their pass-or-correct resolves theirs
    ///
    /// Turns *off* the rung shipped default-on 2026-08-26
    /// (`competition.multi_doubler_major`): `2♠` over their `(2♥)`, `3♥` over
    /// their `(2♠)`, on four-plus of the other major at weight 100 — below
    /// every existing rung, so it fires only on the hands that would otherwise
    /// pass out their resolved partscore.  Withheld from `X (2♥) - (2♠)`,
    /// where opener's pass has already denied four hearts.  Opener answers with
    /// game from the top of the range, the invitational raise where there is
    /// room, else a pass.  This is the control arm of
    /// `scripts/ab-2d-multi-doubler.sh`.
    #[arg(long, default_value_t = false)]
    no_ns_multi_doubler_major: bool,

    /// The maximum 1NT opener's stretch of the weak relay sign-off to game
    /// (`competition.lebensohl_signoff_raise`): the combined target `N`, or
    /// `WHITE:RED` per vulnerability, or `off` (opener passes every hand over
    /// `1NT (2♠) 2NT - 3♣ - 3♥ -`).  The arms of
    /// `scripts/ab-lebensohl-signoff-raise*.sh`.
    #[arg(long, default_value = "24:23", value_name = "off|N|WHITE:RED")]
    ns_lebensohl_signoff_raise: String,
    /// Split responder's `P`/`X` over their `(2♦)` Multi by **information**:
    /// `X` = game values, or an invitation with a four-card major
    ///
    /// `hcp(10..) | (hcp(8..=9) & (len(♥, 4..) | len(♠, 4..)))` in place of
    /// Kokish–Kraft's flat `hcp 8+`.  The 8–9-no-major hands take the neutral
    /// pass instead, where the delayed `2NT` becomes a live invitation (opener
    /// accepts on `hcp 16+`), and the doubler's natural other major becomes
    /// required at weight 148 — above the natural `2NT` — on three of the four
    /// resolved paths.  Implies `--ns-multi-doubler-major`'s rung and
    /// re-weights it; the two emit one rung.  Needs the Kokish–Kraft counter
    /// and their declared `(2♦)` Multi to do anything.
    #[arg(long, default_value_t = false)]
    ns_multi_px_split: bool,

    /// Withhold the direct `6NT` above each quantitative `4NT` (14+ over the
    /// 18–19 `2NT` rebid, 18+ after 1NT Stayman finds no fit, 13–16 over a
    /// 2NT-strength opening) and the `4NT`/`6NT` pair after `2NT - 3♣ - 3♦`
    /// (`notrump.quantitative_six_notrump`, **shipped default-on 2026-09-30**;
    /// this is the disarming flag and the control arm of
    /// `scripts/ab-quantitative-6nt.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_quantitative_six_notrump: bool,

    /// Withhold the checkback and forcing majors over the 18–19 `2NT` rebid
    /// (`notrump.rebid_checkback`, **shipped default-on 2026-09-30**: three of
    /// the new minor asks, `3M` is six-plus and forcing, `3♠` over `1♥` shows
    /// four spades; this is the disarming flag and the control arm of
    /// `scripts/ab-rebid-checkback.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_rebid_checkback: bool,

    /// Keep the two-honor positive to our strong `2♣`
    /// (`response.strong_two_loose_positive`, **shipped default-on
    /// 2026-10-01**: any five-card suit, or a balanced hand, on 7+ HCP; this
    /// is the disarming flag and half the control arm of
    /// `scripts/ab-strong-two-loose-positive.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_strong_two_loose_positive: bool,

    /// Leave opener's rebid after a natural positive to the floor
    /// (`rebid.strong_two_positive`, **shipped default-on 2026-10-01**:
    /// opener shows a five-card major or asks `4NT` with support, responder
    /// raises with three; this is the disarming flag and the other half of
    /// that control arm)
    #[arg(long, default_value_t = false)]
    no_ns_strong_two_positive: bool,

    /// Keep the classic king ask below a natural positive to our strong
    /// `2♣` (`rebid.strong_two_grand`, **shipped default-on 2026-10-01**:
    /// seven on two of the three side kings, and the keycard ladder below
    /// the floor's `4NT` over a minor positive; this is the disarming flag
    /// and the control arm of `scripts/ab-strong-two-grand.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_strong_two_grand: bool,

    /// Leave notrump over the balanced `2NT` positive to our strong `2♣` to
    /// the floor (`rebid.strong_two_positive_notrump`, **shipped default-on
    /// 2026-10-03**: opener's `3NT` to 24 HCP, `6NT` on 25–29, `7NT` on 30+,
    /// and responder's raises by count; this is the disarming flag and the
    /// control arm of `scripts/ab-strong-two-positive-notrump.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_strong_two_positive_notrump: bool,

    /// Keep the `2NT`-opening bands over the 22–24 `2NT` rebid after `2♣`
    /// (`notrump.strong_two_notrump_floors`, **shipped default-on
    /// 2026-10-01**: Stayman on 3+, `3NT` on 3–8, pass below 3; this is the
    /// disarming flag and the control arm of `scripts/ab-strong-two-notrump.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_strong_two_notrump_floors: bool,

    /// Give opener a **notrump out** over the K–K doubler's natural other
    /// major (`1NT (2♦) X (2♥) - - 2♠ -`)
    ///
    /// `3NT`@135 on `hcp(16..) & stopper_in(major)`, below the `4M`@140 game
    /// in a known 4-4 and above the `3♠`@130 invite, so it fires on exactly
    /// the hands that pass today — which is where the shipped
    /// `--ns-multi-doubler-major` bleeds at both-vulnerable perfect defense
    /// (a 4-2 or 4-3 `2♠` instead of a cold `3NT`).  The same rung
    /// `--ns-multi-px-split` carries, unbundled so it can be priced against
    /// the shipped default.  This is the control arm of
    /// `scripts/ab-2d-multi-doubler-nt.sh`.  Needs the doubler's natural other
    /// major and their declared `(2♦)` Multi to do anything.
    ///
    /// **Shipped default-on 2026-08-27** (a win in all four cells), so this is
    /// the *disarming* flag: it restores the answer table whose pass-outs the
    /// 2026-08-26 `--ns-multi-doubler-major` A/B measured.
    #[arg(long, default_value_t = false)]
    no_ns_multi_doubler_notrump: bool,

    /// Stop that notrump out at `hcp(16..)`, dropping the **15-count's** `2NT`
    /// on the `2♠` leg
    ///
    /// `--no-ns-multi-doubler-notrump`'s rung floors at `hcp(16..)`; the
    /// 15-count's out adds `2NT`@120 on `hcp(15..) & stopper_in(major)` below
    /// the `3♠`@130 invite, plus responder's `3NT`@140 acceptance on
    /// `hcp(10..)`.  One leg only — the `3♥` leg has no room below `3NT`.
    ///
    /// **Shipped default-on 2026-08-27** (a win in all four cells), so this is
    /// the *disarming* flag and the control arm of
    /// `scripts/ab-2d-multi-doubler-min-nt.sh`.  Needs the notrump out, the
    /// doubler's natural other major, and their declared `(2♦)` Multi.
    #[arg(long, default_value_t = false)]
    no_ns_multi_doubler_minimum_notrump: bool,

    /// The `4m` slam try above a completed **Puppet** minor transfer
    /// (`1NT - 2♠`→♣, `1NT - 2NT`→♦): a `points` floor (default `13`), or `off`
    ///
    /// The shipped constructive twin of
    /// `--ns-multi-minor-slam-try`.  Authors the rung in all four Puppet seats
    /// plus opener's answer (`4NT` RKCB on `size_ask_accept_floor`, else `5m`).
    /// The European arm is an opponent model and never carries it.
    #[arg(long, default_value = "13", value_name = "off|POINTS")]
    ns_minor_transfer_slam_try: String,

    /// Restore the six-card-only `4♦` slam-try gate after Puppet `2NT - 3♦`
    #[arg(long, default_value_t = false)]
    no_ns_minor_transfer_slam_fit: bool,

    /// Leave opener's N1j Landy `4m` slam try to the floor instead of using
    /// the shipped authored answer (`1NT (2♣) 2NT - 3♣ - 4♣ -`)
    ///
    /// The rung itself has shipped since N1; this restores the former
    /// floor-owned seat above it — and the floor can never keycard in a
    /// disturbed auction (`docs/minor-transfer-slam.md`).
    #[arg(long, default_value_t = false)]
    no_ns_landy_minor_slam_answer: bool,

    /// Author the N1j Landy doubler's own rebid once their advance has named
    /// the major (`1NT (2♣) X (2♥) - -` and its three siblings)
    ///
    /// `competition.landy_doubler_rebids`, default **off**: the Kokish–Kraft
    /// doubler ladder ported one suit down — `4NT` quantitative, the penalty
    /// `X` on four of their major, `3NT`, the `2NT` invitation and natural
    /// `3♣`/`3♦` — where the seat is the floor's today and the auction dies.
    #[arg(long, default_value_t = false)]
    ns_landy_doubler_rebids: bool,

    /// Turn **off** §N1l's shipped `px` arm: the doubler's rebid seat with the
    /// penalty `X` and the catch-all only
    ///
    /// `competition.landy_doubler_px`, **default on** since 2026-08-29 —
    /// plain +0.0107 non-vulnerable / +0.0142 vulnerable IMPs/board against
    /// the floor, the `X` rung itself +7.554/+9.189 per fired.  A pure
    /// doubling knob — read it on plain DD.  Shadowed by
    /// `--ns-landy-doubler-rebids`.
    #[arg(long, default_value_t = false)]
    no_ns_landy_doubler_px: bool,

    /// The §N1l flip's `white` arm: `px` plus `3NT`, with the whole
    /// constructive family gated non-vulnerable
    ///
    /// `competition.landy_doubler_white`, default **off**.  The `2NT`
    /// invitation and the natural `3♣`/`3♦` carry `& !vulnerable()`; only the
    /// `4NT` quantitative is deleted (it never fired in either measured cell).
    /// Opener's `3♣`/`3♦` answer tables — §N1l's unpaid completeness debt —
    /// come with it.  Shadowed by `--ns-landy-doubler-rebids`.
    #[arg(long, default_value_t = false)]
    ns_landy_doubler_white: bool,

    /// Give **opener's** own rebid over their Landy advance
    /// (`1NT (2♣) X (2♥)` / `X (2♠)`) back to the floor (§N1m)
    ///
    /// `competition.landy_opener_px`, default **on** since 2026-09-16 as half
    /// of §N1m's shipped package: a penalty `X`@150 on four-plus of the major
    /// their advance named, `Pass`@0 otherwise, and opener's sit over the
    /// double.  The gate is the oracle's — `probe-landy-opener-oracle` prices
    /// `2Mx` the winner of every four-plus-trump bucket at both vulnerabilities
    /// (+2.8…+8.1 IMPs/board) with a flat PD column, and −0.7…−4.5 on two or
    /// three trumps.  Off drops the notrump rungs with it, since they hang
    /// under this node.
    #[arg(long, default_value_t = false)]
    no_ns_landy_opener_px: bool,

    /// Drop opener's two notrump rungs below that double, keeping the `X`
    /// (§N1m's `px`-alone arm)
    ///
    /// `competition.landy_opener_rungs`, default **on** since 2026-09-16 and
    /// only effective with the double above it: `3NT`@135 on `hcp(16..) &
    /// stopper_in` and `2NT`@120 on `hcp(15..) & stopper_in & !vulnerable()`.
    /// The `X` above them supplies the ≤3-trump cap that §N1k's length-blind
    /// `has_stopper` could not, and they in turn are what keeps the `Pass`@0
    /// rail from silencing the floor — this flag reproduces the `px`-alone arm,
    /// which loses the single-dummy bracket non-vulnerable.  The natural `3m`
    /// and `3OM` rungs the plan sketched are absent: the oracle prices both
    /// below notrump on their own boards.
    #[arg(long, default_value_t = false)]
    no_ns_landy_opener_rungs: bool,

    /// Let those notrump rungs fire at favourable too (they vulnerable, we
    /// not), the pre-2026-10-17 package
    ///
    /// `competition.landy_opener_rungs_unless_favourable`, default **on**
    /// since 2026-10-17; the other three vulnerabilities are byte-identical.
    #[arg(long, default_value_t = false)]
    no_ns_landy_opener_rungs_unless_favourable: bool,

    /// Restrict `3NT` over their Landy so it denies a four-card major (§N1p)
    ///
    /// `competition.landy_notrump_no_major`, default **off**.  Both `3NT`
    /// rungs of responder's table gain `len(♥, ..=3) & len(♠, ..=3)`, so the
    /// ten-plus-point hands holding four-plus of a major they showed fall
    /// through to the values `X`@145 that the ungated `3NT`@168 otherwise
    /// caps at nine points.  Stoppers, transfers and the two-suited family are
    /// untouched.  A doubling knob in effect — read it on plain DD.
    #[arg(long, default_value_t = false)]
    ns_landy_notrump_no_major: bool,

    /// Disable the favourable-only `3NT` major denial over their Landy (§N1r)
    ///
    /// `competition.landy_notrump_no_major_favourable`, default **on** since
    /// 2026-09-22: `--ns-landy-notrump-no-major` applied only when they are
    /// vulnerable and we are not.
    #[arg(long, default_value_t = false)]
    no_ns_landy_notrump_no_major_favourable: bool,

    /// Disable responder's rebids over opener's answer to our Landy splinter
    /// (§N1r row 1)
    ///
    /// `competition.landy_splinter_rebids`, default **on** since 2026-09-23:
    /// `Pass` over opener's `3NT`, `5m` over opener's `4m`, at
    /// `1NT (2♣) 3♥/3♠ - …`.  Unauthored, the floor rebids the splinter suit
    /// over `3NT`.
    #[arg(long, default_value_t = false)]
    no_ns_landy_splinter_rebids: bool,

    /// Opener's `3NT` over our Landy splinter needs a double stopper (§N1r row 1 arm 2)
    ///
    /// `competition.landy_splinter_stopper`, default **off** (A/B owed): two of
    /// A-K-Q in the short major, or no four-card minor; else `4m`.
    #[arg(long, default_value_t = false)]
    ns_landy_splinter_stopper: bool,

    /// Disable our calls over their action after the passed splinter `3NT`
    /// (§N1r row 1 tails)
    ///
    /// `competition.landy_splinter_tails`, default **on** since 2026-09-23:
    /// over their `(X)` opener passes and responder runs to `5m` on a void,
    /// else passes; over their `(4M)` opener doubles and responder passes.
    #[arg(long, default_value_t = false)]
    no_ns_landy_splinter_tails: bool,

    /// Disable the values doubler's favourable rebids over their `(2M)`
    /// runout (§N1r row 9)
    ///
    /// `competition.landy_doubler_game`, default **on** since 2026-09-23:
    /// `3NT` on `points(10..)` and a natural `3♣`/`3♦` at `1NT (2♣) X (2M) -
    /// -`, opener passes the game and answers the minor.
    #[arg(long, default_value_t = false)]
    no_ns_landy_doubler_game: bool,

    /// Disable our game-forcing Wilkosz `1NT (2♣) 3♦` (§N1s)
    ///
    /// `competition.landy_wilkosz`, default **on** since 2026-09-24: two
    /// five-card suits, at least one a major, `points(10..)`; opener names a
    /// three-card major.  Dead at favourable.
    #[arg(long, default_value_t = false)]
    no_ns_landy_wilkosz: bool,

    /// Disable the `4M` jam on a strong six-card major over their Landy (§N1p)
    ///
    /// `competition.landy_major_jam`, default **on** since it swept its
    /// standalone A/B: `4♠`@172 / `4♥`@171 on `len(major, 6..) & points(10..)`,
    /// above `3NT`@168 and below the transfers, with opener sitting.  Weak
    /// six-carders keep defending through the double.
    #[arg(long, default_value_t = false)]
    no_ns_landy_major_jam: bool,

    /// Lia's counter-defense ladder over their Landy `2♣` (§N1-lia, package B)
    ///
    /// `competition.defense_2c_landy_lia`, default **off**, re-probed and
    /// redefined in place 2026-09-01, then **refined on the lia2 forensic**
    /// after that build measured a loss: `2♠`/`2NT` are six-card minors
    /// invitational-or-better answered by super-accept / `3NT` / completion,
    /// the values `X` narrows to two-plus in each major, `2♥` is the one
    /// both-minors takeout in two bands *below* it, and `3♦`@142 / `3♣`@141
    /// are six-card sign-offs over a `2♦` escape whose ceiling rises to eight
    /// HCP.  A permutation — one arm, it cannot be decomposed.
    #[arg(long, default_value_t = false)]
    ns_landy_lia: bool,

    /// Turn **off** the Landy counter's strength-sorted two-level majors (§N1q)
    ///
    /// `competition.defense_2c_landy_strength_majors`, default **on** since
    /// 2026-09-20:
    /// `2♠`@177 is 4+♣ 4+♦ invitational-or-better (four-four allowed) above
    /// the transfers, `2♥`@141 is the weak five-four band beside the `2♦`
    /// escape it outranks, and the `3♥`/`3♠` splinters move to 179/178.  Inert
    /// with `--ns-landy-lia`, which re-cuts the same two rungs.
    #[arg(long, default_value_t = false)]
    no_ns_landy_strength: bool,

    /// Turn off opener's doubles in the §N1q lane
    ///
    /// `competition.defense_2c_landy_strength_doubles`, default **on** since
    /// 2026-09-21 and a
    /// modifier of the §N1q majors: takeout `X`@120 over their `(2♠)`
    /// raise of our weak `2♥`, penalty `X`@140 over their raise of our `2♠`.
    #[arg(long, default_value_t = false)]
    no_ns_landy_strength_doubles: bool,

    /// Turn off the non-vulnerable gate on the 8-9 half of the §N1q `2♠`
    ///
    /// `competition.defense_2c_landy_strength_nv_invite`, default **on** since
    /// 2026-09-21 and a modifier of the §N1q majors.
    #[arg(long, default_value_t = false)]
    no_ns_landy_strength_nv_invite: bool,

    /// Turn off responder's sit of opener's `3NT` answer to its Landy stopper
    /// cue (`competition.landy_recue_signoff`, default on since 2026-09-21)
    #[arg(long, default_value_t = false)]
    no_ns_landy_recue_signoff: bool,

    /// Restore the `Pass`@0 catch-all on the Landy doubler's rebid ladder
    /// (§N1-lia package A's historical `px` arm)
    ///
    /// `competition.landy_doubler_catchall`, default **off** since the
    /// 2026-08-30 A/B: deleting it won +0.0036 NV / +0.0014 BV plain
    /// IMPs/board.  On, the node re-shadows the floor's takeout-shaped
    /// values double at three trumps or fewer.
    #[arg(long, default_value_t = false)]
    ns_landy_doubler_catchall: bool,

    /// Drop the Landy doubler's `X` on exactly three trumps to two-plus top
    /// honors (§N1-lia, package A)
    ///
    /// `competition.landy_doubler_three_honors`, default **on** (2026-08-30:
    /// +0.0008 plain at both vulnerabilities): `X`@154 on
    /// `len(major, 3..=3) & top_honors(major, 2..)`, same `comp:landy-penalty`
    /// tag.
    #[arg(long, default_value_t = false)]
    no_ns_landy_doubler_three_honors: bool,

    /// Drop the Landy doubler's `X` on exactly three small trumps
    /// (§N1-lia, package A)
    ///
    /// `competition.landy_doubler_three_small`, default **on** (2026-08-30:
    /// +0.0104 NV / +0.0118 BV plain, sd-lead tie-break positive at both):
    /// `X`@153 on `len(major, 3..=3) & top_honors(major, ..=1)` — the
    /// complement cell of the honors rung above it.
    #[arg(long, default_value_t = false)]
    no_ns_landy_doubler_three_small: bool,

    /// South African Texas at the four level over their Landy `2♣`
    /// (§N1-lia, package C)
    ///
    /// `competition.landy_texas`, **default on since 2026-08-31**; read only
    /// under the jam.  `4♦`→♠ / `4♣`→♥ carry the jam's gate so opener
    /// declares, the freed direct `4♥`/`4♠` become the uncontested NF
    /// slam-try tier, and a 16+ hand transfers and drives its own `4NT`.  The
    /// A/B swept all eight cells (+0.616 / +0.711 IMPs per fired plain) on the
    /// right-siding half alone — DD is blind to concealment, not to which
    /// defender is on lead.
    #[arg(long, default_value_t = false)]
    no_ns_landy_texas: bool,

    /// The points floor on the Landy four-level game rungs (the jam's 10)
    ///
    /// `competition.landy_texas_floor`.  Not swept by §N1-lia's package C.
    #[arg(long, default_value_t = 10)]
    ns_landy_texas_floor: u8,

    /// Drop our defense to the opponents' 2♣ Stayman (`(1NT) - (2♣)`: X =
    /// lead-directing clubs, the advancer's and the doubler's answers; on by
    /// default, see `defense.stayman_defense_enabled`) and leave it to the floor.
    #[arg(long, default_value_t = false)]
    no_ns_defense_to_their_stayman: bool,

    /// Author our continuations after the opponents contest our Jacoby transfer
    /// (`1NT - 2♦/2♥ (X)` / `1NT - 2♦/2♥ (overcall)`); default off (opt-in A/B — DD-negative).
    #[arg(long, default_value_t = false)]
    ns_comp_over_transfer: bool,

    /// Author opener's jump super-accept of a Jacoby transfer (four-card support +
    /// a maximum); default off (opt-in A/B — DD wash).
    #[arg(long, default_value_t = false)]
    ns_transfer_super_accept: bool,

    /// Disable responder's game-forcing structure after the spade transfer
    /// (`1NT - 2♥ - 2♠`: natural 5-5 `3♥` slam try, `3♣`/`3♦` minors, `4♣`/`4♦`/`4♥`
    /// splinters, quantitative `4NT`); on by default.
    #[arg(long, default_value_t = false)]
    no_ns_transfer_gf_majors: bool,

    /// Within the GF-majors structure (Arm B), reserve `3♣`/`3♦` for slam tries and
    /// route minimum game-forces into the choice-of-games `3NT`; default off.
    #[arg(long, default_value_t = false)]
    ns_minor_min_to_3nt: bool,

    /// Disable the GF structure's heart-transfer mirror (`1NT - 2♦ - 2♥`: `3♣`/`3♦` minors,
    /// `3♠`/`4♣`/`4♦` splinters, quantitative `4NT`); on by default (with the master
    /// GF-majors structure).
    #[arg(long, default_value_t = false)]
    no_ns_transfer_gf_hearts: bool,

    /// Keep the `2♥` double negative over our strong `2♣`
    /// (`DecisionProfile::strong_two_waiting`, **shipped default-on
    /// 2026-10-01**: `2♦` waits on any strength, `2♥` is a natural positive;
    /// this is the disarming flag and the control arm of
    /// `scripts/ab-strong-two-waiting.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_strong_two_waiting: bool,

    /// Disable responder's post-transfer single-suited slam try (`1NT - 2♦ - 2♥ - 3♠` /
    /// `1NT - 2♥ - 2♠ - 3♥`, a 5-card-major RKCB slam try); on by default.
    #[arg(long, default_value_t = false)]
    no_ns_transfer_slam_try: bool,

    /// Disable the Texas + responder-RKCB slam drive for 6-card-major hands
    /// (restores the opener-decides direct `1NT - 4♥/4♠` at 15-18); on by default.
    #[arg(long, default_value_t = false)]
    no_ns_texas_slam_drive: bool,

    /// Disable garbage (drop-dead) Stayman: a weak 2♣ to escape 1NT, passing
    /// opener's 2♦/2♥/2♠; on by default.  Off-switch for the A/B.
    #[arg(long, default_value_t = false)]
    no_ns_garbage_stayman: bool,

    /// Disable opener's max-only right-siding relay over 1NT - 2♣ with both four-card
    /// majors (2NT = 16-17; responder names a major via 3♣/3♦, opener completes and
    /// declares); on by default.  Off-switch for the A/B.
    #[arg(long, default_value_t = false)]
    no_ns_stayman_both_majors: bool,

    /// Disable opener's max five-card-major jump over 1NT - 2♣ (3♥/3♠); on by
    /// default.  Off-switch for the A/B.
    #[arg(long, default_value_t = false)]
    no_ns_stayman_5card_max: bool,

    /// Disable the invitational 5-4-majors structure after 1NT (5♠4♥ Staymans and
    /// rebids 2♠; 5♥4♠ transfers to hearts and rebids 2NT/2♠); on by default.
    /// Off-switch for the A/B.
    #[arg(long, default_value_t = false)]
    no_ns_invitational_5card_majors: bool,

    /// Disable Crawling Stayman (superset of garbage: 4-4 majors short in diamonds
    /// — 4414/4405 — bid 2♣ and crawl opener's 2♦ to 2♥, pass-or-correct); on by
    /// default. Off-switch for the A/B.
    #[arg(long, default_value_t = false)]
    no_ns_crawling_stayman: bool,

    /// Disable responder's continuation after opener's 3OM-slam-try cue
    /// (`1NT - 2♣ - 2M - 3OM - 4x`): on, responder keycards or signs off in the major game
    /// instead of passing the cue out below game; on by default. Off-switch for the A/B.
    #[arg(long, default_value_t = false)]
    no_ns_stayman_cue_continuation: bool,

    /// Disable the longer-major discipline for minor-opening responses (1♠ on
    /// longer spades or 5-5, 1♥ up the line only on 4-4, with the M6.4
    /// classifier reading to match); on by default (the established American
    /// treatment — see `ReadingProfile::longer_major_response`). Off-switch for the A/B.
    #[arg(long, default_value_t = false)]
    no_ns_longer_major_response: bool,

    /// Disable the up-the-line completion of the natural minor tree (the
    /// 1♣ - 1♦ response, opener's 1♠ rebid over 1m - 1♥, opener's natural 2♣
    /// after 1♣ - 1♦); on by default, shipped jointly with XYZ. Off-switch for
    /// the A/B.
    #[arg(long, default_value_t = false)]
    no_ns_up_the_line: bool,

    /// Disable the 1M - 3NT choice-of-games response (3-4 card support, exactly
    /// (4333), 12-15 HCP; opener passes balanced, corrects to 4M with shape);
    /// on by default. Off-switch for the A/B (see `response.major_choice_of_games`).
    #[arg(long, default_value_t = false)]
    no_ns_major_choice_of_games: bool,

    /// Disable the fit leg of the major 2/1 game force (exactly 3-card
    /// support enters on `support_points(13..)` — the 2/1 as a preparation
    /// for 4M); on by default. Off-switch for the A/B (see
    /// `response.two_over_one_fit`).
    #[arg(long, default_value_t = false)]
    no_ns_two_over_one_fit: bool,

    /// The no-fit gauge of the major 2/1 game force:
    /// points13 (shipped default since `39a5eb6`) | hcp13 (superseded) | hcp12
    /// (see `response.two_over_one_gate`).  Must track the crate default: an
    /// unflagged run is the shipped system, and `bba-decompose` replays on
    /// crate defaults, so a stale value here shows up as a replay-verification
    /// miss and silently measures a system we do not ship.
    #[arg(long, default_value = "points13")]
    ns_two_over_one_gate: String,

    /// Natural per-call 2/1 suit lengths: `1♠ - 2♥` promises 5+ hearts, `1♠ - 2♣`
    /// allows 3+ clubs (the cheapest 2/1 catch-all); every other 2/1 keeps 4+.
    /// Off by default (uniform 4+) — on-switch for the A/B (see
    /// `response.two_over_one_natural_lengths`).
    #[arg(long, default_value_t = false)]
    ns_two_over_one_natural_lengths: bool,

    /// Bid `2♥` over `1♠` whenever hearts are the longest new suit (default
    /// off; see `response.two_over_one_hearts_first`).
    #[arg(long, default_value_t = false)]
    ns_two_over_one_hearts_first: bool,

    /// Raise `1M` to `2M` on three trumps and at most 9 HCP whatever the
    /// support points (default off; see `response.single_raise_gap`).
    #[arg(long, default_value_t = false)]
    ns_single_raise_gap: bool,

    /// Play `1♥ - 2♠` as a strong jump shift from N HCP, or `off` for the
    /// weak jump shift (`response.heart_spade_strong_jump_shift`, shipped
    /// default-on at 15 on 2026-11-29; `off` is the base arm of
    /// `scripts/ab-strong-jump-shift.sh`)
    #[arg(long, default_value = "15", value_name = "off|N")]
    ns_heart_spade_strong_jump_shift: String,

    /// Over `1♥`, bid `1♠` on a game force with four spades and a longer
    /// minor (`response.two_over_one_minor_before_spades`, **shipped
    /// default-on 2026-10-05**: the minor first, spades next round; this is the
    /// disarming flag and the control arm of
    /// `scripts/ab-two-over-one-minor-before-spades.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_two_over_one_minor_before_spades: bool,

    /// After a 2/1, jump to `3M` on a six-card major with extras even with a
    /// four-card side suit (`rebid.two_over_one_side_suit_first`, **shipped
    /// default-on 2026-10-05**: the side suit first; this is the disarming
    /// flag and the control arm of
    /// `scripts/ab-two-over-one-side-suit-first.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_two_over_one_side_suit_first: bool,

    /// After a 2/1, let opener reverse (`1♥ - 2m - 2♠`, `1♦ - 2♣ - 2M`) on any
    /// strength (`rebid.two_over_one_reverse_extras`, **shipped default-on
    /// 2026-10-05**: the reverse needs extras and the minimum rebids `2NT`;
    /// this is the disarming flag and the control arm of
    /// `scripts/ab-two-over-one-reverse-extras.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_two_over_one_reverse_extras: bool,

    /// Withhold opener's `3NT` over `1m - 1x` on a six-card minor and 18+ HCP,
    /// so every 16+ hand jumps to `3m` (`rebid.minor_jump_notrump`, **shipped
    /// default-on 2026-10-06**; this is the disarming flag and the control arm
    /// of `scripts/ab-minor-jump-notrump.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_minor_jump_notrump: bool,

    /// Responder's `4m` slam try over `1m - 1x - 3NT`: its HCP floor (default
    /// `9`), or `off` (`rebid.minor_jump_notrump_slam_try`, **shipped
    /// default-on 2026-10-06**; `off` is the control arm of
    /// `scripts/ab-minor-jump-notrump-slam.sh`)
    #[arg(long, default_value = "9", value_name = "off|HCP")]
    ns_minor_jump_notrump_slam_try: String,

    /// Agree hearts at `1♠ - 2♥ - 3♥`: responder's keycard ask from this many
    /// points, else `4♥`, or `off` (`game_force.heart_raise_keycard`, default
    /// off; `scripts/ab-heart-raise-keycard.sh`)
    #[arg(long, default_value = "off", value_name = "off|POINTS")]
    ns_heart_raise_keycard: String,

    /// Withhold opener's light accept over `1♥ - 1♠ - 2♥ - 3♥`
    /// (`rebid.heart_rebid_invite_accept`, **shipped default-on 2026-10-07**:
    /// 13+ points, or 12+ with seven hearts, instead of 14+; this is the
    /// disarming flag and the control arm of
    /// `scripts/ab-heart-rebid-invite-accept.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_heart_rebid_invite_accept: bool,

    /// Withhold responder's `4NT` keycard ask for hearts over `1♥ - 1♠ - 2♥`
    /// (16+) and `1♥ - 1♠ - 3♥` (14+) (`rebid.heart_rebid_keycard`, **shipped
    /// default-on 2026-10-07**; this is the disarming flag and the control arm
    /// of `scripts/ab-heart-rebid-keycard.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_heart_rebid_keycard: bool,

    /// Withhold responder's `3♣` fourth-suit game force over `1♥ - 1♠ - 2♦`
    /// and the `4♥` fast-arrival raise beside it
    /// (`rebid.diamond_rebid_fourth_suit`, **shipped default-on 2026-10-07**;
    /// this is the disarming flag and the control arm of
    /// `scripts/ab-diamond-rebid-fourth-suit.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_diamond_rebid_fourth_suit: bool,

    /// Over opener's answer to the fourth suit in `1♥ - 1♠ - 2♣ - 2♦`,
    /// responder asks keycards on 16+ points with a known fit
    /// (`rebid.fourth_suit_keycard`, default off;
    /// `scripts/ab-fourth-suit-keycard.sh`)
    #[arg(long, default_value_t = false)]
    ns_fourth_suit_keycard: bool,

    /// Withhold opener's natural `3♣` / `3♦` jump shift over `1♥ - 1♠`
    /// (five hearts, 4+ minor, 18+ points) and responder's answers
    /// (`rebid.heart_spade_jump_shift`, **shipped default-on 2026-10-08**;
    /// this is the disarming flag and the control arm of
    /// `scripts/ab-heart-spade-jump-shift.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_heart_spade_jump_shift: bool,

    /// Withhold responder's answers to opener's `1m - 1M - 3x` jump shift and
    /// opener's rebids over them (`rebid.minor_jump_shift_answers`, shipped
    /// default-on 2026-11-07; the control arm of
    /// `scripts/ab-strong-jump-rebids.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_minor_jump_shift_answers: bool,

    /// Withhold the slam rungs over the `1m - 1M - 3x` jump-shift answers
    /// (`rebid.minor_jump_shift_slam`, shipped default-on 2026-11-07; the
    /// control arm of round 3 of `scripts/ab-strong-jump-rebids.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_minor_jump_shift_slam: bool,

    /// Withhold opener's `4M` on a seven-card major and the `3NT` pull on a
    /// six-card major with a singleton over the `3M` jump rebid
    /// (`rebid.major_jump_rebid_shape`, shipped default-on 2026-11-07; the
    /// control arm of `scripts/ab-strong-jump-rebids.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_major_jump_rebid_shape: bool,

    /// Restore opener's old spade raise ladder after `1x - 1♠` (12–15 /
    /// 16–18 / 19+) instead of 12–14 / 15–16 / 17+
    /// (`rebid.spade_raise_ladder`, shipped default-on 2026-11-08; the
    /// control arm of `scripts/ab-spade-raise-ladder.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_spade_raise_ladder: bool,

    /// Points floor of opener's `3♥` raise after `1m - 1♥`
    /// (`rebid.heart_raise_invite`, default 15, 16 before 2026-11-10;
    /// `scripts/ab-heart-raise-ladder.sh`)
    #[arg(long, default_value_t = 15)]
    ns_heart_raise_invite: u8,

    /// Points floor of opener's `4♥` raise after `1m - 1♥`
    /// (`rebid.heart_raise_game`, default 17, 19 before 2026-11-10;
    /// `scripts/ab-heart-raise-ladder.sh`)
    #[arg(long, default_value_t = 17)]
    ns_heart_raise_game: u8,

    /// Author responder's `3♠` / `4♠` answers after `1x - 1♠`
    /// (`rebid.spade_raise_answers`, default off; a test arm of
    /// `scripts/ab-spade-raise-ladder.sh`)
    #[arg(long, default_value_t = false)]
    ns_spade_raise_answers: bool,

    /// Responder's points floor for RKCB over opener's 15–16 `3♠` after
    /// `1x - 1♠` (`rebid.spade_raise_three_ask`, default 14; inert without
    /// `--ns-spade-raise-answers`)
    #[arg(long, default_value_t = 14)]
    ns_spade_raise_three_ask: u8,

    /// Responder's points floor for RKCB over opener's 17+ `4♠` after
    /// `1x - 1♠` (`rebid.spade_raise_four_ask`, default 12; inert without
    /// `--ns-spade-raise-answers`)
    #[arg(long, default_value_t = 12)]
    ns_spade_raise_four_ask: u8,

    /// Keep responder's game over `1♥ - 1♠ - 2♠` on 12+
    /// (`rebid.spade_raise_game`, shipped default-on 2026-11-09; the base
    /// arm of a re-run of `scripts/ab-spade-raise-game.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_spade_raise_game: bool,

    /// Opener's splinter raise after `1x - 1♠` on a singleton or void with
    /// at most N HCP — 1 is BBA's small-singleton rule, 4 (the default) any
    /// singleton — or `off` (`rebid.spade_raise_splinter`, **shipped
    /// default-on 2026-11-10**; `off` is the base arm of
    /// `scripts/ab-spade-raise-splinter.sh`)
    #[arg(long, default_value = "4", value_name = "off|N")]
    ns_spade_raise_splinter: String,

    /// Opener's splinter raise after `1m - 1♥` (`3♠` / `4m`), the heart
    /// mirror, on a singleton or void with at most N HCP — 4 (the default)
    /// any singleton — or `off` (`rebid.heart_raise_splinter`, **shipped
    /// default-on 2026-11-11**; `off` is the base arm of
    /// `scripts/ab-heart-raise-splinter.sh`)
    #[arg(long, default_value = "4", value_name = "off|N")]
    ns_heart_raise_splinter: String,

    /// Keep responder's `3♥` raise over `1♠ - 1NT - 2♥` on 10–12, no `4♥`
    /// (`rebid.forcing_notrump_heart_game`, shipped default-on 2026-11-09;
    /// the base arm of `scripts/ab-forcing-notrump-heart-game.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_forcing_notrump_heart_game: bool,

    /// Responder's `4♥` over `1♠ - 1NT - 2♥` on five hearts and 9 HCP
    /// (`rebid.forcing_notrump_heart_game_five`, default off; the `five` arm
    /// of `scripts/ab-forcing-notrump-heart-game.sh` round 3)
    #[arg(long, default_value_t = false)]
    ns_forcing_notrump_heart_game_five: bool,

    /// Withhold opener's invitational 15–17 two-suiter rebids over the forcing
    /// `1NT` (`rebid.forcing_nt_two_suiter`, shipped default-on; the control
    /// arm of the issue #7 re-measure in `scripts/ab-non-inferiority.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_forcing_nt_two_suiter: bool,

    /// Withhold opener's `2♥` before the sixth spade on 6♠4♥ after
    /// `1♠ - 1NT` (`rebid.forcing_nt_six_four_hearts`, shipped default-on;
    /// the control arm of `scripts/ab-forcing-nt-six-four.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_forcing_nt_six_four_hearts: bool,

    /// Withhold opener's `2♥` before the sixth spade on 6♠4♥ after
    /// `1♠ - 2m` and the `4♠` over `2♥ - 3NT`
    /// (`rebid.two_over_one_six_four_hearts`, shipped default-on; the control
    /// arm of `scripts/ab-two-over-one-six-four.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_two_over_one_six_four_hearts: bool,

    /// Turn off responder's quantitative `4NT` on 18+ HCP after a no-fit
    /// 2/1, restoring the uncapped `3NT` (`rebid.two_over_one_quantitative`,
    /// shipped default-on; the control arm of
    /// `scripts/ab-two-over-one-quantitative.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_two_over_one_quantitative: bool,

    /// Turn off opener's quantitative raise of responder's capped `3NT`
    /// after a 2/1: `6NT` on 18+ HCP, `4NT` on 16–17
    /// (`rebid.two_over_one_opener_invite`, default on since 2026-11-11;
    /// `scripts/ab-two-over-one-opener-invite.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_two_over_one_opener_invite: bool,

    /// Turn off responder's lowered quantitative bands after opener's
    /// reverse in a 2/1: `3NT` 13–15, `4NT` 16, `6NT` 17+, opener accepting
    /// on 15+ (`rebid.two_over_one_reverse_quantitative`, default on since
    /// 2026-11-12; `scripts/ab-two-over-one-reverse-quantitative.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_two_over_one_reverse_quantitative: bool,

    /// Keep the quantitative bands after opener raises responder's minor in
    /// a 2/1 (`1M - 2m - 3m`, `1♦ - 2♣ - 3♣`) instead of `4NT` RKCB for the
    /// minor (`rebid.two_over_one_minor_raise_keycard`, default on; the off
    /// arm of `scripts/ab-two-over-one-minor-raise-keycard.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_two_over_one_minor_raise_keycard: bool,

    /// Rebid `1M` ahead of the balanced 18–19 `2NT` after `1♣ - 1♦`, which
    /// denies a four-card major
    /// (`rebid.one_club_one_diamond_two_notrump_first`, default on; the off
    /// arm of `scripts/ab-one-club-one-diamond-two-notrump.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_one_club_one_diamond_two_notrump_first: bool,

    /// Put the quantitative notrump lanes back on their two-point invites
    /// and maximum-only accepts, with no `6NT` on a certain 32 HCP
    /// (`notrump.quantitative_thirty_two`, default on; the off arm of
    /// `scripts/ab-quantitative-thirty-two.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_quantitative_thirty_two: bool,

    /// Complete `2NT - 3♦/3♥` at three even with four-card support
    /// (`notrump.two_notrump_super_accept`, default on; the off arm of
    /// `scripts/ab-two-notrump-super-accept.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_two_notrump_super_accept: bool,

    /// Gate the `1m - 1M - 2NT` checkback's keycard asks on raw HCP (14+ on
    /// the 5-3 fit, 12+ on the 6-2) again, not support points
    /// (`notrump.rebid_checkback_shape_keycard`, **shipped default-on
    /// 2026-11-25**; the base arm of
    /// `scripts/ab-rebid-checkback-shape-keycard.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_rebid_checkback_shape_keycard: bool,

    /// Author responder's rebid over the plain `3M` completion of a `2NT`
    /// transfer instead of leaving it to the floor
    /// (`notrump.two_notrump_transfer_rebid`, default off; the on arm of
    /// `scripts/ab-two-notrump-transfer-rebid.sh`)
    #[arg(long, default_value_t = false)]
    ns_two_notrump_transfer_rebid: bool,

    /// Invite with `2NT` over `1♥ - 1♠ - 2♥` on a misfit 10–11 again instead
    /// of passing (`rebid.heart_rebid_misfit_pass`, **shipped default-on
    /// 2026-11-25**; the base arm of `scripts/ab-heart-spade-tails.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_heart_rebid_misfit_pass: bool,

    /// Raise opener's `2m` in `1♥ - 1♠ - 2m` to `3m` on five-card support
    /// only, as before (`rebid.minor_rebid_four_card_raise`, **shipped
    /// default-on 2026-11-25**; the base arm of `scripts/ab-heart-spade-tails.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_minor_rebid_four_card_raise: bool,

    /// Drop responder's invitational `3♠` (six spades) and `4♠` (seven) over
    /// `1♥ - 1♠ - 2m` (`rebid.spade_jump_rebid_invite`, **shipped default-on
    /// 2026-11-25**; the base arm of `scripts/ab-heart-spade-tails.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_spade_jump_rebid_invite: bool,

    /// Drop a misfit responder's spade calls over `1♥ - 1♠ - 2♥` (`2♠` to
    /// play, `3♠` invitational, `4♠`; `rebid.heart_rebid_spade_rebid`,
    /// **shipped default-on 2026-11-25**; the base arm of
    /// `scripts/ab-heart-rebid-spade-rebid.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_heart_rebid_spade_rebid: bool,

    /// Opener's support-point floor for the `4NT` keycard ask over the choice-
    /// of-games `1M - 3NT`, or `off` (`response.choice_of_games_keycard`,
    /// **shipped default 18 2026-11-24**; `off` is the base arm of
    /// `scripts/ab-choice-of-games-keycard.sh`)
    #[arg(long, default_value = "18", value_name = "off|POINTS")]
    ns_choice_of_games_keycard: String,

    /// Play the Meckstroth `2NT` adjunct over the forcing `1NT` instead of
    /// the natural jump shifts (`rebid.meckstroth_adjunct`, default off; it
    /// displaces `rebid.forcing_nt_jump_shifts`, so this is the jump shifts'
    /// control arm in `scripts/ab-non-inferiority.sh`)
    #[arg(long, default_value_t = false)]
    ns_meckstroth_adjunct: bool,

    /// Play the `1NT` response to `1M` forcing: opener never passes it
    /// (`rebid.semiforcing_notrump`, **shipped default-on 2026-11-27**; the
    /// control arm of `scripts/ab-bws.sh`'s `sf`)
    #[arg(long, default_value_t = false)]
    no_ns_semiforcing_notrump: bool,

    /// Let responder's `4♥` over `1♥ - 1NT - 2♠` take a doubleton
    /// (`rebid.forcing_nt_reverse_heart_game`, default off; the #7 repair)
    #[arg(long, default_value_t = false)]
    ns_forcing_nt_reverse_heart_game: bool,

    /// Let opener's `1♥ - 1NT - 2♠` reverse take six hearts
    /// (`rebid.forcing_nt_reverse_five_hearts`, **shipped default-on
    /// 2026-10-15**; this is the off arm)
    #[arg(long, default_value_t = false)]
    no_ns_forcing_nt_reverse_five_hearts: bool,

    /// Drop the 15 HCP floor on opener's `1♥ - 1NT - 2♠` reverse
    /// (`rebid.forcing_nt_reverse_hcp_floor`, **shipped default-on
    /// 2026-10-15**; this is the off arm)
    #[arg(long, default_value_t = false)]
    no_ns_forcing_nt_reverse_hcp_floor: bool,

    /// Withhold the 5♠4♥ / 5-5 `2♥` before `2♠` after `1m - 1♠ - 1NT`
    /// (`rebid.xyz_second_major_first`, **shipped default-on 2026-10-14**;
    /// this is the off arm)
    #[arg(long, default_value_t = false)]
    no_ns_xyz_second_major_first: bool,

    /// Withhold opener's minimum `2♠` preference over the invitational 5♠4♥
    /// `2♥` after `1m - 1♠ - 1NT - 2♣ - 2♦` (`rebid.xyz_invite_spade_preference`,
    /// **shipped default-on 2026-10-15**; this is the off arm)
    #[arg(long, default_value_t = false)]
    no_ns_xyz_invite_spade_preference: bool,

    /// Withhold opener's 3-3 `2♠` correction of XYZ's weak 5♠4♥ `2♥`, and
    /// responder's pass of it (`rebid.xyz_weak_spade_preference`, **shipped
    /// default-on 2026-10-16**; this is the off arm)
    #[arg(long, default_value_t = false)]
    no_ns_xyz_weak_spade_preference: bool,

    /// Responder's points floor for the XYZ relay invite after `1x - 1y - 1NT`
    /// (`rebid.xyz_notrump_invite_floor`); below it, a hand with no suit
    /// invite passes `1NT`.  11 is shipped (2026-11-06); 10 is the old relay.
    #[arg(long, default_value_t = 11)]
    ns_xyz_notrump_invite_floor: u8,

    /// Opener's points floor for accepting XYZ's `2NT` invite
    /// (`rebid.xyz_notrump_accept`).  13 is shipped (2026-11-06); 14 is the old table.
    #[arg(long, default_value_t = 13)]
    ns_xyz_notrump_accept: u8,

    /// Turn OFF responder's `6m` on a known fit in opener's minor after XYZ's
    /// `2♦` game force (`rebid.xyz_minor_slam`, crate default on).  The `off`
    /// arms of `scripts/ab-xyz-minor-slam.sh`.
    #[arg(long, default_value_t = false)]
    no_ns_xyz_minor_slam: bool,

    /// Withhold responder's invitational `3♥` after `1♠ - 1NT`
    /// (`rebid.forcing_notrump_suit_invite`, **shipped default-on
    /// 2026-10-05**: six hearts and 10–12 HCP over any rebid but `2♥`; this is
    /// the disarming flag and the control arm of
    /// `scripts/ab-forcing-notrump-suit-invite.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_forcing_notrump_suit_invite: bool,

    /// Withhold responder's doubleton `3M` raise over opener's six-card `2M`
    /// rebid (`rebid.forcing_notrump_doubleton_raise`, **shipped default-on
    /// 2026-10-06**; this is the disarming flag and the control arm of
    /// `scripts/ab-forcing-notrump-doubleton-raise.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_forcing_notrump_doubleton_raise: bool,

    /// Withhold responder's `3♥` raise of opener's `2♥` after `1♠ - 1NT`
    /// (`rebid.forcing_notrump_heart_raise`, **shipped default-on 2026-10-06**;
    /// this is the disarming flag and the control arm of
    /// `scripts/ab-forcing-notrump-heart-raise.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_forcing_notrump_heart_raise: bool,

    /// Disable the XYZ two-way checkback after three one-level bids (2♣
    /// puppets 2♦ for sign-off or invite, 2♦ game-forces); on by default.
    /// Off-switch for the A/B.
    #[arg(long, default_value_t = false)]
    no_ns_xyz: bool,

    /// Enable New Minor Forcing in place of XYZ on the four `1m - 1M - 1NT` slots
    /// (opt-in, off by default): responder's two-of-the-new-minor is an
    /// invitational-or-better checkback promising a five-card major.
    #[arg(long, default_value_t = false)]
    ns_new_minor_forcing: bool,

    /// Author opener's major game tries after a single raise (`1M - 2M`): a
    /// long-suit try, the general re-raise, or a keycard-asking maximum
    /// (shipped default-on; see `response.major_game_tries`).
    #[arg(long, default_value_t = false)]
    no_ns_major_game_tries: bool,

    /// Keep the `4NT` ask on every 22+ hand over `1M - 2M`
    /// (`response.major_raise_slam_try`, **shipped default-on 2026-10-02**: a
    /// 22+ hand with a four-card side suit makes the long-suit try instead;
    /// this is the disarming flag and the control arm of
    /// `scripts/ab-major-raise-slam-try.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_major_raise_slam_try: bool,

    /// Disable opener's limit-raise acceptance ladder after `1M - 3M`
    /// (shipped default-on; see `response.limit_raise_acceptance`).
    #[arg(long, default_value_t = false)]
    no_ns_limit_raise_acceptance: bool,

    /// Disable opener's answer to partner's cue-raise (`1M (ovc) cue -`)
    /// (shipped default-on; see `competition.cue_raise_answer`).
    #[arg(long, default_value_t = false)]
    no_ns_cue_raise_answer: bool,

    /// Disable opener's answer to a *minor*-opening cue-raise
    /// (`1m (ovc) cue -`) (default-on; see `competition.cue_minor_raise_answer`).
    #[arg(long, default_value_t = false)]
    no_ns_cue_minor_raise_answer: bool,

    /// Withhold opener's answer to the Modern negative double of a one-level
    /// major overcall (`1m (1♥) X -`, `1m (1♠) X -`), leaving it to the floor
    /// (default on; see `competition.modern_double_answer`).
    #[arg(long, default_value_t = false)]
    no_ns_modern_double_answer: bool,

    /// Withhold opener's answer to the both-majors Modern double
    /// `1♣ (1♦) X -` and the doubler's second turn, leaving both to the floor
    /// (default on; see `competition.modern_double_both_majors`).
    #[arg(long, default_value_t = false)]
    no_ns_modern_double_both_majors: bool,

    /// Keep the old responder's double of the other-major overcall
    /// (`1♥ (1♠)`, `1♥ (2♠)`, `1♠ (2♥)`), four-plus of their suit, instead of
    /// the minors takeout (default on; see
    /// `competition.other_major_takeout_double`).
    #[arg(long, default_value_t = false)]
    no_ns_other_major_takeout_double: bool,

    /// Disable responder's structure over their two-suiters over our 1M — UvU
    /// over their both-minors `(2NT)`, the raise structure over their Michaels
    /// cue, and the two-suiter inference reading (shipped default-on; see
    /// `competition.uvu_over_majors`).
    #[arg(long, default_value_t = false)]
    no_ns_uvu_over_majors: bool,

    /// Author responder's structure over their both-majors Michaels cue of our
    /// minor (`1♣ (2♣)` / `1♦ (2♦)`) — cues split limit-raise/GF, X = values
    /// with a punishable major (default off; unmeasurable vs BBA, whose live
    /// engine never bids the cue; see `competition.uvu_over_minors`).
    #[arg(long, default_value_t = false)]
    ns_uvu_over_minors: bool,

    /// Author our contested weak twos — business XX + systems-on Ogust over
    /// their double, Ogust-when-legal / values-X / preemptive raises over
    /// their overcall (default off; see `competition.weak_two_competition`).
    #[arg(long, default_value_t = false)]
    ns_weak_two_comp: bool,

    /// Disable our contested strong 2♣ — systems-on over their double,
    /// natural GF / values-X / waiting-pass + forced reopening over their
    /// overcall (shipped default-on; see `competition.strong_two_competition`).
    #[arg(long, default_value_t = false)]
    no_ns_strong_two_comp: bool,

    /// Disable opener's support double/redouble on `1♥ - 1♠` (shipped
    /// default-on; see `competition.major_support_double`).
    #[arg(long, default_value_t = false)]
    no_ns_major_support_double: bool,

    /// Author responder's natural free bids over an overcall — 1-level new
    /// suit 5+ & 6+, 2-level non-jump 5+ & 10+, 1NT/2NT with a stopper
    /// (default off; implied by --ns-negative-double-shape modern|cachalot;
    /// see `competition.free_bids`).
    #[arg(long, default_value_t = false)]
    ns_free_bids: bool,

    /// Minimum points/HCP for the 1-level free bids (default 6; sweep to 8+ to
    /// trim the free-bid family's vulnerable-PD leak; see `competition.free_bid_floor`).
    #[arg(long, default_value_t = 6)]
    ns_free_bid_floor: u8,

    /// Minimum HCP for the free 1NT (`1X (1Y) 1NT`), decoupled from the suit
    /// floor above (default 6; see `competition.free_1nt_floor`).
    #[arg(long, default_value_t = 6)]
    ns_free_1nt_floor: u8,

    /// Gate the vulnerable free bids on quality: a vulnerable 1-level new suit
    /// needs two of the top three honors, and the free 1NT is not authored
    /// vulnerable (default off; see `competition.free_bid_quality`).
    #[arg(long, default_value_t = false)]
    ns_free_bid_quality: bool,

    /// The negative-double school over our minor openings:
    /// modern (shipped default) | both-majors | cachalot | sputnik
    /// (see `competition.negative_double_shape`; all but both-majors imply the free
    /// bids and opener's forcing answers to them).
    #[arg(long, default_value = "modern")]
    ns_negative_double_shape: String,

    /// Responder's non-jump 2-level new suit over their overcall:
    /// forcing (shipped default — forcing one round) | negative (classic NFB:
    /// non-forcing 5-11 with a 6+ suit or strong 5-carder; stronger long-suit
    /// hands double then bid, forcing to game) | transfer (2-level slots swap
    /// and opener completes; see `competition.free_bid_style`).
    #[arg(long, default_value = "forcing")]
    ns_free_bid_style: String,

    /// Author responder's structure over their jump / 3-level overcalls
    /// (2NT < bid ≤ 3♠): negative X through 3♠, forcing new suits, 3NT with a
    /// stopper (default off; see `competition.high_overcall_responses`).
    #[arg(long, default_value_t = false)]
    ns_high_overcall: bool,

    /// Author responder's structure over their three-level overcall of our
    /// `1NT` (`(3♣)`–`(3♠)`, natural seven-card preempts): forcing three-level
    /// suits, natural four-level bids, takeout `X`, `3NT`, and opener's one
    /// answer to each.  **Engine default ON since 2026-08-18**; pass `false`
    /// for the pre-ship arm.  Unset = the engine default; see
    /// `competition.nt_high_overcall_responses`.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    ns_nt_high_overcall: Option<bool>,

    /// Require a stopper for responder's direct `3NT` over their *three-level*
    /// overcall of our `1NT` — the three-level table's own copy of
    /// --ns-direct-3nt-stopper, which it cannot share (the paired arm that
    /// dropped the shared bit won this lane and lost the takeout-double advance
    /// the shared bit also governs).  **Engine default OFF since 2026-08-18**
    /// — no stopper needed, because partner opened 1NT; pass `true` for the
    /// pre-flip arm.  Unset = the engine default.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    ns_nt_high_overcall_3nt_stopper: Option<bool>,

    /// Play transfers over their `(3♣)` overcall of our `1NT` (`3♦`/`3♥` to
    /// the majors, INV+ and completed at game; `3♠` to diamonds).  Implies
    /// --ns-nt-high-overcall; does nothing without it.  Unset = the engine
    /// default (off while the A/B runs); see `competition.nt_3c_transfers`.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    ns_nt_3c_transfers: Option<bool>,

    /// Opener answers responder's takeout double of their three-level overcall
    /// in the shown major at its **cheapest legal** level, even when that is
    /// the four level — only their `(3♠)` has one.  Implies
    /// --ns-nt-high-overcall; does nothing without it.  **Engine default ON
    /// since 2026-08-19**; pass `false` for the pre-ship arm.  Unset = the
    /// engine default; see `competition.nt_high_overcall_x_major_at_four`.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    ns_nt_high_overcall_x_major_at_four: Option<bool>,

    /// Opener may leave in responder's takeout double of their three-level
    /// overcall, converting it to penalty, holding FOUR cards in their suit.
    /// Implies --ns-nt-high-overcall; does nothing without it.  **Engine
    /// default ON since 2026-08-20**; pass `false` for the pre-ship arm.
    /// Unset = the engine default; see
    /// `competition.nt_high_overcall_x_leave_in`.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    ns_nt_high_overcall_x_leave_in: Option<bool>,

    /// Extend that leave-in to three cards headed by two of the top three
    /// honors, i.e. the full v2 candidate gate rather than the length half.
    /// Implies --ns-nt-high-overcall-x-leave-in; does nothing without it.
    /// Unset = the engine default (off); see
    /// `competition.nt_high_overcall_x_leave_in_three`.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    ns_nt_high_overcall_x_leave_in_three: Option<bool>,

    /// Keep the leave-in at unfavourable too (we vulnerable, they not), the
    /// pre-2026-10-17 treatment
    ///
    /// `competition.nt_high_overcall_x_leave_in_unless_unfavourable`, default
    /// **on** since 2026-10-17; the other three vulnerabilities are
    /// byte-identical.
    #[arg(long, default_value_t = false)]
    no_ns_nt_high_overcall_x_leave_in_unless_unfavourable: bool,

    /// Require a stopper for responder's *direct* `3NT` over their overcall of
    /// our `1NT`.  Unset tracks the shipped engine default (on); pass `false`
    /// for the no-gate arm ("partner can hold the stopper").  Shared by the
    /// two-level Lebensohl lane and the three-level table; see
    /// `competition.direct_3nt_stopper`.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    ns_direct_3nt_stopper: Option<bool>,

    /// Re-enable our takeout double on a flat 4-3-3-3 weaker than a 1NT opening
    /// (12–14 HCP flat 4333) — the default suppresses it and routes to Pass
    /// (shipped default-on; see `DefenseKnobs::suppress_flat_4333_takeout`).
    #[arg(long, default_value_t = false)]
    no_ns_suppress_flat_4333_takeout: bool,

    /// Re-enable our takeout double on a weak `5-3-3-2` (12–13 HCP) — the default
    /// routes it to a natural overcall of the five-card suit (a 5-3-3-2 has no
    /// 4-card major, so the double cannot find a fit; shipped default-on; see
    /// `DefenseKnobs::suppress_5332_takeout`).
    #[arg(long, default_value_t = false)]
    no_ns_suppress_5332_takeout: bool,

    /// Route a weak `4-4-3-2` (12–13 HCP) to Pass when the opponents opened a
    /// **major** (opt-in; see `DefenseKnobs::suppress_4432_vs_major`).
    #[arg(long, default_value_t = false)]
    ns_suppress_4432_vs_major: bool,

    /// Route a weak `4-4-3-2` (12–13 HCP) to Pass when the opponents opened a
    /// **minor** (opt-in; see `DefenseKnobs::suppress_4432_vs_minor`).
    #[arg(long, default_value_t = false)]
    ns_suppress_4432_vs_minor: bool,

    /// Re-enable our takeout double on a hand with an unbid five-card **major** —
    /// the default routes it to a natural overcall of the major (show the suit
    /// rather than double into partner's short suit; shipped default-on; see
    /// `DefenseKnobs::suppress_5card_major_takeout`).
    #[arg(long, default_value_t = false)]
    no_ns_suppress_5card_major_takeout: bool,

    /// Bar our takeout double on a hand with an unbid **six-card minor** — the
    /// same argument as the five-card major, one card further (opt-in; see
    /// `DefenseKnobs::suppress_long_minor_takeout`).
    #[arg(long, default_value_t = false)]
    ns_suppress_long_minor_takeout: bool,

    /// Let the strong takeout double reach one HCP lower for hands that would
    /// otherwise have to overcall at the **two** level, and author the doubler's
    /// rebids over a minimum advance (opt-in; see
    /// `DefenseKnobs::defensive_seam_split`).
    #[arg(long, default_value_t = false)]
    ns_defensive_seam_split: bool,

    /// Disable the **rich advance** of partner's takeout double of a one-opening
    /// (`(1t) X - ?`) — revert to the flat advance without the cue + notrump
    /// invite/force ladder (shipped default-on; see `defense.rich_advance_double_enabled`).
    #[arg(long, default_value_t = false)]
    no_ns_rich_advance: bool,

    /// Add the **jump-cue Rubens transfer** layer on top of the rich advance (a
    /// transfer to a 5+ unbid major; no-op unless `--ns-rich-advance`; opt-in,
    /// see `defense.advance_rubens_enabled`).
    #[arg(long, default_value_t = false)]
    ns_advance_rubens: bool,

    /// Disable the advancer's **invitational minor jump** on the rich advance — a
    /// three-level minor jump = 5+ one-suiter, 10–12, denying a 4-card unbid major
    /// (with the doubler's stopper-ask cue continuation) — revert that rung to the
    /// floor (shipped default-on; no-op unless `--ns-rich-advance`; see
    /// `defense.advance_minor_jump_enabled`).
    #[arg(long, default_value_t = false)]
    no_ns_advance_minor_jump: bool,

    /// Disable the **doubler's accept/decline of the advancer's `2NT` invite** on
    /// the rich advance (Pass = decline, 3NT = accept to play, new 5-card major =
    /// game-forcing) — revert to the floor, which passes `2NT` even holding a game
    /// (shipped default-on; no-op unless the rich advance is on; see
    /// `defense.advance_2nt_continuation_enabled`).
    #[arg(long, default_value_t = false)]
    no_ns_advance_2nt_continuation: bool,

    /// Advance partner's takeout double with the **highest-ranking** eligible
    /// suit rather than the **longest** (higher-ranking on a tie); also governs
    /// the rich advance's weak natural and forced-suit picks (shipped default-on
    /// = longest; see `defense.longest_first_advance_enabled`).
    #[arg(long, default_value_t = false)]
    no_ns_longest_advance: bool,

    /// The advancer's **weak** penalty pass of partner's takeout double yields
    /// to a 4+ unbid major: below the 10+ cue band the hand bids the ladder
    /// instead of sitting; strong sits stand (default off; see
    /// `defense.advance_pass_yield_major_enabled`).
    #[arg(long, default_value_t = false)]
    ns_advance_pass_yield: bool,

    /// Swap the advancer's 4-card penalty-pass quality gate from two top
    /// honors to a per-suit HCP floor N — 5 admits exactly AJxx, 6 instead
    /// drops bare KQxx — rich advance only (default: the honor gate; see
    /// `defense.advance_sit_hcp_gate`).
    #[arg(long, value_name = "N")]
    ns_advance_sit_hcp: Option<u8>,

    /// Disable opener's balanced `1NT` rebid after `1m - 1M` — revert a balanced
    /// 12–14 with a five-card minor to the natural `2m` (shipped default-on; see
    /// `rebid.balanced_1nt_rebid`).
    #[arg(long, default_value_t = false)]
    no_ns_balanced_1nt_rebid: bool,

    /// Rebid the minor on a minimum 5m-4♥ over `1m - 1♠`
    /// (`rebid.unbalanced_1nt_rebid`, **shipped default-on 2026-10-05**: the
    /// `1NT` rebid; this is the disarming flag and the control arm of
    /// `scripts/ab-unbalanced-1nt-rebid.sh`)
    #[arg(long, default_value_t = false)]
    no_ns_unbalanced_1nt_rebid: bool,

    /// Disable opener's strength-showing rebid ladder after a minor opening and a
    /// one-level response — revert jump-rebid / reverse / jump-shift to the
    /// minimum natural rebid (shipped default-on; see `ReadingProfile::opener_extras_ladder`).
    /// BBA-gap bucket #3.
    #[arg(long, default_value_t = false)]
    no_ns_opener_extras_ladder: bool,

    /// Disable opener's major jump-rebid rung (`1♥ - 1♠ - 3♥`, `1M - 1NT - 3M`)
    /// on a six-card major with 16+ and responder's continuation over it — the
    /// major-opening half of the extras ladder (shipped default-on; see
    /// `ReadingProfile::opener_major_jump_rebid`).
    #[arg(long, default_value_t = false)]
    no_ns_opener_major_jump_rebid: bool,

    /// Disable opener's third-call table after responder raises opener's second
    /// suit in a 2/1 auction (`1M - 2r - 2x - 3x`) — drop that node to the floor
    /// (shipped default-on; see `game_force.second_suit_agreement`).  Constructive
    /// book re-audit candidate #1: two rules, `points(15..)` RKCB else an
    /// unconditional sign-off, the retired backstop's signature.
    #[arg(long, default_value_t = false)]
    no_ns_second_suit_agreement: bool,

    /// Disable opener's third call after trump is agreed at `1M - 2r - R - 3M`
    /// — drop that node to the floor (shipped default-on; see
    /// `game_force.opener_third`).  Re-audit candidate #2: the deletion measures
    /// +0.437/+0.527 plain per divergent but leaves the floor unable to ask
    /// keycards at all here, so it is *not* shipped.
    #[arg(long, default_value_t = false)]
    no_ns_opener_third: bool,

    /// Restore the retired 2/1 game backstop — the three-rule table (4♥/4♠/3NT)
    /// that used to answer every game-forcing continuation the authored rounds
    /// miss.  Shipped off since 2026-07-20; those nodes now fall to the
    /// BBA-distilled floor (see `game_force.game_backstop`).
    #[arg(long, default_value_t = false)]
    ns_game_backstop: bool,

    /// Drop the floor's 2/1 game force, letting it pass below game in an
    /// established two-over-one.  The authored book holds the force by omission;
    /// the floor needs telling, and without this it abandoned partner's 2/1 on
    /// 24% of the boards the backstop deletion touched (shipped default-on; see
    /// `DecisionProfile::two_over_one_force`).
    #[arg(long, default_value_t = false)]
    no_ns_two_over_one_force: bool,

    /// Stop flooring partner's shown strength at the 13 points a two-over-one
    /// promised, on the floor's slam-entry gate.  The 2/1 response is alerted, so
    /// its natural reading is suppressed and the rule's `points(13..)` gate
    /// projects to no high-card floor at all — partner reads as *zero* through
    /// the whole game force and the floor can never reach the slam-entry
    /// threshold.  Shipped default-on; see `InstinctProfile::two_over_one_slam_strength`.
    #[arg(long, default_value_t = false)]
    no_ns_two_over_one_slam_strength: bool,

    /// Disable the competitive long-suit rebid — opener's/overcaller's rebid of a
    /// 6+ suit in competition (2-level any, 3-level needs 7 cards or a good six)
    /// instead of a forced takeout double (shipped default-on; see
    /// `InstinctKnobs::competitive_rebid`).
    #[arg(long, default_value_t = false)]
    no_ns_competitive_rebid: bool,

    /// Disable opener's balanced-18-19 notrump actions in a `1X (1Y) …` auction
    /// the floor otherwise passes out: reopening 1NT, 3NT over responder's free
    /// 1NT, and responder's raise (default-on; see `InstinctKnobs::reopening_notrump`).
    #[arg(long, default_value_t = false)]
    no_ns_reopening_notrump: bool,

    /// Disable the rein on a minimum takeout doubler that over-raises partner's
    /// forced advance of our double into a doubled game (default-on; see
    /// `InstinctProfile::rein_advance_raise`).
    #[arg(long, default_value_t = false)]
    no_ns_rein_advance_raise: bool,

    /// Disable the advance of partner's takeout double over their redouble
    /// (default on; see `InstinctProfile::redoubled_takeout_runout`): over
    /// `… (bid) X (XX)` the advancer passes the redouble out instead of
    /// bidding as over a pass.
    /// Ladder rules, so inert under the net floor; measure with `--our-floor
    /// american-instinct`.
    #[arg(long, default_value_t = false)]
    no_ns_redoubled_takeout_runout: bool,

    /// Disable opener's authored raise of a Cachalot X transfer when LHO
    /// competes over it (default-on; Cachalot only; see
    /// `competition.cachalot_contested_x`).
    #[arg(long, default_value_t = false)]
    no_ns_cachalot_contested_x: bool,

    /// Disable responder's structure over their takeout double of our 1-suit
    /// opening: Jordan/Truscott 2NT, value XX, preemptive jump-raise flip,
    /// weak NF 2-level suits (shipped default-on; see `competition.jordan_truscott`).
    #[arg(long, default_value_t = false)]
    no_ns_jordan_truscott: bool,

    /// Withhold responder's authored second turn after the weak new suit
    /// over their double, `1o (X) 2y - 3y -`, leaving it to the systems-on
    /// rebase (default on; see `competition.weak_new_suit_rebid`).
    #[arg(long, default_value_t = false)]
    no_ns_weak_new_suit_rebid: bool,

    /// Withhold opener's strong-hand rebids over the weak new suit,
    /// `1o (X) 2y -` (default on; see `competition.weak_new_suit_extras`).
    #[arg(long, default_value_t = false)]
    no_ns_weak_new_suit_extras: bool,

    /// Minimum length of responder's weak new suit at the two level over
    /// their double, `1o (X) 2y` (see `competition.weak_new_suit_length`).
    #[arg(long, default_value_t = 6)]
    ns_weak_new_suit_length: u8,

    /// Disable opener's pass of the natural `1M (X) 1NT` with a balanced
    /// non-maximum — revert to the forcing-notrump rebid the rebase replays
    /// (default on; see `competition.doubled_notrump_pass`).
    #[arg(long, default_value_t = false)]
    no_ns_doubled_notrump_pass: bool,

    /// Longest suit responder's natural `1o (X) 1NT` may hold (see
    /// `competition.doubled_notrump_max_length`).
    #[arg(long, default_value_t = 4)]
    ns_doubled_notrump_max_length: u8,

    /// Disable systems-on over their double of our splinter — revert to letting
    /// opener's rebid fall to the floor, which passes the doubled game force
    /// (shipped default-on; see `competition.splinter_doubled`).
    #[arg(long, default_value_t = false)]
    no_ns_splinter_doubled: bool,

    /// Disable the major-rebid-tails adjunct — the full continuations after
    /// `1♥ - 1♠` below opener's `2♠`/`3♠` raise, `2♥` rebid, and `2♣`/`2♦`
    /// minor rebid (shipped default-on; see `rebid.major_rebid_tails`).
    #[arg(long, default_value_t = false)]
    no_ns_major_rebid_tails: bool,

    /// Disable fourth-suit-forcing — at `1♥ - 1♠ - 2♣`, responder's `2♦`
    /// reverts to the natural-tail reading (shipped default-on; rides the
    /// tails adjunct, so `--no-ns-major-rebid-tails` also silences it — see
    /// `rebid.fourth_suit_forcing`).
    #[arg(long, default_value_t = false)]
    no_ns_fourth_suit_forcing: bool,

    /// point_count + trump length floor at which a 6-card-major responder blasts
    /// game via South African Texas (4♣/4♦) instead of transferring at the two
    /// level; default 14 (a 6-bagger needs 8 points, lowered from the inherited
    /// raw-HCP 9).
    #[arg(long, default_value_t = 14)]
    ns_texas_game_floor: u8,

    /// point_count + trump length floor at which a 6-card-major responder *invites*
    /// game (transfer, then jump to 3M) instead of resting in the two-level
    /// partscore; default 13 (on).  Raise to the blast floor (14) to empty the
    /// invitational band and turn the invite off.
    #[arg(long, default_value_t = 13)]
    ns_sixcard_invite_floor: u8,

    /// point_count + trump length at which opener accepts the six-card-major invite
    /// (…3M → 4M), else passes 3M; default 18.
    #[arg(long, default_value_t = 18)]
    ns_sixcard_accept_floor: u8,

    /// Author our defense to the opponents' Jacoby transfers (`(1NT) - (2♦/2♥)`):
    /// X = lead-directing the bid suit, Michaels cue, natural overcalls (default
    /// off; opt-in A/B).
    #[arg(long, default_value_t = false)]
    ns_transfer_defense: bool,

    /// Turn OFF our continuations after the opponents contest our two-way 2♠ minor
    /// response (`1NT - 2♠ (X)` / `1NT - 2♠ (overcall)`); default on (the A/B off-switch —
    /// measured +4.80 IMPs/fired plain, +5.63 PD).
    #[arg(long, default_value_t = false)]
    no_ns_comp_over_minor_transfer: bool,

    /// Author our defense to the opponents' two-way 2♠ minor response
    /// (`(1NT) - (2♠)`): X = lead-directing spades, 2NT/3♣ two-suiters, natural
    /// overcalls (default off; opt-in A/B).
    #[arg(long, default_value_t = false)]
    ns_minor_transfer_defense: bool,

    /// Turn OFF our continuations after the opponents contest our 2NT diamond
    /// transfer (`1NT - 2NT (X)` / `1NT - 2NT (overcall)`); default on (the A/B off-switch —
    /// measured a plain-DD wash +0.24/fired, +3.40 PD).
    #[arg(long, default_value_t = false)]
    no_ns_comp_over_diamond_transfer: bool,

    /// Responder captain after they overcall our 2NT diamond transfer above
    /// 3♣: no opener 3NT rung, responder answers opener's penalty X (pass, or
    /// 4♦ with six diamonds and a short suit, which opener passes). Sub-knob
    /// of the above (**shipped default-on 2026-10-15**; this is the off arm).
    #[arg(long, default_value_t = false)]
    no_ns_diamond_transfer_captain: bool,

    /// Author our defense to the opponents' 2NT diamond transfer
    /// (`(1NT) - (2NT)`): X = lead-directing diamonds, 3♦ cue = both majors,
    /// natural overcalls (default off; opt-in A/B).
    #[arg(long, default_value_t = false)]
    ns_diamond_transfer_defense: bool,

    /// Shape gate for our natural penalty double of their 1NT: balanced (default,
    /// matches the shipped `american()`) | semi | any.
    #[arg(long, default_value = "balanced")]
    ns_double_shape: String,

    /// HCP floor for our natural penalty double of their 1NT (default 15).
    #[arg(long, default_value_t = 15)]
    ns_double_floor: u8,

    /// Inclusive `points` range LO:HI for our natural two-level suit overcall of
    /// their 1NT (default 8:14).
    #[arg(long, default_value = "8:14")]
    ns_overcall: String,

    /// Logit weight of our natural penalty double of their 1NT, in centinats
    /// (default 130, above the 100 suit overcall).
    #[arg(long, default_value_t = 130)]
    ns_double_weight: i16,

    /// Support gate on our 12+ takeout double of a suit / weak-two opening:
    /// off | lenient | strict (default, matches shipped `american()`).
    #[arg(long, default_value = "strict")]
    ns_takeout_support: String,

    /// Discipline our natural suit-overcall bands (1-level 8–17, 2-level 11–17)
    /// instead of the flat 8–16: on (default, matches shipped `american()`) | off.
    #[arg(long, default_value = "on")]
    ns_overcall_discipline: String,

    /// Disable the shipped direct weak jump overcall: with an exactly six-card
    /// major, 8+ points, and at most 11 HCP, the default bids 2M instead of the
    /// simple 1M overcall.
    #[arg(long, default_value_t = false)]
    no_ns_direct_weak_jump_overcall: bool,

    /// Disable a passed hand's lighter (9+ not 11+) disciplined 2-level overcall
    /// (folded into base default-on in the A5 pass; see `defense.passed_hand_overcall`).
    #[arg(long, default_value_t = false)]
    no_ns_passed_hand_overcall: bool,

    /// Demand 15+ for the 2-level minor overcall (2♣/2♦ below their suit) instead
    /// of the disciplined 11+; off by default (A/B candidate — the anchor bleeds
    /// on these across every band, sd-lead confirms the loss is real).
    #[arg(long, default_value_t = false)]
    ns_two_level_minor_overcall_tight: bool,

    /// Demand 15+ for the 2-level minor overcall **only when vulnerable**;
    /// non-vul keeps the disciplined band and stays byte-identical.  Off by
    /// default (A/B candidate — the all-vul tightening was vetoed by its
    /// non-vul plain-DD cell alone; the BEN anchor charges the vulnerable
    /// slice on both scorers).
    #[arg(long, default_value_t = false)]
    ns_two_level_minor_overcall_vul_tight: bool,

    /// Bar an unbid five-card major from the natural 1NT overcall (overcall the
    /// major instead, to find the fit); off by default.  A five-card opener's
    /// major remains eligible, matching BBA's direct-overcall box.
    #[arg(long, default_value_t = false)]
    ns_nt_overcall_no_major: bool,

    /// Confine the 1NT overcall's major denial to 15–17 HCP: an 18-count keeps
    /// 1NT (opt-in; see `DefenseKnobs::nt_overcall_major_band`).
    #[arg(long, default_value_t = false)]
    ns_nt_overcall_major_band: bool,

    /// Disable the shipped exact-six 8+ points / at-most-11-HCP `(1♣) 2♦`
    /// weak jump overcall.
    #[arg(long, default_value_t = false)]
    no_ns_direct_minor_weak_jump_overcall: bool,

    /// Disable systems-on advances after our 1NT overcall: on, the advancer plays
    /// the full opening-1NT structure (Stayman/transfers/Smolen) grafted below
    /// `(1t) 1NT`, finding and right-siding major fits; on by default. Off-switch
    /// for the A/B.
    #[arg(long, default_value_t = false)]
    no_ns_nt_overcall_systems_on: bool,

    /// Gladiator advances after our 1NT overcall of their *major* (replaces the
    /// opening-1NT graft over majors only): 2♣ weak relay, cue-of-major Stayman
    /// for the unbid major, natural INV, splinter/Leaping-Michaels. Off by default
    /// (A/B candidate — the major graft washes plain/PD, wins only on sd-lead).
    #[arg(long, default_value_t = false)]
    ns_nt_overcall_gladiator: bool,

    /// B2.5: the natural walk fills the axes an authored reading leaves open
    /// (`ReadingProfile::walk_axes`). Off by default — retrain-gated, serve
    /// only with nets trained under it.
    #[arg(long, default_value_t = false)]
    ns_walk_axes: bool,

    /// B2.4: the better-minor 1♦ opening reads its implied 3+ diamonds
    /// (`ReadingProfile::one_diamond_floor`; bidding byte-identical). Off by
    /// default — retrain-gated, serve only with nets trained under it.
    #[arg(long, default_value_t = false)]
    ns_one_diamond_floor: bool,

    /// Extend our 1NT defense to the balancing seat `(1NT) - - ?` (default off).
    #[arg(long, default_value_t = false)]
    ns_balancing: bool,

    /// Raw-HCP floor under the natural two-level overcall of their 1NT, on top of
    /// the `points(8..=14)` band (M1; **0 shipped** since 2026-10-16, was 8;
    /// floors 1–6 bid as 0, and 7, 8, 9 all measured a loss against it).
    #[arg(long, default_value_t = 0)]
    ns_nt_overcall_hcp_floor: u8,

    /// Leave `(1NT) 2x - ?` to the instinct floor instead of the authored advance
    /// (M2; the advance is **shipped on**, so this is the control arm's flag).
    #[arg(long, default_value_t = false)]
    no_ns_nt_overcall_advance: bool,

    /// Turn OFF the DONT-style runout after BBA's redouble of our penalty `X`
    /// of its 1NT (`defense.xx_dont_runout`, **shipped on** 2026-10-21, so this
    /// is the control arm's flag): the advancer's forcing pass and 4-4
    /// two-suiters, the doubler's forced `2♣` relay, the SOS redouble.  A book
    /// package, so while on it shadows `--ns-xx-runout-rails` at every node it
    /// keys.
    #[arg(long, default_value_t = false)]
    no_ns_xx_dont_runout: bool,

    /// Which weak two-suiters run to a five-card major first in the
    /// `(1NT) X (XX)` runout (`defense.xx_dont_major_first`, crate default
    /// `longer`): `longer` = a major strictly longer than its four-plus minor
    /// bids `2♠` / passes and names hearts; `at-least-as-long` adds the 5-5s;
    /// `off` = the minor two-suiter, as first built.
    #[arg(long, value_enum, default_value = "longer")]
    ns_xx_dont_major_first: XxMajorFirstArg,

    /// Turn OFF the natural runout after BBA doubles our 1NT overcall
    /// (`defense.nt_overcall_doubled_runout`, **shipped on** 2026-11-05, so
    /// this is the control arm's flag): the advancer's five-plus escapes and
    /// 4-4 minor bust under 8 HCP, `XX` on 7+, the overcaller's pass of the
    /// escape and its balancing run.  The `off` arm of
    /// `scripts/ab-nt-doubled-runout.sh`.
    #[arg(long, default_value_t = false)]
    no_ns_nt_doubled_runout: bool,

    /// Turn OFF systems on after BBA doubles the Stayman of our 1NT overcall,
    /// or the answer to it (`defense.nt_overcall_stayman_doubled`, crate
    /// default on).  A book package, so it moves `american()` as well as the
    /// ladder.  The `off` arms of `scripts/ab-nt-overcall-stayman-doubled.sh`.
    #[arg(long, default_value_t = false)]
    no_ns_nt_overcall_stayman_doubled: bool,

    /// Which mutually-exclusive defense our side plays over BBA's 1NT (default
    /// `natural`).
    ///
    /// `natural` = penalty X + the four natural two-level overcalls; `direct-dont`
    /// = one-suiter X, 2♣/2♦/2♥ two-suiters, 2♠ natural, 2NT both minors;
    /// `meckwell` = two-way X, 2♣/2♦ minor+major, natural majors; `woolsey` =
    /// Multi-Landy; `direct-landy` = both-majors takeout X; `always-pass` = we
    /// never compete (the truest do-nothing baseline); `off` = author nothing
    /// and let the bare instinct floor have the seat.
    ///
    /// One flag because the systems are one choice: the engine holds them in a
    /// single `Cell<NotrumpDefense>`, and the bool-per-system CLI this replaced
    /// accepted `--ns-dont --ns-meckwell --ns-woolsey` together and silently
    /// resolved it by whichever `set_*` call ran last.  Run `meckwell`/`woolsey`
    /// WITHOUT `--advertise-natural` (BBA reads them via its own DONT /
    /// Multi-Landy rows).
    #[arg(long, value_enum, default_value = "natural")]
    ns_notrump_defense: NtDefenseArg,

    /// Play (and read) the **European** 1NT minor scheme instead of Puppet:
    /// `2♠` = clubs, `2NT` = balanced invite, `3♣` = diamonds (default off).
    ///
    /// A two-valued knob, so a bool rather than a `--ns-*` value enum. Its real
    /// use is `--their-ns`: EPBot's stock system-0 defaults *already* carry this
    /// scheme (`probe-bba-conventions`), so an opponent left at Puppet is being
    /// misread. See `docs/ai-bidder/bba-1nt-minors.md`.
    #[arg(long, default_value_t = false)]
    ns_european_minors: bool,

    /// DONT one-suiter minimum length for the `X`/`2♠` (default 5; set 6 to insist
    /// only with a six-card suit). Only with `--ns-notrump-defense direct-dont`.
    #[arg(long, default_value_t = 5)]
    ns_dont_one_suiter_min: u8,

    /// Let DONT two-suiters (`2♣`/`2♦`/`2♥`) accept a flat 4-4 (default off = 5-4+).
    /// Only with `--ns-notrump-defense direct-dont`.
    #[arg(long, default_value_t = false)]
    ns_dont_four_four: bool,

    /// Probe: let Meckwell's `2♣`/`2♦` accept a flat 4-4 (default off = 5-4+). Only
    /// with `--ns-notrump-defense meckwell`.
    #[arg(long, default_value_t = false)]
    ns_meckwell_minor_major_44: bool,

    /// Probe: let Meckwell's both-majors `X` accept a flat 4-4 (default on = 4-4; set
    /// false-ish by passing `--ns-meckwell-x-five-four` for 5-4+). Only with
    /// `--ns-notrump-defense meckwell`.
    #[arg(long, default_value_t = false)]
    ns_meckwell_x_five_four: bool,

    /// Overlay Landy on our natural 1NT defense (default off): `2♣` = both majors
    /// (≥5-4), `2NT` = both minors, on the given `points` band `LO:HI`, replacing the
    /// natural `2♣` club overcall (penalty X + natural `2♦`/`2♥`/`2♠` stay).  Pair with
    /// `--advertise-landy` so BBA reads our `2♣` as both majors and the rest natural.
    ///
    /// An **overlay, not a system** — hence its own flag rather than a
    /// `--ns-notrump-defense` variant.  The engine keeps it in a separate cell and
    /// honours it only under `natural`/`off`, so pairing it with a conventional
    /// family leaves it inert rather than fighting for `2♣`.
    #[arg(long)]
    ns_landy: Option<String>,

    /// Woolsey suit-overcall (2♣/2♦/2♥/2♠) points band LO:HI (default 8:19). Only
    /// with `--ns-notrump-defense woolsey`.
    #[arg(long, default_value = "8:19")]
    ns_woolsey_range: String,

    /// `points` floor for our Woolsey takeout X (default 12). Only with
    /// `--ns-notrump-defense woolsey`.
    #[arg(long, default_value_t = 12)]
    ns_woolsey_x_floor: u8,

    /// Withhold the doubled-Muiderberg sit: over our doubled Woolsey
    /// Muiderberg `(1NT) 2M (X)`, escape to the `2NT` minor-ask on any
    /// doubleton and leave their run-out to the floor (default on inside
    /// Woolsey, shipped 2026-10-20; see `defense.woolsey_muiderberg_sit`).
    /// Only with `--ns-notrump-defense woolsey`.
    #[arg(long, default_value_t = false)]
    no_ns_woolsey_muiderberg_sit: bool,

    /// Withhold the Woolsey tails, leaving to the floor the `2♣` advance
    /// catch-all, `(1NT) 2♦ (X) 2♥ - - (X)`, and the answers to
    /// `(1NT) 2♦ (2♥)`/`(2♠)` (default on inside Woolsey, shipped 2026-10-20;
    /// see `defense.woolsey_tails`).  Only with `--ns-notrump-defense woolsey`.
    #[arg(long, default_value_t = false)]
    no_ns_woolsey_tails: bool,

    /// Drop the unusual `2NT`'s ceiling inside Woolsey, so a strong 5-5 in the
    /// minors bids `2NT` instead of passing (default off; see
    /// `defense.woolsey_wide_unusual_2nt`).  Only with `--ns-notrump-defense woolsey`.
    #[arg(long, default_value_t = false)]
    ns_woolsey_wide_2nt: bool,

    /// Advancer's double of their raise after partner's overcall is not
    /// responsive: the floor bids it (`(1t) overcall (2t) X`, the two unbid
    /// suits on 8+, is on by default; see `defense.responsive_overcall_enabled`).
    #[arg(long, default_value_t = false)]
    no_ns_responsive_overcall: bool,

    /// The responsive double after an overcall denies three cards in
    /// partner's suit (default off; see `defense.responsive_overcall_deny_three`).
    #[arg(long, default_value_t = false)]
    ns_responsive_overcall_deny_three: bool,

    /// Raw-HCP floor under the responsive double after an overcall (default 0,
    /// no term; see `defense.responsive_overcall_hcp_floor`).
    #[arg(long, default_value_t = 0)]
    ns_responsive_overcall_hcp: u8,

    /// Point floor of the weak single-jump overcalls (default 4; see
    /// `defense.weak_jump_overcall_points`).
    #[arg(long, default_value_t = 4)]
    ns_weak_jump_overcall_points: u8,

    /// Point floor partner reads on the weak single jumps (default 5; see
    /// `defense.weak_jump_overcall_read_points`).  The old default is
    /// `--ns-weak-jump-overcall-points 5 --ns-weak-jump-overcall-read-points 5`.
    #[arg(long)]
    ns_weak_jump_overcall_read_points: Option<u8>,

    /// Disable the weak single jump on a seven-card suit below the double
    /// jump's HCP floor (default on; see `defense.weak_jump_seven_card`).
    #[arg(long, default_value_t = false)]
    no_ns_weak_jump_seven_card: bool,

    /// Disable the seven-card double jump overcall (default on; see
    /// `defense.double_jump_overcall`).
    #[arg(long, default_value_t = false)]
    no_ns_double_jump_overcall: bool,

    /// Restore the converting pass when advancing our takeout double of a
    /// weak two (default: only a trump stack passes, except over a third-seat
    /// weak two; see `defense.advance_sohl_forced`).
    #[arg(long, default_value_t = false)]
    no_ns_advance_sohl_forced: bool,

    /// Play the Sohl advance through their double of the `2NT` relay or of
    /// the `3♣` puppet (default off; see `defense.advance_sohl_doubled`).
    #[arg(long, default_value_t = false)]
    ns_advance_sohl_doubled: bool,

    /// Disable the penalty-double latch (default on): after our natural penalty X of
    /// BBA's 1NT, our later doubles read as penalty instead of takeout.
    #[arg(long, default_value_t = false)]
    no_ns_penalty_latch: bool,

    /// Arm the **generalized** pass/double-inversion latch (default off): any
    /// penalty-oriented double we made, or any pass of ours that left partner's
    /// double in, makes our later doubles read and bid as penalty.  The treatment
    /// arm of the PDI A/B (docs/pdi.md).
    #[arg(long, default_value_t = false)]
    ns_pdi_latch: bool,

    /// Recompute each seat's sound hull from its union after the walk (default
    /// off): a post-walk union that the finished walk collapses then narrows what
    /// the book, `instinct()` and the floor's feature block read, not just the
    /// sampler.  The treatment arm of the union-hull pre-count (docs/pdi.md,
    /// follow-on 1).
    #[arg(long, default_value_t = false)]
    ns_union_hull: bool,

    /// Disable the advancer's runout from BBA's redoubled penalty X (default on):
    /// after `(1NT) X (XX)`, a weak advancer sits for `1NTxx` instead of escaping to
    /// its long suit.  Inert under the net floor unless `--ns-xx-runout-rails`.
    #[arg(long, default_value_t = false)]
    no_ns_xx_runout: bool,

    /// Disable the *doubler's* runout once BBA's redoubled penalty X runs back around
    /// (default on): after `(1NT) X (XX) - -`, a 15+ doubler with a five-plus suit
    /// escapes to it instead of defending `1NTxx`.  Inert under the net floor
    /// unless `--ns-xx-runout-rails`.
    #[arg(long, default_value_t = false)]
    no_ns_doubler_run: bool,

    /// Disable responder's runout from opener's doubled minor rebid (default
    /// on): over `1M - 1NT - 2m (X)` responder passes the penalty double out
    /// instead of preferring `2M` on two-plus cards or running to a long suit.
    /// Ladder rules, so inert under the net floor; measure with `--our-floor
    /// american-instinct`.
    #[arg(long, default_value_t = false)]
    no_ns_doubled_rebid_runout: bool,

    /// Disable the doubled-1NT runout (default on): after `1NT (X)`, a weak
    /// responder sits for `1NTx` instead of escaping to its long suit
    /// (`one_nt_runout`, whose payloads go with it).
    #[arg(long, default_value_t = false)]
    no_ns_one_nt_runout: bool,

    /// Disable responder's trap pass over their overcall of our 1NT (default
    /// on): a direct `3NT` no longer denies 5+ HCP in their suit, so a strong
    /// holding bids `3NT` instead of waiting to convert opener's reopening `X`.
    #[arg(long, default_value_t = false)]
    no_ns_trap_pass: bool,

    /// Disable opener's penalty pass at `1NT (2♣) X -` (default on): with good
    /// clubs opener answers the stolen Stayman instead of defending `2♣`
    /// doubled.
    #[arg(long, default_value_t = false)]
    no_ns_penalty_pass: bool,

    /// Keep the trap pass at unfavourable vulnerability too (the colour gate
    /// is default on): the direct `3NT` denies 5+ HCP in their suit at every
    /// colour (`competition.trap_pass_unless_unfavourable`).
    #[arg(long, default_value_t = false)]
    no_ns_trap_pass_unless_unfavourable: bool,

    /// Enable the stack double of their escape from our doubled `1NT`
    /// (default off), and opener's leave-in of any double of their escape:
    /// with it off, the double of an unredoubled escape is the floor's
    /// takeout (`penalize_escape_stack`).
    #[arg(long, default_value_t = false)]
    ns_penalize_escape_stack: bool,

    /// Enable the values double of their escape after `1NT (X) XX` (default
    /// off), and opener's leave-in of it (`penalize_escape_values`).
    #[arg(long, default_value_t = false)]
    ns_penalize_escape_values: bool,

    /// Enable Rubens advances of partner's simple overcall (**default off**
    /// since the layer lost its A/B, `scripts/ab-rubens.sh`): the natural
    /// raises plus natural two-level new-suit advance become the transfer
    /// ladder and the two-level cue-raise.  Also un-silences `rubens_reading`.
    #[arg(long, default_value_t = false)]
    ns_rubens: bool,

    /// Disable recording the one-level Rubens transfers' meaning (default on):
    /// the transfers revert to suppress-only, the overcaller blind to the shown
    /// support/length and strength — the reading-attribution A/B arm.
    #[arg(long, default_value_t = false)]
    no_ns_rubens_reading: bool,

    /// Disable the floor's RKCB 1430 (default on, M6.4): the floor reverts to
    /// the direct milestone slams (6/7 of the fit at 33/37 combined) with no
    /// keycard ask — the pre-M6.4 baseline for the A/B.
    #[arg(long, default_value_t = false)]
    no_ns_floor_rkcb: bool,

    /// Carve RKCB back to agreed majors, in **both** layers (default off, i.e.
    /// it reaches minors too): the floor's `keycard_trump` carve and the book's
    /// two minor vehicles are one agreement and one knob.  The pre-2026-08
    /// baseline, which arm B of the kickback A/B beat by +0.0039/board vul none
    /// and +0.0050 vul both, and which the book half beat by +5.41/+7.05
    /// IMPs/divergent.
    #[arg(long, default_value_t = false)]
    no_ns_rkcb_minors: bool,

    /// The keycard ask's relocation stance, `ReadingProfile::rkcb_variant` (opt-in, as in
    /// the crate): `redwood` relocates the minor asks only — 4♦ asks in clubs
    /// and 4♥ in diamonds, the majors keep plain 4NT — and `kickback` adds 4♠
    /// asking in hearts, so every 1430 answer lands at or below five of trump.
    /// The full ladder measured a loss under the configured net (see
    /// `RkcbVariant::Kickback`), so the default arm is plain 4NT.  Either
    /// relocation implies the minors' reach whatever `--no-ns-rkcb-minors`
    /// says.  Read at *build* time as well as classify time, so the flag must
    /// be parsed before the system is constructed.  (Replaces the old
    /// `--ns-kickback`/`--ns-redwood` bool pair, which silently accepted both
    /// at once.)
    #[arg(long, value_enum, default_value = "plain")]
    ns_rkcb: RkcbArg,

    /// Disable the longer-major transfer discipline (default on): the Jacoby
    /// transfer guards revert to the legacy tie (a 6♠5♥ hand could transfer to
    /// hearts; 3♦ fired on any 5-5+) — the A/B baseline arm.
    #[arg(long, default_value_t = false)]
    no_ns_transfer_longer: bool,

    /// Disable the control-bid reading of high new-suit bids (default on,
    /// M6.4): a four-plus-level new suit reverts to the pre-M6.4 reading
    /// (double jumps skipped) and the return-to-trump signoff never fires.
    #[arg(long, default_value_t = false)]
    no_ns_control_bid_reading: bool,

    /// Read a takeout doubler's own suit as five cards on the count of our
    /// rule for the shape (`ReadingProfile::doubler_suit`, crate default
    /// off).  An arm of `scripts/ab-doubler-new-suit-over-notrump.sh`.
    #[arg(long, default_value_t = false)]
    ns_doubler_suit_reading: bool,

    /// Disable the cue reading of the natural walk (shipped default-on
    /// 2026-07-18, bid-inert): a bid of a suit only the opponents have
    /// naturally shown is a cue, never a holding.
    #[arg(long, default_value_t = false)]
    no_ns_cue_reading: bool,

    /// Disable sound natural length floors (shipped default-on 2026-07-18:
    /// plain wash + PD win on both references): opener's immediate two-level
    /// rebid of the opened suit reads 5+ not 6+, an agreed-suit re-raise adds
    /// no length, and a doubler's later jump is never a weak six-card jump.
    #[arg(long, default_value_t = false)]
    no_ns_length_soundness: bool,

    /// Disable table-wide alert reading (shipped default-on 2026-07-18,
    /// bid-inert): the opponents' alerted calls decode off their authoring
    /// rules — modeling them as playing our books, an approximation against
    /// BBA — instead of falling to the natural walk.
    #[arg(long, default_value_t = false)]
    no_ns_table_alert_reading: bool,

    /// Disable the pass reading (shipped default-on 2026-07-18, bid-inert):
    /// each pass at an authored node reads as its table's own Pass gate — the
    /// negative inference of declining every other call (no-open ≤ 11 points,
    /// silent responder ≤ 5 HCP, direct seat ≤ 17 HCP).  Opponents' passes
    /// also need table-wide alert reading on.
    #[arg(long, default_value_t = false)]
    no_ns_pass_reading: bool,

    /// Document the shape-free 17+ tier's complement (`points(..17)`) on the
    /// direct-seat pass over their weak two, so it projects a band instead of ⊤
    /// on all five axes the nets read (default off — REFUTED, plain DD −0.0028
    /// ± 0.0017 NV; see `defense.weak_two_pass_gate`).
    #[arg(long, default_value_t = false)]
    ns_weak_two_pass_gate: bool,

    /// Widen our 2NT overcall of their weak two from strict `balanced()`
    /// (4333/4432/5332 only) to 2-4 majors / 2-6 minors, so a 6322 with a
    /// stopper and a long minor can bid it (default off; see
    /// `defense.weak_two_notrump_shape`).
    #[arg(long, default_value_t = false)]
    ns_weak_two_notrump_shape: bool,

    /// Author our jump in a new suit below 3NT over their weak two — 6+ cards
    /// and three more points than the natural overcall (default off; see
    /// `defense.weak_two_jump_overcall`).
    #[arg(long, default_value_t = false)]
    ns_weak_two_jump_overcall: bool,

    /// Author our direct cue of their *major* weak two as Michaels — the other
    /// major plus a minor, 5-5 (default off; see `defense.weak_two_cue`).
    #[arg(long, default_value_t = false)]
    ns_weak_two_cue: bool,

    /// Author advancer's Gladiator structure over our 2NT overcall of their
    /// weak two in a major — 3♣ relay, cue = Stayman, 3♦+ game-forcing
    /// (default off; see `defense.weak_two_notrump_advances_enabled`).
    #[arg(long, default_value_t = false)]
    ns_weak_two_nt_advances: bool,

    /// Turn OFF the *vulnerable* discipline on our suit overcall of their weak
    /// two (`defense.weak_two_overcall_discipline`, crate default ON): let the flat
    /// band apply at every vulnerability instead of demanding 12–17 at the two
    /// level and 15–17 at the three.  This is the A/B off-arm.
    #[arg(long, default_value_t = false)]
    no_ns_weak_two_overcall_discipline: bool,

    /// Inclusive `hcp` band `LO:HI` of our 2NT overcall of their weak two
    /// (default 16:17; BBA's own bucket is 15–17)
    #[arg(long, default_value = "16:17")]
    ns_weak_two_nt_points: String,

    /// Inclusive `points` bands `LO2:HI2:LO3:HI3` of our natural suit overcall
    /// of their weak two, split by the level it lands on (default 10:16:10:16 —
    /// the shipped flat band at both levels)
    #[arg(long, default_value = "10:16:10:16")]
    ns_weak_two_overcall: String,

    /// Advertise that our defense to BBA's 1NT is natural.  At *our* table only the
    /// opponent bot's 1NT-defense conventions are disabled (`Multi-Landy`/
    /// `Cappelletti`/`Landy` off), so BBA reads our two-level overcalls as natural.
    /// The all-BBA reference table keeps BBA's genuine Multi-Landy.
    #[arg(long, default_value_t = false)]
    advertise_natural: bool,

    /// Advertise that our defense to BBA's 1NT is **Landy** (pairs with `--ns-landy`).
    /// At *our* table the opponent bot keeps `Landy` on and `Multi-Landy`/`Cappelletti`
    /// off, so BBA reads our `2♣` as both majors and our `2♦`/`2♥`/`2♠` as natural — the
    /// honest disclosure of the Landy overlay (vs `--advertise-natural`, which would
    /// misread `2♣` as clubs).  Mutually exclusive with `--advertise-natural`.
    #[arg(long, default_value_t = false)]
    advertise_landy: bool,

    /// Disable the settle floor ("pass = play the top bid" over a takeout double,
    /// default on) to A/B the floor change's effect on defense.
    #[arg(long, default_value_t = false)]
    no_settle_floor: bool,

    /// HCP floor at which a strong-1NT responder forces game off the floor in an
    /// undisturbed auction (default 9, closing the post-transfer seam where a
    /// 9-count five-card-major game force transfers then stalls). Set 10 to restore
    /// the old floor for the A/B.
    #[arg(long, default_value_t = 9)]
    ns_nt_responder_game_floor: u8,

    /// Re-enable responder's 3NT game force over a double of our 1NT (off by
    /// default — we defend the unlimited business XX / escape a long suit instead).
    /// Off-switch for the A/B.
    #[arg(long, default_value_t = false)]
    no_ns_suppress_nt_gf_over_double: bool,

    /// Author responder's gambling 3NT over a double of our 1NT — a long (6+)
    /// minor, semi-solid, with an outside ace.  Opt-in A/B knob, off by default.
    #[arg(long, default_value_t = false)]
    ns_gambling_3nt: bool,

    /// Semi-solid top-honor floor for the gambling 3NT's minor (`0` = length only).
    #[arg(long, default_value_t = 2)]
    ns_gambling_3nt_top_honors: u8,

    /// Drop the outside-ace requirement on the gambling 3NT (A/B the ace gate).
    #[arg(long, default_value_t = false)]
    no_ns_gambling_3nt_ace: bool,

    /// Author responder's preemptive 4M over a double of our 1NT — a quality long
    /// (6+) major (semi-solid, trump ace) plus a modest hand.  Opt-in, off by default.
    #[arg(long, default_value_t = false)]
    ns_preempt_4m: bool,

    /// Semi-solid top-honor floor for the preemptive 4M's major (`0` = length only).
    #[arg(long, default_value_t = 2)]
    ns_preempt_4m_top_honors: u8,

    /// Replace every `--ns-*` knob with a named system variant, `basic`,
    /// `advanced` or `bws` (`docs/system-variants.md`, `docs/bws-2017.md`);
    /// applied last, so it overrides the knob flags and keeps only their-side
    /// disclosures
    #[arg(long)]
    ns_preset: Option<String>,

    /// Drop the trump-ace requirement on the preemptive 4M (A/B the ace gate).
    #[arg(long, default_value_t = false)]
    no_ns_preempt_4m_ace: bool,

    /// Suppress opener correcting partner's choice-of-games 3NT to 4M with a known
    /// eight-card major fit.  Gated on undisturbed + a ruffing doubleton it wins
    /// +0.0062 IMPs/board plain / +0.0068 PD (two seeds), so it is on by default.
    #[arg(long, default_value_t = false)]
    no_ns_correct_3nt_to_major: bool,
}

/// Parse a `NAME=0|1` convention override for `--our-conv` / `--their-conv`
/// CLI face of [`pons::bidding::instinct::OneLevelDefendPass`]
#[derive(Clone, Copy, clap::ValueEnum)]
enum DefendPassArg {
    Length,
    Quality,
    Stack,
    Major,
    BetterMajor,
    Fit,
}

impl From<DefendPassArg> for pons::bidding::instinct::OneLevelDefendPass {
    fn from(arg: DefendPassArg) -> Self {
        match arg {
            DefendPassArg::Length => Self::Length,
            DefendPassArg::Quality => Self::Quality,
            DefendPassArg::Stack => Self::Stack,
            DefendPassArg::Major => Self::Major,
            DefendPassArg::BetterMajor => Self::BetterMajor,
            DefendPassArg::Fit => Self::Fit,
        }
    }
}

/// CLI face of [`pons::bidding::instinct::RkcbVariant`] — clap's `ValueEnum`
/// cannot be derived for the foreign type.
#[derive(Clone, Copy, clap::ValueEnum)]
enum RkcbArg {
    Plain,
    Redwood,
    Kickback,
}

impl From<RkcbArg> for pons::bidding::instinct::RkcbVariant {
    fn from(arg: RkcbArg) -> Self {
        match arg {
            RkcbArg::Plain => Self::Plain,
            RkcbArg::Redwood => Self::Redwood,
            RkcbArg::Kickback => Self::Kickback,
        }
    }
}

fn parse_override(spec: &str) -> Result<(CString, c_int), String> {
    let (name, value) = spec
        .rsplit_once('=')
        .ok_or("expected NAME=0|1 (e.g. \"Rubensohl after 1m=1\")")?;
    let on = match value.trim() {
        "0" => 0,
        "1" => 1,
        other => return Err(format!("value must be 0 or 1, got `{other}`")),
    };
    let name = CString::new(name.trim()).map_err(|_| "name has an interior NUL".to_string())?;
    Ok((name, on))
}

/// What to declare to the BBA seats, per `--disclose` and `--disclose-conv`
///
/// Call **after** every `--ns-*` knob is written into `armed`: a generated card
/// is a function of that [`Agreements`] value, so building it early would
/// describe a system this run then reconfigures. The whole armed value flows
/// into the generator — card rows read `decision.reading.*` and `rebid.*` too,
/// so rebuilding from `Agreements::default()` here would disclose an arm's
/// *default* Landy/splinter/Stayman/NMF/Kickback rows whatever the arm plays
/// (the fe3a35e regression: the thread-local era's `Agreements::current()`
/// carried those halves implicitly, and the field migration dropped them).
///
/// A `--our-floor` with no card generator is a hard error rather than a fall
/// back to American's card or to silence — disclosing the wrong card
/// misdescribes us to BBA far more damagingly than disclosing nothing, and
/// silently reverting to blind would make the two arms of a cross-system A/B
/// incomparable.
fn disclosure(args: &Args, armed: &Agreements) -> anyhow::Result<Option<EpbotCard>> {
    let mut card = match args.disclose.as_str() {
        "off" => return Ok(None),
        // A BBA-vs-BBA arm does not play our authored system at all, so the
        // generated card would describe a system nobody at the table is
        // bidding.  Leave those seats at their EPBot defaults, which is what
        // every such A/B measured before disclosure defaulted on.
        "generated" if args.our_system.is_some() => return Ok(None),
        "generated" => {
            // The floor names the system; `-book`/`-instinct`/`-floor` variants
            // differ only in the floor, which no card row can express.  The
            // `bba` pair's card is EPBot's own defaults, no row moved.
            let card = floor_card(&args.our_floor, armed)
                .map_err(|error| anyhow::anyhow!("--disclose generated: {error}"))?;
            EpbotCard {
                system: card.system,
                toggles: card
                    .rows
                    .iter()
                    .map(|(name, value)| {
                        (
                            CString::new(*name).expect("a schema name has no NUL"),
                            *value as c_int,
                        )
                    })
                    .collect(),
            }
        }
        file => load_bbsa(file)?,
    };
    card.toggles.extend(args.disclose_conv.iter().cloned());
    Ok(Some(card))
}

/// EPBot system label for the indices we use (the pinned `vendor/bba` build)
fn system_label(system: c_int) -> &'static str {
    match system {
        0 => "2/1 Game Force",
        2 => "WJ (Polish Club)",
        _ => "EPBot system",
    }
}

/// Render a loaded `.bbsa` card for a side's label, e.g. ` [card: BEN-21GF.bbsa]`
fn label_card(card: &Option<String>) -> String {
    card.as_deref()
        .map(|file| format!(" [card: {file}]"))
        .unwrap_or_default()
}

/// Render convention overrides for a side's label, e.g. ` [Rubensohl after 1m=1]`
fn label_overrides(overrides: &[(CString, c_int)]) -> String {
    overrides
        .iter()
        .map(|(name, value)| format!(" [{}={value}]", name.to_string_lossy()))
        .collect()
}

// The BBA oracle (`BbaOracle`) and the `&dyn Bidder` match drivers
// (`next_call`/`bid_out`) now live in `common::oracle`, shared with `ben-gen`.

/// Parse a `--their-ns` / `--declare-as` string as a second `bba-gen` command
/// line
///
/// Whitespace-split, no quoting: every `--ns-*` flag is a bare word or a
/// `LO:HI`-style value, so a shell-grade splitter would buy nothing.  Nesting is
/// refused — one level of "and the opponents play…" is the whole feature.
fn seat_args(spec: &str) -> anyhow::Result<Args> {
    let args = Args::try_parse_from(core::iter::once("bba-gen").chain(spec.split_whitespace()))?;
    anyhow::ensure!(
        args.their_ns.is_none() && args.declare_as.is_none(),
        "--their-ns / --declare-as do not nest"
    );
    Ok(args)
}

/// Arm every knob one seat's `--ns-*` (and friends) describe
///
/// Factored out of `main` so a *second* seat can be armed the same way:
/// `--their-ns` parses its own `Args` and this applies it, then `main`
/// re-applies its own to restore.  Every knob here is read at book-build
/// time, so each returned value carries one seat's complete arm.
///
/// Returns the [`Agreements`] this seat plays. A build must be handed *this*,
/// not a fresh `Agreements::default()`.
#[allow(clippy::too_many_lines)]
/// Derive whether their `2♣` overcall of our 1NT shows both majors — the
/// disclosure that engages our Landy counter (`Agreements::their`)
///
/// Not a knob of ours: what their `2♣` means is a fact about the opponents,
/// so it is read off their declaration.  Precedence:
///
/// 1. `--their-2c-landy [true|false]` — explicit operator override.
/// 2. An explicit declaration: any of the 1NT-defense rows (`Multi-Landy`,
///    `Landy`, `Cappelletti`) present in `--their-card`/`--their-conv` is
///    played to at **face value** — both-majors rows engage the counter, a
///    declared Cappelletti or no-Landy set reads natural.  A bot that bids
///    Landy behind a declared no-Landy card commits *its* infraction, not
///    ours.
/// 3. No declaration: the 2/1 reference's **measured behavior** — Woolsey
///    Multi-Landy (the 551-board census, docs/one-notrump-competitive.md).
///    Its own card cannot serve here: `21GF.bbsa` declares `Cappelletti=1,
///    Landy=0, Multi-Landy=0` while the engine bids Multi-Landy regardless,
///    so the census outranks the card.  Other `--system`s have no census and
///    default natural.
fn their_2c_landy(args: &Args) -> anyhow::Result<bool> {
    if let Some(forced) = args.their_2c_landy {
        return Ok(forced);
    }
    // The effective declaration: card toggles first, `--their-conv` singles
    // on top (same precedence as the oracle load in `main`), so a reversed
    // search sees the strongest override first.
    let mut declared = match &args.their_card {
        Some(file) => load_bbsa(file)?.toggles,
        None => Vec::new(),
    };
    declared.extend(args.their_conv.iter().cloned());
    let row = |name: &[u8]| {
        declared
            .iter()
            .rev()
            .find(|(n, _)| n.as_bytes() == name)
            .map(|&(_, v)| v != 0)
    };
    let rows = [row(b"Multi-Landy"), row(b"Landy"), row(b"Cappelletti")];
    Ok(if rows.iter().all(Option::is_none) {
        args.system == SYSTEM_2_OVER_1
    } else {
        rows[0].unwrap_or(false) || rows[1].unwrap_or(false)
    })
}

/// Derive whether their `2♦` overcall of our 1NT is a Multi — the disclosure
/// that engages the N4 Multi table (`Agreements::their`)
///
/// Same channel and precedence as [`their_2c_landy`], and since N4 shipped
/// (v7, 2026-08-15, docs/one-notrump-competitive.md §N4) the same census
/// default at the bottom: BBA's 2/1 reference bids the Multi
/// (`docs/ai-bidder/bba-multi-2d.md`) whatever its card says.  The pre-ship
/// arm is spelled `--their-2d-multi false`.
///
/// 1. `--their-2d-multi [true|false]` — explicit operator override.
/// 2. An explicit `Multi-Landy` row in `--their-card`/`--their-conv`, at
///    face value (the only row of the family whose `2♦` is a Multi); a
///    declared family without it (`Landy`/`Cappelletti` rows only) is a
///    declared no-Multi, read as such.
/// 3. No declaration at all: the 2/1 reference's measured behavior.
fn their_2d_multi(args: &Args) -> anyhow::Result<bool> {
    if let Some(forced) = args.their_2d_multi {
        return Ok(forced);
    }
    let mut declared = match &args.their_card {
        Some(file) => load_bbsa(file)?.toggles,
        None => Vec::new(),
    };
    declared.extend(args.their_conv.iter().cloned());
    let row = |name: &[u8]| {
        declared
            .iter()
            .rev()
            .find(|(n, _)| n.as_bytes() == name)
            .map(|&(_, v)| v != 0)
    };
    let rows = [row(b"Multi-Landy"), row(b"Landy"), row(b"Cappelletti")];
    Ok(if rows.iter().all(Option::is_none) {
        args.system == SYSTEM_2_OVER_1
    } else {
        rows[0].unwrap_or(false)
    })
}

/// Whether our pair reads EPBot through `common::european_minors_opponents`:
/// the default, unless opted out or there is no EPBot opponent to describe
/// (see `--no-declare-their-european-minors`)
fn declares_european_minors(args: &Args) -> bool {
    !args.no_declare_their_european_minors
        // The `bba` floors read every call, theirs included, off BBA's own
        // walked book, which already plays EPBot's minors; declaring an
        // `american` opponent book over it would read them off ours instead.
        && !args.our_floor.starts_with("bba")
        && args.their_floor.is_none()
        && args.isolate_opening != "pons"
        && args.our_system.is_none()
        && args.our_card.is_none()
        && !args.ns_blind_opponent_reading
}

fn arm_knobs(args: &Args) -> anyhow::Result<Agreements> {
    // Our side: the authored floor by default, or a second EPBot card when
    // `--our-system` is given (the BBA-vs-BBA experiment).
    // Written on both arms, not just when on: every returned value is a
    // complete, independently buildable seat configuration.
    let mut agreements = Agreements::default();
    agreements.instinct.doubler_xx_runout = !args.no_ns_doubler_run;
    agreements.instinct.doubled_rebid_runout = !args.no_ns_doubled_rebid_runout;
    agreements.decision.eval_auction = !args.no_ns_eval_auction;
    agreements.decision.eval_shape = args.ns_eval_shape;
    agreements.decision.blind_inference = args.ns_blind_inference;
    let (oc_lo, oc_hi) = args
        .ns_overcall
        .split_once(':')
        .and_then(|(lo, hi)| Some((lo.parse::<u8>().ok()?, hi.parse::<u8>().ok()?)))
        .ok_or_else(|| {
            anyhow::anyhow!("--ns-overcall must be LO:HI, got {:?}", args.ns_overcall)
        })?;
    agreements.decision.transfer_gf_majors = !args.no_ns_transfer_gf_majors;
    agreements.decision.transfer_gf_hearts = !args.no_ns_transfer_gf_hearts;
    agreements.decision.strong_two_waiting = !args.no_ns_strong_two_waiting;
    agreements.defense.suppress_flat_4333_takeout = !args.no_ns_suppress_flat_4333_takeout;
    agreements.defense.suppress_5332_takeout = !args.no_ns_suppress_5332_takeout;
    agreements.defense.suppress_4432_vs_major = args.ns_suppress_4432_vs_major;
    agreements.defense.suppress_4432_vs_minor = args.ns_suppress_4432_vs_minor;
    agreements.defense.suppress_5card_major_takeout = !args.no_ns_suppress_5card_major_takeout;
    agreements.defense.suppress_long_minor_takeout = args.ns_suppress_long_minor_takeout;
    agreements.defense.defensive_seam_split = args.ns_defensive_seam_split;
    agreements.decision.two_over_one_force = !args.no_ns_two_over_one_force;
    agreements.instinct.competitive_rebid = !args.no_ns_competitive_rebid;
    agreements.instinct.reopening_notrump = !args.no_ns_reopening_notrump;
    // One system, one write — the payloads then apply to whichever family owns
    // them.  No forced-off block: the cell holds exactly one variant, so
    // selecting a family already deselects the rest.
    let ns_defense = pons::bidding::american::NotrumpDefense::from(args.ns_notrump_defense);
    let mut woolsey_range = None;
    if ns_defense == pons::bidding::american::NotrumpDefense::Woolsey {
        let (wlo, whi) = args
            .ns_woolsey_range
            .split_once(':')
            .and_then(|(lo, hi)| Some((lo.parse::<u8>().ok()?, hi.parse::<u8>().ok()?)))
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "--ns-woolsey-range must be LO:HI, got {:?}",
                    args.ns_woolsey_range
                )
            })?;
        woolsey_range = Some((wlo, whi));
    }
    // The Landy overlay rides its own field and the engine honours it only
    // under `natural`/`off`, so it needs no ordering against the family above.
    let landy_range = if let Some(spec) = &args.ns_landy {
        let (lo, hi) = spec
            .split_once(':')
            .and_then(|(lo, hi)| Some((lo.parse::<u8>().ok()?, hi.parse::<u8>().ok()?)))
            .ok_or_else(|| anyhow::anyhow!("--ns-landy must be LO:HI, got {spec:?}"))?;
        Some((lo, hi))
    } else {
        None
    };
    // Disclosure last: every `--ns-*` knob above moves the system, and a
    // generated card reads them.  Built here rather than beside the oracle so
    // the card cannot describe a system the run then reconfigures.
    agreements.decision.reading.penalty_latch = !args.no_ns_penalty_latch;
    agreements.decision.reading.pdi_latch = args.ns_pdi_latch;
    agreements.decision.reading.union_hull = args.ns_union_hull;
    agreements.decision.reading.rubens_advances = args.ns_rubens;
    agreements.decision.reading.floor_rkcb = !args.no_ns_floor_rkcb;
    agreements.decision.reading.rkcb_variant = args.ns_rkcb.into();
    agreements.decision.reading.two_notrump_wide = args.ns_two_nt_wide;
    agreements.decision.reading.nt_structure_opening_gate = !args.no_ns_nt_structure_opening_gate;
    agreements.decision.reading.nt_structure_side_gate = !args.no_ns_nt_structure_side_gate;
    agreements.decision.reading.natural_double_floor = args.ns_double_floor;
    agreements.decision.reading.nt_overcall_systems_on = !args.no_ns_nt_overcall_systems_on;
    agreements.decision.reading.nt_overcall_gladiator = args.ns_nt_overcall_gladiator;
    agreements.decision.reading.walk_axes = args.ns_walk_axes;
    agreements.decision.reading.one_diamond_floor = args.ns_one_diamond_floor;
    agreements.decision.reading.natural_overcall_points = (oc_lo, oc_hi);
    agreements.decision.reading.garbage_stayman = !args.no_ns_garbage_stayman;
    agreements.decision.reading.crawling_stayman = !args.no_ns_crawling_stayman;
    agreements.decision.reading.longer_major_response = !args.no_ns_longer_major_response;
    agreements.decision.reading.xyz = !args.no_ns_xyz;
    agreements.decision.reading.opener_extras_ladder = !args.no_ns_opener_extras_ladder;
    agreements.decision.reading.opener_major_jump_rebid = !args.no_ns_opener_major_jump_rebid;
    agreements.decision.reading.notrump_defense = ns_defense;
    if args.ns_european_minors {
        agreements.decision.reading.notrump_minors = pons::bidding::american::EUROPEAN;
    }
    if let Some(range) = woolsey_range {
        agreements.decision.reading.convention_points = range;
        agreements.decision.reading.woolsey_double_floor = args.ns_woolsey_x_floor;
    }
    agreements.decision.reading.landy = landy_range.is_some();
    if let Some(range) = landy_range {
        // Landy and Woolsey share one strength band, so `--ns-landy LO:HI`
        // names it; passed after `--ns-woolsey-range`, it wins, as it did
        // when `set_landy` wrote the Woolsey cell.
        agreements.decision.reading.convention_points = range;
    }
    agreements.decision.reading.rubens_transfer = !args.no_ns_rubens_reading;
    agreements.decision.reading.control_bid = !args.no_ns_control_bid_reading;
    agreements.decision.reading.doubler_suit = args.ns_doubler_suit_reading;
    agreements.decision.reading.cue = !args.no_ns_cue_reading;
    agreements.decision.reading.length_soundness = !args.no_ns_length_soundness;
    agreements.decision.reading.table_alerts = !args.no_ns_table_alert_reading;
    agreements.decision.reading.pass = !args.no_ns_pass_reading;
    agreements.decision.reading.fallback_projection = !args.no_ns_fallback_projection;
    agreements.decision.reading.envelope_union = !args.no_ns_envelope_union;
    agreements.decision.reading.gauge_membership = args.ns_gauge_membership;
    agreements.decision.reading.announced = args.ns_announced_reading;
    if let Some(v) = args.ns_their_landy_read {
        agreements.decision.reading.their_landy_reading = v;
    }
    if let Some(scope) = args.ns_reading_scope {
        agreements.decision.reading.scope = scope.into();
    }
    agreements.decision.reading.sum_closure = args.ns_sum_closure;
    if let Some(v) = args.ns_upgrade_closure {
        agreements.decision.reading.upgrade_closure = v;
    }
    if let Some(scale) = &args.ns_point_scale {
        use pons::bidding::constraint::PointScale;
        agreements.decision.reading.point_scale = match scale.as_str() {
            "point-count" => PointScale::PointCount,
            "rule-of-n-floored" => PointScale::RuleOfNFloored,
            "rule-of-n" => PointScale::RuleOfN,
            "hcp" => PointScale::Hcp,
            other => anyhow::bail!(
                "--ns-point-scale must be point-count|rule-of-n-floored|rule-of-n|hcp, got {other:?}"
            ),
        };
    }
    if let Some(v) = args.ns_strength_ceilings {
        agreements.decision.reading.strength_ceilings = v;
    }
    if let Some(v) = args.ns_bid_exclusion {
        agreements.decision.reading.bid_exclusion = v;
    }
    if let Some(v) = args.ns_forcing_ceiling_read {
        agreements.decision.instinct.forcing_ceiling_read = v;
    }
    if let Some(v) = args.ns_nt_hcp {
        agreements.decision.instinct.nt_hcp_read = v;
    }
    if let Some(v) = args.ns_fit_sum_support {
        agreements.decision.instinct.fit_sum_support_read = v;
    }
    agreements.decision.instinct.uvu_encircle = !args.no_uvu;
    agreements.decision.instinct.settle_floor = !args.no_settle_floor;
    agreements.decision.instinct.nt_responder_game_floor = args.ns_nt_responder_game_floor;
    agreements.decision.instinct.suppress_nt_gf_over_double =
        !args.no_ns_suppress_nt_gf_over_double;
    agreements.decision.instinct.gambling_3nt_over_double = args.ns_gambling_3nt;
    agreements.decision.instinct.gambling_3nt_top_honors = args.ns_gambling_3nt_top_honors;
    agreements.decision.instinct.gambling_3nt_require_ace = !args.no_ns_gambling_3nt_ace;
    agreements.decision.instinct.preempt_4m_over_double = args.ns_preempt_4m;
    agreements.decision.instinct.preempt_4m_top_honors = args.ns_preempt_4m_top_honors;
    agreements.decision.instinct.preempt_4m_require_ace = !args.no_ns_preempt_4m_ace;
    agreements.decision.instinct.correct_3nt_to_major = !args.no_ns_correct_3nt_to_major;
    agreements.decision.instinct.advancer_xx_runout = !args.no_ns_xx_runout;
    agreements.decision.instinct.one_nt_runout = !args.no_ns_one_nt_runout;
    agreements.competition.trap_pass = !args.no_ns_trap_pass;
    agreements.competition.trap_pass_unless_unfavourable =
        !args.no_ns_trap_pass_unless_unfavourable;
    agreements.decision.instinct.penalize_escape_stack = args.ns_penalize_escape_stack;
    agreements.decision.instinct.penalize_escape_values = args.ns_penalize_escape_values;
    if args.no_ns_penalty_pass {
        agreements.competition.penalty_pass = None;
    }
    agreements.decision.instinct.keycard_minors = !args.no_ns_rkcb_minors;
    agreements.decision.instinct.accountant_floor = !args.no_ns_accountant;
    agreements.decision.instinct.net_collar = args.ns_net_collar;
    agreements.decision.instinct.new_suit_veto = args.ns_new_suit_veto;
    agreements.decision.instinct.their_3nt_pull_veto = !args.no_ns_3nt_pull_veto;
    agreements.decision.instinct.their_2nt_double_veto = !args.no_ns_2nt_double_veto;
    agreements.decision.instinct.their_3nt_unusual_veto = !args.no_ns_3nt_unusual_veto;
    agreements.decision.instinct.their_game_pull_veto = !args.no_ns_game_pull_veto;
    agreements.decision.instinct.their_2nt_unusual_veto = args.ns_2nt_unusual_veto;
    agreements.decision.instinct.silent_cue_veto = args.ns_silent_cue_veto;
    agreements.decision.instinct.xx_runout_rails = args.ns_xx_runout_rails;
    if args.ns_no_one_nt_runout_rails {
        agreements.decision.instinct.one_nt_runout_rails = false;
    }
    if let Some(min) = args.ns_runout_xx_min {
        agreements.decision.instinct.runout_xx_min = min;
    }
    agreements.decision.instinct.their_2nt_bid_veto = !args.no_ns_2nt_bid_veto;
    agreements.decision.instinct.their_2nt_short_bid_veto = !args.no_ns_2nt_short_bid_veto;
    agreements.decision.instinct.advance_law_raise = match args.ns_law_raise.as_str() {
        "off" => None,
        slack => Some(
            slack
                .parse()
                .expect("--ns-law-raise is off or a slack in levels"),
        ),
    };
    agreements.decision.instinct.their_nt_invite_double_veto = !args.no_ns_nt_invite_double_veto;
    agreements.decision.instinct.their_nt_invite_bid_veto = !args.no_ns_nt_invite_bid_veto;
    agreements.decision.instinct.competitive_accountant = !args.no_ns_competitive_accountant;
    agreements.decision.instinct.competitive_pass_demotion = !args.no_ns_competitive_pass_demotion;
    agreements.decision.instinct.competitive_push_natural_only =
        !args.no_ns_competitive_push_natural_only;
    agreements.decision.instinct.two_over_one_slam_strength =
        !args.no_ns_two_over_one_slam_strength;
    agreements.decision.instinct.rein_advance_raise = !args.no_ns_rein_advance_raise;
    agreements.decision.instinct.redoubled_takeout_runout = !args.no_ns_redoubled_takeout_runout;
    if let Some(floor) = args.ns_second_double_floor {
        agreements.decision.instinct.second_double_floor = Some(floor);
    }
    if args.ns_two_level_double_floor.is_some() {
        agreements.decision.instinct.two_level_double_floor = args.ns_two_level_double_floor;
    }
    if args.ns_wide_two_level_double_floor.is_some() {
        agreements.decision.instinct.wide_two_level_double_floor =
            args.ns_wide_two_level_double_floor;
    }
    agreements.decision.instinct.passout_overcaller_double_below =
        args.ns_passout_overcaller_double_below;
    if args.ns_silent_rebid_length.is_some() {
        agreements.decision.instinct.silent_rebid_length = args.ns_silent_rebid_length;
    }
    if args.ns_reraise_fit.is_some() {
        agreements.decision.instinct.reraise_fit = args.ns_reraise_fit;
    }
    if args.ns_game_level_fit.is_some() {
        agreements.decision.instinct.game_level_fit = args.ns_game_level_fit;
    }
    agreements.decision.instinct.three_level_fit = args.ns_three_level_fit;
    if args.ns_no_partner_notrump_stops {
        agreements.decision.instinct.partner_notrump_stops = false;
    }
    if args.ns_four_level_minor_raise {
        agreements.decision.instinct.four_level_minor_raise = true;
    }
    if args.ns_own_suit_preemptive_jump {
        agreements.decision.instinct.own_suit_preemptive_jump = true;
    }
    if args.ns_notrump_overcall_over_notrump {
        agreements.decision.instinct.notrump_overcall_over_notrump = true;
    }
    if args.ns_three_level_double_floor.is_some() {
        agreements.decision.instinct.three_level_double_floor = args.ns_three_level_double_floor;
    }
    if args.ns_three_level_double_minor_support.is_some() {
        agreements
            .decision
            .instinct
            .three_level_double_minor_support = args.ns_three_level_double_minor_support;
    }
    if args.ns_three_level_double_shortness.is_some() {
        agreements.decision.instinct.three_level_double_shortness =
            args.ns_three_level_double_shortness;
    }
    if args.ns_no_game_level_fit_over_five {
        agreements.decision.instinct.game_level_fit_over_five = false;
    }
    if args.ns_game_level_fit_shortness.is_some() {
        agreements.decision.instinct.game_level_fit_shortness = args.ns_game_level_fit_shortness;
    }
    if args.ns_no_game_level_fit_shortness {
        agreements.decision.instinct.game_level_fit_shortness = None;
    }
    if args.ns_high_level_double_fit.is_some() {
        agreements.decision.instinct.high_level_double_fit = args.ns_high_level_double_fit;
    }
    if args.ns_no_high_level_double_fit {
        agreements.decision.instinct.high_level_double_fit = None;
    }
    if args.ns_high_level_double_fit_their_length.is_some() {
        agreements
            .decision
            .instinct
            .high_level_double_fit_their_length = args.ns_high_level_double_fit_their_length;
    }
    agreements.decision.instinct.three_level_fit_not_vulnerable =
        args.ns_three_level_fit_not_vulnerable;
    agreements.decision.instinct.trusted_one_notrump_count = args.ns_trusted_one_notrump_count;
    // `0` is off: a count of zero would double every shape, never an arm.
    if let Some(count) = args.ns_balancing_double {
        agreements.decision.instinct.balancing_double = Some(count).filter(|&n| n > 0);
    }
    agreements.decision.instinct.free_advance = args.ns_free_advance;
    if args.ns_advance_new_suit.is_some() {
        agreements.decision.instinct.advance_new_suit = args.ns_advance_new_suit;
    }
    if args.ns_preempt_advance_new_suit.is_some() {
        agreements.decision.instinct.preempt_advance_new_suit = args.ns_preempt_advance_new_suit;
    }
    if args.ns_doubler_new_suit.is_some() {
        agreements.decision.instinct.doubler_new_suit = args.ns_doubler_new_suit;
    }
    if let Some(points) = args.ns_doubler_new_suit_contested {
        agreements.decision.instinct.doubler_new_suit_contested = Some(points).filter(|&n| n > 0);
    }
    if args.ns_doubler_new_suit_over_notrump.is_some() {
        agreements.decision.instinct.doubler_new_suit_over_notrump =
            args.ns_doubler_new_suit_over_notrump;
    }
    if let Some(gate) = args.ns_doubler_new_suit_contested_major_double {
        agreements
            .decision
            .instinct
            .doubler_new_suit_contested_major_double = gate;
    }
    if let Some(length) = args.ns_doubler_new_suit_contested_length {
        agreements
            .decision
            .instinct
            .doubler_new_suit_contested_length = length;
    }
    if args.ns_preempt_advance_rebid.is_some() {
        agreements.decision.instinct.preempt_advance_rebid = args.ns_preempt_advance_rebid;
    }
    if args.ns_overcall_raise_fit.is_some() {
        agreements.decision.instinct.overcall_raise_fit = args.ns_overcall_raise_fit;
    }
    if args.ns_overcall_raise_fit_not_vulnerable.is_some() {
        agreements
            .decision
            .instinct
            .overcall_raise_fit_not_vulnerable = args.ns_overcall_raise_fit_not_vulnerable;
    }
    if args.ns_overcall_raise_fit_support.is_some() {
        agreements.decision.instinct.overcall_raise_fit_support =
            args.ns_overcall_raise_fit_support;
    }
    if args.ns_two_level_fit.is_some() {
        agreements.decision.instinct.two_level_fit = args.ns_two_level_fit;
    }
    if args.ns_two_level_fit_doubled.is_some() {
        agreements.decision.instinct.two_level_fit_doubled = args.ns_two_level_fit_doubled;
    }
    if args.ns_two_level_fit_jump_shortness.is_some() {
        agreements.decision.instinct.two_level_fit_jump_shortness =
            args.ns_two_level_fit_jump_shortness;
    }
    if args.ns_responder_preference.is_some() {
        agreements.decision.instinct.responder_preference = args.ns_responder_preference;
    }
    if args.ns_responder_minor_retreat.is_some() {
        agreements.decision.instinct.responder_minor_retreat = args.ns_responder_minor_retreat;
    }
    if args.ns_passed_opening_double_floor.is_some() {
        agreements.decision.instinct.passed_opening_double_floor =
            args.ns_passed_opening_double_floor;
    }
    if args.ns_passed_opening_double_high_floor.is_some() {
        agreements
            .decision
            .instinct
            .passed_opening_double_high_floor = args.ns_passed_opening_double_high_floor;
    }
    if args
        .ns_passed_opening_double_high_floor_vulnerable
        .is_some()
    {
        agreements
            .decision
            .instinct
            .passed_opening_double_high_floor_vulnerable =
            args.ns_passed_opening_double_high_floor_vulnerable;
    }
    if args.ns_passed_opening_double_high_floor_short.is_some() {
        agreements
            .decision
            .instinct
            .passed_opening_double_high_floor_short =
            args.ns_passed_opening_double_high_floor_short;
    }
    if args.ns_passed_opening_double_high_length.is_some() {
        agreements
            .decision
            .instinct
            .passed_opening_double_high_length = args.ns_passed_opening_double_high_length;
    }
    if args.ns_no_advance_new_suit {
        agreements.decision.instinct.advance_new_suit = None;
    }
    if args.ns_advance_one_level.is_some() {
        agreements.decision.instinct.advance_one_level = args.ns_advance_one_level;
    }
    if let Some(support) = args.ns_advance_one_level_support {
        agreements.decision.instinct.advance_one_level_support = support;
    }
    if args.ns_advance_one_level_four_support.is_some() {
        agreements.decision.instinct.advance_one_level_four_support =
            args.ns_advance_one_level_four_support;
    }
    if let Some(hcp) = args.ns_advance_one_level_four_hcp {
        agreements.decision.instinct.advance_one_level_four_hcp = hcp;
    }
    if args.ns_reopening_double_floor.is_some() {
        agreements.decision.instinct.reopening_double_floor = args.ns_reopening_double_floor;
    }
    if args.ns_three_level_overcall_six.is_some() {
        agreements.decision.instinct.three_level_overcall_six = args.ns_three_level_overcall_six;
    }
    if args.ns_three_level_jump_overcall.is_some() {
        agreements.decision.instinct.three_level_jump_overcall = args.ns_three_level_jump_overcall;
    }
    if args.ns_sandwich_overcall_five_vulnerable.is_some() {
        agreements
            .decision
            .instinct
            .sandwich_overcall_five_vulnerable = args.ns_sandwich_overcall_five_vulnerable;
    }
    if let Some(count) = args.ns_overcall_raise_over_rebid {
        agreements.decision.instinct.overcall_raise_over_rebid = Some(count).filter(|&n| n > 0);
    }
    if args.ns_overcall_raise_over_raise.is_some() {
        agreements.decision.instinct.overcall_raise_over_raise = args.ns_overcall_raise_over_raise;
    }
    if args.ns_free_notrump_suit_rebid.is_some() {
        agreements.decision.instinct.free_notrump_suit_rebid = args.ns_free_notrump_suit_rebid;
    }
    if args.ns_balancing_overcall_over_notrump_vulnerable.is_some() {
        agreements
            .decision
            .instinct
            .balancing_overcall_over_notrump_vulnerable =
            args.ns_balancing_overcall_over_notrump_vulnerable;
    }
    if args
        .ns_balancing_overcall_over_notrump_rebid_vulnerable
        .is_some()
    {
        agreements
            .decision
            .instinct
            .balancing_overcall_over_notrump_rebid_vulnerable =
            args.ns_balancing_overcall_over_notrump_rebid_vulnerable;
    }
    if args.ns_free_notrump_double_floor.is_some() {
        agreements.decision.instinct.free_notrump_double_floor = args.ns_free_notrump_double_floor;
    }
    // `0` is off, as for `--ns-balancing-double`.
    if let Some(count) = args.ns_balancing_double_over_raise {
        agreements.decision.instinct.balancing_double_over_raise = Some(count).filter(|&n| n > 0);
    }
    if args.ns_no_balancing_double_over_raise_give_back {
        agreements
            .decision
            .instinct
            .balancing_double_over_raise_give_back = false;
    }
    if args.ns_no_balancing_double_over_weak_two_notrump_give_back {
        agreements
            .decision
            .instinct
            .balancing_double_over_weak_two_notrump_give_back = false;
    }
    if args.ns_balancing_double_over_weak_two_notrump_give_back {
        agreements
            .decision
            .instinct
            .balancing_double_over_weak_two_notrump_give_back = true;
    }
    if args.ns_overcall_raise_over_cue.is_some() {
        agreements.decision.instinct.overcall_raise_over_cue = args.ns_overcall_raise_over_cue;
    }
    if let Some(count) = args.ns_overcall_raise_over_cue_four {
        agreements.decision.instinct.overcall_raise_over_cue_four = Some(count).filter(|&n| n > 0);
    }
    if let Some(count) = args.ns_overcall_raise_over_weak_two_raise {
        agreements
            .decision
            .instinct
            .overcall_raise_over_weak_two_raise = Some(count).filter(|&n| n > 0);
    }
    if let Some(count) = args.ns_balancing_double_over_weak_two {
        agreements.decision.instinct.balancing_double_over_weak_two =
            Some(count).filter(|&n| n > 0);
    }
    if let Some(count) = args.ns_balancing_double_over_three {
        agreements.decision.instinct.balancing_double_over_three = Some(count).filter(|&n| n > 0);
    }
    if let Some(most) = args.ns_balancing_double_over_three_shortness {
        agreements
            .decision
            .instinct
            .balancing_double_over_three_shortness = most;
    }
    if let Some(cards) = args.ns_overcall_raise_over_four {
        agreements.decision.instinct.overcall_raise_over_four = Some(cards).filter(|&n| n > 0);
    }
    if let Some(floor) = args.ns_overcall_raise_over_four_hcp {
        agreements.decision.instinct.overcall_raise_over_four_hcp = floor;
    }
    if args.ns_overcall_raise_to_five.is_some() {
        agreements.decision.instinct.overcall_raise_to_five = args.ns_overcall_raise_to_five;
    }
    if args.ns_opener_reopening_double_two.is_some() {
        agreements.decision.instinct.opener_reopening_double_two =
            args.ns_opener_reopening_double_two;
    }
    if let Some(floor) = args.ns_four_major_opening_double {
        agreements.decision.instinct.four_major_opening_double = Some(floor).filter(|&n| n > 0);
    }
    if args.ns_opener_reopening_double.is_some() {
        agreements.decision.instinct.opener_reopening_double = args.ns_opener_reopening_double;
    }
    if args.ns_no_opener_reopening_double {
        agreements.decision.instinct.opener_reopening_double = None;
    }
    if args.ns_no_notrump_overcall_raise_doubled {
        agreements.decision.instinct.notrump_overcall_raise_doubled = false;
    }
    if let Some(level) = args.ns_balancing_double_before_notrump {
        agreements.decision.instinct.balancing_double_before_notrump =
            Some(level).filter(|&n| n > 0);
    }
    if args
        .ns_balancing_double_before_notrump_one_level_length
        .is_some()
    {
        agreements
            .decision
            .instinct
            .balancing_double_before_notrump_one_level_length =
            args.ns_balancing_double_before_notrump_one_level_length;
    }
    agreements.decision.instinct.one_level_defend_pass = args.ns_one_level_defend_pass.into();
    if let Some(floor) = args.ns_balancing_double_over_response {
        agreements.decision.instinct.balancing_double_over_response =
            Some(floor).filter(|&n| n > 0);
    }
    if let Some(ceiling) = args.ns_overcall_ceiling {
        agreements.decision.instinct.overcall_ceiling = ceiling;
    }
    if let Some(ceiling) = args.ns_overcall_ceiling_over_preempt {
        agreements.decision.instinct.overcall_ceiling_over_preempt = Some(ceiling);
    }
    if let Some(hcp) = args.ns_overcall_notrump_advance {
        agreements.decision.instinct.overcall_notrump_advance = Some(hcp);
    }
    if let Some(hcp) = args.ns_unusual_notrump_game_raise {
        agreements.decision.instinct.unusual_notrump_game_raise = Some(hcp).filter(|&n| n > 0);
    }
    if args.ns_cue_raise_game_over_four {
        agreements.decision.instinct.cue_raise_game_over_four = true;
    }
    if args.ns_no_cue_raise_game_over_four {
        agreements.decision.instinct.cue_raise_game_over_four = false;
    }
    if args.ns_opener_redouble.is_some() {
        agreements.decision.instinct.opener_redouble = args.ns_opener_redouble;
    }
    if args.ns_strong_overcall_over_notrump {
        agreements.decision.instinct.strong_overcall_over_notrump = true;
    }
    if args.ns_four_level_overcall.is_some() {
        agreements.decision.instinct.four_level_overcall = args.ns_four_level_overcall;
    }
    if args.ns_no_four_level_overcall {
        agreements.decision.instinct.four_level_overcall = None;
    }
    if args.ns_four_level_overcall_five.is_some() {
        agreements.decision.instinct.four_level_overcall_five = args.ns_four_level_overcall_five;
    }
    if args.ns_no_four_level_overcall_five {
        agreements.decision.instinct.four_level_overcall_five = None;
    }
    if args.ns_four_level_overcall_five_points.is_some() {
        agreements.decision.instinct.four_level_overcall_five_points =
            args.ns_four_level_overcall_five_points;
    }
    // `0` is off: a count of zero would double everything, never an arm.
    if let Some(count) = args.ns_high_level_double {
        agreements.decision.instinct.high_level_double = Some(count).filter(|&n| n > 0);
    }
    if let Some(count) = args.ns_double_over_our_game {
        agreements.decision.instinct.double_over_our_game = Some(count).filter(|&n| n > 0);
    }
    if args.no_ns_doubled_artificial_runout {
        agreements.decision.instinct.doubled_artificial_runout = false;
    }
    // The competitive book.  `--uvu-x-floor` / `--uvu-cue-floor` still ride
    // inside the UvU gate, as they did as cells; the difference is that a
    // gated-off floor now stays at the shipped default instead of keeping
    // whatever the last-armed seat left on the thread.
    agreements.competition.uvu = !args.no_uvu;
    if !args.no_uvu {
        agreements.competition.uvu_x_floor = args.uvu_x_floor;
        agreements.competition.uvu_cue_floor = args.uvu_cue_floor;
    }
    agreements.competition.two_diamond_double = args
        .ns_2d_double
        .as_deref()
        .map(|spec| {
            let mut parts = spec.split(':');
            let mut next = || parts.next().and_then(|p| p.parse::<u8>().ok());
            let gate = (next()?, next()?, next()?);
            parts.next().is_none().then_some(gate)
        })
        .map(|gate| {
            gate.map(|(len, suit_hcp, floor)| (usize::from(len), suit_hcp, floor))
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "--ns-2d-double must be LEN:SUITHCP:HCP, got {:?}",
                        args.ns_2d_double
                    )
                })
        })
        .transpose()?;
    agreements.decision.their.two_clubs_landy = their_2c_landy(args)?;
    agreements.decision.their.two_diamonds_multi = their_2d_multi(args)?;
    if let Some(read) = args.ns_their_multi_read {
        agreements.decision.reading.their_multi_reading = read;
    }
    agreements.decision.reading.their_multi_advance_reading = args.ns_their_multi_advance_read;
    agreements.decision.reading.their_multi_double_reading = args.ns_their_multi_double_read;
    agreements.competition.defense_2c_landy_cues = args.defense_2c_landy_cues;
    agreements.competition.defense_2c_landy_low_minors = args.defense_2c_landy_low_minors;
    agreements.competition.defense_2c_landy_hcp_rungs = args.defense_2c_landy_hcp_rungs;
    // The stack knobs are engine-default ON (2026-08-14): only an explicit
    // flag overrides, so a plain vs-BBA run generates the shipped stack and a
    // pre-ship arm is spelled `--defense-2c-landy-<knob> false`.
    if let Some(v) = args.defense_2c_landy_transfer {
        agreements.competition.defense_2c_landy_transfer = v;
    }
    if let Some(v) = args.defense_2c_landy_cue_floor {
        agreements.competition.defense_2c_landy_cue_floor = v;
    }
    if let Some(v) = args.defense_2c_landy_fit_answers {
        agreements.competition.defense_2c_landy_fit_answers = v;
    }
    if let Some(v) = args.defense_2c_landy_competition {
        agreements.competition.defense_2c_landy_competition = v;
    }
    if let Some(v) = args.defense_2c_landy_bba {
        agreements.competition.defense_2c_landy_bba = v;
    }
    if let Some(v) = args.defense_2c_landy_weak_2d_cap {
        agreements.competition.defense_2c_landy_weak_2d_cap = v;
    }
    if let Some(v) = args.ns_completion_alerts {
        agreements.decision.reading.completion_alerts = v;
    }
    if let Some(v) = args.ns_declared_natural_walk {
        agreements.decision.reading.declared_natural_walk = v;
    }
    agreements.competition.competition_over_stayman = !args.no_ns_comp_over_stayman;
    agreements.competition.competitive_4333 = match args.ns_competitive_4333.as_str() {
        "allow" => pons::bidding::american::Competitive4333::Allow,
        "suppress" => pons::bidding::american::Competitive4333::Suppress,
        "suppress-stopper" => pons::bidding::american::Competitive4333::SuppressWithStopper,
        other => {
            anyhow::bail!(
                "--ns-competitive-4333 must be allow|suppress|suppress-stopper, got {other:?}"
            )
        }
    };
    agreements.competition.multi_stopper_ask = match args.ns_multi_stopper_ask.as_str() {
        "off" => pons::bidding::american::MultiStopperAsk::Off,
        "search" => pons::bidding::american::MultiStopperAsk::FitSearch,
        "place" => pons::bidding::american::MultiStopperAsk::OpenerPlaces,
        other => anyhow::bail!("--ns-multi-stopper-ask must be off|search|place, got {other:?}"),
    };
    agreements.competition.multi_weak_escape =
        match args.ns_multi_weak_escape.as_str() {
            "off" => None,
            n => Some(n.parse().map_err(|_| {
                anyhow::anyhow!("--ns-multi-weak-escape must be off|6|5, got {n:?}")
            })?),
        };
    agreements.competition.multi_balance = args.ns_multi_balance;
    agreements.competition.multi_kokish_kraft = !args.no_ns_multi_kokish_kraft;
    agreements.competition.multi_minor_slam_try = match args.ns_multi_minor_slam_try.as_str() {
        "off" => None,
        n => Some(
            n.parse()
                .expect("--ns-multi-minor-slam-try must be off or a points floor"),
        ),
    };
    agreements.competition.multi_doubler_major = !args.no_ns_multi_doubler_major;
    agreements.competition.lebensohl_signoff_raise = match args.ns_lebensohl_signoff_raise.as_str()
    {
        "off" => None,
        spec => {
            let parse = |n: &str| {
                n.parse()
                    .expect("--ns-lebensohl-signoff-raise must be off, N or WHITE:RED")
            };
            Some(match spec.split_once(':') {
                Some((white, red)) => (parse(white), parse(red)),
                None => (parse(spec), parse(spec)),
            })
        }
    };
    agreements.competition.multi_px_split = args.ns_multi_px_split;
    agreements.notrump.quantitative_six_notrump = !args.no_ns_quantitative_six_notrump;
    agreements.notrump.rebid_checkback = !args.no_ns_rebid_checkback;
    agreements.notrump.strong_two_notrump_floors = !args.no_ns_strong_two_notrump_floors;
    agreements.competition.multi_doubler_notrump = !args.no_ns_multi_doubler_notrump;
    agreements.competition.multi_doubler_minimum_notrump =
        !args.no_ns_multi_doubler_minimum_notrump;
    agreements.notrump.minor_transfer_slam_try = match args.ns_minor_transfer_slam_try.as_str() {
        "off" => None,
        n => Some(n.parse().map_err(|_| {
            anyhow::anyhow!("--ns-minor-transfer-slam-try must be off|POINTS, got {n:?}")
        })?),
    };
    agreements.notrump.minor_transfer_slam_fit = !args.no_ns_minor_transfer_slam_fit;
    agreements.competition.landy_minor_slam_answer = !args.no_ns_landy_minor_slam_answer;
    agreements.competition.landy_doubler_rebids = args.ns_landy_doubler_rebids;
    agreements.competition.landy_doubler_px = !args.no_ns_landy_doubler_px;
    agreements.competition.landy_doubler_white = args.ns_landy_doubler_white;
    agreements.competition.landy_opener_px = !args.no_ns_landy_opener_px;
    agreements.competition.landy_opener_rungs = !args.no_ns_landy_opener_rungs;
    agreements.competition.landy_opener_rungs_unless_favourable =
        !args.no_ns_landy_opener_rungs_unless_favourable;
    agreements.competition.landy_notrump_no_major = args.ns_landy_notrump_no_major;
    agreements.competition.landy_notrump_no_major_favourable =
        !args.no_ns_landy_notrump_no_major_favourable;
    agreements.competition.landy_splinter_rebids = !args.no_ns_landy_splinter_rebids;
    agreements.competition.landy_splinter_stopper = args.ns_landy_splinter_stopper;
    agreements.competition.landy_splinter_tails = !args.no_ns_landy_splinter_tails;
    agreements.competition.landy_doubler_game = !args.no_ns_landy_doubler_game;
    agreements.competition.landy_wilkosz = !args.no_ns_landy_wilkosz;
    agreements.competition.landy_major_jam = !args.no_ns_landy_major_jam;
    agreements.competition.defense_2c_landy_lia = args.ns_landy_lia;
    agreements.competition.defense_2c_landy_strength_majors = !args.no_ns_landy_strength;
    agreements.competition.defense_2c_landy_strength_doubles = !args.no_ns_landy_strength_doubles;
    agreements.competition.defense_2c_landy_strength_nv_invite =
        !args.no_ns_landy_strength_nv_invite;
    agreements.competition.landy_recue_signoff = !args.no_ns_landy_recue_signoff;
    agreements.competition.landy_doubler_catchall = args.ns_landy_doubler_catchall;
    agreements.competition.landy_doubler_three_honors = !args.no_ns_landy_doubler_three_honors;
    agreements.competition.landy_doubler_three_small = !args.no_ns_landy_doubler_three_small;
    agreements.competition.landy_texas = !args.no_ns_landy_texas;
    agreements.competition.landy_texas_floor = args.ns_landy_texas_floor;
    agreements.competition.competition_over_transfer = args.ns_comp_over_transfer;
    agreements.competition.cue_raise_answer = !args.no_ns_cue_raise_answer;
    agreements.competition.cue_minor_raise_answer = !args.no_ns_cue_minor_raise_answer;
    agreements.competition.modern_double_answer = !args.no_ns_modern_double_answer;
    agreements.competition.modern_double_both_majors = !args.no_ns_modern_double_both_majors;
    agreements.competition.other_major_takeout_double = !args.no_ns_other_major_takeout_double;
    agreements.competition.uvu_over_majors = !args.no_ns_uvu_over_majors;
    agreements.competition.uvu_over_minors = args.ns_uvu_over_minors;
    agreements.competition.weak_two_competition = args.ns_weak_two_comp;
    agreements.competition.strong_two_competition = !args.no_ns_strong_two_comp;
    agreements.competition.major_support_double = !args.no_ns_major_support_double;
    agreements.competition.free_bids = args.ns_free_bids;
    agreements.competition.free_bid_floor = args.ns_free_bid_floor;
    agreements.competition.free_1nt_floor = args.ns_free_1nt_floor;
    agreements.competition.free_bid_quality = args.ns_free_bid_quality;
    agreements.competition.negative_double_shape = match args.ns_negative_double_shape.as_str() {
        "both-majors" => pons::bidding::american::NegativeDoubleShape::BothMajors,
        "modern" => pons::bidding::american::NegativeDoubleShape::Modern,
        "cachalot" => pons::bidding::american::NegativeDoubleShape::Cachalot,
        "sputnik" => pons::bidding::american::NegativeDoubleShape::Sputnik,
        other => anyhow::bail!(
            "--ns-negative-double-shape must be both-majors|modern|cachalot|sputnik, got {other:?}"
        ),
    };
    agreements.competition.free_bid_style = match args.ns_free_bid_style.as_str() {
        "forcing" => pons::bidding::american::FreeBidStyle::Forcing,
        "negative" => pons::bidding::american::FreeBidStyle::Negative,
        "transfer" => pons::bidding::american::FreeBidStyle::Transfer,
        other => {
            anyhow::bail!("--ns-free-bid-style must be forcing|negative|transfer, got {other:?}")
        }
    };
    agreements.competition.high_overcall_responses = args.ns_high_overcall;
    if let Some(v) = args.ns_nt_high_overcall {
        agreements.competition.nt_high_overcall_responses = v;
    }
    if let Some(v) = args.ns_nt_high_overcall_3nt_stopper {
        agreements.competition.nt_high_overcall_3nt_stopper = v;
    }
    if let Some(v) = args.ns_nt_3c_transfers {
        agreements.competition.nt_3c_transfers = v;
    }
    if let Some(v) = args.ns_nt_high_overcall_x_major_at_four {
        agreements.competition.nt_high_overcall_x_major_at_four = v;
    }
    if let Some(v) = args.ns_nt_high_overcall_x_leave_in {
        agreements.competition.nt_high_overcall_x_leave_in = v;
    }
    if let Some(v) = args.ns_nt_high_overcall_x_leave_in_three {
        agreements.competition.nt_high_overcall_x_leave_in_three = v;
    }
    agreements
        .competition
        .nt_high_overcall_x_leave_in_unless_unfavourable =
        !args.no_ns_nt_high_overcall_x_leave_in_unless_unfavourable;
    if let Some(v) = args.ns_direct_3nt_stopper {
        agreements.competition.direct_3nt_stopper = v;
    }
    agreements.competition.cachalot_contested_x = !args.no_ns_cachalot_contested_x;
    agreements.competition.jordan_truscott = !args.no_ns_jordan_truscott;
    agreements.competition.weak_new_suit_rebid = !args.no_ns_weak_new_suit_rebid;
    agreements.competition.weak_new_suit_extras = !args.no_ns_weak_new_suit_extras;
    agreements.competition.weak_new_suit_length = args.ns_weak_new_suit_length;
    agreements.competition.doubled_notrump_pass = !args.no_ns_doubled_notrump_pass;
    agreements.competition.doubled_notrump_max_length = args.ns_doubled_notrump_max_length;
    agreements.competition.splinter_doubled = !args.no_ns_splinter_doubled;
    agreements.competition.competition_over_minor_transfer = !args.no_ns_comp_over_minor_transfer;
    agreements.competition.competition_over_diamond_transfer =
        !args.no_ns_comp_over_diamond_transfer;
    agreements.competition.diamond_transfer_responder_captain =
        !args.no_ns_diamond_transfer_captain;
    // The defensive book — what we play when they open.  Every field is
    // assigned, never merely set, for the same "arm, build, re-arm" reason the
    // cells were; the per-family payloads at the end now stay at the shipped
    // default when their family is not selected, instead of keeping whatever
    // the last-armed seat left on the thread.
    agreements.defense.weak_two_pass_gate = args.ns_weak_two_pass_gate;
    agreements.defense.weak_two_notrump_shape = args.ns_weak_two_notrump_shape;
    agreements.defense.weak_two_jump_overcall = args.ns_weak_two_jump_overcall;
    agreements.defense.weak_two_cue = args.ns_weak_two_cue;
    agreements.defense.weak_two_notrump_advances_enabled = args.ns_weak_two_nt_advances;
    agreements.defense.weak_two_overcall_discipline = !args.no_ns_weak_two_overcall_discipline;
    agreements.defense.weak_two_notrump_points = args
        .ns_weak_two_nt_points
        .split_once(':')
        .and_then(|(l, h)| Some((l.parse::<u8>().ok()?, h.parse::<u8>().ok()?)))
        .ok_or_else(|| {
            anyhow::anyhow!(
                "--ns-weak-two-nt-points must be LO:HI, got {:?}",
                args.ns_weak_two_nt_points
            )
        })?;
    agreements.defense.weak_two_overcall_points = {
        let band: Vec<u8> = args
            .ns_weak_two_overcall
            .split(':')
            .map(|n| n.parse::<u8>())
            .collect::<Result<_, _>>()
            .map_err(|_| {
                anyhow::anyhow!(
                    "--ns-weak-two-overcall must be LO2:HI2:LO3:HI3, got {:?}",
                    args.ns_weak_two_overcall
                )
            })?;
        let [two_lo, two_hi, three_lo, three_hi]: [u8; 4] = band[..].try_into().map_err(|_| {
            anyhow::anyhow!(
                "--ns-weak-two-overcall must be LO2:HI2:LO3:HI3, got {:?}",
                args.ns_weak_two_overcall
            )
        })?;
        (two_lo, two_hi, three_lo, three_hi)
    };
    agreements.defense.natural_double_shape = match args.ns_double_shape.as_str() {
        "any" => DoubleShape::Any,
        "semi" => DoubleShape::SemiBalanced,
        "balanced" => DoubleShape::Balanced,
        other => anyhow::bail!("--ns-double-shape must be any|semi|balanced, got {other:?}"),
    };
    agreements.defense.natural_double_weight = args.ns_double_weight;
    agreements.defense.takeout_support = match args.ns_takeout_support.as_str() {
        "off" => pons::bidding::american::TakeoutSupport::Off,
        "lenient" => pons::bidding::american::TakeoutSupport::Lenient,
        "strict" => pons::bidding::american::TakeoutSupport::Strict,
        other => anyhow::bail!("--ns-takeout-support must be off|lenient|strict, got {other:?}"),
    };
    agreements.defense.overcall_discipline = match args.ns_overcall_discipline.as_str() {
        "on" => true,
        "off" => false,
        other => anyhow::bail!("--ns-overcall-discipline must be on|off, got {other:?}"),
    };
    agreements.defense.direct_weak_jump_overcall = !args.no_ns_direct_weak_jump_overcall;
    agreements.defense.passed_hand_overcall = !args.no_ns_passed_hand_overcall;
    agreements.defense.two_level_minor_overcall_tight = args.ns_two_level_minor_overcall_tight;
    agreements.defense.two_level_minor_overcall_vul_tight =
        args.ns_two_level_minor_overcall_vul_tight;
    agreements.defense.nt_overcall_no_major = args.ns_nt_overcall_no_major;
    agreements.defense.nt_overcall_major_band = args.ns_nt_overcall_major_band;
    agreements.defense.direct_minor_weak_jump_overcall =
        !args.no_ns_direct_minor_weak_jump_overcall;
    agreements.defense.notrump_balancing_enabled = args.ns_balancing;
    agreements.defense.natural_overcall_hcp_floor = args.ns_nt_overcall_hcp_floor;
    agreements.defense.natural_overcall_advance_enabled = !args.no_ns_nt_overcall_advance;
    agreements.defense.woolsey_muiderberg_sit = !args.no_ns_woolsey_muiderberg_sit;
    agreements.defense.woolsey_tails = !args.no_ns_woolsey_tails;
    agreements.defense.woolsey_wide_unusual_2nt = args.ns_woolsey_wide_2nt;
    agreements.defense.responsive_overcall_enabled = !args.no_ns_responsive_overcall;
    agreements.defense.responsive_overcall_deny_three = args.ns_responsive_overcall_deny_three;
    agreements.defense.responsive_overcall_hcp_floor = args.ns_responsive_overcall_hcp;
    agreements.defense.weak_jump_overcall_points = args.ns_weak_jump_overcall_points;
    if let Some(n) = args.ns_weak_jump_overcall_read_points {
        agreements.defense.weak_jump_overcall_read_points = Some(n);
    }
    agreements.defense.weak_jump_seven_card = !args.no_ns_weak_jump_seven_card;
    agreements.defense.double_jump_overcall = !args.no_ns_double_jump_overcall;
    agreements.defense.advance_sohl_forced = !args.no_ns_advance_sohl_forced;
    agreements.defense.advance_sohl_doubled = args.ns_advance_sohl_doubled;
    agreements.defense.xx_dont_runout = !args.no_ns_xx_dont_runout;
    agreements.defense.xx_dont_major_first = args.ns_xx_dont_major_first.into();
    agreements.defense.nt_overcall_doubled_runout = !args.no_ns_nt_doubled_runout;
    agreements.defense.nt_overcall_stayman_doubled = !args.no_ns_nt_overcall_stayman_doubled;
    agreements.defense.stayman_defense_enabled = !args.no_ns_defense_to_their_stayman;
    agreements.defense.rich_advance_double_enabled = !args.no_ns_rich_advance;
    agreements.defense.advance_rubens_enabled = args.ns_advance_rubens;
    agreements.defense.advance_minor_jump_enabled = !args.no_ns_advance_minor_jump;
    agreements.defense.advance_2nt_continuation_enabled = !args.no_ns_advance_2nt_continuation;
    agreements.defense.longest_first_advance_enabled = !args.no_ns_longest_advance;
    agreements.defense.advance_pass_yield_major_enabled = args.ns_advance_pass_yield;
    agreements.defense.advance_sit_hcp_gate = args.ns_advance_sit_hcp;
    agreements.defense.transfer_defense_enabled = args.ns_transfer_defense;
    agreements.defense.minor_transfer_defense_enabled = args.ns_minor_transfer_defense;
    agreements.defense.diamond_transfer_defense_enabled = args.ns_diamond_transfer_defense;
    // Written on every family, not only the two that widen it: one value serves
    // both the conventional families and the natural overlay, so leaving it
    // alone would carry a widening into a family that never asked for one.
    // `(8, 13)` is the crate default.
    common::set_notrump_defense(
        &mut agreements,
        args.ns_notrump_defense,
        args.ns_dont_one_suiter_min,
    );
    match ns_defense {
        pons::bidding::american::NotrumpDefense::DirectDont => {
            agreements.defense.direct_dont_four_four = args.ns_dont_four_four;
        }
        pons::bidding::american::NotrumpDefense::Meckwell => {
            agreements.defense.meckwell_minor_major_44 = args.ns_meckwell_minor_major_44;
            agreements.defense.meckwell_x_four_four = !args.ns_meckwell_x_five_four;
        }
        _ => {}
    }
    agreements.opening.open_one_notrump = !args.no_our_1nt;
    agreements.opening.one_notrump_fifths = args.nt_fifths;
    agreements.opening.multi_two_diamonds = args.ns_multi_2d;
    agreements.opening.multi_two_diamonds_champion = !args.no_ns_multi_2d_champion;
    agreements.opening.five_five_four_two = args.ns_5542;
    agreements.opening.eleven_count_majors = args.ns_eleven_count_majors;
    agreements.opening.ten_count_majors = args.ns_ten_count_majors;
    agreements.opening.longer_suit_first = args.ns_longer_suit_first;
    agreements.opening.longer_hearts_first = !args.no_ns_longer_hearts_first;
    agreements.opening.strong_two_six_major = args.ns_strong_two_six_major;
    agreements.opening.wide_one_club = args.ns_wide_1c;
    agreements.rebid.odwrotka = args.ns_odwrotka;
    agreements.rebid.strong_two_positive = !args.no_ns_strong_two_positive;
    agreements.rebid.strong_two_grand = !args.no_ns_strong_two_grand;
    agreements.rebid.strong_two_positive_notrump = !args.no_ns_strong_two_positive_notrump;
    agreements.response.strong_two_loose_positive = !args.no_ns_strong_two_loose_positive;
    agreements.rebid.one_diamond_two_clubs = args.ns_one_diamond_two_clubs;
    agreements.rebid.passed_hand_major_pass = match args.ns_passed_hand_major_pass.as_str() {
        "off" => None,
        n => Some(n.parse().map_err(|_| {
            anyhow::anyhow!("--ns-passed-hand-major-pass must be off|HCP, got {n:?}")
        })?),
    };
    agreements.response.preemptive_minor_raise_pass =
        match args.ns_preemptive_minor_raise_pass.as_str() {
            "off" => None,
            n => Some(n.parse().map_err(|_| {
                anyhow::anyhow!("--ns-preemptive-minor-raise-pass must be off|HCP, got {n:?}")
            })?),
        };
    agreements.response.drury = !args.no_ns_drury;
    agreements.response.drury_splinters = !args.no_ns_drury_splinters;
    agreements.response.drury_keycard = args.ns_drury_keycard;
    agreements.decision.reading.forcing_nt_three_card_minor =
        !args.no_ns_forcing_nt_three_card_minor;
    agreements.response.up_the_line = !args.no_ns_up_the_line;
    agreements.response.major_choice_of_games = !args.no_ns_major_choice_of_games;
    agreements.response.two_over_one_fit = !args.no_ns_two_over_one_fit;
    agreements.response.two_over_one_gate = match args.ns_two_over_one_gate.as_str() {
        "points13" => pons::bidding::american::TwoOverOneGate::Points13,
        "hcp13" => pons::bidding::american::TwoOverOneGate::Hcp13,
        "hcp12" => pons::bidding::american::TwoOverOneGate::Hcp12,
        other => {
            anyhow::bail!("--ns-two-over-one-gate must be points13|hcp13|hcp12, got {other:?}")
        }
    };
    agreements.response.two_over_one_natural_lengths = args.ns_two_over_one_natural_lengths;
    agreements.response.two_over_one_hearts_first = args.ns_two_over_one_hearts_first;
    agreements.response.single_raise_gap = args.ns_single_raise_gap;
    agreements.response.heart_spade_strong_jump_shift =
        match args.ns_heart_spade_strong_jump_shift.as_str() {
            "off" => None,
            n => Some(n.parse().map_err(|_| {
                anyhow::anyhow!("--ns-heart-spade-strong-jump-shift must be off|N, got {n:?}")
            })?),
        };
    agreements.response.two_over_one_minor_before_spades =
        !args.no_ns_two_over_one_minor_before_spades;
    agreements.rebid.forcing_notrump_suit_invite = !args.no_ns_forcing_notrump_suit_invite;
    agreements.rebid.forcing_notrump_doubleton_raise = !args.no_ns_forcing_notrump_doubleton_raise;
    agreements.rebid.forcing_notrump_heart_raise = !args.no_ns_forcing_notrump_heart_raise;
    agreements.rebid.two_over_one_side_suit_first = !args.no_ns_two_over_one_side_suit_first;
    agreements.rebid.two_over_one_reverse_extras = !args.no_ns_two_over_one_reverse_extras;
    agreements.rebid.minor_jump_notrump = !args.no_ns_minor_jump_notrump;
    agreements.rebid.minor_jump_notrump_slam_try =
        match args.ns_minor_jump_notrump_slam_try.as_str() {
            "off" => None,
            n => Some(n.parse().map_err(|_| {
                anyhow::anyhow!("--ns-minor-jump-notrump-slam-try must be off|HCP, got {n:?}")
            })?),
        };
    agreements.rebid.heart_rebid_invite_accept = !args.no_ns_heart_rebid_invite_accept;
    agreements.rebid.heart_rebid_keycard = !args.no_ns_heart_rebid_keycard;
    agreements.rebid.diamond_rebid_fourth_suit = !args.no_ns_diamond_rebid_fourth_suit;
    agreements.rebid.fourth_suit_keycard = args.ns_fourth_suit_keycard;
    agreements.rebid.heart_spade_jump_shift = !args.no_ns_heart_spade_jump_shift;
    agreements.rebid.minor_jump_shift_answers = !args.no_ns_minor_jump_shift_answers;
    agreements.rebid.minor_jump_shift_slam = !args.no_ns_minor_jump_shift_slam;
    agreements.rebid.major_jump_rebid_shape = !args.no_ns_major_jump_rebid_shape;
    agreements.rebid.spade_raise_ladder = !args.no_ns_spade_raise_ladder;
    agreements.rebid.heart_raise_invite = args.ns_heart_raise_invite;
    agreements.rebid.heart_raise_game = args.ns_heart_raise_game;
    agreements.rebid.spade_raise_answers = args.ns_spade_raise_answers;
    agreements.rebid.spade_raise_game = !args.no_ns_spade_raise_game;
    agreements.rebid.spade_raise_splinter =
        match args.ns_spade_raise_splinter.as_str() {
            "off" => None,
            n => Some(n.parse().map_err(|_| {
                anyhow::anyhow!("--ns-spade-raise-splinter must be off|N, got {n:?}")
            })?),
        };
    agreements.rebid.heart_raise_splinter =
        match args.ns_heart_raise_splinter.as_str() {
            "off" => None,
            n => Some(n.parse().map_err(|_| {
                anyhow::anyhow!("--ns-heart-raise-splinter must be off|N, got {n:?}")
            })?),
        };
    agreements.rebid.forcing_notrump_heart_game = !args.no_ns_forcing_notrump_heart_game;
    agreements.rebid.forcing_notrump_heart_game_five = args.ns_forcing_notrump_heart_game_five;
    agreements.rebid.spade_raise_three_ask = args.ns_spade_raise_three_ask;
    agreements.rebid.spade_raise_four_ask = args.ns_spade_raise_four_ask;
    agreements.rebid.forcing_nt_two_suiter = !args.no_ns_forcing_nt_two_suiter;
    agreements.rebid.forcing_nt_six_four_hearts = !args.no_ns_forcing_nt_six_four_hearts;
    agreements.rebid.two_over_one_six_four_hearts = !args.no_ns_two_over_one_six_four_hearts;
    agreements.rebid.two_over_one_quantitative = !args.no_ns_two_over_one_quantitative;
    agreements.rebid.two_over_one_opener_invite = !args.no_ns_two_over_one_opener_invite;
    agreements.rebid.two_over_one_reverse_quantitative =
        !args.no_ns_two_over_one_reverse_quantitative;
    agreements.rebid.two_over_one_minor_raise_keycard =
        !args.no_ns_two_over_one_minor_raise_keycard;
    agreements.rebid.one_club_one_diamond_two_notrump_first =
        !args.no_ns_one_club_one_diamond_two_notrump_first;
    agreements.notrump.quantitative_thirty_two = !args.no_ns_quantitative_thirty_two;
    agreements.notrump.two_notrump_super_accept = !args.no_ns_two_notrump_super_accept;
    agreements.notrump.rebid_checkback_shape_keycard = !args.no_ns_rebid_checkback_shape_keycard;
    agreements.notrump.two_notrump_transfer_rebid = args.ns_two_notrump_transfer_rebid;
    agreements.rebid.heart_rebid_misfit_pass = !args.no_ns_heart_rebid_misfit_pass;
    agreements.rebid.minor_rebid_four_card_raise = !args.no_ns_minor_rebid_four_card_raise;
    agreements.rebid.spade_jump_rebid_invite = !args.no_ns_spade_jump_rebid_invite;
    agreements.rebid.heart_rebid_spade_rebid = !args.no_ns_heart_rebid_spade_rebid;
    agreements.response.choice_of_games_keycard = match args.ns_choice_of_games_keycard.as_str() {
        "off" => None,
        n => Some(n.parse().map_err(|_| {
            anyhow::anyhow!("--ns-choice-of-games-keycard must be off|POINTS, got {n:?}")
        })?),
    };
    agreements.rebid.meckstroth_adjunct = args.ns_meckstroth_adjunct;
    agreements.rebid.semiforcing_notrump = !args.no_ns_semiforcing_notrump;
    agreements.rebid.forcing_nt_reverse_heart_game = args.ns_forcing_nt_reverse_heart_game;
    agreements.rebid.forcing_nt_reverse_five_hearts = !args.no_ns_forcing_nt_reverse_five_hearts;
    agreements.rebid.forcing_nt_reverse_hcp_floor = !args.no_ns_forcing_nt_reverse_hcp_floor;
    agreements.rebid.xyz_second_major_first = !args.no_ns_xyz_second_major_first;
    agreements.rebid.xyz_invite_spade_preference = !args.no_ns_xyz_invite_spade_preference;
    agreements.rebid.xyz_weak_spade_preference = !args.no_ns_xyz_weak_spade_preference;
    agreements.rebid.xyz_notrump_invite_floor = args.ns_xyz_notrump_invite_floor;
    agreements.rebid.xyz_notrump_accept = args.ns_xyz_notrump_accept;
    agreements.rebid.xyz_minor_slam = !args.no_ns_xyz_minor_slam;
    agreements.response.major_game_tries = !args.no_ns_major_game_tries;
    agreements.response.major_raise_slam_try = !args.no_ns_major_raise_slam_try;
    agreements.response.limit_raise_acceptance = !args.no_ns_limit_raise_acceptance;
    agreements.rebid.new_minor_forcing = args.ns_new_minor_forcing;
    agreements.rebid.balanced_1nt_rebid = !args.no_ns_balanced_1nt_rebid;
    agreements.rebid.unbalanced_1nt_rebid = !args.no_ns_unbalanced_1nt_rebid;
    agreements.rebid.major_rebid_tails = !args.no_ns_major_rebid_tails;
    agreements.rebid.fourth_suit_forcing = !args.no_ns_fourth_suit_forcing;
    agreements.game_force.second_suit_agreement = !args.no_ns_second_suit_agreement;
    agreements.game_force.heart_raise_keycard = match args.ns_heart_raise_keycard.as_str() {
        "off" => None,
        n => Some(n.parse().map_err(|_| {
            anyhow::anyhow!("--ns-heart-raise-keycard must be off|POINTS, got {n:?}")
        })?),
    };
    agreements.game_force.opener_third = !args.no_ns_opener_third;
    agreements.game_force.game_backstop = args.ns_game_backstop;
    agreements.notrump.transfer_longer_major = !args.no_ns_transfer_longer;
    agreements.notrump.transfer_super_accept = args.ns_transfer_super_accept;
    agreements.notrump.transfer_slam_try = !args.no_ns_transfer_slam_try;
    agreements.notrump.texas_slam_drive = !args.no_ns_texas_slam_drive;
    agreements.notrump.minor_min_to_3nt = args.ns_minor_min_to_3nt;
    agreements.notrump.stayman_both_majors = !args.no_ns_stayman_both_majors;
    agreements.notrump.stayman_5card_max = !args.no_ns_stayman_5card_max;
    agreements.notrump.invitational_5card_majors = !args.no_ns_invitational_5card_majors;
    agreements.notrump.stayman_cue_continuation = !args.no_ns_stayman_cue_continuation;
    agreements.notrump.texas_game_floor = args.ns_texas_game_floor;
    agreements.notrump.sixcard_invite_floor = args.ns_sixcard_invite_floor;
    agreements.notrump.sixcard_accept_floor = args.ns_sixcard_accept_floor;
    if let Some(preset) = &args.ns_preset {
        common::apply_preset(&mut agreements, preset)?;
    }
    Ok(agreements)
}

#[allow(clippy::too_many_lines)]
fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let path = std::env::var("BBA_LIB").unwrap_or_else(|_| DEFAULT_LIB.into());
    if args.provenance {
        return common::print_provenance(&path);
    }
    if let Some(file) = &args.verify {
        return common::verify_shard(file, args.count, args.seed);
    }
    // A full `.bbsa` card expands to convention overrides applied before the
    // explicit `--*-conv` singles, so singles override the card.
    let their_conv = match &args.their_card {
        Some(file) => {
            let card = load_bbsa(file)?;
            anyhow::ensure!(
                card.system == args.system,
                "`{file}` is system {}; pass `--system {}` to match",
                card.system,
                card.system,
            );
            let mut conv = card.toggles;
            conv.extend(args.their_conv.iter().cloned());
            conv
        }
        None => args.their_conv.clone(),
    };
    let (our_system, our_conv) = match &args.our_card {
        Some(file) => {
            let card = load_bbsa(file)?;
            if let Some(system) = args.our_system {
                anyhow::ensure!(
                    card.system == system,
                    "`{file}` is system {}, but --our-system says {system}",
                    card.system,
                );
            }
            let mut conv = card.toggles;
            conv.extend(args.our_conv.iter().cloned());
            (Some(card.system), conv)
        }
        None => (args.our_system, args.our_conv.clone()),
    };
    let bba = match BbaOracle::load(&path, args.system, their_conv.clone()) {
        Ok(bba) => bba,
        Err(error) => {
            eprintln!(
                "could not load EPBot native lib at `{path}`: {error}\n\
                 Fetch it with `git submodule update --init vendor/bba`, or set BBA_LIB."
            );
            std::process::exit(1);
        }
    };
    // When advertising natural, the opponent bot at *our* table reads our 1NT
    // overcalls naturally: disable its 1NT-defense conventions on top of
    // `--their-conv`.  Used only where `ours` defends; the all-BBA reference keeps
    // the plain `bba` (BBA's genuine Multi-Landy).
    anyhow::ensure!(
        !(args.advertise_natural && args.advertise_landy),
        "--advertise-natural and --advertise-landy are mutually exclusive"
    );
    let bba_vs_natural = if args.advertise_natural || args.advertise_landy {
        let mut conv = their_conv.clone();
        // Disclose our defense by setting how the opponent bot reads us: drop every
        // 1NT-defense convention, then (for Landy) re-enable just `Landy` so our `2♣`
        // reads as both majors and the rest natural.
        for name in ["Multi-Landy", "Cappelletti", "Landy"] {
            let on = (name == "Landy" && args.advertise_landy) as c_int;
            conv.push((CString::new(name).expect("a literal name has no NUL"), on));
        }
        // ⚠ Known gap (found 2026-08-15): this oracle never receives
        // `.with_opponents(disclosure)`, so beyond the three rows above it
        // falls back to modelling us as playing its own system (the
        // undeclared-opponents default in `oracle/mod.rs`).  Handing it the
        // disclosure card is NOT a safe one-line fix: the generated card
        // carries its own Landy-family rows, and the push order against these
        // load-time rows is unverified — a card push after load would clobber
        // the advertisement and silently break `--advertise-landy`.  Priced
        // as a known mis-model of the advertise-* lanes; fixing it needs a
        // probe of EPBot's row-push order first.
        Some(BbaOracle::load(&path, args.system, conv)?)
    } else {
        None
    };
    let agreements = arm_knobs(&args)?;
    let bba = bba.with_opponents(disclosure(&args, &agreements)?);
    // Read under *our* armed knobs, before the opponent seat borrows the
    // thread: this is the card whoever faces `--their-floor` is playing.
    let our_card = floor_card(&args.our_floor, &agreements)?;
    // The opponent seat's own command line, and the one we *say* it is playing.
    let their_ns = args.their_ns.as_deref().map(seat_args).transpose()?;
    let declared_as = args.declare_as.as_deref().map(seat_args).transpose()?;
    anyhow::ensure!(
        their_ns.is_none() || args.their_floor.is_some(),
        "--their-ns needs --their-floor: EPBot has no pons knobs to arm"
    );
    anyhow::ensure!(
        declared_as.is_none() || args.declare_opponents,
        "--declare-as moves the card handed to our net; it needs --declare-opponents"
    );
    /// Build one seat's agreements and run `read` under that value
    fn under<T>(
        seat: Option<&Args>,
        restore: &Args,
        read: impl FnOnce(Agreements) -> anyhow::Result<T>,
    ) -> anyhow::Result<T> {
        match seat {
            // No second seat: preserve the historical subset that this branch
            // captured from ambient cells, plus the competition/defense values
            // it already pasted explicitly.  Other areas remain shipped
            // defaults exactly as before.
            None => {
                let armed = arm_knobs(restore)?;
                let mut ambient = Agreements::default();
                ambient.decision.eval_auction = armed.decision.eval_auction;
                ambient.decision.eval_shape = armed.decision.eval_shape;
                ambient.decision.blind_inference = armed.decision.blind_inference;
                ambient.decision.two_over_one_force = armed.decision.two_over_one_force;
                ambient.decision.transfer_gf_majors = armed.decision.transfer_gf_majors;
                ambient.decision.transfer_gf_hearts = armed.decision.transfer_gf_hearts;
                ambient.decision.strong_two_waiting = armed.decision.strong_two_waiting;
                ambient.competition = armed.competition;
                ambient.defense = armed.defense;
                ambient.instinct = armed.instinct;
                read(ambient)
            }
            Some(seat) => {
                let agreements = arm_knobs(seat)?;
                read(agreements)
            }
        }
    }
    // Our partnership reads the live knobs for both its rules and its own card, so it
    // is built here, under the same "every `--ns-*` first" rule as `disclosure`.
    // The opponents' card is a property of *their* engine, so it comes off the
    // oracle actually seated opposite us — `--advertise-natural` swaps that
    // oracle for one with the 1NT defenses dropped, and the net should be told
    // about the seat it faces, not the one it does not.
    let mut our_floor = if args.declare_opponents {
        anyhow::ensure!(
            args.our_system.is_none(),
            "--declare-opponents declares them to *our net*; --our-system \
             replaces our side with EPBot, which has no net to declare to"
        );
        let theirs = match &args.their_floor {
            // A pons opponent declares the card its own name generates, and
            // (read under `--their-ns`) any agreement the knobs can express.
            // What is refused is the *inexpressible* half of the deviation
            // panel: no card row carries
            // `--their-dial`'s strength shift, a four-card overcall style, or
            // undisciplined weak twos, so declaring those would claim a system
            // they are not playing — the one error the net cannot see.
            // `--their-offshape-1nt` is expressible (two 1NT shape rows), so it
            // rides `--their-ns`'s transaction below instead of being refused.
            Some(name) => {
                anyhow::ensure!(
                    args.their_dial == 0
                        && !args.their_overcall_four_card
                        && !args.their_wild_weak_two,
                    "--declare-opponents cannot describe a deviant --their-floor: \
                     no card row expresses --their-dial / --their-overcall-four-card \
                     / --their-wild-weak-two"
                );
                // A `--declare-as` arm replaces the reading wholesale, so the
                // real deviation rides only the honest one.  No `--ns-*` knob
                // touches the off-shape cell, so resetting it to the crate
                // default is exact.
                let offshape = declared_as.is_none() && args.their_offshape_1nt;
                under(
                    declared_as.as_ref().or(their_ns.as_ref()),
                    &args,
                    |mut theirs| {
                        theirs.opening.one_notrump_offshape = offshape;
                        floor_card(name, &theirs)
                    },
                )?
            }
            None => bba_vs_natural.as_ref().unwrap_or(&bba).card(),
        };
        seat_floor_vs(&args.our_floor, &theirs, &agreements)?
    } else {
        seat_floor(&args.our_floor, &agreements)?
    };
    if args.ns_probe > 0 {
        // Fixed seed: every shard of an arm probes the identical map, so the
        // arm's readings are consistent across its shards.
        // Armed before the probe so its fixed-point iteration serves through
        // the same fold consumption will (see `Partnership::probe`).  Both settings
        // are pinned into the partnership at build and are only knowable after it,
        // so each moves on this partnership's own copy.
        our_floor.profile_mut().reading.probed_vacuous = args.ns_probe_vacuous;
        if let Some(kappa) = args.ns_probe_kappa {
            our_floor.profile_mut().reading.probed_kappa = kappa;
        }
        let report = our_floor.probe(args.ns_probe, 0x9B0BE);
        eprintln!("probed {} boards: {report}", args.ns_probe);
        if !args.ns_probe_vacuous {
            our_floor.profile_mut().reading.probed = true;
        }
    }
    let our_floor = our_floor;
    // The deviation panel's opponent: a second pons book built under the
    // `--their-*` deviation knobs (and its own `--ns-*`), all reset afterwards
    // so only this book carries them — they are read at book construction, the
    // same discipline `--ns-*` follows above.
    let their_floor = match &args.their_floor {
        Some(name) => {
            // `--ns-probe` above moved the probed overlay only on
            // `our_floor`'s pinned profile. Their book never probed, so its
            // separately built agreements retain the shipped-off settings.
            let built = under(their_ns.as_ref(), &args, |theirs| {
                deviant_floor(
                    name,
                    &our_card,
                    &theirs,
                    args.their_dial,
                    args.their_overcall_four_card,
                    args.their_offshape_1nt,
                    args.their_wild_weak_two,
                )
            })?;
            Some(built)
        }
        None => None,
    };
    // The reading channel (Phase 2b), attached here because it needs the
    // opponents' *partnership*, which only exists once their deviation knobs have
    // been applied and reset.  Probing above ran on our own books, which is
    // right: the probe measures what we bid, and our bidding table is what
    // this leaves alone.
    let (our_floor, their_floor) = if args.declare_books_mutually {
        let Some(them) = their_floor else {
            anyhow::bail!("--declare-books-mutually needs --their-floor");
        };
        let ours = our_floor;
        (
            ours.clone().with_opponents(&them),
            Some(them.with_opponents(&ours)),
        )
    } else if args.declare_their_book {
        let Some(them) = their_floor.as_ref() else {
            anyhow::bail!(
                "--declare-their-book reads their calls off their books, so it \
                 needs a pons --their-floor to read"
            );
        };
        (our_floor.with_opponents(them), their_floor)
    } else if declares_european_minors(&args) {
        (
            european_minors_opponents(our_floor, &agreements),
            their_floor,
        )
    } else {
        (our_floor, their_floor)
    };
    // Blind arm of the deviation panel: our side reads with the two opponent
    // seats' readings blanked.  The setting is pinned into a partnership, so this is
    // a copy of our floor with one field moved rather than a global set — the
    // pons book seated opposite us keeps its own readings.  (A BBA oracle has no
    // pons readings to blank, so the flag only reaches the floor.)
    let our_floor = if args.ns_blind_opponent_reading {
        blinded(&our_floor)
    } else {
        our_floor
    };
    let our_oracle = match our_system {
        Some(system) => Some(BbaOracle::load(&path, system, our_conv.clone())?),
        None => None,
    };
    let ours: &dyn Bidder = match &our_oracle {
        Some(oracle) => oracle,
        None => &our_floor,
    };
    let opponent: &dyn Bidder = match (&their_floor, &bba_vs_natural) {
        (Some(deviant), _) => deviant,
        (None, Some(oracle)) => oracle,
        (None, None) => &bba,
    };
    // Labels name the card file rather than spelling out its ~257 toggles;
    // explicit `--*-conv` singles still render individually.
    let our_label = match our_system {
        Some(system) => format!(
            "BBA {}{}{}",
            system_label(system),
            label_card(&args.our_card),
            label_overrides(&args.our_conv)
        ),
        None => {
            let mut label = format!("our {} floor", args.our_floor);
            if args.declare_opponents {
                label += " [declared opponents]";
            }
            if args.declare_their_book {
                label += " [their books]";
            }
            if args.declare_books_mutually {
                label += " [mutual books]";
            }
            if args.no_declare_their_european_minors {
                label += " [their minors as ours]";
            }
            if let Some(spec) = &args.declare_as {
                label += &format!(" [declared as {spec}]");
            }
            label
        }
    };
    let their_label = if let Some(name) = &args.their_floor {
        let mut label = format!("their {name} floor");
        if args.their_dial != 0 {
            label += &format!(" [dial {}]", args.their_dial);
        }
        for (on, tag) in [
            (args.their_overcall_four_card, "4-card overcalls"),
            (args.their_offshape_1nt, "off-shape 1NT"),
            (args.their_wild_weak_two, "wild weak twos"),
        ] {
            if on {
                label += &format!(" [{tag}]");
            }
        }
        if let Some(spec) = &args.their_ns {
            label += &format!(" [{spec}]");
        }
        label
    } else {
        format!(
            "BBA {}{}{}{}",
            system_label(args.system),
            label_card(&args.their_card),
            label_overrides(&args.their_conv),
            // Disclosure configures BBA's *view of us*, so it belongs on their label.
            match args.disclose.as_str() {
                "off" => String::new(),
                told => format!(" [told: {told}]{}", label_overrides(&args.disclose_conv)),
            },
        )
    };
    let isolate_opening = args.isolate_opening.as_str();
    anyhow::ensure!(
        matches!(isolate_opening, "off" | "bba" | "pons"),
        "--isolate-opening must be off, bba, or pons"
    );
    anyhow::ensure!(
        !(args.isolate_defense && isolate_opening != "off"),
        "--isolate-defense and --isolate-opening are mutually exclusive"
    );
    // The isolation modes and `--our-system` both seat BBA where the deviant
    // book would go, so the comparison they name no longer exists.
    anyhow::ensure!(
        args.their_floor.is_none()
            || (isolate_opening == "off" && !args.isolate_defense && our_system.is_none()),
        "--their-floor is incompatible with --isolate-opening/--isolate-defense/--our-system"
    );
    anyhow::ensure!(
        args.their_floor.is_some()
            || (args.their_dial == 0
                && !args.their_overcall_four_card
                && !args.their_offshape_1nt
                && !args.their_wild_weak_two),
        "the --their-dial/--their-* deviation knobs need --their-floor"
    );

    let seed = args.seed.unwrap_or_else(rand::random);
    let mut rng = StdRng::seed_from_u64(seed);

    // Bid every board at both tables, dealer rotating per board.  Sequential by
    // design: each EPBot decision creates/destroys a native bot through the FFI,
    // which we do not assume is thread-safe.  With --filter-1nt, keep dealing
    // until `count` deals carry a 1NT-opener candidate.
    let mut boards: Vec<Board> = Vec::with_capacity(args.count);
    let mut scanned = 0usize;
    // The armed `--filter-*` scans; a deal is kept only when all accept it.
    let scans: Vec<Filter> = [
        (args.filter_landy, Filter::Landy),
        (args.filter_preempt, Filter::Preempt),
        (args.filter_multi_slam, Filter::MultiSlam),
        (args.filter_lebensohl_raise, Filter::LebensohlRaise),
        (args.filter_spade_raise, Filter::SpadeRaise),
        (args.filter_heart_raise, Filter::HeartRaise),
        (args.filter_other_major_double, Filter::OtherMajorDouble),
        (args.filter_1nt, Filter::OneNt),
    ]
    .into_iter()
    .filter_map(|(armed, scan)| armed.then_some(scan))
    .collect();
    while boards.len() < args.count {
        let deal = full_deal(&mut rng);
        scanned += 1;
        if !scans.iter().all(|scan| scan.accepts(&deal, args.wide_1nt)) {
            continue;
        }
        let dealer = Seat::ALL[boards.len() % 4];
        // For `--isolate-opening pons` the defender is ours at *both* tables, so our
        // N/S opens against our own defense at table A; otherwise BBA defends.
        let defender_a: &dyn Bidder = if isolate_opening == "pons" {
            ours
        } else {
            opponent
        };
        let table_a = bid_out(ours, defender_a, true, dealer, args.vulnerability, &deal);
        // Opening-isolation modes keep only boards where our N/S actually opened 1NT.
        if isolate_opening != "off" && !matches!(opening_1nt(&table_a, dealer), Some((_, true))) {
            continue;
        }
        let table_b = match isolate_opening {
            // BBA opens 1NT at table B; the defender matches table A (BBA / pons), so
            // the only thing that varies is the opener.  The swing is pure opening.
            "bba" => bid_out(&bba, &bba, true, dealer, args.vulnerability, &deal),
            "pons" => bid_out(&bba, ours, true, dealer, args.vulnerability, &deal),
            _ if args.isolate_defense => {
                // Keep only boards where BBA (E/W) opened 1NT and our N/S defended,
                // and compare against an all-BBA table: same BBA opener + responses,
                // only the defender differs.  The swing is then pure defense quality.
                if !matches!(opening_1nt(&table_a, dealer), Some((_, false))) {
                    continue;
                }
                bid_out(&bba, &bba, true, dealer, args.vulnerability, &deal)
            }
            _ => bid_out(ours, opponent, false, dealer, args.vulnerability, &deal),
        };
        boards.push(Board {
            deal,
            dealer,
            table_a,
            table_b,
        });
    }

    let dump = Dump {
        our_label,
        their_label,
        vulnerability: args.vulnerability,
        seed: Some(seed),
        gen_args: std::env::args().skip(1).collect(),
        declared_european_minors: Some(declares_european_minors(&args)),
        boards,
    };
    match args.output.as_deref() {
        Some(path) => common::write_atomically(path, |out| Ok(serde_json::to_writer(out, &dump)?))?,
        None => serde_json::to_writer(std::io::stdout().lock(), &dump)?,
    }
    eprintln!(
        "bba-gen: {} (us) vs {} (them), vulnerability {} — wrote {} boards ({scanned} scanned){}",
        dump.our_label,
        dump.their_label,
        dump.vulnerability,
        dump.boards.len(),
        match args.output.as_deref() {
            Some(path) => format!(" to {path}"),
            None => " to stdout".into(),
        },
    );
    // One shard is one process, so an arm's attribution is the sum of these
    // lines over its shards.  Silent only when the gate is off
    // (`--no-ns-competitive-accountant`) or nothing tripped it.
    let [vetoes, doubles, passes] = pons::bidding::instinct::competitive_counts();
    if vetoes | doubles | passes != 0 {
        eprintln!(
            "bba-gen: competitive accountant fired — {vetoes} bid vetoes, {doubles} double masks, {passes} pass demotions"
        );
    }
    let [taken, masks] = pons::bidding::instinct::new_suit_counts();
    if (taken | masks) != 0 {
        eprintln!(
            "bba-gen: phantom-suit rail fired — {taken} decisions whose top call it took, {masks} candidate bids masked"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests;
