//! Rule-replay vs range sampler yield (no double-dummy) — the cheap pre-check
//! before any DD A/B of
//! [`rule_accept`][field@pons::bidding::ReadingProfile::rule_accept].
//!
//! Fills `n` layouts per auction four ways — the arms of
//! `docs/ai-bidder/logit-calibration.md` §4e, of which this is the no-DD
//! acceptance pre-check: `range` (`sample_layouts`), `relaxed` (the replay
//! accept test at the 3-nat margin the library used until 2026-12-07),
//! `strict` (margin 0, the shipped `sample_layouts_replay`) and `full` (every
//! non-actor call is the full bidder's own).  A `relaxed` fill far below the
//! `range` fill flags an auction where rule-replay starves and the ev.rs
//! top-up falls back to ranges; a `full` fill below 100% is an auction exact
//! conditioning cannot serve at the library's budgets.
//!
//! `--trace SUBSTRING` instead explains a `full` fill of 0%: on the auctions
//! whose label contains `SUBSTRING` it deals `strict` worlds and tallies, per
//! non-actor call, what the full bidder calls there instead.
//!
//! The readings come from the bound system (`Partnership::infer`).  Until
//! 2026-12-06 this probe read a bare `Context`, whose vacuous readings filled
//! the range column to 100% by construction.
//!
//! The actor's hand is a random thirteen cards, not one that bid the actor's
//! own calls, so a fill here is a yield, not a posterior.

use contract_bridge::auction::{Call, RelativeVulnerability};
use contract_bridge::deck::full_deal;
use contract_bridge::{AbsoluteVulnerability, Bid, Level, Seat, Strain};
use pons::american;
use pons::bidding::sampler::{sample_layouts, sample_layouts_replay};
use rand::SeedableRng;
use rand::rngs::StdRng;
use std::time::{Duration, Instant};

#[path = "common/mod.rs"]
#[allow(dead_code)]
mod common;
use common::replay_arms::{RELAXED_MARGIN, Replay, draw, within_ranges};

fn bid(level: u8, strain: Strain) -> Call {
    Call::Bid(Bid {
        level: Level::new(level),
        strain,
    })
}

/// A book key as a relative auction: our side's calls with the opponents
/// passing throughout, ending with RHO's pass so the actor is on lead to bid.
///
/// The actor is whoever made `calls[0]` when `calls.len()` is even, and their
/// partner when it is odd.
fn key(calls: &[Call]) -> Vec<Call> {
    calls
        .iter()
        .flat_map(|&c| [c, Call::Pass])
        .collect::<Vec<_>>()
}

