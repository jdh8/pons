use super::super::tests::{best_call_with, call};
use crate::bidding::agreements::Agreements;
use crate::bidding::american::LebensohlStyle;
use contract_bridge::Strain;
use contract_bridge::auction::Call;

/// Best call with the advance-of-double sohl pinned to `style`
fn advance(style: LebensohlStyle, auction: &[Call], hand: &str) -> (Call, bool) {
    let mut arm = Agreements::default();
    arm.defense.advance_sohl_style = style;
    best_call_with(&arm, auction, hand)
}

/// `(2♦) X -` — partner doubled their weak two, advancer to act
fn over_2d() -> [Call; 3] {
    [call(2, Strain::Diamonds), Call::Double, Call::Pass]
}

#[test]
fn off_keeps_the_flat_advance_no_relay() {
    // Default Off: a weak six-club hand bids the natural 3♣ (advance_double),
    // not the 2NT relay — the toggle gates the new structure.
    let (c, _) = advance(LebensohlStyle::Off, &over_2d(), "32.43.32.KQ9876");
    assert_eq!(c, call(3, Strain::Clubs));
}

#[test]
fn plain_weak_long_suit_relays_then_completes() {
    // Plain: weak hand (6 HCP), six clubs → 2NT relay; doubler forced to 3♣.
    let (c, floored) = advance(LebensohlStyle::Plain, &over_2d(), "J2.43.32.KQ9876");
    assert_eq!(c, call(2, Strain::Notrump));
    assert!(!floored, "the relay must come from the book");

    let relayed = [
        call(2, Strain::Diamonds),
        Call::Double,
        Call::Pass,
        call(2, Strain::Notrump),
        Call::Pass,
    ];
    let (completion, _) = advance(LebensohlStyle::Plain, &relayed, "AKJ2.KQ52.4.A532");
    assert_eq!(completion, call(3, Strain::Clubs));
}

#[test]
fn plain_forcing_three_level_is_a_book_node() {
    // Plain: five spades and game values → forcing 3♠ (a jump over 2♦),
    // never a weak partscore.
    let (c, floored) = advance(LebensohlStyle::Plain, &over_2d(), "KQT95.A43.32.J32");
    assert_eq!(c, call(3, Strain::Spades));
    assert!(!floored, "the forcing 3-level bid must come from the book");
}

#[test]
fn transfer_shows_spades_through_their_hearts() {
    // Transfer: over (2♥), five spades and game values transfer *through*
    // hearts — 3♦ shows spades (not diamonds), a book node.
    let over_2h = [call(2, Strain::Hearts), Call::Double, Call::Pass];
    let (c, floored) = advance(LebensohlStyle::Transfer, &over_2h, "AKQ65.43.K32.J32");
    assert_eq!(c, call(3, Strain::Diamonds));
    assert!(!floored, "the transfer must come from the book");
}

#[test]
fn transfer_doubler_bids_game_not_partscore() {
    // After (2♥) X - 3♦ (transfer to spades), the doubler with a fit bids
    // the spade *game*, never a 3♠ partscore.
    let auction = [
        call(2, Strain::Hearts),
        Call::Double,
        Call::Pass,
        call(3, Strain::Diamonds),
        Call::Pass,
    ];
    let (c, _) = advance(LebensohlStyle::Transfer, &auction, "AK52.4.A432.K432");
    assert_eq!(c, call(4, Strain::Spades));
}

#[test]
fn transfer_cue_is_stayman() {
    // (2♥) X - 3♥ is the cue = Stayman; the doubler shows a 4-card major.
    // (Over (2♦) the cue slot is freed for the Smolen 3♣-Stayman instead.)
    let auction = [
        call(2, Strain::Hearts),
        Call::Double,
        Call::Pass,
        call(3, Strain::Hearts),
        Call::Pass,
    ];
    let (c, floored) = advance(LebensohlStyle::Transfer, &auction, "AQ32.K32.4.KJ432");
    assert_eq!(c, call(3, Strain::Spades));
    assert!(!floored, "the Stayman answer must come from the book");
}

#[test]
fn penalty_pass_sits_for_the_double() {
    // A trump stack in their suit (five spades over 2♠) has no constructive
    // call — the book's terminal Pass leaves the takeout double in for
    // penalty, exactly as the flat ladder would.
    let over_2s = [call(2, Strain::Spades), Call::Double, Call::Pass];
    let (c, floored) = advance(LebensohlStyle::Plain, &over_2s, "KQJ95.J32.432.32");
    assert_eq!(c, Call::Pass);
    assert!(!floored, "the sign-off Pass must come from the book node");
}

