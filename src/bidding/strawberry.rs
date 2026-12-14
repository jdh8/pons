//! Strawberry Polish Club (<https://polish.club/>)
//!
//! [`strawberry()`] assembles a [`System`] for jdh8's Polish Club: a forcing,
//! three-way `1♣`, a wide natural `1♦` (11–20), limited five-card majors
//! (11–16) and a strong notrump.  It is a system of its own, not a variant of
//! [`american()`][crate::bidding::american::american()]: the opening table and the `1♣`
//! structure are authored here from the book, one module per chapter.
//!
//! # What is authored
//!
//! | Chapter | Module | State |
//! | --- | --- | --- |
//! | Openings | [`openings`][crate::bidding::strawberry::openings] | the one level, `1NT`, the Multi `2♦`, Muiderberg `2M` and the three-level preempts; the other two-level openings, the gambling `3NT` and Namyats are owed |
//! | Muiderberg `2M` | `muiderberg` | the page's tables; the bars and continuations it leaves out are jdh8's round-14 defaults |
//! | Multi `2♦` | `two_diamonds` | the page's `2NT` table; the rest of the structure is the house champion's, **borrowed** |
//! | Polish `1♣` | `one_club` | responses, opener's rebids, part of round two; most of Checkback Gladiator is owed |
//! | `1♣` contested | `competition` | their double, one-level overcall and `2♣`: the Cachalot transfers, opener's rebids, systems on over `(2♣)`; over their weak jump the house Transfer Lebensohl, borrowed; the redouble's structure, Landik and `(2NT)` and above are owed |
//! | `1♦`, `1♥`, `1♠` | — | **borrowed** from the house book (see below) |
//! | Strong `1NT` | — | the house structure, which the book shares |
//!
//! `docs/strawberry.md` is the ledger: the census against the book, the holes
//! ranked, and the measurement.
//!
//! # Borrowed chapters
//!
//! A chapter not yet authored is grafted from the house book (`BORROWED`):
//! the responses to that opening, everything below them, and the competitive
//! tables over it.  That keeps the system playable and makes a comparison
//! with [`american()`][crate::bidding::american::american()] price exactly the authored chapters.
//! It is not the book's meaning — `1M - 2♣` is a natural game force there,
//! where Strawberry's is a relay — so each chapter leaves the list in the
//! commit that authors it.  Under `1♣` the house tables read the opening as
//! natural clubs, so the Polish `1♣` stands on its own rows and the floor,
//! with one exception: `1♣ - 1M - 1NT` is the same 12–14 balanced hand in
//! both books, so the house XYZ tables below it are borrowed until Checkback
//! Gladiator is authored there — and borrowed again under the contested
//! `1NT` rebids that follow a transfer to the major.
//!
//! # The other two books
//!
//! The defensive book is the house's, taken whole: what we play when they
//! open does not depend on what we open.  The mirror book — how we read
//! *their* auctions — is the house book too, since an undeclared opponent
//! does not play a Polish club.

use super::agreements::Agreements;
use super::american;
use super::common::{mirror_agreements, with_floor_v6, with_instinct_floor};
use super::fallback::{Fallback, GuardPlan};
use super::features::{CompactConfig, ConventionCard};
use super::rows::{Package, compile_into};
use super::{Competitive, Constructive, System};
use contract_bridge::auction::Call;
use contract_bridge::{Bid, Strain};

mod competition;
mod muiderberg;
mod one_club;
pub mod openings;
mod two_diamonds;

/// The openings whose chapters are still the house book's
///
/// Each is grafted in every seat, constructive and competitive.  `1NT` is on
/// the list for good: the book's notrump structure is the house's.
const BORROWED: [Strain; 4] = [
    Strain::Diamonds,
    Strain::Hearts,
    Strain::Spades,
    Strain::Notrump,
];

