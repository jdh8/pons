//! The Polish `1♣` (<https://polish.club/1C.html>): responses and opener's
//! rebids
//!
//! Authored so far, each table from the page named:
//!
//! * **Responder's first call** ([`responses`], `1C.md`) — the negative
//!   `1♦!`, positive majors from 7, the notrump ladder, the swapped
//!   game-forcing `2♣!`/`2♦!`, Reverse Flannery `2♥!`, the invitations — and
//!   the passed-hand table, where the game forces become invitations.
//! * **Opener's rebid** after `1♦!` ([`after_negative`], `1C/1D.md`), after a
//!   positive major ([`after_positive`], `1C/1M.md`), after `1NT`/`2NT`
//!   (`1C/1NT.md`), the minor game forces (`1C/2CD.md`) and Reverse Flannery
//!   (`1C/2H.md`).
//! * **Round two** where the page is a single table: responder over
//!   `1♣ - 1♦ - 1M`, `2♣` and `2♦!`, opener over `1♣ - 1♦ - 1M - 1NT`, and
//!   the reverse-445566 steps over Odwrotka (`1C/1M/2D.md`).
//! * **Checkback Gladiator** over `1♣ - 1♥ - 1♠`
//!   (`1C/1M/CheckbackGladiator.md`): the `2♣!` puppet with its weak and
//!   balanced-invitation variants, the game-forcing `2♦!`, and opener's
//!   rebid over `1NT`.
//! * **The strong rebids over `1♦!`**: the house 2NT structure under
//!   `2♦!` ([`two_notrump_rows`], one point lower than over the opening),
//!   standing in for the page's Muppet tree, and responder's placement over
//!   the 20–23 `2M`.
//! * **Systems on over the 18–20 `1NT` rebid** ([`after_strong_notrump`],
//!   `1C/1D.md`): Stayman and the major transfers on the bands three points
//!   below the opening's, to the last call of both hands.
//!
//! Left to the floor, and listed in `docs/strawberry.md`: the shaped
//! invitations and slam tries of Checkback Gladiator, the relay answers over
//! `1♣ - 1NT - 2♦!`, the Muppet tree proper, the minor-suit, Puppet, 5-5,
//! splinter and Texas calls over the 18–20 `1NT` rebid, opener's splinters
//! and two-suited jumps, and Namyats.
//! The contested tables are the sibling `competition` module's.  An artificial ask whose answers are not authored
//! is withheld rather than bid: the hands it would take stay in the natural
//! rows.
//!
//! "FG" for opener opposite a positive is 17+ points, as the competitive
//! chapter states it; an invitation is 15–16.
//!
//! # The club invitation (book-lab round 15)
//!
//! The page invites with six clubs by `1♣ - 3♣` on 9–11.  jdh8's proposal
//! (`research/1c-3c-swedish-club.md` in the book repo) makes that call
//! constructive, 7–10, and sends the invitation elsewhere: [`ClubInvite`]
//! names the three treatments and [`CLUB_INVITE`] picks the one this build
//! plays.  The invitation is 11 points, or 9–10 with two of the top three
//! club honors ([`club_invitation`]); under the two alternatives every other
//! 7–10 bids the constructive `3♣`.
//!
//! No page gives opener's call over an invitation in a minor, so one rule
//! serves every treatment ([`game_opposite`]): `3NT` on [`ACCEPT`] (24) HCP
//! between the hands counting the invitation at its floor, or on one less
//! with three cards in the suit; `6m` on 22+ HCP with a doubleton; and a
//! forcing `3M` on five cards and those 24 HCP, which responder raises on three and otherwise
//! converts to `3NT`.
//!
//! Under [`ClubInvite::BothMinors`], `1♣ - 2♠!` is both minors, five-four or
//! better, as a passed hand's is: opener bids the longer minor (clubs on
//! equal length), `3NT` on 15, a forcing `3M` or `6NT`.  The invitation in
//! one minor, diamonds as well as clubs, bids the negative and jumps to `3♣`
//! or `3♦` over `1M`.  Over opener's `2♣` there is no jump, since opener may
//! hold long clubs: the diamond hand bids a `2♦` widened from 7–9 to 7–11.
//! Opener's answer to that `2♦` ([`diamond_rebid_entries`]) is authored under
//! every treatment.
//!
//! Under [`ClubInvite::ClubLed`] (round 19), `1♣ - 2♠!` is the club-led
//! invitation: six clubs worth the invitation, or exactly five on a hand with
//! a singleton or void.  Opener declines with `3♣` on three clubs and with a
//! natural `2NT` on fewer, which responder corrects to `3♣` on six clubs or
//! to `3♦` on five diamonds; game, the forcing `3M` and the slam are as over
//! the page's `3♣`, since the six-card hand must be bid as the page bids it.
//! The diamond-led hands bid the negative and jump over `1M`: `3♦` on six
//! diamonds, `3♣!` on five diamonds and exactly four clubs, where opener
//! passes with clubs two or more longer than diamonds and otherwise bids
//! `3♦`.  Over opener's `2♣` the diamond hand bids the `2♦` widened to 7–11
//! and the two-suiter raises.  No artificial ask over `2♠!` is authored.
//!
//! Under [`ClubInvite::TwoSpades`], `1♣ - 2♠!` is six cards in either minor:
//!
//! | `1♣ - 2♠ -` | |
//! | --- | --- |
//! | `2NT!` | 22+, asks the minor (`3♣`, `3♦`) |
//! | `3♣!` | pass or correct: no game opposite clubs |
//! | `3♦!` | pass or correct: game opposite clubs (`3NT`), none opposite diamonds |
//! | `3♥`, `3♠` | forcing, five cards, 15+ HCP |
//! | `3NT` | game opposite either |
//!
//! Over `3♣ - 3♦` opener still bids `3NT` on a hand that accepts diamonds.
//! Their double of `2♠!`, of the ask or of a pass-or-correct call leaves the
//! system on.  Over their `(3♥)`/`(3♠)` opener bids `3NT` on a stopper and a
//! hand that accepts both minors, `4♣!` (pass or correct) on three cards in
//! each, and otherwise passes; anything else contested is the floor's.

use crate::bidding::agreements::Agreements;
use crate::bidding::american::notrump::two_notrump_rows;
use crate::bidding::constraint::{
    Cons, Constraint, and, balanced, hcp, len, points, stopper_in, top_honors,
};
use crate::bidding::fallback::ReplaceNext;
use crate::bidding::rows::{Entry, Package, Pattern, rebase, rows_of};
use crate::bidding::{Alert, Rules};
use contract_bridge::auction::Call;
use contract_bridge::{Bid, Strain, Suit};

/// The negative `1♦`: 0–6 any, 7–11 with no major, or 16+ balanced
const NEGATIVE: Alert = Alert("strawberry:negative-diamond");
/// `2♣` over the 18–20 `1NT` rebid: Stayman, a four-card major and 5–6
const STAYMAN: Alert = Alert("strawberry:stayman");
/// Opener's `2♦` answer to it: no four-card major
const STAYMAN_DENIAL: Alert = Alert("strawberry:stayman-no-major");
/// `2♦`/`2♥` over the 18–20 `1NT` rebid: five or more of the suit above
const JACOBY: Alert = Alert("strawberry:jacoby-transfer");
/// Opener's completion of it: nothing about the suit
const JACOBY_COMPLETION: Alert = Alert("strawberry:jacoby-completion");
/// `2♣` = game force with diamonds, `2♦` = game force with clubs (swapped)
const SWAPPED_MINOR: Alert = Alert("strawberry:swapped-minor");
/// `2♥` = 4–5 hearts and exactly five spades, 6–9
const FLANNERY: Alert = Alert("strawberry:reverse-flannery");
/// `2♠` = invitational with six diamonds
const DIAMOND_INVITE: Alert = Alert("strawberry:diamond-invite");
/// A passed hand's `2♠` = invitational with both minors
const MINORS_INVITE: Alert = Alert("strawberry:minors-invite");
/// `2♠` under [`ClubInvite::ClubLed`] = invitational, five or more clubs,
/// unbalanced
const CLUB_LED_INVITE: Alert = Alert("strawberry:club-led-invite");
/// `1♣ - 1♦ - 1M - 3♣` under [`ClubInvite::ClubLed`] = invitational, five or
/// more diamonds and four clubs
const DIAMOND_LED_INVITE: Alert = Alert("strawberry:diamond-led-invite");
/// `2♠` under [`ClubInvite::TwoSpades`] = invitational, six cards in a minor
const MINOR_INVITE: Alert = Alert("strawberry:minor-invite");
/// Opener's `2NT` over it: which minor?
const MINOR_ASK: Alert = Alert("strawberry:minor-ask");
/// Opener's `3♣`/`3♦` over it, and `4♣` over their overcall: pass or correct
const MINOR_PASS_OR_CORRECT: Alert = Alert("strawberry:minor-pass-or-correct");
/// `3♦` = balanced game force, 12–15, no four-card major
const BALANCED_FORCE: Alert = Alert("strawberry:balanced-force");
/// Opener's `2♦` over the negative: 21+, artificial and forcing
const STRONG_REBID: Alert = Alert("strawberry:strong-rebid");
/// Opener's `2NT` over the negative: 18–20 with six clubs
const CLUB_REBID: Alert = Alert("strawberry:club-rebid");
/// A call that shows four of a major beside clubs: opener's `2♦` over
/// `1♣ - 1♦ - 1M - 1NT` (17–19), and the `3M` jump over `1♣ - 2♣`
const MAJOR_AND_CLUBS: Alert = Alert("strawberry:major-and-clubs");
/// Opener's `2NT` over `1♣ - 1♦ - 1M - 1NT`: 17–19, six of the major
const SIX_MAJOR: Alert = Alert("strawberry:six-major");
/// Responder's `2NT` over `1♣ - 1♦ - 2♣`: the constructive club raise
const MIXED_RAISE: Alert = Alert("strawberry:mixed-raise");
/// Responder's `3♦` over `1♣ - 1♦ - 2♣`: 16+ balanced
const BALANCED_SLAM_TRY: Alert = Alert("strawberry:balanced-slam-try");
/// Odwrotka: `2♦` over a positive major, a game force with three-card support
pub(super) const ODWROTKA: Alert = Alert("strawberry:odwrotka");
/// One of responder's six steps over Odwrotka
const STEP: Alert = Alert("strawberry:odwrotka-step");
/// The jump in the other major over a positive: both minors, game forcing
pub(super) const BOTH_MINORS: Alert = Alert("strawberry:both-minors");