fn main() {
    let policy = american(&pons::bidding::agreements::Agreements::default()).bind();
    let actor = Seat::North;
    let vul = RelativeVulnerability::NONE;
    let n = 50usize; // fill target; replay draws until REPLAY_DRAW_CAP (or gives
    // up early on REPLAY_DRY_LIMIT), so returned « n means the
    // auction starved even with the big budget.  A flat 0% is
    // usually *infeasible*, not starved: some authored node
    // pins the call at −∞ while keeping mass elsewhere.

    let auctions: &[(&str, Vec<Call>)] = &[
        (
            "1H (2C) ?",
            vec![bid(1, Strain::Hearts), bid(2, Strain::Clubs)],
        ),
        ("1NT (X) ?", vec![bid(1, Strain::Notrump), Call::Double]),
        (
            "(1NT) 2C (2H) ?",
            vec![
                bid(1, Strain::Notrump),
                bid(2, Strain::Clubs),
                bid(2, Strain::Hearts),
            ],
        ),
        (
            "1H (1S) - (2S) 3H - ?",
            vec![
                bid(1, Strain::Hearts),
                bid(1, Strain::Spades),
                Call::Pass,
                bid(2, Strain::Spades),
                bid(3, Strain::Hearts),
                Call::Pass,
            ],
        ),
        // Search's home is constructive reach, so the tight long auctions matter
        // most: every extra round narrows partner further (Phase 1c's target).
        (
            "1NT - 2D - 2H - ?",
            vec![
                bid(1, Strain::Notrump),
                Call::Pass,
                bid(2, Strain::Diamonds),
                Call::Pass,
                bid(2, Strain::Hearts),
                Call::Pass,
            ],
        ),
        (
            "1S - 2C - 2D - 2H - 3C - ?",
            vec![
                bid(1, Strain::Spades),
                Call::Pass,
                bid(2, Strain::Clubs),
                Call::Pass,
                bid(2, Strain::Diamonds),
                Call::Pass,
                bid(2, Strain::Hearts),
                Call::Pass,
                bid(3, Strain::Clubs),
                Call::Pass,
            ],
        ),
        (
            "2NT - 3C - 3S - 4NT - 5H - ?",
            vec![
                bid(2, Strain::Notrump),
                Call::Pass,
                bid(3, Strain::Clubs),
                Call::Pass,
                bid(3, Strain::Spades),
                Call::Pass,
                bid(4, Strain::Notrump),
                Call::Pass,
                bid(5, Strain::Hearts),
                Call::Pass,
            ],
        ),
        // --- Constructive book re-audit (ben-gap-campaign.md, 2026-07-20) ---
        // One entry per crude-node candidate, keyed on the *book* key so the
        // node under test is the one that resolves.  A flat 0% replay fill is
        // the infeasible-gate tell: the node pins every unnamed call at −∞
        // while an unconditional rule keeps its `best` finite, so the escape
        // hatch cannot fire.  Deletion candidate on sight.
        (
            "#1 1S - 2C - 2D - 3D (opener_third_agree)",
            key(&[
                bid(1, Strain::Spades),
                bid(2, Strain::Clubs),
                bid(2, Strain::Diamonds),
                bid(3, Strain::Diamonds),
            ]),
        ),
        (
            "#2 1S - 2C - 2D - 3S (opener_third)",
            key(&[
                bid(1, Strain::Spades),
                bid(2, Strain::Clubs),
                bid(2, Strain::Diamonds),
                bid(3, Strain::Spades),
            ]),
        ),
        (
            "#3 1D - 1S - 1NT - 2C - 2D - 2NT (xyz accept_or_decline)",
            key(&[
                bid(1, Strain::Diamonds),
                bid(1, Strain::Spades),
                bid(1, Strain::Notrump),
                bid(2, Strain::Clubs),
                bid(2, Strain::Diamonds),
                bid(2, Strain::Notrump),
            ]),
        ),
        // The next two are NMF-only keys (`rebid.new_minor_forcing`, default
        // off).  Under the shipped XYZ they read a flat 0% for a *different*
        // reason than the game backstop did: `xyz_responder` names only
        // 2♣/2♦/2M/Pass, so responder's 2NT and the 3M jump are −∞ — our side
        // never bids them, the auction is unreachable, and no hand can replay
        // it.  Unreachable, not infeasible: nothing to delete.  Keep both as
        // the worked example of that false positive.
        (
            "#3 1D - 1S - 1NT - 2NT (unreachable under XYZ)",
            key(&[
                bid(1, Strain::Diamonds),
                bid(1, Strain::Spades),
                bid(1, Strain::Notrump),
                bid(2, Strain::Notrump),
            ]),
        ),
        (
            "#4 1D - 1S - 1NT - 2C - 3S (unreachable under XYZ)",
            key(&[
                bid(1, Strain::Diamonds),
                bid(1, Strain::Spades),
                bid(1, Strain::Notrump),
                bid(2, Strain::Clubs),
                bid(3, Strain::Spades),
            ]),
        ),
        (
            "#5 2S - 2NT - 3S (asker_after_max_major)",
            key(&[
                bid(2, Strain::Spades),
                bid(2, Strain::Notrump),
                bid(3, Strain::Spades),
            ]),
        ),
        (
            "#6 2C - 2D - 2S - 3S (opener_after_spades_raise)",
            key(&[
                bid(2, Strain::Clubs),
                bid(2, Strain::Diamonds),
                bid(2, Strain::Spades),
                bid(3, Strain::Spades),
            ]),
        ),
        (
            "#7 1NT - 2NT - 3C - 3D (pass_out)",
            key(&[
                bid(1, Strain::Notrump),
                bid(2, Strain::Notrump),
                bid(3, Strain::Clubs),
                bid(3, Strain::Diamonds),
            ]),
        ),
    ];

    const ARMS: [&str; 4] = ["range", "relaxed", "strict", "full"];
    let args: Vec<String> = std::env::args().collect();
    let trace = (args.get(1).map(String::as_str) == Some("--trace")).then(|| args[2].as_str());
    for (label, auction) in auctions {
        let inferences = policy.infer(vul, auction);
        let replay = Replay::new(&policy, actor, AbsoluteVulnerability::NONE, auction);
        let mut rng = StdRng::seed_from_u64(42);
        let seeds = 5;
        if let Some(wanted) = trace {
            if !label.contains(wanted) {
                continue;
            }
            let mut misses = std::collections::BTreeMap::<(usize, String), usize>::new();
            let (mut worlds, mut reproduced) = (0usize, 0usize);
            for _ in 0..seeds {
                let hand = full_deal(&mut rng)[actor];
                let (deals, _) = draw(hand, actor, &mut rng, n, |deal| {
                    within_ranges(deal, actor, &inferences) && replay.margin(deal, 0.0)
                });
                for deal in &deals {
                    worlds += 1;
                    let missed = replay.misses(deal);
                    reproduced += usize::from(missed.is_empty());
                    for (index, call) in missed {
                        *misses.entry((index, call.to_string())).or_default() += 1;
                    }
                }
            }
            println!("{label}: {worlds} strict worlds, {reproduced} the full bidder reproduces");
            for ((index, call), count) in misses {
                let abstains = replay.abstentions().any(|step| step == (index, true));
                println!(
                    "  call #{} {}{}: the bidder calls {call} on {count} worlds",
                    index + 1,
                    auction[index],
                    if abstains { " (relaxed abstains)" } else { "" }
                );
            }
            continue;
        }
        let mut kept = [0usize; 4];
        let mut time = [Duration::ZERO; 4];
        for _ in 0..seeds {
            let hand = full_deal(&mut rng)[actor];
            for arm in 0..4 {
                let start = Instant::now();
                kept[arm] += match arm {
                    0 => sample_layouts(hand, actor, &inferences, &mut rng, n).len(),
                    1 => draw(hand, actor, &mut rng, n, |deal| {
                        within_ranges(deal, actor, &inferences)
                            && replay.margin(deal, RELAXED_MARGIN)
                    })
                    .0
                    .len(),
                    2 => sample_layouts_replay(
                        hand,
                        actor,
                        &policy,
                        vul,
                        auction,
                        &inferences,
                        &mut rng,
                        n,
                    )
                    .len(),
                    _ => draw(hand, actor, &mut rng, n, |deal| replay.full(deal))
                        .0
                        .len(),
                };
                time[arm] += start.elapsed();
            }
        }
        // Cost per *kept* world — what a weighted dealer (Phase 1c) would cut.
        let cells: Vec<String> = (0..4)
            .map(|arm| {
                let per = if kept[arm] == 0 {
                    f64::INFINITY
                } else {
                    time[arm].as_secs_f64() * 1e6 / kept[arm] as f64
                };
                format!(
                    "{} {:5.1}% {per:9.0}µs",
                    ARMS[arm],
                    100.0 * kept[arm] as f64 / (seeds * n) as f64
                )
            })
            .collect();
        println!("{label:40}  {}", cells.join("   "));
    }
}
