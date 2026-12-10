//! Integration tests for the minor-opening continuation knobs: the
//! longer-major response discipline (`ReadingProfile::longer_major_response`), the
//! up-the-line completion (`ResponseKnobs::up_the_line`), and the XYZ two-way
//! checkback (`ReadingProfile::xyz`). Each test builds its own partnership with the knobs it
//! needs, so the rest of the suite keeps measuring the shipped system.

mod common;
use common::*;

use pons::bidding::agreements::Agreements;

const P: Call = Call::Pass;

/// A partnership built with the given knobs.
fn partnership_with(longer_major: bool, up_the_line: bool, xyz: bool) -> Partnership {
    let mut agreements = Agreements::default();
    agreements.decision.reading.longer_major_response = longer_major;
    agreements.decision.reading.xyz = xyz;
    agreements.response.up_the_line = up_the_line;
    american(&agreements).bind()
}

// --- Knob A: the longer-major response discipline ---------------------------

#[test]
fn longer_major_response_discipline() {
    let system = partnership_with(true, false, false);
    let one_club = [call(1, Strain::Clubs), P];

    // 5♠4♥ responds 1♠ (longest first) ...
    assert_eq!(
        best_call(&system, &one_club, "AKxxx.QJxx.xx.xx"),
        call(1, Strain::Spades),
    );
    // ... 5-5 responds 1♠ (higher of two equal five-card suits) ...
    assert_eq!(
        best_call(&system, &one_club, "AQxxx.KJxxx.x.xx"),
        call(1, Strain::Spades),
    );
    // ... 4-4 responds 1♥ up the line ...
    assert_eq!(
        best_call(&system, &one_club, "AQxx.KJxx.xx.xxx"),
        call(1, Strain::Hearts),
    );
    // ... and longer hearts respond 1♥.
    assert_eq!(
        best_call(&system, &one_club, "QJxx.AKxxx.xx.xx"),
        call(1, Strain::Hearts),
    );

    // Opt-in off (`ReadingProfile::longer_major_response = false`): the historic
    // unconditional hearts-first responds 1♥ on 5♠4♥ — the simplification that
    // washed against the longer-major default and stays available as a knob.
    let hearts_first = partnership_with(false, false, false);
    assert_eq!(
        best_call(&hearts_first, &one_club, "AKxxx.QJxx.xx.xx"),
        call(1, Strain::Hearts),
    );
}

// --- Knob C: the up-the-line completion --------------------------------------

#[test]
fn up_the_line_completion() {
    let system = partnership_with(false, true, false);
    let one_club = [call(1, Strain::Clubs), P];
    let after_one_heart = [call(1, Strain::Clubs), P, call(1, Strain::Hearts), P];
    let after_one_diamond = [call(1, Strain::Clubs), P, call(1, Strain::Diamonds), P];

    // A diamond hand without a four-card major responds a natural 1♦ ...
    assert_eq!(
        best_call(&system, &one_club, "xx.xxx.AQJxx.Kxx"),
        call(1, Strain::Diamonds),
    );
    // ... opener shows four spades over the 1♥ response ...
    assert_eq!(
        best_call(&system, &after_one_heart, "KQxx.xx.Kxx.AQxx"),
        call(1, Strain::Spades),
    );
    // ... and rebids a natural 2♣ on six clubs after 1♣ - 1♦.
    assert_eq!(
        best_call(&system, &after_one_diamond, "xx.Kx.Kx.AQJxxx"),
        call(2, Strain::Clubs),
    );

    // Off: the diamond hand squeezes into 1NT, opener hides the spades
    // behind a 1NT rebid, and the six-card club hand lands in the
    // misdescribed 1NT catch-all.
    let off = partnership_with(false, false, false);
    assert_eq!(
        best_call(&off, &one_club, "xx.xxx.AQJxx.Kxx"),
        call(1, Strain::Notrump),
    );
    assert_eq!(
        best_call(&off, &after_one_heart, "KQxx.xx.Kxx.AQxx"),
        call(1, Strain::Notrump),
    );
    assert_eq!(
        best_call(&off, &after_one_diamond, "xx.Kx.Kx.AQJxxx"),
        call(1, Strain::Notrump),
    );
}

