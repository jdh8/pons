//! Competition over the Polish `1♣`
//! (<https://polish.club/1C/Competition.html>)
//!
//! Authored, each table from `1C/Competition.md` or
//! `1C/Competition/Opener.md`:
//!
//! * **Their one-level overcall** ([`over_overcall`]): the Cachalot
//!   transfers — a call one step below a major shows four cards there, the
//!   double included — `1♠!` as the transfer to `1NT`, the natural notrumps,
//!   the two-level transfers (ten points up to a minor, or to hearts over
//!   `(1♠)`; a six-card major at any weak strength), the negative free bid
//!   and the preempts.  Over `(1♠)` the double is negative.
//! * **Their double** ([`over_double`]): the same transfers one step lower,
//!   `1♠!` and `1NT!` to the minors, the weak jumps.
//! * **Opener over a major transfer** ([`after_major_transfer`]): the
//!   one-level completion on exactly three cards, the raises on four,
//!   Odwrotka on every game force with a fit, and otherwise the uncontested
//!   rebids.  Below it the uncontested tables are keyed again: the Odwrotka
//!   steps, Checkback Gladiator under the forcing `1♠`, and (in
//!   `strawberry::book`) the house XYZ under `1NT`.
//! * **Their `2♣`** ([`over_two_clubs`]): systems on, as over a `1NT`
//!   opening — the double is Stayman, `2♦!`/`2♥!` transfer — with every
//!   strength figured against an opening that starts at 12.
//! * **The interfered tails**: opener's raise of the shown major when
//!   fourth hand bids, doubles or redoubles over the transfer.
//!
//! * **Their double passed round** ([`escape_over_double`]): opener sits
//!   with five clubs and otherwise escapes at the one level.
//!
//! Left to the floor, and listed in `docs/strawberry.md`: the structure
//! after the redouble (the forcing pass and the penalty doubles), the
//! transfer preempts and the gambling `3♠!`/`3NT!`, opener's cue of their
//! suit, the artificial `2♦!` over a notrump response, Landik over `(1NT)`,
//! and every overcall above `2♠`.  Over their weak jump to `2♦`/`2♥`/`2♠`
//! responder plays Rubinsohl ([`rubinsohl_entries`]) with opener's answers
//! and the strong opener's game drive; `strawberry::book` grafts the house
//! Transfer Lebensohl from `1NT (2x)` beneath, and its tables answer the
//! double and the natural `2M` for an opener short of 17.  An ask whose answers are not authored is
//! withheld, as in the uncontested chapter.

use super::one_club::{
    BOTH_MINORS, MAJORS, ODWROTKA, after_jump_notrump, after_notrump, bid, close, odwrotka_entries,
    odwrotka_steps, one_spade_entries,
};
use crate::bidding::agreements::Agreements;
use crate::bidding::constraint::{and, balanced, hcp, len, or, points, stopper_in};
use crate::bidding::rows::{Bindings, Entry, Package, Pattern, expand, rows_of};
use crate::bidding::{Alert, Rules};
use contract_bridge::auction::Call;
use contract_bridge::{Bid, Strain, Suit};

/// A call that shows the suit above it: the Cachalot transfers to a major
/// (the double included) and the two-level transfers
const TRANSFER: Alert = Alert("strawberry:competitive-transfer");
/// `1♠` over `(1♦)`/`(1♥)`: a transfer to `1NT`, 8+ with no major to show
const NOTRUMP_TRANSFER: Alert = Alert("strawberry:notrump-transfer");
/// The double of `(1♠)`: four or five hearts, or a balanced game force
const NEGATIVE_DOUBLE: Alert = Alert("strawberry:negative-double");
/// Opener's completion of a two-level transfer: nothing about the suit
const COMPLETION: Alert = Alert("strawberry:transfer-completion");
/// The double of `(2♣)`: Stayman
const STAYMAN: Alert = Alert("strawberry:stolen-stayman");
/// Opener's `2♦` over the Stayman double: no major
const DENIAL: Alert = Alert("strawberry:stayman-denial");

const NOTRUMP: Strain = Strain::Notrump;

fn node(key: &str, rules: Rules) -> Vec<Entry> {
    rows_of(Pattern::node(key), rules)
}

fn pass() -> Rules {
    Rules::new().rule(Call::Pass, 0, hcp(0..))
}

/// Responder's notrump ladder opposite a minimum: `3NT` on 13, `2NT` on
/// 11–12, else pass
// ponytail: no stopper check, as in the uncontested closing tables.
fn ladder() -> Rules {
    Rules::new()
        .rule(bid(3, NOTRUMP), 120, hcp(13..))
        .rule(bid(2, NOTRUMP), 110, hcp(11..=12))
        .rule(Call::Pass, 0, hcp(0..))
}

/// The answer to a notrump invitation: game on 14
fn accept() -> Rules {
    Rules::new()
        .rule(bid(3, NOTRUMP), 100, hcp(14..))
        .rule(Call::Pass, 0, hcp(0..))
}

/// [`ladder`] at `prefix` (the auction through opener's minimum rebid and
/// their pass), with opener's answer to the invitation and the pass of game
fn ladder_entries(prefix: &str) -> Vec<Entry> {
    let mut entries = node(prefix, ladder());
    entries.extend(node(&format!("{prefix} 2NT -"), accept()));
    entries.extend(node(&format!("{prefix} 3NT -"), pass()));
    entries
}

