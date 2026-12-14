//! Muiderberg `2♥`/`2♠`, through `strawberry()`

use crate::bidding::agreements::Agreements;
use crate::bidding::inference::Relative;
use crate::bidding::strawberry::strawberry_book;
use crate::bidding::{Bidder, Partnership};
use contract_bridge::auction::{Call, RelativeVulnerability};
use contract_bridge::{Bid, Strain, Suit};

const P: Call = Call::Pass;
const X: Call = Call::Double;

fn bid(level: u8, strain: impl Into<Strain>) -> Call {
    Call::Bid(Bid::new(level, strain.into()))
}

fn bound() -> Partnership {
    strawberry_book(&Agreements::default()).bind()
}

/// The best call for `hand` after `auction`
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

/// Five in the major, a four-card minor and 4–10 open `2M` in three seats.
#[test]
fn the_opening() {
    let ours = bound();
    let opens = |hand| best(&ours, &[], hand);
    assert_eq!(opens("KQ432.2.K432.432"), bid(2, Suit::Spades));
    assert_eq!(opens("32.KJ432.2.Q5432"), bid(2, Suit::Hearts));
    assert_eq!(
        best(&ours, &[P, P], "32.KJ432.2.Q5432"),
        bid(2, Suit::Hearts)
    );
    // No four-card minor, six cards, an opening bid, fourth seat.
    assert_eq!(opens("KQ432.432.K32.32"), P);
    assert_eq!(opens("KQ5432.2.K432.32"), bid(2, Suit::Diamonds));
    assert_eq!(opens("AQ432.2.KQ432.32"), bid(1, Suit::Spades));
    assert_eq!(best(&ours, &[P, P, P], "KQ432.2.K432.432"), P);
}

/// Responder's table over each major.
#[test]
fn the_responses() {
    let ours = bound();
    let hearts = |hand| best(&ours, &[bid(2, Suit::Hearts), P], hand);
    let spades = |hand| best(&ours, &[bid(2, Suit::Spades), P], hand);
    // The ask on 13 without three trumps; the raise with them.
    assert_eq!(hearts("AK32.K2.AQ32.432"), bid(2, Strain::Notrump));
    assert_eq!(hearts("AK32.K32.A432.32"), bid(3, Suit::Diamonds));
    assert_eq!(spades("K32.AK32.A432.32"), bid(3, Suit::Hearts));
    // The transfer: six hearts and an invitation, five and a game force.
    assert_eq!(spades("2.AKJ432.AJ2.432"), bid(3, Suit::Diamonds));
    assert_eq!(spades("32.AKJ32.AK2.A32"), bid(3, Suit::Diamonds));
    // Preemptive on four, to play on five, natural spades, pass or correct.
    assert_eq!(hearts("32.Q432.K432.432"), bid(3, Suit::Hearts));
    assert_eq!(hearts("2.Q5432.K432.432"), bid(4, Suit::Hearts));
    assert_eq!(hearts("KJ5432.2.K32.432"), bid(2, Suit::Spades));
    assert_eq!(spades("2.K5432.Q32.5432"), bid(3, Suit::Clubs));
    assert_eq!(spades("32.K432.Q32.5432"), P);
}

/// Opener's six replies to the ask.
#[test]
fn the_replies() {
    let ours = bound();
    let asked = [bid(2, Suit::Spades), P, bid(2, Strain::Notrump), P];
    let replies = |hand| best(&ours, &asked, hand);
    assert_eq!(replies("KJ432.2.432.Q432"), bid(3, Suit::Clubs));
    assert_eq!(replies("KJ432.2.Q432.432"), bid(3, Suit::Diamonds));
    assert_eq!(replies("KQ432.2.432.KJ32"), bid(3, Suit::Hearts));
    assert_eq!(replies("KQ432.2.KJ32.432"), bid(3, Suit::Spades));
    assert_eq!(replies("KQ432.2.KJ432.32"), bid(3, Strain::Notrump));
    assert_eq!(replies("KQ432.2.32.KJ432"), bid(4, Suit::Clubs));
}