/// Build Strawberry Polish Club as one side's [`System`]
///
/// The contested books stand on the same floor [`american()`][crate::bidding::american::american()]
/// uses, under the same convention card: no slot of that card expresses a
/// Polish club, so the net is told nothing about it and reads our `1♣` from
/// the opening rule's own projection.  A board they open is therefore bid
/// exactly as [`american()`][crate::bidding::american::american()] bids it.
///
/// ```
/// use pons::bidding::Bidder;
/// use pons::bidding::agreements::Agreements;
/// use contract_bridge::auction::{Call, RelativeVulnerability};
/// use contract_bridge::{Bid, Strain};
///
/// let partnership = pons::strawberry(&Agreements::default()).bind();
/// let hand = "AQ32.K53.QJ4.A92".parse().unwrap(); // 16 HCP, balanced
/// let logits = partnership
///     .classify(hand, RelativeVulnerability::NONE, &[])
///     .expect("an opening decision");
/// let best = (&logits.0)
///     .into_iter()
///     .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
///     .map(|(call, _)| call)
///     .unwrap();
/// assert_eq!(best, Call::Bid(Bid::new(1, Strain::Notrump)));
/// ```
#[must_use]
pub fn strawberry(agreements: &Agreements) -> System {
    with_floor_v6(
        book(agreements),
        CompactConfig::symmetric(&ConventionCard::capture(agreements)),
        agreements,
    )
}

/// [`strawberry`] on the deterministic [`instinct`][crate::bidding::instinct()] floor
///
/// The fully disclosable twin, and the arm that says what the learned floor
/// is worth under a book it was never trained on.
#[must_use]
pub fn strawberry_instinct(agreements: &Agreements) -> System {
    with_instinct_floor(book(agreements), agreements)
}

/// [`strawberry`] as the authored books alone, with no floor
///
/// A driver seating this passes whenever the books run out; it is what
/// `render-book` prints.
#[must_use]
pub fn strawberry_book(agreements: &Agreements) -> System {
    book(agreements)
}

/// Responder's weak-outlet floors under `1♣ (2♦♥♠)`: the natural two-level
/// suit and the `2NT` relay, each `(hcp, points)` as
/// `competition.natural_floor` and `competition.relay_floor`.  `None` grafts
/// the house's own (5 and 6 HCP).  Round 11 swept them opposite the 17+
/// opener, one snapshot per arm (`scripts/ab-strawberry-outlets.sh`): 6 and
/// 7 points, no HCP floor, the only arm positive on plain and PD (jdh8,
/// 2026-12-02).
const WEAK_OUTLETS: Option<[(u8, u8); 2]> = Some([(0, 6), (0, 7)]);

fn book(agreements: &Agreements) -> System {
    book_with(agreements, one_club::package())
}