// --- Knob B: XYZ -------------------------------------------------------------

/// `1♣ - 1♥ - 1NT -` plus the given tail of our-side calls (RHO passes
/// interleaved)
fn xyz_auction(response: Strain, tail: &[Call]) -> Vec<Call> {
    let mut auction = vec![
        call(1, Strain::Clubs),
        P,
        call(1, response),
        P,
        call(1, Strain::Notrump),
        P,
    ];
    for &c in tail {
        auction.push(c);
        auction.push(P);
    }
    auction
}

#[test]
fn xyz_relay_signs_off_in_diamonds() {
    let system = partnership_with(false, false, true);
    let weak_diamonds = "x.Qxxx.KJxxxx.xx";
    let opener = "Axxx.Kxx.Qx.KJxx";

    // A weak hand with six diamonds relays 2♣ ...
    assert_eq!(
        best_call(&system, &xyz_auction(Strain::Hearts, &[]), weak_diamonds),
        call(2, Strain::Clubs),
    );
    // ... opener completes the puppet with the forced 2♦ ...
    assert_eq!(
        best_call(
            &system,
            &xyz_auction(Strain::Hearts, &[call(2, Strain::Clubs)]),
            opener,
        ),
        call(2, Strain::Diamonds),
    );
    // ... and responder passes it out: the sign-off the relay promised.
    assert_eq!(
        best_call(
            &system,
            &xyz_auction(
                Strain::Hearts,
                &[call(2, Strain::Clubs), call(2, Strain::Diamonds)],
            ),
            weak_diamonds,
        ),
        Call::Pass,
    );
}

#[test]
fn xyz_game_force_finds_the_spade_fit() {
    let system = partnership_with(false, false, true);

    // Game values check back with the artificial 2♦ ...
    assert_eq!(
        best_call(
            &system,
            &xyz_auction(Strain::Spades, &[]),
            "AKxxx.Axx.Kxx.xx",
        ),
        call(2, Strain::Diamonds),
    );
    // ... and opener shows the three-card spade support the 1NT rebid hid.
    assert_eq!(
        best_call(
            &system,
            &xyz_auction(Strain::Spades, &[call(2, Strain::Diamonds)]),
            "Qxx.Kxx.Qxx.AKxx",
        ),
        call(2, Strain::Spades),
    );
}

#[test]
fn xyz_invitation_accepted_to_game() {
    let system = partnership_with(false, false, true);
    let responder = "xx.AQJxx.Kxx.xxx";
    let opener = "Axx.Kxx.Qxx.AQxx";

    // An eleven-count with five hearts relays 2♣ (all invites go through it) ...
    assert_eq!(
        best_call(&system, &xyz_auction(Strain::Hearts, &[]), responder),
        call(2, Strain::Clubs),
    );
    // ... then bids the invitational 2♥ over the forced 2♦ ...
    assert_eq!(
        best_call(
            &system,
            &xyz_auction(
                Strain::Hearts,
                &[call(2, Strain::Clubs), call(2, Strain::Diamonds)],
            ),
            responder,
        ),
        call(2, Strain::Hearts),
    );
    // ... and opener accepts to the 5-3 game with a maximum.
    assert_eq!(
        best_call(
            &system,
            &xyz_auction(
                Strain::Hearts,
                &[
                    call(2, Strain::Clubs),
                    call(2, Strain::Diamonds),
                    call(2, Strain::Hearts),
                ],
            ),
            opener,
        ),
        call(4, Strain::Hearts),
    );
}

// --- Knob D: New Minor Forcing (the opt-in XYZ alternative) -------------------

/// A partnership running New Minor Forcing in place of XYZ, defaults restored
///
/// NMF overrides XYZ on the four `1m - 1M - 1NT` slots; the tests only touch
/// those, so `ReadingProfile::xyz` is left off to isolate the convention purely.
fn nmf_partnership() -> Partnership {
    let mut agreements = Agreements::default();
    agreements.decision.reading.longer_major_response = false;
    agreements.decision.reading.xyz = false;
    agreements.response.up_the_line = false;
    agreements.rebid.new_minor_forcing = true;
    american(&agreements).bind()
}

