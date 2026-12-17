//! Systems on after they double the Stayman of our `1NT` overcall
//!
//! `(1t) 1NT - 2♣ (X)` and `(1t) 1NT - 2♣ - 2♦/2♥/2♠ (X)`, every seat, behind
//! `agreements.defense.nt_overcall_stayman_doubled` (default on since 2026-12-18:
//! `scripts/ab-nt-overcall-stayman-doubled.sh`).  The systems-on graft authors
//! only the uncontested keys, so without this package the double hands the
//! auction to the floor; the ladder has no suit to run to and we play `2♣`
//! doubled.
//!
//! The rows are the `1NT` opening's own
//! ([`stayman_doubled_entries`]): change them there, for both auctions.
//!
//! | Overcaller at `(1t) 1NT - 2♣ (X)` | Shows |
//! | --- | --- |
//! | `XX` | five-plus clubs with 5+ HCP in them, to play |
//! | `2♥` / `2♠` | four-plus, a club stopper (hearts first) |
//! | `2♦` | no four-card major, a club stopper |
//! | `-` | no club stopper; may hide a major |
//!
//! After a bid the doubles are stripped and the Stayman bidder plays the
//! uncontested tree; after the pass its `XX` re-asks with a four-card major.
//! Their further bids, and the Stayman bidder's call after the re-ask, stay
//! with the floor, as after our own `1NT`.

use super::*;

/// Systems on after they double the Stayman of our `1NT` overcall, when
/// `agreements.defense.nt_overcall_stayman_doubled` is on
///
/// Needs the systems-on graft, which holds the tree the rebases land on.
/// Skips their major under Gladiator, where `2♣` is the relay.
pub(super) fn nt_overcall_stayman_doubled_package() -> Package {
    Package {
        name: "nt-overcall-stayman-doubled",
        gate: |agreements| {
            agreements.defense.nt_overcall_stayman_doubled
                && agreements.decision.reading.nt_overcall_systems_on
        },
        entries: |agreements| {
            let gladiator = agreements.decision.reading.nt_overcall_gladiator;
            Suit::ASC
                .into_iter()
                .filter(|theirs| !(gladiator && matches!(theirs, Suit::Hearts | Suit::Spades)))
                .flat_map(|theirs| {
                    let opening = Bid::new(1, Strain::from(theirs));
                    stayman_doubled_entries(&format!("P* ({opening}) 1NT - 2♣"), agreements)
                })
                .collect()
        },
    }
}

#[cfg(test)]
mod tests;