/// Responder's `2♦` over `1♣ - 1♥ - 1♠`, the game-forcing checkback, and
/// opener's `3♥` answer to it (five spades and three hearts)
const CHECKBACK: Alert = Alert("strawberry:checkback");
/// Responder's `2♣` over `1♣ - 1♥ - 1♠`: the Gladiator puppet, a weak hand
/// with somewhere to play or the balanced invitation
const PUPPET: Alert = Alert("strawberry:checkback-puppet");
/// Opener's `2♦` over the puppet: 11–16, nothing about diamonds
const PUPPET_COMPLETION: Alert = Alert("strawberry:checkback-completion");

/// Where a hand worth an invitation with six clubs goes (book-lab round 15)
///
/// Strawberry takes no knob, so each alternative is a snapshot with
/// [`CLUB_INVITE`] set (`scripts/ab-strawberry-outlets.sh`).
// The lint does not count `package_for`'s closures as building a variant; the
// tests and the snapshots build them all.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ClubInvite {
    /// The page: `1♣ - 3♣` invites, 9–11
    Direct,
    /// `1♣ - 3♣` is constructive, 7–10; the invitation bids the negative
    /// `1♦!` and jumps to `3♣` over opener's `1M`
    Negative,
    /// `1♣ - 3♣` is constructive, 7–10; `1♣ - 2♠!` invites with six cards in
    /// either minor
    TwoSpades,
    /// `1♣ - 3♣` is constructive, 7–10; `1♣ - 2♠!` invites with both minors,
    /// five-four or better, as a passed hand's does; an invitation in one
    /// minor bids the negative `1♦!` and jumps to `3♣` or `3♦` over `1M`
    BothMinors,
    /// `1♣ - 3♣` is constructive, 7–10; `1♣ - 2♠!` invites with five or more
    /// clubs on an unbalanced hand; the diamond-led invitations bid the
    /// negative `1♦!` and jump over `1M`, to `3♦` on six diamonds and to
    /// `3♣!` on five diamonds and four clubs (round 19)
    ClubLed,
}

/// The treatment this build plays: the page's
pub(super) const CLUB_INVITE: ClubInvite = ClubInvite::Direct;

/// Combined HCP on which opener bids game opposite a six-card minor, the
/// partner counted at the floor of the range shown
///
/// One less with three cards in the minor.  Round 16 of
/// `docs/strawberry.md` §6 measured 23, 24 and 25: 24 beat 23 on plain double
/// dummy in both cells and 25 did not beat 24.
const ACCEPT: u8 = 24;

/// The floor of every minor-suit invitation, in points
const INVITE: u8 = 9;
/// The floor of the constructive `1♣ - 3♣`
const CONSTRUCTIVE: u8 = 7;
/// Whether opener's forcing `3M` over a minor-suit invitation needs only the
/// five cards
///
/// A `1♣` opener with a five-card major is in the strong leg, 17+ points
/// (the club leg excludes one), so the [`ACCEPT`] gate in HCP only holds back
/// the hands upgraded for shape.  Round 17 of `docs/strawberry.md` §6 found
/// that gate, not responder's floor, moving the boards; round 18 priced
/// dropping it as a wash, so the simpler rule stands (jdh8, 2026-12-16).
const ANY_MAJOR_FORCES: bool = true;
/// Opener's slam opposite a six-card minor: HCP, on a doubleton or better
const SLAM: u8 = 22;
/// The floor of responder's `2♦` over `1♣ - 1♦ - 2♣`
const DIAMOND_REBID: u8 = 7;

pub(super) const MAJORS: [Suit; 2] = [Suit::Hearts, Suit::Spades];
pub(super) const MINORS: [Suit; 2] = [Suit::Diamonds, Suit::Clubs];

pub(super) fn bid(level: u8, strain: impl Into<Strain>) -> Bid {
    Bid::new(level, strain.into())
}

/// The rows both response tables share: majors, the notrump ladder, Reverse
/// Flannery
///
/// A positive major is 7+ points and four cards: the longer first, hearts on
/// 4-4, spades on 5-5.  `1NT` is 8–10 and `2NT` 10–11, both without a major
/// or a six-card minor; a 10-count takes `1NT`.
fn shared(rules: Rules) -> Rules {
    rules
        .rule(
            bid(2, Suit::Hearts),
            240,
            points(6..=9) & len(Suit::Spades, 5..=5) & len(Suit::Hearts, 4..=5),
        )
        .alert(FLANNERY)
        .rule(
            bid(1, Strain::Notrump),
            175,
            hcp(8..=10) & and(MAJORS, 2..=3) & and(MINORS, 2..=5),
        )
        .rule(
            bid(2, Strain::Notrump),
            170,
            hcp(10..=11) & and(MAJORS, 2..=3) & and(MINORS, 2..=5),
        )
        .rule(
            bid(1, Suit::Spades),
            165,
            points(7..)
                & ((len(Suit::Spades, 5..=5) & len(Suit::Hearts, ..6)) | len(Suit::Spades, 6..)),
        )
        .rule(
            bid(1, Suit::Hearts),
            160,
            points(7..) & len(Suit::Hearts, 4..),
        )
        .rule(
            bid(1, Suit::Spades),
            155,
            points(7..) & len(Suit::Spades, 4..),
        )
}

/// The club hand worth an invitation, within 9–11: 11, or two of the top
/// three club honors
fn club_invitation() -> Cons<impl Constraint + Clone> {
    points(INVITE + 2..) | top_honors(Suit::Clubs, 2..)
}

/// A singleton or void outside clubs: what keeps a five-card club hand out
/// of the notrump ladder
fn short_suit() -> Cons<impl Constraint + Clone> {
    len(Suit::Spades, ..=1) | len(Suit::Hearts, ..=1) | len(Suit::Diamonds, ..=1)
}

/// Opener's game opposite six cards in `minor` and a range starting at
/// `floor`: [`ACCEPT`] HCP between the hands, or one less with three-card
/// support
fn game_opposite(floor: u8, minor: Suit) -> Cons<impl Constraint + Clone> {
    hcp(ACCEPT - floor..) | (hcp(ACCEPT - 1 - floor..) & len(minor, 3..))
}

/// Opener over a natural call showing six cards in `minor` from `floor` up:
/// slam, a five-card major with the values for game, game, or `sign_off`
// ponytail: `3NT` whatever the stoppers; the pages give no table.
fn over_minor_invite(floor: u8, minor: Suit, sign_off: Call) -> Rules {
    let mut rules = Rules::new().rule(bid(6, minor), 120, hcp(SLAM..) & len(minor, 2..));
    for (major, weight) in [(Suit::Spades, 112), (Suit::Hearts, 110)] {
        rules = rules.rule(
            bid(3, major),
            weight,
            hcp(if ANY_MAJOR_FORCES { 0 } else { ACCEPT - floor }..) & len(major, 5..),
        );
    }
    rules
        .rule(bid(3, Strain::Notrump), 100, game_opposite(floor, minor))
        .rule(sign_off, 0, hcp(0..))
}

/// Below opener's forcing `3M` (five cards) over a minor-suit invitation:
/// responder raises on three, else `3NT`, and opener passes either
///
/// `node` keys a table by its tail under the invitation.
fn major_probe_entries(node: impl Fn(&str, Rules) -> Vec<Entry>) -> Vec<Entry> {
    let mut entries = Vec::new();
    for major in MAJORS {
        let probe = Call::Bid(bid(3, major));
        let game = Call::Bid(bid(4, major));
        entries.extend(node(
            &format!("{probe} -"),
            Rules::new().rule(bid(4, major), 100, len(major, 3..)).rule(
                bid(3, Strain::Notrump),
                0,
                hcp(0..),
            ),
        ));
        entries.extend(node(&format!("{probe} - {game} -"), play_it()));
        entries.extend(node(&format!("{probe} - 3NT -"), play_it()));
    }
    entries
}

/// Responder's first call by an unpassed hand
///
/// The negative `1♦!` is the catch-all, stated by its three hand types so the
/// reading is theirs: the table is total without a vacuous rule.  A game
/// force is 12+ points; with a five-card minor it bids the *other* minor,
/// without one it is the balanced `3♦!` or `3NT`.  `route` places the club
/// invitation ([`ClubInvite`]).
fn responses(route: ClubInvite) -> Rules {
    let no_major = || and(MAJORS, ..4);
    let clubs = || len(Suit::Clubs, 6..) & no_major();
    let diamonds = || points(INVITE..=11) & len(Suit::Diamonds, 6..) & no_major();
    // Constructive: every 7–10 that is not the invitation.
    let constructive =
        || points(CONSTRUCTIVE..=10) & clubs() & !(points(INVITE..) & club_invitation());
    let mut rules = Rules::new();
    for major in MAJORS {
        rules = rules
            .rule(bid(4, major), 260, len(major, 8..) & hcp(..=10))
            .rule(bid(3, major), 250, len(major, 7..) & hcp(3..=6));
    }
    let rules = shared(rules)
        // ponytail: diamonds first on 5-5 or 5♦6♣; split by length if the
        // minor game forces ever measure.
        .rule(
            bid(2, Suit::Clubs),
            205,
            points(12..) & len(Suit::Diamonds, 5..) & and(MAJORS, ..5),
        )
        .alert(SWAPPED_MINOR)
        .rule(
            bid(2, Suit::Diamonds),
            200,
            points(12..) & len(Suit::Clubs, 5..) & and(MAJORS, ..5),
        )
        .alert(SWAPPED_MINOR)
        .rule(
            bid(3, Strain::Notrump),
            190,
            hcp(12..=15) & and(MAJORS, 3..=3) & and(MINORS, 3..=4),
        )
        .rule(
            bid(3, Suit::Diamonds),
            185,
            hcp(12..=15) & and(MAJORS, 2..=3) & and(MINORS, 3..=4),
        )
        .alert(BALANCED_FORCE);
    let rules = match route {
        ClubInvite::Direct => rules
            .rule(bid(2, Suit::Spades), 180, diamonds())
            .alert(DIAMOND_INVITE)
            .rule(bid(3, Suit::Clubs), 180, points(INVITE..=11) & clubs()),
        // The invitation has no row: it is the negative's.
        ClubInvite::Negative => rules
            .rule(bid(2, Suit::Spades), 180, diamonds())
            .alert(DIAMOND_INVITE)
            .rule(bid(3, Suit::Clubs), 180, constructive()),
        ClubInvite::TwoSpades => rules
            .rule(
                bid(2, Suit::Spades),
                180,
                diamonds() | (points(INVITE..=11) & clubs() & club_invitation()),
            )
            .alert(MINOR_INVITE)
            .rule(bid(3, Suit::Clubs), 180, constructive()),
        // Both invitations in one minor are the negative's; five-four takes
        // `2♠!` ahead of the constructive `3♣` and of the notrump ladder.
        ClubInvite::BothMinors => rules
            .rule(
                bid(2, Suit::Spades),
                180,
                points(INVITE..=11)
                    & and(MINORS, 4..)
                    & (len(Suit::Diamonds, 5..) | len(Suit::Clubs, 5..))
                    & no_major(),
            )
            .alert(MINORS_INVITE)
            .rule(bid(3, Suit::Clubs), 178, constructive()),
        // Six clubs worth the invitation, or five on a hand with a short
        // suit, ahead of the constructive `3♣`; a 2=2=4=5 stays in the
        // notrump ladder.  The diamond-led invitations are the negative's.
        ClubInvite::ClubLed => rules
            .rule(
                bid(2, Suit::Spades),
                180,
                points(INVITE..=11)
                    & no_major()
                    & ((len(Suit::Clubs, 6..) & club_invitation())
                        | (len(Suit::Clubs, 5..=5) & short_suit())),
            )
            .alert(CLUB_LED_INVITE)
            .rule(bid(3, Suit::Clubs), 178, constructive()),
    };
    rules
        .rule(
            bid(1, Suit::Diamonds),
            50,
            points(..=6)
                | (points(..=11) & no_major())
                | (hcp(16..) & and(MAJORS, 2..=3) & and(MINORS, 3..=4)),
        )
        .alert(NEGATIVE)
}

