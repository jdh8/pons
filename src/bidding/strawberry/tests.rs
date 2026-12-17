use super::*;
use crate::bidding::Bidder;
use crate::bidding::inference::Relative;
use contract_bridge::Suit;
use contract_bridge::auction::RelativeVulnerability;

const P: Call = Call::Pass;

fn bid(level: u8, strain: impl Into<Strain>) -> Call {
    Call::Bid(Bid::new(level, strain.into()))
}

/// The best call of `system` for `hand` after `auction`
fn best(system: &System, auction: &[Call], hand: &str) -> Call {
    let logits = system
        .bind()
        .classify(hand.parse().unwrap(), RelativeVulnerability::NONE, auction)
        .expect("a decision");
    (&logits.0)
        .into_iter()
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
        .map(|(call, _)| call)
        .unwrap()
}

/// Strawberry's call after an undisturbed `auction`
fn calls(auction: &[Call], hand: &str) -> Call {
    best(&strawberry(&Agreements::default()), auction, hand)
}

#[test]
fn row_package_invariants() {
    crate::bidding::rows::assert_package_invariants(
        &Agreements::default(),
        &[
            openings::package(),
            one_club::package(),
            competition::package(),
        ],
    );
}

/// The one-level partition, hand type by hand type.
#[test]
fn opening_partition() {
    let opens = |hand| calls(&[], hand);
    // The strong notrump, a five-card major included.
    assert_eq!(opens("AQ32.K53.QJ4.A92"), bid(1, Strain::Notrump));
    assert_eq!(opens("AKQ32.K32.K32.32"), bid(1, Strain::Notrump));
    // The weak notrump opens 1♣, four diamonds or not.
    assert_eq!(opens("KQ32.KJ32.K32.32"), bid(1, Suit::Clubs));
    assert_eq!(opens("KQ32.K2.KJ32.Q32"), bid(1, Suit::Clubs));
    // Five diamonds open 1♦ from 12; a balanced 11 passes.
    assert_eq!(opens("K32.A2.KJ432.Q32"), bid(1, Suit::Diamonds));
    assert_eq!(opens("K32.A2.Q5432.Q32"), P);
    // Four diamonds open 1♦ only unbalanced: 4=4=4=1, (31)45, 2=2=4=5.
    assert_eq!(opens("KQ32.KJ32.KJ32.2"), bid(1, Suit::Diamonds));
    assert_eq!(opens("K32.2.KJ32.AQ932"), bid(1, Suit::Diamonds));
    assert_eq!(opens("A2.32.KJ32.KQ432"), bid(1, Suit::Diamonds));
    // 4=4=1=4 and (40)45 open 1♣; so does 2=2=4=5 from 18.
    assert_eq!(opens("KQ32.KJ32.2.KJ32"), bid(1, Suit::Clubs));
    assert_eq!(opens("KQ32..KJ32.AJ932"), bid(1, Suit::Clubs));
    assert_eq!(opens("A2.K2.AKJ2.KQ432"), bid(1, Suit::Clubs));
    // A five-card major is 11–16: a balanced 11 opens, a 17+ hand opens 1♣.
    assert_eq!(opens("AKQ32.K32.432.32"), bid(1, Suit::Spades));
    assert_eq!(opens("KQ432.A2.432.Q32"), bid(1, Suit::Spades));
    assert_eq!(opens("AKQ32.AK2.K32.32"), bid(1, Suit::Clubs));
    // There is no strong 2♣ and no 2NT: the big hands open 1♣.
    assert_eq!(opens("AKQ2.KQ3.KJ3.432"), bid(1, Suit::Clubs));
    assert_eq!(opens("AKQ2.KQ3.KQ3.A32"), bid(1, Suit::Clubs));
    // 1♦ runs to 20; above it the hand is a 1♣.
    assert_eq!(opens("A2.K2.AKJ432.K32"), bid(1, Suit::Diamonds));
    assert_eq!(opens("AK.K2.AKJ432.KQ2"), bid(1, Suit::Clubs));
}

/// Third and fourth seat open a major on nine; a light 1♥ holds three spades.
#[test]
fn late_seat_majors() {
    let third = |hand| calls(&[P, P], hand);
    assert_eq!(calls(&[], "KQ432.K32.Q32.32"), P);
    assert_eq!(third("KQ432.K32.Q32.32"), bid(1, Suit::Spades));
    assert_eq!(third("Q32.KQ432.K32.32"), bid(1, Suit::Hearts));
    assert_eq!(third("32.KQ432.K32.Q32"), P);
}

/// Responder's first call over the Polish 1♣.
#[test]
fn responses() {
    let responds = |hand| calls(&[bid(1, Suit::Clubs), P], hand);
    // The negative: a bust, a no-major 8, a balanced 17.
    assert_eq!(responds("432.432.432.5432"), bid(1, Suit::Diamonds));
    assert_eq!(responds("K32.2.Q432.K5432"), bid(1, Suit::Diamonds));
    assert_eq!(responds("KQ2.A32.KQ32.K32"), bid(1, Suit::Diamonds));
    // Positive majors from 7, hearts first on 4-4, spades first on five.
    assert_eq!(responds("K32.KJ32.432.432"), bid(1, Suit::Hearts));
    assert_eq!(responds("KJ32.KJ32.32.432"), bid(1, Suit::Hearts));
    assert_eq!(responds("AQ432.KJ32.K2.32"), bid(1, Suit::Spades));
    // Reverse Flannery: five spades and four hearts, 6–9.
    assert_eq!(responds("KJ432.K432.32.32"), bid(2, Suit::Hearts));
    // The notrump ladder.
    assert_eq!(responds("K32.Q32.K432.J32"), bid(1, Strain::Notrump));
    assert_eq!(responds("K32.Q32.KJ32.Q32"), bid(2, Strain::Notrump));
    // The swapped game forces: 2♣ shows diamonds, 2♦ clubs.
    assert_eq!(responds("K32.A2.KQ432.432"), bid(2, Suit::Clubs));
    assert_eq!(responds("K32.A2.432.KQ432"), bid(2, Suit::Diamonds));
    // The balanced game forces.
    assert_eq!(responds("K32.A32.KQ32.432"), bid(3, Strain::Notrump));
    assert_eq!(responds("K32.A2.KQ32.5432"), bid(3, Suit::Diamonds));
    // The invitations and the preempt.
    assert_eq!(responds("32.K2.KQJ432.432"), bid(2, Suit::Spades));
    assert_eq!(responds("32.K2.432.KQJ432"), bid(3, Suit::Clubs));
    assert_eq!(responds("KJ65432.2.432.32"), bid(3, Suit::Spades));
}

/// A passed hand's 2♣ is an invitation with diamonds, not a game force.
#[test]
fn passed_hand_responses() {
    let auction = [P, P, bid(1, Suit::Clubs), P];
    assert_eq!(calls(&auction, "K32.A2.Q5432.432"), bid(2, Suit::Clubs));
    assert_eq!(calls(&auction, "432.432.432.5432"), bid(1, Suit::Diamonds));
}

/// Opener's rebid over the negative 1♦.
#[test]
fn rebids_over_the_negative() {
    let rebids = |hand| calls(&[bid(1, Suit::Clubs), P, bid(1, Suit::Diamonds), P], hand);
    // The weak notrump: a four-card major, else a three-card one.
    assert_eq!(rebids("K32.KJ32.K32.Q32"), bid(1, Suit::Hearts));
    assert_eq!(rebids("K32.Q32.KJ32.K32"), bid(1, Suit::Hearts));
    assert_eq!(rebids("K32.Q2.KJ32.K432"), bid(1, Suit::Spades));
    // Clubs, 18–20 balanced, 18–20 with six clubs, 21+.
    assert_eq!(rebids("K2.Q2.432.AKJ432"), bid(2, Suit::Clubs));
    assert_eq!(rebids("AKQ2.KQ3.KJ3.432"), bid(1, Strain::Notrump));
    assert_eq!(rebids("A2.K2.K32.AKJ432"), bid(2, Strain::Notrump));
    assert_eq!(rebids("AKQ2.KQ3.KQ3.A32"), bid(2, Suit::Diamonds));
    // A strong five-card major rebids it at the one level up to 19.
    assert_eq!(rebids("AKQ32.A432.K32.2"), bid(1, Suit::Spades));
}