#[test]
fn new_minor_forcing_checks_back_with_a_five_card_major() {
    let system = nmf_partnership();
    let two_d = call(2, Strain::Diamonds);

    // Invitational with five hearts checks back with the new minor ...
    assert_eq!(
        best_call(
            &system,
            &xyz_auction(Strain::Hearts, &[]),
            "xx.AQJxx.Kxx.xxx"
        ),
        two_d,
    );
    // ... game values with five hearts likewise (NMF is invitational-or-better) ...
    assert_eq!(
        best_call(
            &system,
            &xyz_auction(Strain::Hearts, &[]),
            "Kx.AQJxx.Kxx.xxx"
        ),
        two_d,
    );
    // ... only four hearts has no fit to hunt, so it invites naturally with 2NT ...
    assert_eq!(
        best_call(
            &system,
            &xyz_auction(Strain::Hearts, &[]),
            "xxx.AQJx.Kxx.Qxx"
        ),
        call(2, Strain::Notrump),
    );
    // ... and a weak hand rebids its long major to play, never the checkback.
    assert_eq!(
        best_call(
            &system,
            &xyz_auction(Strain::Hearts, &[]),
            "x.KJxxxx.xxx.xx"
        ),
        call(2, Strain::Hearts),
    );
}

#[test]
fn new_minor_forcing_opener_answers() {
    let system = nmf_partnership();
    let after_nmf = xyz_auction(Strain::Hearts, &[call(2, Strain::Diamonds)]);

    // Three-card support, minimum: a simple 2♥ ...
    assert_eq!(
        best_call(&system, &after_nmf, "Axx.Kxx.Qxx.Axxx"),
        call(2, Strain::Hearts),
    );
    // ... three-card support, maximum (5332 — a flat 4333 14-count reads 13
    // on the rule-of-N+8 scale and stays low): the jump to 3♥ ...
    assert_eq!(
        best_call(&system, &after_nmf, "Axx.Kxx.Qx.AJxxx"),
        call(3, Strain::Hearts),
    );
    // ... and no fit forces a natural 2NT — opener may never pass the checkback.
    assert_eq!(
        best_call(&system, &after_nmf, "Axx.Kx.Qxxx.Axxx"),
        call(2, Strain::Notrump),
    );
}

#[test]
fn new_minor_forcing_finds_the_other_major() {
    let system = nmf_partnership();

    // Five spades and game values check back with 2♦ ...
    assert_eq!(
        best_call(
            &system,
            &xyz_auction(Strain::Spades, &[]),
            "AKxxx.xx.Qxx.KJx"
        ),
        call(2, Strain::Diamonds),
    );
    // ... and opener shows the four-card heart suit the 1NT rebid concealed.
    assert_eq!(
        best_call(
            &system,
            &xyz_auction(Strain::Spades, &[call(2, Strain::Diamonds)]),
            "xx.AQxx.Kxx.Axxx",
        ),
        call(2, Strain::Hearts),
    );
}

#[test]
fn new_minor_forcing_invitation_placed() {
    let system = nmf_partnership();
    let inviter = "Kx.AQJxx.Qxx.xxx"; // twelve with five hearts

    // Opener's minimum (the simple 2♥) declines: an invitational responder
    // passes out the 5-3 partscore ...
    assert_eq!(
        best_call(
            &system,
            &xyz_auction(
                Strain::Hearts,
                &[call(2, Strain::Diamonds), call(2, Strain::Hearts)],
            ),
            inviter,
        ),
        Call::Pass,
    );
    // ... opener's maximum (the jump to 3♥) accepts to the 5-3 game.
    assert_eq!(
        best_call(
            &system,
            &xyz_auction(
                Strain::Hearts,
                &[call(2, Strain::Diamonds), call(3, Strain::Hearts)],
            ),
            inviter,
        ),
        call(4, Strain::Hearts),
    );
}

