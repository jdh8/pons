//! The **BEN gap campaign**'s generation half — bids a duplicate A/B match of
//! our [`american`][pons::american] floor against
//! **BEN** (lorserker/ben, pinned v0.8.8.4)
//! over its REST `/bid` endpoint, writing the same `Dump` every downstream
//! consumer of `bba-gen` already reads (`bba-score`, `ab-dump-diff`,
//! `ab-dump-sd`, `bba-decompose`).  See `docs/ben-gen-design.md` for the
//! protocol facts and `docs/ben-gap-campaign.md` for the campaign.
//!
//! Start servers first (`scripts/ben-servers.sh start N`); one ben-gen process
//! per server instance, mirroring `bba-gen-parallel.sh`'s process sharding:
//!
//! ```text
//! cargo run --release --features serde --example ben-gen -- \
//!   --count 100 --port 8085 --tier f -o boards.json
//! ```
//!
//! `--calibrate-epbot` seats the vendored EPBot (via `common::oracle`) at
//! *our* chairs instead of pons — zero pons code in the loop — to reproduce
//! BBA's published EPBot-vs-BEN Table 1 row as the harness validation.
//!
//! Error policy: any transport error, non-200, or response without a `bid`
//! key retries 3× with backoff and then **aborts the shard loudly** — never a
//! silent Pass, which would bias the measurement.  `"Bidding is over"` or an
//! `{"error"}` reply means our auction desynced from BEN's view: abort at
//! once, no retry.

use clap::Parser;
use contract_bridge::auction::{Call, RelativeVulnerability};
use contract_bridge::deck::full_deal;
use contract_bridge::eval::hcp;
use contract_bridge::{AbsoluteVulnerability, Bid, FullDeal, Hand, Level, Seat, Strain, Suit};
use pons::bidding::Bidder;
use pons::bidding::array::Logits;
use rand::SeedableRng;
use rand::rngs::StdRng;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

#[path = "../common/mod.rs"]
#[allow(dead_code)]
mod common;

#[cfg(test)]
mod tests;

use common::filters::Filter;
use common::oracle::{BbaOracle, DEFAULT_LIB, SYSTEM_2_OVER_1, bid_out, one_hot};
use common::{
    Board, Dump, NtDefenseArg, XxMajorFirstArg, european_minors_opponents, opening_1nt, seat_floor,
};

/// The pinned BEN release the servers must be running (recorded in labels;
/// re-pinning is a campaign decision — see docs/ben-gap-campaign.md).
const BEN_TAG: &str = "v0.8.8.4";

/// Bid our American floor against BEN's 21GF card over REST and write the boards
/// (the generation half of the A/B duplicate match; `bba-score` scores them)
#[derive(Parser)]
struct Args {
    /// Number of boards in the match (dealer rotates per board)
    #[arg(short, long, default_value = "100")]
    count: usize,

    /// Write the bid boards as JSON here; default is stdout
    #[arg(short, long)]
    output: Option<String>,

    /// Print the files whose bytes decide a run, one `role path` per line,
    /// and exit without contacting BEN: `exe` (this binary's image), `lib`
    /// (the EPBot library `--calibrate-epbot` loads) and one `weights` per
    /// `PONS_FLOOR_WEIGHTS` blob.  `scripts/ab-lib.sh` fingerprints each arm
    /// by them plus the BEN fleet's manifest, which `scripts/ben-servers.sh`
    /// writes at start (this binary cannot see the servers' runtime).
    #[arg(long)]
    provenance: bool,

    /// Check that FILE is a complete shard and exit without contacting BEN: it
    /// must parse, hold exactly `--count` boards and, if `--seed` is given,
    /// have been dealt from that seed.  Exits non-zero otherwise.  The shard
    /// check `scripts/ben-gen-parallel.sh --verify` runs on every shard.
    #[arg(long, value_name = "FILE")]
    verify: Option<String>,

    /// Vulnerability the boards are bid at: none, ns, ew, both
    #[arg(short, long, default_value = "none")]
    vulnerability: AbsoluteVulnerability,

    /// Deal-stream seed; unset = random (print it via gen_args for replays)
    #[arg(long)]
    seed: Option<u64>,

