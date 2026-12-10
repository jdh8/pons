//! The Multi `2♦` (<https://polish.club/2D.html>)
//!
//! `2♦!` is a weak two in either major, 4–10 HCP on exactly six cards, in
//! the first three seats ([`openings`][super::openings]).  Responder's table,
//! the pass-or-correct ladder, the `4♣!`/`4♦!` choices of game and their
//! double and overcall are the house champion structure, which was authored
//! from this page: `strawberry::book` grafts it from the house book with
//! `opening.multi_two_diamonds` on.  This module owns what the page has
//! changed since, opener's replies to the `2NT!` ask:
//!
//! | `2♦ - 2NT -` | |
//! | --- | --- |
//! | `3♣!` | minimum (4–8), six hearts |
//! | `3♣ - 3♦!` | relay, an invitation: opener bids `3♥` on 4–6, `4♥` on 7–8 |
//! | `3♣ - 3♥` | to play |
//! | `3♦!` | minimum, six spades |
//! | `3♦ - 3♥!` | relay, an invitation: `3♠` on 4–6, `4♠` on 7–8 |
//! | `3♦ - 3♠` | to play |
//! | `3♥!` | game forcing (9–10), six spades |
//! | `3♠!` | game forcing, six hearts |
//! | `3NT!` | choice of games on a major headed by the ace, king and queen |
//!
//! The page trisects opener's range and gives no figures.  The thirds here
//! are 4–6, 7–8 and 9–10: by frequency the narrow top is the largest, as the
//! page says it is.  Responder's bars are the house table's (a doubleton in
//! the major; 17 HCP for game facing its minimum, 14 facing its maximum), so
//! the comparison with that table prices the structure and not the
//! judgement: 17 bids game over a minimum, 14–16 relays, 13 signs off.
//!
//! [`PAGE_ASK`] `false` leaves the grafted house table in place (maximum
//! first: `3♣`/`3♦` 8–10, `3♥`/`3♠` 4–7, each naming the suit held).  A
//! snapshot built that way is the control arm of the book-lab question
//! (`docs/book-lab.md` §5).
//!
//! # Interference
//!
//! Their double of the ask or of any call below it leaves the system on (a
//! rebase to the quiet auction; the house rows already do this down to the
//! four replies).  Over their overcall of the ask the replies are off and
//! opener's major is natural, in both tables.  Their overcall of a reply is
//! the floor's: every reply is alerted and reads off its rule, so the floor
//! knows the major.

use crate::bidding::agreements::Agreements;
use crate::bidding::constraint::{balanced, hcp, len, top_honors};
use crate::bidding::fallback::ReplaceNext;
use crate::bidding::rows::{Entry, Package, Pattern, rebase, rows_of};
use crate::bidding::{Alert, Rules};
use contract_bridge::auction::Call;
use contract_bridge::{Bid, Strain, Suit};

/// The Multi `2♦` opening: 4–10, one six-card major
pub(super) const MULTI: Alert = Alert("strawberry:multi");
/// `3♣!`/`3♦!`: a minimum, the major a transfer above the call
const MINIMUM: Alert = Alert("strawberry:multi-minimum");
/// `3♥!`/`3♠!`: game forcing, the *other* major
const MAXIMUM: Alert = Alert("strawberry:multi-maximum");
/// `3NT!`: a solid major, not named
const SOLID: Alert = Alert("strawberry:multi-solid");
/// Responder's relay over a minimum: an invitation in opener's major
const RELAY: Alert = Alert("strawberry:multi-relay");
/// `4♥!` over the solid `3NT!`: pass with hearts, correct with spades
const PASS_OR_CORRECT: Alert = Alert("strawberry:multi-pass-or-correct");

/// Which table answers the `2NT!` ask: the page's (`true`) or the grafted
/// house champion's (`false`)
///
/// Strawberry takes no knob, so the alternative is a snapshot with this
/// constant flipped (`scripts/ab-strawberry-outlets.sh`).
const PAGE_ASK: bool = true;

/// The top third of the opening, which forces game facing the ask
const TOP: u8 = 9;
/// The middle third, which accepts the relay's invitation
const MIDDLE: u8 = 7;
/// Responder's game opposite a minimum, as in the house table
const GAME: u8 = 17;
/// Responder's invitation opposite a minimum: the house table's game bar
/// facing its maximum
const INVITE: u8 = 14;

const fn other(major: Suit) -> Suit {
    match major {
        Suit::Hearts => Suit::Spades,
        _ => Suit::Hearts,
    }
}

/// Opener's replies to the ask
///
/// Total on the opening's hands (a six-card major, any strength), so the
/// table carries no catch-all: their double rebases onto it.
fn replies() -> Rules {
    let solid = |major| len(major, 6..) & top_honors(major, 3..);
    Rules::new()
        .rule(
            Bid::new(3, Strain::Notrump),
            140,
            solid(Suit::Hearts) | solid(Suit::Spades),
        )
        .alert(SOLID)
        .rule(
            Bid::new(3, Strain::Hearts),
            130,
            len(Suit::Spades, 6..) & hcp(TOP..),
        )
        .alert(MAXIMUM)
        .rule(
            Bid::new(3, Strain::Spades),
            130,
            len(Suit::Hearts, 6..) & hcp(TOP..),
        )
        .alert(MAXIMUM)
        .rule(
            Bid::new(3, Strain::Clubs),
            100,
            len(Suit::Hearts, 6..) & hcp(..TOP),
        )
        .alert(MINIMUM)
        .rule(
            Bid::new(3, Strain::Diamonds),
            100,
            len(Suit::Spades, 6..) & hcp(..TOP),
        )
        .alert(MINIMUM)
}

