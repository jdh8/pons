//! Integration tests for the major-suit continuation knobs: opener's game
//! tries after a single raise (`ResponseKnobs::major_game_tries`), opener's
//! acceptance ladder after a limit raise
//! (`ResponseKnobs::limit_raise_acceptance`), the full continuations after
//! `1♥ - 1♠` (`RebidKnobs::major_rebid_tails`), and fourth-suit-forcing riding
//! that adjunct (`RebidKnobs::fourth_suit_forcing`).  Each test builds its own
//! partnership with the knobs it needs, so the rest of the suite keeps measuring the
//! shipped system.
//!
//! Every test plays a *whole* auction through the real partnership — the opening
//! bid through the final contract — rather than probing a bare rule table in
//! isolation, so a hand's hcp/hand-shape choices are checked against every
//! node they pass through, not just the one under test.

mod common;
use common::*;

use pons::bidding::agreements::Agreements;

const P: Call = Call::Pass;

/// A partnership built with the given knobs
fn partnership_with(tries: bool, limit: bool, tails: bool, fsf: bool) -> Partnership {
    let mut agreements = Agreements::default();
    agreements.response.major_game_tries = tries;
    agreements.response.limit_raise_acceptance = limit;
    agreements.rebid.major_rebid_tails = tails;
    agreements.rebid.fourth_suit_forcing = fsf;
    american(&agreements).bind()
}

/// Append our call and the opponent's pass — the uncontested interleaving
/// every constructive-book auction uses
fn extend(auction: &[Call], next: Call) -> Vec<Call> {
    let mut auction = auction.to_vec();
    auction.push(next);
    auction.push(P);
    auction
}

// =============================================================================
// Major game tries: 1M - 2M - (major_game_tries)
// =============================================================================

#[test]
fn game_try_reaches_game_on_help() {
    let system = partnership_with(true, false, false, false);

    // Kx.AKxxx.xx.AQJx: 17 HCP + 1 (unbalanced 5=2=2=4) = 18 points, 5
    // hearts, 4 clubs — a maximum single-raise try (16–18), short of the
    // non-asking maximum (19+).
    let opener = "Kx.AKxxx.xx.AQJx";
    // Qxx.Kxx.Jxxxxx.x: 6 HCP + 1 (unbalanced, singleton club) = 7 points,
    // 3-card heart support, singleton club.
    let responder = "Qxx.Kxx.Jxxxxx.x";

    assert_eq!(
        best_call(&system, &[], opener),
        call(1, Strain::Hearts),
        "18 points, 5=2=2=4 opens 1♥"
    );
    let auction = extend(&[], call(1, Strain::Hearts));
    assert_eq!(
        best_call(&system, &auction, responder),
        call(2, Strain::Hearts),
        "7 points, 3-card support -> single raise"
    );
    let auction = extend(&auction, call(2, Strain::Hearts));
    assert_eq!(
        best_call(&system, &auction, opener),
        call(3, Strain::Clubs),
        "18 points, 4 clubs -> the club game try beats the general re-raise"
    );
    let auction = extend(&auction, call(3, Strain::Clubs));
    assert_eq!(
        best_call(&system, &auction, responder),
        call(4, Strain::Hearts),
        "a singleton in the tried suit accepts regardless of points"
    );
}

#[test]
fn game_try_declined_stops_in_three() {
    let system = partnership_with(true, false, false, false);

    // Kx.AKxxx.xx.AQxx: 16 HCP + 1 (unbalanced 5=2=2=4) = 17 points, 4
    // clubs — enough to try, short of the opener_after_decline push (18+).
    let opener = "Kx.AKxxx.xx.AQxx";
    // xxx.Kxx.QJxx.xxx: 6 HCP, balanced (4=3=3=3) = 6 points — a minimum
    // raise with no shortness or top-honor quality in the tried suit.
    let responder = "xxx.Kxx.QJxx.xxx";

    assert_eq!(
        best_call(&system, &[], opener),
        call(1, Strain::Hearts),
        "17 points, 5=2=2=4 opens 1♥"
    );
    let auction = extend(&[], call(1, Strain::Hearts));
    assert_eq!(
        best_call(&system, &auction, responder),
        call(2, Strain::Hearts),
        "6 points, 3-card support -> single raise"
    );
    let auction = extend(&auction, call(2, Strain::Hearts));
    assert_eq!(
        best_call(&system, &auction, opener),
        call(3, Strain::Clubs),
        "17 points, 4 clubs -> club try"
    );
    let auction = extend(&auction, call(3, Strain::Clubs));
    assert_eq!(
        best_call(&system, &auction, responder),
        call(3, Strain::Hearts),
        "a wasted minimum (no shortness, no top honors) declines"
    );
    let auction = extend(&auction, call(3, Strain::Hearts));
    assert_eq!(
        best_call(&system, &auction, opener),
        Call::Pass,
        "17 points is below the 18-point push-on threshold"
    );
}

