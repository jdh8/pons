//! Muiderberg `2♥`/`2♠` (<https://polish.club/2M.html>)
//!
//! `2M!` is 4–10 HCP on exactly five cards in the major and a minor of four
//! or more, in the first three seats ([`openings`][super::openings]).  The
//! page gives responder's calls and opener's replies to the `2NT!` ask:
//!
//! | `2M -` | |
//! | --- | --- |
//! | `2♠` (over `2♥`) | natural, not forcing |
//! | `2NT!` | invitational or better, asks for the minor |
//! | `3♣!` | pass or correct |
//! | `2♥ - 3♦!`, `2♠ - 3♥!` | invitational or better, three trumps |
//! | `2♠ - 3♦!` | transfer: five hearts and a game force, or six and an invitation |
//!
//! | `2M - 2NT -` | |
//! | --- | --- |
//! | `3♣`, `3♦` | minimum, the minor |
//! | `3♥!`, `3♠!` | maximum, exactly four clubs, four diamonds |
//! | `3NT!`, `4♣` | maximum, five diamonds, five clubs |
//!
//! Everything else is this module's reading of a silent page, taken by jdh8
//! as the defaults of book-lab round 14 (2026-12-14, `docs/strawberry.md`
//! §6):
//!
//! - **Bars.**  The ask from 13 HCP (the Multi's bar) short of three trumps;
//!   the invitational raise from 13 points with three; the transfer invites
//!   on 13–16 and forces game from 17; `3♣!` on at most a singleton in the
//!   major and three cards in each minor; `2♥ - 2♠` on six spades, or five
//!   with at most a singleton heart.  `3M` is preemptive on four trumps and
//!   `4M` is to play; neither is on the page.
//! - **Opener's split.**  4–7 is a minimum, 8–10 a maximum.
//! - **Continuations.**  Over a minimum the asker bids `3NT` on 17, passes
//!   the minor on three cards, else corrects to `3M` on a doubleton.  The
//!   four maximum replies force game: `4M` on an unbalanced doubleton, else
//!   `3NT` (over `4♣`, `5♣` on three clubs short of a doubleton major).
//!   Opener takes the invitational raise to game on a maximum, and the
//!   transfer to `4♥` on a maximum with two hearts.
//!
//! [`OPENED`] `false` takes the opening out and leaves these tables
//! unreachable.  A snapshot built that way is the control arm.
//!
//! # Interference
//!
//! Their double of the opening or of any artificial call below it leaves
//! the system on (a rebase to the quiet auction), with one addition: the
//! redouble of `2M (X)` is 13+ HCP short of three trumps, in place of the
//! ask.  Their overcall is the floor's: every artificial call is alerted and
//! reads off its rule, so the floor knows the hand.

use crate::bidding::agreements::Agreements;
use crate::bidding::constraint::{balanced, hcp, len, points};
use crate::bidding::fallback::ReplaceNext;
use crate::bidding::rows::{Entry, Package, Pattern, rebase, rows_of};
use crate::bidding::{Alert, Rules};
use contract_bridge::auction::Call;
use contract_bridge::{Bid, Strain, Suit};

/// Whether `2♥`/`2♠` open at all
///
/// Strawberry takes no knob, so the alternative is a snapshot with this
/// constant flipped (`scripts/ab-strawberry-outlets.sh`).
pub(super) const OPENED: bool = true;

/// The opening: 4–10, exactly five in the major, a minor of four or more
pub(super) const MUIDERBERG: Alert = Alert("strawberry:muiderberg");
/// `2NT!`: invitational or better, asks for the minor
const ASK: Alert = Alert("strawberry:muiderberg-ask");
/// `3♥!`/`3♠!`/`3NT!`: a maximum, the minor by steps
const MAXIMUM_REPLY: Alert = Alert("strawberry:muiderberg-maximum");
/// `3♣!`: pass with clubs, correct with diamonds
const PASS_OR_CORRECT: Alert = Alert("strawberry:muiderberg-pass-or-correct");
/// `2♥ - 3♦!`, `2♠ - 3♥!`: an invitational raise
const RAISE: Alert = Alert("strawberry:muiderberg-raise");
/// `2♠ - 3♦!`: hearts
const TRANSFER: Alert = Alert("strawberry:muiderberg-transfer");
/// `2♠ - 3♦ - 3♥!`: the completion, which says only "not a maximum fit"
const COMPLETION: Alert = Alert("strawberry:muiderberg-completion");