/// Responder's first call over their one-level overcall in `their` suit
///
/// The majors go through the call one step below them, from 7 points on
/// four cards; a six-card major has its own transfer at the two level.  With
/// no major to show, 8+ bids notrump with a stopper and `1♠!` without one
/// (or with more than an invitation); 10+ with a five-card minor transfers
/// to it.  Over `(1♠)` nothing is left to transfer into hearts at the one
/// level, so the double is negative and `2♦!` carries the five-card suit.
// ponytail: the three-level transfer preempts and the gambling `3♠!` are
// withheld; their hands take the two-level transfer or the one-level one.
fn over_overcall(their: Suit) -> Rules {
    // The majors still to be shown: both over a minor, the other one over
    // a major (twice, to keep one array type).
    let unbid = match their {
        Suit::Hearts => [Suit::Spades; 2],
        Suit::Spades => [Suit::Hearts; 2],
        _ => MAJORS,
    };
    let no_major = || and(unbid, ..4);
    let stop = || stopper_in(their);
    let rules = Rules::new()
        .rule(
            bid(3, Suit::Clubs),
            250,
            points(..=7) & len(Suit::Clubs, 6..) & no_major(),
        )
        .rule(
            bid(1, NOTRUMP),
            216,
            hcp(8..=10) & stop() & no_major() & balanced(),
        )
        .rule(
            bid(2, NOTRUMP),
            214,
            hcp(10..=11) & stop() & no_major() & balanced(),
        )
        .rule(
            bid(2, Suit::Spades),
            205,
            points(10..) & len(Suit::Clubs, 5..) & no_major(),
        )
        .alert(TRANSFER)
        .rule(Call::Pass, 0, hcp(0..));
    match their {
        Suit::Diamonds => rules
            .rule(
                bid(2, Suit::Diamonds),
                240,
                points(..=10) & len(Suit::Hearts, 6..),
            )
            .alert(TRANSFER)
            .rule(
                bid(2, Suit::Hearts),
                240,
                points(..=10) & len(Suit::Spades, 6..),
            )
            .alert(TRANSFER)
            .rule(
                bid(1, Suit::Hearts),
                165,
                points(7..)
                    & ((len(Suit::Spades, 5..=5) & len(Suit::Hearts, ..6))
                        | len(Suit::Spades, 6..)),
            )
            .alert(TRANSFER)
            .rule(Call::Double, 160, points(7..) & len(Suit::Hearts, 4..))
            .alert(TRANSFER)
            .rule(
                bid(1, Suit::Hearts),
                155,
                points(7..) & len(Suit::Spades, 4..),
            )
            .alert(TRANSFER)
            .rule(
                bid(2, Suit::Clubs),
                140,
                points(5..=10) & len(Suit::Clubs, 5..) & no_major(),
            )
            .rule(bid(1, Suit::Spades), 120, hcp(8..) & no_major())
            .alert(NOTRUMP_TRANSFER),
        Suit::Hearts => rules
            .rule(
                bid(3, Suit::Diamonds),
                250,
                points(..=7) & len(Suit::Diamonds, 7..),
            )
            .rule(
                bid(2, Suit::Hearts),
                240,
                points(..=10) & len(Suit::Spades, 6..),
            )
            .alert(TRANSFER)
            .rule(
                bid(2, Suit::Clubs),
                210,
                points(10..) & len(Suit::Diamonds, 5..) & no_major(),
            )
            .alert(TRANSFER)
            .rule(Call::Double, 160, points(7..) & len(Suit::Spades, 4..))
            .alert(TRANSFER)
            .rule(
                bid(2, Suit::Diamonds),
                140,
                points(5..=10) & len(Suit::Diamonds, 6..) & no_major(),
            )
            .rule(bid(1, Suit::Spades), 120, hcp(8..) & no_major())
            .alert(NOTRUMP_TRANSFER),
        _ => rules
            .rule(
                bid(3, Suit::Diamonds),
                250,
                points(..=7) & len(Suit::Diamonds, 7..),
            )
            .rule(
                bid(3, Suit::Hearts),
                250,
                points(..=7) & len(Suit::Hearts, 7..),
            )
            .rule(
                bid(2, Suit::Diamonds),
                220,
                points(10..) & len(Suit::Hearts, 5..),
            )
            .alert(TRANSFER)
            .rule(
                bid(2, Suit::Clubs),
                210,
                points(10..) & len(Suit::Diamonds, 5..) & no_major(),
            )
            .alert(TRANSFER)
            .rule(Call::Double, 160, points(7..) & len(Suit::Hearts, 4..=5))
            .alert(NEGATIVE_DOUBLE)
            .rule(
                bid(2, Suit::Hearts),
                140,
                points(5..=10) & len(Suit::Hearts, 6..),
            )
            // The balanced game force with no other call.
            .rule(Call::Double, 120, hcp(12..) & balanced())
            .alert(NEGATIVE_DOUBLE),
    }
}

/// Responder's first call over their double
///
/// Notrump is of little use over a double, so `1♠!` and `1NT!` transfer to
/// the minors.  The redouble is every 9+ with no suit to show.
// ponytail: the redouble is authored, its structure (opener's forcing pass,
// the penalty doubles, the escapes) is not; the three-level transfers and
// the gambling calls are withheld.
fn over_double() -> Rules {
    let no_major = || and(MAJORS, ..4);
    let mut rules = Rules::new();
    for suit in [Suit::Diamonds, Suit::Hearts, Suit::Spades] {
        rules = rules.rule(bid(2, suit), 250, points(..=7) & len(suit, 6..));
    }
    rules
        .rule(
            bid(2, Suit::Clubs),
            245,
            (points(..=7) & len(Suit::Clubs, 6..)) | (points(5..=7) & len(Suit::Clubs, 5..)),
        )
        .rule(
            bid(1, Suit::Hearts),
            165,
            points(7..)
                & ((len(Suit::Spades, 5..=5) & len(Suit::Hearts, ..6)) | len(Suit::Spades, 6..)),
        )
        .alert(TRANSFER)
        .rule(
            bid(1, Suit::Diamonds),
            160,
            points(7..) & len(Suit::Hearts, 4..),
        )
        .alert(TRANSFER)
        .rule(
            bid(1, Suit::Hearts),
            155,
            points(7..) & len(Suit::Spades, 4..),
        )
        .alert(TRANSFER)
        .rule(
            bid(1, Suit::Spades),
            150,
            points(8..) & len(Suit::Diamonds, 5..) & no_major(),
        )
        .alert(TRANSFER)
        .rule(
            bid(1, NOTRUMP),
            145,
            points(8..) & len(Suit::Clubs, 5..) & no_major(),
        )
        .alert(TRANSFER)
        .rule(Call::Redouble, 140, hcp(9..) & no_major())
        .rule(Call::Pass, 0, hcp(0..))
}

/// Opener's rebid after a transfer to `major`, their side silent since
///
/// "Bid as if `1♣ - 1M`", with one call more: the completion at the one
/// level shows exactly three cards, 11–16.  Four cards raise (`2M` a
/// minimum, `3M` 15–16) and every game force with three or more is
/// Odwrotka.  `their` suit drops the uncontested no-fit game forces that no
/// longer mean what they say: over `(1♥)` opener's `2♥` and `3♥` are cues,
/// and a jump in their minor is not a suit.
// ponytail: a game force with no fit and no row bids `2NT`; opener's cue of
// their suit (the page's stopper ask) is withheld.
fn after_major_transfer(major: Suit, their: Option<Suit>) -> Rules {
    let mut rules = Rules::new()
        .rule(bid(2, Suit::Diamonds), 250, points(17..) & len(major, 3..))
        .alert(ODWROTKA)
        .rule(bid(3, major), 190, points(15..=16) & len(major, 4..))
        .rule(bid(2, major), 180, points(..=14) & len(major, 4..))
        .rule(
            bid(2, Suit::Clubs),
            150,
            points(..=17) & len(Suit::Clubs, 5..) & len(major, ..3) & !balanced(),
        )
        .rule(bid(2, NOTRUMP), 60, points(17..))
        .rule(bid(1, NOTRUMP), 50, points(..=16));
    for minor in [Suit::Diamonds, Suit::Clubs] {
        if their != Some(minor) {
            rules = rules.rule(
                bid(3, minor),
                230,
                points(17..) & len(minor, 6..) & len(major, ..3),
            );
        }
    }
    let minors = || and([Suit::Diamonds, Suit::Clubs], 5..);
    if major == Suit::Hearts {
        // Four spades bid them, as uncontested; the completion denies them.
        rules
            .rule(
                bid(2, Suit::Spades),
                240,
                points(17..) & minors() & len(major, ..3),
            )
            .alert(BOTH_MINORS)
            .rule(
                bid(1, Suit::Spades),
                235,
                len(Suit::Spades, 4..) & len(Suit::Hearts, ..4),
            )
            .rule(
                bid(1, Suit::Hearts),
                170,
                points(..=16) & len(Suit::Hearts, 3..=3) & len(Suit::Spades, ..4),
            )
    } else {
        if their != Some(Suit::Hearts) {
            rules = rules
                .rule(
                    bid(3, Suit::Hearts),
                    240,
                    points(17..) & minors() & len(major, ..3),
                )
                .alert(BOTH_MINORS)
                .rule(
                    bid(2, Suit::Hearts),
                    235,
                    points(17..) & len(Suit::Hearts, 5..) & len(Suit::Spades, ..3),
                );
        }
        rules.rule(
            bid(1, Suit::Spades),
            170,
            points(..=16) & len(Suit::Spades, 3..=3),
        )
    }
}