#[test]
fn transfer_over_2d_is_three_club_stayman() {
    // (2♦) X -: Transfer's (2♦)-only Smolen leg bids 3♣-Stayman for a 4-4
    // majors GF advancer, a book node (over (2♥)/(2♠) it is plain Cohen, whose
    // 3♣ is not Stayman).
    let (c, floored) = advance(LebensohlStyle::Transfer, &over_2d(), "AQ32.KJ32.A2.432");
    assert_eq!(c, call(3, Strain::Clubs));
    assert!(!floored, "the Stayman bid must come from the book");
}

#[test]
fn transfer_over_2h_is_plain_cohen() {
    // Over (2♥) Transfer is plain Cohen: a 5-spade GF transfers *through*
    // hearts — 3♦ shows spades, a book node (the diamond Smolen leg only
    // fires over (2♦)).
    let over_2h = [call(2, Strain::Hearts), Call::Double, Call::Pass];
    let (c, floored) = advance(LebensohlStyle::Transfer, &over_2h, "AKQ65.43.K32.J32");
    assert_eq!(c, call(3, Strain::Diamonds));
    assert!(!floored, "the transfer must come from the book");
}

/// Best call with `defense.advance_sohl_doubled` on
fn doubled(auction: &[Call], hand: &str) -> (Call, bool) {
    let mut arm = Agreements::default();
    arm.defense.advance_sohl_doubled = true;
    best_call_with(&arm, auction, hand)
}

/// `(2x) X - 2NT - 3♣ (X)` — they doubled the puppet, advancer to act
fn puppet_doubled(over: Strain) -> [Call; 7] {
    [
        call(2, over),
        Call::Double,
        Call::Pass,
        call(2, Strain::Notrump),
        Call::Pass,
        call(3, Strain::Clubs),
        Call::Double,
    ]
}

#[test]
fn doubled_puppet_is_the_floors_while_the_knob_is_off() {
    let auction = puppet_doubled(Strain::Diamonds);
    let (_, floored) = best_call_with(&Agreements::default(), &auction, "JT8763.T42.843.5");
    assert!(floored, "knob off, no node answers their double of 3♣");
}

#[test]
fn doubled_puppet_keeps_the_sign_off() {
    // The anchor hand: a one-count with six spades signs off over the double.
    let auction = puppet_doubled(Strain::Diamonds);
    let (c, floored) = doubled(&auction, "JT8763.T42.843.5");
    assert_eq!(c, call(3, Strain::Spades));
    assert!(!floored, "the sign-off must come from the book");
    // Clubs, or nowhere to go, pass and play it doubled.
    let (c, floored) = doubled(&auction, "43.T42.843.J8765");
    assert_eq!(c, Call::Pass);
    assert!(!floored, "the pass must come from the book");
}

#[test]
fn doubled_puppet_runs_to_four_diamonds_short_in_clubs() {
    // Forced, the relay may hold no five-card suit: 4=3=4=2 leaves 3♣
    // doubled for diamonds, and passes the puppet when nobody doubled.
    let auction = puppet_doubled(Strain::Spades);
    let hand = "J432.T42.Q843.52";
    let (c, _) = doubled(&auction, hand);
    assert_eq!(c, call(3, Strain::Diamonds));
    let mut clean = auction;
    clean[6] = Call::Pass;
    let (c, _) = doubled(&clean, hand);
    assert_eq!(c, Call::Pass);
    // Four clubs sit.
    let (c, _) = doubled(&auction, "J43.T4.Q843.6532");
    assert_eq!(c, Call::Pass);
}

#[test]
fn puppeteer_sits_for_advancers_pass_of_the_double() {
    let mut auction = puppet_doubled(Strain::Spades).to_vec();
    auction.extend([Call::Pass, Call::Pass]);
    let (c, floored) = doubled(&auction, "K.K76.AKQ86.K732");
    assert_eq!(c, Call::Pass);
    assert!(!floored, "the sit must come from the book");
    // Six diamonds beside a singleton club run.
    let (c, _) = doubled(&auction, "AQJ.Q98.AK7643.Q");
    assert_eq!(c, call(3, Strain::Diamonds));
}

#[test]
fn doubled_relay_is_still_completed() {
    let auction = [
        call(2, Strain::Hearts),
        Call::Double,
        Call::Pass,
        call(2, Strain::Notrump),
        Call::Double,
    ];
    let (c, floored) = doubled(&auction, "AKJ2.4.KQ52.A532");
    assert_eq!(c, call(3, Strain::Clubs));
    assert!(!floored, "the completion must come from the book");
    // … and advancer's rebid table follows it, doubled again or not.
    for rho in [Call::Pass, Call::Double] {
        let mut auction = auction.to_vec();
        auction.extend([call(3, Strain::Clubs), rho]);
        let (c, floored) = doubled(&auction, "Q8763.42.843.T52");
        assert_eq!(c, call(3, Strain::Spades));
        assert!(!floored, "the sign-off must come from the book");
    }
}
