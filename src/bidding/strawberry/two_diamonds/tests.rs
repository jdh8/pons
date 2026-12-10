//! The Multi `2♦` and the page's `2NT` table, through `strawberry()`

use crate::bidding::agreements::Agreements;
use crate::bidding::inference::Relative;
use crate::bidding::strawberry::strawberry;
use crate::bidding::{Bidder, Partnership};
use contract_bridge::auction::{Call, RelativeVulnerability};
use contract_bridge::{Bid, Strain, Suit};

const P: Call = Call::Pass;
const X: Call = Call::Double;

fn bid(level: u8, strain: impl Into<Strain>) -> Call {
    Call::Bid(Bid::new(level, strain.into()))
}

fn bound() -> Partnership {
    strawberry(&Agreements::default()).bind()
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

/// `2♦ - 2NT -`, then `tail`
fn asked(tail: &[Call]) -> Vec<Call> {
    [
        &[bid(2, Suit::Diamonds), P, bid(2, Strain::Notrump), P][..],
        tail,
    ]
    .concat()
}

#[test]
fn row_package_invariants() {
    crate::bidding::rows::assert_package_invariants(&Agreements::default(), &[super::package()]);
}

/// Six cards in a major and 4–10 open the Multi in the first three seats.
#[test]
fn the_opening() {
    let ours = bound();
    let opens = |hand| best(&ours, &[], hand);
    assert_eq!(opens("KQ5432.2.432.432"), bid(2, Suit::Diamonds));
    assert_eq!(opens("2.KJ5432.Q32.432"), bid(2, Suit::Diamonds));
    assert_eq!(
        best(&ours, &[P, P], "2.KJ5432.Q32.432"),
        bid(2, Suit::Diamonds)
    );
    // A hand worth `1M` opens it; seven cards preempt; diamonds pass.
    assert_eq!(opens("AQ5432.K2.Q32.32"), bid(1, Suit::Spades));
    assert_eq!(opens("2.KJ65432.Q3.432"), bid(3, Suit::Hearts));
    assert_eq!(opens("432.32.KJ5432.32"), P);
    // Not in fourth seat.
    assert_eq!(best(&ours, &[P, P, P], "KQ5432.2.432.432"), P);
}

/// Opener's five replies: the minimum below its major, the maximum in the
/// other major, `3NT` on the solid suit.
#[test]
fn the_replies() {
    let ours = bound();
    let replies = |hand| best(&ours, &asked(&[]), hand);
    assert_eq!(replies("2.KJ5432.Q32.432"), bid(3, Suit::Clubs));
    assert_eq!(replies("KQ5432.2.K32.432"), bid(3, Suit::Diamonds));
    assert_eq!(replies("KQJ432.2.K32.432"), bid(3, Suit::Hearts));
    assert_eq!(replies("2.AQJ432.Q32.432"), bid(3, Suit::Spades));
    assert_eq!(replies("2.AKQ432.432.432"), bid(3, Strain::Notrump));
    assert_eq!(replies("AKQ432.2.432.432"), bid(3, Strain::Notrump));
}

/// Over a minimum: game on 17, the relay on 14–16, else the sign-off; a
/// singleton signs off.
#[test]
fn over_a_minimum() {
    let ours = bound();
    let hearts = asked(&[bid(3, Suit::Clubs), P]);
    assert_eq!(
        best(&ours, &hearts, "AK32.K2.AQ32.Q32"),
        bid(4, Suit::Hearts)
    );
    assert_eq!(
        best(&ours, &hearts, "AK32.32.KQ32.Q32"),
        bid(3, Suit::Diamonds)
    );
    assert_eq!(
        best(&ours, &hearts, "AK32.32.KQ32.J32"),
        bid(3, Suit::Hearts)
    );
    assert_eq!(
        best(&ours, &hearts, "AK32.2.KQ32.KJ32"),
        bid(3, Suit::Hearts)
    );
    let spades = asked(&[bid(3, Suit::Diamonds), P]);
    assert_eq!(
        best(&ours, &spades, "32.AK32.KQ32.Q32"),
        bid(3, Suit::Hearts)
    );
    assert_eq!(
        best(&ours, &spades, "32.AK32.KQ32.J32"),
        bid(3, Suit::Spades)
    );
    assert_eq!(
        best(&ours, &spades, "K2.AK32.AQ32.Q32"),
        bid(4, Suit::Spades)
    );
}

/// Opener accepts the relay's invitation on 7–8 and declines on 4–6; both
/// contracts are then passed.
#[test]
fn the_relay() {
    let ours = bound();
    let hearts = asked(&[bid(3, Suit::Clubs), P, bid(3, Suit::Diamonds), P]);
    assert_eq!(
        best(&ours, &hearts, "2.KJ5432.Q32.432"),
        bid(3, Suit::Hearts)
    );
    assert_eq!(
        best(&ours, &hearts, "2.KJ5432.K32.J32"),
        bid(4, Suit::Hearts)
    );
    let spades = asked(&[bid(3, Suit::Diamonds), P, bid(3, Suit::Hearts), P]);
    assert_eq!(
        best(&ours, &spades, "KJ5432.2.Q32.432"),
        bid(3, Suit::Spades)
    );
    assert_eq!(
        best(&ours, &spades, "KQ5432.2.K32.432"),
        bid(4, Suit::Spades)
    );
    for answer in [bid(3, Suit::Hearts), bid(4, Suit::Hearts)] {
        let placed = [&hearts[..], &[answer, P]].concat();
        assert_eq!(best(&ours, &placed, "AK32.32.KQ32.Q32"), P);
    }
    // Opener passes the sign-off, a maximum for his reply included.
    let signed_off = asked(&[bid(3, Suit::Clubs), P, bid(3, Suit::Hearts), P]);
    assert_eq!(best(&ours, &signed_off, "2.KJ5432.K32.J32"), P);
}

/// The game-forcing replies show the other major: responder bids game in
/// it on a doubleton and `3NT` without one.
#[test]
fn over_a_maximum() {
    let ours = bound();
    let spades = asked(&[bid(3, Suit::Hearts), P]);
    assert_eq!(
        best(&ours, &spades, "32.AK32.KQ32.Q32"),
        bid(4, Suit::Spades)
    );
    assert_eq!(
        best(&ours, &spades, "2.AK432.KQ32.Q32"),
        bid(3, Strain::Notrump)
    );
    let hearts = asked(&[bid(3, Suit::Spades), P]);
    assert_eq!(
        best(&ours, &hearts, "AK32.32.KQ32.J32"),
        bid(4, Suit::Hearts)
    );
    // Opener passes either game.
    let game = [&spades[..], &[bid(3, Strain::Notrump), P]].concat();
    assert_eq!(best(&ours, &game, "KQJ432.2.K32.432"), P);
}

/// The solid `3NT!`: passed balanced, else `4♥!` to pass or correct.
#[test]
fn over_the_solid_suit() {
    let ours = bound();
    let solid = asked(&[bid(3, Strain::Notrump), P]);
    assert_eq!(best(&ours, &solid, "K32.32.KQ32.AJ32"), P);
    assert_eq!(
        best(&ours, &solid, "KJ32.2.KQ32.AJ32"),
        bid(4, Suit::Hearts)
    );
    let corrected = [&solid[..], &[bid(4, Suit::Hearts), P]].concat();
    assert_eq!(
        best(&ours, &corrected, "AKQ432.2.432.432"),
        bid(4, Suit::Spades)
    );
    assert_eq!(best(&ours, &corrected, "2.AKQ432.432.432"), P);
}

/// Their double of the opening, the ask, a reply or the relay leaves the
/// system on.
#[test]
fn their_double_leaves_the_system_on() {
    let ours = bound();
    let two = bid(2, Suit::Diamonds);
    let ask = bid(2, Strain::Notrump);
    assert_eq!(
        best(&ours, &[two, X, ask, P], "KQJ432.2.K32.432"),
        bid(3, Suit::Hearts)
    );
    assert_eq!(
        best(&ours, &[two, P, ask, X], "2.KJ5432.Q32.432"),
        bid(3, Suit::Clubs)
    );
    assert_eq!(
        best(
            &ours,
            &[two, P, ask, P, bid(3, Suit::Clubs), X],
            "AK32.32.KQ32.Q32"
        ),
        bid(3, Suit::Diamonds)
    );
    assert_eq!(
        best(
            &ours,
            &[
                two,
                P,
                ask,
                P,
                bid(3, Suit::Clubs),
                P,
                bid(3, Suit::Diamonds),
                X
            ],
            "2.KJ5432.K32.J32"
        ),
        bid(4, Suit::Hearts)
    );
    assert_eq!(
        best(
            &ours,
            &[two, P, ask, P, bid(3, Strain::Notrump), X],
            "KJ32.2.KQ32.AJ32"
        ),
        bid(4, Suit::Hearts)
    );
    assert_eq!(
        best(
            &ours,
            &[
                two,
                P,
                ask,
                P,
                bid(3, Strain::Notrump),
                P,
                bid(4, Suit::Hearts),
                X
            ],
            "AKQ432.2.432.432"
        ),
        bid(4, Suit::Spades)
    );
}

/// Over their overcall of the ask the replies are off: opener names his
/// major naturally on 7+ when the three level holds it, and else passes.
#[test]
fn their_overcall_of_the_ask() {
    let ours = bound();
    let over = |theirs: Suit, hand| {
        best(
            &ours,
            &[
                bid(2, Suit::Diamonds),
                P,
                bid(2, Strain::Notrump),
                bid(3, theirs),
            ],
            hand,
        )
    };
    assert_eq!(over(Suit::Clubs, "KQ5432.2.K32.432"), bid(3, Suit::Spades));
    assert_eq!(over(Suit::Clubs, "2.KJ5432.K32.J32"), bid(3, Suit::Hearts));
    assert_eq!(over(Suit::Clubs, "KJ5432.2.Q32.432"), P);
    assert_eq!(over(Suit::Hearts, "KQ5432.2.K32.432"), bid(3, Suit::Spades));
    assert_eq!(over(Suit::Hearts, "2.KJ5432.K32.J32"), P);
    assert_eq!(over(Suit::Spades, "2.KJ5432.K32.J32"), P);
}

/// Every reply reads as the major it shows, never as the suit it names.
#[test]
fn the_replies_read_as_the_major_shown() {
    let ours = bound();
    let partner = |auction: &[Call], suit| {
        ours.infer(RelativeVulnerability::NONE, auction)
            .get(Relative::Partner)
            .length(suit)
            .min
    };
    let opened = [bid(2, Suit::Diamonds), P];
    assert_eq!(partner(&opened, Suit::Diamonds), 0);
    for (reply, shown, named) in [
        (bid(3, Suit::Clubs), Suit::Hearts, Suit::Clubs),
        (bid(3, Suit::Diamonds), Suit::Spades, Suit::Diamonds),
        (bid(3, Suit::Hearts), Suit::Spades, Suit::Hearts),
        (bid(3, Suit::Spades), Suit::Hearts, Suit::Spades),
    ] {
        let auction = asked(&[reply, P]);
        assert!(partner(&auction, shown) >= 6, "{reply:?} shows {shown:?}");
        assert_eq!(partner(&auction, named), 0, "{reply:?} names {named:?}");
    }
    // The relay shows no length in the suit it names.
    let relay = asked(&[bid(3, Suit::Clubs), P, bid(3, Suit::Diamonds), P]);
    assert!(partner(&relay, Suit::Diamonds) < 4);
    // A minimum is capped below the game-forcing third.
    let minimum = ours
        .infer(
            RelativeVulnerability::NONE,
            &asked(&[bid(3, Suit::Clubs), P]),
        )
        .get(Relative::Partner)
        .strength
        .hcp
        .max;
    assert!(minimum <= 8, "a minimum reads to {minimum}");
}

/// One hand each, opponents silent: the Multi, the ask, the minimum, the
/// relay, the acceptance.
#[test]
fn a_whole_auction() {
    let ours = bound();
    let hands = ["2.KJ5432.K32.J32", "AK32.32.KQ32.Q32"];
    let mut auction = Vec::new();
    for turn in 0..10 {
        let call = best(&ours, &auction, hands[turn % 2]);
        auction.push(call);
        if call == P {
            break;
        }
        auction.push(P);
    }
    assert_eq!(
        auction,
        [
            bid(2, Suit::Diamonds),
            P,
            bid(2, Strain::Notrump),
            P,
            bid(3, Suit::Clubs),
            P,
            bid(3, Suit::Diamonds),
            P,
            bid(4, Suit::Hearts),
            P,
            P,
        ]
    );
}