/// Opener's rebid after the negative double of `(1♠)`: four or five hearts,
/// or a balanced game force
///
/// The transfer table without its one-level completion: three hearts and no
/// spade stopper bid `2♥`.
fn after_negative_double() -> Rules {
    let mut rules = Rules::new()
        .rule(
            bid(2, Suit::Diamonds),
            250,
            points(17..) & len(Suit::Hearts, 3..),
        )
        .alert(ODWROTKA)
        .rule(
            bid(3, Suit::Hearts),
            190,
            points(15..=16) & len(Suit::Hearts, 4..),
        )
        .rule(
            bid(2, Suit::Hearts),
            180,
            points(..=14) & len(Suit::Hearts, 4..),
        )
        .rule(
            bid(2, Suit::Clubs),
            150,
            points(..=17) & len(Suit::Clubs, 5..) & len(Suit::Hearts, ..4) & !balanced(),
        )
        .rule(
            bid(1, NOTRUMP),
            140,
            hcp(..=14) & stopper_in(Suit::Spades) & len(Suit::Hearts, ..4),
        )
        .rule(
            bid(2, Suit::Hearts),
            100,
            points(..=16) & len(Suit::Hearts, 3..=3),
        )
        .rule(bid(2, NOTRUMP), 60, points(17..))
        .rule(bid(1, NOTRUMP), 50, points(..=16));
    for minor in [Suit::Diamonds, Suit::Clubs] {
        rules = rules.rule(
            bid(3, minor),
            230,
            points(17..) & len(minor, 6..) & len(Suit::Hearts, ..3),
        );
    }
    rules
}

/// Responder's second call over the one-level completion (opener: 11–16,
/// exactly three cards)
///
/// The page gives no table: game on 13, an invitation on 11–12 (`3M` on
/// five cards, `2NT` on four), else the cheapest resting place.
fn after_completion(major: Suit, their: Option<Suit>) -> Rules {
    let rules = Rules::new()
        .rule(bid(4, major), 200, points(13..) & len(major, 5..))
        .rule(bid(3, NOTRUMP), 190, hcp(13..))
        .rule(bid(3, major), 180, points(11..=12) & len(major, 5..))
        .rule(bid(2, NOTRUMP), 170, hcp(11..=12))
        .rule(bid(2, major), 160, points(..=10) & len(major, 5..))
        .rule(Call::Pass, 0, hcp(0..));
    match their {
        Some(suit) => rules.rule(bid(1, NOTRUMP), 150, hcp(8..=10) & stopper_in(suit)),
        None => rules,
    }
}

/// Opener's raise of the shown `major` once fourth hand has acted over the
/// transfer; `last` is the bid to beat
///
/// The uncontested bands at whatever level is left: game on a game force
/// with four, a jump on 15–16, the cheapest bid on a minimum with four or —
/// no higher than the two level — on three.  A game force without four
/// trumps has no row and bids on with the floor.
fn raise_over(major: Suit, last: Bid) -> Rules {
    let cheap = if Strain::from(major) > last.strain {
        last.level.get()
    } else {
        last.level.get() + 1
    };
    let mut rules = Rules::new().rule(Call::Pass, 0, points(..=16));
    if cheap <= 4 {
        rules = rules.rule(bid(4, major), 140, points(17..) & len(major, 4..));
    }
    if cheap < 4 {
        // With no room to jump below game, the cheapest bid takes 15–16 too.
        let top = if cheap < 3 { 14 } else { 16 };
        rules = rules.rule(bid(cheap, major), 120, points(..=top) & len(major, 4..));
    }
    if cheap < 3 {
        rules = rules
            .rule(
                bid(cheap + 1, major),
                130,
                points(15..=16) & len(major, 4..),
            )
            .rule(bid(cheap, major), 110, points(..=16) & len(major, 3..=3));
    }
    rules
}

/// One major-showing lane: opener's rebid, everything below it, and the
/// interfered tails
///
/// `key` is the auction through their call, `call` ours that shows `major`
/// and `last` the bid on the table after it.  `their` is the suit they
/// overcalled, if any.
fn major_lane(key: &str, call: &str, major: Suit, last: Bid, their: Option<Suit>) -> Vec<Entry> {
    let shown = format!("{key} {call}");
    let rebid = format!("{shown} -");
    // Over `(1♠)` the double is negative: no completion below it.
    let transfer = their != Some(Suit::Spades);
    let mut entries = node(
        &rebid,
        if transfer {
            after_major_transfer(major, their)
        } else {
            after_negative_double()
        },
    );

    // Odwrotka: the negative double may hold fewer than four hearts.
    let steps = if transfer {
        odwrotka_steps(major)
    } else {
        odwrotka_steps(major).rule(bid(3, NOTRUMP), 90, len(major, ..4))
    };
    entries.extend(odwrotka_entries(&format!("{rebid} 2♦ -"), major, steps));
    if !transfer {
        entries.extend(node(&format!("{rebid} 2♦ - 3NT -"), pass()));
    }
    if transfer && major == Suit::Hearts {
        entries.extend(one_spade_entries(&format!("{rebid} 1♠ -")));
    }

    if transfer {
        let m = Call::Bid(bid(1, major));
        let completed = format!("{rebid} {m} -");
        entries.extend(node(&completed, after_completion(major, their)));
        entries.extend(node(&format!("{completed} 2NT -"), accept()));
        entries.extend(node(
            &format!("{completed} {} -", Call::Bid(bid(3, major))),
            Rules::new()
                .rule(bid(4, major), 100, points(14..))
                .rule(Call::Pass, 0, hcp(0..)),
        ));
        for sign_off in [
            bid(1, NOTRUMP),
            bid(2, major),
            bid(3, NOTRUMP),
            bid(4, major),
        ] {
            entries.extend(node(
                &format!("{completed} {} -", Call::Bid(sign_off)),
                pass(),
            ));
        }
    }

    // Fourth hand bids over the transfer: raise the major at the level left.
    let raise =
        move |b: &Bindings, strain: Strain| raise_over(major, Bid::new(b.level('j').get(), strain));
    let in_reach = |b: &Bindings| b.level('j').get() <= 4;
    entries.extend(expand(
        &format!("{shown} (jz)"),
        |b: &Bindings| in_reach(b) && b.suit('z') != major,
        |b: &Bindings| raise(b, b.suit('z').into()),
    ));
    entries.extend(expand(
        &format!("{shown} (jN)"),
        in_reach,
        |b: &Bindings| raise(b, NOTRUMP),
    ));
    // They double our bid, or redouble our double.
    let again = if call == "X" { "(XX)" } else { "(X)" };
    entries.extend(node(&format!("{shown} {again}"), raise_over(major, last)));
    entries
}

/// Opener over `1♠!`, the transfer to `1NT` (8+, no major shown)
///
/// `1NT` unless the hand says more: a game force bids its major or `3NT`,
/// unbalanced clubs bid them.
fn after_notrump_transfer(their: Suit) -> Rules {
    let mut rules = Rules::new();
    for (major, weight) in [(Suit::Spades, 205), (Suit::Hearts, 200)] {
        if major != their {
            rules = rules.rule(bid(2, major), weight, points(17..) & len(major, 5..));
        }
    }
    rules
        .rule(bid(3, NOTRUMP), 150, hcp(17..))
        .rule(
            bid(2, Suit::Clubs),
            130,
            points(..=16) & len(Suit::Clubs, 5..) & !balanced(),
        )
        .rule(bid(1, NOTRUMP), 50, hcp(0..))
}