#[test]
fn slam_try_through_a_declined_game_try_stops_in_game() {
    let system = american(&Agreements::default()).bind();

    // A.AKJ53.86.AKQ52: 22 HCP, five clubs — a slam try over the raise, made
    // as the club try rather than a `4NT` ask (`major_raise_slam_try`).
    let opener = "A.AKJ53.86.AKQ52";
    // xxx.Qxx.KJxx.xxx: a flat minimum raise with nothing in clubs.
    let responder = "xxx.Qxx.KJxx.xxx";

    let auction = extend(&[], call(1, Strain::Hearts));
    assert_eq!(
        best_call(&system, &auction, responder),
        call(2, Strain::Hearts)
    );
    let auction = extend(&auction, call(2, Strain::Hearts));
    assert_eq!(
        best_call(&system, &auction, opener),
        call(3, Strain::Clubs),
        "22+ with a side suit tries there instead of asking"
    );
    let auction = extend(&auction, call(3, Strain::Clubs));
    assert_eq!(
        best_call(&system, &auction, responder),
        call(3, Strain::Hearts),
        "a wasted minimum declines"
    );
    let auction = extend(&auction, call(3, Strain::Hearts));
    assert_eq!(
        best_call(&system, &auction, opener),
        call(4, Strain::Hearts),
        "over the decline opener settles for game, below the five level"
    );
}

#[test]
fn single_raise_passed_without_extras() {
    let system = partnership_with(true, false, false, false);

    // KQx.AJxxx.Kxx.xx: 13 HCP, balanced (5=3=3=2) = 13 points — a flat
    // minimum with no side suit long enough for any try.
    let opener = "KQx.AJxxx.Kxx.xx";
    // Kxx.Jxx.Qxxxx.xx: 6 HCP, balanced (5=3=3=2) = 6 points, 3-card
    // heart support.
    let responder = "Kxx.Jxx.Qxxxx.xx";

    assert_eq!(
        best_call(&system, &[], opener),
        call(1, Strain::Hearts),
        "13 points, 5=3=3=2 opens 1♥"
    );
    let auction = extend(&[], call(1, Strain::Hearts));
    assert_eq!(
        best_call(&system, &auction, responder),
        call(2, Strain::Hearts),
        "6 points, 3-card support -> single raise"
    );
    let auction = extend(&auction, call(2, Strain::Hearts));
    assert_eq!(
        best_call(&system, &auction, opener),
        Call::Pass,
        "a flat 13 has no 4-card side suit and is below every try's 16-point \
         floor — the authored Pass fires here, not the (absent) floor"
    );
}

// =============================================================================
// Limit-raise acceptance: 1M - 3M - (limit_raise_acceptance)
// =============================================================================