/// Opener's maximum
const MAXIMUM: u8 = 8;
/// Responder's invitation: HCP for the ask and the transfer, points for the
/// raise
const INVITE: u8 = 13;
/// Responder's game opposite a minimum
const GAME: u8 = 17;

const fn strain(suit: Suit) -> Strain {
    match suit {
        Suit::Clubs => Strain::Clubs,
        Suit::Diamonds => Strain::Diamonds,
        Suit::Hearts => Strain::Hearts,
        Suit::Spades => Strain::Spades,
    }
}

/// The artificial invitational raise of `major`
const fn raise(major: Suit) -> Bid {
    match major {
        Suit::Hearts => Bid::new(3, Strain::Diamonds),
        _ => Bid::new(3, Strain::Hearts),
    }
}

/// Responder to the opening
fn responses(major: Suit) -> Rules {
    let game = Bid::new(4, strain(major));
    let mut rules = Rules::new()
        .rule(
            game,
            130,
            (len(major, 3..) & points(18..)) | len(major, 5..),
        )
        .rule(raise(major), 120, len(major, 3..) & points(INVITE..))
        .alert(RAISE);
    if major == Suit::Spades {
        rules = rules
            .rule(
                Bid::new(3, Strain::Diamonds),
                115,
                len(Suit::Spades, ..=2)
                    & ((len(Suit::Hearts, 5..) & hcp(GAME..))
                        | (len(Suit::Hearts, 6..) & hcp(INVITE..GAME))),
            )
            .alert(TRANSFER);
    }
    rules = rules
        .rule(Bid::new(2, Strain::Notrump), 110, hcp(INVITE..))
        .alert(ASK)
        .rule(
            Bid::new(3, strain(major)),
            100,
            len(major, 4..) & points(..INVITE),
        );
    if major == Suit::Hearts {
        rules = rules.rule(
            Bid::new(2, Strain::Spades),
            90,
            hcp(..INVITE)
                & (len(Suit::Spades, 6..) | (len(Suit::Spades, 5..) & len(Suit::Hearts, ..=1))),
        );
    }
    rules
        .rule(
            Bid::new(3, Strain::Clubs),
            80,
            hcp(..INVITE) & len(major, ..=1) & len(Suit::Clubs, 3..) & len(Suit::Diamonds, 3..),
        )
        .alert(PASS_OR_CORRECT)
        .rule(Call::Pass, 0, hcp(0..))
}

/// Opener's replies to the ask
///
/// Total on the opening's hands (a minor of four or more, any strength), so
/// the table carries no catch-all: their double rebases onto it.  With both
/// minors, clubs.
fn replies() -> Rules {
    Rules::new()
        .rule(
            Bid::new(4, Strain::Clubs),
            100,
            hcp(MAXIMUM..) & len(Suit::Clubs, 5..),
        )
        .rule(
            Bid::new(3, Strain::Notrump),
            100,
            hcp(MAXIMUM..) & len(Suit::Diamonds, 5..),
        )
        .alert(MAXIMUM_REPLY)
        .rule(
            Bid::new(3, Strain::Hearts),
            100,
            hcp(MAXIMUM..) & len(Suit::Clubs, 4..=4),
        )
        .alert(MAXIMUM_REPLY)
        .rule(
            Bid::new(3, Strain::Spades),
            90,
            hcp(MAXIMUM..) & len(Suit::Diamonds, 4..=4),
        )
        .alert(MAXIMUM_REPLY)
        .rule(
            Bid::new(3, Strain::Clubs),
            100,
            hcp(..MAXIMUM) & len(Suit::Clubs, 4..),
        )
        .rule(
            Bid::new(3, Strain::Diamonds),
            90,
            hcp(..MAXIMUM) & len(Suit::Diamonds, 4..),
        )
}

