//! One decision, explained: what the live [`pons::american`] partnership reads
//! about partner and RHO at an auction, which node answers (provenance), and
//! the top logits with the rule that produced each — the CLI twin of
//! `Partnership::explain_call`.
//!
//! ```text
//! cargo run --release --example probe-decision -- "Q93.K43.AKJT.Q42" "1NT (2♠) 2NT - 3♣ - 3♦ -" [none|both|we|they]
//! ```
//!
//! `PROBE_FLOOR=instinct` swaps the shipped net floor for the deterministic one,
//! which is what an anchor `floor#N` row was generated under.
//! `PROBE_NT_HIGH_OVERCALL=1` (or `=transfers`) engages the default-off N3
//! package over their three-level overcall of our `1NT`.
//! `PROBE_THEIR_2D_MULTI=1` declares their `(2♦)` a Multi (§N4) — without it
//! this lane silently probes the natural `(2♦)` leg — and
//! `PROBE_MULTI_WEAK_ESCAPE=6|5` adds the default-off floorless weak escape.
//! `PROBE_THEIR_2C_LANDY=1` declares their `(2♣)` Landy, and
//! `PROBE_NS_LANDY_LIA=1` puts §N1-lia's ladder (default off) over it — inert
//! without the first, like every other `PROBE_LANDY_*` knob.
//! `PROBE_NEW_SUIT_VETO=1` arms the floor's phantom-suit rail (default off).
//! `PROBE_LAW_RAISE=off|0|1` sets the Law-raise rail's slack (default 0).
//! `PROBE_SPADE_RAISE_SPLINTER=off|1|4` sets opener's splinter raise over
//! `1x - 1♠` (default 4, any singleton; 1 = BBA's small-singleton rule);
//! `PROBE_HEART_RAISE_SPLINTER=off|1|4` its mirror over `1m - 1♥` (default 4).
//! `PROBE_ONE_CLUB_ONE_DIAMOND_2NT_FIRST=off` puts `1M` back ahead of the
//! balanced 18–19 `2NT` after `1♣ - 1♦` (default on).
//! `PROBE_QUANTITATIVE_THIRTY_TWO=off` turns off the 32-HCP quantitative bands
//! (`notrump.quantitative_thirty_two`, default on).
//! `PROBE_TWO_NOTRUMP_SUPER_ACCEPT=off` turns off the `4M` jump over
//! `2NT - 3♦/3♥` with four-card support
//! (`notrump.two_notrump_super_accept`, default on).
//! `PROBE_SEAM_SPLIT=1` turns on `defense.defensive_seam_split` (default off):
//! the level-split overcall/double seam and the doubler's rebids.
//! `PROBE_SOHL_DOUBLED=1` turns on `defense.advance_sohl_doubled` (default
//! off): the Sohl advance through their double of `2NT` or of the `3♣` puppet.
//!
//! Born on the N2 forensic (`docs/one-notrump-competitive.md` §N2): opener
//! after the weak Lebensohl sign-off read partner as `hcp 6..37`, every suit
//! `0..13`, and the floor bid `3NT`.

use contract_bridge::Hand;
use contract_bridge::auction::{Call, RelativeVulnerability};
use pons::bidding::agreements::Agreements;
use pons::{american, american_instinct};