    /// Skip deals in the seeded match stream, preserving dealer rotation.
    /// Together with --count, splits an existing shard into smaller chunks.
    #[arg(
        long,
        default_value_t = 0,
        requires = "seed",
        conflicts_with = "self_play"
    )]
    start_board: usize,

    /// Port of the BEN server instance this shard talks to
    #[arg(short, long, default_value_t = 8085)]
    port: u16,

    /// Which server tier the port is running: `f` (fast, pure policy) or `s`
    /// (strong, stock search).  Label-only — the tier really lives in the
    /// server's config, so this MUST match what `ben-servers.sh` started.
    #[arg(short, long, default_value = "f")]
    tier: String,

    /// Our system: `american` serves its shipped neural floor, `american-file`
    /// the same book with the net a logit mean over the `PONS_FLOOR_WEIGHTS`
    /// blobs (the BEN guard of `scripts/ab-floor-file.sh`), `american-instinct`
    /// the same book over the deterministic ladder (the ML flip's target,
    /// `scripts/ab-ben-flip-gate.sh`)
    #[arg(
        long,
        default_value = "american",
        value_parser = ["american", "american-file", "american-instinct"],
        conflicts_with_all = ["calibrate_epbot", "self_play"]
    )]
    our_floor: String,

    /// Seat the vendored EPBot at our chairs instead of pons (harness
    /// validation vs BBA's published EPBot-vs-BEN table; no pons in the loop)
    #[arg(long, default_value_t = false)]
    calibrate_epbot: bool,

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
    /// BEN — instead of falling to the natural walk.
    #[arg(long, default_value_t = false)]
    no_ns_table_alert_reading: bool,

    /// Disable the pass reading (shipped default-on 2026-07-18, bid-inert):
    /// each pass at an authored node reads as its table's own Pass gate — the
    /// negative inference of declining every other call (no-open ≤ 11 points,
    /// silent responder ≤ 5 HCP, direct seat ≤ 17 HCP).  Opponents' passes
    /// also need table-wide alert reading on.
    #[arg(long, default_value_t = false)]
    no_ns_pass_reading: bool,

    /// Disable the shipped direct weak jump overcall: with an exactly six-card
    /// major, 8+ points, and at most 11 HCP, the default bids 2M instead of the
    /// simple 1M overcall.
    #[arg(long, default_value_t = false)]
    no_ns_direct_weak_jump_overcall: bool,

    /// Disable the shipped exact-six weak `(1♣) 2♦` overcall.
    #[arg(long, default_value_t = false)]
    no_ns_direct_minor_weak_jump_overcall: bool,

    /// Turn OFF the competitive accountant's Pass demotion alone
    /// (`InstinctProfile::competitive_pass_demotion`, crate default on) — the
    /// `off` arm of `scripts/ab-ben-competitive-demotion.sh`; see `bba-gen`.
    #[arg(long, default_value_t = false)]
    no_ns_competitive_pass_demotion: bool,

    /// Let the accountant push its double over any bid of theirs, cues
    /// included (`InstinctProfile::competitive_push_natural_only` off, crate
    /// default on) — the `control` arm; see `bba-gen`.
    #[arg(long, default_value_t = false)]
    no_ns_competitive_push_natural_only: bool,

    /// Bar our takeout double on a hand with an unbid **six-card minor**
    /// (opt-in; see `DefenseKnobs::suppress_long_minor_takeout`).
    #[arg(long, default_value_t = false)]
    ns_suppress_long_minor_takeout: bool,

    /// Split the overcall/double seam by level and author the doubler's rebids
    /// (opt-in; see `DefenseKnobs::defensive_seam_split`).
    #[arg(long, default_value_t = false)]
    ns_defensive_seam_split: bool,

    /// Bar an unbid five-card major from the natural 1NT overcall (opt-in; see
    /// `DefenseKnobs::nt_overcall_no_major`).
    #[arg(long, default_value_t = false)]
    ns_nt_overcall_no_major: bool,

    /// Confine that denial to 15–17 HCP (opt-in; see
    /// `DefenseKnobs::nt_overcall_major_band`).
    #[arg(long, default_value_t = false)]
    ns_nt_overcall_major_band: bool,

    /// Demand 15+ for the 2-level minor overcall only when vulnerable
    /// (opt-in; see `DefenseKnobs::two_level_minor_overcall_vul_tight`).
    #[arg(long, default_value_t = false)]
    ns_two_level_minor_overcall_vul_tight: bool,

    /// Raw-HCP floor of the natural overcall of their 1NT; unset keeps the
    /// shipped default (see `DefenseKnobs::natural_overcall_hcp_floor`).
    #[arg(long)]
    ns_nt_overcall_hcp_floor: Option<u8>,

    /// Turn OFF the veto of our silent side's double once their `1NT` auction
    /// reaches an invitation (default on; see
    /// `InstinctProfile::their_nt_invite_double_veto`).
    #[arg(long, default_value_t = false)]
    no_ns_nt_invite_double_veto: bool,

    /// Keep the declared opponents' unalerted calls on the natural walk and
    /// decode only their alerted calls in their book
    /// (`reading.declared_natural_walk`; `bba-gen --ns-declared-natural-walk`).
    /// **Engine default ON since 2026-10-27.**  The declared-all arm, where
    /// every call of a declared opponent decodes in their book as `ben-gen`
    /// read BEN from 2026-08-13 to 2026-10-27, is
    /// `--ns-declared-natural-walk false`.  Unset = the engine default.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    ns_declared_natural_walk: Option<bool>,

    /// Turn OFF the veto of our silent side's suit bids of five cards or fewer
    /// over the same invitation (default on; see
    /// `InstinctProfile::their_nt_invite_bid_veto`).
    #[arg(long, default_value_t = false)]
    no_ns_nt_invite_bid_veto: bool,

    /// The Law-raise rail's slack, as `bba-gen --ns-law-raise`: `off` disarms
    /// it, a number is the levels the raise stays inside the Law of Total
    /// Tricks (`InstinctProfile::advance_law_raise`, crate default 0).  The
    /// arms of `scripts/ab-ben-law-raise.sh`.
    #[arg(long, default_value = "0", value_name = "off|LEVELS")]
    ns_law_raise: String,

    /// Hand `(1NT) X (XX)` and `(1NT) X (XX) - -` to the ladder's runouts
    /// instead of the net (opt-in; see `InstinctProfile::xx_runout_rails`).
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

    /// Turn OFF the DONT-style runout after their redouble of our penalty `X`
    /// of their 1NT (shipped-on book package; see
    /// `DefenseKnobs::xx_dont_runout`).  While on it shadows
    /// `--ns-xx-runout-rails` at every node it keys.
    #[arg(long, default_value_t = false)]
    no_ns_xx_dont_runout: bool,

    /// Turn OFF the natural runout after BEN doubles our 1NT overcall
    /// (`defense.nt_overcall_doubled_runout`, shipped on 2026-11-05).
    #[arg(long, default_value_t = false)]
    no_ns_nt_doubled_runout: bool,

    /// Which weak two-suiters run to a five-card major first in the
    /// `(1NT) X (XX)` runout (`defense.xx_dont_major_first`, crate default
    /// `longer`; see `bba-gen --ns-xx-dont-major-first`).
    #[arg(long, value_enum, default_value = "longer")]
    ns_xx_dont_major_first: XxMajorFirstArg,

    /// Which mutually-exclusive defense our side plays over BEN's 1NT (default
    /// `natural`, the crate default).
    ///
    /// `natural` = penalty X + the four natural two-level overcalls; `direct-dont`
    /// = one-suiter X, 2♣/2♦/2♥ two-suiters, 2♠ natural, 2NT both minors;
    /// `meckwell` = two-way X, 2♣/2♦ minor+major, natural majors; `woolsey` =
    /// Multi-Landy; `direct-landy` = both-majors takeout X; `always-pass` = we
    /// never compete (the truest do-nothing baseline); `off` = author nothing
    /// and let the bare instinct floor have the seat.  Each family plays
    /// `bba-gen`'s card (`common::set_notrump_defense`: DONT and Meckwell's
    /// unusual `2NT` on 8–14); the other payload knobs (`bba-gen
    /// --ns-woolsey-range` and friends) are not exposed here, so they keep the
    /// crate default.
    ///
    /// One flag because the systems are one choice: the engine holds them in a
    /// single `Cell<NotrumpDefense>` (see `bba-gen --ns-notrump-defense`).
    #[arg(long, value_enum, default_value = "natural")]
    ns_notrump_defense: NtDefenseArg,

    /// DONT one-suiter minimum length for the `X`/`2♠` (default 5; the
    /// 1NT-defense tournament's DONT(6+) row sets 6).  Only with
    /// `--ns-notrump-defense direct-dont`; see `bba-gen --ns-dont-one-suiter-min`.
    #[arg(long, default_value_t = 5)]
    ns_dont_one_suiter_min: u8,

    /// Withhold the doubled-Muiderberg sit: over our doubled Woolsey
    /// Muiderberg `(1NT) 2M (X)`, escape to the `2NT` minor-ask on any
    /// doubleton and leave their run-out to the floor (default on inside
    /// Woolsey, shipped 2026-10-20; see `defense.woolsey_muiderberg_sit`).
    /// Only with `--ns-notrump-defense woolsey`.
    #[arg(long, default_value_t = false)]
    no_ns_woolsey_muiderberg_sit: bool,

    /// Known combined trumps for bidding our suit at the three level over
    /// their live suit bid (`InstinctProfile::three_level_fit`, crate default
    /// off): a flip-ledger knob, for `scripts/ab-ben-flip-gate.sh`.
    #[arg(long, value_name = "TRUMPS")]
    ns_three_level_fit: Option<u8>,

    /// `--ns-three-level-fit` while we are not vulnerable
    /// (`InstinctProfile::three_level_fit_not_vulnerable`, crate default
    /// off): the other flip-ledger knob.
    #[arg(long, value_name = "TRUMPS")]
    ns_three_level_fit_not_vulnerable: Option<u8>,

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

    /// Cleanly isolate our DEFENSE to BEN's 1NT.  Keep only boards where BEN (E/W)
    /// opens 1NT and our pair (N/S) defends, and bid table B as an ALL-BEN
    /// reference — same BEN opener and responses, only the defender differs (ours
    /// vs BEN).  The swing is then pure defense quality.  `--count` means kept
    /// (we-defend) boards and the dealer rotates per kept board, as in `bba-gen
    /// --isolate-defense`; combine with `--filter-1nt` to scan the deals first.
    #[arg(long, default_value_t = false, conflicts_with_all = ["start_board", "self_play"])]
    isolate_defense: bool,

    /// Only keep deals with a 1NT-opener candidate somewhere, scanned by the
    /// same predicate as `bba-gen --filter-1nt` (`common::filters`); `--count`
    /// then means *kept* boards and the dealer rotates per kept board, so a
    /// seed deals `bba-gen`'s accepted set.  No bidding gates the scan.
    #[arg(long, default_value_t = false, conflicts_with_all = ["start_board", "self_play"])]
    filter_1nt: bool,

    /// Draw `--filter-1nt`'s candidate wide, as `bba-gen --wide-1nt` does.
    #[arg(long, default_value_t = false, requires = "filter_1nt")]
    wide_1nt: bool,

    /// Provenance recorded in gen_args: the runners pass the BEN fleet
    /// manifest's sha256 (`ben-servers-sha256=…`).  Shards of one dir must
    /// agree on it, less any `assembled-from=…` token (`common::shard_config`)
    #[arg(long)]
    note: Option<String>,

    /// Distillation mode: instead of the A/B match, seat BEN at all four
    /// chairs and write a `probe-brl-book` self-play corpus (JSONL) here.
    /// `--count` deals, each bid under all four vulnerabilities, dealer fixed
    /// North.  Tier F is a deterministic argmax, so the corpus `top3`/`ent`
    /// are synthetic (one fully-confident candidate, zero entropy) — the
    /// confident-row and entropy columns of the probe are not meaningful.
    #[arg(long)]
    self_play: Option<String>,

    /// Self-play corpus: base value for the `deal` field (shard offset).  Each
    /// fleet shard passes a distinct `--first-deal i*count` so `deal` ids stay
    /// globally unique — the probe pairs vul-flips and splits train/test by it.
    #[arg(long, default_value_t = 0)]
    first_deal: usize,

    /// Self-play corpus: keep only two-way *contested* deals (see [`contested`]).
    /// Random deals are mostly lopsided — one side passes throughout — so plain
    /// self-play under-samples BEN's overcall/advance/competitive-rebid nodes.
    /// `--count` then counts *accepted* deals; the accept rate is logged.
    #[arg(long, default_value_t = false)]
    contested: bool,
}