/// The call that shows a minimum in `major`, and the relay above it
const fn minimum_steps(major: Suit) -> (Strain, Strain) {
    match major {
        Suit::Hearts => (Strain::Clubs, Strain::Diamonds),
        _ => (Strain::Diamonds, Strain::Hearts),
    }
}

/// Responder over a minimum: game, the relay, or the sign-off
fn over_minimum(major: Suit) -> Rules {
    let (_, relay) = minimum_steps(major);
    Rules::new()
        .rule(
            Bid::new(4, Strain::from(major)),
            120,
            len(major, 2..) & hcp(GAME..),
        )
        .rule(Bid::new(3, relay), 110, len(major, 2..) & hcp(INVITE..GAME))
        .alert(RELAY)
        .rule(Bid::new(3, Strain::from(major)), 0, hcp(0..))
}

/// Opener over the relay: game on the middle third, else the three level
fn over_relay(major: Suit) -> Rules {
    Rules::new()
        .rule(Bid::new(4, Strain::from(major)), 100, hcp(MIDDLE..))
        .rule(Bid::new(3, Strain::from(major)), 0, hcp(0..))
}

/// Responder over a game-forcing reply: the major on a doubleton, else `3NT`
fn over_maximum(major: Suit) -> Rules {
    Rules::new()
        .rule(Bid::new(4, Strain::from(major)), 100, len(major, 2..))
        .rule(Bid::new(3, Strain::Notrump), 0, hcp(0..))
}

/// Responder over the solid `3NT!`: play it balanced, else ask for the major
fn over_solid() -> Rules {
    Rules::new()
        .rule(Bid::new(4, Strain::Hearts), 100, !balanced())
        .alert(PASS_OR_CORRECT)
        .rule(Call::Pass, 0, hcp(0..))
}

/// Opener over the pass-or-correct `4♥!`
fn correct() -> Rules {
    Rules::new()
        .rule(Bid::new(4, Strain::Spades), 100, len(Suit::Spades, 6..))
        .rule(Call::Pass, 0, hcp(0..))
}

/// The contract is placed: pin the floor off the node
fn play_it() -> Rules {
    Rules::new().rule(Call::Pass, 0, hcp(0..))
}

/// Opener over their overcall of the ask: the major, natural, on the upper
/// two thirds when the three level still holds it
fn over_overcalled_ask(theirs: Suit) -> Rules {
    let mut rules = Rules::new();
    for major in [Suit::Hearts, Suit::Spades] {
        if major > theirs {
            rules = rules.rule(
                Bid::new(3, Strain::from(major)),
                100,
                len(major, 6..) & hcp(MIDDLE..),
            );
        }
    }
    rules.rule(Call::Pass, 0, hcp(0..))
}

/// The page's ask table, under [`PAGE_ASK`]
fn ask_entries() -> Vec<Entry> {
    const ASK: &str = "P* 2♦ - 2NT";
    let node = |tail: &str| Pattern::node(&format!("{ASK} - {tail}"));
    let doubled = |key: String| rebase(Pattern::first(&key, "X"), ReplaceNext(Call::Pass));
    let mut entries = rows_of(Pattern::node(&format!("{ASK} -")), replies());
    for major in [Suit::Hearts, Suit::Spades] {
        let (minimum, relay) = minimum_steps(major);
        let minimum = Bid::new(3, minimum);
        let relay = Bid::new(3, relay);
        let three = Bid::new(3, Strain::from(major));
        let four = Bid::new(4, Strain::from(major));
        let forcing = Bid::new(3, Strain::from(other(major)));
        entries.extend(rows_of(node(&format!("{minimum} -")), over_minimum(major)));
        entries.extend(rows_of(
            node(&format!("{minimum} - {relay} -")),
            over_relay(major),
        ));
        for placed in [
            format!("{minimum} - {three} -"),
            format!("{minimum} - {four} -"),
            format!("{minimum} - {relay} - {three} -"),
            format!("{minimum} - {relay} - {four} -"),
            format!("{forcing} - {four} -"),
            format!("{forcing} - 3NT -"),
        ] {
            entries.extend(rows_of(node(&placed), play_it()));
        }
        entries.extend(rows_of(node(&format!("{forcing} -")), over_maximum(major)));
        entries.push(doubled(format!("{ASK} - {minimum} - {relay}")));
    }
    entries.extend(rows_of(node("3NT -"), over_solid()));
    entries.extend(rows_of(node("3NT - 4♥ -"), correct()));
    entries.extend(rows_of(node("3NT - 4♥ - 4♠ -"), play_it()));
    entries.push(doubled(format!("{ASK} - 3NT")));
    entries.push(doubled(format!("{ASK} - 3NT - 4♥")));
    entries
}

/// What this module adds to the grafted house structure
pub(super) fn package() -> Package {
    Package {
        name: "strawberry-multi",
        gate: |_| true,
        entries: |_: &Agreements| {
            let mut entries = Vec::new();
            for theirs in Suit::ASC {
                entries.extend(rows_of(
                    Pattern::node(&format!(
                        "P* 2♦ - 2NT ({})",
                        Bid::new(3, Strain::from(theirs))
                    )),
                    over_overcalled_ask(theirs),
                ));
            }
            if PAGE_ASK {
                entries.extend(ask_entries());
            }
            entries
        },
    }
}

#[cfg(test)]
mod tests;