/// Responder never passes the artificial 21+ rebid on a bust.
#[test]
fn a_bust_signs_off_over_the_strong_rebid() {
    let auction = [
        bid(1, Suit::Clubs),
        P,
        bid(1, Suit::Diamonds),
        P,
        bid(2, Suit::Diamonds),
        P,
    ];
    assert_eq!(calls(&auction, "432.5432.432.432"), bid(2, Suit::Hearts));
    assert_eq!(calls(&auction, "432.432.432.5432"), bid(2, Strain::Notrump));
    assert_ne!(calls(&auction, "K32.432.Q432.432"), P);
}

/// Game values over the 21+ rebid bid as over a natural 2NT.
#[test]
fn the_strong_rebid_is_a_two_notrump_opening() {
    let auction = [
        bid(1, Suit::Clubs),
        P,
        bid(1, Suit::Diamonds),
        P,
        bid(2, Suit::Diamonds),
        P,
    ];
    assert_eq!(calls(&auction, "432.KJ32.Q432.32"), bid(3, Suit::Clubs));
    assert_eq!(calls(&auction, "KJ432.32.Q32.432"), bid(3, Suit::Hearts));
    assert_eq!(calls(&auction, "432.432.K432.Q32"), bid(3, Strain::Notrump));
    let stayman = [auction.as_slice(), &[bid(3, Suit::Clubs), P]].concat();
    assert_eq!(calls(&stayman, "AKQ2.KQ3.KQ3.A32"), bid(3, Suit::Spades));
}

/// The 18–20 `1NT` rebid is a strong notrump three points up: 6 bids game,
/// 5 invites, and only the weak hand can hold a major.
#[test]
fn systems_on_over_the_strong_notrump_rebid() {
    let notrump = [
        bid(1, Suit::Clubs),
        P,
        bid(1, Suit::Diamonds),
        P,
        bid(1, Strain::Notrump),
        P,
    ];
    let after = |tail: &[Call]| {
        let mut auction = notrump.to_vec();
        for &call in tail {
            auction.extend([call, P]);
        }
        auction
    };
    for (hand, call) in [
        ("432.5432.432.432", P),
        ("Q5432.32.432.432", bid(2, Suit::Hearts)),
        ("32.Q5432.432.432", bid(2, Suit::Diamonds)),
        ("K432.Q32.432.432", bid(2, Suit::Clubs)),
        ("432.432.K432.Q32", P),
        ("432.432.K432.K32", bid(3, Strain::Notrump)),
        ("K32.Q32.KJ32.J32", bid(3, Strain::Notrump)),
        ("AQ2.K32.KQ32.K32", bid(6, Strain::Notrump)),
    ] {
        assert_eq!(calls(&notrump, hand), call, "{hand}");
    }

    // Stayman finds the fit; opener takes the invitation on 19, not on 18.
    let (maximum, minimum) = ("AKQ2.KQ3.KQ3.432", "AKQ2.KQ3.KJ3.432");
    let stayman = after(&[bid(2, Suit::Clubs)]);
    assert_eq!(calls(&stayman, maximum), bid(2, Suit::Spades));
    assert_eq!(calls(&stayman, "AK2.KQ3.KQ32.432"), bid(2, Suit::Diamonds));
    let answered = after(&[bid(2, Suit::Clubs), bid(2, Suit::Spades)]);
    assert_eq!(calls(&answered, "K432.Q32.432.432"), bid(3, Suit::Spades));
    assert_eq!(
        calls(&answered, "432.K432.Q32.432"),
        bid(2, Strain::Notrump)
    );
    let raised = after(&[
        bid(2, Suit::Clubs),
        bid(2, Suit::Spades),
        bid(3, Suit::Spades),
    ]);
    assert_eq!(calls(&raised, maximum), bid(4, Suit::Spades));
    assert_eq!(calls(&raised, minimum), P);
    let game = after(&[
        bid(2, Suit::Clubs),
        bid(2, Suit::Spades),
        bid(3, Suit::Spades),
        bid(4, Suit::Spades),
    ]);
    assert_eq!(calls(&game, "K432.Q32.432.432"), P);
    // Four spades behind the heart answer.
    let hearts = after(&[
        bid(2, Suit::Clubs),
        bid(2, Suit::Hearts),
        bid(2, Strain::Notrump),
    ]);
    assert_eq!(calls(&hearts, "AK32.KQ32.KQ3.Q2"), bid(4, Suit::Spades));
    assert_eq!(calls(&hearts, "AK32.KQ32.KJ3.Q2"), bid(3, Suit::Spades));
    assert_eq!(calls(&hearts, "AK2.KQ32.KQ32.Q2"), bid(3, Strain::Notrump));

    // The transfer: a bust passes the completion, 5 invites, 6 offers 3NT.
    let transfer = after(&[bid(2, Suit::Hearts)]);
    assert_eq!(calls(&transfer, "A2.KQ32.KQ32.KJ2"), bid(2, Suit::Spades));
    let completed = after(&[bid(2, Suit::Hearts), bid(2, Suit::Spades)]);
    assert_eq!(calls(&completed, "Q5432.32.432.432"), P);
    assert_eq!(
        calls(&completed, "KQ432.32.432.432"),
        bid(2, Strain::Notrump)
    );
    assert_eq!(
        calls(&completed, "KQ432.J2.432.432"),
        bid(3, Strain::Notrump)
    );
    assert_eq!(calls(&completed, "KQ5432.32.32.432"), bid(4, Suit::Spades));
    let invited = after(&[
        bid(2, Suit::Hearts),
        bid(2, Suit::Spades),
        bid(2, Strain::Notrump),
    ]);
    assert_eq!(calls(&invited, "A32.KQ32.KQ2.KJ2"), bid(3, Suit::Spades));
    assert_eq!(calls(&invited, "A2.KQ32.KQ32.KQ2"), bid(3, Strain::Notrump));
    let choice = after(&[
        bid(2, Suit::Hearts),
        bid(2, Suit::Spades),
        bid(3, Strain::Notrump),
    ]);
    assert_eq!(calls(&choice, "A32.KQ32.KQ2.KJ2"), bid(4, Suit::Spades));
    assert_eq!(calls(&choice, "A2.KQ32.KQ32.KJ2"), P);

    // The transfer reads as the suit above, the completion as nothing.
    let partnership = strawberry(&Agreements::default()).bind();
    let read = partnership.infer(RelativeVulnerability::NONE, &transfer);
    assert!(read.get(Relative::Partner).length(Suit::Spades).min >= 5);
    assert_eq!(read.get(Relative::Partner).length(Suit::Hearts).min, 0);
}

/// Over the 20–23 major, responder places the game and opener respects it.
#[test]
fn the_strong_major_is_raised_to_game_and_no_further() {
    let auction = [
        bid(1, Suit::Clubs),
        P,
        bid(1, Suit::Diamonds),
        P,
        bid(2, Suit::Spades),
        P,
    ];
    assert_eq!(calls(&auction, "K32.432.Q432.432"), bid(4, Suit::Spades));
    assert_eq!(calls(&auction, "32.Q432.K432.Q32"), bid(3, Strain::Notrump));
    assert_eq!(calls(&auction, "432.432.432.5432"), P);
    let raised = [auction.as_slice(), &[bid(4, Suit::Spades), P]].concat();
    assert_eq!(calls(&raised, "AKQ32.AK2.KQ2.32"), P);
}

