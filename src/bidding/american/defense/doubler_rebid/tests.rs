use super::super::tests::best_call_with;
use super::*;
use crate::bidding::agreements::Agreements;
use contract_bridge::auction::Call;

/// The seam's whole point: a hand too strong for a natural overcall doubles
/// first and names the suit next.  Over `(1♥) X - 1♠ -` an 18-HCP club
/// one-suiter rebids `2♣`; a bare minimum passes.
#[test]
fn strong_one_suiter_names_its_suit() {
    let mut on = Agreements::default();
    on.defense.defensive_seam_split = true;
    let auction = [
        call(1, Strain::Hearts),
        Call::Double,
        Call::Pass,
        call(1, Strain::Spades),
        Call::Pass,
    ];

    // 2♠-2♥-3♦-6♣, 18 HCP — nothing else describes it.
    let (strong, _) = best_call_with(&on, &auction, "AQ.K4.AQ7.AJT962");
    assert_eq!(strong, call(2, Strain::Clubs), "18 shows the club suit");

    // 3♠-1♥-4♦-5♣, 12 HCP — a bare takeout minimum.
    let (minimum, _) = best_call_with(&on, &auction, "Q52.4.KJ87.KJ862");
    assert_eq!(minimum, Call::Pass, "a minimum double has nothing to add");
}

/// The knob gates the whole package: with it off the node is unauthored and the
/// floor answers, so the two arms must differ somewhere.
#[test]
fn the_package_is_gated() {
    let off = Agreements::default();
    assert!(
        !(doubler_rebid_package().gate)(&off),
        "the package is off by default"
    );
    let mut on = Agreements::default();
    on.defense.defensive_seam_split = true;
    assert!((doubler_rebid_package().gate)(&on), "the knob turns it on");
    assert!(
        !(doubler_rebid_package().entries)(&on).is_empty(),
        "the package authors rows when on"
    );
}

/// Advancer forced to the **two** level costs the doubler a level of room, so
/// every floor rises by two: the 15-count that would rebid over a one-level
/// advance passes over a two-level one.
#[test]
fn the_two_level_advance_raises_every_floor() {
    let mut on = Agreements::default();
    on.defense.defensive_seam_split = true;
    // 2♠-6♥-3♦-2♣, 15 HCP.
    let hand = "K5.AQJ862.K87.Q2";

    let over_1c = [
        call(1, Strain::Clubs),
        Call::Double,
        Call::Pass,
        call(1, Strain::Spades),
        Call::Pass,
    ];
    let (cheap, _) = best_call_with(&on, &over_1c, hand);
    assert_eq!(
        cheap,
        call(2, Strain::Hearts),
        "15 bids over a 1-level advance"
    );

    let over_1s = [
        call(1, Strain::Spades),
        Call::Double,
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Pass,
    ];
    let (dear, _) = best_call_with(&on, &over_1s, hand);
    assert_eq!(
        dear,
        Call::Pass,
        "the same 15 passes over a 2-level advance"
    );
}

/// The cue is artificial, so advancer never passes it: a bust rebids its suit,
/// five cards and values jump.  Over a two-level advance in a minor there is
/// no jump, only the rebid.
#[test]
fn advancer_answers_the_cue() {
    let mut on = Agreements::default();
    on.defense.defensive_seam_split = true;
    let auction = [
        call(1, Strain::Clubs),
        Call::Double,
        Call::Pass,
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Pass,
    ];

    // 5♠-3♥-3♦-2♣, 1 HCP.
    let (bust, floor) = best_call_with(&on, &auction, "J8643.752.J42.83");
    assert_eq!(bust, call(2, Strain::Spades), "a bust rebids its suit");
    assert!(!floor, "the book answers, not the floor");

    // 5♠-3♥-3♦-2♣, 6 HCP.
    let (values, _) = best_call_with(&on, &auction, "Q8643.K52.J42.83");
    assert_eq!(values, call(3, Strain::Spades), "five cards and 6 jump");

    // 4♠-3♥-3♦-3♣, 6 HCP: no fifth spade, so only the rebid.
    let (four, _) = best_call_with(&on, &auction, "Q864.K52.J42.983");
    assert_eq!(four, call(2, Strain::Spades), "four cards rebid");

    // Their double of the cue changes nothing.
    let mut doubled = auction;
    doubled[6] = Call::Double;
    let (still, floor) = best_call_with(&on, &doubled, "J8643.752.J42.83");
    assert_eq!(
        still,
        call(2, Strain::Spades),
        "the doubled cue is answered"
    );
    assert!(!floor, "the book answers the doubled cue too");

    let minor = [
        call(1, Strain::Spades),
        Call::Double,
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
    ];
    // 2♠-3♥-3♦-5♣, 6 HCP.
    let (rebid, _) = best_call_with(&on, &minor, "83.K52.J42.Q8643");
    assert_eq!(rebid, call(3, Strain::Clubs), "no jump to four of a minor");
}