/// Opener over a two-level transfer to a minor (10+, five cards): `3NT` on
/// 15 with their suit stopped, else the completion
fn after_minor_transfer(completion: Bid, their: Suit) -> Rules {
    Rules::new()
        .rule(bid(3, NOTRUMP), 120, hcp(15..) & stopper_in(their))
        .rule(completion, 50, hcp(0..))
        .alert(COMPLETION)
}

/// Opener over `1♣ (1♠) 2♦!` (10+, five hearts): the raises on three, `3NT`
/// on 15 with spades stopped, else the completion
fn after_heart_transfer() -> Rules {
    Rules::new()
        .rule(
            bid(4, Suit::Hearts),
            130,
            points(15..) & len(Suit::Hearts, 3..),
        )
        .rule(
            bid(3, Suit::Hearts),
            120,
            points(..=14) & len(Suit::Hearts, 3..),
        )
        .rule(
            bid(3, NOTRUMP),
            110,
            hcp(15..) & stopper_in(Suit::Spades) & len(Suit::Hearts, ..3),
        )
        .rule(bid(2, Suit::Hearts), 50, hcp(0..))
        .alert(COMPLETION)
}

/// Opener over the weak transfer to a six-card `major`: the completion,
/// unless game is in sight opposite as little as an ace
fn after_weak_transfer(major: Suit) -> Rules {
    Rules::new()
        .rule(bid(4, major), 120, points(20..) & len(major, 2..))
        .rule(bid(3, major), 110, points(17..=19) & len(major, 2..))
        .rule(bid(2, major), 50, hcp(0..))
        .alert(COMPLETION)
}

/// Everything under one overcall: responder's table and each lane below it
fn overcall_entries(their: Suit) -> Vec<Entry> {
    let key = format!("P* 1♣ (1{})", Strain::from(their));
    let overcall = bid(1, their);
    let mut entries = node(&key, over_overcall(their));

    // The majors.
    match their {
        Suit::Diamonds => {
            entries.extend(major_lane(&key, "X", Suit::Hearts, overcall, Some(their)));
            entries.extend(major_lane(
                &key,
                "1♥",
                Suit::Spades,
                bid(1, Suit::Hearts),
                Some(their),
            ));
        }
        Suit::Hearts => {
            entries.extend(major_lane(&key, "X", Suit::Spades, overcall, Some(their)));
        }
        _ => entries.extend(major_lane(&key, "X", Suit::Hearts, overcall, Some(their))),
    }

    // Notrump: the natural responses are the uncontested ones.
    entries.extend(node(&format!("{key} 1NT -"), after_notrump()));
    entries.extend(node(&format!("{key} 2NT -"), after_jump_notrump()));
    if their != Suit::Spades {
        let relay = format!("{key} 1♠ -");
        entries.extend(node(&relay, after_notrump_transfer(their)));
        entries.extend(ladder_entries(&format!("{relay} 1NT -")));
        entries.extend(ladder_entries(&format!("{relay} 2♣ -")));
        entries.extend(node(&format!("{relay} 3NT -"), pass()));
        for major in MAJORS {
            if major != their {
                entries.extend(node(
                    &format!("{relay} {} -", Call::Bid(bid(2, major))),
                    close(bid(4, major), len(major, 3..), bid(3, NOTRUMP)),
                ));
            }
        }
    }

    // The two-level transfers to a minor, ten points up.
    let mut minors = vec![("2♠", bid(3, Suit::Clubs))];
    if their != Suit::Diamonds {
        minors.push(("2♣", bid(2, Suit::Diamonds)));
    }
    for (call, completion) in minors {
        let shown = format!("{key} {call} -");
        entries.extend(node(&shown, after_minor_transfer(completion, their)));
        entries.extend(node(&format!("{shown} 3NT -"), pass()));
        entries.extend(ladder_entries(&format!(
            "{shown} {} -",
            Call::Bid(completion)
        )));
    }

    // Hearts over their spades, ten points up.
    if their == Suit::Spades {
        let shown = format!("{key} 2♦ -");
        entries.extend(node(&shown, after_heart_transfer()));
        entries.extend(node(
            &format!("{shown} 2♥ -"),
            ladder().rule(
                bid(4, Suit::Hearts),
                130,
                points(13..) & len(Suit::Hearts, 6..),
            ),
        ));
        entries.extend(node(&format!("{shown} 2♥ - 2NT -"), accept()));
        entries.extend(node(
            &format!("{shown} 3♥ -"),
            Rules::new()
                .rule(bid(4, Suit::Hearts), 100, points(12..))
                .rule(Call::Pass, 0, hcp(0..)),
        ));
        for game in ["2♥ - 3NT", "2♥ - 4♥", "3♥ - 4♥", "3NT", "4♥"] {
            entries.extend(node(&format!("{shown} {game} -"), pass()));
        }
    }

    // The weak transfers to a six-card major.
    for major in MAJORS {
        let below = step_below(major);
        if Strain::from(below) < Strain::from(their) || major == their {
            continue;
        }
        let shown = format!("{key} {} -", Call::Bid(bid(2, below)));
        let m = |level| Call::Bid(bid(level, major));
        entries.extend(node(&shown, after_weak_transfer(major)));
        entries.extend(node(&format!("{shown} {} -", m(2)), pass()));
        entries.extend(node(
            &format!("{shown} {} -", m(3)),
            Rules::new()
                .rule(bid(4, major), 100, points(7..))
                .rule(Call::Pass, 0, hcp(0..)),
        ));
        entries.extend(node(&format!("{shown} {} -", m(4)), pass()));
        entries.extend(node(&format!("{shown} {} - {} -", m(3), m(4)), pass()));
    }

    // The negative free bid: opener passes short of a game force.
    let (free, game) = match their {
        Suit::Diamonds => ("2♣", None),
        Suit::Hearts => ("2♦", None),
        _ => ("2♥", Some(Suit::Hearts)),
    };
    let limited = Rules::new().rule(Call::Pass, 0, points(..=16));
    entries.extend(node(
        &format!("{key} {free} -"),
        match game {
            Some(major) => limited.rule(bid(4, major), 120, points(17..) & len(major, 2..)),
            None => limited.rule(bid(3, NOTRUMP), 120, hcp(18..) & stopper_in(their)),
        },
    ));

    // The preempts: opener passes short of a game force.
    let mut preempts = vec![Suit::Clubs];
    if their != Suit::Diamonds {
        preempts.push(Suit::Diamonds);
    }
    if their == Suit::Spades {
        preempts.push(Suit::Hearts);
    }
    for suit in preempts {
        entries.extend(node(
            &format!("{key} {} -", Call::Bid(bid(3, suit))),
            Rules::new().rule(Call::Pass, 0, points(..=17)),
        ));
    }
    entries
}

/// The suit whose bid transfers into `major`
fn step_below(major: Suit) -> Suit {
    if major == Suit::Hearts {
        Suit::Diamonds
    } else {
        Suit::Hearts
    }
}

/// Opener over `1♣ (X) 1♠!` (8+, five diamonds)
fn after_diamond_transfer() -> Rules {
    let mut rules = Rules::new();
    for (major, weight) in [(Suit::Spades, 205), (Suit::Hearts, 200)] {
        rules = rules.rule(bid(2, major), weight, points(17..) & len(major, 5..));
    }
    rules
        .rule(bid(3, NOTRUMP), 150, hcp(17..))
        .rule(
            bid(2, Suit::Diamonds),
            140,
            points(..=16) & len(Suit::Diamonds, 3..) & !balanced(),
        )
        .rule(
            bid(2, Suit::Clubs),
            130,
            points(..=16) & len(Suit::Clubs, 5..) & len(Suit::Diamonds, ..3),
        )
        .rule(bid(1, NOTRUMP), 50, hcp(0..))
}