/// The balanced game force is weighed for slam; a passed hand's 3♦ is a
/// natural invitation, which a minimum passes.
#[test]
fn the_balanced_force_and_the_passed_hand_invitation() {
    let force = [bid(1, Suit::Clubs), P, bid(3, Suit::Diamonds), P];
    assert_eq!(calls(&force, "K32.KJ32.K32.Q32"), bid(3, Strain::Notrump));
    assert_eq!(calls(&force, "AKQ2.KQ3.KJ3.432"), bid(4, Strain::Notrump));
    assert_eq!(calls(&force, "AKQ2.KQ3.KQ3.A32"), bid(6, Strain::Notrump));
    let invited = [P, P, bid(1, Suit::Clubs), P, bid(3, Suit::Diamonds), P];
    assert_eq!(calls(&invited, "K32.KJ32.K32.Q32"), P);
    assert_eq!(calls(&invited, "KQ2.KJ32.K32.Q32"), bid(3, Strain::Notrump));
}

/// Checkback Gladiator over 1♣ - 1♥ - 1♠: the puppet, its completion, and
/// the hand types behind it.
#[test]
fn the_checkback_puppet() {
    let forcing = [
        bid(1, Suit::Clubs),
        P,
        bid(1, Suit::Hearts),
        P,
        bid(1, Suit::Spades),
        P,
    ];
    // A minimum with four spades and the balanced invitation go through 2♣;
    // a flat minimum bids 1NT.
    assert_eq!(calls(&forcing, "KJ32.KJ32.432.32"), bid(2, Suit::Clubs));
    assert_eq!(calls(&forcing, "K32.KJ32.K32.Q32"), bid(2, Suit::Clubs));
    assert_eq!(calls(&forcing, "Q32.KJ32.K32.432"), bid(1, Strain::Notrump));

    let puppet = [forcing.as_slice(), &[bid(2, Suit::Clubs), P]].concat();
    assert_eq!(calls(&puppet, "KQ32.K2.K432.Q32"), bid(2, Suit::Diamonds));
    assert_eq!(calls(&puppet, "AKQ32.K2.AK32.32"), bid(2, Suit::Spades));

    let completed = [puppet.as_slice(), &[bid(2, Suit::Diamonds), P]].concat();
    assert_eq!(calls(&completed, "KJ32.KJ32.432.32"), bid(2, Suit::Spades));
    assert_eq!(
        calls(&completed, "K32.KJ32.K32.Q32"),
        bid(2, Strain::Notrump)
    );
    let invited = [completed.as_slice(), &[bid(2, Strain::Notrump), P]].concat();
    assert_eq!(calls(&invited, "KQ32.K2.K432.Q32"), P);
    assert_eq!(calls(&invited, "KQ32.K2.KJ32.Q32"), bid(3, Strain::Notrump));

    // Over 1NT a game force shows its fifth spade, and responder picks.
    let notrump = [forcing.as_slice(), &[bid(1, Strain::Notrump), P]].concat();
    assert_eq!(calls(&notrump, "AKQ32.K2.AK32.32"), bid(2, Suit::Spades));
    assert_eq!(calls(&notrump, "KQ32.K2.K432.Q32"), P);
    let shown = [notrump.as_slice(), &[bid(2, Suit::Spades), P]].concat();
    assert_eq!(calls(&shown, "J32.KJ32.K32.432"), bid(4, Suit::Spades));
}

/// Opener's rebid over a positive 1♥, and the Odwrotka steps.
#[test]
fn rebids_over_a_positive() {
    let positive = [bid(1, Suit::Clubs), P, bid(1, Suit::Hearts), P];
    let rebids = |hand| calls(&positive, hand);
    assert_eq!(rebids("K32.KJ32.K32.Q32"), bid(2, Suit::Hearts));
    assert_eq!(rebids("KJ32.K32.K32.Q32"), bid(1, Suit::Spades));
    assert_eq!(rebids("K32.Q32.KJ32.K32"), bid(1, Strain::Notrump));
    assert_eq!(rebids("K2.Q2.432.AKJ432"), bid(2, Suit::Clubs));
    assert_eq!(rebids("2.KQ32.K32.AQJ32"), bid(3, Suit::Hearts));
    // 17+ with three hearts: Odwrotka.
    assert_eq!(rebids("AKQ2.KQ3.KJ3.432"), bid(2, Suit::Diamonds));

    let odwrotka = [positive.as_slice(), &[bid(2, Suit::Diamonds), P]].concat();
    assert_eq!(calls(&odwrotka, "K32.KJ32.432.432"), bid(2, Suit::Spades));
    assert_eq!(
        calls(&odwrotka, "K32.KJ432.A32.32"),
        bid(2, Strain::Notrump)
    );
    // Opener places the game: 3NT facing four hearts on three, 4♥ facing five.
    let four = [odwrotka.as_slice(), &[bid(2, Suit::Spades), P]].concat();
    assert_eq!(calls(&four, "AKQ2.KQ3.KJ3.432"), bid(3, Strain::Notrump));
    let five = [odwrotka.as_slice(), &[bid(2, Strain::Notrump), P]].concat();
    assert_eq!(calls(&five, "AKQ2.KQ3.KJ3.432"), bid(4, Suit::Hearts));
}

/// The swapped minor force is carried to game, and Reverse Flannery is
/// passed on four hearts.
#[test]
fn swapped_minor_and_flannery() {
    let force = [bid(1, Suit::Clubs), P, bid(2, Suit::Clubs), P];
    assert_eq!(calls(&force, "K32.KJ32.K32.Q32"), bid(2, Suit::Diamonds));
    let raised = [force.as_slice(), &[bid(2, Suit::Diamonds), P]].concat();
    assert_eq!(calls(&raised, "K32.A2.KQ432.432"), bid(3, Strain::Notrump));

    let flannery = [bid(1, Suit::Clubs), P, bid(2, Suit::Hearts), P];
    assert_eq!(calls(&flannery, "K32.KJ32.K32.Q32"), P);
    assert_eq!(calls(&flannery, "K32.Q2.KJ32.K432"), bid(2, Suit::Spades));
}

/// The opening reads as the Polish 1♣: no club length, and a 2♣ rebid shows
/// the suit.
#[test]
fn the_polish_club_reads_as_artificial() {
    let partnership = strawberry(&Agreements::default()).bind();
    let clubs = |auction: &[Call]| {
        partnership
            .infer(RelativeVulnerability::NONE, auction)
            .get(Relative::Partner)
            .length(Suit::Clubs)
            .min
    };
    assert!(clubs(&[bid(1, Suit::Clubs), P]) < 3);
    assert!(
        clubs(&[
            bid(1, Suit::Clubs),
            P,
            bid(1, Suit::Diamonds),
            P,
            bid(2, Suit::Clubs),
            P
        ]) >= 5
    );
}

const X: Call = Call::Double;

/// Over their one-level overcall the call below a major shows it, the
/// double included; `1♠` transfers to notrump and `2♣` to diamonds.
/// `1♣ (X) - -`: opener sits with five clubs and otherwise escapes
#[test]
fn opener_escapes_their_double_passed_round() {
    let escape = |hand| calls(&[bid(1, Suit::Clubs), X, P, P], hand);
    assert_eq!(escape("K32.Q32.K2.AJ432"), P);
    assert_eq!(escape("KJ32.Q32.K32.Q32"), bid(1, Suit::Diamonds));
    assert_eq!(escape("KJ32.Q432.K2.Q32"), bid(1, Suit::Hearts));
    assert_eq!(escape("KJ32.Q3.K2.QJ32"), bid(1, Suit::Spades));
    assert_eq!(escape("AKJ532.AQ3.K32.2"), bid(1, Suit::Spades));
    assert_eq!(escape("AQ32.KQ2.AJ2.K32"), bid(1, Strain::Notrump));
    assert_eq!(escape("AQ32.KQ32.2.KJ32"), bid(1, Suit::Hearts));
}

