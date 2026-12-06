//! Does a rollout lookahead beat the book at one invitation seam, on the
//! **true** deals?  Phase 3b of `docs/exact-posterior.md`, with a *sampled*
//! forecast — the ceiling of any counted one.
//!
//! `probe-rollout-label` (`docs/ai-bidder/logit-calibration.md` §4) already
//! prices rollouts at authored nodes, but against held-out *sampled* layouts and
//! with the net's top-k as candidates.  This probe asks the narrower question
//! Phase 3 turns on:
//!
//! 1. **The seam** (`--seam`, default opener's turn after `1M - 2M -`): a
//!    self-play `american()` walk keeps every deal that reaches it.  Dealer
//!    rotates per deal and vulnerability alternates none/both every four.
//! 2. **The candidates** are the book's own rungs there: the call it made, plus
//!    every call the node made on at least `--min-share` of its decisions.
//! 3. **The forecasts** (`--arms`, default all four), `--layouts` worlds
//!    each, bid out to pass-out by the real bidder at all four seats and
//!    scored double dummy.  They are the arms of
//!    `docs/ai-bidder/logit-calibration.md` §4e:
//!    - `relaxed` — worlds on which each authored call ranks within the
//!      sampler's 3-nat margin of the best legal logit, unauthored and
//!      tombstoned calls abstaining (`sample_layouts_replay`, the shipped
//!      `rule_accept` default): relaxed authored-rule conditioning, not the
//!      posterior.  Phase 3b printed this arm as `replay`;
//!    - `strict` — the same with margin 0: each authored call is a legal
//!      argmax.  Invariant to rescaling the rungs;
//!    - `full` — every non-actor call, authored or not, is the call the full
//!      bidder makes on that hand; no abstention, no range conjunction.  The
//!      bidder is deterministic, so this *is* the self-play posterior;
//!    - `range` — worlds inside the readings (`sample_layouts`, the
//!      non-default range path): the ceiling of a forecast *counted* from the
//!      readings.
//!
//!    `strict` and `full` are probe-local accept tests (`common/replay_arms.rs`)
//!    over the library's dealer at the library's budgets.  The three replay
//!    arms read one draw stream per decision (common random numbers).
//! 4. **The selector** deviates from the book's call when a candidate's mean
//!    swing clears `--margin` IMPs — under plain DD, perfect defense, or both
//!    (the same candidate best on each; the pre-registered rule).
//! 5. **The verdict** is read on the true deal: the chosen call's real
//!    continuation against the book's, paired, both scorers.  The true deal is
//!    independent of the sampled worlds, so no winner's curse survives.
//!
//! Per arm the report also carries §4e's other two measures: **acceptance**
//! (fill, draws and µs per kept world, the relaxed sampler's abstentions) and
//! **calibration** — the randomised PIT of the true deal among the arm's
//! worlds, for partner's HCP and for the actor's side's double-dummy tricks in
//! the strain the book's own call ends in *on that world* (the same function
//! of every world, so `full` is uniform by construction: the harness check).
//! The paired rows are the arm differences on the decisions both arms fill.
//!
//! Two controls ride along.  The **static** table prices "always switch `own`
//! to `alt`" on the true deals — a win there is a mistuned threshold, which
//! needs no lookahead.  The **oracle** row is the hindsight best candidate per
//! deal, the scale no selector can reach.
//!
//! ```sh
//! cargo run --release --example probe-seam-lookahead -- -c 20000 -m 0   # census only
//! cargo run --release --example probe-seam-lookahead -- -c 600000 -s 1790874659 --slam-try --trace 4NT
//! scripts/idle-run.sh cargo run --release --example probe-seam-lookahead -- -c 600000 -s $SEED
//! ```
//!
//! `--trace CALL` skips the pricing and instead bids every rung out on the
//! true deal for the decisions whose book call is `CALL`, tallying the final
//! contracts — how the `4NT` rung over a single raise was found wanting.  The
//! Phase 3b numbers and that trace were taken on the book **before**
//! `response.major_raise_slam_try` shipped; pass `--slam-try` to walk that
//! book.
//!
//! Heavy: one double-dummy solve per sampled world (arms × `--layouts` + 1
//! per decision, ≈ 14 ms each on zoo, 8 cores).  One invocation is one seam: pass S2 or S3 of
//! §4e as its own `--seam`.

use clap::Parser;
use contract_bridge::auction::{Auction, Call};
use contract_bridge::eval::hcp;
use contract_bridge::{AbsoluteVulnerability, FullDeal, Hand, Seat, Suit};
use ddss::{NonEmptyStrainFlags, TrickCountTable};
use pons::american;
use pons::bidding::agreements::Agreements;
use pons::bidding::context::relative;
use pons::bidding::sampler::{sample_layouts_replay_with_stats, sample_layouts_with_stats};
use pons::bidding::table::select_legal_call;
use pons::bidding::{Bidder, Table};
use pons::scoring::{final_contract, imps, ns_score_bid, ns_score_contract};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::time::Instant;