/// Opener over `1♣ (X) 1NT!` (8+, five clubs): the completion short of a
/// game force
// ponytail: the page's `2♦!`, an unbalanced game force, is withheld.
fn after_club_transfer() -> Rules {
    let mut rules = Rules::new();
    for (major, weight) in [(Suit::Spades, 205), (Suit::Hearts, 200)] {
        rules = rules.rule(bid(2, major), weight, points(17..) & len(major, 5..));
    }
    rules
        .rule(bid(3, NOTRUMP), 150, hcp(17..))
        .rule(bid(2, Suit::Clubs), 50, hcp(0..))
        .alert(COMPLETION)
}

/// Opener when `1♣ (X)` is passed round to them
///
/// The book has no table here (jdh8's call, `docs/strawberry.md` R40); this
/// is its `1♣ (X) XX -` table read for a weak responder: opener passes only
/// when `1♣` doubled is good, so the one-level suits are escapes.  Before it
/// the floor sat on 146 of 409,600 boards a cell against 102 (round 3),
/// −6.9 IMPs a board against `advanced`, a Polish `1♣` holding two clubs.
/// Five clubs pass, a balanced 18+ bids `1NT`, a five-card major bids it,
/// then `1♦` on three and the cheaper four-card major; every 12–14 balanced
/// hand with four clubs or fewer has one of them.
// ponytail: the escapes' continuations (their double of the escape,
// responder's rescue) are the floor's.
fn escape_over_double() -> Rules {
    Rules::new()
        .rule(Call::Pass, 300, len(Suit::Clubs, 5..))
        .rule(bid(1, NOTRUMP), 250, hcp(18..) & balanced())
        .rule(bid(1, Suit::Spades), 230, len(Suit::Spades, 5..))
        .rule(bid(1, Suit::Hearts), 225, len(Suit::Hearts, 5..))
        .rule(bid(1, Suit::Diamonds), 210, len(Suit::Diamonds, 3..))
        .rule(bid(1, Suit::Hearts), 200, len(Suit::Hearts, 4..))
        .rule(bid(1, Suit::Spades), 190, len(Suit::Spades, 4..))
        .rule(Call::Pass, 0, hcp(0..))
}

/// Everything under their double
fn double_entries() -> Vec<Entry> {
    let key = "P* 1♣ (X)";
    let mut entries = node(key, over_double());
    entries.extend(node(&format!("{key} - -"), escape_over_double()));
    entries.extend(major_lane(
        key,
        "1♦",
        Suit::Hearts,
        bid(1, Suit::Diamonds),
        None,
    ));
    entries.extend(major_lane(
        key,
        "1♥",
        Suit::Spades,
        bid(1, Suit::Hearts),
        None,
    ));
    for (call, rebids, minimums) in [
        ("1♠", after_diamond_transfer(), &["1NT", "2♣", "2♦"][..]),
        ("1NT", after_club_transfer(), &["2♣"][..]),
    ] {
        let shown = format!("{key} {call} -");
        entries.extend(node(&shown, rebids));
        entries.extend(node(&format!("{shown} 3NT -"), pass()));
        for minimum in minimums {
            entries.extend(ladder_entries(&format!("{shown} {minimum} -")));
        }
        for major in MAJORS {
            entries.extend(node(
                &format!("{shown} {} -", Call::Bid(bid(2, major))),
                close(bid(4, major), len(major, 3..), bid(3, NOTRUMP)),
            ));
        }
    }
    for suit in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
        entries.extend(node(
            &format!("{key} {} -", Call::Bid(bid(2, suit))),
            Rules::new().rule(Call::Pass, 0, points(..=17)),
        ));
    }
    entries
}

/// Responder's first call over their natural `2♣`: systems on
///
/// "Treat `1♣ (2♣+)` like `1NT (2♣+)`": the double is Stayman and the red
/// suits transfer.  Opener has shown 12 where the notrump opening shows 15,
/// so every strength is three points higher than over `1NT`.
// ponytail: Stayman, the major transfers and natural notrump; no minor-suit
// structure, no Smolen, no Texas.
fn over_two_clubs() -> Rules {
    let no_major = || and(MAJORS, ..4);
    let stop = || stopper_in(Suit::Clubs);
    Rules::new()
        .rule(bid(3, NOTRUMP), 190, hcp(13..=15) & stop() & no_major())
        .rule(bid(2, NOTRUMP), 185, hcp(11..=12) & stop() & no_major())
        .rule(
            bid(2, Suit::Hearts),
            170,
            points(6..) & len(Suit::Spades, 5..),
        )
        .alert(TRANSFER)
        .rule(
            bid(2, Suit::Diamonds),
            165,
            points(6..) & len(Suit::Hearts, 5..),
        )
        .alert(TRANSFER)
        .rule(Call::Double, 150, points(10..) & or(MAJORS, 4..))
        .alert(STAYMAN)
        .rule(Call::Double, 120, hcp(11..))
        .alert(STAYMAN)
        .rule(Call::Pass, 0, hcp(0..))
}

/// Opener's answer to the Stayman double of `(2♣)`
///
/// A minimum names its major, hearts first, or denies one with `2♦!`; 15+
/// jumps in the major or bids notrump over their clubs.
fn after_stayman() -> Rules {
    let stop = || stopper_in(Suit::Clubs);
    Rules::new()
        .rule(bid(3, NOTRUMP), 160, hcp(18..) & stop() & and(MAJORS, ..4))
        .rule(
            bid(3, Suit::Hearts),
            155,
            points(15..) & len(Suit::Hearts, 4..),
        )
        .rule(
            bid(3, Suit::Spades),
            150,
            points(15..) & len(Suit::Spades, 4..),
        )
        .rule(
            bid(2, NOTRUMP),
            140,
            hcp(15..=17) & stop() & and(MAJORS, ..4),
        )
        .rule(bid(2, Suit::Hearts), 130, len(Suit::Hearts, 4..))
        .rule(bid(2, Suit::Spades), 125, len(Suit::Spades, 4..))
        .rule(bid(2, Suit::Diamonds), 50, hcp(0..))
        .alert(DENIAL)
}

/// Opener's answer to a transfer over `(2♣)`: game on a game force with
/// three, the jump on 15–16 with four, else the completion
fn after_two_clubs_transfer(major: Suit) -> Rules {
    Rules::new()
        .rule(bid(4, major), 130, points(17..) & len(major, 3..))
        .rule(bid(3, major), 120, points(15..=16) & len(major, 4..))
        .rule(bid(2, major), 50, hcp(0..))
        .alert(COMPLETION)
}

/// Opener in the pass-out seat after `1♣ (2♣) - -`: a strong hand reopens
// ponytail: responder's answer to the reopening is the floor's.
fn reopening() -> Rules {
    let mut rules = Rules::new();
    for (major, weight) in [(Suit::Spades, 160), (Suit::Hearts, 155)] {
        rules = rules.rule(bid(2, major), weight, points(17..) & len(major, 5..));
    }
    rules
        .rule(
            bid(2, NOTRUMP),
            150,
            hcp(18..=20) & stopper_in(Suit::Clubs) & balanced(),
        )
        .rule(Call::Double, 140, points(17..))
        .rule(Call::Pass, 0, hcp(0..))
}