#[test]
fn limit_raise_accepted_and_declined() {
    let system = partnership_with(false, true, false, false);

    // AKxxx.Kxx.Qxx.xx: 12 HCP, 5=3=3=2.  Opposite the known 9-card fit the
    // small club doubleton is a ruffing value, so support points read 13 (12 +
    // the working doubleton) — right at the acceptance floor, so it accepts.
    let opener_accept = "AKxxx.Kxx.Qxx.xx";
    // AKxxx.Kxx.xxx.Qx: also 12 HCP, but the ♣Q sits *in* the doubleton — a
    // wasted honor with no ruffing value, so support points stay 12, below the
    // 13 floor, and it declines.  The two 12-counts differ only in where the
    // shortness honor sits: that is exactly what support points price.
    let opener_decline = "AKxxx.Kxx.xxx.Qx";
    // Kxxx.Axx.Qxx.Jxx: 10 HCP, flat 4=3=3=3, 4-card spade support, no shortness
    // anywhere — a clean 10-point limit raise (support points 10 == HCP).
    let responder = "Kxxx.Axx.Qxx.Jxx";

    for opener in [opener_accept, opener_decline] {
        assert_eq!(
            best_call(&system, &[], opener),
            call(1, Strain::Spades),
            "both opener hands open 1♠"
        );
    }
    let auction = extend(&[], call(1, Strain::Spades));
    assert_eq!(
        best_call(&system, &auction, responder),
        call(3, Strain::Spades),
        "10 points, 4-card support -> limit raise"
    );
    let auction = extend(&auction, call(3, Strain::Spades));

    assert_eq!(
        best_call(&system, &auction, opener_accept),
        call(4, Strain::Spades),
        "13 support points (12 HCP + a working doubleton) accepts to game"
    );
    assert_eq!(
        best_call(&system, &auction, opener_decline),
        Call::Pass,
        "12 support points (the doubleton honor wasted) is below the 13 floor"
    );
}

#[test]
fn limit_raise_keycard_ladder() {
    let system = partnership_with(false, true, false, false);

    // AKQxx.AKx.Kxxx.x: 19 HCP + 1 (unbalanced 5=3=4=1) = 20 points, three
    // aces plus the spade king (3 keycards toward a spade trump).
    let opener = "AKQxx.AKx.Kxxx.x";
    // Kxxx.Axx.Qxx.Jxx: the same 10-point limit raise as above; toward
    // spades it holds the spade king (a keycard) and the heart ace, but not
    // the spade queen -> 2 keycards, no trump queen.
    let responder = "Kxxx.Axx.Qxx.Jxx";

    assert_eq!(
        best_call(&system, &[], opener),
        call(1, Strain::Spades),
        "20 points, 5=3=4=1 opens 1♠"
    );
    let auction = extend(&[], call(1, Strain::Spades));
    assert_eq!(
        best_call(&system, &auction, responder),
        call(3, Strain::Spades),
        "10 points, 4-card support -> limit raise"
    );
    let auction = extend(&auction, call(3, Strain::Spades));
    assert_eq!(
        best_call(&system, &auction, opener),
        call(4, Strain::Notrump),
        "20 points (19+) asks for keycards"
    );
    let auction = extend(&auction, call(4, Strain::Notrump));
    assert_eq!(
        best_call(&system, &auction, responder),
        call(5, Strain::Hearts),
        "2 keycards (♠K, ♥A), no trump queen -> 5♥"
    );
    let auction = extend(&auction, call(5, Strain::Hearts));
    assert_eq!(
        best_call(&system, &auction, opener),
        call(6, Strain::Spades),
        "asker holds 3 keycards (♠A, ♥A, ♠K) -> five between the hands, bid \
         the slam"
    );
}

// =============================================================================
// Major-rebid tails: full continuations after 1♥ - 1♠ (major_rebid_tails)
// =============================================================================

#[test]
fn spade_raise_invite_accepted() {
    let system = partnership_with(false, false, true, false);

    // Kxxx.AKxxx.QJx.x: 13 HCP + 1 (unbalanced 4=5=3=1) = 14 points, four
    // spades — raises, then accepts the invite.
    let opener_accept = "Kxxx.AKxxx.QJx.x";
    // Kxxx.AKxxx.Qxx.x: 12 HCP + 1 (unbalanced 4=5=3=1) = 13 points, four
    // spades — raises, then declines.
    let opener_decline = "Kxxx.AKxxx.Qxx.x";
    // AJxx.xx.AJxx.xxx: 10 HCP, balanced (4=2=4=3) = 10 points, four
    // spades, fewer than four hearts.
    let responder = "AJxx.xx.AJxx.xxx";

    for opener in [opener_accept, opener_decline] {
        assert_eq!(
            best_call(&system, &[], opener),
            call(1, Strain::Hearts),
            "13/14 points, 5+ hearts opens 1♥"
        );
    }
    let auction = extend(&[], call(1, Strain::Hearts));
    assert_eq!(
        best_call(&system, &auction, responder),
        call(1, Strain::Spades),
        "10 points, 4 spades, fewer than 4 hearts -> natural 1♠"
    );
    let auction = extend(&auction, call(1, Strain::Spades));

    for opener in [opener_accept, opener_decline] {
        assert_eq!(
            best_call(&system, &auction, opener),
            call(2, Strain::Spades),
            "13/14 points, 4-card spade support -> the 12-14 raise"
        );
    }
    let auction = extend(&auction, call(2, Strain::Spades));
    assert_eq!(
        best_call(&system, &auction, responder),
        call(3, Strain::Spades),
        "10 points, four spades -> the invitational raise"
    );
    let auction = extend(&auction, call(3, Strain::Spades));

    assert_eq!(
        best_call(&system, &auction, opener_accept),
        call(4, Strain::Spades),
        "14 points accepts the invite to game"
    );
    assert_eq!(
        best_call(&system, &auction, opener_decline),
        Call::Pass,
        "13 points declines -> the final contract is 3♠"
    );
}

