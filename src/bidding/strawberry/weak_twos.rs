//! Book-lab control arm, round 13: natural weak `2♥`/`2♠` with Ogust
//!
//! Not the book's: this snapshot opens the Multi's hands (4–10 HCP, exactly
//! six cards in a major, seats one to three) as a natural `2♥`/`2♠` instead
//! of `2♦!`, and `2♦` is unused.  Everything below the opening is the house
//! weak two, grafted: RONF raises, the Ogust ask, forcing new suits, and the
//! floor in competition.
//!
//! One node differs from the house.  Its answers to the ask are gated on
//! `points(5..=10)`, the house opening's own band; ours is 4–10 HCP, so a 9
//! with 6-4 counts eleven points and would fall to the house's safety `3♣`,
//! "minimum, bad suit".  Here the two bands are open-ended.

use crate::bidding::Rules;
use crate::bidding::constraint::{points, suit_hcp, top_honors};
use crate::bidding::rows::{Package, Pattern, rows_of};
use crate::bidding::rules::Alert;
use contract_bridge::{Bid, Strain, Suit};

const OGUST: Alert = Alert("ogust");

/// Opener's Ogust answers, the house ladder over every hand that opened
fn answers(our: Suit) -> Rules {
    Rules::new()
        .rule(Bid::new(3, Strain::Notrump), 150, top_honors(our, 3..))
        .alert(OGUST)
        .rule(
            Bid::new(3, Strain::Clubs),
            100,
            points(..=7) & suit_hcp(our, ..5),
        )
        .alert(OGUST)
        .rule(
            Bid::new(3, Strain::Diamonds),
            100,
            points(..=7) & suit_hcp(our, 5..),
        )
        .alert(OGUST)
        .rule(
            Bid::new(3, Strain::Hearts),
            100,
            points(8..) & suit_hcp(our, ..5),
        )
        .alert(OGUST)
        .rule(
            Bid::new(3, Strain::Spades),
            100,
            points(8..) & suit_hcp(our, 5..),
        )
        .alert(OGUST)
}

pub(super) fn package() -> Package {
    Package {
        name: "strawberry-weak-twos",
        gate: |_| true,
        entries: |_| {
            let mut entries = rows_of(Pattern::node("P* 2♥ - 2NT -"), answers(Suit::Hearts));
            entries.extend(rows_of(
                Pattern::node("P* 2♠ - 2NT -"),
                answers(Suit::Spades),
            ));
            entries
        },
    }
}

#[cfg(test)]
mod tests;