/// The asker over a minimum in `minor`: game, the minor, or the major
fn over_minimum(major: Suit, minor: Suit) -> Rules {
    Rules::new()
        .rule(Bid::new(3, Strain::Notrump), 110, hcp(GAME..))
        .rule(Call::Pass, 100, len(minor, 3..))
        .rule(Bid::new(3, strain(major)), 90, len(major, 2..))
        .rule(Call::Pass, 0, hcp(0..))
}

/// The asker over a maximum below `3NT`: the major on an unbalanced
/// doubleton, else `3NT`
fn over_maximum(major: Suit) -> Rules {
    Rules::new()
        .rule(
            Bid::new(4, strain(major)),
            100,
            len(major, 2..) & !balanced(),
        )
        .rule(Bid::new(3, Strain::Notrump), 0, hcp(0..))
}

/// The asker over `3NT!` (five diamonds): the same choice, with a pass
fn over_diamonds(major: Suit) -> Rules {
    Rules::new()
        .rule(
            Bid::new(4, strain(major)),
            100,
            len(major, 2..) & !balanced(),
        )
        .rule(Call::Pass, 0, hcp(0..))
}

/// The asker over `4♣` (five clubs): clubs on three short of a doubleton
/// major, else the major
fn over_clubs(major: Suit) -> Rules {
    Rules::new()
        .rule(
            Bid::new(5, Strain::Clubs),
            100,
            len(major, ..=1) & len(Suit::Clubs, 3..),
        )
        .rule(Bid::new(4, strain(major)), 0, hcp(0..))
}

/// Opener over the invitational raise
fn over_raise(major: Suit) -> Rules {
    Rules::new()
        .rule(Bid::new(4, strain(major)), 100, hcp(MAXIMUM..))
        .rule(Bid::new(3, strain(major)), 0, hcp(0..))
}

/// The raiser over opener's sign-off: the "or better"
fn over_declined(major: Suit) -> Rules {
    Rules::new()
        .rule(Bid::new(4, strain(major)), 100, points(GAME..))
        .rule(Call::Pass, 0, hcp(0..))
}

/// Opener over `2♠ - 3♦!`
fn over_transfer() -> Rules {
    Rules::new()
        .rule(
            Bid::new(4, Strain::Hearts),
            100,
            hcp(MAXIMUM..) & len(Suit::Hearts, 2..),
        )
        .rule(Bid::new(3, Strain::Hearts), 0, hcp(0..))
        .alert(COMPLETION)
}

/// The transferrer over the completion: the invitation passes
fn over_completion() -> Rules {
    Rules::new()
        .rule(
            Bid::new(4, Strain::Hearts),
            110,
            hcp(GAME..) & len(Suit::Hearts, 6..),
        )
        .rule(Bid::new(3, Strain::Notrump), 100, hcp(GAME..))
        .rule(Call::Pass, 0, hcp(0..))
}

/// Opener over the transferrer's `3NT`: hearts on three
fn over_choice() -> Rules {
    Rules::new()
        .rule(Bid::new(4, Strain::Hearts), 100, len(Suit::Hearts, 3..))
        .rule(Call::Pass, 0, hcp(0..))
}

/// Opener over `3♣!`
fn correct() -> Rules {
    Rules::new()
        .rule(
            Bid::new(3, Strain::Diamonds),
            100,
            len(Suit::Diamonds, 4..) & len(Suit::Clubs, ..=3),
        )
        .rule(Call::Pass, 0, hcp(0..))
}

/// Responder over their double: values short of a fit; any other hand falls
/// through to the rebase (systems on)
fn over_double(major: Suit) -> Rules {
    Rules::new().rule(Call::Redouble, 120, hcp(INVITE..) & len(major, ..=2))
}