/// The asker places the contract.
#[test]
fn over_the_replies() {
    let ours = bound();
    let asked = |reply| {
        vec![
            bid(2, Suit::Spades),
            P,
            bid(2, Strain::Notrump),
            P,
            reply,
            P,
        ]
    };
    // Over a minimum: game on 17, the minor on three, the major on two.
    let clubs = asked(bid(3, Suit::Clubs));
    assert_eq!(
        best(&ours, &clubs, "A2.AK32.AQ32.432"),
        bid(3, Strain::Notrump)
    );
    assert_eq!(best(&ours, &clubs, "A2.AK32.Q432.432"), P);
    assert_eq!(
        best(&ours, &clubs, "A2.AK432.Q432.32"),
        bid(3, Suit::Spades)
    );
    // Over a maximum: the major on an unbalanced doubleton, else `3NT`.
    let maximum = asked(bid(3, Suit::Hearts));
    assert_eq!(
        best(&ours, &maximum, "A2.AK32.Q432.432"),
        bid(3, Strain::Notrump)
    );
    assert_eq!(
        best(&ours, &maximum, "A2.AK432.Q5432.2"),
        bid(4, Suit::Spades)
    );
    assert_eq!(
        best(&ours, &asked(bid(3, Strain::Notrump)), "A2.AK32.Q432.432"),
        P
    );
    assert_eq!(
        best(&ours, &asked(bid(4, Suit::Clubs)), "2.AK432.A432.Q32"),
        bid(5, Suit::Clubs)
    );
}

/// The raise, the transfer and the pass-or-correct below them.
#[test]
fn the_continuations() {
    let ours = bound();
    let raised = [bid(2, Suit::Hearts), P, bid(3, Suit::Diamonds), P];
    assert_eq!(
        best(&ours, &raised, "2.KQ432.KJ32.432"),
        bid(4, Suit::Hearts)
    );
    assert_eq!(
        best(&ours, &raised, "2.KJ432.Q432.432"),
        bid(3, Suit::Hearts)
    );
    let transferred = [bid(2, Suit::Spades), P, bid(3, Suit::Diamonds), P];
    assert_eq!(
        best(&ours, &transferred, "KQ432.32.KJ32.32"),
        bid(4, Suit::Hearts)
    );
    assert_eq!(
        best(&ours, &transferred, "KJ432.2.Q432.432"),
        bid(3, Suit::Hearts)
    );
    let completed = [&transferred[..], &[bid(3, Suit::Hearts), P]].concat();
    assert_eq!(best(&ours, &completed, "2.AKJ432.AJ2.432"), P);
    assert_eq!(
        best(&ours, &completed, "32.AKJ32.AK2.A32"),
        bid(3, Strain::Notrump)
    );
    let asked = [bid(2, Suit::Spades), P, bid(3, Suit::Clubs), P];
    assert_eq!(
        best(&ours, &asked, "KJ432.2.Q432.432"),
        bid(3, Suit::Diamonds)
    );
    assert_eq!(best(&ours, &asked, "KJ432.2.432.Q432"), P);
}

/// Their double: the redouble on values without a fit, else systems on.
#[test]
fn over_their_double() {
    let ours = bound();
    let doubled = [bid(2, Suit::Hearts), X];
    assert_eq!(best(&ours, &doubled, "AK32.K2.AQ32.432"), Call::Redouble);
    assert_eq!(
        best(&ours, &doubled, "AK32.K32.A432.32"),
        bid(3, Suit::Diamonds)
    );
    assert_eq!(
        best(&ours, &doubled, "32.Q432.K432.432"),
        bid(3, Suit::Hearts)
    );
    // The ask doubled is still answered.
    let asked = [bid(2, Suit::Spades), P, bid(2, Strain::Notrump), X];
    assert_eq!(
        best(&ours, &asked, "KQ432.2.432.KJ32"),
        bid(3, Suit::Hearts)
    );
}

/// The opening reads as exactly five; the artificial calls never read as
/// the suit they name.
#[test]
fn the_calls_read_as_what_they_show() {
    let ours = bound();
    let partner = |auction: &[Call], suit| {
        ours.infer(RelativeVulnerability::NONE, auction)
            .get(Relative::Partner)
            .length(suit)
    };
    let opened = [bid(2, Suit::Spades), P];
    let spades = partner(&opened, Suit::Spades);
    assert_eq!((spades.min, spades.max), (5, 5));
    // The raise shows spades, the transfer hearts, neither the suit named.
    let raised = [bid(2, Suit::Spades), P, bid(3, Suit::Hearts), P];
    assert!(partner(&raised, Suit::Spades).min >= 3);
    assert_eq!(partner(&raised, Suit::Hearts).min, 0);
    let transferred = [bid(2, Suit::Spades), P, bid(3, Suit::Diamonds), P];
    assert!(partner(&transferred, Suit::Hearts).min >= 5);
    assert_eq!(partner(&transferred, Suit::Diamonds).min, 0);
    // The maximum reply in hearts shows clubs.
    let replied = [
        bid(2, Suit::Spades),
        P,
        bid(2, Strain::Notrump),
        P,
        bid(3, Suit::Hearts),
        P,
    ];
    assert_eq!(partner(&replied, Suit::Clubs).min, 4);
    assert_eq!(partner(&replied, Suit::Hearts).min, 0);
}