/// [`book`] over a given `1♣` package: the tests build each
/// [`one_club::ClubInvite`] this way
fn book_with(agreements: &Agreements, one_club: Package) -> System {
    let house = american::book(agreements);
    let mut constructive = Constructive::new();
    let mut competitive = Competitive::new();
    compile_into(
        &mut constructive,
        agreements,
        &[openings::package(), one_club],
    );
    for strain in BORROWED {
        for passes in 0..=3 {
            let prefix: Vec<Call> = core::iter::repeat_n(Call::Pass, passes)
                .chain([Call::Bid(Bid::new(1, strain))])
                .collect();
            let collisions = constructive.graft(&prefix, &house.constructive, &prefix);
            debug_assert!(
                collisions.is_empty(),
                "borrowed chapter collides at {prefix:?}: {collisions:?}"
            );
            competitive.graft(&prefix, &house.competitive, &prefix);
        }
    }
    // The Multi `2♦`: the house champion structure, authored from the same
    // page, under our own opening whatever the house knob says.  The page's
    // `2NT` table then re-owns its nodes.
    let multi = {
        let mut lane = *agreements;
        lane.opening.multi_two_diamonds = true;
        lane.opening.multi_two_diamonds_champion = true;
        american::book(&lane)
    };
    for passes in 0..=3 {
        let prefix: Vec<Call> = core::iter::repeat_n(Call::Pass, passes)
            .chain([Call::Bid(Bid::new(2, Strain::Diamonds))])
            .collect();
        let collisions = constructive.graft(&prefix, &multi.constructive, &prefix);
        debug_assert!(
            collisions.is_empty(),
            "the borrowed Multi collides at {prefix:?}: {collisions:?}"
        );
        competitive.graft(&prefix, &multi.competitive, &prefix);
    }
    compile_into(
        &mut constructive,
        agreements,
        &[two_diamonds::package(), muiderberg::package()],
    );
    // `1♣ - 1M - 1NT`: the house rebid is this one, so its continuations fit.
    for major in [Strain::Hearts, Strain::Spades] {
        for passes in 0..=3 {
            let prefix: Vec<Call> = core::iter::repeat_n(Call::Pass, passes)
                .chain([
                    Call::Bid(Bid::new(1, Strain::Clubs)),
                    Call::Pass,
                    Call::Bid(Bid::new(1, major)),
                    Call::Pass,
                    Call::Bid(Bid::new(1, Strain::Notrump)),
                ])
                .collect();
            let collisions = constructive.graft(&prefix, &house.constructive, &prefix);
            debug_assert!(
                collisions.is_empty(),
                "borrowed checkback collides at {prefix:?}: {collisions:?}"
            );
            competitive.graft(&prefix, &house.competitive, &prefix);
        }
    }
    // The contested `1♣`, and under each `1NT` rebid that follows a shown
    // major the same house continuations.
    compile_into(&mut competitive, agreements, &[competition::package()]);
    for (theirs, ours, major) in competition::notrump_rebids() {
        let rebid = [Call::Pass, Call::Bid(Bid::new(1, Strain::Notrump))];
        for passes in 0..=3 {
            let opening = core::iter::repeat_n(Call::Pass, passes)
                .chain([Call::Bid(Bid::new(1, Strain::Clubs))]);
            let contested: Vec<Call> = opening.clone().chain([theirs, ours]).chain(rebid).collect();
            let uncontested: Vec<Call> = opening
                .chain([Call::Pass, Call::Bid(Bid::new(1, major.into()))])
                .chain(rebid)
                .collect();
            let collisions = competitive.graft(&contested, &house.constructive, &uncontested);
            debug_assert!(
                collisions.is_empty(),
                "borrowed checkback collides at {contested:?}: {collisions:?}"
            );
        }
    }
    // `1♣ (2♦♥♠)`: "treat `1♣ (2♣+)` like `1NT (2♣+)`", so the house
    // Transfer Lebensohl under `1NT (2x)`, as it stands: the subtree below
    // the overcall, and the overcall's guarded sections on the `1NT` node
    // (the row grammar's `after` tables).  Their `2♦` over our `1♣` is
    // natural whatever they play over our `1NT`, so with a declared Multi
    // there its leg comes from a house book that reads `1NT (2♦)` as
    // diamonds.
    // Every gate is figured opposite 15–17, three points above our `1♣`;
    // Rubinsohl and the three-point dial both failed to beat it (rounds 8
    // and 9, `park/strawberry-rubinsohl`).  `WEAK_OUTLETS` re-floors only
    // responder's weak outlets.
    let lane = WEAK_OUTLETS.map(|[natural, relay]| {
        let mut lane = *agreements;
        lane.competition.natural_floor = natural;
        lane.competition.relay_floor = relay;
        lane
    });
    let lane_house = lane.map(|lane| american::book(&lane).competitive);
    let lane = lane.as_ref().unwrap_or(agreements);
    let natural = lane.decision.their.two_diamonds_multi.then(|| {
        let mut natural = *lane;
        natural.decision.their.two_diamonds_multi = false;
        american::book(&natural).competitive
    });
    for overcall in [Strain::Diamonds, Strain::Hearts, Strain::Spades] {
        let source = match &natural {
            Some(natural) if overcall == Strain::Diamonds => natural,
            _ => lane_house.as_ref().unwrap_or(&house.competitive),
        };
        let jump = Call::Bid(Bid::new(2, overcall));
        for passes in 0..=3 {
            let seat = core::iter::repeat_n(Call::Pass, passes);
            let ours: Vec<Call> = seat
                .clone()
                .chain([Call::Bid(Bid::new(1, Strain::Clubs)), jump])
                .collect();
            let theirs: Vec<Call> = seat
                .chain([Call::Bid(Bid::new(1, Strain::Notrump)), jump])
                .collect();
            let collisions = competitive.graft(&ours, source, &theirs);
            debug_assert!(
                collisions.is_empty(),
                "borrowed Lebensohl collides at {ours:?}: {collisions:?}"
            );
            competitive.graft_fallbacks(
                &ours[..ours.len() - 1],
                source,
                &theirs[..theirs.len() - 1],
                |guard, fallback| {
                    matches!(fallback, Fallback::Classify(_))
                        && matches!(guard.plan(), GuardPlan::SuffixIs(suffix) if suffix.first() == Some(&jump))
                },
            );
        }
    }
    let mirror = match mirror_agreements(agreements) {
        Some(mirror) => american::book(&mirror),
        None => american::book(agreements),
    };
    System::new(constructive, competitive, house.defensive, *agreements).with_mirror(mirror)
}

#[cfg(test)]
mod tests;