#[test]
fn transfers_over_an_overcall() {
    let over = |their: Suit, hand| calls(&[bid(1, Suit::Clubs), bid(1, their)], hand);
    assert_eq!(over(Suit::Diamonds, "K32.KJ32.432.432"), X);
    assert_eq!(
        over(Suit::Diamonds, "KJ32.K32.432.432"),
        bid(1, Suit::Hearts)
    );
    assert_eq!(
        over(Suit::Diamonds, "K32.Q32.432.KJ32"),
        bid(1, Suit::Spades)
    );
    assert_eq!(
        over(Suit::Diamonds, "K32.Q32.KJ2.5432"),
        bid(1, Strain::Notrump)
    );
    assert_eq!(
        over(Suit::Diamonds, "32.KQJ432.432.32"),
        bid(2, Suit::Diamonds)
    );
    assert_eq!(over(Suit::Diamonds, "432.432.432.5432"), P);
    // Over (1♥): diamonds through 2♣ on 10, naturally on less.
    assert_eq!(over(Suit::Hearts, "K32.32.AQJ32.432"), bid(2, Suit::Clubs));
    assert_eq!(
        over(Suit::Hearts, "32.32.KQJ432.432"),
        bid(2, Suit::Diamonds)
    );
    assert_eq!(over(Suit::Hearts, "KJ32.32.K432.432"), X);
    // Over (1♠) the double is negative; five hearts and 10 transfer.
    assert_eq!(over(Suit::Spades, "32.KJ32.K432.432"), X);
    assert_eq!(
        over(Suit::Spades, "32.AQJ32.K32.432"),
        bid(2, Suit::Diamonds)
    );
    assert_eq!(over(Suit::Spades, "432.K32.Q432.K32"), P);
}

/// Opener completes at the one level on exactly three cards, raises on
/// four, and keeps Odwrotka; below the rebid the uncontested tables answer.
#[test]
fn opener_over_a_transfer() {
    let shown = [bid(1, Suit::Clubs), bid(1, Suit::Diamonds), X, P];
    assert_eq!(calls(&shown, "K32.Q32.KJ32.K32"), bid(1, Suit::Hearts));
    assert_eq!(calls(&shown, "K32.KJ32.K32.Q32"), bid(2, Suit::Hearts));
    assert_eq!(calls(&shown, "KJ32.K2.K32.Q432"), bid(1, Suit::Spades));
    assert_eq!(calls(&shown, "K32.Q2.KJ32.K432"), bid(1, Strain::Notrump));
    assert_eq!(calls(&shown, "AKQ2.KQ3.KJ3.432"), bid(2, Suit::Diamonds));

    let completed = [shown.as_slice(), &[bid(1, Suit::Hearts), P]].concat();
    assert_eq!(calls(&completed, "K32.KJ32.432.432"), P);
    assert_eq!(calls(&completed, "K2.KJ432.432.432"), bid(2, Suit::Hearts));
    assert_eq!(calls(&completed, "A2.KJ432.A32.Q32"), bid(4, Suit::Hearts));

    let odwrotka = [shown.as_slice(), &[bid(2, Suit::Diamonds), P]].concat();
    assert_eq!(calls(&odwrotka, "K32.KJ32.432.432"), bid(2, Suit::Spades));
    let step = [odwrotka.as_slice(), &[bid(2, Suit::Spades), P]].concat();
    assert_eq!(calls(&step, "AKQ2.KQ3.KJ3.432"), bid(3, Strain::Notrump));

    // The same over their double, one step lower.
    let doubled = [bid(1, Suit::Clubs), X, bid(1, Suit::Hearts), P];
    assert_eq!(calls(&doubled, "K32.Q32.KJ32.K32"), bid(1, Suit::Spades));
    assert_eq!(
        calls(&[bid(1, Suit::Clubs), X], "KJ32.K32.432.432"),
        bid(1, Suit::Hearts)
    );
}

/// The notrump rebid after a shown major is answered as uncontested.
#[test]
fn checkback_follows_the_transfer() {
    let contested = [
        bid(1, Suit::Clubs),
        bid(1, Suit::Diamonds),
        X,
        P,
        bid(1, Strain::Notrump),
        P,
    ];
    let uncontested = [
        bid(1, Suit::Clubs),
        P,
        bid(1, Suit::Hearts),
        P,
        bid(1, Strain::Notrump),
        P,
    ];
    for hand in ["K32.KJ432.A32.32", "A32.KJ32.KQ2.432", "32.KQ5432.432.32"] {
        assert_eq!(calls(&contested, hand), calls(&uncontested, hand), "{hand}");
        assert_ne!(calls(&contested, hand), P, "{hand}");
    }
}

/// Fourth hand bids over the transfer: opener raises the major shown at
/// the level left, on three cards no higher than the two level.
#[test]
fn opener_raises_over_their_raise() {
    let raised = [
        bid(1, Suit::Clubs),
        bid(1, Suit::Diamonds),
        X,
        bid(2, Suit::Diamonds),
    ];
    assert_eq!(calls(&raised, "K32.KJ32.K32.Q32"), bid(2, Suit::Hearts));
    assert_eq!(calls(&raised, "K32.Q32.KJ32.K32"), bid(2, Suit::Hearts));
    assert_eq!(calls(&raised, "K32.Q2.KJ32.K432"), P);
    let jumped = [
        bid(1, Suit::Clubs),
        bid(1, Suit::Diamonds),
        X,
        bid(3, Suit::Diamonds),
    ];
    assert_eq!(calls(&jumped, "K32.KJ32.K32.Q32"), bid(3, Suit::Hearts));
    assert_eq!(calls(&jumped, "K32.Q32.KJ32.K32"), P);
}

/// Their natural 2♣ is ignored: the double is Stayman, the red suits
/// transfer, and a strong opener does not pass it out.
#[test]
fn systems_on_over_two_clubs() {
    let over = [bid(1, Suit::Clubs), bid(2, Suit::Clubs)];
    assert_eq!(calls(&over, "KJ32.KJ32.K32.32"), X);
    assert_eq!(calls(&over, "KJ432.K2.Q32.432"), bid(2, Suit::Hearts));
    assert_eq!(calls(&over, "432.432.432.5432"), P);

    let asked = [over.as_slice(), &[X, P]].concat();
    assert_eq!(calls(&asked, "K32.KJ32.K32.Q32"), bid(2, Suit::Hearts));
    assert_eq!(calls(&asked, "K32.Q32.KJ32.K32"), bid(2, Suit::Diamonds));
    let found = [asked.as_slice(), &[bid(2, Suit::Hearts), P]].concat();
    assert_eq!(calls(&found, "KJ32.KJ32.A32.32"), bid(4, Suit::Hearts));

    let transfer = [over.as_slice(), &[bid(2, Suit::Hearts), P]].concat();
    assert_eq!(calls(&transfer, "K32.Q32.KJ32.K32"), bid(2, Suit::Spades));
    let completed = [transfer.as_slice(), &[bid(2, Suit::Spades), P]].concat();
    assert_eq!(calls(&completed, "KJ432.K2.Q32.432"), P);
    assert_eq!(calls(&completed, "KQJ432.K2.A32.32"), bid(4, Suit::Spades));

    let passed = [over.as_slice(), &[P, P]].concat();
    assert_eq!(calls(&passed, "AKQ2.KQ3.KJ3.432"), X);
    assert_eq!(calls(&passed, "K32.KJ32.K32.Q32"), P);
}

/// A transfer reads as the suit it shows, not the one it names.
#[test]
fn a_transfer_reads_as_the_suit_above() {
    let partnership = strawberry(&Agreements::default()).bind();
    let partner = |auction: &[Call], suit| {
        partnership
            .infer(RelativeVulnerability::NONE, auction)
            .get(Relative::Partner)
            .length(suit)
            .min
    };
    let doubled = [bid(1, Suit::Clubs), bid(1, Suit::Diamonds), X, P];
    assert!(partner(&doubled, Suit::Hearts) >= 4);
    let bid_hearts = [
        bid(1, Suit::Clubs),
        bid(1, Suit::Diamonds),
        bid(1, Suit::Hearts),
        P,
    ];
    assert!(partner(&bid_hearts, Suit::Spades) >= 4);
    assert_eq!(partner(&bid_hearts, Suit::Hearts), 0);
    let stayman = [
        bid(1, Suit::Clubs),
        bid(2, Suit::Clubs),
        bid(2, Suit::Diamonds),
        P,
    ];
    assert!(partner(&stayman, Suit::Hearts) >= 5);
    assert_eq!(partner(&stayman, Suit::Diamonds), 0);
}