/// Responder's first call by a passed hand
///
/// The game forces become invitations and the preempts strong invitations;
/// the negative `1♦!` takes every hand with no major and nothing better.
fn passed_responses() -> Rules {
    let no_major = || and(MAJORS, ..4);
    let mut rules = Rules::new();
    for suit in [Suit::Diamonds, Suit::Hearts, Suit::Spades] {
        rules = rules.rule(bid(3, suit), 250, points(10..=11) & len(suit, 6..));
    }
    shared(rules)
        .rule(
            bid(2, Suit::Spades),
            205,
            points(9..=11)
                & and(MINORS, 4..)
                & (len(Suit::Diamonds, 5..) | len(Suit::Clubs, 5..))
                & no_major(),
        )
        .alert(MINORS_INVITE)
        .rule(
            bid(2, Suit::Clubs),
            200,
            points(9..=11) & len(Suit::Diamonds, 5..) & no_major(),
        )
        .alert(SWAPPED_MINOR)
        .rule(
            bid(2, Suit::Diamonds),
            195,
            points(9..=11) & len(Suit::Clubs, 5..) & no_major(),
        )
        .alert(SWAPPED_MINOR)
        .rule(
            bid(3, Suit::Clubs),
            180,
            points(INVITE..=11) & len(Suit::Clubs, 6..) & no_major(),
        )
        .rule(bid(1, Suit::Diamonds), 50, points(..=6) | no_major())
        .alert(NEGATIVE)
}

/// Opener's rebid after `1♣ - 1♦!`
///
/// The strong hands name themselves; everything else bids a four-card major
/// up the line, clubs, or — the weak notrump with no major — its three-card
/// major.  The two-suited game forces (`3♥!`, `3♠!`, `3NT!`) are not
/// authored: those hands rebid `2♦!` or `2M`.
// ponytail: `1M` stretches to 20 for the 4M-5♣ and 4=4=1=4 hands the book
// leaves between 19 and the 21+ `2♦!`.
fn after_negative() -> Rules {
    let mut rules = Rules::new();
    for minor in MINORS {
        rules = rules.rule(bid(3, minor), 300, points(21..=23) & len(minor, 6..));
    }
    rules
        .rule(
            bid(2, Suit::Spades),
            295,
            points(20..=23) & len(Suit::Spades, 5..),
        )
        .rule(
            bid(2, Suit::Hearts),
            290,
            points(20..=23) & len(Suit::Hearts, 5..),
        )
        .rule(bid(2, Suit::Diamonds), 280, points(21..))
        .alert(STRONG_REBID)
        .rule(
            bid(2, Strain::Notrump),
            270,
            points(18..=20) & len(Suit::Clubs, 6..),
        )
        .alert(CLUB_REBID)
        .rule(
            bid(1, Strain::Notrump),
            260,
            hcp(18..=20) & and(MAJORS, 2..=5) & and(MINORS, 2..=6),
        )
        .rule(
            bid(2, Suit::Clubs),
            200,
            points(..=17) & len(Suit::Clubs, 5..) & and(MAJORS, ..4),
        )
        .rule(
            bid(1, Suit::Spades),
            155,
            points(..=20) & len(Suit::Spades, 5..) & len(Suit::Hearts, ..=5),
        )
        .rule(
            bid(1, Suit::Hearts),
            150,
            points(..=20) & len(Suit::Hearts, 4..),
        )
        .rule(
            bid(1, Suit::Spades),
            145,
            points(..=20) & len(Suit::Spades, 4..),
        )
        .rule(
            bid(1, Suit::Hearts),
            100,
            hcp(..=14) & len(Suit::Hearts, 3..=3) & len(Suit::Spades, ..4),
        )
        .rule(
            bid(1, Suit::Spades),
            95,
            hcp(..=14) & len(Suit::Spades, 3..=3) & len(Suit::Hearts, ..3),
        )
}

/// Responder's second call after `1♣ - 1♦ - 1M`
///
/// Under [`ClubInvite::Negative`] the jump to `3♣` is the club invitation:
/// no other 9–11 with six clubs bids the negative.  Under
/// [`ClubInvite::BothMinors`] the jump to `3♦` invites the same way.  Under
/// [`ClubInvite::ClubLed`] the jump to `3♦` is six diamonds and the jump to
/// `3♣!` five diamonds and exactly four clubs, ahead of it.
fn after_negative_major(major: Suit, route: ClubInvite) -> Rules {
    let mut rules = Rules::new().rule(bid(2, Strain::Notrump), 200, hcp(16..) & balanced());
    if route == ClubInvite::ClubLed {
        rules = rules
            .rule(
                bid(3, Suit::Clubs),
                165,
                points(INVITE..=11) & len(Suit::Diamonds, 5..) & len(Suit::Clubs, 4..=4),
            )
            .alert(DIAMOND_LED_INVITE);
    }
    for minor in jump_invitations(route) {
        rules = rules.rule(bid(3, *minor), 160, points(INVITE..=11) & len(*minor, 6..));
    }
    rules = rules
        .rule(bid(3, major), 150, points(4..=6) & len(major, 5..))
        .rule(
            bid(2, major),
            140,
            points(4..=6) & (len(major, 4..) | (len(major, 3..=3) & !balanced())),
        );
    for (minor, weight) in [(Suit::Diamonds, 135), (Suit::Clubs, 130)] {
        rules = rules.rule(bid(2, minor), weight, points(7..=11) & len(minor, 5..));
    }
    rules
        .rule(bid(1, Strain::Notrump), 100, hcp(5..=11))
        .rule(Call::Pass, 0, hcp(0..))
}

/// The minors whose invitation is a jump over `1♣ - 1♦ - 1M`
const fn jump_invitations(route: ClubInvite) -> &'static [Suit] {
    match route {
        ClubInvite::Direct | ClubInvite::TwoSpades => &[],
        ClubInvite::Negative => &[Suit::Clubs],
        ClubInvite::BothMinors => &[Suit::Clubs, Suit::Diamonds],
        ClubInvite::ClubLed => &[Suit::Diamonds],
    }
}

/// Opener's third call after `1♣ - 1♦ - 1M - 1NT`
fn after_negative_major_notrump(major: Suit) -> Rules {
    Rules::new()
        .rule(bid(2, Strain::Notrump), 150, points(17..) & len(major, 6..))
        .alert(SIX_MAJOR)
        .rule(bid(2, major), 140, points(17..) & len(major, 5..=5))
        .rule(
            bid(2, Suit::Diamonds),
            130,
            points(17..) & len(major, 4..=4) & len(Suit::Clubs, 4..),
        )
        .alert(MAJOR_AND_CLUBS)
        .rule(
            bid(2, Suit::Clubs),
            100,
            points(..=16) & len(Suit::Clubs, 5..),
        )
        .rule(Call::Pass, 0, hcp(0..))
}

/// Responder's second call after `1♣ - 1♦ - 2♣`
///
/// There is no jump here, since opener may hold long clubs: under
/// [`ClubInvite::BothMinors`] and [`ClubInvite::ClubLed`] the diamond
/// invitation is in a `2♦` widened to 7–11, and the club invitation raises.
fn after_negative_clubs(route: ClubInvite) -> Rules {
    let top = if matches!(route, ClubInvite::BothMinors | ClubInvite::ClubLed) {
        11
    } else {
        9
    };
    let mut rules = Rules::new()
        .rule(bid(3, Suit::Diamonds), 200, hcp(16..) & balanced())
        .alert(BALANCED_SLAM_TRY)
        .rule(
            bid(3, Suit::Clubs),
            150,
            points(10..=11) & len(Suit::Clubs, 4..),
        )
        .rule(
            bid(2, Strain::Notrump),
            140,
            points(7..=9) & len(Suit::Clubs, 4..),
        )
        .alert(MIXED_RAISE)
        .rule(
            bid(2, Suit::Diamonds),
            130,
            points(DIAMOND_REBID..=top) & len(Suit::Diamonds, 5..),
        );
    for (major, weight) in [(Suit::Spades, 125), (Suit::Hearts, 120)] {
        rules = rules.rule(bid(2, major), weight, points(..=6) & len(major, 5..));
    }
    rules.rule(Call::Pass, 0, hcp(0..))
}

