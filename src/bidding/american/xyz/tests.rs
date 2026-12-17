use super::*;
use crate::bidding::american::{american, american_instinct};
use crate::bidding::array::Logits;
use crate::bidding::{Bidder, Partnership};
use contract_bridge::auction::{Auction, RelativeVulnerability};

const NONE: RelativeVulnerability = RelativeVulnerability::NONE;
const BOTH: RelativeVulnerability = RelativeVulnerability::ALL;

/// The default agreements with `xyz_minor_slam` as given
fn agreements(on: bool) -> Agreements {
    let mut agreements = Agreements::default();
    agreements.rebid.xyz_minor_slam = on;
    agreements
}

/// A house-notation auction: `-` is a pass, their calls are parenthesized
fn calls(text: &str) -> Vec<Call> {
    text.split_whitespace()
        .map(|word| match word.trim_matches(['(', ')']) {
            "-" => Call::Pass,
            call => call.parse().expect("valid call"),
        })
        .collect()
}

fn logits(side: &Partnership, vul: RelativeVulnerability, auction: &str, hand: &str) -> Logits {
    side.classify(hand.parse().expect("valid test hand"), vul, &calls(auction))
        .expect("a decision")
}

/// The call production selects for the hand
fn chosen(side: &Partnership, vul: RelativeVulnerability, auction: &str, hand: &str) -> Call {
    let mut built = Auction::new();
    for call in calls(auction) {
        built.push(call);
    }
    crate::bidding::table::select_legal_call(Some(logits(side, vul, auction, hand)), &built)
}

/// Both arms of the system, knob off and on
fn arms() -> [(Partnership, Partnership); 2] {
    let [off, on] = [agreements(false), agreements(true)];
    [
        (american(&off).bind(), american(&on).bind()),
        (
            american_instinct(&off).bind(),
            american_instinct(&on).bind(),
        ),
    ]
}

#[test]
fn xyz_minor_slam_places_the_slam() {
    assert!(!Agreements::default().rebid.xyz_minor_slam);
    let rows = [
        // A: `2NT` over the `1NT` rebid.
        (
            NONE,
            "1♣ - 1♠ - 1NT - 2♦ - 2NT -",
            "KQJ3.AT2.8.KQJ63",
            "3NT",
            "6♣",
        ),
        (
            BOTH,
            "- 1♦ - 1♠ - 1NT - 2♦ - 2NT -",
            "KQJ8.J2.AKJT.A43",
            "6NT",
            "6♦",
        ),
        (
            BOTH,
            "1♣ - 1♠ - 1NT - 2♦ - 2NT -",
            "AQJ85.43.KQ.KQJ2",
            "3NT",
            "6♣",
        ),
        // B: the raise of a four-card major.
        (
            BOTH,
            "1♦ - 1♠ - 1NT - 2♦ - 2♠ -",
            "QT63..AK987.AQ93",
            "3NT",
            "6♦",
        ),
        (
            BOTH,
            "1♦ - 1♥ - 1NT - 2♦ - 2♥ -",
            "AKJ.AQT4.KJ987.7",
            "3NT",
            "6♦",
        ),
        // C: `2NT` over the `1♠` rebid.
        (
            BOTH,
            "1♦ - 1♥ - 1♠ - 2♦ - 2NT -",
            "Q.AKT94.Q9654.A9",
            "3NT",
            "6♦",
        ),
        (
            BOTH,
            "1♣ - 1♥ - 1♠ - 2♦ - 2NT -",
            "AQ8.A974.9.KQJ86",
            "3NT",
            "6♣",
        ),
    ];
    for (off, on) in arms() {
        for (vul, auction, hand, before, after) in rows {
            assert_eq!(
                chosen(&off, vul, auction, hand),
                calls(before)[0],
                "{auction} {hand}"
            );
            assert_eq!(
                chosen(&on, vul, auction, hand),
                calls(after)[0],
                "{auction} {hand}"
            );
        }
    }
}

#[test]
fn xyz_minor_slam_leaves_the_rest_to_the_floor() {
    let rows = [
        // 15 points.
        ("1♦ - 1♠ - 1NT - 2♦ - 2NT -", "K853.KQ4.AQJ2.95", "3NT"),
        // One keycard.
        ("1♦ - 1♠ - 1NT - 2♦ - 2NT -", "KQJ5.KQJ.KQJ52.4", "3NT"),
        // The raise over `1♣` can hold three clubs.
        ("1♣ - 1♠ - 1NT - 2♦ - 2♠ -", "AK85.Q3.K5.AQT72", "3NT"),
        // A known 5-3 spade fit.
        ("1♦ - 1♠ - 1NT - 2♦ - 2♠ -", "AQ852.3.AKJ7.A93", "4NT"),
        // Over the cap.
        ("1♦ - 1♠ - 1NT - 2♦ - 2NT -", "AKQ5.K4.AKJ7.A93", "7NT"),
        // A diamond response.
        ("1♣ - 1♦ - 1NT - 2♦ - 2NT -", "AQ5.K4.AKJ7.AQ93", "7NT"),
        // The `3♥` row of `unbalanced_1nt_rebid`.
        ("1♣ - 1♠ - 1NT - 2♦ - 2NT -", "A8652.A983..AKT4", "3♥"),
        // A known 4-4 spade fit.
        ("- 1♣ - 1♥ - 1♠ - 2♦ - 2NT -", "KJ62.QT95.A.AKJ8", "6♠"),
    ];
    for (off, on) in arms() {
        for (auction, hand, call) in rows {
            assert_eq!(
                chosen(&off, BOTH, auction, hand),
                calls(call)[0],
                "{auction} {hand}"
            );
            assert_eq!(
                chosen(&on, BOTH, auction, hand),
                calls(call)[0],
                "{auction} {hand}"
            );
        }
    }
}

