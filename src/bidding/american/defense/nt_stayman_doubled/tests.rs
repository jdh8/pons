use super::super::tests::call;
use crate::bidding::agreements::Agreements;
use crate::bidding::american::{american, american_instinct};
use crate::bidding::inference::Inferences;
use crate::bidding::{Partnership, Relative, System};
use contract_bridge::auction::{Call, RelativeVulnerability};
use contract_bridge::{Hand, Strain, Suit};
use std::sync::LazyLock;

const P: Call = Call::Pass;
const X: Call = Call::Double;
const XX: Call = Call::Redouble;
const NT: Call = call(1, Strain::Notrump);
const C1: Call = call(1, Strain::Clubs);
const D1: Call = call(1, Strain::Diamonds);
const C2: Call = call(2, Strain::Clubs);
const D2: Call = call(2, Strain::Diamonds);
const H2: Call = call(2, Strain::Hearts);
const S2: Call = call(2, Strain::Spades);
const NT3: Call = call(3, Strain::Notrump);

/// `(1♣) 1NT - 2♣ (X)` — the overcaller to act
const OVER_CLUB: [Call; 5] = [C1, NT, P, C2, X];
/// `(1♦) 1NT - 2♣ (X)` — the overcaller to act
const OVER_DIAMOND: [Call; 5] = [D1, NT, P, C2, X];

fn on() -> Agreements {
    let mut agreements = Agreements::default();
    agreements.defense.nt_overcall_stayman_doubled = true;
    agreements
}

// Built once: binding a system costs far more than a classification.
static AMERICAN_ON: LazyLock<Partnership> = LazyLock::new(|| american(&on()).bind());
static LADDER_ON: LazyLock<Partnership> = LazyLock::new(|| american_instinct(&on()).bind());
static LADDER_OFF: LazyLock<Partnership> =
    LazyLock::new(|| american_instinct(&Agreements::default()).bind());

/// The auction continued by `tail`
fn with(auction: &[Call], tail: &[Call]) -> Vec<Call> {
    [auction, tail].concat()
}

/// The call `partnership` makes, and whether the keyless floor made it
///
/// A table without mass reads as a pass, as at the table.
fn chosen(partnership: &Partnership, auction: &[Call], hand: &str) -> (Call, bool) {
    let hand: Hand = hand.parse().expect("valid test hand");
    let (logits, provenance) = partnership
        .classify_with_provenance(hand, RelativeVulnerability::NONE, auction)
        .expect("a legal auction classifies");
    let floored = provenance.depth == 0 && provenance.fallback.is_some();
    if !logits.has_mass() {
        return (P, floored);
    }
    let best = (&logits.0)
        .into_iter()
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).expect("logits are never NaN"))
        .map(|(call, _)| call)
        .expect("array is never empty");
    (best, floored)
}

/// The call the knob-on book makes, asserting it came from the book on both
/// arms
#[track_caller]
fn book(auction: &[Call], hand: &str) -> Call {
    let (call, floored) = chosen(&AMERICAN_ON, auction, hand);
    assert!(!floored, "{hand} at {auction:?} must come from the book");
    let ladder = chosen(&LADDER_ON, auction, hand);
    assert_eq!(ladder, (call, false), "{hand} at {auction:?}: ladder arm");
    call
}

/// The call the ladder arm makes with the knob off, and whether it floored
fn ladder_off(auction: &[Call], hand: &str) -> (Call, bool) {
    chosen(&LADDER_OFF, auction, hand)
}

fn read(system: System, auction: &[Call]) -> Inferences {
    system.bind().infer(RelativeVulnerability::NONE, auction)
}

#[test]
fn overcaller_answers_the_doubled_stayman() {
    for (auction, hand, off, answer) in [
        (OVER_CLUB, "AK92.K94.AJ5.Q65", P, S2),
        (OVER_CLUB, "62.KQ95.AKJ5.A83", P, H2),
        // Both majors: hearts first.
        (OVER_CLUB, "AK62.AQ53.Q6.Q64", P, H2),
        (OVER_CLUB, "K62.K95.AKJ5.A83", P, D2),
        (OVER_CLUB, "A2.K32.A32.KQ876", P, XX),
        (OVER_CLUB, "AQJ6.AQ4.32.AJT5", NT3, S2),
        // No club stopper: the pass hides the hearts.
        (OVER_DIAMOND, "AQ2.KQ32.AQ32.32", P, P),
    ] {
        assert_eq!(ladder_off(&auction, hand), (off, true), "{hand} off");
        assert_eq!(book(&auction, hand), answer, "{hand} on");
        // The seat fan: the same answer behind two passes.
        assert_eq!(book(&with(&[P, P], &auction), hand), answer, "{hand} fan");
    }
}

#[test]
fn the_stopperless_pass_is_re_asked_and_answered() {
    let reask = with(&OVER_DIAMOND, &[P, P]);
    assert_eq!(ladder_off(&reask, "KQ32.A32.5432.43"), (P, true));
    assert_eq!(book(&reask, "KQ32.A32.5432.43"), XX);
    let answer = with(&reask, &[XX, P]);
    assert_eq!(book(&answer, "AQ32.K32.KQJ.432"), S2);
}