/// A borrowed chapter answers exactly as the house book does, and a board
/// they open is the house's from the first call.
#[test]
fn borrowed_chapters_and_the_defense_are_the_house_book() {
    let house = american::american(&Agreements::default());
    let ours = strawberry(&Agreements::default());
    let hands = [
        "K32.2.KJ432.Q432",
        "KJ32.Q32.432.K32",
        "AQ432.KJ32.K2.32",
        "432.432.432.5432",
    ];
    let auctions: [&[Call]; 6] = [
        // The 12–14 notrump rebid is the house's too: its XYZ answers it.
        &[
            bid(1, Suit::Clubs),
            P,
            bid(1, Suit::Spades),
            P,
            bid(1, Strain::Notrump),
            P,
        ],
        &[bid(1, Suit::Hearts), P],
        &[bid(1, Suit::Diamonds), P],
        &[bid(1, Strain::Notrump), P],
        &[bid(1, Suit::Spades), bid(2, Suit::Clubs)],
        &[bid(1, Suit::Hearts)],
    ];
    for auction in auctions {
        for hand in hands {
            assert_eq!(
                best(&ours, auction, hand),
                best(&house, auction, hand),
                "{auction:?} {hand}"
            );
        }
    }
}

/// Grafting by opening carries a whole chapter only if the house book hangs
/// nothing above the opening call.
#[test]
fn the_house_book_keys_every_fallback_under_an_opening() {
    let house = american::book(&Agreements::default());
    for trie in [&house.constructive.0, &house.competitive.0] {
        for (key, ..) in trie.fallbacks() {
            assert!(
                key.iter().any(|call| *call != P),
                "a fallback at {key:?} would not follow a graft"
            );
        }
    }
}

/// Over their weak jump the house Transfer Lebensohl stands as over `1NT`
/// (with [`WEAK_OUTLETS`](super::WEAK_OUTLETS)' floors), and their `2♦` is
/// diamonds even when they play a Multi over our `1NT`.
#[test]
fn transfer_lebensohl_over_their_weak_jump() {
    let mut multi = Agreements::default();
    multi.decision.their.two_diamonds_multi = true;
    let ours = strawberry_book(&multi).bind();
    let mut lane = Agreements::default();
    if let Some([natural, relay]) = super::WEAK_OUTLETS {
        lane.competition.natural_floor = natural;
        lane.competition.relay_floor = relay;
    }
    let house = american::book(&lane).bind();
    let top = |partnership: &crate::bidding::Partnership, auction: &[Call], hand: &str| {
        let logits = partnership
            .classify(hand.parse().unwrap(), RelativeVulnerability::NONE, auction)
            .expect("a decision");
        (&logits.0)
            .into_iter()
            .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
            .map(|(call, _)| call)
            .unwrap()
    };
    let hands = [
        "KJ432.K2.Q32.432",
        "Q8432.32.K32.432",
        "KJ32.KJ32.K32.32",
        "A32.KQ2.J32.Q432",
        "32.32.KQJ432.432",
        "432.432.432.5432",
    ];
    for jump in [Suit::Diamonds, Suit::Hearts, Suit::Spades] {
        let tails: [&[Call]; 4] = [
            &[],
            &[X, P],
            &[bid(2, Strain::Notrump), P],
            &[bid(3, Suit::Clubs), P],
        ];
        for tail in tails {
            let over = |opening: Strain| [&[bid(1, opening), bid(2, jump)], tail].concat();
            for hand in hands {
                assert_eq!(
                    top(&ours, &over(Strain::Clubs), hand),
                    top(&house, &over(Strain::Notrump), hand),
                    "{:?} {hand}",
                    over(Strain::Clubs)
                );
            }
        }
    }
    let over = [bid(1, Suit::Clubs), bid(2, Suit::Hearts)];
    assert_eq!(calls(&over, "KJ432.K2.Q32.432"), bid(3, Suit::Diamonds));
    assert_eq!(calls(&over, "KQ432.32.Q32.432"), bid(2, Suit::Spades));
}

/// Responder's weakest action over their weak jump is worth game opposite
/// 17, so the strong opener never passes below game; a weaker one keeps
/// the borrowed answers.
#[test]
fn strong_opener_drives_to_game_over_their_weak_jump() {
    let club = bid(1, Suit::Clubs);
    let relay = [club, bid(2, Suit::Spades), bid(2, Strain::Notrump), P];
    assert_eq!(calls(&relay, "AQ2.KQ32.AK32.32"), bid(3, Strain::Notrump));
    assert_eq!(calls(&relay, "32.AKQ32.AK32.K2"), bid(3, Suit::Hearts));
    assert_eq!(calls(&relay, "32.AKQ2.AKQ2.432"), bid(3, Suit::Spades));
    assert_eq!(calls(&relay, "K32.KQ32.K32.Q32"), bid(3, Suit::Clubs));

    let cue = [&relay[..], &[bid(3, Suit::Spades), P]].concat();
    assert_eq!(calls(&cue, "32.K5432.Q32.K32"), bid(4, Suit::Hearts));
    assert_eq!(calls(&cue, "K32.32.Q5432.K32"), bid(3, Strain::Notrump));
    let doubled = [&relay[..], &[bid(3, Suit::Spades), X]].concat();
    assert_eq!(calls(&doubled, "32.32.KQ5432.K32"), bid(5, Suit::Diamonds));

    let escape = [club, bid(2, Suit::Diamonds), bid(2, Suit::Hearts), P];
    assert_eq!(calls(&escape, "AK32.K32.32.AKQ2"), bid(4, Suit::Hearts));
    assert_eq!(calls(&escape, "AK32.32.KQ2.AKQ2"), bid(3, Strain::Notrump));
    assert_eq!(calls(&escape, "K432.K32.K2.KQ32"), P);

    let double = [club, bid(2, Suit::Spades), X, P];
    // Two or three of their major: sit, stopper or not.
    assert_eq!(calls(&double, "AQ2.KQ32.AK32.32"), P);
    assert_eq!(calls(&double, "32.AKQ2.AK32.K32"), P);
    // Shorter, with a stopper: `3NT`.
    assert_eq!(calls(&double, "A.KQ32.AK32.Q432"), bid(3, Strain::Notrump));
    assert_eq!(calls(&double, "K32.KQ32.K32.Q32"), P);
    // Over `(2♦)` the stopper still bids `3NT` on three.
    let minor = [club, bid(2, Suit::Diamonds), X, P];
    assert_eq!(calls(&minor, "AQ2.KQ32.AK2.432"), bid(3, Strain::Notrump));
}

// ── The club invitation (book-lab round 15) ─────────────────────────────

use one_club::ClubInvite;

const ROUTES: [ClubInvite; 5] = [
    ClubInvite::Direct,
    ClubInvite::Negative,
    ClubInvite::TwoSpades,
    ClubInvite::BothMinors,
    ClubInvite::ClubLed,
];

/// The books alone with the club invitation placed by `route`
fn routed(route: ClubInvite) -> System {
    book_with(&Agreements::default(), one_club::package_for(route))
}

/// Six clubs to two top honors and nine: the invitation
const INVITATION: &str = "32.K2.432.KQJ432";
/// Six diamonds and the same values
const DIAMONDS: &str = "32.K2.KQJ432.432";
/// A weak notrump of 12, a flat 15, and two 14s with three cards in one minor
const TWELVE: &str = "KQ32.KJ32.K32.32";
const FIFTEEN: &str = "KQ32.KJ2.K32.K32";
const FOURTEEN_CLUBS: &str = "KQ32.KQ32.J2.K32";
const FOURTEEN_DIAMONDS: &str = "KQ32.KQ32.K32.J2";
/// 23 with a doubleton club
const SLAM: &str = "AKQ2.AK2.AK32.32";