/// Everything below `1♣ - 1♦ - 2♣ - 2♦` (five diamonds from
/// [`DIAMOND_REBID`] up, not forcing)
///
/// The page gives no table.  Opener bids `3NT` on 23 HCP counting responder's
/// floor, invites with `2NT` on the two points below, rebids six clubs short
/// of diamonds, else passes; responder accepts the invitation on two points
/// over the floor, else signs off in six diamonds or passes.
fn diamond_rebid_entries() -> Vec<Entry> {
    const NODE: &str = "P* 1♣ - 1♦ - 2♣ - 2♦ -";
    let node = |tail: &str, rules: Rules| rows_of(Pattern::node(&format!("{NODE} {tail}")), rules);
    let game = bid(3, Strain::Notrump);
    let invite = bid(2, Strain::Notrump);
    let mut entries = rows_of(
        Pattern::node(NODE),
        Rules::new()
            .rule(game, 110, hcp(23 - DIAMOND_REBID..))
            .rule(invite, 100, hcp(21 - DIAMOND_REBID..))
            .rule(
                bid(3, Suit::Clubs),
                90,
                len(Suit::Clubs, 6..) & len(Suit::Diamonds, ..=1),
            )
            .rule(Call::Pass, 0, hcp(0..)),
    );
    entries.extend(node(
        "2NT -",
        Rules::new()
            .rule(game, 100, points(DIAMOND_REBID + 2..))
            .rule(bid(3, Suit::Diamonds), 90, len(Suit::Diamonds, 6..))
            .rule(Call::Pass, 0, hcp(0..)),
    ));
    for placed in ["3♣ -", "3NT -", "2NT - 3♦ -", "2NT - 3NT -"] {
        entries.extend(node(placed, play_it()));
    }
    entries
}

/// Responder's second call after `1♣ - 1♦ - 2♦!`: the weak sign-offs
///
/// A hand worth game opposite 21 (4+ HCP) bids "as if partner opened a
/// natural 2NT": the house 2NT structure shares this node
/// ([`two_notrump_rows`] in [`package`]).  These rows outrank its transfers,
/// which take any strength, and cover every hand its pass would: a bust
/// never passes the artificial rebid.
fn after_strong_rebid() -> Rules {
    Rules::new()
        .rule(
            bid(2, Suit::Hearts),
            310,
            hcp(..=3) & len(Suit::Hearts, 4..),
        )
        .rule(
            bid(2, Suit::Spades),
            305,
            hcp(..=3) & len(Suit::Spades, 4..) & len(Suit::Hearts, ..4),
        )
        .rule(bid(2, Strain::Notrump), 300, hcp(..=3) & and(MAJORS, ..4))
}

/// Responder's second call after `1♣ - 1♦ - 2M` (20–23, five cards)
///
/// The page gives no table.  Game with a fit or with values, to play: left
/// to the floor, opener read the raise as unlimited and bid six over it.  A
/// hand too good for these rows has none and bids on with the floor.
fn after_strong_major(major: Suit) -> Rules {
    Rules::new()
        .rule(bid(4, major), 150, points(4..=9) & len(major, 3..))
        .rule(bid(3, Strain::Notrump), 140, hcp(4..=9) & len(major, ..3))
        .rule(Call::Pass, 0, hcp(..=3))
}

/// Responder's second call after `1♣ - 1♦ - 1NT` (18–20): "just a strong
/// notrump opening with a few more points"
///
/// Only a hand of at most 6 can hold a major here, so Stayman and the
/// transfers are the weak hand's, on bands three points below the house
/// `1NT`'s: 3NT breaks even near 24 HCP (docs/notrump-game-threshold.md), so
/// 6 bids game, 5 invites and less signs off.  The 7–11 hand has no major and
/// bids `3NT`; the balanced 16+ bids the slam.
// ponytail: a 5-count with no major passes (the page's invitation goes
// through `2♠!`), and `2♠!`, `2NT!`, Puppet, the 5-5 `3♦!`, the splinters and
// Texas are not authored; add them if this lane measures.
fn after_strong_notrump() -> Rules {
    let four = |major| len(major, 4..=4);
    Rules::new()
        .rule(bid(6, Strain::Notrump), 300, hcp(16..))
        .rule(bid(2, Suit::Diamonds), 240, len(Suit::Hearts, 5..))
        .alert(JACOBY)
        .rule(bid(2, Suit::Hearts), 235, len(Suit::Spades, 5..))
        .alert(JACOBY)
        .rule(bid(3, Strain::Notrump), 220, hcp(6..) & and(MAJORS, ..4))
        .rule(
            bid(2, Suit::Clubs),
            200,
            hcp(5..) & (four(Suit::Hearts) | four(Suit::Spades)) & and(MAJORS, ..5),
        )
        .alert(STAYMAN)
        .rule(Call::Pass, 0, hcp(0..))
}

/// Opener's answer to Stayman over the 18–20 `1NT`
fn strong_notrump_stayman_answers() -> Rules {
    Rules::new()
        .rule(bid(2, Suit::Hearts), 100, len(Suit::Hearts, 4..))
        .rule(bid(2, Suit::Spades), 90, len(Suit::Spades, 4..))
        .rule(bid(2, Suit::Diamonds), 50, and(MAJORS, ..4))
        .alert(STAYMAN_DENIAL)
}

/// Responder over the Stayman answer: raise a fit, else `2NT`; both invite
fn strong_notrump_stayman_rebid(answer: Suit) -> Rules {
    let rules = Rules::new().rule(bid(2, Strain::Notrump), 0, hcp(0..));
    if answer == Suit::Diamonds {
        rules
    } else {
        rules.rule(bid(3, answer), 100, len(answer, 4..))
    }
}

/// Opener over an invitation: game on 19–20, in the major when a fit is known
///
/// `raised` is the major responder raised.  `other` is a major responder has
/// shown and the length that makes it a fit: four spades behind the `2♥`
/// answer, three cards in a transferred suit; a minimum signs off in it.
fn strong_notrump_accept(raised: Option<Suit>, other: Option<(Suit, usize)>) -> Rules {
    let mut rules = Rules::new().rule(Call::Pass, 0, hcp(0..));
    if let Some(major) = raised {
        return rules.rule(bid(4, major), 100, hcp(19..));
    }
    if let Some((major, length)) = other {
        rules = rules
            .rule(bid(4, major), 120, hcp(19..) & len(major, length..))
            .rule(bid(3, major), 110, len(major, length..));
    }
    rules.rule(bid(3, Strain::Notrump), 100, hcp(19..))
}

/// Responder after the transfer is completed: a six-card suit bids game on
/// 5+, five cards offer `3NT` on 6 and invite with `2NT` on 5
fn strong_notrump_transfer_rebid(major: Suit) -> Rules {
    Rules::new()
        .rule(bid(4, major), 120, len(major, 6..) & hcp(5..))
        .rule(bid(3, Strain::Notrump), 110, len(major, ..=5) & hcp(6..))
        .rule(bid(2, Strain::Notrump), 100, len(major, ..=5) & hcp(5..=5))
        .rule(Call::Pass, 0, hcp(0..))
}

/// Every table under `1♣ - 1♦ - 1NT`
fn strong_notrump_entries() -> Vec<Entry> {
    const NODE: &str = "P* 1♣ - 1♦ - 1NT -";
    let node = |tail: &str, rules: Rules| rows_of(Pattern::node(&format!("{NODE} {tail}")), rules);
    let mut entries = rows_of(Pattern::node(NODE), after_strong_notrump());
    entries.extend(node("2♣ -", strong_notrump_stayman_answers()));
    for answer in [Suit::Diamonds, Suit::Hearts, Suit::Spades] {
        entries.extend(node(
            &format!("2♣ - 2{answer} -"),
            strong_notrump_stayman_rebid(answer),
        ));
        // Responder's `2NT` over `2♥` shows the spades Stayman promised.
        let other = (answer == Suit::Hearts).then_some((Suit::Spades, 4));
        entries.extend(node(
            &format!("2♣ - 2{answer} - 2NT -"),
            strong_notrump_accept(None, other),
        ));
        if answer != Suit::Diamonds {
            entries.extend(node(
                &format!("2♣ - 2{answer} - 3{answer} -"),
                strong_notrump_accept(Some(answer), None),
            ));
        }
    }
    for (transfer, major) in [(Suit::Diamonds, Suit::Hearts), (Suit::Hearts, Suit::Spades)] {
        let completed = format!("2{transfer} - 2{major} -");
        entries.extend(node(
            &format!("2{transfer} -"),
            Rules::new()
                .rule(bid(2, major), 0, hcp(0..))
                .alert(JACOBY_COMPLETION),
        ));
        entries.extend(node(&completed, strong_notrump_transfer_rebid(major)));
        entries.extend(node(
            &format!("{completed} 2NT -"),
            strong_notrump_accept(None, Some((major, 3))),
        ));
        // The choice of games: opener corrects with three.
        entries.extend(node(
            &format!("{completed} 3NT -"),
            Rules::new()
                .rule(bid(4, major), 100, len(major, 3..))
                .rule(Call::Pass, 0, hcp(0..)),
        ));
    }
    entries
}