// ---------------------------------------------------------------------------
// Wire encoding (kept together so a BEN dialect change is a local edit;
// tokens confirmed live at v0.8.8.4 — docs/ben-gen-design.md "Wire protocol")
// ---------------------------------------------------------------------------

/// BEN suit letters in [`Strain`] discriminant order (♣ ♦ ♥ ♠ NT)
const STRAIN_CHARS: [char; 5] = ['C', 'D', 'H', 'S', 'N'];

/// A call as a BEN `ctx` request token (`P`, `X`, `XX`, `1C`…`7N`)
fn call_token(call: Call) -> String {
    match call {
        Call::Pass => "P".into(),
        Call::Double => "X".into(),
        Call::Redouble => "XX".into(),
        Call::Bid(bid) => format!("{}{}", bid.level.get(), STRAIN_CHARS[bid.strain as usize]),
    }
}

/// A call as a `probe-brl-book` corpus token (`P`, `X`, `XX`, `1C`…`1NT`…`7NT`).
/// Same as [`call_token`] but notrump is `NT`, matching the probe's `TOKENS`.
fn corpus_token(call: Call) -> String {
    match call {
        Call::Pass => "P".into(),
        Call::Double => "X".into(),
        Call::Redouble => "XX".into(),
        Call::Bid(bid) => {
            let strain = ["C", "D", "H", "S", "NT"][bid.strain as usize];
            format!("{}{strain}", bid.level.get())
        }
    }
}