#[test]
fn heart_rebid_preference_structure() {
    let system = partnership_with(false, false, true, false);

    // xx.AKQxxx.Kxx.xx: 12 HCP + 1 (unbalanced 2=6=3=2) = 13 points, six
    // hearts, fewer than four spades — a minimum that rebids hearts.
    let opener = "xx.AKQxxx.Kxx.xx";
    // KQxx.Ax.Jxx.Jxxx: 11 HCP, balanced (4=2=3=4) = 11 points, four
    // spades, exactly two hearts.
    let responder = "KQxx.Ax.Jxx.Jxxx";

    assert_eq!(
        best_call(&system, &[], opener),
        call(1, Strain::Hearts),
        "13 points, 6 hearts opens 1♥"
    );
    let auction = extend(&[], call(1, Strain::Hearts));
    assert_eq!(
        best_call(&system, &auction, responder),
        call(1, Strain::Spades),
        "11 points, 4 spades, 2 hearts -> natural 1♠"
    );
    let auction = extend(&auction, call(1, Strain::Spades));
    assert_eq!(
        best_call(&system, &auction, opener),
        call(2, Strain::Hearts),
        "13 points, 6 hearts, fewer than 4 spades -> rebid the suit"
    );
    let auction = extend(&auction, call(2, Strain::Hearts));
    assert_eq!(
        best_call(&system, &auction, responder),
        call(3, Strain::Hearts),
        "11 points with 2-card heart support beats the 2NT notrump invite"
    );
    let auction = extend(&auction, call(3, Strain::Hearts));
    assert_eq!(
        best_call(&system, &auction, opener),
        call(4, Strain::Hearts),
        "13 points with six hearts meets the fit-sum gate (13 + 10 + 8 trumps \
         = 31) -> accept to 4♥ (rebid.heart_rebid_invite_accept)"
    );
}

// =============================================================================
// Fourth-suit-forcing: 1♥ - 1♠ - 2♣ - 2♦ (fourth_suit_forcing)
// =============================================================================

#[test]
fn fourth_suit_forcing_end_to_end() {
    let system = partnership_with(false, false, true, true);

    // Kxx.AQxxx.x.Kxxx: 12 HCP + 1 (unbalanced 3=5=1=4) = 13 points, three
    // spades, four clubs — a minimum-ish hand that rebids the new minor.
    let opener = "Kxx.AQxxx.x.Kxxx";
    // AKxxx.xx.Qxx.AJx: 14 HCP, balanced (5=2=3=3) = 14 points, five
    // spades, fewer than four hearts.  A 15-count would be the strong jump
    // shift `2♠` (`response.heart_spade_strong_jump_shift`, default 15).
    let responder = "AKxxx.xx.Qxx.AJx";

    assert_eq!(
        best_call(&system, &[], opener),
        call(1, Strain::Hearts),
        "13 points, 5 hearts opens 1♥"
    );
    let auction = extend(&[], call(1, Strain::Hearts));
    assert_eq!(
        best_call(&system, &auction, responder),
        call(1, Strain::Spades),
        "14 points, 5 spades, fewer than 4 hearts -> natural 1♠"
    );
    let auction = extend(&auction, call(1, Strain::Spades));
    assert_eq!(
        best_call(&system, &auction, opener),
        call(2, Strain::Clubs),
        "13 points, 4 clubs, fewer than 4 diamonds -> the new-minor rebid"
    );
    let auction = extend(&auction, call(2, Strain::Clubs));
    assert_eq!(
        best_call(&system, &auction, responder),
        call(2, Strain::Diamonds),
        "14 points (12+) -> fourth-suit-forcing beats the natural 3NT route"
    );
    let auction = extend(&auction, call(2, Strain::Diamonds));
    assert_eq!(
        best_call(&system, &auction, opener),
        call(2, Strain::Spades),
        "3-card spade support answers the fourth-suit-forcing game force"
    );
    let auction = extend(&auction, call(2, Strain::Spades));
    assert_eq!(
        best_call(&system, &auction, responder),
        call(4, Strain::Spades),
        "opener's answer showed 3-card support and responder holds 5 -> \
         place the 5-3 spade game"
    );
}