/// Opener's rebid after a positive `1♣ - 1M`
///
/// Odwrotka `2♦!` takes every game force with three-card support, so the
/// splinters and the solid-club `3NT` are not authored.  The weak notrump
/// rebids `1NT` over `1♠` even with four hearts: checkback finds them.
fn after_positive(major: Suit) -> Rules {
    let mut rules = Rules::new()
        .rule(bid(2, Suit::Diamonds), 250, points(17..) & len(major, 3..))
        .alert(ODWROTKA)
        // The jump in the other major (a jump shift over 1♠, since 2♥ is
        // natural there): both minors.
        .rule(
            if major == Suit::Hearts {
                bid(2, Suit::Spades)
            } else {
                bid(3, Suit::Hearts)
            },
            240,
            points(17..) & and(MINORS, 5..) & len(major, ..3),
        )
        .alert(BOTH_MINORS);
    rules = if major == Suit::Hearts {
        // 1♠ is natural and forcing, at any strength.
        rules
            .rule(
                bid(1, Suit::Spades),
                235,
                len(Suit::Spades, 4..) & len(Suit::Hearts, ..4),
            )
            .rule(
                bid(2, Strain::Notrump),
                220,
                points(17..)
                    & len(Suit::Spades, 2..=3)
                    & len(Suit::Hearts, 1..=2)
                    & and(MINORS, 3..=5),
            )
    } else {
        rules
            .rule(
                bid(2, Suit::Hearts),
                235,
                points(17..) & len(Suit::Hearts, 5..) & len(Suit::Spades, ..3),
            )
            .rule(
                bid(2, Strain::Notrump),
                220,
                points(17..)
                    & len(Suit::Spades, ..=2)
                    & len(Suit::Hearts, 2..=4)
                    & and(MINORS, 2..=5),
            )
    };
    for minor in MINORS {
        rules = rules.rule(
            bid(3, minor),
            230,
            points(17..) & len(minor, 6..) & len(major, ..3),
        );
    }
    rules
        .rule(bid(3, major), 190, points(15..=16) & len(major, 4..))
        .rule(bid(2, major), 180, points(..=14) & len(major, 4..))
        // Unbalanced clubs with no fit.  Over 1♥ four spades bid 1♠ above;
        // over 1♠ a four-card heart suit is no reason to hide the clubs.
        .rule(
            bid(2, Suit::Clubs),
            150,
            points(..=17) & len(Suit::Clubs, 5..) & len(major, ..4) & !balanced(),
        )
        .rule(
            bid(1, Strain::Notrump),
            140,
            hcp(12..=14) & len(major, 2..=3),
        )
}

/// Responder's step over Odwrotka: the major's length and a strength band
/// (reverse 445566 — the stronger step first, so the weak hand never bids
/// notrump)
pub(super) fn odwrotka_steps(major: Suit) -> Rules {
    Rules::new()
        .rule(bid(2, Suit::Hearts), 100, points(10..) & len(major, 4..=4))
        .alert(STEP)
        .rule(bid(2, Suit::Spades), 100, points(..=9) & len(major, 4..=4))
        .alert(STEP)
        .rule(
            bid(2, Strain::Notrump),
            100,
            points(10..) & len(major, 5..=5),
        )
        .alert(STEP)
        .rule(bid(3, Suit::Clubs), 100, points(..=9) & len(major, 5..=5))
        .alert(STEP)
        .rule(bid(3, Suit::Diamonds), 100, points(10..) & len(major, 6..))
        .alert(STEP)
        .rule(bid(3, major), 100, points(..=9) & len(major, 6..))
        .alert(STEP)
}

/// Opener's placement over an Odwrotka step
// ponytail: game only.  The slam tries (and the book's recommended strong-2♥
// relay structure) are owed; add them when the steps measure.
fn after_odwrotka_step(major: Suit, four_cards: bool) -> Rules {
    // Capped at 19: a stronger opener has no row here and bids on with the
    // floor.
    let game = bid(4, major);
    if four_cards {
        Rules::new()
            .rule(game, 100, points(..=19) & len(major, 4..))
            .rule(bid(3, Strain::Notrump), 50, points(..=19) & len(major, ..4))
    } else {
        Rules::new().rule(game, 100, points(..=19))
    }
}

/// Opener's rebid after `1♣ - 1NT` (8–10 balanced, no major)
///
/// The artificial `2♦!` relay waits for its answers; the natural rows carry
/// its hands.
pub(super) fn after_notrump() -> Rules {
    let mut rules = Rules::new();
    for (major, weight) in [(Suit::Spades, 205), (Suit::Hearts, 200)] {
        rules = rules.rule(bid(2, major), weight, points(17..) & len(major, 5..));
    }
    for (minor, weight) in [(Suit::Diamonds, 195), (Suit::Clubs, 190)] {
        rules = rules.rule(bid(3, minor), weight, points(18..) & len(minor, 6..));
    }
    rules
        .rule(bid(3, Strain::Notrump), 150, hcp(16..))
        .rule(bid(2, Strain::Notrump), 140, hcp(14..=15))
        .rule(
            bid(2, Suit::Clubs),
            130,
            points(..=14) & len(Suit::Clubs, 6..),
        )
        .rule(Call::Pass, 0, hcp(0..))
}

/// Opener's rebid after `1♣ - 2NT` (10–11 balanced, no major)
pub(super) fn after_jump_notrump() -> Rules {
    let mut rules = Rules::new();
    for (major, weight) in [(Suit::Spades, 205), (Suit::Hearts, 200)] {
        rules = rules.rule(bid(3, major), weight, points(17..) & len(major, 5..));
    }
    rules
        .rule(bid(3, Strain::Notrump), 150, hcp(14..))
        .rule(
            bid(3, Suit::Clubs),
            130,
            points(..=13) & len(Suit::Clubs, 6..),
        )
        .rule(Call::Pass, 0, hcp(0..))
}

/// Opener's rebid after a swapped minor game force
///
/// `shown` is responder's suit: diamonds over `2♣!`, clubs over `2♦!`.  A
/// minimum and an 18+ hand share the cheap natural rebids, the 15–17 hands
/// jump (`3NT` without a fit); `2M` is 17+ with five.  Opener's splinters
/// over `2♦!` are not authored.
fn after_swapped_minor(shown: Suit) -> Rules {
    let extremes = || points(..=14) | points(18..);
    let mut rules = Rules::new();
    for (major, weight) in [(Suit::Spades, 225), (Suit::Hearts, 220)] {
        rules = rules.rule(bid(2, major), weight, points(17..) & len(major, 5..));
    }
    if shown == Suit::Diamonds {
        for (major, weight) in [(Suit::Spades, 215), (Suit::Hearts, 210)] {
            rules = rules
                .rule(
                    bid(3, major),
                    weight,
                    points(15..=17) & len(major, 4..) & len(Suit::Clubs, 5..),
                )
                .alert(MAJOR_AND_CLUBS);
        }
        rules
            .rule(
                bid(3, Suit::Diamonds),
                200,
                points(15..=17) & len(Suit::Diamonds, 3..),
            )
            .rule(
                bid(3, Strain::Notrump),
                190,
                points(15..=17) & len(Suit::Diamonds, ..3),
            )
            .rule(
                bid(3, Suit::Clubs),
                180,
                extremes() & len(Suit::Clubs, 6..) & len(Suit::Diamonds, ..3),
            )
            .rule(
                bid(2, Suit::Diamonds),
                170,
                extremes() & len(Suit::Diamonds, 3..),
            )
            .rule(
                bid(2, Strain::Notrump),
                160,
                extremes() & len(Suit::Diamonds, ..3),
            )
    } else {
        rules
            .rule(bid(3, Strain::Notrump), 190, points(15..=17))
            .rule(bid(3, Suit::Clubs), 180, extremes() & len(Suit::Clubs, 4..))
            .rule(
                bid(2, Strain::Notrump),
                160,
                extremes() & len(Suit::Clubs, ..4),
            )
    }
}

/// Responder's game placement over opener's rebid of a swapped minor force
// ponytail: flat game, as the wide-1♣ package first shipped it.  Minor-suit
// games and the slam tries are owed.
fn place_game(opener_rebid: Bid) -> Rules {
    if opener_rebid == bid(3, Strain::Notrump) {
        return Rules::new().rule(Call::Pass, 0, hcp(0..));
    }
    // Capped at 15: a stronger hand has no row here and bids on with the
    // floor, and opener reads the game as a limited hand.
    let limited = || points(..=15);
    let rules = Rules::new();
    let rules = match (opener_rebid.level.get(), opener_rebid.strain) {
        // A five-card major at the two level: raise on three.
        (2, Strain::Hearts) => rules.rule(
            bid(4, Suit::Hearts),
            100,
            limited() & len(Suit::Hearts, 3..),
        ),
        (2, Strain::Spades) => rules.rule(
            bid(4, Suit::Spades),
            100,
            limited() & len(Suit::Spades, 3..),
        ),
        // A four-card major at the three level: raise on four.
        (3, Strain::Hearts) => rules.rule(
            bid(4, Suit::Hearts),
            100,
            limited() & len(Suit::Hearts, 4..),
        ),
        (3, Strain::Spades) => rules.rule(
            bid(4, Suit::Spades),
            100,
            limited() & len(Suit::Spades, 4..),
        ),
        _ => rules,
    };
    rules.rule(bid(3, Strain::Notrump), 50, limited())
}

/// Opener's rebid after Reverse Flannery `1♣ - 2♥!` (6–9, five spades, 4–5
/// hearts)
// ponytail: game is bid directly; the book's `2NT!` lebensohl and its `3♣!`
// and `3♦!` game-forcing asks are owed with their answers.
fn after_flannery() -> Rules {
    Rules::new()
        .rule(
            bid(4, Suit::Spades),
            220,
            points(17..) & len(Suit::Spades, 3..),
        )
        .rule(
            bid(4, Suit::Hearts),
            215,
            points(17..) & len(Suit::Hearts, 4..) & len(Suit::Spades, ..3),
        )
        .rule(
            bid(3, Strain::Notrump),
            210,
            hcp(18..) & len(Suit::Spades, ..3) & len(Suit::Hearts, ..4),
        )
        .rule(
            bid(3, Suit::Spades),
            150,
            points(15..=16) & len(Suit::Spades, 3..),
        )
        .rule(
            bid(3, Suit::Hearts),
            145,
            points(15..=16) & len(Suit::Hearts, 4..) & len(Suit::Spades, ..3),
        )
        .rule(
            Call::Pass,
            110,
            len(Suit::Hearts, 4..) | (len(Suit::Hearts, 3..=3) & len(Suit::Spades, ..2)),
        )
        .rule(bid(2, Suit::Spades), 100, hcp(0..))
}

/// Opener's rebid after `1♣ - 3♦!` (balanced, 12–15, no major)
///
/// The page gives no table: notrump by weight of points.
fn after_balanced_force() -> Rules {
    Rules::new()
        .rule(bid(6, Strain::Notrump), 120, hcp(20..))
        .rule(bid(4, Strain::Notrump), 110, hcp(18..=19))
        .rule(bid(3, Strain::Notrump), 50, hcp(0..))
}

/// A two-row table: `accept` under `when`, else the sign-off
///
/// The shape of every closing table below.  Each answers an artificial call
/// whose page gives no continuation, or whose continuation is owed, so that
/// the call is never passed: natural, to play, and no further.
pub(super) fn close(
    accept: Bid,
    when: impl crate::bidding::constraint::Constraint + 'static,
    sign_off: Bid,
) -> Rules {
    Rules::new()
        .rule(accept, 100, when)
        .rule(sign_off, 50, hcp(0..))
}