#[test]
fn every_club_invitation_keeps_the_package_invariants() {
    for route in ROUTES {
        crate::bidding::rows::assert_package_invariants(
            &Agreements::default(),
            &[one_club::package_for(route)],
        );
    }
}

/// The build plays the page's treatment; an arm is a snapshot.
#[test]
fn the_build_plays_the_page() {
    assert_eq!(one_club::CLUB_INVITE, ClubInvite::Direct);
}

/// Where each club hand goes under each treatment.
#[test]
fn the_club_invitation_by_treatment() {
    let opened = [bid(1, Suit::Clubs), P];
    let responds = |route, hand| best(&routed(route), &opened, hand);
    let three_clubs = bid(3, Suit::Clubs);
    let negative = bid(1, Suit::Diamonds);
    let two_spades = bid(2, Suit::Spades);
    // The invitation: nine with two top honors, or eleven.
    for hand in [INVITATION, "32.A32.K2.QJ5432"] {
        assert_eq!(responds(ClubInvite::Direct, hand), three_clubs);
        assert_eq!(responds(ClubInvite::Negative, hand), negative);
        assert_eq!(responds(ClubInvite::TwoSpades, hand), two_spades);
        assert_eq!(responds(ClubInvite::BothMinors, hand), negative);
        assert_eq!(responds(ClubInvite::ClubLed, hand), two_spades);
    }
    // Nine or ten on a poor suit: `3♣` under all three.
    for hand in ["32.A32.K2.J65432", "32.A32.K2.Q65432"] {
        for route in ROUTES {
            assert_eq!(responds(route, hand), three_clubs, "{route:?} {hand}");
        }
    }
    // Seven: the negative on the page, `3♣` once it is constructive.
    let seven = "32.Q32.K2.J65432";
    assert_eq!(responds(ClubInvite::Direct, seven), negative);
    assert_eq!(responds(ClubInvite::Negative, seven), three_clubs);
    assert_eq!(responds(ClubInvite::TwoSpades, seven), three_clubs);
    assert_eq!(responds(ClubInvite::BothMinors, seven), three_clubs);
    assert_eq!(responds(ClubInvite::ClubLed, seven), three_clubs);
    for route in ROUTES {
        // Six diamonds invite through `2♠!`, or through the negative where
        // `2♠!` is both minors; six points are still a negative, and a
        // passed hand's table does not move.
        let diamonds = if matches!(route, ClubInvite::BothMinors | ClubInvite::ClubLed) {
            negative
        } else {
            two_spades
        };
        assert_eq!(responds(route, DIAMONDS), diamonds);
        assert_eq!(responds(route, "32.Q32.32.K65432"), negative);
        let passed = [P, P, bid(1, Suit::Clubs), P];
        assert_eq!(best(&routed(route), &passed, seven), negative);
        assert_eq!(
            best(&routed(route), &passed, INVITATION),
            bid(2, Suit::Diamonds)
        );
    }
}

/// Opener over the natural `3♣` and the diamond `2♠!`: one rule, moved by
/// the floor of the range shown.
#[test]
fn opener_over_a_minor_invitation() {
    let game = bid(3, Strain::Notrump);
    let clubs = [bid(1, Suit::Clubs), P, bid(3, Suit::Clubs), P];
    let over = |route, hand| best(&routed(route), &clubs, hand);
    // The invitation, from 9: game on 15, or on 14 with three clubs.
    assert_eq!(over(ClubInvite::Direct, TWELVE), P);
    assert_eq!(over(ClubInvite::Direct, FIFTEEN), game);
    assert_eq!(over(ClubInvite::Direct, FOURTEEN_CLUBS), game);
    assert_eq!(over(ClubInvite::Direct, FOURTEEN_DIAMONDS), P);
    assert_eq!(over(ClubInvite::Direct, SLAM), bid(6, Suit::Clubs));
    // Constructive, from 7: the weak notrump passes, 17 bids game, and so
    // does 16 with three clubs.
    for route in [
        ClubInvite::Negative,
        ClubInvite::TwoSpades,
        ClubInvite::BothMinors,
        ClubInvite::ClubLed,
    ] {
        assert_eq!(over(route, FIFTEEN), P);
        assert_eq!(over(route, "A2.KJ2.32.AQ5432"), P);
        assert_eq!(over(route, "A2.KJ2.Q2.AQ5432"), game);
        assert_eq!(over(route, "A2.KQJ2.2.AQ5432"), game);
        assert_eq!(over(route, SLAM), bid(6, Suit::Clubs));
    }
    // Six diamonds, where `2♠!` shows only them.
    let diamonds = [bid(1, Suit::Clubs), P, bid(2, Suit::Spades), P];
    for route in [ClubInvite::Direct, ClubInvite::Negative] {
        let system = routed(route);
        assert_eq!(best(&system, &diamonds, TWELVE), bid(3, Suit::Diamonds));
        assert_eq!(best(&system, &diamonds, FIFTEEN), game);
        assert_eq!(best(&system, &diamonds, FOURTEEN_DIAMONDS), game);
        assert_eq!(
            best(&system, &diamonds, FOURTEEN_CLUBS),
            bid(3, Suit::Diamonds)
        );
        // Doubled, the system is on; the sign-off is passed.
        let doubled = [bid(1, Suit::Clubs), P, bid(2, Suit::Spades), X];
        assert_eq!(best(&system, &doubled, TWELVE), bid(3, Suit::Diamonds));
        let signed = [diamonds.as_slice(), &[bid(3, Suit::Diamonds), P]].concat();
        assert_eq!(best(&system, &signed, DIAMONDS), P);
    }
}

/// Opener's five-card major with the values for game: a forcing `3M`,
/// raised on three, under every treatment and over both calls.
#[test]
fn opener_probes_for_a_major_over_a_minor_invitation() {
    let strong = "AKJ32.AQ2.K32.32";
    let (probe, game) = (bid(3, Suit::Spades), bid(4, Suit::Spades));
    for route in ROUTES {
        let system = routed(route);
        for call in [bid(3, Suit::Clubs), bid(2, Suit::Spades)] {
            let invited = [bid(1, Suit::Clubs), P, call, P];
            assert_eq!(best(&system, &invited, strong), probe, "{route:?}");
            let probed = [invited.as_slice(), &[probe, P]].concat();
            assert_eq!(best(&system, &probed, "Q32.K2.32.KJ5432"), game);
            assert_eq!(best(&system, &probed, INVITATION), bid(3, Strain::Notrump));
            let raised = [probed.as_slice(), &[game, P]].concat();
            assert_eq!(best(&system, &raised, strong), P);
        }
    }
    // The five cards are enough since 2026-12-16 (`ANY_MAJOR_FORCES`): even
    // 13 with five hearts and six clubs, a hand the opening does not hold.
    let clubs = [bid(1, Suit::Clubs), P, bid(3, Suit::Clubs), P];
    assert_eq!(
        best(&routed(ClubInvite::Negative), &clubs, "2.AKJ32.2.KQ5432"),
        bid(3, Suit::Hearts)
    );
}

/// The invitation through the negative: the jump to `3♣` over `1M`, and
/// opener's answer to it.
#[test]
fn the_invitation_through_the_negative() {
    let system = routed(ClubInvite::Negative);
    let game = bid(3, Strain::Notrump);
    let rebid = [
        bid(1, Suit::Clubs),
        P,
        bid(1, Suit::Diamonds),
        P,
        bid(1, Suit::Hearts),
        P,
    ];
    assert_eq!(best(&system, &rebid, INVITATION), bid(3, Suit::Clubs));
    // No other treatment has the jump.
    assert_ne!(
        best(&routed(ClubInvite::Direct), &rebid, INVITATION),
        bid(3, Suit::Clubs)
    );
    let invited = [rebid.as_slice(), &[bid(3, Suit::Clubs), P]].concat();
    assert_eq!(best(&system, &invited, TWELVE), P);
    assert_eq!(best(&system, &invited, FIFTEEN), game);
    assert_eq!(best(&system, &invited, FOURTEEN_CLUBS), game);
    let placed = [invited.as_slice(), &[game, P]].concat();
    assert_eq!(best(&system, &placed, INVITATION), P);
    // Over opener's `2♣` the raise invites, and opener answers it.
    let clubs = [
        bid(1, Suit::Clubs),
        P,
        bid(1, Suit::Diamonds),
        P,
        bid(2, Suit::Clubs),
        P,
        bid(3, Suit::Clubs),
        P,
    ];
    assert_eq!(best(&system, &clubs, "A2.KJ2.32.AQ5432"), game);
    assert_eq!(best(&system, &clubs, "A2.K32.32.KJ5432"), P);
}