/// A BEN response `bid` token (`PASS`, `X`, `XX`, `1C`…`7N`) as a [`Call`]
fn parse_token(token: &str) -> Option<Call> {
    match token {
        "PASS" => Some(Call::Pass),
        "X" => Some(Call::Double),
        "XX" => Some(Call::Redouble),
        _ => {
            let mut chars = token.chars();
            let level = chars.next()?.to_digit(10).filter(|l| (1..=7).contains(l))?;
            let strain = match chars.next()? {
                'C' => Strain::Clubs,
                'D' => Strain::Diamonds,
                'H' => Strain::Hearts,
                'S' => Strain::Spades,
                'N' => Strain::Notrump,
                _ => return None,
            };
            #[allow(clippy::cast_possible_truncation)]
            Some(Call::Bid(Bid {
                level: Level::new(level as u8),
                strain,
            }))
        }
    }
}

/// The hand in BEN's PBN order (`S.H.D.C`, ranks high-to-low, `T` for ten)
fn hand_pbn(hand: Hand) -> String {
    use core::fmt::Write;
    let mut pbn = String::with_capacity(20);
    for (index, suit) in [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs]
        .into_iter()
        .enumerate()
    {
        if index > 0 {
            pbn.push('.');
        }
        write!(pbn, "{}", hand[suit]).expect("writing to a String never fails");
    }
    pbn
}