#[test]
fn stayman_bidder_is_systems_on_over_the_answer() {
    let spades = with(&OVER_CLUB, &[S2, P]);
    assert_eq!(ladder_off(&spades, "7654.875.K9732.8"), (P, true));
    assert_eq!(book(&spades, "7654.875.K9732.8"), P);

    let diamonds = with(&OVER_CLUB, &[D2, P]);
    assert_eq!(book(&diamonds, "KJ54.Q754.K97.83"), NT3);

    // Their second double is stripped too, and so is a first double of the
    // answer.
    for doubled in [with(&OVER_CLUB, &[D2, X]), vec![C1, NT, P, C2, P, D2, X]] {
        assert_eq!(book(&doubled, "KJ54.Q754.K97.83"), NT3, "{doubled:?}");
        assert_eq!(book(&doubled, "J5432.Q543.2.432"), H2, "{doubled:?}");
        // No rule of the uncontested table fits: under the rebase that reads
        // as a pass, and the floor is not consulted.
        assert_eq!(book(&doubled, "J432.Q432.32.432"), P, "{doubled:?}");
    }
    let doubled = with(&OVER_CLUB, &[D2, X]);
    assert_eq!(ladder_off(&doubled, "KJ54.Q754.K97.83"), (P, true));
    assert_eq!(ladder_off(&doubled, "J5432.Q543.2.432"), (P, true));
    assert_eq!(ladder_off(&doubled, "J432.Q432.32.432"), (P, true));
}

/// The sibling auctions the package leaves alone: each stays with the floor.
#[test]
fn the_siblings_stay_with_the_floor() {
    let clubs3 = call(3, Strain::Clubs);
    for auction in [
        // Their overcall of the Stayman, and their double of a transfer.
        vec![C1, NT, P, C2, D2],
        vec![C1, NT, P, D2, X],
        // Their bid after the stopperless pass, and over the answer.
        with(&OVER_CLUB, &[P, D2]),
        with(&OVER_CLUB, &[S2, clubs3]),
        // The pass of the business redouble.
        with(&OVER_CLUB, &[XX, P]),
        // The balancing `1NT`, which the graft does not key either.
        vec![C1, P, P, NT, P, C2, X],
    ] {
        for hand in ["KQ32.A32.5432.43", "AK92.K94.AJ5.Q65"] {
            let (_, floored) = chosen(&LADDER_ON, &auction, hand);
            assert!(floored, "{hand} at {auction:?} must reach the floor");
        }
    }
}

#[test]
fn the_answers_read_as_stayman() {
    for system in [american, american_instinct] {
        let answer = |agreements: &Agreements, made: Call| {
            *read(system(agreements), &with(&OVER_CLUB, &[made, P])).announced(Relative::Partner)
        };
        let off = answer(&Agreements::default(), D2);
        assert!(off.length(Suit::Diamonds).min >= 4, "off, 2♦ is natural");

        let denial = answer(&on(), D2);
        assert!(denial.length(Suit::Hearts).max <= 3);
        assert!(denial.length(Suit::Spades).max <= 3);
        assert!(denial.length(Suit::Diamonds).min < 4, "2♦ is artificial");
        assert!(answer(&on(), H2).length(Suit::Hearts).min >= 4);
        assert!(answer(&on(), S2).length(Suit::Spades).min >= 4);
        assert!(answer(&on(), XX).length(Suit::Clubs).min >= 5);

        // `2♣` itself still names no suit.
        let ask = *read(system(&on()), &OVER_CLUB).announced(Relative::Partner);
        for suit in Suit::ASC {
            assert_eq!(ask.length(suit).min, 0, "{suit:?}");
        }
    }
}

/// The package is ours alone (`common::mirror_agreements`): when *they*
/// overcall `1NT` and we double their `2♣`, the answer keeps its reading.
#[test]
fn their_answer_to_our_double_keeps_the_floor_reading() {
    for tail in [
        &[D2][..],
        &[H2],
        &[S2],
        &[XX],
        &[P, P, XX],
        &[P, P, XX, P, D2],
    ] {
        // `1♣ (1NT) - (2♣) X (2♦)` and its like — our side to act.
        let auction = with(&OVER_CLUB, tail);
        assert_eq!(
            read(american(&on()), &auction),
            read(american(&Agreements::default()), &auction),
            "{tail:?}",
        );
    }
}

/// How many guarded entries the defensive book keys at `(1t) 1NT - 2♣`
fn entries(agreements: &Agreements, theirs: Suit) -> usize {
    let key = [call(1, Strain::from(theirs)), NT, P, C2];
    super::super::defensive(agreements)
        .fallbacks()
        .into_iter()
        .filter(|(node, ..)| **node == key)
        .count()
}

#[test]
fn the_gate_follows_the_systems_on_graft() {
    // Off: the double belongs to the floor.
    for theirs in Suit::ASC {
        assert_eq!(entries(&Agreements::default(), theirs), 0, "{theirs:?}");
        assert!(entries(&on(), theirs) > 0, "{theirs:?}");
    }

    // Gladiator's `2♣` over their major is the relay, not Stayman.
    let mut gladiator = on();
    gladiator.decision.reading.nt_overcall_gladiator = true;
    for theirs in [Suit::Hearts, Suit::Spades] {
        assert_eq!(entries(&gladiator, theirs), 0, "{theirs:?}");
    }
    for theirs in [Suit::Clubs, Suit::Diamonds] {
        assert!(entries(&gladiator, theirs) > 0, "{theirs:?}");
    }

    // No graft, nothing to rebase onto.
    let mut systems_off = on();
    systems_off.decision.reading.nt_overcall_systems_on = false;
    for theirs in Suit::ASC {
        assert_eq!(entries(&systems_off, theirs), 0, "{theirs:?}");
    }
}
