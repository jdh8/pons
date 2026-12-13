use crate::bidding::agreements::Agreements;
use crate::bidding::american;
use crate::bidding::strawberry::strawberry;
use crate::bidding::{Bidder, Partnership};
use contract_bridge::auction::{Call, RelativeVulnerability};
use contract_bridge::{Bid, Strain, Suit};

const P: Call = Call::Pass;

fn bid(level: u8, strain: impl Into<Strain>) -> Call {
    Call::Bid(Bid::new(level, strain.into()))
}

fn best(partnership: &Partnership, auction: &[Call], hand: &str) -> Call {
    let logits = partnership
        .classify(hand.parse().unwrap(), RelativeVulnerability::NONE, auction)
        .expect("a decision");
    (&logits.0)
        .into_iter()
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
        .map(|(call, _)| call)
        .unwrap()
}

#[test]
fn row_package_invariants() {
    crate::bidding::rows::assert_package_invariants(&Agreements::default(), &[super::package()]);
}

/// The Multi's own opening test, each `2♦` now the major itself.
#[test]
fn the_opening() {
    let ours = strawberry(&Agreements::default()).bind();
    let opens = |hand| best(&ours, &[], hand);
    assert_eq!(opens("KQ5432.2.432.432"), bid(2, Suit::Spades));
    assert_eq!(opens("2.KJ5432.Q32.432"), bid(2, Suit::Hearts));
    assert_eq!(
        best(&ours, &[P, P], "2.KJ5432.Q32.432"),
        bid(2, Suit::Hearts)
    );
    assert_eq!(opens("QJ5432.QJ5432.2."), bid(2, Suit::Spades));
    assert_eq!(opens("AQ5432.K2.Q32.32"), bid(1, Suit::Spades));
    assert_eq!(opens("2.KJ65432.Q3.432"), bid(3, Suit::Hearts));
    assert_eq!(opens("432.32.KJ5432.32"), P);
    assert_eq!(best(&ours, &[P, P, P], "KQ5432.2.432.432"), P);
}

/// The ladder, with the eleven-point 9-count a maximum.
#[test]
fn the_answers_and_the_placement() {
    let ours = strawberry(&Agreements::default()).bind();
    for passes in 0..=2 {
        let after = |tail: &[Call]| [&vec![P; passes][..], tail].concat();
        let asked = after(&[bid(2, Suit::Spades), P, bid(2, Strain::Notrump), P]);
        let answer = |hand| best(&ours, &asked, hand);
        assert_eq!(answer("Q65432.K2.432.32"), bid(3, Suit::Clubs));
        assert_eq!(answer("KQ5432.32.432.32"), bid(3, Suit::Diamonds));
        assert_eq!(answer("Q65432.2.AQ32.32"), bid(3, Suit::Hearts));
        assert_eq!(answer("KQ5432.2.KJ32.32"), bid(3, Suit::Spades));
        assert_eq!(answer("AKQ432.32.432.32"), bid(3, Strain::Notrump));
        let placed = |reply, hand| {
            let mut auction = asked.clone();
            auction.extend([reply, P]);
            best(&ours, &auction, hand)
        };
        let fifteen = "K2.AK32.K432.432";
        assert_eq!(placed(bid(3, Suit::Clubs), fifteen), bid(3, Suit::Spades));
        assert_eq!(placed(bid(3, Suit::Hearts), fifteen), bid(4, Suit::Spades));
    }
}

/// Undisturbed, the structure below the opening is the house weak two's.
/// Contested it is the floor's in both, and the net floor reads our opening's
/// band (4–10 HCP, not 5–10 points), so its judgement may differ: with the
/// house band in `openings` the contested auctions agreed too (2026-12-14).
#[test]
fn the_rest_is_the_house_weak_two() {
    let ours = strawberry(&Agreements::default()).bind();
    let house = american::american(&Agreements::default()).bind();
    for major in [Suit::Hearts, Suit::Spades] {
        let open = bid(2, major);
        for tail in [vec![open, P], vec![open, P, bid(3, Suit::Clubs), P]] {
            for hand in [
                "K32.Q32.AK432.32",
                "K2.K2.AKJ32.A432",
                "32.32.QJ432.A432",
                "K432.Q432.32.432",
                "2.2.AK432.AKQ432",
            ] {
                assert_eq!(
                    best(&ours, &tail, hand),
                    best(&house, &tail, hand),
                    "{tail:?} {hand}"
                );
            }
        }
    }
}