/// The contract is placed: pin the floor off the node
fn play_it() -> Rules {
    Rules::new().rule(Call::Pass, 0, hcp(0..))
}

fn entries_for(major: Suit) -> Vec<Entry> {
    let opening = format!("P* {}", Bid::new(2, strain(major)));
    let node = |tail: &str| Pattern::node(&format!("{opening} {tail}"));
    let doubled = |tail: &str| {
        rebase(
            Pattern::first(&format!("{opening}{tail}"), "X"),
            ReplaceNext(Call::Pass),
        )
    };
    let three = Bid::new(3, strain(major));
    let four = Bid::new(4, strain(major));
    let raise = raise(major);

    let mut entries = rows_of(node("-"), responses(major));
    let mut table = |tail: String, rules: Rules| entries.extend(rows_of(node(&tail), rules));

    // The ask.
    table("- 2NT -".into(), replies());
    for minor in [Suit::Clubs, Suit::Diamonds] {
        let reply = Bid::new(3, strain(minor));
        table(format!("- 2NT - {reply} -"), over_minimum(major, minor));
        table(format!("- 2NT - {reply} - {three} -"), play_it());
        table(format!("- 2NT - {reply} - 3NT -"), play_it());
    }
    for reply in ["3♥", "3♠"] {
        table(format!("- 2NT - {reply} -"), over_maximum(major));
        table(format!("- 2NT - {reply} - 3NT -"), play_it());
        table(format!("- 2NT - {reply} - {four} -"), play_it());
    }
    table("- 2NT - 3NT -".into(), over_diamonds(major));
    table(format!("- 2NT - 3NT - {four} -"), play_it());
    table("- 2NT - 4♣ -".into(), over_clubs(major));
    table(format!("- 2NT - 4♣ - {four} -"), play_it());
    table("- 2NT - 4♣ - 5♣ -".into(), play_it());

    // The invitational raise.
    table(format!("- {raise} -"), over_raise(major));
    table(format!("- {raise} - {three} -"), over_declined(major));
    table(format!("- {raise} - {three} - {four} -"), play_it());
    table(format!("- {raise} - {four} -"), play_it());

    // Pass or correct, and the natural calls.
    table("- 3♣ -".into(), correct());
    table("- 3♣ - 3♦ -".into(), play_it());
    table(format!("- {three} -"), play_it());
    table(format!("- {four} -"), play_it());

    if major == Suit::Hearts {
        table("- 2♠ -".into(), play_it());
    } else {
        table("- 3♦ -".into(), over_transfer());
        table("- 3♦ - 3♥ -".into(), over_completion());
        table("- 3♦ - 3♥ - 3NT -".into(), over_choice());
        table("- 3♦ - 3♥ - 3NT - 4♥ -".into(), play_it());
        table("- 3♦ - 3♥ - 4♥ -".into(), play_it());
        table("- 3♦ - 4♥ -".into(), play_it());
    }

    // Their double: the redouble, its pass-out, then systems on at the
    // opening and at every artificial call.
    table("(X)".into(), over_double(major));
    table("(X) XX -".into(), play_it());
    entries.push(doubled(""));
    entries.push(doubled(" - 2NT"));
    entries.push(doubled(" - 2NT - 3♥"));
    entries.push(doubled(" - 2NT - 3♠"));
    entries.push(doubled(" - 2NT - 3NT"));
    entries.push(doubled(" - 3♣"));
    entries.push(doubled(&format!(" - {raise}")));
    if major == Suit::Spades {
        entries.push(doubled(" - 3♦"));
        entries.push(doubled(" - 3♦ - 3♥"));
    }
    entries
}

/// The whole structure under both openings
pub(super) fn package() -> Package {
    Package {
        name: "strawberry-muiderberg",
        gate: |_| OPENED,
        entries: |_: &Agreements| {
            let mut entries = entries_for(Suit::Hearts);
            entries.extend(entries_for(Suit::Spades));
            entries
        },
    }
}

#[cfg(test)]
mod tests;