#[test]
fn fsf_without_tails_is_inert() {
    // AKxxx.xx.Qxx.AJx: the same 14-point fourth-suit-forcing candidate
    // used above.
    let responder = "AKxxx.xx.Qxx.AJx";
    let auction = [
        call(1, Strain::Hearts),
        P,
        call(1, Strain::Spades),
        P,
        call(2, Strain::Clubs),
        P,
    ];

    // Fourth-suit-forcing rides the major-rebid-tails adjunct: with tails
    // off, register_major_rebid_tails bails out before ever consulting the
    // fsf flag, so turning fsf on alone must not change a single call.
    let fsf_only = partnership_with(false, false, false, true);
    let baseline = partnership_with(false, false, false, false);

    assert_eq!(
        best_call(&fsf_only, &auction, responder),
        best_call(&baseline, &auction, responder),
        "fsf without the tails adjunct must be inert — both partnerships fall to \
         the same floor at 1♥ - 1♠ - 2♣"
    );
}

// =============================================================================
// Default parity: a freshly-built partnership carries all four shipped-on knobs
// =============================================================================

#[test]
fn default_state_matches_all_on() {
    let all_on = partnership_with(true, true, true, true);
    let fresh = american(&pons::bidding::agreements::Agreements::default()).bind();

    // The 1♥ - 2♥ opener decision (the game-tries node): reuse
    // `single_raise_passed_without_extras`'s flat 13-point opener.
    let opener = "KQx.AJxxx.Kxx.xx";
    let raise_auction = [call(1, Strain::Hearts), P, call(2, Strain::Hearts), P];
    assert_eq!(
        best_call(&all_on, &raise_auction, opener),
        best_call(&fresh, &raise_auction, opener),
        "a freshly built default partnership must match partnership_with(true, true, \
         true, true) at 1♥ - 2♥"
    );

    // The 1♥ - 1♠ - 2♣ responder decision (the fsf node): reuse the
    // fourth-suit-forcing candidate, which must now bid 2♦ by default.
    let responder = "AKxxx.xx.Qxx.AQx";
    let fsf_auction = [
        call(1, Strain::Hearts),
        P,
        call(1, Strain::Spades),
        P,
        call(2, Strain::Clubs),
        P,
    ];
    assert_eq!(
        best_call(&fresh, &fsf_auction, responder),
        call(2, Strain::Diamonds),
        "the default partnership plays fourth-suit-forcing"
    );
    assert_eq!(
        best_call(&all_on, &fsf_auction, responder),
        call(2, Strain::Diamonds),
        "partnership_with(true, true, true, true) agrees"
    );
}

// --- rebid.heart_rebid_misfit_pass, minor_rebid_four_card_raise,
// --- spade_jump_rebid_invite (round-2 lead 7, on by default) ---------------