#[path = "common/mod.rs"]
#[allow(dead_code)]
mod common;
use common::replay_arms::{RELAXED_MARGIN, Replay, draw, within_ranges};
use common::rollout::swings;
use common::{auction_key, mean_with_ci, seat_to_act, seeded_deals};

const BRACKETS: [&str; 2] = ["plain DD", "perfect defense"];
/// Decisions whose library `relaxed` draw is re-dealt by the probe-local twin
const TWIN_CHECKS: usize = 16;
const RULES: [&str; 3] = ["plain", "PD", "both"];
const VULS: [AbsoluteVulnerability; 2] = [AbsoluteVulnerability::NONE, AbsoluteVulnerability::ALL];
const MARGINS: [f64; 5] = [0.0, 0.25, 0.5, 1.0, 2.0];

#[derive(Parser)]
struct Args {
    /// Deals to walk
    #[arg(short, long, default_value_t = 20_000)]
    count: usize,
    /// Seed base; random when omitted
    #[arg(short, long)]
    seed: Option<u64>,
    /// Worlds per forecast arm; 0 prints the seam census and stops
    #[arg(short = 'm', long, default_value_t = 64)]
    layouts: usize,
    /// Seam keys as `render-book` prints them (leading passes stripped)
    #[arg(long, default_values_t = ["1♠ - 2♠ -".to_owned(), "1♥ - 2♥ -".to_owned()])]
    seam: Vec<String>,
    /// A call is a candidate rung when the node made it this often
    #[arg(long, default_value_t = 0.01)]
    min_share: f64,
    /// The pre-registered deviation margin in IMPs (the grid prints regardless)
    #[arg(long, default_value_t = 0.25)]
    margin: f64,
    /// Trace instead of pricing: for every decision whose book call is this
    /// (e.g. `4NT`), bid each rung out on the true deal and tally where it ends
    #[arg(long)]
    trace: Option<String>,
    /// Walk the book as it stood before `response.major_raise_slam_try`
    /// shipped (every 22+ hand asks `4NT`) — the system Phase 3b measured.
    /// With `--trace` this also adds a `knob` row: the whole continuation bid
    /// by today's default
    #[arg(long, default_value_t = false)]
    slam_try: bool,
    /// Traced boards to print in full
    #[arg(long, default_value_t = 10)]
    show: usize,
    /// Instead of a seam run, list the N most frequent seams at which the
    /// relaxed sampler abstains at a non-pass call of the last round (§4e:
    /// a seam that separates `full` from `relaxed` needs one)
    #[arg(long)]
    scan: Option<usize>,
    /// Forecast arms to draw and price (logit-calibration.md §4e)
    #[arg(long, value_enum, value_delimiter = ',',
          default_values_t = [Arm::Range, Arm::Relaxed, Arm::Strict, Arm::Full])]
    arms: Vec<Arm>,
}

#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
enum Arm {
    /// `sample_layouts`: inside the readings
    Range,
    /// `sample_layouts_replay`, the shipped sampler
    Relaxed,
    /// Relaxed at margin 0
    Strict,
    /// Exact reproduction by the full bidder
    Full,
}

impl Arm {
    const fn name(self) -> &'static str {
        match self {
            Self::Range => "range",
            Self::Relaxed => "relaxed",
            Self::Strict => "strict",
            Self::Full => "full",
        }
    }
}

struct Decision {
    key: String,
    hand: Hand,
    seat: Seat,
    dealer: Seat,
    vul: usize,
    prefix: Vec<Call>,
    own: Call,
    truth: FullDeal,
}

/// One priced decision: candidates (own call first), the swing on the true
/// deal, and per arm that filled — its mean swing per candidate and bracket on
/// its sampled worlds, and the true deal's PIT among them (partner's HCP, then
/// the book line's tricks)
struct Priced {
    decision: usize,
    candidates: Vec<Call>,
    forecast: Vec<Option<Vec<[f64; 2]>>>,
    pit: Vec<Option<[f64; 2]>>,
    truth: Vec<[i64; 2]>,
}

/// One decision's draws, per arm in `--arms` order
#[derive(Default)]
struct Drawn {
    worlds: Vec<Vec<FullDeal>>,
    draws: Vec<usize>,
    nanos: Vec<u128>,
    /// `full` worlds outside the readings
    outside: usize,
}

/// The randomised probability integral transform of `truth` among `worlds`:
/// its rank among the `M + 1`, ties broken by `u`.  Uniform on (0, 1) exactly
/// when the truth is exchangeable with the worlds.
#[allow(clippy::cast_precision_loss)]
fn pit(truth: i32, worlds: &[i32], u: f64) -> f64 {
    let below = worlds.iter().filter(|&&w| w < truth).count();
    let ties = worlds.iter().filter(|&&w| w == truth).count();
    (below as f64 + u * (ties + 1) as f64) / (worlds.len() + 1) as f64
}