#[test]
fn new_minor_forcing_accepts_the_natural_2nt_invitation() {
    let system = nmf_partnership();
    // With only four hearts responder cannot check back, so it invites naturally
    // with 2NT.  Opener must judge that invite: a maximum accepts to game, a
    // minimum passes.  (Without this authored acceptance the invite floated to
    // the floor, which passed a maximum — the dominant loss against XYZ.)
    let after_2nt = xyz_auction(Strain::Hearts, &[call(2, Strain::Notrump)]);
    assert_eq!(
        // Fourteen (5332): accept.  A flat 4333 fourteen reads 13 on the
        // rule-of-N+8 scale and declines.
        best_call(&system, &after_2nt, "Axx.Kxx.Qx.AJxxx"),
        call(3, Strain::Notrump),
    );
    assert_eq!(
        best_call(&system, &after_2nt, "Axx.Kxx.Qxx.Kxxx"), // twelve: decline
        Call::Pass,
    );
}

// --- Knob E: the checkback over the 18–19 2NT rebid --------------------------

/// A partnership with `notrump.rebid_checkback` pinned on (the shipped default)
fn rebid_checkback_partnership() -> Partnership {
    let mut agreements = Agreements::default();
    agreements.notrump.rebid_checkback = true;
    american(&agreements).bind()
}

/// Play `auction` on from two hands (responder first to call), one seat at a
/// time through the bound partnership, until three passes
fn play_out(system: &Partnership, mut auction: Vec<Call>, hands: [&str; 2]) -> Vec<Call> {
    for turn in 0.. {
        let hand = hands[turn % 2];
        let call = best_call(system, &auction, hand);
        auction.push(call);
        auction.push(P);
        if call == P {
            break;
        }
    }
    auction
}

/// The whole checkback lane through the real stance: `1♦ - 1♠ - 2NT`, the
/// `3♣` ask, opener's `3♠` support, and the 5-3 game — then the slam route.
#[test]
fn rebid_checkback_finds_the_five_three_fit_and_the_slam() {
    let system = rebid_checkback_partnership();
    let start = || {
        vec![
            call(1, Strain::Diamonds),
            P,
            call(1, Strain::Spades),
            P,
            call(2, Strain::Notrump),
            P,
        ]
    };
    let opener = "AJ3.KQ4.AKJ5.Q73";
    // Game values: 3♣ - 3♠ - 4♠, passed out.
    assert_eq!(
        play_out(&system, start(), ["KJ752.AJT.T2.Q84", opener]),
        [
            start(),
            vec![
                call(3, Strain::Clubs),
                P,
                call(3, Strain::Spades),
                P,
                call(4, Strain::Spades),
                P,
                P,
                P
            ],
        ]
        .concat(),
    );
    // Slam values: the ask, the fit, RKCB, and 6♠ on all five keycards.
    let slam = play_out(&system, start(), ["AKJ52.AJT.T2.Q84", opener]);
    assert_eq!(slam[6], call(3, Strain::Clubs));
    assert_eq!(slam[8], call(3, Strain::Spades));
    assert_eq!(slam[10], call(4, Strain::Notrump));
    assert!(
        slam.iter().any(|&c| c == call(6, Strain::Spades)),
        "{slam:?}"
    );
    // A six-card suit forces with 3♠ and is raised.
    let six = play_out(&system, start(), ["AJT964.K4.J96.65", opener]);
    assert_eq!(
        &six[6..],
        [call(3, Strain::Spades), P, call(4, Strain::Spades), P, P, P]
    );
}

/// `rebid.passed_hand_major_pass` (shipped default-on) through the real
/// stance: third-seat `1♣`, a passed hand's `1♠`, and opener's balanced
/// 13-count with three spades passes — where the forcing table rebids `1NT`
/// and a first-seat opener always does.
#[test]
fn opener_passes_a_passed_hands_major_response() {
    let mut agreements = Agreements::default();
    let system = american(&agreements).bind();
    agreements.rebid.passed_hand_major_pass = None;
    let forcing = american(&agreements).bind();
    let third_seat = [P, P, call(1, Strain::Clubs), P, call(1, Strain::Spades), P];
    let opener = "K84.Q3.A762.KJ53";
    assert_eq!(best_call(&system, &third_seat, opener), P);
    assert_eq!(
        best_call(&forcing, &third_seat, opener),
        call(1, Strain::Notrump)
    );
    assert_eq!(
        best_call(&system, &third_seat[2..], opener),
        call(1, Strain::Notrump)
    );
}