/// BEN's absolute `vul` value, dealer canonicalized to North.
///
/// The actor after `len` calls from a North dealer sits N,E,S,W cyclically, so
/// the actor's side is N/S iff `actor` is even — the same mapping
/// `common::oracle` uses for EPBot.  Relative vulnerability is preserved.
fn ben_vulnerability(vul: RelativeVulnerability, actor: usize) -> &'static str {
    let we = vul.contains(RelativeVulnerability::WE);
    let they = vul.contains(RelativeVulnerability::THEY);
    let (ns, ew) = if actor.is_multiple_of(2) {
        (we, they)
    } else {
        (they, we)
    };
    match (ns, ew) {
        (false, false) => "",
        (true, false) => "NS",
        (false, true) => "EW",
        (true, true) => "Both",
    }
}

// ---------------------------------------------------------------------------
// The BEN oracle: the REST `/bid` endpoint driven as a pons `Bidder`
// ---------------------------------------------------------------------------

/// BEN behind pons's [`Bidder`] trait — one blocking HTTP GET per call.
///
/// Like [`BbaOracle`], the dealer is canonicalized (to North); each `/bid`
/// request is stateless and, with a fixed server version + config + startup
/// seed, a pure function of its query string, so same seed ⇒ identical dump.
struct BenOracle {
    port: u16,
}

impl BenOracle {
    /// One `/bid` request; `Ok` is the raw JSON body of a 200 response.
    ///
    /// HTTP/1.0 keeps the reply un-chunked and EOF-delimited — no response
    /// framing to parse beyond the status line and the blank line.
    fn get(&self, query: &str) -> anyhow::Result<String> {
        let mut stream = TcpStream::connect(("127.0.0.1", self.port))?;
        stream.set_read_timeout(Some(Duration::from_secs(600)))?;
        write!(stream, "GET {query} HTTP/1.0\r\nHost: localhost\r\n\r\n")?;
        let mut response = String::new();
        stream.read_to_string(&mut response)?;
        let (head, body) = response
            .split_once("\r\n\r\n")
            .ok_or_else(|| anyhow::anyhow!("malformed HTTP response: {response:?}"))?;
        let status = head.lines().next().unwrap_or_default();
        anyhow::ensure!(
            status.split_whitespace().nth(1) == Some("200"),
            "BEN returned {status:?}: {body}"
        );
        Ok(body.to_string())
    }

    /// The bid for this request, retrying transport errors 3× with backoff.
    ///
    /// Panics (aborting the shard loudly) when retries are exhausted or the
    /// server's reply says our auction desynced — a silent Pass fallback
    /// would bias the measurement, and a shard is cheaply re-run by seed.
    fn bid(&self, query: &str) -> Call {
        let mut last = None;
        for attempt in 0..3 {
            if attempt > 0 {
                std::thread::sleep(Duration::from_secs(1 << attempt));
            }
            match self.get(query) {
                Err(error) => last = Some(error),
                Ok(body) => {
                    let json: serde_json::Value = match serde_json::from_str(&body) {
                        Ok(json) => json,
                        Err(error) => {
                            last = Some(error.into());
                            continue;
                        }
                    };
                    let Some(token) = json["bid"].as_str() else {
                        // "Bidding is over" / {"error": ...}: our loop and
                        // BEN disagree about the auction — never retry.
                        panic!("ben-gen desynced from BEN on {query}: {body}");
                    };
                    let Some(call) = parse_token(token) else {
                        panic!("ben-gen cannot parse BEN's bid {token:?} on {query}");
                    };
                    return call;
                }
            }
        }
        panic!(
            "ben-gen: BEN on port {} unreachable for {query}: {}",
            self.port,
            last.expect("three failed attempts leave an error")
        );
    }
}

impl Bidder for BenOracle {
    fn classify(&self, hand: Hand, vul: RelativeVulnerability, auction: &[Call]) -> Option<Logits> {
        let actor = auction.len() % 4;
        let seat = ["N", "E", "S", "W"][actor];
        let ctx = auction
            .iter()
            .map(|&call| call_token(call))
            .collect::<Vec<_>>()
            .join("-");
        let query = format!(
            "/bid?hand={}&seat={seat}&dealer=N&vul={}&ctx={ctx}",
            hand_pbn(hand),
            ben_vulnerability(vul, actor),
        );
        Some(one_hot(self.bid(&query)))
    }
}