/// Kolmogorov–Smirnov distance of `pits` from uniform, and its asymptotic
/// p-value (Stephens' small-sample correction)
#[allow(clippy::cast_precision_loss)]
fn ks(pits: &mut [f64]) -> (f64, f64) {
    pits.sort_by(f64::total_cmp);
    let n = pits.len() as f64;
    let d = pits.iter().enumerate().fold(0f64, |d, (i, &x)| {
        d.max((i + 1) as f64 / n - x).max(x - i as f64 / n)
    });
    let lambda = (n.sqrt() + 0.12 + 0.11 / n.sqrt()) * d;
    // ponytail: the alternating series does not converge near 0, where p is 1
    // to five places anyway.
    let p = if lambda < 0.3 {
        1.0
    } else {
        2.0 * (1..=100)
            .map(|k| {
                let k = f64::from(k);
                (if k % 2.0 == 1.0 { 1.0 } else { -1.0 }) * (-2.0 * k * k * lambda * lambda).exp()
            })
            .sum::<f64>()
    };
    (d, p.clamp(0.0, 1.0))
}

/// The actor's side's double-dummy tricks in the strain the book's own call
/// ends in on `world` (−1 for a pass-out)
fn book_tricks<N: Bidder, E: Bidder>(
    d: &Decision,
    table: &Table<N, E>,
    world: &FullDeal,
    tricks: &TrickCountTable,
) -> i32 {
    let mut seed = Auction::new();
    seed.try_extend(d.prefix.iter().copied())
        .expect("the walk's prefix is legal");
    seed.try_push(d.own).expect("the book's call is legal");
    final_contract(&table.bid_out_from(world, seed), d.dealer).map_or(-1, |(c, by)| {
        let took = i32::from(u8::from(tricks[c.bid.strain].get(by)));
        if by == d.seat || by == d.seat.partner() {
            took
        } else {
            13 - took
        }
    })
}

/// Mean ± 95% of `gains` per board, the other `boards - gains.len()` boards
/// counting zero
#[allow(clippy::cast_precision_loss)]
fn per_board(gains: &[i64], boards: usize) -> String {
    let n = boards as f64;
    let mean = gains.iter().sum::<i64>() as f64 / n;
    let squares = gains.iter().map(|&g| (g * g) as f64).sum::<f64>();
    let variance = (squares - n * mean * mean) / (n - 1.0);
    format!("{mean:+.5} ± {:.5}", 1.96 * (variance / n).sqrt())
}

fn harvest(
    deal: &FullDeal,
    index: usize,
    policy: &pons::bidding::Partnership,
    seams: &[String],
) -> Option<Decision> {
    let dealer = Seat::ALL[index % 4];
    let vul = (index / 4) % 2;
    let mut auction = Auction::new();
    while !auction.has_ended() {
        let seat = seat_to_act(dealer, auction.len());
        let book = policy
            .classify_with_provenance(deal[seat], relative(VULS[vul], seat), &auction)
            .map(|(book, _)| book);
        let own = select_legal_call(book, &auction);
        let key = auction_key(&auction);
        if seams.contains(&key) {
            return Some(Decision {
                key,
                hand: deal[seat],
                seat,
                dealer,
                vul,
                prefix: auction.iter().copied().collect(),
                own,
                truth: *deal,
            });
        }
        auction.push(own);
    }
    None
}

/// Every seam of one self-play auction at which a non-pass call of the last
/// round is one the relaxed sampler abstains at, labelled with that call
fn floor_made(deal: &FullDeal, index: usize, policy: &pons::bidding::Partnership) -> Vec<String> {
    let dealer = Seat::ALL[index % 4];
    let vul = VULS[(index / 4) % 2];
    let mut auction = Auction::new();
    while !auction.has_ended() {
        let seat = seat_to_act(dealer, auction.len());
        let book = policy.classify(deal[seat], relative(vul, seat), &auction);
        auction.push(select_legal_call(book, &auction));
    }
    let mut seams = Vec::new();
    for len in 1..auction.len() {
        for i in len.saturating_sub(3)..len {
            let who = relative(vul, seat_to_act(dealer, i));
            if auction[i] != Call::Pass
                && (policy.tombstoned_at(who, &auction[..i], auction[i])
                    || !policy.authored_at(who, &auction[..i]))
            {
                seams.push(format!(
                    "{}  [{} abstains]",
                    auction_key(&auction[..len]),
                    auction[i]
                ));
            }
        }
    }
    seams
}

/// The candidate the selector plays (0 = the book's own call)
fn pick(forecast: &[[f64; 2]], rule: usize, margin: f64) -> usize {
    let best = |bracket: usize| {
        (1..forecast.len()).fold(0, |best, c| {
            if forecast[c][bracket] > forecast[best][bracket] {
                c
            } else {
                best
            }
        })
    };
    let clears = |c: usize, bracket: usize| forecast[c][bracket] > margin;
    match rule {
        0 | 1 => Some(best(rule)).filter(|&c| clears(c, rule)),
        _ => Some(best(0)).filter(|&c| c == best(1) && clears(c, 0) && clears(c, 1)),
    }
    .unwrap_or(0)
}