/// Opener's cue of their weak jump over a transfer it would otherwise
/// complete: the strong leg with no stopper
const DRIVE_CUE: Alert = Alert("strawberry:drive-cue");

/// Opener's strong leg, which every action of responder's over their weak
/// jump forces to game
fn strong() -> crate::bidding::constraint::Cons<impl crate::bidding::constraint::Constraint + Clone>
{
    points(17..)
}

/// A strong opener over responder's natural `2M`: game, in the major on a
/// doubleton when their suit is open
///
/// No catch-all on purpose: a weaker opener leaves the table without mass
/// and the borrowed sign-off raise answers.
fn drive_over_escape(major: Suit, their: Suit) -> Rules {
    let game = bid(4, major);
    Rules::new()
        .rule(game, 130, strong() & len(major, 3..))
        .rule(bid(3, NOTRUMP), 120, strong() & stopper_in(their))
        .rule(game, 110, strong() & len(major, 2..))
        .rule(bid(3, NOTRUMP), 100, strong())
}

/// Responder over opener's `3NT`: a six-card major plays there
fn correct(their: Suit) -> Rules {
    let mut rules = Rules::new();
    for major in MAJORS {
        if major != their {
            rules = rules.rule(bid(4, major), 100, len(major, 6..));
        }
    }
    rules.rule(Call::Pass, 0, hcp(0..))
}

/// Responder over the cue: `3NT` on a stopper, else game in the long suit
fn over_drive_cue(their: Suit) -> Rules {
    let mut rules = Rules::new().rule(bid(3, NOTRUMP), 130, stopper_in(their));
    for major in MAJORS {
        if major != their {
            rules = rules.rule(bid(4, major), 120, len(major, 5..));
        }
    }
    for minor in [Suit::Clubs, Suit::Diamonds] {
        if minor != their {
            rules = rules.rule(bid(5, minor), 110, len(minor, 5..));
        }
    }
    rules.rule(bid(3, NOTRUMP), 0, hcp(0..))
}

/// A strong opener over responder's double: game on a five-card major and
/// short trumps; over `(2♥)`/`(2♠)` a sit on two or more trumps, `3NT` on a
/// stopper only when shorter; over `(2♦)` `3NT` on a stopper without four
/// trumps; else the borrowed answer (sit, or run)
///
/// Round 7 bid `3NT` on two or three of their major and lost to the sit,
/// about 3 IMPs a board at every honour count (docs/strawberry.md, round 7
/// probe).
fn drive_over_double(their: Suit) -> Rules {
    let notrump_max = if their == Suit::Diamonds { 3 } else { 1 };
    let mut rules = Rules::new();
    for major in MAJORS {
        if major != their {
            rules = rules.rule(
                bid(4, major),
                130,
                strong() & len(major, 5..) & len(their, ..=2),
            );
        }
    }
    if their != Suit::Diamonds {
        rules = rules.rule(Call::Pass, 110, strong() & len(their, 2..));
    }
    rules.rule(
        bid(3, NOTRUMP),
        120,
        strong() & stopper_in(their) & len(their, ..=notrump_max),
    )
}

/// Their weak jump to `2♦`/`2♥`/`2♠`: the strong opener's game drive over
/// responder's natural `2M` and double, laid over the borrowed house
/// Transfer Lebensohl (`strawberry::book` grafts it)
///
/// Responder's weakest action is worth game opposite 17, so the strong leg
/// never passes below game.  Exact nodes, which resolve before the grafted
/// sections; an opener short of 17 falls through to those.  The rest of
/// responder's calls are Rubinsohl's ([`rubinsohl_entries`]).
// ponytail: every seat after an opponent acts over the drive (bar their
// double of the cue) is the floor's.
fn weak_jump_entries(their: Suit) -> Vec<Entry> {
    let key = format!("P* 1♣ (2{})", Strain::from(their));
    let notrump = bid(3, NOTRUMP);
    let mut entries = Vec::new();
    let settle = |entries: &mut Vec<Entry>, auction: String| {
        entries.extend(node(&format!("{auction} -"), pass()));
    };

    // Responder's natural two-level major.
    for major in MAJORS {
        if (major as u8) <= (their as u8) {
            continue;
        }
        let escape = format!("{key} {} -", bid(2, major));
        entries.extend(node(&escape, drive_over_escape(major, their)));
        entries.extend(node(&format!("{escape} {notrump} -"), correct(their)));
        settle(&mut entries, format!("{escape} {}", bid(4, major)));
        settle(
            &mut entries,
            format!("{escape} {notrump} - {}", bid(4, major)),
        );
    }

    // The double.
    let doubled = format!("{key} X -");
    entries.extend(node(&doubled, drive_over_double(their)));
    settle(&mut entries, format!("{doubled} {notrump}"));
    for major in MAJORS {
        if major != their {
            settle(&mut entries, format!("{doubled} {}", bid(4, major)));
        }
    }
    entries
}

/// Rubinsohl's weak arm: the HCP from which a six-card suit transfers at
/// any strength (`2NT!`/`3♣!` to the minors, `3♦!` to hearts over `(2♠)`);
/// `None` keeps those transfers to the invitational hand
const WEAK_TRANSFER_HCP: Option<u8> = Some(6);

/// A Rubinsohl transfer, to the suit above the call
const RUBINSOHL: Alert = Alert("strawberry:rubinsohl-transfer");
/// Rubinsohl's Stayman: `3♣!` over `(2♦)`, `3♦!` over `(2♥)`, the cue over
/// `(2♠)`; a game force with four cards in an unbid major
const RUBINSOHL_STAYMAN: Alert = Alert("strawberry:rubinsohl-stayman");
/// The top transfer, `3♠!` over `(2♦)`/`(2♥)` and `3♥!` over `(2♠)`: a game
/// force in clubs, to `3NT` with a stopper or `4♣` without
const CLUB_FORCE: Alert = Alert("strawberry:rubinsohl-club-force");

/// Responder's calls over `1♣ (2x)` in Rubinsohl
/// (<https://polish.club/1NT/Competition.html>, which `1C/Competition.md`
/// borrows: "treat `1♣ (2♣+)` like `1NT (2♣+)`")
///
/// `(their, call, target)` for each transfer; `None` for the target of the
/// top call, the club game force.  The transfers to a major from `(2♦)` and to
/// spades from `(2♥)` are invitational and up, the others any strength
/// ([`WEAK_TRANSFER_HCP`]).
fn rubinsohl_calls(their: Suit) -> (Vec<(Bid, Suit, bool)>, Bid, Bid) {
    use Suit::{Clubs, Diamonds, Hearts, Spades};
    let two_nt = bid(2, NOTRUMP);
    match their {
        // (transfer, target, any strength), Stayman, club force
        Diamonds => (
            vec![
                (two_nt, Clubs, true),
                (bid(3, Diamonds), Hearts, false),
                (bid(3, Hearts), Spades, false),
            ],
            bid(3, Clubs),
            bid(3, Spades),
        ),
        Hearts => (
            vec![
                (two_nt, Clubs, true),
                (bid(3, Clubs), Diamonds, true),
                (bid(3, Hearts), Spades, false),
            ],
            bid(3, Diamonds),
            bid(3, Spades),
        ),
        _ => (
            vec![
                (two_nt, Clubs, true),
                (bid(3, Clubs), Diamonds, true),
                (bid(3, Diamonds), Hearts, true),
            ],
            bid(3, Spades),
            bid(3, Hearts),
        ),
    }
}