/// A deal where **both** partnerships can realistically compete: each side
/// holds an 8+ card fit (a suit worth bidding) and neither is crushed on
/// strength (both hold ≥ 14 of the 40 HCP).  Random deals are mostly lopsided —
/// one side owns the values and passes throughout — so unfiltered self-play
/// under-samples the deep contested auctions.  `--contested` keeps only these,
/// pushing BEN's overcall/advance/competitive-rebid nodes above the probe's fit
/// floor.  Biasing which deals reach a node does not bias the node's
/// *ruliness* (the per-(hcp, shape) call is a policy property); it only
/// populates the contested nodes — noted where the corpus is read.
fn contested(deal: &FullDeal) -> bool {
    const SUITS: [Suit; 4] = [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades];
    let best_fit = |a: Seat, b: Seat| {
        SUITS
            .into_iter()
            .map(|suit| deal[a][suit].len() + deal[b][suit].len())
            .max()
            .expect("four suits")
    };
    let ns_hcp: u32 = SUITS
        .into_iter()
        .map(|suit| hcp::<u32>(deal[Seat::North][suit]) + hcp::<u32>(deal[Seat::South][suit]))
        .sum();
    ns_hcp.min(40 - ns_hcp) >= 14
        && best_fit(Seat::North, Seat::South) >= 8
        && best_fit(Seat::East, Seat::West) >= 8
}

/// The match's seeded deals and their original rotating dealers.
fn match_deals(seed: u64) -> impl Iterator<Item = (FullDeal, Seat)> {
    let mut rng = StdRng::seed_from_u64(seed);
    std::iter::repeat_with(move || full_deal(&mut rng)).zip(Seat::ALL.into_iter().cycle())
}

/// The match's seeded deals that `--filter-1nt` keeps, each with the number
/// of deals scanned through it.  The dealer rotates per *kept* deal, as in
/// `bba-gen`, so one seed deals both generators the same boards.
fn filtered_deals(seed: u64, wide: bool) -> impl Iterator<Item = (FullDeal, Seat, usize)> {
    let mut rng = StdRng::seed_from_u64(seed);
    std::iter::repeat_with(move || full_deal(&mut rng))
        .zip(1..)
        .filter(move |(deal, _)| Filter::OneNt.accepts(deal, wide))
        .zip(Seat::ALL.into_iter().cycle())
        .map(|((deal, scanned), dealer)| (deal, dealer, scanned))
}

/// Bid `count` boards of the match off `deals` (each with the number of deals
/// scanned through it), table A with our pair at N/S, and return them with the
/// number of deals scanned through the last one.
///
/// Table B seats us at E/W, except under `--isolate-defense`: a board is then
/// kept only when BEN (E/W) opened 1NT at table A and our N/S defended, table
/// B is all-BEN (`theirs` at all four chairs), and the dealer rotates per
/// *kept* board — the same rule as `bba-gen --isolate-defense`.
fn bid_match(
    mut deals: impl Iterator<Item = (FullDeal, Seat, usize)>,
    count: usize,
    isolate_defense: bool,
    vul: AbsoluteVulnerability,
    ours: &dyn Bidder,
    theirs: &dyn Bidder,
) -> (Vec<Board>, usize) {
    let mut boards = Vec::with_capacity(count);
    let mut scanned = 0;
    while boards.len() < count {
        let Some((deal, dealer, through)) = deals.next() else {
            break;
        };
        scanned = through;
        let dealer = if isolate_defense {
            Seat::ALL[boards.len() % 4]
        } else {
            dealer
        };
        let table_a = bid_out(ours, theirs, true, dealer, vul, &deal);
        let table_b = if isolate_defense {
            if !matches!(opening_1nt(&table_a, dealer), Some((_, false))) {
                continue;
            }
            bid_out(theirs, theirs, true, dealer, vul, &deal)
        } else {
            bid_out(ours, theirs, false, dealer, vul, &deal)
        };
        boards.push(Board {
            deal,
            dealer,
            table_a,
            table_b,
        });
    }
    (boards, scanned)
}