fn show(values: &[i64]) -> String {
    let (mean, ci) = mean_with_ci(values);
    format!("{mean:+.4} ± {ci:.4}")
}

/// An arm's forecast on a decision it filled
fn forecast(row: &Priced, arm: usize) -> &[[f64; 2]] {
    row.forecast[arm]
        .as_deref()
        .expect("rows are filtered to the arm's fills")
}

/// True-deal gain per decision of one selector, per bracket, and its fire count
fn verdict(rows: &[&Priced], arm: usize, rule: usize, margin: f64) -> (usize, [Vec<i64>; 2]) {
    let mut gains = [Vec::new(), Vec::new()];
    let mut fired = 0;
    for row in rows {
        let c = pick(forecast(row, arm), rule, margin);
        fired += usize::from(c != 0);
        for (bracket, gain) in gains.iter_mut().enumerate() {
            gain.push(row.truth[c][bracket]);
        }
    }
    (fired, gains)
}

/// Where each rung ends on the true deal, for the decisions whose book call
/// displays as `own`: final contract, how often it makes, and its mean swing
/// against the book's call.  The first `show` boards print in full.
#[allow(clippy::cast_precision_loss)]
fn trace(
    decisions: &[Decision],
    rungs: &BTreeMap<&str, Vec<Call>>,
    policy: &pons::bidding::Partnership,
    knob: Option<&pons::bidding::Partnership>,
    own: &str,
    show: usize,
) {
    let rows: Vec<&Decision> = decisions
        .iter()
        .filter(|d| d.own.to_string() == own)
        .collect();
    let truths: Vec<FullDeal> = rows.iter().map(|d| d.truth).collect();
    let tables = pons::dd::solver().solve_deals(&truths, NonEmptyStrainFlags::ALL);
    // (seam, rung) -> final contract -> [count, made, plain IMPs, PD IMPs]
    let mut tally: BTreeMap<(String, String), BTreeMap<String, [i64; 4]>> = BTreeMap::new();
    for (n, (d, tricks)) in rows.iter().zip(&tables).enumerate() {
        let bidder: &dyn Bidder = policy;
        let table = Table::new(bidder, bidder, d.dealer, VULS[d.vul]);
        let sign = if matches!(d.seat, Seat::North | Seat::South) {
            1
        } else {
            -1
        };
        let knob_table = knob.map(|k| {
            let k: &dyn Bidder = k;
            Table::new(k, k, d.dealer, VULS[d.vul])
        });
        // `None` lets the knob system pick its own call at the seam.
        let reach = |call: Option<Call>| {
            let mut seed = Auction::new();
            seed.try_extend(d.prefix.iter().copied())
                .expect("the walk's prefix is legal");
            let auction = match (call, &knob_table) {
                (Some(call), _) => {
                    seed.try_push(call).expect("a rung is legal at its seam");
                    table.bid_out_from(&d.truth, seed)
                }
                (None, Some(knob)) => knob.bid_out_from(&d.truth, seed),
                (None, None) => unreachable!("the knob row needs --slam-try"),
            };
            let reached = final_contract(&auction, d.dealer);
            let scores = [
                sign * ns_score_contract(reached, tricks, VULS[d.vul]),
                sign * ns_score_bid(reached, tricks, VULS[d.vul]),
            ];
            (auction, reached, scores)
        };
        let (_, _, base) = reach(Some(d.own));
        if n < show {
            let partner = Seat::ALL[(d.seat as usize + 2) % 4];
            println!(
                "\n#{n} {} vul {}: opener {}  partner {}",
                d.key,
                ["none", "both"][d.vul],
                d.hand,
                d.truth[partner]
            );
        }
        let rows = rungs[d.key.as_str()]
            .iter()
            .map(|&call| (call.to_string(), Some(call)))
            .chain(knob.map(|_| ("knob".to_owned(), None)));
        for (call, rung) in rows {
            let (auction, reached, scores) = reach(rung);
            let (label, took, made) =
                reached.map_or(("passed out".to_owned(), 0, true), |(c, by)| {
                    let took = u8::from(tricks[c.bid.strain].get(by));
                    (
                        Call::Bid(c.bid).to_string(),
                        took,
                        took >= 6 + c.bid.level.get(),
                    )
                });
            let swing = [imps(scores[0] - base[0]), imps(scores[1] - base[1])];
            // Whether opener holds a second suit to make a long-suit try in.
            let side = if Suit::ASC.iter().filter(|&&s| d.hand[s].len() >= 4).count() > 1 {
                "4+ side suit"
            } else {
                "one-suited"
            };
            let cell = tally
                .entry((format!("{} [{side}]", d.key), call.clone()))
                .or_default()
                .entry(label.clone())
                .or_default();
            for (sum, add) in cell
                .iter_mut()
                .zip([1, i64::from(made), swing[0], swing[1]])
            {
                *sum += add;
            }
            if n < show {
                println!(
                    "  {call:<4} {:<44} {label} takes {took:2}  {:+5}  swing {:+3} / {:+3}",
                    auction_key(&auction),
                    scores[0],
                    swing[0],
                    swing[1]
                );
            }
        }
    }
    println!(
        "\n{} decisions with book call {own}; per rung: contract ×n, made, mean swing plain / PD",
        rows.len()
    );
    for ((key, call), contracts) in &tally {
        let total: [i64; 4] = contracts.values().fold([0; 4], |mut sum, cell| {
            for (s, c) in sum.iter_mut().zip(cell) {
                *s += c;
            }
            sum
        });
        println!(
            "{key}  {call}: {:+.3} / {:+.3}",
            total[2] as f64 / total[0] as f64,
            total[3] as f64 / total[0] as f64
        );
        for (contract, [n, made, plain, pd]) in contracts {
            println!(
                "    {contract:<10} ×{n:<4} made {:5.1}%  {:+.2} / {:+.2}",
                100.0 * *made as f64 / *n as f64,
                *plain as f64 / *n as f64,
                *pd as f64 / *n as f64
            );
        }
    }
}