/// Responder over `1♣ (2x)`: the double (optional, as the borrowed one), a
/// natural `2M` to 10, Rubinsohl's transfers and Stayman, `3NT` to play
fn rubinsohl_responder(their: Suit) -> Rules {
    let (transfers, stayman, club_force) = rubinsohl_calls(their);
    let mut rules = Rules::new();
    for (call, target, any) in transfers {
        let weight = if MAJORS.contains(&target) { 180 } else { 145 };
        rules = rules
            .rule(call, weight, len(target, 5..) & points(11..))
            .alert(RUBINSOHL);
        if let (true, Some(floor)) = (any, WEAK_TRANSFER_HCP) {
            rules = rules
                .rule(call, 135, len(target, 6..) & hcp(floor..))
                .alert(RUBINSOHL);
        }
    }
    let four = |major: Suit| len(major, 4..);
    rules = match their {
        Suit::Diamonds => rules.rule(stayman, 170, or(MAJORS, 4..) & points(13..)),
        Suit::Hearts => rules.rule(stayman, 170, four(Suit::Spades) & points(13..)),
        _ => rules.rule(stayman, 170, four(Suit::Hearts) & points(13..)),
    }
    .alert(RUBINSOHL_STAYMAN);
    rules = rules
        .rule(club_force, 145, len(Suit::Clubs, 6..) & points(13..))
        .alert(CLUB_FORCE)
        .rule(bid(3, NOTRUMP), 150, points(13..) & stopper_in(their))
        .rule(Call::Double, 155, len(their, 2..=3) & hcp(8..));
    for major in MAJORS {
        if (major as u8) > (their as u8) {
            rules = rules.rule(
                bid(2, major),
                140,
                len(major, 5..) & points(..=10) & hcp(5..),
            );
        }
    }
    rules.rule(Call::Pass, 0, hcp(0..))
}

/// Opener over a Rubinsohl transfer to `target`; `any` when it may be weak
///
/// A transfer that may be weak is completed below game, so the strong opener
/// drives: game in a major on three cards, `3NT` on a stopper, else the cue
/// (to [`over_drive_cue`]).  Opposite an invitational major transfer the
/// game raise and `3NT` start at 13.
fn rubinsohl_completion(target: Suit, their: Suit, any: bool) -> Rules {
    let game = points(if any { 17 } else { 13 }..);
    let mut rules = Rules::new();
    if MAJORS.contains(&target) {
        // Where the cue is below the transfer, the strong leg plays game on
        // a doubleton rather than complete.
        rules = rules
            .rule(bid(4, target), 160, game.clone() & len(target, 3..))
            .rule(bid(4, target), 105, strong());
    }
    rules
        .rule(bid(3, NOTRUMP), 150, game & stopper_in(their))
        .rule(bid(3, their), 120, strong())
        .alert(DRIVE_CUE)
        .rule(bid(3, target), 100, hcp(0..))
        .alert(COMPLETION)
}

/// Responder over opener's completion: the weak and invitational hands pass,
/// the game force bids game (in a major on six, `3NT` on a stopper)
fn after_rubinsohl_completion(target: Suit, their: Suit) -> Rules {
    let force = points(13..);
    let game = if MAJORS.contains(&target) {
        bid(4, target)
    } else {
        bid(5, target)
    };
    Rules::new()
        .rule(game, 130, force.clone() & len(target, 6..))
        .rule(bid(3, NOTRUMP), 120, force.clone() & stopper_in(their))
        .rule(game, 110, force)
        .rule(Call::Pass, 0, hcp(0..))
}

/// Opener over Rubinsohl's Stayman: the asked major, `3NT` on a stopper, else
/// the cue (no major, no stopper); over `(2♠)` the cue is the ask, so the
/// last resort is the longer minor at four
fn rubinsohl_stayman_answer(their: Suit, stayman: Bid) -> Rules {
    let mut rules = Rules::new();
    for (major, weight) in [(Suit::Hearts, 162), (Suit::Spades, 160)] {
        if major == their {
            continue;
        }
        let level = if bid(3, major) > stayman { 3 } else { 4 };
        rules = rules.rule(bid(level, major), weight, len(major, 4..));
    }
    rules = rules.rule(bid(3, NOTRUMP), 140, stopper_in(their));
    if bid(3, their) > stayman {
        rules.rule(bid(3, their), 100, hcp(0..)).alert(DRIVE_CUE)
    } else {
        rules
            .rule(
                bid(4, Suit::Diamonds),
                110,
                len(Suit::Diamonds, 4..) & len(Suit::Clubs, ..5),
            )
            .rule(bid(4, Suit::Clubs), 100, hcp(0..))
    }
}

/// Responder over a major shown in answer to Stayman: game in the fit, else
/// `3NT`
fn over_stayman_major(major: Suit) -> Rules {
    Rules::new()
        .rule(bid(4, major), 130, len(major, 4..))
        .rule(bid(3, NOTRUMP), 0, hcp(0..))
}

/// Responder over opener's `4m` after the Stayman cue over `(2♠)`: game in
/// the minor on three, else `4♥` on five or `3NT` is gone, so the minor
// ponytail: no slam try; five of the minor is the catch-all.
fn over_stayman_minor(minor: Suit) -> Rules {
    Rules::new().rule(bid(5, minor), 0, hcp(0..))
}

/// Opener over the club game force: `3NT` on a stopper, else `4♣`
fn club_force_answer(their: Suit) -> Rules {
    Rules::new()
        .rule(bid(3, NOTRUMP), 140, stopper_in(their))
        .rule(bid(4, Suit::Clubs), 100, hcp(0..))
        .alert(COMPLETION)
}

/// Rubinsohl over `1♣ (2x)`: responder's table and, for each artificial
/// call, opener's answer (also when fourth hand doubles it) and responder's
/// next call
// ponytail: opener's double or redouble of fourth hand's interference, every
// slam try, and opener after responder's game-forcing rebid are the floor's.
fn rubinsohl_entries(their: Suit) -> Vec<Entry> {
    let key = format!("P* 1♣ (2{})", Strain::from(their));
    let (transfers, stayman, club_force) = rubinsohl_calls(their);
    let notrump = bid(3, NOTRUMP);
    let mut entries = node(&key, rubinsohl_responder(their));
    let settle = |entries: &mut Vec<Entry>, auction: String| {
        entries.extend(node(&format!("{auction} -"), pass()));
    };
    for (call, target, any) in transfers {
        for interference in ["-", "(X)"] {
            entries.extend(node(
                &format!("{key} {call} {interference}"),
                rubinsohl_completion(target, their, any),
            ));
        }
        let done = format!("{key} {call} - {} -", bid(3, target));
        entries.extend(node(&done, after_rubinsohl_completion(target, their)));
        settle(&mut entries, format!("{done} {notrump}"));
        let cue = format!("{key} {call} - {}", bid(3, their));
        entries.extend(node(&format!("{cue} -"), over_drive_cue(their)));
        settle(&mut entries, format!("{cue} - {notrump}"));
        entries.extend(node(&format!("{key} {call} - {notrump} -"), correct(their)));
        for major in MAJORS {
            if major != their {
                settle(
                    &mut entries,
                    format!("{key} {call} - {notrump} - {}", bid(4, major)),
                );
            }
        }
        if MAJORS.contains(&target) {
            settle(&mut entries, format!("{key} {call} - {}", bid(4, target)));
            settle(&mut entries, format!("{done} {}", bid(4, target)));
        }
    }
    for interference in ["-", "(X)"] {
        entries.extend(node(
            &format!("{key} {stayman} {interference}"),
            rubinsohl_stayman_answer(their, stayman),
        ));
        entries.extend(node(
            &format!("{key} {club_force} {interference}"),
            club_force_answer(their),
        ));
    }
    let asked = format!("{key} {stayman} -");
    for major in MAJORS {
        if major == their {
            continue;
        }
        let level = if bid(3, major) > stayman { 3 } else { 4 };
        let shown = format!("{asked} {} -", bid(level, major));
        if level == 3 {
            entries.extend(node(&shown, over_stayman_major(major)));
            settle(&mut entries, format!("{shown} {}", bid(4, major)));
            settle(&mut entries, format!("{shown} {notrump}"));
        } else {
            entries.extend(node(&shown, pass()));
        }
    }
    if bid(3, their) > stayman {
        entries.extend(node(
            &format!("{asked} {} -", bid(3, their)),
            over_drive_cue(their),
        ));
    } else {
        for minor in [Suit::Clubs, Suit::Diamonds] {
            entries.extend(node(
                &format!("{asked} {} -", bid(4, minor)),
                over_stayman_minor(minor),
            ));
        }
    }
    let forced = format!("{key} {club_force} -");
    entries.extend(node(
        &format!("{forced} 4♣ -"),
        over_stayman_minor(Suit::Clubs),
    ));
    settle(&mut entries, format!("{forced} {notrump}"));
    entries
}

