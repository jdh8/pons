use super::super::tests::{best_call, best_call_with, call};
use crate::bidding::agreements::Agreements;
use contract_bridge::Strain;
use contract_bridge::auction::Call;

// --- Competition over our 2♣ Stayman (Side A) + defense to theirs (Side B) ---

#[test]
fn stayman_doubled_opener_bids_major_with_stopper() {
    // 1NT - 2♣ (X): 4 hearts + a club stopper → 2♥ (the major + stopper).
    let auction = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Double,
    ];
    let (c, floored) = best_call(&auction, "A32.KQ32.A32.K32");
    assert_eq!(c, call(2, Strain::Hearts));
    assert!(!floored, "the coded answer must come from the book");
}

#[test]
fn stayman_doubled_opener_passes_without_stopper() {
    // 1NT - 2♣ (X): 4 hearts but NO club stopper → Pass (denies the stopper;
    // the major waits for responder's re-ask).
    let auction = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Double,
    ];
    let (c, floored) = best_call(&auction, "AQ2.KQ32.AQ32.32");
    assert_eq!(c, Call::Pass);
    assert!(!floored, "the stopper-denying pass must come from the book");
}

#[test]
fn stayman_doubled_opener_redoubles_with_clubs() {
    // 1NT - 2♣ (X): five good clubs → XX (business, play 2♣XX).
    let auction = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Double,
    ];
    let (c, _) = best_call(&auction, "A2.K32.A32.KQ876");
    assert_eq!(c, Call::Redouble);
}

#[test]
fn stayman_doubled_reask_is_forcing() {
    // 1NT - 2♣ (X) - -: responder re-asks with XX (4 spades).
    let reask = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Double,
        Call::Pass,
        Call::Pass,
    ];
    let (c, floored) = best_call(&reask, "KQ32.A32.A32.432");
    assert_eq!(c, Call::Redouble);
    assert!(!floored, "the re-ask must come from the book");
    // … XX -: opener is forced to answer (no Pass), 4 spades → 2♠.
    let answer = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Double,
        Call::Pass,
        Call::Pass,
        Call::Redouble,
        Call::Pass,
    ];
    let (c, floored) = best_call(&answer, "AQ32.K32.KQ2.432");
    assert_eq!(c, call(2, Strain::Spades));
    assert!(!floored, "the forced re-answer must come from the book");
}

#[test]
fn stayman_overcalled_opener_bids_major() {
    // 1NT - 2♣ (2♦): 4 hearts → 2♥ (natural, outranks diamonds).
    let auction = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Clubs),
        call(2, Strain::Diamonds),
    ];
    let (c, floored) = best_call(&auction, "A32.KQ32.K32.A32");
    assert_eq!(c, call(2, Strain::Hearts));
    assert!(!floored, "the natural major must come from the book");
}

#[test]
fn stayman_overcalled_opener_doubles_their_suit() {
    // 1NT - 2♣ (2♦): no biddable major, length in diamonds → X (cards).
    let auction = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Clubs),
        call(2, Strain::Diamonds),
    ];
    let (c, _) = best_call(&auction, "K32.K32.AQ32.A32");
    assert_eq!(c, Call::Double);
}

#[test]
fn defense_to_their_stayman_doubles_clubs() {
    // (1NT) - (2♣ Stayman): our 4th-hand X = lead-directing clubs (5+ good).
    let mut arm = Agreements::default();
    arm.defense.stayman_defense_enabled = true;
    let auction = [call(1, Strain::Notrump), Call::Pass, call(2, Strain::Clubs)];
    let (c, floored) = best_call_with(&arm, &auction, "A2.K32.A32.KQ876");
    assert_eq!(c, Call::Double);
    assert!(
        !floored,
        "the lead-directing X must come from the defense book"
    );
}

#[test]
fn defense_to_their_stayman_leaves_other_hands_to_the_floor() {
    // (1NT) - (2♣): a natural spade overcall is not the book's — the node
    // rejects it and the floor answers exactly as with the defense off.
    let mut arm = Agreements::default();
    arm.defense.stayman_defense_enabled = true;
    let auction = [call(1, Strain::Notrump), Call::Pass, call(2, Strain::Clubs)];
    let hand = "KQJ976.K32.A2.32";
    let (c, floored) = best_call_with(&arm, &auction, hand);
    assert!(floored, "a non-X hand must fall through to the floor");
    let mut off = Agreements::default();
    off.defense.stayman_defense_enabled = false;
    assert_eq!(c, best_call_with(&off, &auction, hand).0);
}

#[test]
fn stayman_double_advancer_raises_only_weak() {
    // (1NT) - (2♣) X (2♥): the lead-directing X's advancer raises 3♣ only on
    // a weak fit, defends with values, and leaves a five-card side suit to the
    // floor.
    let mut arm = Agreements::default();
    arm.defense.stayman_defense_enabled = true;
    let auction = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Double,
        call(2, Strain::Hearts),
    ];
    let (c, floored) = best_call_with(&arm, &auction, "8643.J72.94.8765");
    assert_eq!((c, floored), (call(3, Strain::Clubs), false));
    let (c, floored) = best_call_with(&arm, &auction, "K43.Q72.K94.8765");
    assert_eq!((c, floored), (Call::Pass, false));
    let (_, floored) = best_call_with(&arm, &auction, "KQJ76.Q72.94.876");
    assert!(floored, "a five-card side suit belongs to the floor");
}

#[test]
fn stayman_doubler_passes_notrump_and_doubles_the_cue() {
    // (1NT) - (2♣) X (2♠) - (3NT): the lead is asked for, so pass;
    // (1NT) - (2♣) X (2♥) - (3♣): double their cue of our suit.
    let mut arm = Agreements::default();
    arm.defense.stayman_defense_enabled = true;
    let hand = "K4.Q72.J94.AQJ76";
    let prefix = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Double,
    ];
    let over = |answer, theirs| {
        let mut auction = prefix.to_vec();
        auction.extend([call(2, answer), Call::Pass, theirs]);
        best_call_with(&arm, &auction, hand)
    };
    assert_eq!(
        over(Strain::Spades, call(3, Strain::Notrump)),
        (Call::Pass, false)
    );
    assert_eq!(
        over(Strain::Hearts, call(3, Strain::Clubs)),
        (Call::Double, false)
    );
}