#[test]
fn heart_spade_tail_knobs() {
    let system_with = |set: fn(&mut Agreements)| {
        let mut agreements = Agreements::default();
        set(&mut agreements);
        american(&agreements).bind()
    };
    let off = system_with(|a| {
        a.rebid.heart_rebid_misfit_pass = false;
        a.rebid.minor_rebid_four_card_raise = false;
        a.rebid.spade_jump_rebid_invite = false;
    });
    let prefix = |rebid: Call| {
        [
            call(1, Strain::Hearts),
            P,
            call(1, Strain::Spades),
            P,
            rebid,
            P,
        ]
    };
    let two_nt = call(2, Strain::Notrump);

    // A misfit 10-count passes 2♥ instead of inviting.
    let on = system_with(|a| {
        a.rebid.minor_rebid_four_card_raise = false;
        a.rebid.spade_jump_rebid_invite = false;
    });
    let hearts = prefix(call(2, Strain::Hearts));
    assert_eq!(best_call(&off, &hearts, "A632.K.Q975.Q953"), two_nt);
    assert_eq!(best_call(&on, &hearts, "A632.K.Q975.Q953"), P);

    // Four-card support raises opener's minor.
    let on = system_with(|a| {
        a.rebid.heart_rebid_misfit_pass = false;
        a.rebid.spade_jump_rebid_invite = false;
    });
    let diamonds = prefix(call(2, Strain::Diamonds));
    assert_eq!(best_call(&off, &diamonds, "QT86.K7.AJ98.983"), two_nt);
    assert_eq!(
        best_call(&on, &diamonds, "QT86.K7.AJ98.983"),
        call(3, Strain::Diamonds),
    );

    // Six spades invite with 3♠, seven bid game; opener raises on a
    // doubleton and 13, passes a misfit minimum.
    let on = system_with(|a| {
        a.rebid.heart_rebid_misfit_pass = false;
        a.rebid.minor_rebid_four_card_raise = false;
    });
    assert_eq!(best_call(&off, &diamonds, "KQ8654.T3.9.AJ43"), two_nt);
    assert_eq!(
        best_call(&on, &diamonds, "KQ8654.T3.9.AJ43"),
        call(3, Strain::Spades),
    );
    assert_eq!(
        best_call(&on, &diamonds, "AQT7543.K.J943.4"),
        call(4, Strain::Spades),
    );
    let invited = extend(&diamonds, call(3, Strain::Spades));
    assert_eq!(
        best_call(&on, &invited, "85.KQ864.KJ64.A8"),
        call(4, Strain::Spades),
    );
    assert_eq!(best_call(&on, &invited, "5.QJ742.AQ863.Q3"), P);
}

// --- rebid.heart_rebid_spade_rebid (lead 7's residue, on by default) -------

#[test]
fn heart_rebid_spade_rebid() {
    let on = american(&Agreements::default()).bind();
    let mut agreements = Agreements::default();
    agreements.rebid.heart_rebid_spade_rebid = false;
    let off = american(&agreements).bind();
    let hearts = [
        call(1, Strain::Hearts),
        P,
        call(1, Strain::Spades),
        P,
        call(2, Strain::Hearts),
        P,
    ];
    let spades = |level| call(level, Strain::Spades);

    // A weak six-card misfit signs off, and opener passes it.
    assert_eq!(best_call(&off, &hearts, "KJ9654.3.Q82.J43"), P);
    assert_eq!(best_call(&on, &hearts, "KJ9654.3.Q82.J43"), spades(2));
    let signed_off = extend(&hearts, spades(2));
    assert_eq!(best_call(&on, &signed_off, "85.AKQ864.KJ6.A8"), P);

    // Six spades and 10-12 invite; opener raises on a doubleton and 13,
    // passes a misfit minimum, and responder passes the game.
    assert_eq!(best_call(&off, &hearts, "KQ8654.3.T93.AJ4"), P);
    assert_eq!(best_call(&on, &hearts, "KQ8654.3.T93.AJ4"), spades(3));
    let invited = extend(&hearts, spades(3));
    assert_eq!(best_call(&on, &invited, "85.KQ8643.KJ6.A8"), spades(4));
    assert_eq!(best_call(&on, &invited, "5.QJ7432.AQ8.Q63"), P);
    let raised = extend(&invited, spades(4));
    assert_eq!(best_call(&on, &raised, "KQ8654.3.T93.AJ4"), P);

    // Seven spades and 10, or six and 13, bid the game; opener passes.
    assert_eq!(best_call(&on, &hearts, "AQT7543.K.J94.43"), spades(4));
    assert_eq!(best_call(&on, &hearts, "AQT754.K.KJ94.43"), spades(4));
    let game = extend(&hearts, spades(4));
    assert_eq!(best_call(&on, &game, "5.QJ7432.AQ8.Q63"), P);

    // Two hearts still raise, whatever the spades.
    for hand in ["KQ8654.T3.93.AJ4", "AQT754.K4.KJ9.43"] {
        assert_eq!(
            best_call(&on, &hearts, hand),
            best_call(&off, &hearts, hand)
        );
    }
}