/// Everything under their `2♣` overcall
fn two_clubs_entries() -> Vec<Entry> {
    let key = "P* 1♣ (2♣)";
    let game = bid(3, NOTRUMP);
    let mut entries = node(key, over_two_clubs());
    entries.extend(node(&format!("{key} - -"), reopening()));
    entries.extend(node(&format!("{key} 2NT -"), accept()));
    entries.extend(node(&format!("{key} 3NT -"), pass()));

    // Stayman.
    let asked = format!("{key} X -");
    entries.extend(node(&asked, after_stayman()));
    // No major opposite: the double promised 10, so notrump at some level.
    entries.extend(node(
        &format!("{asked} 2♦ -"),
        Rules::new()
            .rule(game, 120, hcp(13..))
            .rule(bid(2, NOTRUMP), 50, hcp(0..)),
    ));
    entries.extend(node(&format!("{asked} 2♦ - 2NT -"), accept()));
    entries.extend(node(&format!("{asked} 2♦ - 3NT -"), pass()));
    entries.extend(node(
        &format!("{asked} 2NT -"),
        Rules::new().rule(game, 50, hcp(0..)),
    ));
    entries.extend(node(&format!("{asked} 2NT - 3NT -"), pass()));
    entries.extend(node(&format!("{asked} 3NT -"), pass()));
    for major in MAJORS {
        let m = |level| Call::Bid(bid(level, major));
        let shown = format!("{asked} {} -", m(2));
        entries.extend(node(
            &shown,
            Rules::new()
                .rule(bid(4, major), 130, points(12..) & len(major, 4..))
                .rule(bid(3, major), 120, len(major, 4..))
                .rule(game, 110, hcp(13..))
                .rule(bid(2, NOTRUMP), 50, hcp(0..)),
        ));
        entries.extend(node(
            &format!("{shown} {} -", m(3)),
            Rules::new()
                .rule(bid(4, major), 100, points(13..))
                .rule(Call::Pass, 0, hcp(0..)),
        ));
        entries.extend(node(&format!("{shown} {} -", m(4)), pass()));
        // ponytail: opener with both majors does not correct to spades;
        // the double may be values with no major.
        entries.extend(node(&format!("{shown} 2NT -"), accept()));
        entries.extend(node(&format!("{shown} 3NT -"), pass()));
        // The 15+ jump: the major on four, else notrump.
        entries.extend(node(
            &format!("{asked} {} -", m(3)),
            close(bid(4, major), len(major, 4..), game),
        ));
        entries.extend(node(&format!("{asked} {} - {} -", m(3), m(4)), pass()));
        entries.extend(node(&format!("{asked} {} - 3NT -", m(3)), pass()));
    }

    // The transfers.
    for major in MAJORS {
        let m = |level| Call::Bid(bid(level, major));
        let shown = format!("{key} {} -", Call::Bid(bid(2, step_below(major))));
        entries.extend(node(&shown, after_two_clubs_transfer(major)));
        let completed = format!("{shown} {} -", m(2));
        entries.extend(node(
            &completed,
            Rules::new()
                .rule(bid(4, major), 140, points(13..) & len(major, 6..))
                .rule(game, 130, hcp(13..))
                .rule(bid(3, major), 120, points(10..=12) & len(major, 6..))
                .rule(bid(2, NOTRUMP), 110, hcp(10..=12))
                .rule(Call::Pass, 0, hcp(0..)),
        ));
        entries.extend(node(
            &format!("{completed} 2NT -"),
            Rules::new()
                .rule(bid(4, major), 120, points(14..) & len(major, 3..))
                .rule(game, 110, hcp(14..))
                .rule(bid(3, major), 100, len(major, 3..))
                .rule(Call::Pass, 0, hcp(0..)),
        ));
        entries.extend(node(
            &format!("{completed} 3NT -"),
            Rules::new()
                .rule(bid(4, major), 100, len(major, 3..))
                .rule(Call::Pass, 0, hcp(0..)),
        ));
        // Game over responder's invitation on 13, over opener's jump on 8.
        for (raise, floor) in [
            (format!("{completed} {} -", m(3)), 13),
            (format!("{shown} {} -", m(3)), 8),
        ] {
            entries.extend(node(
                &raise,
                Rules::new().rule(bid(4, major), 100, points(floor..)).rule(
                    Call::Pass,
                    0,
                    hcp(0..),
                ),
            ));
        }
        for settled in [
            format!("{completed} {} -", m(4)),
            format!("{shown} {} -", m(4)),
            format!("{shown} {} - {} -", m(3), m(4)),
        ] {
            entries.extend(node(&settled, pass()));
        }
    }
    entries
}

/// The contested Polish `1♣` as one row package, for the competitive book
pub(super) fn package() -> Package {
    Package {
        name: "strawberry-one-club-competition",
        gate: |_| true,
        entries: |_: &Agreements| {
            let mut entries = double_entries();
            for their in [Suit::Diamonds, Suit::Hearts, Suit::Spades] {
                entries.extend(overcall_entries(their));
            }
            entries.extend(two_clubs_entries());
            for their in [Suit::Diamonds, Suit::Hearts, Suit::Spades] {
                entries.extend(weak_jump_entries(their));
                entries.extend(rubinsohl_entries(their));
            }
            entries
        },
    }
}

/// The prefixes whose `1NT` rebid borrows the house XYZ, each with the
/// major the uncontested response would have named: `(theirs, ours, major)`
///
/// `strawberry::book` grafts the house subtree under `1♣ - 1M - 1NT` at
/// `1♣ (theirs) ours - 1NT` in every seat.
pub(super) fn notrump_rebids() -> [(Call, Call, Suit); 6] {
    let one = |suit: Suit| Call::Bid(bid(1, suit));
    [
        (Call::Double, one(Suit::Diamonds), Suit::Hearts),
        (Call::Double, one(Suit::Hearts), Suit::Spades),
        (one(Suit::Diamonds), Call::Double, Suit::Hearts),
        (one(Suit::Diamonds), one(Suit::Hearts), Suit::Spades),
        (one(Suit::Hearts), Call::Double, Suit::Spades),
        (one(Suit::Spades), Call::Double, Suit::Hearts),
    ]
}