#[test]
fn opener_passes_the_xyz_minor_slam() {
    let rows = [
        ("1♦ - 1♠ - 1NT - 2♦ - 2NT - 6♦ -", "K7.T73.A432.KQ53"),
        ("1♦ - 1♠ - 1NT - 2♦ - 2NT - 6♦ -", "K7.T73.AKQ432.A5"),
        ("1♦ - 1♠ - 1NT - 2♦ - 2NT - 6♦ (X)", "K7.T73.A432.KQ53"),
        ("1♦ - 1♠ - 1NT - 2♦ - 2♠ - 6♦ -", "KT7.73.A432.KQ53"),
        ("1♦ - 1♥ - 1♠ - 2♦ - 2NT - 6♦ -", "AQ75.73.A9432.K5"),
    ];
    for (_, on) in arms() {
        for vul in [NONE, BOTH] {
            for (auction, hand) in rows {
                assert_eq!(
                    chosen(&on, vul, auction, hand),
                    Call::Pass,
                    "{auction} {hand}"
                );
            }
        }
    }
}

/// Any call of theirs, stripped by a rebase or not, leaves the logits alone
///
/// The first seven ride the systems-on rebase onto a guarded key, so they fail
/// without the guard's `undisturbed`.
#[test]
fn xyz_minor_slam_refuses_a_contested_auction() {
    let rows = [
        ("1♣ (X) 1♥ - 1NT - 2♦ - 2NT -", "AT2.KQJ3.8.KQJ63"),
        ("1♦ (X) 1♥ - 1NT - 2♦ - 2NT -", "AT2.KQJ3.KQJ63.8"),
        ("1♦ (X) 1♥ - 1NT - 2♦ - 2♥ -", "AKJ.AQT4.KJ987.7"),
        ("1♦ (X) 1♠ - 1NT - 2♦ - 2♠ -", "QT63..AK987.AQ93"),
        ("1♣ (X) 1♥ - 1♠ - 2♦ - 2NT -", "AQ8.A974.9.KQJ86"),
        ("1♦ (X) 1♥ - 1♠ - 2♦ - 2NT -", "Q.AKT94.Q9654.A9"),
        ("1♦ (X) 1♠ - 1NT - 2♦ - 2NT -", "KQJ8.J2.AKJT.A43"),
        ("1♦ - 1♠ (X) 1NT - 2♦ - 2NT -", "KQJ8.J2.AKJT.A43"),
        ("1♦ - 1♠ - 1NT - 2♦ (X) 2NT -", "KQJ8.J2.AKJT.A43"),
        ("1♦ - 1♠ - 1NT - 2♦ - 2NT (X)", "KQJ8.J2.AKJT.A43"),
    ];
    for (off, on) in arms() {
        for (auction, hand) in rows {
            assert_eq!(
                logits(&off, BOTH, auction, hand),
                logits(&on, BOTH, auction, hand),
                "{auction}"
            );
        }
    }
}

/// `row_package_invariants` runs the default agreements and never sees these
/// rows
#[test]
fn xyz_minor_slam_package_invariants() {
    crate::bidding::rows::assert_package_invariants(&agreements(true), &[package()]);
}

/// Off authors nothing; on adds the eight keys; New Minor Forcing takes back
/// the six under a `1NT` rebid
#[test]
fn xyz_minor_slam_authors_eight_keys() {
    let count = |agreements: &Agreements| (package().entries)(agreements).len();
    assert_eq!(count(&agreements(true)), count(&agreements(false)) + 8);
    let mut nmf = [agreements(false), agreements(true)];
    for side in &mut nmf {
        side.rebid.new_minor_forcing = true;
    }
    assert_eq!(count(&nmf[1]), count(&nmf[0]) + 2);
}

/// Their double never turns the game force into a Pass
///
/// The systems-on rebase strips the double, so an exact `3♥` node would read
/// its rejection as a Pass.  No hand of ours gets here by the default book:
/// over the double, 10+ HCP redoubles or raises, so `1♠` is never worth the
/// force.
#[test]
fn the_game_force_survives_their_double() {
    let rows = [
        ("1♦ (X) 1♠ - 1NT - 2♦ - 2NT -", "KQJ9652.2.KJ52.2"),
        ("1♣ (X) 1♠ - 1NT - 2♦ - 2NT -", "AQT9652.2.2.Q952"),
        ("1♦ (X) 1♠ - 1NT - 2♦ - 2NT -", "KQJ8.J2.AKJT.A43"),
        ("1♣ (X) 1♠ - 1NT - 2♦ - 2NT -", "KQJ3.AT2.8.KQJ63"),
    ];
    for (off, _) in arms() {
        for vul in [NONE, BOTH] {
            for (auction, hand) in rows {
                let call = chosen(&off, vul, auction, hand);
                assert_ne!(call, Call::Pass, "{auction} {hand}");
            }
        }
    }
}