/// `response.preemptive_minor_raise_pass` through the real stance: over the
/// weak `1♣ - 3♣`, a minimum passes and a balanced 18 bids `3NT`, where the
/// floor passes both (and raised both to `4♣`, the anchor's worst boards,
/// while `four_level_minor_raise` was on).  An unbalanced maximum still falls
/// through to the floor.
#[test]
fn opener_passes_or_bids_notrump_over_the_preemptive_minor_raise() {
    let mut agreements = Agreements::default();
    let system = american(&agreements).bind();
    agreements.response.preemptive_minor_raise_pass = None;
    let floor = american(&agreements).bind();
    let raised = [call(1, Strain::Clubs), P, call(3, Strain::Clubs), P];
    let minimum = "765.AQJ5.J9.AQ97";
    let balanced = "KJ98.AK3.QJ5.AT2";
    let unbalanced = "AK86.J8.95.AKQJ2";
    // The floor passes both since 2026-12-10 (`four_level_minor_raise` off);
    // with the rung on it raises both to `4♣`.
    assert_eq!(best_call(&floor, &raised, minimum), P);
    assert_eq!(best_call(&floor, &raised, balanced), P);
    agreements.decision.instinct.four_level_minor_raise = true;
    let raising = american(&agreements).bind();
    assert_eq!(
        best_call(&raising, &raised, minimum),
        call(4, Strain::Clubs)
    );
    assert_eq!(
        best_call(&raising, &raised, balanced),
        call(4, Strain::Clubs)
    );
    assert_eq!(best_call(&system, &raised, minimum), P);
    assert_eq!(
        best_call(&system, &raised, balanced),
        call(3, Strain::Notrump)
    );
    assert_eq!(
        best_call(&system, &raised, unbalanced),
        best_call(&floor, &raised, unbalanced)
    );
}

// --- XYZ: 5♠4♥ shows hearts first (`RebidKnobs::xyz_second_major_first`, shipped) -

/// The off arm: the historic XYZ ordering, `2♠` above the 5♠4♥ `2♥`
fn spades_first() -> Partnership {
    let mut agreements = Agreements::default();
    agreements.rebid.xyz_second_major_first = false;
    american(&agreements).bind()
}

#[test]
fn xyz_weak_five_four_shows_hearts_before_spades() {
    let weak = "KJxxx.Qxxx.xx.xx";
    let auction = xyz_auction(Strain::Spades, &[]);
    assert_eq!(
        best_call(&spades_first(), &auction, weak),
        call(2, Strain::Spades),
    );
    assert_eq!(
        best_call(&partnership(), &auction, weak),
        call(2, Strain::Hearts),
    );
    // Six spades still rebid them.
    assert_eq!(
        best_call(&partnership(), &auction, "KJxxxx.Qxxx.xx.x"),
        call(2, Strain::Spades),
    );
}

#[test]
fn xyz_invitational_five_four_shows_hearts_before_spades() {
    let invite = "AQxxx.KJxx.xx.xx";
    let auction = xyz_auction(
        Strain::Spades,
        &[call(2, Strain::Clubs), call(2, Strain::Diamonds)],
    );
    assert_eq!(
        best_call(&spades_first(), &auction, invite),
        call(2, Strain::Spades),
    );
    assert_eq!(
        best_call(&partnership(), &auction, invite),
        call(2, Strain::Hearts),
    );
}

#[test]
fn opener_corrects_the_weak_two_hearts_only_with_spade_preference() {
    let auction = xyz_auction(Strain::Spades, &[call(2, Strain::Hearts)]);
    assert_eq!(
        best_call(&partnership(), &auction, "Kxx.xx.AQx.KJxxx"),
        call(2, Strain::Spades),
    );
    assert_eq!(best_call(&partnership(), &auction, "Kx.Kxxx.AQx.Jxxx"), P,);
}

// --- XYZ: opener prefers spades over the invitational 5♠4♥ `2♥` -------------
// (`RebidKnobs::xyz_invite_spade_preference`, shipped)