/// The contract is placed: pin the floor off the node
fn play_it() -> Rules {
    Rules::new().rule(Call::Pass, 0, hcp(0..))
}

/// Opener over an unpassed hand's `3♣` and `2♠!`, and every call below
///
/// `3♣` is natural under every [`ClubInvite`], from 9 or from 7.  `2♠!` is
/// six diamonds, answered as `3♣` is, or under [`ClubInvite::TwoSpades`]
/// either minor ([`either_minor_entries`]).  Their double of `2♠!` leaves the
/// system on.
fn minor_invite_entries(route: ClubInvite) -> Vec<Entry> {
    let node = |tail: &str, rules: Rules| {
        rows_of(Pattern::node(&format!("P* 1♣ - {tail}")).with_fan(1), rules)
    };
    let floor = match route {
        ClubInvite::Direct => INVITE,
        ClubInvite::Negative
        | ClubInvite::TwoSpades
        | ClubInvite::BothMinors
        | ClubInvite::ClubLed => CONSTRUCTIVE,
    };
    let mut entries = node("3♣ -", over_minor_invite(floor, Suit::Clubs, Call::Pass));
    entries.extend(node("3♣ - 3NT -", play_it()));
    entries.extend(node("3♣ - 6♣ -", play_it()));
    entries.extend(major_probe_entries(|tail, rules| {
        node(&format!("3♣ - {tail}"), rules)
    }));
    entries.push(rebase(
        Pattern::first("P* 1♣ - 2♠", "X").with_fan(1),
        ReplaceNext(Call::Pass),
    ));
    if route == ClubInvite::TwoSpades {
        entries.extend(either_minor_entries());
    } else if route == ClubInvite::BothMinors {
        entries.extend(both_minors_entries());
    } else if route == ClubInvite::ClubLed {
        entries.extend(club_led_entries());
    } else {
        let sign_off = bid(3, Suit::Diamonds);
        entries.extend(node(
            "2♠ -",
            over_minor_invite(INVITE, Suit::Diamonds, sign_off.into()),
        ));
        for placed in ["3♦", "3NT", "6♦"] {
            entries.extend(node(&format!("2♠ - {placed} -"), play_it()));
        }
        entries.extend(major_probe_entries(|tail, rules| {
            node(&format!("2♠ - {tail}"), rules)
        }));
    }
    entries
}

/// Everything below `1♣ - 2♠!` when it shows both minors, five-four or
/// better ([`ClubInvite::BothMinors`])
///
/// Opener bids `3NT` on 24 HCP counting the invitation's floor, a forcing
/// `3M` on five cards and the same values, `6NT` on 22+, and otherwise the
/// longer minor, clubs on equal length; responder corrects `3♣` to `3♦` on
/// six diamonds.
fn both_minors_entries() -> Vec<Entry> {
    const INVITED: &str = "P* 1♣ - 2♠ -";
    let node = |tail: &str, rules: Rules| {
        rows_of(
            Pattern::node(&format!("{INVITED} {tail}")).with_fan(1),
            rules,
        )
    };
    let game = bid(3, Strain::Notrump);
    let mut opener = Rules::new().rule(bid(6, Strain::Notrump), 120, hcp(SLAM..));
    for (major, weight) in [(Suit::Spades, 112), (Suit::Hearts, 110)] {
        opener = opener.rule(
            bid(3, major),
            weight,
            hcp(ACCEPT - INVITE..) & len(major, 5..),
        );
    }
    opener = opener.rule(game, 100, hcp(ACCEPT - INVITE..));
    // Diamonds longer than clubs, one rule a length: no two share a weight.
    for (longer, weight) in (1..=6).zip(50..) {
        opener = opener.rule(
            bid(3, Suit::Diamonds),
            weight,
            len(Suit::Diamonds, longer..) & len(Suit::Clubs, ..longer),
        );
    }
    let mut entries = rows_of(
        Pattern::node(INVITED).with_fan(1),
        opener.rule(bid(3, Suit::Clubs), 0, hcp(0..)),
    );
    entries.extend(node(
        "3♣ -",
        Rules::new()
            .rule(bid(3, Suit::Diamonds), 100, len(Suit::Diamonds, 6..))
            .rule(Call::Pass, 0, hcp(0..)),
    ));
    for placed in ["3♣ - 3♦ -", "3♦ -", "3NT -", "6NT -"] {
        entries.extend(node(placed, play_it()));
    }
    entries.extend(major_probe_entries(node));
    entries
}

/// Everything below `1♣ - 2♠!` when it shows five or more clubs on an
/// unbalanced hand ([`ClubInvite::ClubLed`])
///
/// Slam, the forcing `3M` and `3NT` are [`over_minor_invite`]'s, as over the
/// page's `3♣`.  Declining, opener bids `3♣` on three clubs and a natural
/// `2NT` on fewer: a weak notrump with a doubleton club holds three or four
/// diamonds and no short major.  Over `2NT` responder bids `3♣` on six clubs
/// and `3♦` on five diamonds, else passes.
// ponytail: no game-interest ask (`3♦!` is free, since a natural `3♦` would
// force the one-suiter to `4♣`); author it if this lane measures.
fn club_led_entries() -> Vec<Entry> {
    const INVITED: &str = "P* 1♣ - 2♠ -";
    let node = |tail: &str, rules: Rules| {
        rows_of(
            Pattern::node(&format!("{INVITED} {tail}")).with_fan(1),
            rules,
        )
    };
    let decline = bid(2, Strain::Notrump);
    let mut entries = rows_of(
        Pattern::node(INVITED).with_fan(1),
        over_minor_invite(INVITE, Suit::Clubs, decline.into()).rule(
            bid(3, Suit::Clubs),
            10,
            len(Suit::Clubs, 3..),
        ),
    );
    entries.extend(node(
        "2NT -",
        Rules::new()
            .rule(bid(3, Suit::Clubs), 100, len(Suit::Clubs, 6..))
            .rule(bid(3, Suit::Diamonds), 90, len(Suit::Diamonds, 5..))
            .rule(Call::Pass, 0, hcp(0..)),
    ));
    for placed in ["2NT - 3♣ -", "2NT - 3♦ -", "3♣ -", "3NT -", "6♣ -"] {
        entries.extend(node(placed, play_it()));
    }
    entries.extend(major_probe_entries(node));
    entries
}

/// Everything below `1♣ - 1♦ - 1M - 3♣!` when it shows five or more diamonds
/// and four clubs ([`ClubInvite::ClubLed`])
///
/// Opener knows which minor is longer: `6NT` on 22+, a forcing `3M` on five
/// cards and `3NT` on 24 HCP counting the invitation's floor, else pass with
/// clubs two or more longer than diamonds, else `3♦`.
fn diamond_led_entries(invited: &str) -> Vec<Entry> {
    let node =
        |tail: &str, rules: Rules| rows_of(Pattern::node(&format!("{invited} {tail}")), rules);
    let game = bid(3, Strain::Notrump);
    let mut opener = Rules::new().rule(bid(6, Strain::Notrump), 120, hcp(SLAM..));
    for (major, weight) in [(Suit::Spades, 112), (Suit::Hearts, 110)] {
        opener = opener.rule(
            bid(3, major),
            weight,
            hcp(ACCEPT - INVITE..) & len(major, 5..),
        );
    }
    opener = opener.rule(game, 100, hcp(ACCEPT - INVITE..));
    // Clubs two or more longer than diamonds, one rule a length: no two
    // share a weight.
    for (diamonds, weight) in (0..=5).zip(50..) {
        opener = opener.rule(
            Call::Pass,
            weight,
            len(Suit::Diamonds, ..=diamonds) & len(Suit::Clubs, diamonds + 2..),
        );
    }
    let mut entries = rows_of(
        Pattern::node(invited),
        opener.rule(bid(3, Suit::Diamonds), 0, hcp(0..)),
    );
    for placed in ["3♦ -", "3NT -", "6NT -"] {
        entries.extend(node(placed, play_it()));
    }
    entries.extend(major_probe_entries(node));
    entries
}