/// The agreements our N/S plays: the crate default with every `--ns-*` /
/// `--no-ns-*` knob applied.  Every flag left off keeps the crate default,
/// so a bare command line bids the shipped system.
fn ns_agreements(args: &Args) -> pons::bidding::agreements::Agreements {
    let mut agreements = pons::bidding::agreements::Agreements::default();
    agreements.decision.reading.cue = !args.no_ns_cue_reading;
    agreements.decision.reading.length_soundness = !args.no_ns_length_soundness;
    agreements.decision.reading.table_alerts = !args.no_ns_table_alert_reading;
    agreements.decision.reading.pass = !args.no_ns_pass_reading;
    agreements.defense.direct_weak_jump_overcall = !args.no_ns_direct_weak_jump_overcall;
    agreements.decision.instinct.competitive_pass_demotion = !args.no_ns_competitive_pass_demotion;
    agreements.decision.instinct.competitive_push_natural_only =
        !args.no_ns_competitive_push_natural_only;
    agreements.defense.direct_minor_weak_jump_overcall =
        !args.no_ns_direct_minor_weak_jump_overcall;
    agreements.defense.suppress_long_minor_takeout = args.ns_suppress_long_minor_takeout;
    agreements.defense.defensive_seam_split = args.ns_defensive_seam_split;
    agreements.defense.nt_overcall_no_major = args.ns_nt_overcall_no_major;
    agreements.defense.nt_overcall_major_band = args.ns_nt_overcall_major_band;
    agreements.defense.two_level_minor_overcall_vul_tight =
        args.ns_two_level_minor_overcall_vul_tight;
    if let Some(floor) = args.ns_nt_overcall_hcp_floor {
        agreements.defense.natural_overcall_hcp_floor = floor;
    }
    agreements.decision.instinct.their_nt_invite_double_veto = !args.no_ns_nt_invite_double_veto;
    if let Some(v) = args.ns_declared_natural_walk {
        agreements.decision.reading.declared_natural_walk = v;
    }
    agreements.decision.instinct.their_nt_invite_bid_veto = !args.no_ns_nt_invite_bid_veto;
    agreements.decision.instinct.advance_law_raise = match args.ns_law_raise.as_str() {
        "off" => None,
        slack => Some(
            slack
                .parse()
                .expect("--ns-law-raise is off or a slack in levels"),
        ),
    };

    agreements.decision.instinct.xx_runout_rails = args.ns_xx_runout_rails;
    if args.ns_no_one_nt_runout_rails {
        agreements.decision.instinct.one_nt_runout_rails = false;
    }
    if let Some(min) = args.ns_runout_xx_min {
        agreements.decision.instinct.runout_xx_min = min;
    }
    agreements.defense.xx_dont_runout = !args.no_ns_xx_dont_runout;
    agreements.defense.xx_dont_major_first = args.ns_xx_dont_major_first.into();
    agreements.defense.nt_overcall_doubled_runout = !args.no_ns_nt_doubled_runout;
    common::set_notrump_defense(
        &mut agreements,
        args.ns_notrump_defense,
        args.ns_dont_one_suiter_min,
    );
    agreements.defense.woolsey_muiderberg_sit = !args.no_ns_woolsey_muiderberg_sit;
    agreements.defense.woolsey_tails = !args.no_ns_woolsey_tails;
    if args.ns_three_level_fit.is_some() {
        agreements.decision.instinct.three_level_fit = args.ns_three_level_fit;
    }
    if args.ns_three_level_fit_not_vulnerable.is_some() {
        agreements.decision.instinct.three_level_fit_not_vulnerable =
            args.ns_three_level_fit_not_vulnerable;
    }
    agreements.defense.woolsey_wide_unusual_2nt = args.ns_woolsey_wide_2nt;
    agreements
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    if args.provenance {
        let lib = std::env::var("BBA_LIB").unwrap_or_else(|_| DEFAULT_LIB.into());
        return common::print_provenance(&lib);
    }
    if let Some(file) = &args.verify {
        return common::verify_shard(file, args.count, args.seed);
    }
    anyhow::ensure!(
        matches!(args.tier.as_str(), "f" | "s"),
        "--tier must be f or s"
    );
    let ben = BenOracle { port: args.port };

    // Health-probe the server before dealing: a fixed opening-bid request.
    ben.bid("/bid?hand=AK97543.K.T3.AK7&seat=N&dealer=N&vul=&ctx=");

    // Distillation mode: BEN at all four chairs, each deal under all four
    // vulnerabilities (paired for the probe's vul-flip test), dealer fixed
    // North so the corpus `seats[0]` is the dealer.  One JSONL row per
    // (deal, vul) in probe-brl-book's schema; top3/ent synthetic (Tier F is a
    // deterministic argmax — see --self-play).
    if let Some(path) = args.self_play.as_deref() {
        let seed = args.seed.unwrap_or_else(rand::random);
        let mut rng = StdRng::seed_from_u64(seed);
        let vuls: [(&str, AbsoluteVulnerability); 4] = ["none", "ns", "ew", "both"]
            .map(|s| (s, s.parse().expect("valid vulnerability label")));
        let mut accepted = 0usize;
        let mut dealt = 0usize;
        // Atomic like the match shards: a BEN abort mid-corpus leaves no
        // truncated JSONL at `path`.
        common::write_atomically(path, |out| {
            while accepted < args.count {
                let deal = full_deal(&mut rng);
                dealt += 1;
                if args.contested && !contested(&deal) {
                    continue;
                }
                let pbn = format!(
                    "N:{} {} {} {}",
                    hand_pbn(deal[Seat::North]),
                    hand_pbn(deal[Seat::East]),
                    hand_pbn(deal[Seat::South]),
                    hand_pbn(deal[Seat::West]),
                );
                for (label, vul) in vuls {
                    let auction = bid_out(&ben, &ben, true, Seat::North, vul, &deal);
                    let calls: Vec<String> = auction.iter().map(|&c| corpus_token(c)).collect();
                    let top3: Vec<serde_json::Value> = calls
                        .iter()
                        .map(|t| serde_json::json!([[t.as_str(), 1.0]]))
                        .collect();
                    let ent = vec![0.0_f64; calls.len()];
                    let row = serde_json::json!({
                        "deal": args.first_deal + accepted, "vul": label, "pbn": pbn,
                        "calls": calls, "top3": top3, "ent": ent,
                    });
                    writeln!(out, "{row}")?;
                }
                accepted += 1;
            }
            Ok(())
        })?;
        eprintln!(
            "ben-gen: self-play corpus — {} deals × 4 vul = {} boards to {path} (seed {seed}){}",
            args.count,
            args.count * 4,
            if args.contested {
                format!(" [contested filter kept {accepted}/{dealt} deals]")
            } else {
                String::new()
            },
        );
        return Ok(());
    }

    // Every name seats the house book: `american` and `american-file` over the
    // net floor (the real us vs BEN), `american-instinct` over the ladder.
    let agreements = ns_agreements(&args);
    // BEN's declared card plays the European minor scheme (`vendor/ben/BEN-21GF.bbsa`:
    // `1N-2S transfer to clubs=1`, `1N-3C transfer to diamonds=1`,
    // `1N-3C Puppet Stayman=0`), and so do EPBot's stock system-0 defaults it was
    // distilled from.  Reading their `1NT - 2♠`/`3♣` as our Puppet relay is simply
    // false, so declare that one axis — and *only* that one.  Declaring BEN's whole
    // system is the Phase-2b treatment, which measured plain wash / PD −0.0070
    // (docs/declarative-rows.md §2b); confining the opponent book to
    // `notrump_minors` keeps that mechanism from firing.  The helper also reads
    // BEN's defense at the shipped default in every arm: the `--ns-*` defense
    // knobs move only our book, never the one we read BEN's calls off.
    let our_floor =
        european_minors_opponents(seat_floor(&args.our_floor, &agreements)?, &agreements);
    let epbot = if args.calibrate_epbot {
        let path = std::env::var("BBA_LIB").unwrap_or_else(|_| DEFAULT_LIB.into());
        Some(BbaOracle::load(&path, SYSTEM_2_OVER_1, Vec::new())?)
    } else {
        None
    };
    let (ours, our_label): (&dyn Bidder, String) = match &epbot {
        Some(oracle) => (oracle, "EPBot 2/1 (vendored)".into()),
        None => (&our_floor, format!("our {} floor", args.our_floor)),
    };
    let their_label = format!("BEN {BEN_TAG} 21GF/{}", args.tier.to_uppercase());

    let seed = args.seed.unwrap_or_else(rand::random);

    // Bid every board at both tables, dealer rotating per board.  Sequential
    // by design: the server serializes bids behind a lock anyway — parallelism
    // is one ben-gen process per server instance (ports 8085+i).
    let deals: Box<dyn Iterator<Item = (FullDeal, Seat, usize)>> = if args.filter_1nt {
        Box::new(filtered_deals(seed, args.wide_1nt))
    } else {
        Box::new(
            match_deals(seed)
                .skip(args.start_board)
                .zip(1..)
                .map(|((deal, dealer), scanned)| (deal, dealer, scanned)),
        )
    };
    let (boards, scanned) = bid_match(
        deals,
        args.count,
        args.isolate_defense,
        args.vulnerability,
        ours,
        &ben,
    );
    let scanned = (args.filter_1nt || args.isolate_defense).then_some(scanned);

    let dump = Dump {
        our_label,
        their_label,
        vulnerability: args.vulnerability,
        seed: Some(seed),
        gen_args: std::env::args().skip(1).collect(),
        declared_european_minors: Some(true),
        boards,
    };
    match args.output.as_deref() {
        Some(path) => common::write_atomically(path, |out| Ok(serde_json::to_writer(out, &dump)?))?,
        None => serde_json::to_writer(std::io::stdout().lock(), &dump)?,
    }
    eprintln!(
        "ben-gen: {} (us) vs {} (them), vulnerability {} — wrote {} boards{}{}",
        dump.our_label,
        dump.their_label,
        dump.vulnerability,
        dump.boards.len(),
        // ab-lib.sh's density_of reads this `(M scanned)` token.
        scanned.map_or(String::new(), |n| format!(" ({n} scanned)")),
        match args.output.as_deref() {
            Some(path) => format!(" to {path}"),
            None => " to stdout".into(),
        },
    );
    Ok(())
}