/// `2♠!` with either minor: opener's four answers and responder's
/// corrections.
#[test]
fn the_invitation_in_either_minor() {
    let system = routed(ClubInvite::TwoSpades);
    let game = bid(3, Strain::Notrump);
    let invited = [bid(1, Suit::Clubs), P, bid(2, Suit::Spades), P];
    let after = |tail: &[Call], hand| best(&system, &[invited.as_slice(), tail].concat(), hand);
    let (clubs, diamonds) = (bid(3, Suit::Clubs), bid(3, Suit::Diamonds));
    // Opener: neither, clubs only, diamonds only, both, the ask.
    assert_eq!(after(&[], TWELVE), clubs);
    assert_eq!(after(&[], FOURTEEN_CLUBS), diamonds);
    assert_eq!(after(&[], FOURTEEN_DIAMONDS), clubs);
    assert_eq!(after(&[], FIFTEEN), game);
    assert_eq!(after(&[], SLAM), bid(2, Strain::Notrump));
    // `3♣!`: clubs pass, diamonds correct, and opener may accept them.
    assert_eq!(after(&[clubs, P], INVITATION), P);
    assert_eq!(after(&[clubs, P], DIAMONDS), diamonds);
    assert_eq!(after(&[clubs, P, diamonds, P], FOURTEEN_DIAMONDS), game);
    assert_eq!(after(&[clubs, P, diamonds, P], TWELVE), P);
    assert_eq!(after(&[clubs, P, diamonds, P, game, P], DIAMONDS), P);
    // `3♦!`: diamonds pass, clubs bid the game.
    assert_eq!(after(&[diamonds, P], DIAMONDS), P);
    assert_eq!(after(&[diamonds, P], INVITATION), game);
    assert_eq!(after(&[diamonds, P, game, P], FOURTEEN_CLUBS), P);
    assert_eq!(after(&[game, P], INVITATION), P);
    // The ask.
    let ask = bid(2, Strain::Notrump);
    assert_eq!(after(&[ask, P], INVITATION), clubs);
    assert_eq!(after(&[ask, P], DIAMONDS), diamonds);
    assert_eq!(after(&[ask, P, clubs, P], SLAM), bid(6, Suit::Clubs));
    assert_eq!(after(&[ask, P, diamonds, P], SLAM), bid(6, Suit::Diamonds));
    assert_eq!(after(&[ask, P, clubs, P], "AKQ2.AKQ2.AK32.2"), game);
    assert_eq!(
        after(&[ask, P, clubs, P, bid(6, Suit::Clubs), P], INVITATION),
        P
    );
}

/// `2♠!` with either minor, contested: systems on over their double, and a
/// pass-or-correct `4♣!` over their major.
#[test]
fn the_invitation_in_either_minor_contested() {
    let system = routed(ClubInvite::TwoSpades);
    let game = bid(3, Strain::Notrump);
    let opened = [bid(1, Suit::Clubs), P, bid(2, Suit::Spades)];
    let after = |tail: &[Call], hand| best(&system, &[opened.as_slice(), tail].concat(), hand);
    let (clubs, diamonds) = (bid(3, Suit::Clubs), bid(3, Suit::Diamonds));
    assert_eq!(after(&[X], TWELVE), clubs);
    assert_eq!(after(&[X], FIFTEEN), game);
    assert_eq!(after(&[P, clubs, X], DIAMONDS), diamonds);
    assert_eq!(after(&[P, clubs, X], INVITATION), P);
    assert_eq!(after(&[P, diamonds, X], INVITATION), game);
    assert_eq!(after(&[P, bid(2, Strain::Notrump), X], DIAMONDS), diamonds);
    for major in [Suit::Hearts, Suit::Spades] {
        let theirs = bid(3, major);
        let four = bid(4, Suit::Clubs);
        // A stopper and both minors accepted; three-three; neither.
        assert_eq!(after(&[theirs], FIFTEEN), game);
        assert_eq!(after(&[theirs], "KQ32.K32.K32.432"), four);
        assert_eq!(after(&[theirs], TWELVE), P);
        assert_eq!(after(&[theirs, P, P], INVITATION), P);
        assert_eq!(after(&[theirs, four, P], INVITATION), P);
        assert_eq!(after(&[theirs, four, P], DIAMONDS), bid(4, Suit::Diamonds));
        assert_eq!(
            after(&[theirs, four, P, bid(4, Suit::Diamonds), P], TWELVE),
            P
        );
    }
}

/// `2♠!` never reads as spades, and under the either-minor treatment it
/// promises neither minor by itself; `3♣` is always six clubs.
#[test]
fn the_minor_invitations_read_as_what_they_show() {
    for route in ROUTES {
        let system = routed(route).bind();
        let partner = |call, suit| {
            system
                .infer(
                    RelativeVulnerability::NONE,
                    &[bid(1, Suit::Clubs), P, call, P],
                )
                .get(Relative::Partner)
                .length(suit)
        };
        let two_spades = bid(2, Suit::Spades);
        assert!(partner(two_spades, Suit::Spades).max <= 3, "{route:?}");
        assert_eq!(partner(bid(3, Suit::Clubs), Suit::Clubs).min, 6);
        let minors = [Suit::Diamonds, Suit::Clubs].map(|minor| partner(two_spades, minor).min);
        match route {
            ClubInvite::TwoSpades => assert_eq!(minors, [0, 0]),
            ClubInvite::BothMinors => assert_eq!(minors, [4, 4]),
            ClubInvite::ClubLed => assert_eq!(minors, [0, 5]),
            ClubInvite::Direct | ClubInvite::Negative => assert_eq!(minors[0], 6),
        }
    }
}