/// The off arm: game rungs and `Pass` only
fn no_spade_preference() -> Partnership {
    let mut agreements = Agreements::default();
    agreements.rebid.xyz_invite_spade_preference = false;
    american(&agreements).bind()
}

#[test]
fn opener_prefers_spades_over_the_invitational_two_hearts_with_a_minimum() {
    let auction = xyz_auction(
        Strain::Spades,
        &[
            call(2, Strain::Clubs),
            call(2, Strain::Diamonds),
            call(2, Strain::Hearts),
        ],
    );
    let three_spades = "Kxx.xx.AQxx.Kxxx";
    assert_eq!(best_call(&no_spade_preference(), &auction, three_spades), P);
    assert_eq!(
        best_call(&partnership(), &auction, three_spades),
        call(2, Strain::Spades),
    );
    // Three-three still prefers spades.
    assert_eq!(
        best_call(&partnership(), &auction, "Kxx.Kxx.AQx.Jxxx"),
        call(2, Strain::Spades),
    );
    // Four hearts pass the 4-4 fit; two spades pass too.
    assert_eq!(best_call(&partnership(), &auction, "Kxx.Kxxx.AQx.Jxx"), P,);
    assert_eq!(best_call(&partnership(), &auction, "Kx.Kxx.AQxx.Jxxx"), P,);
    // A maximum still accepts in spades.
    assert_eq!(
        best_call(&partnership(), &auction, "Kxx.xx.AQxx.AKxx"),
        call(4, Strain::Spades),
    );
}

#[test]
fn responder_passes_the_spade_preference() {
    let auction = xyz_auction(
        Strain::Spades,
        &[
            call(2, Strain::Clubs),
            call(2, Strain::Diamonds),
            call(2, Strain::Hearts),
            call(2, Strain::Spades),
        ],
    );
    for invite in ["AQxxx.KJxx.xx.xx", "AQxxx.KJxxx.x.xx"] {
        assert_eq!(best_call(&partnership(), &auction, invite), P, "{invite}");
    }
}

// --- XYZ: 3-3 corrects the weak 5♠4♥ `2♥` to `2♠` ---------------------------
// (`RebidKnobs::xyz_weak_spade_preference`, shipped)

/// The off arm: the doubleton-heart correction only, responder to the floor
fn no_weak_spade_preference() -> Partnership {
    let mut agreements = Agreements::default();
    agreements.rebid.xyz_weak_spade_preference = false;
    american(&agreements).bind()
}

#[test]
fn opener_corrects_the_weak_two_hearts_with_three_three() {
    let auction = xyz_auction(Strain::Spades, &[call(2, Strain::Hearts)]);
    let three_three = "Kxx.Kxx.AQx.Jxxx";
    assert_eq!(
        best_call(&no_weak_spade_preference(), &auction, three_three),
        P
    );
    assert_eq!(
        best_call(&partnership(), &auction, three_three),
        call(2, Strain::Spades),
    );
    // Four hearts still pass the 4-4 fit; two spades pass too.
    assert_eq!(best_call(&partnership(), &auction, "Kxx.Kxxx.AQx.Jxx"), P,);
    assert_eq!(best_call(&partnership(), &auction, "Kx.Kxx.AQxx.Jxxx"), P,);
}

#[test]
fn responder_passes_the_weak_spade_correction() {
    let auction = xyz_auction(
        Strain::Spades,
        &[call(2, Strain::Hearts), call(2, Strain::Spades)],
    );
    // An ace and a shortness: the floor jumped to 4♠ on this 4-count.
    for weak in ["KJxxx.Qxxx.xx.xx", "KJxxx.QJxxx.x.xx", "97652.A854.J54.T"] {
        assert_eq!(best_call(&partnership(), &auction, weak), P, "{weak}");
    }
}

// --- XYZ: the `2NT` invite sweep (`RebidKnobs::xyz_notrump_invite_floor`,
// `RebidKnobs::xyz_notrump_accept`; shipped 11 and 13 on 2026-11-06, 10 and 14 is the old book)

fn xyz_invite_sweep(floor: u8, accept: u8) -> Partnership {
    let mut agreements = Agreements::default();
    agreements.rebid.xyz_notrump_invite_floor = floor;
    agreements.rebid.xyz_notrump_accept = accept;
    american(&agreements).bind()
}