/// Everything below `1♣ - 2♠!` when it shows six cards in either minor
/// ([`ClubInvite::TwoSpades`]); the table is in the module doc
// ponytail: over their `(3M)` a strong opener with no stopper and no
// three-three in the minors passes; add a double if this lane measures.
fn either_minor_entries() -> Vec<Entry> {
    const INVITED: &str = "P* 1♣ - 2♠";
    let node = |tail: &str, rules: Rules| {
        rows_of(
            Pattern::node(&format!("{INVITED} {tail}")).with_fan(1),
            rules,
        )
    };
    let doubled = |tail: &str| {
        rebase(
            Pattern::first(&format!("{INVITED} - {tail}"), "X").with_fan(1),
            ReplaceNext(Call::Pass),
        )
    };
    let accepts = |minor| game_opposite(INVITE, minor);
    let game = bid(3, Strain::Notrump);
    let diamonds = || len(Suit::Diamonds, 6..);

    let mut entries = node(
        "-",
        Rules::new()
            .rule(
                bid(2, Strain::Notrump),
                120,
                hcp(SLAM..) & (len(Suit::Clubs, 2..) | len(Suit::Diamonds, 2..)),
            )
            .alert(MINOR_ASK)
            .rule(
                bid(3, Suit::Spades),
                116,
                hcp(ACCEPT - INVITE..) & len(Suit::Spades, 5..),
            )
            .rule(
                bid(3, Suit::Hearts),
                114,
                hcp(ACCEPT - INVITE..) & len(Suit::Hearts, 5..),
            )
            .rule(game, 110, accepts(Suit::Clubs) & accepts(Suit::Diamonds))
            .rule(
                bid(3, Suit::Diamonds),
                100,
                accepts(Suit::Clubs) & !accepts(Suit::Diamonds),
            )
            .alert(MINOR_PASS_OR_CORRECT)
            .rule(bid(3, Suit::Clubs), 0, hcp(0..))
            .alert(MINOR_PASS_OR_CORRECT),
    );
    // `3♣!`: clubs pass, diamonds correct, and opener may still accept them.
    entries.extend(node(
        "- 3♣ -",
        Rules::new()
            .rule(bid(3, Suit::Diamonds), 100, diamonds())
            .rule(Call::Pass, 0, hcp(0..)),
    ));
    entries.extend(node(
        "- 3♣ - 3♦ -",
        Rules::new()
            .rule(game, 100, accepts(Suit::Diamonds))
            .rule(Call::Pass, 0, hcp(0..)),
    ));
    entries.extend(node("- 3♣ - 3♦ - 3NT -", play_it()));
    // `3♦!`: diamonds pass, clubs bid the game opener accepted.
    entries.extend(node(
        "- 3♦ -",
        Rules::new()
            .rule(Call::Pass, 100, diamonds())
            .rule(game, 0, hcp(0..)),
    ));
    entries.extend(node("- 3♦ - 3NT -", play_it()));
    entries.extend(node("- 3NT -", play_it()));
    entries.extend(major_probe_entries(|tail, rules| {
        node(&format!("- {tail}"), rules)
    }));
    // The ask: the minor, then slam on a doubleton.
    entries.extend(node(
        "- 2NT -",
        Rules::new()
            .rule(bid(3, Suit::Diamonds), 100, diamonds())
            .rule(bid(3, Suit::Clubs), 0, hcp(0..)),
    ));
    for minor in MINORS {
        let shown = Call::Bid(bid(3, minor));
        let slam = Call::Bid(bid(6, minor));
        entries.extend(node(
            &format!("- 2NT - {shown} -"),
            Rules::new()
                .rule(bid(6, minor), 100, len(minor, 2..))
                .rule(game, 0, hcp(0..)),
        ));
        entries.extend(node(&format!("- 2NT - {shown} - {slam} -"), play_it()));
        entries.extend(node(&format!("- 2NT - {shown} - 3NT -"), play_it()));
    }
    for artificial in ["2NT", "3♣", "3♦"] {
        entries.push(doubled(artificial));
    }
    // Their overcall in a major: game on a stopper, the four level on three
    // cards in each minor, else out.
    for major in MAJORS {
        let theirs = format!("({})", Call::Bid(bid(3, major)));
        entries.extend(node(
            &theirs,
            Rules::new()
                .rule(
                    game,
                    110,
                    accepts(Suit::Clubs) & accepts(Suit::Diamonds) & stopper_in(major),
                )
                .rule(
                    bid(4, Suit::Clubs),
                    100,
                    len(Suit::Clubs, 3..) & len(Suit::Diamonds, 3..),
                )
                .alert(MINOR_PASS_OR_CORRECT)
                .rule(Call::Pass, 0, hcp(0..)),
        ));
        entries.extend(node(&format!("{theirs} - -"), play_it()));
        entries.extend(node(&format!("{theirs} 3NT -"), play_it()));
        entries.extend(node(
            &format!("{theirs} 4♣ -"),
            Rules::new()
                .rule(bid(4, Suit::Diamonds), 100, diamonds())
                .rule(Call::Pass, 0, hcp(0..)),
        ));
        entries.extend(node(&format!("{theirs} 4♣ - 4♦ -"), play_it()));
    }
    entries
}

/// Opener over the artificial invitations and the balanced game force
///
/// An unpassed hand's `2♠!` and `3♣` are [`minor_invite_entries`]'s.  A
/// passed hand's `2♣!`, `2♦!` and `2♠!`: `3NT` on 15+, else the suit shown.
/// A passed hand's `3♦` is natural and invitational: `3NT` on 14+, else
/// pass.
// ponytail: no stopper check and no minor-suit game; the pages give none.
fn closing_entries(route: ClubInvite) -> Vec<Entry> {
    let node = |key: &str, rules: Rules| rows_of(Pattern::node(key), rules);
    let game = bid(3, Strain::Notrump);
    let mut entries = minor_invite_entries(route);
    for seat in ["- -", "- - -"] {
        // The passed-hand `2♠!` is both minors, where diamonds are the
        // cheaper preference.
        entries.extend(node(
            &format!("{seat} 1♣ - 2♠ -"),
            close(game, hcp(15..), bid(3, Suit::Diamonds)),
        ));
        entries.extend(node(
            &format!("{seat} 1♣ - 3♦ -"),
            Rules::new()
                .rule(game, 100, hcp(14..))
                .rule(Call::Pass, 0, hcp(0..)),
        ));
        entries.extend(node(
            &format!("{seat} 1♣ - 2♣ -"),
            close(game, hcp(15..), bid(2, Suit::Diamonds)),
        ));
        entries.extend(node(
            &format!("{seat} 1♣ - 2♦ -"),
            close(game, hcp(15..), bid(3, Suit::Clubs)),
        ));
    }
    // Responder over the both-minors game force: notrump.
    entries.extend(node(
        "P* 1♣ - 1♥ - 2♠ -",
        Rules::new().rule(game, 50, hcp(0..)),
    ));
    entries.extend(node(
        "P* 1♣ - 1♠ - 3♥ -",
        Rules::new().rule(game, 50, hcp(0..)),
    ));
    // Opener over the mixed raise, the invitational raise and the balanced
    // slam try after `1♣ - 1♦ - 2♣`.
    entries.extend(node(
        "P* 1♣ - 1♦ - 2♣ - 2NT -",
        close(game, points(16..), bid(3, Suit::Clubs)),
    ));
    entries.extend(node(
        "P* 1♣ - 1♦ - 2♣ - 3♣ -",
        Rules::new()
            .rule(game, 100, hcp(14..))
            .rule(Call::Pass, 0, hcp(0..)),
    ));
    entries.extend(node(
        "P* 1♣ - 1♦ - 2♣ - 3♦ -",
        Rules::new().rule(game, 50, hcp(0..)),
    ));
    for major in MAJORS {
        let m = Call::Bid(bid(1, major));
        // Responder over opener's 17–19 rebids after `1♣ - 1♦ - 1M - 1NT`:
        // game on 7+, else the major.
        entries.extend(node(
            &format!("P* 1♣ - 1♦ - {m} - 1NT - 2♦ -"),
            close(game, hcp(7..), bid(2, major)),
        ));
        entries.extend(node(
            &format!("P* 1♣ - 1♦ - {m} - 1NT - 2NT -"),
            close(bid(4, major), hcp(6..), bid(3, major)),
        ));
    }
    entries
}

/// Responder's second call after `1♣ - 1♥ - 1♠` (forcing)
///
/// The natural rows of the page and both checkbacks.  The `2♣!` puppet
/// carries the minimum with four spades, long hearts or long diamonds, and
/// the balanced invitation; `1NT` is what is left of the minimum.
// ponytail: the puppet's shaped invitations (`3♣`, `3♦`, `3♥`, `3♠` over the
// completion) and its 15–17 `3NT` are not authored; neither are the direct
// slam tries.  A minimum passes the completion only on six diamonds.
fn after_one_spade() -> Rules {
    let minimum = || points(..=10);
    Rules::new()
        .rule(
            bid(3, Suit::Spades),
            160,
            points(13..) & len(Suit::Spades, 4..),
        )
        .rule(
            bid(3, Suit::Hearts),
            155,
            points(13..) & len(Suit::Hearts, 6..),
        )
        .rule(bid(2, Suit::Diamonds), 150, points(13..))
        .alert(CHECKBACK)
        .rule(
            bid(2, Suit::Spades),
            140,
            points(11..=12) & len(Suit::Spades, 4..),
        )
        .rule(
            bid(2, Suit::Hearts),
            135,
            points(11..=12) & len(Suit::Hearts, 5..),
        )
        .rule(
            bid(2, Suit::Clubs),
            130,
            points(11..=12)
                | (minimum() & len(Suit::Spades, 4..))
                | (minimum() & len(Suit::Hearts, 6..))
                | (minimum() & len(Suit::Hearts, 5..=5) & !balanced())
                | (minimum() & len(Suit::Diamonds, 6..)),
        )
        .alert(PUPPET)
        .rule(bid(1, Strain::Notrump), 100, points(..=12))
}

/// Opener's answer to the puppet `1♣ - 1♥ - 1♠ - 2♣!`
///
/// 11–16 completes; a game force says so, with five spades or without.
// ponytail: two game-forcing answers for the page's seven, and no `2♥`
// invitation on three hearts.
fn after_puppet() -> Rules {
    Rules::new()
        .rule(
            bid(2, Suit::Spades),
            160,
            points(17..) & len(Suit::Spades, 5..),
        )
        .rule(bid(2, Strain::Notrump), 150, points(17..))
        .rule(bid(2, Suit::Diamonds), 100, points(..=16))
        .alert(PUPPET_COMPLETION)
}

/// Responder's hand type over the completion `1♣ - 1♥ - 1♠ - 2♣ - 2♦`
///
/// The four variants of the puppet, and nothing else: no other hand reaches
/// this node.
fn after_completion() -> Rules {
    let minimum = || points(..=10);
    Rules::new()
        .rule(
            bid(2, Suit::Spades),
            120,
            minimum() & len(Suit::Spades, 4..),
        )
        .rule(
            bid(2, Suit::Hearts),
            110,
            minimum() & len(Suit::Hearts, 5..),
        )
        .rule(Call::Pass, 105, minimum() & len(Suit::Diamonds, 6..))
        .rule(bid(2, Strain::Notrump), 100, points(11..=12))
}

/// Responder's game over a game-forcing answer to the puppet, or over
/// opener's forcing `2♠` after `1NT`: spades on a fit, hearts on six, else
/// notrump
///
/// `fit` is the spade length that makes eight: three facing five, four
/// facing four.
fn place_after_puppet(fit: usize) -> Rules {
    Rules::new()
        .rule(bid(4, Suit::Spades), 100, len(Suit::Spades, fit..))
        .rule(bid(4, Suit::Hearts), 90, len(Suit::Hearts, 6..))
        .rule(bid(3, Strain::Notrump), 50, hcp(0..))
}

/// Opener's third call after `1♣ - 1♥ - 1♠ - 1NT` (a minimum, at most three
/// spades)
// ponytail: `3NT` stands for the page's forcing `2NT` and its minor-suit
// jumps; the `2♦!` fourth suit and the `2♥` invitation are not authored.
fn after_one_spade_notrump() -> Rules {
    Rules::new()
        .rule(
            bid(2, Suit::Spades),
            160,
            points(17..) & len(Suit::Spades, 5..),
        )
        .rule(bid(3, Strain::Notrump), 150, points(17..))
        .rule(
            bid(2, Suit::Clubs),
            110,
            points(..=16) & len(Suit::Clubs, 5..) & !balanced(),
        )
        .rule(Call::Pass, 0, hcp(0..))
}