/// The club-led `2♠!` (round 19): who bids it, opener's two ways to decline,
/// and the diamond-led invitations through the negative.
#[test]
fn the_club_led_invitation() {
    let system = routed(ClubInvite::ClubLed);
    let game = bid(3, Strain::Notrump);
    let opened = [bid(1, Suit::Clubs), P];
    let two_spades = bid(2, Suit::Spades);
    let negative = bid(1, Suit::Diamonds);
    let (clubs, diamonds) = (bid(3, Suit::Clubs), bid(3, Suit::Diamonds));
    let decline = bid(2, Strain::Notrump);
    // Five clubs and a short suit, 9–11: with four diamonds, five, or none.
    for hand in ["2.K32.Q432.KQ432", "2.32.K5432.KQ432", "K32.Q32.2.KQ432"] {
        assert_eq!(best(&system, &opened, hand), two_spades, "{hand}");
    }
    // A 2=2=4=5 ten stays in the notrump ladder; the diamond-led two-suiter
    // and the six-card diamond hand are the negative's.
    assert_eq!(
        best(&system, &opened, "32.K2.Q432.KQ432"),
        bid(1, Strain::Notrump)
    );
    assert_eq!(best(&system, &opened, "2.K32.KQ432.Q432"), negative);
    assert_eq!(best(&system, &opened, DIAMONDS), negative);
    // Opener declines in `3♣` on three clubs and in `2NT` on two; game on
    // 15, or on 14 with three clubs, as over the page's `3♣`.
    let invited = [bid(1, Suit::Clubs), P, two_spades, P];
    let after = |tail: &[Call], hand| best(&system, &[invited.as_slice(), tail].concat(), hand);
    assert_eq!(after(&[], "KQ32.KJ32.32.K32"), clubs);
    assert_eq!(after(&[], TWELVE), decline);
    assert_eq!(after(&[], FIFTEEN), game);
    assert_eq!(after(&[], FOURTEEN_CLUBS), game);
    assert_eq!(after(&[], FOURTEEN_DIAMONDS), decline);
    assert_eq!(after(&[], SLAM), bid(6, Suit::Clubs));
    assert_eq!(after(&[], "AKJ32.AK2.K32.32"), bid(3, Suit::Spades));
    // Over `2NT`: six clubs, five diamonds, else it plays.
    let declined = [decline, P];
    assert_eq!(after(&declined, INVITATION), clubs);
    assert_eq!(after(&declined, "2.32.K5432.KQ432"), diamonds);
    assert_eq!(after(&declined, "2.K32.Q432.KQ432"), P);
    assert_eq!(after(&[clubs, P], INVITATION), P);
    // Through the negative, over `1M`: `3♦` on six diamonds, `3♣!` on five
    // diamonds and four clubs (six-four included); a 7-count bids `2♦`.
    let rebid = [bid(1, Suit::Clubs), P, negative, P, bid(1, Suit::Hearts), P];
    assert_eq!(best(&system, &rebid, DIAMONDS), diamonds);
    assert_eq!(best(&system, &rebid, "2.K32.KQ432.Q432"), clubs);
    assert_eq!(best(&system, &rebid, "2.32.KQ5432.Q432"), clubs);
    assert_eq!(
        best(&system, &rebid, "2.432.KQ432.Q432"),
        bid(2, Suit::Diamonds)
    );
    // Opener places it: pass on clubs two longer than diamonds, else `3♦`.
    let jumped = [rebid.as_slice(), &[clubs, P]].concat();
    assert_eq!(best(&system, &jumped, "K32.KQ32.32.KJ32"), P);
    assert_eq!(best(&system, &jumped, "K32.KQ32.432.KJ2"), diamonds);
    assert_eq!(best(&system, &jumped, "32.KQ32.K32.KJ32"), diamonds);
    assert_eq!(best(&system, &jumped, "K2.KQ32.K32.KJ32"), game);
    // Over opener's `2♣` the diamond hand bids the widened `2♦`.
    let two_clubs = [bid(1, Suit::Clubs), P, negative, P, bid(2, Suit::Clubs), P];
    assert_eq!(best(&system, &two_clubs, DIAMONDS), bid(2, Suit::Diamonds));
}

/// `2♠!` with both minors: who bids it, opener's preference, and the
/// one-minor invitations through the negative.
#[test]
fn the_invitation_in_both_minors() {
    let system = routed(ClubInvite::BothMinors);
    let game = bid(3, Strain::Notrump);
    let opened = [bid(1, Suit::Clubs), P];
    let two_spades = bid(2, Suit::Spades);
    let (clubs, diamonds) = (bid(3, Suit::Clubs), bid(3, Suit::Diamonds));
    // Five-four in the minors and 9–11, a 2=2=5=4 ten included: the page
    // bids `1NT` on that one and the negative on the 1=3=5=4.
    for hand in ["32.K2.KQ432.Q432", "2.K32.KQ432.Q432", "2.K32.Q432.Q65432"] {
        assert_eq!(best(&system, &opened, hand), two_spades, "{hand}");
    }
    let page = routed(ClubInvite::Direct);
    assert_eq!(
        best(&page, &opened, "32.K2.KQ432.Q432"),
        bid(1, Strain::Notrump)
    );
    assert_eq!(
        best(&page, &opened, "2.K32.KQ432.Q432"),
        bid(1, Suit::Diamonds)
    );
    // Opener: the longer minor, clubs on equal length; game on 15; a major;
    // the slam.
    let invited = [bid(1, Suit::Clubs), P, two_spades, P];
    let after = |tail: &[Call], hand| best(&system, &[invited.as_slice(), tail].concat(), hand);
    assert_eq!(after(&[], TWELVE), diamonds);
    assert_eq!(after(&[], "KQ32.KJ32.32.K32"), clubs);
    assert_eq!(after(&[], "KQ32.KJ2.K32.432"), clubs);
    assert_eq!(after(&[], FIFTEEN), game);
    assert_eq!(after(&[], "AKJ32.AQ2.K32.32"), bid(3, Suit::Spades));
    assert_eq!(after(&[], SLAM), bid(6, Strain::Notrump));
    // Responder corrects `3♣` on six diamonds only.
    assert_eq!(after(&[clubs, P], "2.K2.KQJ432.Q432"), diamonds);
    assert_eq!(after(&[clubs, P], "32.K2.KQ432.Q432"), P);
    assert_eq!(after(&[diamonds, P], "2.K32.Q432.Q65432"), P);
    assert_eq!(after(&[clubs, P, diamonds, P], TWELVE), P);
    // Doubled, the system is on.
    let doubled = [bid(1, Suit::Clubs), P, two_spades, X];
    assert_eq!(best(&system, &doubled, TWELVE), diamonds);
    // The one-minor invitations jump over `1M`, and opener answers them.
    let rebid = [
        bid(1, Suit::Clubs),
        P,
        bid(1, Suit::Diamonds),
        P,
        bid(1, Suit::Hearts),
        P,
    ];
    assert_eq!(best(&system, &rebid, INVITATION), clubs);
    assert_eq!(best(&system, &rebid, DIAMONDS), diamonds);
    assert_ne!(
        best(&routed(ClubInvite::Negative), &rebid, DIAMONDS),
        diamonds
    );
    let jumped = [rebid.as_slice(), &[diamonds, P]].concat();
    assert_eq!(best(&system, &jumped, TWELVE), P);
    assert_eq!(best(&system, &jumped, FIFTEEN), game);
    assert_eq!(best(&system, &jumped, FOURTEEN_DIAMONDS), game);
    assert_eq!(best(&system, &jumped, FOURTEEN_CLUBS), P);
}

/// `1♣ - 1♦ - 2♣ - 2♦`: 7–9 on the page, 7–11 where the diamond invitation
/// has no jump; opener's answer is the same table under every treatment.
#[test]
fn the_diamond_rebid_over_two_clubs() {
    let rebid = [
        bid(1, Suit::Clubs),
        P,
        bid(1, Suit::Diamonds),
        P,
        bid(2, Suit::Clubs),
        P,
    ];
    let two_diamonds = bid(2, Suit::Diamonds);
    assert_eq!(
        best(&routed(ClubInvite::BothMinors), &rebid, DIAMONDS),
        two_diamonds
    );
    assert_eq!(best(&routed(ClubInvite::Direct), &rebid, DIAMONDS), P);
    let game = bid(3, Strain::Notrump);
    let invite = bid(2, Strain::Notrump);
    let shown = [rebid.as_slice(), &[two_diamonds, P]].concat();
    for route in ROUTES {
        let system = routed(route);
        assert_eq!(best(&system, &rebid, "32.K2.QJ5432.432"), two_diamonds);
        // Opener: game on 16, the invitation on 14, six clubs and a
        // singleton, else pass.
        assert_eq!(best(&system, &shown, "A2.KJ2.Q2.AQ5432"), game);
        assert_eq!(best(&system, &shown, "A2.KJ2.32.AQ5432"), invite);
        assert_eq!(
            best(&system, &shown, "A32.K32.2.KJ5432"),
            bid(3, Suit::Clubs)
        );
        assert_eq!(best(&system, &shown, "A2.K32.432.KJ432"), P);
        // Responder over the invitation: game on 9, six diamonds, else pass.
        let invited = [shown.as_slice(), &[invite, P]].concat();
        assert_eq!(best(&system, &invited, DIAMONDS), game);
        assert_eq!(
            best(&system, &invited, "32.K2.QJ5432.432"),
            bid(3, Suit::Diamonds)
        );
        assert_eq!(best(&system, &invited, "432.K2.QJ432.432"), P);
    }
}