#[allow(clippy::cast_precision_loss, clippy::too_many_lines)]
fn main() {
    let args = Args::parse();
    let base = args.seed.unwrap_or_else(rand::random);
    let mut agreements = Agreements::default();
    agreements.response.major_raise_slam_try &= !args.slam_try;
    let policy = american(&agreements).bind();
    let started = std::time::Instant::now();

    if let Some(top) = args.scan {
        let mut tally: BTreeMap<String, usize> = BTreeMap::new();
        let seams: Vec<Vec<String>> = seeded_deals(base, args.count)
            .par_iter()
            .enumerate()
            .map(|(index, deal)| floor_made(deal, index, &policy))
            .collect();
        for seam in seams.into_iter().flatten() {
            *tally.entry(seam).or_default() += 1;
        }
        let mut ranked: Vec<(String, usize)> = tally.into_iter().collect();
        ranked.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
        println!(
            "seed {base}, {} deals; seams per 100,000 deals:",
            args.count
        );
        for (seam, n) in ranked.iter().take(top) {
            println!("  {:8.1}  {seam}", 1e5 * *n as f64 / args.count as f64);
        }
        return;
    }

    let decisions: Vec<Decision> = seeded_deals(base, args.count)
        .par_iter()
        .enumerate()
        .filter_map(|(index, deal)| harvest(deal, index, &policy, &args.seam))
        .collect();

    // The node's own rungs: every call it made often enough, per key.
    let mut made: BTreeMap<&str, Vec<(Call, usize)>> = BTreeMap::new();
    for decision in &decisions {
        let calls = made.entry(&decision.key).or_default();
        match calls.iter_mut().find(|(call, _)| *call == decision.own) {
            Some((_, n)) => *n += 1,
            None => calls.push((decision.own, 1)),
        }
    }
    println!(
        "seed {base}, {} deals, {} seam decisions ({:.2}% of deals), walk {:.1?}",
        args.count,
        decisions.len(),
        100.0 * decisions.len() as f64 / args.count as f64,
        started.elapsed()
    );
    let mut rungs: BTreeMap<&str, Vec<Call>> = BTreeMap::new();
    for (key, calls) in &mut made {
        calls.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
        let total: usize = calls.iter().map(|&(_, n)| n).sum();
        let census: Vec<String> = calls
            .iter()
            .map(|(call, n)| format!("{call} ×{n}"))
            .collect();
        println!("  {key}: {}", census.join(", "));
        rungs.insert(
            key,
            calls
                .iter()
                .filter(|&&(_, n)| n as f64 >= args.min_share * total as f64)
                .map(|&(call, _)| call)
                .collect(),
        );
    }
    if let Some(own) = &args.trace {
        let knob = args
            .slam_try
            .then(|| american(&Agreements::default()).bind());
        trace(&decisions, &rungs, &policy, knob.as_ref(), own, args.show);
        return;
    }

    // Where the shipped sampler holds no reading, per non-actor call of the
    // seam key: `relaxed` and `strict` abstain there and `full` does not.
    let replays: Vec<Replay> = decisions
        .par_iter()
        .map(|d| Replay::new(&policy, d.seat, VULS[d.vul], &d.prefix))
        .collect();
    let mut abstained: BTreeMap<&str, BTreeMap<String, [usize; 2]>> = BTreeMap::new();
    for (d, replay) in decisions.iter().zip(&replays) {
        let start = d.prefix.iter().take_while(|&&c| c == Call::Pass).count();
        for (index, abstains) in replay.abstentions() {
            let label = if index < start {
                "leading passes".to_owned()
            } else {
                let call = d.prefix[index];
                let call = if call == Call::Pass {
                    "-".to_owned()
                } else {
                    call.to_string()
                };
                format!("#{} {call}", index - start + 1)
            };
            let cell = abstained
                .entry(&d.key)
                .or_default()
                .entry(label)
                .or_default();
            cell[0] += usize::from(abstains);
            cell[1] += 1;
        }
    }
    println!("  non-actor calls the relaxed sampler abstains at:");
    for (key, calls) in &abstained {
        let cells: Vec<String> = calls
            .iter()
            .map(|(label, [n, of])| format!("{label} {:.1}%", 100.0 * *n as f64 / *of as f64))
            .collect();
        println!("    {key}: {}", cells.join(", "));
    }
    let m = args.layouts;
    if m == 0 {
        return;
    }

    // Draw every arm.  The three replay arms read one stream per decision.
    let count = args.count as u64;
    let drawn: Vec<Drawn> = decisions
        .par_iter()
        .zip(&replays)
        .enumerate()
        .map(|(i, (d, replay))| {
            // The harness's first check: the walk's own deal is a `full` world.
            assert!(
                replay.full(&d.truth),
                "the true deal must replay: {}",
                d.key
            );
            let seed = base.wrapping_add(count).wrapping_add(i as u64);
            let rel = relative(VULS[d.vul], d.seat);
            let inferences = policy.infer(rel, &d.prefix);
            let in_ranges = |deal: &FullDeal| within_ranges(deal, d.seat, &inferences);
            let mut out = Drawn::default();
            for &arm in &args.arms {
                let started = Instant::now();
                let mut rng = StdRng::seed_from_u64(seed);
                let (worlds, draws) = match arm {
                    Arm::Range => {
                        let mut rng = StdRng::seed_from_u64(seed.wrapping_add(count));
                        let (worlds, stats) =
                            sample_layouts_with_stats(d.hand, d.seat, &inferences, &mut rng, m);
                        (worlds, stats.draws)
                    }
                    Arm::Relaxed => {
                        let (worlds, stats) = sample_layouts_replay_with_stats(
                            d.hand,
                            d.seat,
                            &policy,
                            rel,
                            &d.prefix,
                            &inferences,
                            &mut rng,
                            m,
                        );
                        (worlds, stats.draws)
                    }
                    Arm::Strict => draw(d.hand, d.seat, &mut rng, m, |deal| {
                        in_ranges(deal) && replay.margin(deal, 0.0)
                    }),
                    Arm::Full => draw(d.hand, d.seat, &mut rng, m, |deal| replay.full(deal)),
                };
                out.nanos.push(started.elapsed().as_nanos());
                if arm == Arm::Full {
                    out.outside = worlds.iter().filter(|deal| !in_ranges(deal)).count();
                }
                // The probe-local accept test at the shipped margin must deal
                // the library's worlds, or `strict` is not "relaxed at 0".
                if arm == Arm::Relaxed && i < TWIN_CHECKS {
                    let twin = draw(
                        d.hand,
                        d.seat,
                        &mut StdRng::seed_from_u64(seed),
                        m,
                        |deal| in_ranges(deal) && replay.margin(deal, RELAXED_MARGIN),
                    );
                    assert!(
                        twin.0 == worlds,
                        "probe-local replay drifted from sampler.rs at {}",
                        d.key
                    );
                }
                out.worlds.push(worlds);
                out.draws.push(draws);
            }
            out
        })
        .collect();
    let drew = started.elapsed();

    println!("\nAcceptance, {} decisions, M = {m}:", decisions.len());
    println!("  arm       filled   draws/world   µs/world");
    for (a, arm) in args.arms.iter().enumerate() {
        let filled = drawn.iter().filter(|d| d.worlds[a].len() == m).count();
        let kept: usize = drawn.iter().map(|d| d.worlds[a].len()).sum();
        let draws: usize = drawn.iter().map(|d| d.draws[a]).sum();
        let nanos: u128 = drawn.iter().map(|d| d.nanos[a]).sum();
        println!(
            "  {:<8}  {:5.1}%   {:11.1}   {:8.1}",
            arm.name(),
            100.0 * filled as f64 / decisions.len() as f64,
            draws as f64 / kept as f64,
            nanos as f64 / 1e3 / kept as f64
        );
    }
    if let Some(a) = args.arms.iter().position(|&arm| arm == Arm::Full) {
        let kept: usize = drawn.iter().map(|d| d.worlds[a].len()).sum();
        let outside: usize = drawn.iter().map(|d| d.outside).sum();
        println!(
            "  {:.2}% of `full` worlds fall outside the readings",
            100.0 * outside as f64 / kept as f64
        );
    }

    // One main-thread solve: per decision, each arm that filled, then the truth.
    let mut worlds: Vec<FullDeal> = Vec::new();
    let at: Vec<(Vec<Option<usize>>, usize)> = decisions
        .iter()
        .zip(&drawn)
        .map(|(d, drew)| {
            let arms = drew
                .worlds
                .iter()
                .map(|layouts| {
                    (layouts.len() == m).then(|| {
                        worlds.extend_from_slice(layouts);
                        worlds.len() - m
                    })
                })
                .collect();
            worlds.push(d.truth);
            (arms, worlds.len() - 1)
        })
        .collect();
    let tables = pons::dd::solver().solve_deals(&worlds, NonEmptyStrainFlags::ALL);
    let solved = started.elapsed();

    let priced: Vec<Priced> = decisions
        .par_iter()
        .zip(&at)
        .enumerate()
        .map(|(i, (d, (arms, truth)))| {
            let mut candidates = vec![d.own];
            candidates.extend(rungs[d.key.as_str()].iter().filter(|&&call| call != d.own));
            let price = |from: usize, len: usize| {
                swings(
                    &candidates,
                    &d.prefix,
                    d.dealer,
                    d.seat,
                    &worlds[from..from + len],
                    &tables[from..from + len],
                    &policy,
                    &policy,
                    VULS[d.vul],
                )
            };
            let mean = |swings: Vec<Vec<[i64; 2]>>| -> Vec<[f64; 2]> {
                swings
                    .iter()
                    .map(|layouts| {
                        [0, 1].map(|b| layouts.iter().map(|s| s[b]).sum::<i64>() as f64 / m as f64)
                    })
                    .collect()
            };
            let bidder: &dyn Bidder = &policy;
            let table = Table::new(bidder, bidder, d.dealer, VULS[d.vul]);
            let partner = d.seat.partner();
            let stats = |w: usize| {
                let points: u8 = Suit::ASC
                    .iter()
                    .map(|&suit| hcp::<u8>(worlds[w][partner][suit]))
                    .sum();
                [
                    i32::from(points),
                    book_tricks(d, &table, &worlds[w], &tables[w]),
                ]
            };
            let real = stats(*truth);
            let mut rng = StdRng::seed_from_u64(
                base.wrapping_add(count.wrapping_mul(5))
                    .wrapping_add(i as u64),
            );
            Priced {
                decision: i,
                forecast: arms
                    .iter()
                    .map(|from| from.map(|from| mean(price(from, m))))
                    .collect(),
                pit: arms
                    .iter()
                    .map(|from| {
                        from.map(|from| {
                            let sampled: Vec<[i32; 2]> = (from..from + m).map(stats).collect();
                            [0, 1].map(|s| {
                                let column: Vec<i32> = sampled.iter().map(|w| w[s]).collect();
                                pit(real[s], &column, rng.random())
                            })
                        })
                    })
                    .collect(),
                truth: price(*truth, 1).iter().map(|c| c[0]).collect(),
                candidates,
            }
        })
        .collect();
    println!(
        "{} solves; draw {:.1?}, solve {:.1?}, price {:.1?}",
        worlds.len(),
        drew,
        solved - drew,
        started.elapsed() - solved
    );

    println!("\nCalibration — the true deal's PIT among each arm's worlds (uniform = calibrated):");
    for (a, arm) in args.arms.iter().enumerate() {
        for (s, quantity) in ["partner HCP", "book tricks"].iter().enumerate() {
            let mut pits: Vec<f64> = priced
                .iter()
                .filter_map(|row| row.pit[a].map(|p| p[s]))
                .collect();
            if pits.is_empty() {
                continue;
            }
            let mut bins = [0usize; 10];
            for &p in &pits {
                bins[((p * 10.0) as usize).min(9)] += 1;
            }
            let histogram: Vec<String> = bins
                .iter()
                .map(|&n| format!("{:4.1}", 100.0 * n as f64 / pits.len() as f64))
                .collect();
            let (d, p) = ks(&mut pits);
            println!(
                "  {:<8} {quantity}: n {}, KS {d:.4} (p {p:.4}), deciles % {}",
                arm.name(),
                pits.len(),
                histogram.join(" ")
            );
        }
    }

    let boards = [0, 1].map(|vul| {
        (0..args.count)
            .filter(|index| (index / 4) % 2 == vul)
            .count()
    });
    let all: Vec<&Priced> = priced.iter().collect();
    println!("\nTrue-deal IMPs per seam decision against the book's call, ± 95%:");
    for (arm, name) in args.arms.iter().map(|arm| arm.name()).enumerate() {
        let filled: Vec<&Priced> = all
            .iter()
            .copied()
            .filter(|row| row.forecast[arm].is_some())
            .collect();
        println!("\n── forecast: {name}, {} decisions ──", filled.len());
        if filled.is_empty() {
            continue;
        }
        println!(
            "  margin  rule   fired   {:<20} {:<20}",
            BRACKETS[0], BRACKETS[1]
        );
        for margin in MARGINS {
            for (rule, rule_name) in RULES.iter().enumerate() {
                let (fired, gains) = verdict(&filled, arm, rule, margin);
                println!(
                    "  {margin:<6}  {rule_name:<5}  {:5.1}%  {:<20} {:<20}",
                    100.0 * fired as f64 / filled.len() as f64,
                    show(&gains[0]),
                    show(&gains[1])
                );
            }
        }
        // The pre-registered rule, by vulnerability cell.
        for (vul, cell) in ["none", "both"].iter().enumerate() {
            let rows: Vec<&Priced> = filled
                .iter()
                .copied()
                .filter(|row| decisions[row.decision].vul == vul)
                .collect();
            let (fired, gains) = verdict(&rows, arm, 2, args.margin);
            println!(
                "  gate rule (both, {}) vul {cell}: {} decisions, {fired} fired, {} / {}; per board {} / {}",
                args.margin,
                rows.len(),
                show(&gains[0]),
                show(&gains[1]),
                per_board(&gains[0], boards[vul]),
                per_board(&gains[1], boards[vul])
            );
        }
        // §5's original wording: tune the margin on one half, read the other.
        let (even, odd): (Vec<_>, Vec<_>) = filled
            .iter()
            .copied()
            .partition(|row| row.decision % 2 == 0);
        let tuned = MARGINS
            .into_iter()
            .max_by_key(|&margin| {
                let (_, gains) = verdict(&even, arm, 2, margin);
                gains.iter().flatten().sum::<i64>()
            })
            .expect("the grid is not empty");
        let (fired, gains) = verdict(&odd, arm, 2, tuned);
        println!(
            "  margin tuned on the even half = {tuned}; odd half: {} decisions, {fired} fired, {} / {}",
            odd.len(),
            show(&gains[0]),
            show(&gains[1])
        );
        // What the gate rule swaps, and what each swap earned on the true deals.
        let mut swaps: BTreeMap<String, [Vec<i64>; 2]> = BTreeMap::new();
        for row in &filled {
            let c = pick(forecast(row, arm), 2, args.margin);
            if c != 0 {
                let d = &decisions[row.decision];
                let entry = swaps
                    .entry(format!("{}  {} -> {}", d.key, d.own, row.candidates[c]))
                    .or_default();
                for (bracket, gains) in entry.iter_mut().enumerate() {
                    gains.push(row.truth[c][bracket]);
                }
            }
        }
        for (swap, gains) in &swaps {
            println!(
                "    {swap}  ×{}  {} / {}",
                gains[0].len(),
                show(&gains[0]),
                show(&gains[1])
            );
        }
    }

    // §4e measure 3: the arm differences under the gate rule, on the decisions
    // both arms fill.  Per board, every other board counts zero.
    println!(
        "\nPaired true-deal differences, gate rule (both, {}), {} / {}:",
        args.margin, BRACKETS[0], BRACKETS[1]
    );
    for (left, right) in [
        (Arm::Relaxed, Arm::Full),
        (Arm::Strict, Arm::Relaxed),
        (Arm::Full, Arm::Strict),
    ] {
        let position = |arm: Arm| args.arms.iter().position(|&a| a == arm);
        let (Some(l), Some(r)) = (position(left), position(right)) else {
            continue;
        };
        for (cell, vul) in [("none", Some(0)), ("both", Some(1)), ("all", None)] {
            let mut same = 0usize;
            let mut diffs = [Vec::new(), Vec::new()];
            for row in &all {
                let in_cell = vul.is_none_or(|vul| decisions[row.decision].vul == vul);
                if !in_cell || row.forecast[l].is_none() || row.forecast[r].is_none() {
                    continue;
                }
                let picks = [l, r].map(|arm| pick(forecast(row, arm), 2, args.margin));
                same += usize::from(picks[0] == picks[1]);
                for (bracket, diff) in diffs.iter_mut().enumerate() {
                    diff.push(row.truth[picks[0]][bracket] - row.truth[picks[1]][bracket]);
                }
            }
            let n = diffs[0].len();
            if n == 0 {
                continue;
            }
            let of = vul.map_or(args.count, |vul| boards[vul]);
            println!(
                "  {} − {}, vul {cell}: {n} decisions, same call {:.1}%; per decision {} / {}; per board {} / {}",
                left.name(),
                right.name(),
                100.0 * same as f64 / n as f64,
                show(&diffs[0]),
                show(&diffs[1]),
                per_board(&diffs[0], of),
                per_board(&diffs[1], of)
            );
        }
    }

    let oracle: [Vec<i64>; 2] = [0, 1].map(|b| {
        all.iter()
            .map(|row| row.truth.iter().map(|t| t[b]).max().unwrap_or(0))
            .collect()
    });
    println!(
        "\nOracle (hindsight best rung per deal): {} / {}",
        show(&oracle[0]),
        show(&oracle[1])
    );

    println!("\nStatic control — always switch `own` to `alt`, true deals (n ≥ 30):");
    let mut remaps: BTreeMap<String, [Vec<i64>; 2]> = BTreeMap::new();
    for row in &all {
        let d = &decisions[row.decision];
        for (c, alt) in row.candidates.iter().enumerate().skip(1) {
            let entry = remaps
                .entry(format!("{}  {} -> {alt}", d.key, d.own))
                .or_default();
            for (bracket, gains) in entry.iter_mut().enumerate() {
                gains.push(row.truth[c][bracket]);
            }
        }
    }
    for (remap, gains) in remaps.iter().filter(|(_, gains)| gains[0].len() >= 30) {
        println!(
            "  {remap}  ×{}  {} / {}",
            gains[0].len(),
            show(&gains[0]),
            show(&gains[1])
        );
    }
}