#[test]
fn xyz_invite_floor_eleven_passes_the_balanced_ten_count() {
    let auction = xyz_auction(Strain::Hearts, &[]);
    let balanced_ten = "KQx.Qxxx.Kxxx.xx";
    let relay = call(2, Strain::Clubs);
    assert_eq!(
        best_call(&xyz_invite_sweep(10, 14), &auction, balanced_ten),
        relay
    );
    assert_eq!(
        best_call(&xyz_invite_sweep(11, 14), &auction, balanced_ten),
        P
    );
    // A ten-count with a suit to show still relays.
    let five_hearts = "Kx.KQxxx.Qxx.xxx";
    assert_eq!(
        best_call(&xyz_invite_sweep(11, 14), &auction, five_hearts),
        relay
    );
    let five_clubs = "Kx.Qxxx.xx.KQxxx";
    assert_eq!(
        best_call(&xyz_invite_sweep(11, 14), &auction, five_clubs),
        relay
    );
    // Eleven still invites.
    assert_eq!(
        best_call(&xyz_invite_sweep(11, 14), &auction, "KQx.Qxxx.Kxxx.Jx"),
        relay,
    );
    // A suit rebid keeps the 10 floor: never pass a one-level suit contract.
    let one_spade = [
        call(1, Strain::Clubs),
        P,
        call(1, Strain::Hearts),
        P,
        call(1, Strain::Spades),
        P,
    ];
    assert_eq!(
        best_call(&xyz_invite_sweep(11, 14), &one_spade, "Qxx.KQxx.Kxxx.xx"),
        relay,
    );
}

#[test]
fn xyz_accept_thirteen_bids_game_over_two_notrump() {
    let auction = xyz_auction(
        Strain::Hearts,
        &[
            call(2, Strain::Clubs),
            call(2, Strain::Diamonds),
            call(2, Strain::Notrump),
        ],
    );
    let thirteen = "Kxx.Qx.AJx.Kxxx";
    assert_eq!(best_call(&xyz_invite_sweep(10, 14), &auction, thirteen), P);
    assert_eq!(
        best_call(&xyz_invite_sweep(10, 13), &auction, thirteen),
        call(3, Strain::Notrump),
    );
    assert_eq!(
        best_call(&xyz_invite_sweep(10, 13), &auction, "Kxx.Qx.Axx.Kxxx"),
        P,
    );
}

// --- rebid.one_club_one_diamond_two_notrump_first ----------------------------

#[test]
fn one_club_one_diamond_two_notrump_first() {
    let after_one_diamond = [call(1, Strain::Clubs), P, call(1, Strain::Diamonds), P];
    let system_with = |on: bool| {
        let mut agreements = Agreements::default();
        agreements.rebid.one_club_one_diamond_two_notrump_first = on;
        american(&agreements).bind()
    };
    let on = system_with(true);

    // Balanced 18–19 with a four-card major: 1♦ denied a major, so 2NT.
    assert_eq!(
        best_call(&on, &after_one_diamond, "K53.KQ85.KJ2.AK9"),
        call(2, Strain::Notrump),
    );
    // Off: the major first, which responder may pass.
    assert_eq!(
        best_call(&system_with(false), &after_one_diamond, "K53.KQ85.KJ2.AK9"),
        call(1, Strain::Hearts),
    );
    // An unbalanced or minimum hand still shows its major ...
    assert_eq!(
        best_call(&on, &after_one_diamond, "K5.KQ85.2.AJ9732"),
        call(1, Strain::Hearts),
    );
    assert_eq!(
        best_call(&on, &after_one_diamond, "K53.KQ85.J62.A97"),
        call(1, Strain::Hearts),
    );
    // ... and responder raises the 2NT to game on a minimum.
    let after_two_notrump = [
        call(1, Strain::Clubs),
        P,
        call(1, Strain::Diamonds),
        P,
        call(2, Strain::Notrump),
        P,
    ];
    assert_eq!(
        best_call(&on, &after_two_notrump, "J62.A7.Q9843.T52"),
        call(3, Strain::Notrump),
    );
}