fn main() {
    let mut args = std::env::args().skip(1);
    let hand: Hand = args.next().expect("hand").parse().expect("hand parses");
    let auction: Vec<Call> = args
        .next()
        .expect("auction")
        .split_whitespace()
        .map(|c| match c.trim_matches(['(', ')']) {
            "-" | "P" => Call::Pass,
            "X" => Call::Double,
            "XX" => Call::Redouble,
            other => Call::Bid(other.parse().expect("bid parses")),
        })
        .collect();
    let vul: RelativeVulnerability =
        args.next()
            .map_or(RelativeVulnerability::NONE, |v| match v.as_str() {
                "both" => RelativeVulnerability::ALL,
                "we" | "us" => RelativeVulnerability::WE,
                "they" => RelativeVulnerability::THEY,
                _ => RelativeVulnerability::NONE,
            });
    let mut agreements = Agreements::default();
    // `ReadingScope::All` is the default since 2026-08-16; `PROBE_SCOPE=alerted`
    // (or `none`) shows what the alert gate used to hide.
    match std::env::var("PROBE_SCOPE").as_deref() {
        Ok("all") => {
            agreements.decision.reading.scope = pons::bidding::inference::ReadingScope::All
        }
        Ok("alerted") => {
            agreements.decision.reading.scope = pons::bidding::inference::ReadingScope::Alerted;
        }
        Ok("none") => {
            agreements.decision.reading.scope = pons::bidding::inference::ReadingScope::None
        }
        _ => {}
    }
    // Each made call's strength ceilings, not just its floors — on by default
    // since 2026-08-16, so `PROBE_CEILINGS=0` is the interesting one: it puts
    // the sign-off above back to reading `hcp 6..37`.
    match std::env::var("PROBE_CEILINGS").as_deref() {
        Ok("0") => agreements.decision.reading.strength_ceilings = false,
        Ok("1") => agreements.decision.reading.strength_ceilings = true,
        _ => {}
    }
    // Sibling-gate exclusion on made bids (Phase 4 of
    // docs/authored-reading-handoff.md) is default ON since 2026-08-17, so
    // `PROBE_BID_EXCLUSION=0` is the interesting one: it puts a bid made
    // through one rule back to reading only that rule (plus the natural walk
    // where the rule was a catch-all), instead of also outside every
    // strictly-heavier sibling gate it declined.
    match std::env::var("PROBE_BID_EXCLUSION").as_deref() {
        Ok("0") => agreements.decision.reading.bid_exclusion = false,
        Ok("1") => agreements.decision.reading.bid_exclusion = true,
        _ => {}
    }
    // The instinct force's ceiling read is default ON since 2026-08-16, so
    // `PROBE_FORCING_CEILING=0` is the interesting one: it puts the Lebensohl
    // sign-off above back to forcing us to game on auction shape alone.
    match std::env::var("PROBE_FORCING_CEILING").as_deref() {
        Ok("0") => agreements.decision.instinct.forcing_ceiling_read = false,
        Ok("1") => agreements.decision.instinct.forcing_ceiling_read = true,
        _ => {}
    }
    // `PROBE_UPGRADE_CLOSURE=1` closes `hcp` against `points` through the shape
    // upgrade (C2 of docs/dnf-migration.md): a box whose lengths force balanced
    // reads `points == hcp` instead of carrying the scale's 2-HCP slack.
    match std::env::var("PROBE_UPGRADE_CLOSURE").as_deref() {
        Ok("0") => agreements.decision.reading.upgrade_closure = false,
        Ok("1") => agreements.decision.reading.upgrade_closure = true,
        _ => {}
    }
    // N3's `1NT (3x)` package is default-off while its A/B runs, so probing
    // its readings needs the knob (`=transfers` also engages the `(3♣)`
    // transfer variant).
    match std::env::var("PROBE_NT_HIGH_OVERCALL").as_deref() {
        Ok("transfers") => {
            agreements.competition.nt_high_overcall_responses = true;
            agreements.competition.nt_3c_transfers = true;
        }
        Ok("1") => agreements.competition.nt_high_overcall_responses = true,
        Ok("0") => agreements.competition.nt_high_overcall_responses = false,
        _ => {}
    }
    // Their `(2♦)` is a *disclosure* (`decision.their`), undeclared by default,
    // and this probe had no channel for one — so every forensic in the N4 lane
    // silently read the natural `(2♦)` leg.  `PROBE_MULTI_WEAK_ESCAPE=6` (or
    // `5`) rides it with the default-off floorless escape.
    match std::env::var("PROBE_THEIR_2D_MULTI").as_deref() {
        Ok("0") => agreements.decision.their.two_diamonds_multi = false,
        Ok(_) => agreements.decision.their.two_diamonds_multi = true,
        Err(_) => {}
    }
    // Opener's splinter raise over `1x - 1♠` (`rebid.spade_raise_splinter`,
    // default 4, any singleton): `PROBE_SPADE_RAISE_SPLINTER=1` is BBA's
    // small-singleton rule, `=off` the blind `4♠`.
    match std::env::var("PROBE_SPADE_RAISE_SPLINTER").as_deref() {
        Ok("0") | Ok("off") => agreements.rebid.spade_raise_splinter = None,
        Ok(n) => agreements.rebid.spade_raise_splinter = Some(n.parse().expect("a suit HCP cap")),
        Err(_) => {}
    }
    match std::env::var("PROBE_HEART_RAISE_SPLINTER").as_deref() {
        Ok("0") | Ok("off") => agreements.rebid.heart_raise_splinter = None,
        Ok(n) => agreements.rebid.heart_raise_splinter = Some(n.parse().expect("a suit HCP cap")),
        Err(_) => {}
    }
    match std::env::var("PROBE_MULTI_WEAK_ESCAPE").as_deref() {
        Ok("0") | Ok("off") => agreements.competition.multi_weak_escape = None,
        Ok(n) => agreements.competition.multi_weak_escape = Some(n.parse().expect("a suit length")),
        Err(_) => {}
    }
    // The Kokish–Kraft whole-table counter (`competition.multi_kokish_kraft`,
    // shipped default-on 2026-08-25), which needs `PROBE_THEIR_2D_MULTI` set
    // to do anything at all.  `=0` falls back to the v7 subtree.
    if std::env::var("PROBE_MULTI_KOKISH_KRAFT").is_ok_and(|v| v == "0") {
        agreements.competition.multi_kokish_kraft = false;
    }
    // The `4m` slam try above a completed K–K minor transfer
    // (`competition.multi_minor_slam_try`, default `13`): `PROBE_MULTI_MINOR_SLAM=off`
    // disarms it, a number re-floors it, and it needs both of the two above to
    // do anything.
    match std::env::var("PROBE_MULTI_MINOR_SLAM").as_deref() {
        Ok("0") | Ok("off") => agreements.competition.multi_minor_slam_try = None,
        Ok(n) => {
            agreements.competition.multi_minor_slam_try = Some(n.parse().expect("a points floor"));
        }
        Err(_) => {}
    }
    // The doubler's natural other major (`competition.multi_doubler_major`,
    // shipped default-on 2026-08-26, §N4-KK residue 4): `=0` withholds it.
    // Needs both of the two above to do anything.
    if std::env::var("PROBE_MULTI_DOUBLER_MAJOR").is_ok_and(|v| v == "0") {
        agreements.competition.multi_doubler_major = false;
    }
    // Responder's rebid after `1o (X) 2y - 3y -` (default on): `=0` withholds it.
    if std::env::var("PROBE_WEAK_NEW_SUIT_REBID").is_ok_and(|v| v == "0") {
        agreements.competition.weak_new_suit_rebid = false;
    }
    // Opener's strong-hand rebids over the weak `2y` (default on): `=0` withholds them.
    if std::env::var("PROBE_WEAK_NEW_SUIT_EXTRAS").is_ok_and(|v| v == "0") {
        agreements.competition.weak_new_suit_extras = false;
    }
    // Minimum length of the weak `2y` over their double (default 6).
    if let Some(n) = std::env::var("PROBE_WEAK_NEW_SUIT_LENGTH")
        .ok()
        .and_then(|v| v.parse().ok())
    {
        agreements.competition.weak_new_suit_length = n;
    }
    // Open `1M` on every 11-HCP five-card major (default off): `=1` arms it.
    if std::env::var("PROBE_ELEVEN_COUNT_MAJORS").is_ok_and(|v| v == "1") {
        agreements.opening.eleven_count_majors = true;
    }
    // Responder's `3♥` invite after `1♠ - 1NT` (shipped default-on
    // 2026-10-05): `=0` withholds it.
    if std::env::var("PROBE_FORCING_NOTRUMP_SUIT_INVITE").is_ok_and(|v| v == "0") {
        agreements.rebid.forcing_notrump_suit_invite = false;
    }
    // Responder's doubleton `3M` raise over `1M - 1NT - 2M` (shipped
    // default-on 2026-10-06): `=0` withholds it.
    if std::env::var("PROBE_FORCING_NOTRUMP_DOUBLETON_RAISE").is_ok_and(|v| v == "0") {
        agreements.rebid.forcing_notrump_doubleton_raise = false;
    }
    // Responder's `3♥` raise over `1♠ - 1NT - 2♥` (shipped default-on
    // 2026-10-06): `=0` withholds it.
    if std::env::var("PROBE_FORCING_NOTRUMP_HEART_RAISE").is_ok_and(|v| v == "0") {
        agreements.rebid.forcing_notrump_heart_raise = false;
    }
    // `2♥` over `1♠` whenever hearts are the longest new suit (default off): `=1` arms it.
    if std::env::var("PROBE_TWO_OVER_ONE_HEARTS_FIRST").is_ok_and(|v| v == "1") {
        agreements.response.two_over_one_hearts_first = true;
    }
    if std::env::var("PROBE_SINGLE_RAISE_GAP").is_ok_and(|v| v == "1") {
        agreements.response.single_raise_gap = true;
    }
    // The strong `1♥ - 2♠` (default 15): `=off` is the weak jump shift.
    match std::env::var("PROBE_HEART_SPADE_STRONG_JUMP_SHIFT").as_deref() {
        Ok("0") | Ok("off") => agreements.response.heart_spade_strong_jump_shift = None,
        Ok(n) => {
            agreements.response.heart_spade_strong_jump_shift =
                Some(n.parse().expect("an HCP floor"));
        }
        Err(_) => {}
    }
    // Over `1♥` a game force with four spades bids its longer minor first
    // (shipped default-on 2026-10-05): `=0` withholds it.
    if std::env::var("PROBE_TWO_OVER_ONE_MINOR_BEFORE_SPADES").is_ok_and(|v| v == "0") {
        agreements.response.two_over_one_minor_before_spades = false;
    }
    // After a 2/1, a six-card major with extras shows a four-card side suit
    // before jumping to `3M` (shipped default-on 2026-10-05): `=0` withholds it.
    if std::env::var("PROBE_TWO_OVER_ONE_SIDE_SUIT_FIRST").is_ok_and(|v| v == "0") {
        agreements.rebid.two_over_one_side_suit_first = false;
    }
    // After a 2/1, opener's reverse needs extras (shipped default-on
    // 2026-10-05): `=0` withholds it.
    if std::env::var("PROBE_TWO_OVER_ONE_REVERSE_EXTRAS").is_ok_and(|v| v == "0") {
        agreements.rebid.two_over_one_reverse_extras = false;
    }
    // Opener's light accept over `1♥ - 1♠ - 2♥ - 3♥` (shipped default-on
    // 2026-10-07): `=0` withholds it.
    if std::env::var("PROBE_HEART_REBID_INVITE_ACCEPT").is_ok_and(|v| v == "0") {
        agreements.rebid.heart_rebid_invite_accept = false;
    }
    // Responder's heart keycard ask over `1♥ - 1♠ - 2♥` / `3♥` (shipped
    // default-on 2026-10-07): `=0` withholds it.
    if std::env::var("PROBE_HEART_REBID_KEYCARD").is_ok_and(|v| v == "0") {
        agreements.rebid.heart_rebid_keycard = false;
    }
    // Responder's `3♣` fourth-suit game force over `1♥ - 1♠ - 2♦`: `=0`
    // withholds it.
    if std::env::var("PROBE_DIAMOND_REBID_FOURTH_SUIT").is_ok_and(|v| v == "0") {
        agreements.rebid.diamond_rebid_fourth_suit = false;
    }
    // Opener's `3♣` / `3♦` jump shift over `1♥ - 1♠` (shipped default-on
    // 2026-10-08): `=0` withholds it.
    if std::env::var("PROBE_HEART_SPADE_JUMP_SHIFT").is_ok_and(|v| v == "0") {
        agreements.rebid.heart_spade_jump_shift = false;
    }
    // A minimum 5m-4♥ rebids `1NT` over `1m - 1♠` (shipped default-on
    // 2026-10-05): `=0` withholds it.
    if std::env::var("PROBE_UNBALANCED_1NT_REBID").is_ok_and(|v| v == "0") {
        agreements.rebid.unbalanced_1nt_rebid = false;
    }
    // Open `1M` on a non-wasted 10-HCP 5-4-3-1 (default off): `=1` arms it.
    if std::env::var("PROBE_TEN_COUNT_MAJORS").is_ok_and(|v| v == "1") {
        agreements.opening.ten_count_majors = true;
    }
    if std::env::var("PROBE_LONGER_SUIT_FIRST").is_ok_and(|v| v == "1") {
        agreements.opening.longer_suit_first = true;
    }
    if std::env::var("PROBE_LONGER_HEARTS_FIRST").is_ok_and(|v| v == "0") {
        agreements.opening.longer_hearts_first = false;
    }
    if let Some(floor) = std::env::var("PROBE_STRONG_TWO_SIX_MAJOR")
        .ok()
        .and_then(|v| v.parse().ok())
    {
        agreements.opening.strong_two_six_major = Some(floor);
    }
    // Opener passes `1M (X) 1NT -` with a balanced non-maximum (shipped
    // default-on 2026-10-04): `=0` withholds it.
    if std::env::var("PROBE_DOUBLED_NOTRUMP_PASS").is_ok_and(|v| v == "0") {
        agreements.competition.doubled_notrump_pass = false;
    }
    // Longest suit the natural `1o (X) 1NT` may hold (default 4).
    if let Some(n) = std::env::var("PROBE_DOUBLED_NOTRUMP_MAX_LENGTH")
        .ok()
        .and_then(|v| v.parse().ok())
    {
        agreements.competition.doubled_notrump_max_length = n;
    }
    // Opener's answer to the both-majors `1♣ (1♦) X -` (shipped default-on
    // 2026-10-03): `=0` withholds it.
    if std::env::var("PROBE_MODERN_BOTH_MAJORS").is_ok_and(|v| v == "0") {
        agreements.competition.modern_double_both_majors = false;
    }
    // Responder's P/X information split over their Multi
    // (`competition.multi_px_split`, default off): `PROBE_MULTI_PX_SPLIT=1`
    // arms it.  Implies the natural other major at weight 148 and swaps the
    // delayed `2NT` answer to an acceptance.  Needs the two above it to do
    // anything.
    if std::env::var("PROBE_MULTI_PX_SPLIT").is_ok_and(|v| v == "1") {
        agreements.competition.multi_px_split = true;
    }
    // Opener's notrump out over the doubler's natural other major
    // (`competition.multi_doubler_notrump`, **default on** since 2026-08-27):
    // `PROBE_MULTI_DOUBLER_NOTRUMP=0` disarms it, which is the interesting
    // direction now — that is the answer table whose pass-outs the
    // 2026-08-26 `multi_doubler_major` A/B measured.
    match std::env::var("PROBE_MULTI_DOUBLER_NOTRUMP").as_deref() {
        Ok("0") => agreements.competition.multi_doubler_notrump = false,
        Ok(_) => agreements.competition.multi_doubler_notrump = true,
        Err(_) => {}
    }
    // That notrump out extended down to the 15-count as `2NT` on the `2♠` leg
    // (`competition.multi_doubler_minimum_notrump`, **default on** since
    // 2026-08-27): `PROBE_MULTI_DOUBLER_MINIMUM_NOTRUMP=0` disarms it back to
    // the `hcp(16..)` floor, which is the interesting direction now.
    match std::env::var("PROBE_MULTI_DOUBLER_MINIMUM_NOTRUMP").as_deref() {
        Ok("0") => agreements.competition.multi_doubler_minimum_notrump = false,
        Ok(_) => agreements.competition.multi_doubler_minimum_notrump = true,
        Err(_) => {}
    }
    // Their `(2♣)` is Landy — a *disclosure*, undeclared by default, and until
    // 2026-08-25 this probe had no channel for one, so every N1j forensic
    // silently read the natural `(2♣)` leg: the whole Landy table sat inert and
    // the seat printed `fallback: Some(0)`.  Same class of hole as
    // `PROBE_THEIR_2D_MULTI` above.
    match std::env::var("PROBE_THEIR_2C_LANDY").as_deref() {
        Ok("0") => agreements.decision.their.two_clubs_landy = false,
        Ok(_) => agreements.decision.their.two_clubs_landy = true,
        Err(_) => {}
    }
    // §N1-lia package B — Lia's ladder over their Landy
    // (`competition.defense_2c_landy_lia`, default off, measured a loss twice).
    // Needs `PROBE_THEIR_2C_LANDY` to reach anything: without the disclosure
    // the lane resolves through the systems-on rebase and this knob is inert.
    match std::env::var("PROBE_NS_LANDY_LIA").as_deref() {
        Ok("0") | Ok("off") => agreements.competition.defense_2c_landy_lia = false,
        Ok(_) => agreements.competition.defense_2c_landy_lia = true,
        Err(_) => {}
    }

    // The floor's phantom-suit rail (`InstinctProfile::new_suit_veto`, default
    // off, under measurement).  The first `PROBE_*` knob on the floor's own
    // classify-time profile rather than on the book: it masks a floored suit
    // bid on <=4 cards with <=5 announced combined, so it only ever shows up on
    // a seat the book left to the floor.
    // The Law-raise rail (`InstinctProfile::advance_law_raise`, default 0):
    // the value is the slack, or `off`.
    if let Ok(slack) = std::env::var("PROBE_LAW_RAISE") {
        agreements.decision.instinct.advance_law_raise = match slack.as_str() {
            "off" => None,
            slack => Some(
                slack
                    .parse()
                    .expect("PROBE_LAW_RAISE is off or a slack in levels"),
            ),
        };
    }
    // The balanced 18–19 `2NT` ahead of `1M` after `1♣ - 1♦`
    // (`rebid.one_club_one_diamond_two_notrump_first`, default on).
    if let Ok("0" | "off") = std::env::var("PROBE_ONE_CLUB_ONE_DIAMOND_2NT_FIRST").as_deref() {
        agreements.rebid.one_club_one_diamond_two_notrump_first = false;
    }
    if let Ok("0" | "off") = std::env::var("PROBE_QUANTITATIVE_THIRTY_TWO").as_deref() {
        agreements.notrump.quantitative_thirty_two = false;
    }
    if let Ok("0" | "off") = std::env::var("PROBE_TWO_NOTRUMP_SUPER_ACCEPT").as_deref() {
        agreements.notrump.two_notrump_super_accept = false;
    }
    match std::env::var("PROBE_NEW_SUIT_VETO").as_deref() {
        Ok("0") | Ok("off") => agreements.decision.instinct.new_suit_veto = false,
        Ok(_) => agreements.decision.instinct.new_suit_veto = true,
        Err(_) => {}
    }
    // Opener's answer to the N1j Landy `4m` slam try
    // (`competition.landy_minor_slam_answer`, default on).  Needs
    // `PROBE_THEIR_2C_LANDY` to reach anything.
    match std::env::var("PROBE_LANDY_SLAM_ANSWER").as_deref() {
        Ok("0") | Ok("off") => agreements.competition.landy_minor_slam_answer = false,
        Ok(_) => agreements.competition.landy_minor_slam_answer = true,
        Err(_) => {}
    }
    // The Landy doubler's own rebid once their advance names the major
    // (`competition.landy_doubler_rebids`, default off — A/B owed).  Needs
    // `PROBE_THEIR_2C_LANDY` to reach anything.
    match std::env::var("PROBE_LANDY_DOUBLER_REBIDS").as_deref() {
        Ok("0") | Ok("off") => agreements.competition.landy_doubler_rebids = false,
        Ok(_) => agreements.competition.landy_doubler_rebids = true,
        Err(_) => {}
    }
    // The §N1l flip's two smaller arms (`competition.landy_doubler_px`,
    // `landy_doubler_white`, both default off).  `REBIDS` shadows either.
    match std::env::var("PROBE_LANDY_DOUBLER_PX").as_deref() {
        Ok("0") | Ok("off") => agreements.competition.landy_doubler_px = false,
        Ok(_) => agreements.competition.landy_doubler_px = true,
        Err(_) => {}
    }
    match std::env::var("PROBE_LANDY_DOUBLER_WHITE").as_deref() {
        Ok("0") | Ok("off") => agreements.competition.landy_doubler_white = false,
        Ok(_) => agreements.competition.landy_doubler_white = true,
        Err(_) => {}
    }
    // §N1m — **opener's** own seat one call earlier (`competition.landy_opener_px`
    // and its `rungs` companion, both default off).  Needs `PROBE_THEIR_2C_LANDY`.
    match std::env::var("PROBE_LANDY_OPENER_PX").as_deref() {
        Ok("0") | Ok("off") => agreements.competition.landy_opener_px = false,
        Ok(_) => agreements.competition.landy_opener_px = true,
        Err(_) => {}
    }
    match std::env::var("PROBE_LANDY_OPENER_RUNGS").as_deref() {
        Ok("0") | Ok("off") => agreements.competition.landy_opener_rungs = false,
        Ok(_) => agreements.competition.landy_opener_rungs = true,
        Err(_) => {}
    }
    // N3's leave-in colour gate (`competition.nt_high_overcall_x_leave_in_unless_unfavourable`,
    // default on).
    match std::env::var("PROBE_LEAVE_IN_COLOUR").as_deref() {
        Ok("0") | Ok("off") => {
            agreements
                .competition
                .nt_high_overcall_x_leave_in_unless_unfavourable = false;
        }
        Ok(_) => {
            agreements
                .competition
                .nt_high_overcall_x_leave_in_unless_unfavourable = true;
        }
        Err(_) => {}
    }
    // §N1p — `3NT` denies a four-card major (default off), and the `4M` jam
    // above it (`landy_major_jam`, default **on**, independent of it).  Needs
    // `PROBE_THEIR_2C_LANDY`.
    match std::env::var("PROBE_LANDY_NT_NO_MAJOR").as_deref() {
        Ok("0") | Ok("off") => agreements.competition.landy_notrump_no_major = false,
        Ok(_) => agreements.competition.landy_notrump_no_major = true,
        Err(_) => {}
    }
    // §N1r row 9 — the doubler's favourable rebids over their runout (default on).
    match std::env::var("PROBE_LANDY_DOUBLER_GAME").as_deref() {
        Ok("0") | Ok("off") => agreements.competition.landy_doubler_game = false,
        Ok(_) => agreements.competition.landy_doubler_game = true,
        Err(_) => {}
    }
    match std::env::var("PROBE_LANDY_MAJOR_JAM").as_deref() {
        Ok("0") | Ok("off") => agreements.competition.landy_major_jam = false,
        Ok(_) => agreements.competition.landy_major_jam = true,
        Err(_) => {}
    }
    // The `4m` slam try above a completed *Puppet* minor transfer
    // (`notrump.minor_transfer_slam_try`, default 13): a points floor arms it.
    match std::env::var("PROBE_NT_MINOR_SLAM").as_deref() {
        Ok("0") | Ok("off") => agreements.notrump.minor_transfer_slam_try = None,
        Ok(n) => {
            agreements.notrump.minor_transfer_slam_try = Some(n.parse().expect("a points floor"));
        }
        Err(_) => {}
    }
    // The anchor's instinct arm (`bba-gen --our-floor american-instinct`) is what
    // `boards.jsonl`'s `floor#N` provenance names, so replaying one of its rows
    // needs the same floor: under the shipped net floor a `floor#N` row prints
    // `(floor / no rule)` and the forensic stalls (scripts/anchor-diff.py).
    // The seam split and the doubler's rebids are one default-off knob
    // (docs/takeout-double-layers.md, Package B+C).
    if std::env::var("PROBE_SEAM_SPLIT").as_deref() == Ok("1") {
        agreements.defense.defensive_seam_split = true;
    }
    // The Sohl advance through their double of the relay or the puppet.
    if std::env::var("PROBE_SOHL_DOUBLED").as_deref() == Ok("1") {
        agreements.defense.advance_sohl_doubled = true;
    }
    // `PROBE_DECLARED_NATURAL_WALK=0` decodes a declared opponent's every
    // call in their book (`reading.declared_natural_walk`, default on since
    // 2026-10-27: their unalerted calls keep the natural walk); `=1` forces on.
    match std::env::var("PROBE_DECLARED_NATURAL_WALK").as_deref() {
        Ok("0") => agreements.decision.reading.declared_natural_walk = false,
        Ok("1") => agreements.decision.reading.declared_natural_walk = true,
        _ => {}
    }
    let system = if std::env::var("PROBE_FLOOR").as_deref() == Ok("instinct") {
        american_instinct(&agreements)
    } else {
        american(&agreements)
    };
    let partnership = system.bind();
    // `PROBE_DECLARE_OPPONENTS=same` declares our own book as the opponents'
    // (the inertness gate of `docs/declarative-rows.md` §2b: nothing may move);
    // `=european` mirrors the harnesses' `common::european_minors_opponents`,
    // what `bba-gen` and `ben-gen` declare by default since 2026-10-20.
    let partnership = match std::env::var("PROBE_DECLARE_OPPONENTS").as_deref() {
        Ok("same") => partnership.with_opponents(&american(&agreements).bind()),
        Ok("european") => {
            let mut theirs = agreements;
            theirs.decision.reading.notrump_minors = pons::bidding::american::EUROPEAN;
            theirs.defense = Agreements::default().defense;
            theirs.decision.reading = theirs.decision.reading.with_house_defense();
            partnership.with_opponents(&american(&theirs).bind())
        }
        _ => partnership,
    };
    let inf = partnership.infer(vul, &auction);
    let p = inf.partner();
    println!(
        "partner read: hcp {:?} points {:?} lengths ♣{:?} ♦{:?} ♥{:?} ♠{:?}",
        p.strength.hcp, p.strength.points, p.lengths[0], p.lengths[1], p.lengths[2], p.lengths[3]
    );
    let r = inf.rho();
    println!(
        "rho read:     hcp {:?} lengths ♣{:?} ♦{:?} ♥{:?} ♠{:?}",
        r.strength.hcp, r.lengths[0], r.lengths[1], r.lengths[2], r.lengths[3]
    );
    let (logits, prov) = partnership
        .classify_with_provenance(hand, vul, &auction)
        .expect("classifies");
    println!("provenance: {prov:?}");
    let mut top: Vec<(Call, f32)> = (&logits.0)
        .into_iter()
        .filter(|(_, v)| v.is_finite())
        .map(|(c, v)| (c, *v))
        .collect();
    top.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (c, v) in top.iter().take(6) {
        let rule = partnership
            .explain_call(hand, vul, &auction, *c)
            .and_then(|(_, r)| r)
            .map_or(String::from("(floor / no rule)"), |r| {
                format!("rule #{} {:?}: {}", r.index, r.label, r.description)
            });
        println!("  {c:>4} {v:8.3}  {rule}");
    }
}