/// Opener's answer to the game-forcing checkback `1♣ - 1♥ - 1♠ - 2♦!`
fn after_checkback() -> Rules {
    Rules::new()
        .rule(
            bid(3, Suit::Hearts),
            160,
            points(17..) & len(Suit::Spades, 5..) & len(Suit::Hearts, 3..=3),
        )
        .alert(CHECKBACK)
        .rule(
            bid(2, Suit::Spades),
            155,
            points(17..) & len(Suit::Spades, 5..) & len(Suit::Hearts, ..3),
        )
        .rule(
            bid(3, Suit::Diamonds),
            150,
            points(18..) & len(Suit::Diamonds, 5..) & len(Suit::Hearts, ..3),
        )
        .rule(
            bid(3, Suit::Clubs),
            145,
            points(15..) & len(Suit::Clubs, 5..) & len(Suit::Hearts, ..3),
        )
        .rule(bid(2, Suit::Hearts), 140, len(Suit::Hearts, 3..=3))
        .rule(bid(2, Strain::Notrump), 100, hcp(0..))
}

/// Responder's game over opener's answer to the checkback
// ponytail: game only, as elsewhere.
fn place_after_checkback(answer: Bid) -> Rules {
    let limited = || points(..=15);
    let rules = Rules::new();
    let rules = match (answer.level.get(), answer.strain) {
        // Three hearts opposite: play them on five.
        (_, Strain::Hearts) => rules.rule(
            bid(4, Suit::Hearts),
            100,
            limited() & len(Suit::Hearts, 5..),
        ),
        // Five spades opposite: play them on three.
        (2, Strain::Spades) => rules.rule(
            bid(4, Suit::Spades),
            100,
            limited() & len(Suit::Spades, 3..),
        ),
        _ => rules,
    };
    rules.rule(bid(3, Strain::Notrump), 50, limited())
}

/// Everything below Odwrotka at `prefix` (the auction through `2♦! -`):
/// responder's `steps` and opener's placement over each
///
/// `steps` is [`odwrotka_steps`], or that table with a row added where the
/// call that showed the major could also be made without it.
pub(super) fn odwrotka_entries(prefix: &str, major: Suit, steps: Rules) -> Vec<Entry> {
    let node = |key: &str, rules: Rules| rows_of(Pattern::node(key), rules);
    let mut entries = node(prefix, steps);
    for (step, four_cards) in [
        (bid(2, Suit::Hearts), true),
        (bid(2, Suit::Spades), true),
        (bid(2, Strain::Notrump), false),
        (bid(3, Suit::Clubs), false),
        (bid(3, Suit::Diamonds), false),
        (bid(3, major), false),
    ] {
        let step = Call::Bid(step);
        entries.extend(node(
            &format!("{prefix} {step} -"),
            after_odwrotka_step(major, four_cards),
        ));
    }
    entries
}

/// Checkback Gladiator below opener's forcing `1♠` at `prefix` (the auction
/// through `1♠ -`, responder having shown hearts)
pub(super) fn one_spade_entries(prefix: &str) -> Vec<Entry> {
    let node = |key: &str, rules: Rules| rows_of(Pattern::node(key), rules);
    let pass = || Rules::new().rule(Call::Pass, 0, hcp(0..));
    let mut entries = node(prefix, after_one_spade());
    let answers = after_checkback();
    for rule in answers.rules() {
        if let Call::Bid(answer) = rule.call() {
            let key = format!("{prefix} 2♦ - {} -", rule.call());
            entries.extend(node(&key, place_after_checkback(answer)));
        }
    }
    entries.extend(node(&format!("{prefix} 2♦ -"), answers));
    let puppet = format!("{prefix} 2♣ -");
    entries.extend(node(&puppet, after_puppet()));
    entries.extend(node(&format!("{puppet} 2♦ -"), after_completion()));
    entries.extend(node(&format!("{puppet} 2♦ - 2♥ -"), pass()));
    entries.extend(node(&format!("{puppet} 2♦ - 2♠ -"), pass()));
    entries.extend(node(
        &format!("{puppet} 2♦ - 2NT -"),
        Rules::new()
            .rule(bid(3, Strain::Notrump), 100, hcp(14..))
            .rule(Call::Pass, 0, hcp(0..)),
    ));
    entries.extend(node(&format!("{puppet} 2♠ -"), place_after_puppet(3)));
    entries.extend(node(&format!("{puppet} 2NT -"), place_after_puppet(4)));
    let notrump = format!("{prefix} 1NT -");
    entries.extend(node(&notrump, after_one_spade_notrump()));
    entries.extend(node(&format!("{notrump} 2♠ -"), place_after_puppet(3)));
    entries
}

/// The Polish `1♣` structure as one row package, under [`CLUB_INVITE`]
pub(super) fn package() -> Package {
    package_for(CLUB_INVITE)
}

/// The Polish `1♣` structure with the club invitation placed by `route`
pub(super) fn package_for(route: ClubInvite) -> Package {
    Package {
        name: "strawberry-one-club",
        gate: |_| true,
        entries: match route {
            ClubInvite::Direct => |agreements| entries(agreements, ClubInvite::Direct),
            ClubInvite::Negative => |agreements| entries(agreements, ClubInvite::Negative),
            ClubInvite::TwoSpades => |agreements| entries(agreements, ClubInvite::TwoSpades),
            ClubInvite::BothMinors => |agreements| entries(agreements, ClubInvite::BothMinors),
            ClubInvite::ClubLed => |agreements| entries(agreements, ClubInvite::ClubLed),
        },
    }
}

fn entries(agreements: &Agreements, route: ClubInvite) -> Vec<Entry> {
    let node = |key: &str, rules: Rules| rows_of(Pattern::node(key), rules);
    let pass = play_it;
    let mut entries: Vec<Entry> = rows_of(Pattern::node("P* 1♣ -").with_fan(1), responses(route));
    for seat in ["- -", "- - -"] {
        entries.extend(node(&format!("{seat} 1♣ -"), passed_responses()));
    }
    entries.extend(node("P* 1♣ - 1♦ -", after_negative()));
    entries.extend(node("P* 1♣ - 1♦ - 2♣ -", after_negative_clubs(route)));
    entries.extend(diamond_rebid_entries());
    entries.extend(strong_notrump_entries());
    entries.extend(node("P* 1♣ - 1♦ - 2♦ -", after_strong_rebid()));
    // 21–23 where the house opening is 20–21: every band one point
    // lower, and the quantitative `4NT` accepted on the upper two.
    entries.extend(two_notrump_rows(agreements, "P* 1♣ - 1♦ - 2♦ -", 1, 22));
    // The balanced game force, by an unpassed hand only: a passed
    // hand's `3♦` is the natural invitation `closing_entries` answers.
    entries.extend(rows_of(
        Pattern::node("P* 1♣ - 3♦ -").with_fan(1),
        after_balanced_force(),
    ));
    entries.extend(rows_of(
        Pattern::node("P* 1♣ - 3♦ - 4NT -").with_fan(1),
        Rules::new()
            .rule(bid(6, Strain::Notrump), 100, hcp(14..))
            .rule(Call::Pass, 0, hcp(0..)),
    ));
    entries.extend(node("P* 1♣ - 1NT -", after_notrump()));
    entries.extend(node("P* 1♣ - 2NT -", after_jump_notrump()));
    entries.extend(node("P* 1♣ - 2♥ -", after_flannery()));
    entries.extend(closing_entries(route));
    entries.extend(one_spade_entries("P* 1♣ - 1♥ - 1♠ -"));
    for major in MAJORS {
        let m = Call::Bid(bid(1, major));
        let strong = format!("P* 1♣ - 1♦ - {} -", Call::Bid(bid(2, major)));
        let game = Call::Bid(bid(4, major));
        entries.extend(node(&strong, after_strong_major(major)));
        entries.extend(node(&format!("{strong} {game} -"), pass()));
        entries.extend(node(
            &format!("{strong} 3NT -"),
            Rules::new()
                .rule(bid(4, major), 100, len(major, 6..))
                .rule(Call::Pass, 0, hcp(0..)),
        ));
        entries.extend(node(
            &format!("P* 1♣ - 1♦ - {m} -"),
            after_negative_major(major, route),
        ));
        if route == ClubInvite::ClubLed {
            entries.extend(diamond_led_entries(&format!("P* 1♣ - 1♦ - {m} - 3♣ -")));
        }
        for minor in jump_invitations(route) {
            let jump = Call::Bid(bid(3, *minor));
            let slam = Call::Bid(bid(6, *minor));
            let invited = format!("P* 1♣ - 1♦ - {m} - {jump} -");
            entries.extend(node(
                &invited,
                over_minor_invite(INVITE, *minor, Call::Pass),
            ));
            entries.extend(node(&format!("{invited} 3NT -"), pass()));
            entries.extend(node(&format!("{invited} {slam} -"), pass()));
            entries.extend(major_probe_entries(|tail, rules| {
                node(&format!("{invited} {tail}"), rules)
            }));
        }
        entries.extend(node(
            &format!("P* 1♣ - 1♦ - {m} - 1NT -"),
            after_negative_major_notrump(major),
        ));
        entries.extend(node(&format!("P* 1♣ - {m} -"), after_positive(major)));
        entries.extend(odwrotka_entries(
            &format!("P* 1♣ - {m} - 2♦ -"),
            major,
            odwrotka_steps(major),
        ));
    }
    for (force, shown) in [("2♣", Suit::Diamonds), ("2♦", Suit::Clubs)] {
        let rebids = after_swapped_minor(shown);
        // The seat fan stops at one leading pass: a passed hand's
        // `2♣`/`2♦` is an invitation, and opener's rebid over it is
        // the floor's.
        for rule in rebids.rules() {
            if let Call::Bid(rebid) = rule.call() {
                let key = format!("P* 1♣ - {force} - {} -", rule.call());
                entries.extend(rows_of(Pattern::node(&key).with_fan(1), place_game(rebid)));
            }
        }
        entries.extend(rows_of(
            Pattern::node(&format!("P* 1♣ - {force} -")).with_fan(1),
            rebids,
        ));
    }
    entries
}
