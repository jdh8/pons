use super::super::tests::{
    best_call_vul, best_call_with, bid, bid_landy, bid_landy_bba, bid_landy_cues, bid_landy_lia,
    bid_landy_n1, bid_landy_n1p, bid_landy_strength, bid_landy_transfer, bid_transfer, call,
};
use crate::bidding::agreements::Agreements;
use contract_bridge::Strain;
use contract_bridge::auction::Call;

#[test]
fn lebensohl_forcing_three_level_is_a_book_node() {
    // 1NT (2♦); responder 5 spades, game values, no diamond stopper →
    // forcing 3♠ (a jump), not a partscore.
    let auction = [call(1, Strain::Notrump), call(2, Strain::Diamonds)];
    let (c, floored) = bid(&auction, "KQT95.A43.32.J32");
    assert_eq!(c, call(3, Strain::Spades));
    assert!(!floored, "the forcing 3-level bid must come from the book");
}

#[test]
fn lebensohl_weak_long_suit_relays_then_completes() {
    // Weak hand (6 HCP), 6 clubs, over 2♦ → 2NT relay; opener forced to 3♣.
    let responder = [call(1, Strain::Notrump), call(2, Strain::Diamonds)];
    let (c, floored) = bid(&responder, "J2.43.32.KQ9876");
    assert_eq!(c, call(2, Strain::Notrump));
    assert!(!floored, "the Lebensohl relay must come from the book");

    let opener = [
        call(1, Strain::Notrump),
        call(2, Strain::Diamonds),
        call(2, Strain::Notrump),
        Call::Pass,
    ];
    let (completion, _) = bid(&opener, "AQ32.KQ5.AQ4.A32");
    assert_eq!(completion, call(3, Strain::Clubs));
}

#[test]
fn relay_floor_moves_the_weak_relay() {
    // The 6-HCP six-club hand relays at the default (6, 0); a 7-HCP floor
    // takes the relay away from it.
    let responder = [call(1, Strain::Notrump), call(2, Strain::Diamonds)];
    let hand = "J2.43.32.KQ9876";
    let mut seven = Agreements::default();
    seven.competition.relay_floor = (7, 0);
    assert_eq!(
        best_call_with(&Agreements::default(), &responder, hand).0,
        call(2, Strain::Notrump)
    );
    assert_ne!(
        best_call_with(&seven, &responder, hand).0,
        call(2, Strain::Notrump)
    );
}

#[test]
fn lebensohl_weak_bids_natural_two_level() {
    // A weak hand with 5 hearts bids natural 2♥ (below 2NT), to play.
    let auction = [call(1, Strain::Notrump), call(2, Strain::Diamonds)];
    let (c, floored) = bid(&auction, "K2.QJ976.432.432");
    assert_eq!(c, call(2, Strain::Hearts));
    assert!(!floored, "the natural 2-level bid must come from the book");
}

#[test]
fn lebensohl_cue_is_stayman() {
    // 1NT (2♥): a game-force with 4 spades and no 5-card suit cues 3♥ = Stayman
    // (it cannot bid a forcing 3-level suit, and the cue outranks direct 3NT).
    let auction = [call(1, Strain::Notrump), call(2, Strain::Hearts)];
    let (c, floored) = bid(&auction, "AQ32.K43.A32.K32");
    assert_eq!(c, call(3, Strain::Hearts));
    assert!(!floored, "the cue must come from the book");

    // Opener answers Stayman with the 4-card spade fit.
    let opener = [
        call(1, Strain::Notrump),
        call(2, Strain::Hearts),
        call(3, Strain::Hearts),
        Call::Pass,
    ];
    let (a, floored) = bid(&opener, "KJ54.A32.K43.Q32");
    assert_eq!(a, call(3, Strain::Spades));
    assert!(!floored, "the Stayman answer must come from the book");
}

#[test]
fn lebensohl_five_card_suit_relays_then_signs_off_at_the_three_level() {
    // Weak hand, a 5-card heart suit it cannot show at the 2 level (below
    // their 2♠): relay 2NT, then correct 3♣→3♥ as a 3-level sign-off.
    let responder = [call(1, Strain::Notrump), call(2, Strain::Spades)];
    let (c, floored) = bid(&responder, "32.KQJ32.432.432");
    assert_eq!(c, call(2, Strain::Notrump));
    assert!(!floored, "the relay must come from the book");

    let after_3c = [
        call(1, Strain::Notrump),
        call(2, Strain::Spades),
        call(2, Strain::Notrump),
        Call::Pass,
        call(3, Strain::Clubs),
        Call::Pass,
    ];
    let (c, floored) = bid(&after_3c, "32.KQJ32.432.432");
    assert_eq!(c, call(3, Strain::Hearts));
    assert!(!floored, "the 3-level sign-off must come from the book");
}

#[test]
fn lebensohl_maximum_raises_weak_signoff_to_game() {
    // 1NT (2♠) 2NT - 3♣ - 3♥ -: responder's weak heart sign-off.  The combined
    // target is 24 white and 23 red (`competition.lebensohl_signoff_raise`), so
    // a 17-count stretches to 4♥ on four trumps at either colour and on three
    // only when vulnerable; a minimum passes.
    use contract_bridge::auction::RelativeVulnerability;
    let after_signoff = [
        call(1, Strain::Notrump),
        call(2, Strain::Spades),
        call(2, Strain::Notrump),
        Call::Pass,
        call(3, Strain::Clubs),
        Call::Pass,
        call(3, Strain::Hearts),
        Call::Pass,
    ];
    let mut arm = Agreements::default();
    arm.competition.lebensohl_style = super::LebensohlStyle::Plain;
    let both = RelativeVulnerability::ALL;
    let none = RelativeVulnerability::NONE;

    // 3-4-4-2, 17: four trumps.
    let (c, floored) = bid(&after_signoff, "AK3.K432.A432.K3");
    assert_eq!(c, call(4, Strain::Hearts));
    assert!(!floored, "the game raise must come from the book");

    // 4-3-4-2, 17: three trumps.  A flat 4-3-3-3 17-count would read 16 on
    // the shipped rule-of-N+8 scale and decline at either colour.
    let three = "AK32.K43.A432.K3";
    assert_eq!(
        best_call_vul(&arm, both, &after_signoff, three),
        call(4, Strain::Hearts)
    );
    assert_eq!(best_call_vul(&arm, none, &after_signoff, three), Call::Pass);

    let (c, _) = bid(&after_signoff, "AK32.K43.KQ3.432");
    assert_eq!(c, Call::Pass, "a minimum passes the weak sign-off");
}

#[test]
fn landy_counter_replaces_the_stolen_stayman_with_a_values_double() {
    // 1NT (2♣ Landy = both majors).  Systems-on would classify this hand's X as
    // the stolen 2♣ Stayman — asking for a four-card major against a hand that
    // has shown both.  The counter makes it a values double instead.
    let auction = [call(1, Strain::Notrump), call(2, Strain::Clubs)];
    let (c, floored) = bid_landy(&auction, "KQ32.43.KJ32.432");
    assert_eq!(c, Call::Double);
    assert!(!floored, "the values double must come from the book");

    // And opener sits for it — the double is values, not a question.  Under
    // systems-on this node answers Stayman and bids a phantom major.
    let after_double = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        Call::Double,
        Call::Pass,
    ];
    let (c, _) = bid_landy(&after_double, "A54.AQ4.AQ54.K32");
    assert_eq!(c, Call::Pass, "opener leaves the values double in");
}

#[test]
fn landy_notrump_no_major_doubles_the_four_card_major() {
    // 1NT (2♣ Landy).  Eleven points with four spades — one of the suits they
    // showed, so their fit is at best 4-3 and defending beats declaring.  The
    // shipped table buries the hand in the ungated `3NT`@168, which is what
    // caps the values double at nine points.
    let auction = [call(1, Strain::Notrump), call(2, Strain::Clubs)];
    let hand = "KQ32.K54.J432.Q3";
    let (c, floored) = bid_landy_bba(true, &auction, hand);
    assert_eq!(c, call(3, Strain::Notrump), "the default arm declares");
    assert!(!floored, "and it comes from the book");

    // §N1p: `3NT` denies a four-card major, so the same hand reaches the `X`.
    let (c, floored) = bid_landy_n1p(false, &auction, hand);
    assert_eq!(c, Call::Double);
    assert!(
        !floored,
        "the widened values double must come from the book"
    );

    // Three small in each major still declares — the restriction is length,
    // not values, and short stoppers stay welcome.
    let (c, _) = bid_landy_n1p(false, &auction, "K32.K54.QJ32.Q32");
    assert_eq!(c, call(3, Strain::Notrump));
}

#[test]
fn landy_major_jam_bids_game_on_a_six_card_major() {
    let auction = [call(1, Strain::Notrump), call(2, Strain::Clubs)];
    let hand = "43.KQJ432.KQ3.42";

    // Without the jam a six-card major is just more length in a suit they
    // showed, so §N1p routes it to the double like any other.
    let (c, _) = bid_landy_n1p(false, &auction, hand);
    assert_eq!(c, Call::Double);

    // With it, the strong six-carder takes the game and jams the auction.
    let (c, floored) = bid_landy_n1p(true, &auction, hand);
    assert_eq!(c, call(4, Strain::Hearts));
    assert!(!floored, "the jam must come from the book");

    // A weak six-carder keeps defending — the rung is `points(10..)`.
    let (c, _) = bid_landy_n1p(true, &auction, "43.J98432.Q43.42");
    assert_ne!(c, call(4, Strain::Hearts), "the jam is for strong hands");

    // And opener sits: the jam is a sign-off, not a slam try.
    let after_jam = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(4, Strain::Hearts),
        Call::Pass,
    ];
    let (c, _) = bid_landy_n1p(true, &after_jam, "A54.A54.AQ54.K32");
    assert_eq!(c, Call::Pass, "opener passes the jam");
}

/// The jam rung standalone, which is the arm §N1p never ran
///
/// `landy_major_jam` used to be conjoined with `landy_notrump_no_major`, so the
/// only measurement of it — §N1p's `jam vs nt` pair — priced `4M` against the
/// **double**, because a gated `3NT`@168 denies four-plus of a major and six of
/// one is four-plus.  Alone, `3NT`@168 is ungated and `4M`@171 outranks it, so
/// the rung substitutes for the **game** instead.  Different experiment, and
/// the +5.541 IMPs/fired does not transfer.
#[test]
fn landy_major_jam_alone_replaces_the_notrump_not_the_double() {
    let auction = [call(1, Strain::Notrump), call(2, Strain::Clubs)];
    let hand = "43.KQJ432.KQ3.42";

    let mut arm = Agreements::default();
    arm.decision.their.two_clubs_landy = true;
    // The rung under test is the *direct* `4M`; package C's transfer, shipped
    // default-on since 2026-08-31, carries the same hand one call lower and is
    // measured on its own (`landy_texas_reroutes_the_four_level`).
    arm.competition.landy_texas = false;

    // Neither knob: the ungated `3NT`@168 takes the six-card major. This is
    // what the standalone jam displaces — not the `X` §N1p measured against.
    arm.competition.landy_major_jam = false;
    let (c, _) = best_call_with(&arm, &auction, hand);
    assert_eq!(c, call(3, Strain::Notrump));

    // The jam alone, with `3NT` left ungated: `4♥`@171 outranks 168.
    arm.competition.landy_major_jam = true;
    let (c, floored) = best_call_with(&arm, &auction, hand);
    assert_eq!(c, call(4, Strain::Hearts));
    assert!(!floored, "the jam must come from the book");

    // Its sit node is no longer gated on `landy_notrump_no_major` either.
    let after_jam = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(4, Strain::Hearts),
        Call::Pass,
    ];
    let (c, _) = best_call_with(&arm, &after_jam, "A54.A54.AQ54.K32");
    assert_eq!(c, Call::Pass, "opener sits without the notrump gate");
}

#[test]
fn landy_counter_bids_naturally_in_the_suits_they_did_not_show() {
    let auction = [call(1, Strain::Notrump), call(2, Strain::Clubs)];

    // Weak with long diamonds: natural 2♦, the one suit below their majors.
    // Systems-on reads this bid as a Jacoby transfer to hearts — one of the two
    // suits they just showed.
    let (c, floored) = bid_landy(&auction, "32.43.KQJ876.432");
    assert_eq!(c, call(2, Strain::Diamonds));
    assert!(!floored, "the natural escape must come from the book");

    // Game values with long clubs: natural forcing 3♣ (their 2♣ was artificial).
    let (c, floored) = bid_landy(&auction, "32.43.A32.AKJ876");
    assert_eq!(c, call(3, Strain::Clubs));
    assert!(!floored, "the forcing minor must come from the book");
}

#[test]
fn landy_cues_name_the_unshown_minors_game_forcing() {
    let auction = [call(1, Strain::Notrump), call(2, Strain::Clubs)];

    // Game values with five clubs: cue their hearts.  Without the overlay this
    // hand has no call between a stopperless 3NT and a stretched values X.
    let (c, floored) = bid_landy_cues(&auction, "32.A3.K32.AQJ54");
    assert_eq!(c, call(2, Strain::Hearts));
    assert!(!floored, "the GF club cue must come from the book");

    // Game values with five diamonds: cue their spades.
    let (c, floored) = bid_landy_cues(&auction, "32.A3.AQJ54.K32");
    assert_eq!(c, call(2, Strain::Spades));
    assert!(!floored, "the GF diamond cue must come from the book");

    // The cues carry the six-carders too: with a GF cue below it, a forcing 3m
    // would be redundant, so the skeleton routes every GF one-suiter through
    // the cue and frees the direct 3m for the weak escape.
    let (c, _) = bid_landy_cues(&auction, "32.43.A32.AKJ876");
    assert_eq!(c, call(2, Strain::Hearts));

    // The freed direct 3♣: a natural weak escape, as in Michaels' UvU twin.
    let (c, floored) = bid_landy_cues(&auction, "32.43.432.QJ8765");
    assert_eq!(c, call(3, Strain::Clubs));
    assert!(!floored, "the weak escape must come from the book");

    // Under the base counter the same weak hand has no call — 3m is forcing.
    let (c, _) = bid_landy(&auction, "32.43.432.QJ8765");
    assert_eq!(c, Call::Pass);

    // Purity of the addition: the base counter sends the 5-card hand to 3NT.
    let (c, _) = bid_landy(&auction, "32.A3.K32.AQJ54");
    assert_eq!(c, call(3, Strain::Notrump));
}

#[test]
fn landy_cue_answer_places_the_game() {
    // 1NT (2♣) 2♥ - : the cue is GF with 5+ clubs; opener describes.
    let after_cue = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        Call::Pass,
    ];

    // Both majors stopped and a maximum: accept, and place the game.  A
    // sub-game answer here let the auction die in 3NT where the base arm's
    // game-level answer reaches 6♣/6♦ (see `landy_minor_answer`).
    let (c, floored) = bid_landy_cues(&after_cue, "A54.KQ4.A954.K32");
    assert_eq!(c, call(3, Strain::Notrump));
    assert!(!floored, "the cue answer must come from the book");

    // Both majors stopped, minimum: 2NT, and responder places it — the cue is
    // invitational-or-better, so opener may decline.
    let (c, _) = bid_landy_cues(&after_cue, "A54.KQ4.AJ54.J32");
    assert_eq!(c, call(2, Strain::Notrump));

    // Only hearts stopped, with club tolerance — the ask names the major
    // opener *lacks*, and its LEVEL carries opener's strength.  Maximum (16):
    // the 3-level cue.
    let (c, _) = bid_landy_cues(&after_cue, "543.KQ4.AQ54.KQ3");
    assert_eq!(c, call(3, Strain::Spades));

    // Same shape, minimum (13): the club cue leaves `2♠` below the 3-level, so
    // a minimum can still ask.  Over the diamond cue there is no such rung.
    let (c, _) = bid_landy_cues(&after_cue, "543.KQ4.AJ54.K32");
    assert_eq!(c, call(2, Strain::Spades));
}

#[test]
fn landy_re_cue_resolves_the_stopper_over_openers_minimum() {
    // 1NT (2♣) 2♥ - 3♣ - : opener's 3♣ is the one minimum showing NO stopper,
    // so responder's own worry can still be asked here.
    let after_minimum = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        Call::Pass,
        call(3, Strain::Clubs),
        Call::Pass,
    ];

    // Game force with hearts stopped and spades wide open: cue the major we
    // lack.  (With both stopped responder bids 3NT itself.)
    let (c, floored) = bid_landy_cues(&after_minimum, "432.A5.KQ4.AQ765");
    assert_eq!(c, call(3, Strain::Spades));
    assert!(!floored, "the re-cue must come from the book");

    // Opener holding the asked stopper bids the game...
    let mut after_recue = after_minimum.to_vec();
    after_recue.push(call(3, Strain::Spades));
    after_recue.push(Call::Pass);
    let (c, _) = bid_landy_cues(&after_recue, "AQ4.KQ4.J954.K32");
    assert_eq!(c, call(3, Strain::Notrump));

    // ...and without it takes the minor its own 3♣ already promised.
    let (c, _) = bid_landy_cues(&after_recue, "432.KQ4.AJ54.KQ3");
    assert_eq!(c, call(4, Strain::Clubs));
}

#[test]
fn landy_natural_answers_stop_the_phantom_completions() {
    // Opener's answers over the counter's natural calls.  Left to the floor —
    // which cannot see the counter's regime — each of these was completed as
    // the default-system gadget it replaced (audit, ab-results/landy-counter).
    let base = [call(1, Strain::Notrump), call(2, Strain::Clubs)];

    // 2♦ is a weak sign-off: opener passes, even a maximum.  The floor bid the
    // phantom Jacoby 2♥ here on 82% of the audited boards.
    let after = [base[0], base[1], call(2, Strain::Diamonds), Call::Pass];
    let (c, floored) = bid_landy(&after, "A54.AQ4.A954.K32");
    assert_eq!(c, Call::Pass, "a minor sign-off is never raised");
    assert!(!floored, "the sign-off answer must come from the book");

    // 2NT is the natural invite: decline on 15, accept on 16 — the same
    // size_ask_accept_floor as the uncontested invite.
    let after = [base[0], base[1], call(2, Strain::Notrump), Call::Pass];
    let (c, floored) = bid_landy(&after, "A54.KQ4.A954.Q32");
    assert_eq!(c, Call::Pass, "a minimum declines the invite");
    assert!(!floored, "the invite answer must come from the book");
    let (c, _) = bid_landy(&after, "A54.KQ4.A954.K32");
    assert_eq!(c, call(3, Strain::Notrump), "a maximum accepts the invite");

    // Base-arm 3♣ is forcing with a six-card suit: 3NT with both of their
    // majors stopped, else raise.  The floor answered phantom Puppet here.
    let after = [base[0], base[1], call(3, Strain::Clubs), Call::Pass];
    let (c, floored) = bid_landy(&after, "A54.KQ4.A954.K32");
    assert_eq!(c, call(3, Strain::Notrump));
    assert!(!floored, "the forcing-minor answer must come from the book");
    let (c, _) = bid_landy(&after, "543.KQ4.AQ54.KQ3");
    assert_eq!(c, call(4, Strain::Clubs), "no spade stopper: raise instead");

    // Under the cues, the direct 3♣ is the weak escape — opener sits.
    let (c, floored) = bid_landy_cues(&after, "A54.AQ4.A954.K32");
    assert_eq!(c, Call::Pass, "a weak escape is never raised");
    assert!(!floored, "the weak-escape answer must come from the book");
}

#[test]
fn landy_transfer_re_rungs_the_minors_around_a_club_transfer() {
    let auction = [call(1, Strain::Notrump), call(2, Strain::Clubs)];

    // Weak with six clubs — N1b's biggest earner, moved a level down and
    // right-sided: 2NT transfers, opener declares 3♣.
    let (c, floored) = bid_landy_transfer(&auction, "32.43.432.QJ8765");
    assert_eq!(c, call(2, Strain::Notrump));
    assert!(!floored, "the club transfer must come from the book");

    let after_transfer = [auction[0], auction[1], call(2, Strain::Notrump), Call::Pass];
    let (c, floored) = bid_landy_transfer(&after_transfer, "A54.KQ4.A954.K32");
    assert_eq!(c, call(3, Strain::Clubs), "the transfer is forced");
    assert!(!floored, "the completion must come from the book");

    // ...and responder, who has already said everything, passes.
    let mut after_completion = after_transfer.to_vec();
    after_completion.push(call(3, Strain::Clubs));
    after_completion.push(Call::Pass);
    let (c, floored) = bid_landy_transfer(&after_completion, "32.43.432.QJ8765");
    assert_eq!(c, Call::Pass);
    assert!(!floored, "the transfer sign-off must come from the book");

    // Weak with six diamonds still bids the weak 2♦ below — N1b's weak 3♦ was
    // redundant with it, and measured negative trying to duplicate it.
    let (c, _) = bid_landy_transfer(&auction, "32.43.KQJ876.432");
    assert_eq!(c, call(2, Strain::Diamonds));

    // The freed direct 3m: invitational with a six-card suit.
    let (c, floored) = bid_landy_transfer(&auction, "32.43.AQJ876.432");
    assert_eq!(c, call(3, Strain::Diamonds));
    assert!(!floored, "the invitational minor must come from the book");

    // The game-forcing six-carder still cues — 3m is capped at the invitation.
    let (c, _) = bid_landy_transfer(&auction, "32.43.A32.AKJ876");
    assert_eq!(c, call(2, Strain::Hearts));

    // Opener answers the invitation with the same size decision as any other:
    // 3NT from the top of the range with both of their majors stopped...
    let after_invite = [
        auction[0],
        auction[1],
        call(3, Strain::Diamonds),
        Call::Pass,
    ];
    let (c, floored) = bid_landy_transfer(&after_invite, "A54.KQ4.A954.K32");
    assert_eq!(c, call(3, Strain::Notrump));
    assert!(!floored, "the invite answer must come from the book");

    // ...else sit for the partscore, since minor game is out of reach.
    let (c, _) = bid_landy_transfer(&after_invite, "A54.KQ4.A954.Q32");
    assert_eq!(c, Call::Pass, "a minimum declines the invitation");
    let (c, _) = bid_landy_transfer(&after_invite, "543.KQ4.AQ54.KQ3");
    assert_eq!(c, Call::Pass, "no spade stopper: 3NT is not on offer");
}

#[test]
fn landy_cue_gets_a_slam_try_over_openers_minimums() {
    // 1NT (2♣) 2♥ - 3♣ - : opener's minimum with no stopper.  A six-card source
    // of tricks opposite 15-17 is worth more than the 3NT that is not even on;
    // 4♣ leaves a suit contract the floor can cue-bid over.
    let after_minimum = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        Call::Pass,
        call(3, Strain::Clubs),
        Call::Pass,
    ];
    let (c, floored) = bid_landy_transfer(&after_minimum, "3.A5.AK4.AQJ8765");
    assert_eq!(c, call(4, Strain::Clubs));
    assert!(!floored, "the slam try must come from the book");

    // N1b had no rung for it and settled for the game.
    let (c, _) = bid_landy_cues(&after_minimum, "3.A5.AK4.AQJ8765");
    assert_ne!(c, call(4, Strain::Clubs), "the slam try is N1c only");

    // Over opener's minimum 2NT (both stoppers) the same hand tries too, rather
    // than signing off in the 3NT that ranks below it.
    let after_notrump = [
        after_minimum[0],
        after_minimum[1],
        after_minimum[2],
        Call::Pass,
        call(2, Strain::Notrump),
        Call::Pass,
    ];
    let (c, floored) = bid_landy_transfer(&after_notrump, "3.A5.AK4.AQJ8765");
    assert_eq!(c, call(4, Strain::Clubs));
    assert!(!floored, "the slam try must come from the book");

    // A plain game force with no extras still bids the game.
    let (c, _) = bid_landy_transfer(&after_notrump, "432.A5.K54.AQJ76");
    assert_eq!(c, call(3, Strain::Notrump));
}

#[test]
fn landy_cue_floor_returns_the_eight_count_to_the_values_double() {
    // 8 hcp, five clubs, ~9 total points: under N1c the cue's points(8..)
    // floor takes it at weight 173 over the double's 145 — the poached-double
    // rows the per-bid decomposition priced at −0.92/−2.53 PD per fired.
    let auction = [call(1, Strain::Notrump), call(2, Strain::Clubs)];
    let hand = "43.432.J32.AK432";
    let (c, _) = bid_landy_transfer(&auction, hand);
    assert_eq!(
        c,
        call(2, Strain::Hearts),
        "N1c: the points(8..) cue takes it"
    );
    let (c, floored) = bid_landy_n1(true, false, false, &auction, hand);
    assert_eq!(c, Call::Double, "N1d: it defends instead");
    assert!(!floored, "the values double must come from the book");

    // The ten-count still cues — the floor trims the bottom, nothing else.
    let (c, _) = bid_landy_n1(true, false, false, &auction, "43.432.Q32.AKJ32");
    assert_eq!(c, call(2, Strain::Hearts));
}

#[test]
fn landy_low_minors_prices_every_minor_rung_a_point_lower() {
    // The N1h arm: the shipped stack, plus the point off each minor rung.
    let mut arm = Agreements::default();
    arm.decision.their.two_clubs_landy = true;
    arm.competition.defense_2c_landy_low_minors = true;
    arm.competition.defense_2c_landy_bba = false; // the stack arm, not N1j
    let auction = [call(1, Strain::Notrump), call(2, Strain::Clubs)];
    let low = |hand| best_call_with(&arm, &auction, hand);
    let shipped = |hand| bid_landy_n1(true, true, true, &auction, hand);

    // 9 points, five clubs: N1d's floor(10) defends, N1h's floor(9) cues.
    // This is the slice N1h deliberately takes back off the values double.
    let hand = "43.432.Q32.AK432";
    assert_eq!(shipped(hand).0, Call::Double, "N1d: it defends");
    let (c, floored) = low(hand);
    assert_eq!(c, call(2, Strain::Hearts), "N1h: the cue reaches it");
    assert!(!floored, "the cue must come from the book");

    // The eight-count is still below both floors — one point, not two.
    assert_eq!(low("43.432.J32.AK432").0, Call::Double);

    // 7 points, six diamonds: the weak 2♦ under the shipped band, the
    // invitational 3♦ once the band drops to 7-8.
    let hand = "32.43.KQJ876.432";
    assert_eq!(shipped(hand).0, call(2, Strain::Diamonds));
    let (c, floored) = low(hand);
    assert_eq!(
        c,
        call(3, Strain::Diamonds),
        "N1h: the invitation reaches it"
    );
    assert!(!floored, "the invitational minor must come from the book");

    // 9 points, six diamonds: the band shifts whole, so the top of the old
    // rung falls through to the cue rather than overlapping it.
    let hand = "32.43.AKJ876.432";
    assert_eq!(shipped(hand).0, call(3, Strain::Diamonds));
    assert_eq!(low(hand).0, call(2, Strain::Spades), "N1h: 3♦ caps at 8");

    // The eight-count six-carder is inside both bands and does not move.
    let hand = "32.43.AQJ876.432";
    assert_eq!(shipped(hand).0, call(3, Strain::Diamonds));
    assert_eq!(low(hand).0, call(3, Strain::Diamonds));
}

#[test]
fn landy_hcp_rungs_regrade_the_minors_on_high_cards() {
    // The N1i arm: the shipped stack, with the minors cut on `hcp` into three
    // non-overlapping bands — cue 9+, 3m INV 7-8, weak 2♦/2NT 0-6.
    let mut arm = Agreements::default();
    arm.decision.their.two_clubs_landy = true;
    arm.competition.defense_2c_landy_hcp_rungs = true;
    arm.competition.defense_2c_landy_bba = false; // the stack arm, not N1j
    let auction = [call(1, Strain::Notrump), call(2, Strain::Clubs)];
    let hcp_arm = |hand| best_call_with(&arm, &auction, hand);
    let shipped = |hand| bid_landy_n1(true, true, true, &auction, hand);

    // 9 hcp, five clubs: the cue's own band, where `points` needed 10.
    let hand = "43.432.Q32.AK432";
    assert_eq!(shipped(hand).0, Call::Double, "points(10..): it defends");
    let (c, floored) = hcp_arm(hand);
    assert_eq!(c, call(2, Strain::Hearts), "hcp(9..): the cue takes it");
    assert!(!floored, "the cue must come from the book");

    // 8 hcp is below the cue and lands on the values double, which floors on
    // the same scale — the two rungs now partition instead of overlapping.
    assert_eq!(hcp_arm("43.432.J32.AK432").0, Call::Double);

    // 7 hcp, six diamonds: the invitational rung.  Under `points` the
    // unbalanced upgrade made this hand an 8 and it still bid 3♦; under
    // `hcp` the shape no longer votes.
    let hand = "32.43.AQJ876.432";
    assert_eq!(shipped(hand).0, call(3, Strain::Diamonds));
    let (c, floored) = hcp_arm(hand);
    assert_eq!(c, call(3, Strain::Diamonds), "7 hcp is inside 7-8");
    assert!(!floored, "the invitational minor must come from the book");

    // 6 hcp, six diamonds: below the invitation, so the weak 2♦ — and the
    // 2NT club transfer keeps its own 0-6 band.
    assert_eq!(hcp_arm("32.43.KQJ876.432").0, call(2, Strain::Diamonds));
    assert_eq!(hcp_arm("32.43.432.QJ8765").0, call(2, Strain::Notrump));

    // The known hole, pinned so it cannot be lost silently: 7 hcp with a
    // *five*-card diamond suit clears neither the 2♦ ceiling (6) nor the
    // double's floor (8), so it passes where `points` bid 2♦.
    let hand = "432.432.AK432.43";
    assert_eq!(shipped(hand).0, call(2, Strain::Diamonds));
    assert_eq!(hcp_arm(hand).0, Call::Pass, "N1i's deliberate hole");
}

#[test]
fn landy_fit_answers_offer_notrump_on_a_doubleton() {
    // 1NT (2♣) 2♥ - holding two clubs and an unstopped major: the base
    // table's weight-20 catch-all raises to 3♣ on the 5-2 — the fit
    // forensic's −10.0/−8.2 PD per fired — where N1e answers notrump at the
    // strength level, so the raises and asks come to promise 3+.
    let after_cue = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        Call::Pass,
    ];

    // Minimum (15), hearts unstopped, doubleton club.
    let hand = "AQ32.432.AK42.Q2";
    let (c, _) = bid_landy_transfer(&after_cue, hand);
    assert_eq!(
        c,
        call(3, Strain::Clubs),
        "the base catch-all raises on two"
    );
    let (c, floored) = bid_landy_n1(false, true, false, &after_cue, hand);
    assert_eq!(
        c,
        call(2, Strain::Notrump),
        "N1e: notrump instead of the 5-2"
    );
    assert!(!floored, "the doubleton answer must come from the book");

    // Maximum (17), same shape: the level still carries the strength.
    let (c, _) = bid_landy_n1(false, true, false, &after_cue, "AQ32.432.AKQ2.Q2");
    assert_eq!(c, call(3, Strain::Notrump));

    // With three-card support nothing moves: the raise still promises a fit.
    let (c, _) = bid_landy_n1(false, true, false, &after_cue, "AQ32.432.AK4.Q32");
    assert_eq!(c, call(3, Strain::Clubs));
}

#[test]
fn landy_competition_answers_the_doubled_cue_as_if_undoubled() {
    // 1NT (2♣) 2♥ (X): their X takes no room.  Without N1f every registered
    // suffix ends in `-`, so the whole node is the floor's — the priced
    // interference hole.
    let doubled_cue = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        Call::Double,
    ];
    let hand = "AQ32.KQ2.A432.32"; // both majors stopped, minimum
    let (_, floored) = bid_landy_transfer(&doubled_cue, hand);
    assert!(floored, "without N1f the doubled cue drops to the floor");
    let (c, floored) = bid_landy_n1(false, false, true, &doubled_cue, hand);
    assert_eq!(c, call(2, Strain::Notrump), "the clean ladder, verbatim");
    assert!(!floored, "the doubled-cue answer must come from the book");

    // And the systems-on rebase carries the whole subtree: deeper rungs
    // answer as if the X had never happened — here the re-cue's 3NT with the
    // asked stopper (compare `landy_re_cue_resolves_the_stopper…`).
    let deep = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        Call::Double,
        call(3, Strain::Clubs),
        Call::Pass,
        call(3, Strain::Hearts),
        Call::Pass,
    ];
    let (c, floored) = bid_landy_n1(false, false, true, &deep, "AQ4.KQ4.J954.K32");
    assert_eq!(c, call(3, Strain::Notrump));
    assert!(!floored, "the rebase must reach the re-cue answer");
}

#[test]
fn landy_competition_answers_the_raise_over_the_cue() {
    // 1NT (2♣) 2♥ (2♠): the advancer's raise — 28 of the 47 priced
    // interference boards.  The compressed ladder keeps what Pass cannot say:
    // game with both of their majors stopped, and the fit, by size.  Pass is
    // safe — responder is INV+ and guaranteed another turn — where the floor
    // was bidding 3-5 card majors at the four level (−14…−18 PD).
    let raised = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        call(2, Strain::Spades),
    ];
    let (c, floored) = bid_landy_n1(false, false, true, &raised, "AQ32.KQ2.AK42.32");
    assert_eq!(c, call(3, Strain::Notrump), "both stopped, maximum: game");
    assert!(!floored, "the raise answer must come from the book");
    let (c, _) = bid_landy_n1(false, false, true, &raised, "A432.432.AKJ.QJ32");
    assert_eq!(c, call(3, Strain::Clubs), "the fit, cheaply, on a minimum");
    let (c, _) = bid_landy_n1(false, false, true, &raised, "AQ32.432.AKQ2.32");
    assert_eq!(c, Call::Pass, "nothing to say: responder places it");

    // Their jump raise leaves no 3-level raise, so the fit answer folds to a
    // maximum 4♣.
    let jumped = [raised[0], raised[1], raised[2], call(3, Strain::Spades)];
    let (c, floored) = bid_landy_n1(false, false, true, &jumped, "A432.432.A2.AKQ32");
    assert_eq!(c, call(4, Strain::Clubs));
    assert!(!floored, "the jump-raise answer must come from the book");
}

#[test]
fn landy_competition_rescues_the_doubled_ask() {
    // 1NT (2♣) 2♥ - 3♠ (X): the nine-board defect — every registration ended
    // in `-`, so the floor passed the doubled ask out and we played their
    // major doubled.  Responder answers the ask exactly as if undoubled.
    let doubled_ask = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Double,
    ];
    let hand = "A2.32.J32.AQJ432";
    let (_, floored) = bid_landy_transfer(&doubled_ask, hand);
    assert!(floored, "without N1f the doubled ask is the floor's");
    let (c, floored) = bid_landy_n1(false, false, true, &doubled_ask, hand);
    assert_eq!(
        c,
        call(3, Strain::Notrump),
        "the asked stopper, as if undoubled"
    );
    assert!(!floored, "the doubled-ask answer must come from the book");
}

#[test]
fn landy_competition_completes_the_doubled_transfer() {
    // 1NT (2♣) 2NT (X): the transfer is alerted and owed its tail on the
    // meta-rule — opener completes anyway, and responder still signs off.
    let doubled_transfer = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Notrump),
        Call::Double,
    ];
    let opener = "A54.KQ4.A954.K32";
    let (_, floored) = bid_landy_transfer(&doubled_transfer, opener);
    assert!(floored, "without N1f the doubled transfer is the floor's");
    let (c, floored) = bid_landy_n1(false, false, true, &doubled_transfer, opener);
    assert_eq!(c, call(3, Strain::Clubs), "the completion is still forced");
    assert!(!floored, "the completion must come from the book");
}

#[test]
fn landy_declaration_engages_the_default_counter() {
    // The 2026-08-15 default flip: a bare declaration — no knobs touched —
    // now plays the N1j BBA ladder (which superseded the 2026-08-14 stack
    // default).  The three probes hold across both flips: each hand's call
    // is the same under stack and ladder, so this test watches the
    // declaration's engagement, not the arm choice.
    let mut arm = Agreements::default();
    arm.decision.their.two_clubs_landy = true;

    // The weak six-card club hand transfers (N1c's rung; the ladder widens
    // its band without moving this hand).
    let auction = [call(1, Strain::Notrump), call(2, Strain::Clubs)];
    let (c, _) = best_call_with(&arm, &auction, "32.43.432.QJ8765");
    assert_eq!(c, call(2, Strain::Notrump));

    // The 8-count with five clubs defends — the stack's N1d floor kept it
    // off the cue; the ladder has no cue at all.
    let (c, _) = best_call_with(&arm, &auction, "43.432.J32.AK432");
    assert_eq!(c, Call::Double);

    // The doubled 2♥ (stack: the club cue; ladder: the GF takeout; since the
    // 2026-09-20 flip §N1q's weak both-minor rung) is answered from the book
    // under each, not floored — a minor pick now, `2NT` before.
    let doubled_cue = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        Call::Double,
    ];
    let (c, floored) = best_call_with(&arm, &doubled_cue, "AQ32.KQ2.A432.32");
    assert_eq!(c, call(3, Strain::Diamonds));
    assert!(!floored, "the default counter answers the doubled call");
}

#[test]
fn landy_counter_is_inert_when_the_knob_is_off() {
    // The default arm keeps systems-on: the same values hand doubles as the
    // stolen Stayman, and opener answers it.  This is the byte-identity guard —
    // if it ever fails, the knob has stopped being opt-in.
    let after_double = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        Call::Double,
        Call::Pass,
    ];
    let (c, _) = bid_transfer(&after_double, "A54.AQ4.AQ54.K32");
    assert_ne!(
        c,
        Call::Pass,
        "systems-on answers the stolen Stayman; only the Landy arm sits"
    );
}

#[test]
fn landy_bba_ladder_routes_the_both_minor_family() {
    let auction = [call(1, Strain::Notrump), call(2, Strain::Clubs)];
    // 2=2=4=5 game force: the takeout names the doubleton, and 2-2 bids 2♥.
    let (c, floored) = bid_landy_bba(false, &auction, "A3.43.KQ32.AJ432");
    assert_eq!(c, call(2, Strain::Hearts));
    assert!(!floored, "the takeout must come from the book");
    // 2=3=4=4 — the spade doubleton with three hearts — is the whole of 2♠.
    let (c, _) = bid_landy_bba(false, &auction, "43.K43.KQ32.A432");
    assert_eq!(c, call(2, Strain::Spades));
    // 0-1 in a major splinters instead, even holding a doubleton in the
    // other, and even holding a six-card minor the transfer would take.
    let (c, _) = bid_landy_bba(false, &auction, "4.K432.KQ32.A432");
    assert_eq!(c, call(3, Strain::Spades));
    let (c, _) = bid_landy_bba(false, &auction, "K432.4.KQ32.A432");
    assert_eq!(c, call(3, Strain::Hearts));
    let (c, _) = bid_landy_bba(false, &auction, "A3.4.KQ32.AJ5432");
    assert_eq!(c, call(3, Strain::Hearts));
}

#[test]
fn landy_bba_wide_transfers_carry_every_one_suiter() {
    let auction = [call(1, Strain::Notrump), call(2, Strain::Clubs)];
    // The weak six-card club escape still transfers (the N1c earner) …
    let (c, floored) = bid_landy_bba(false, &auction, "32.43.432.QJ8765");
    assert_eq!(c, call(2, Strain::Notrump));
    assert!(!floored, "the transfer must come from the book");
    // … and the game force rides the *same* call — the one-minor cues and the
    // INV 3♣/3♦ rungs are gone.
    let (c, _) = bid_landy_bba(false, &auction, "32.A43.K2.AQJ876");
    assert_eq!(c, call(2, Strain::Notrump));
    // Six diamonds → the 3♣ transfer, BBA's own slot.
    let (c, _) = bid_landy_bba(false, &auction, "32.A43.AQJ876.K2");
    assert_eq!(c, call(3, Strain::Clubs));
    // Opener completes both, forced.
    let club_xfer = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Notrump),
        Call::Pass,
    ];
    let (c, _) = bid_landy_bba(false, &club_xfer, "AQ32.KQ54.A4.432");
    assert_eq!(c, call(3, Strain::Clubs));
    let diamond_xfer = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(3, Strain::Clubs),
        Call::Pass,
    ];
    let (c, _) = bid_landy_bba(false, &diamond_xfer, "AQ32.KQ54.A4.432");
    assert_eq!(c, call(3, Strain::Diamonds));
    // Over the completion the game force shows its one major stopper, and
    // opener supplies 3NT holding the other.
    let completed = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Notrump),
        Call::Pass,
        call(3, Strain::Clubs),
        Call::Pass,
    ];
    let (c, floored) = bid_landy_bba(false, &completed, "32.A43.K2.AQJ876");
    assert_eq!(c, call(3, Strain::Hearts));
    assert!(!floored, "the stopper show must come from the book");
    let shown = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Notrump),
        Call::Pass,
        call(3, Strain::Clubs),
        Call::Pass,
        call(3, Strain::Hearts),
        Call::Pass,
    ];
    let (c, _) = bid_landy_bba(false, &shown, "KQ32.Q54.A43.K32");
    assert_eq!(c, call(3, Strain::Notrump));
}

#[test]
fn landy_minor_slam_answer_is_authored_through_a_double() {
    let mut arm = Agreements::default();
    arm.decision.their.two_clubs_landy = true;
    arm.competition.defense_2c_landy_bba = true;
    arm.competition.landy_minor_slam_answer = true;
    let responder = "32.K42.A2.AKQJ32";

    for tail in [Call::Pass, Call::Double] {
        let mut asked = vec![
            call(1, Strain::Notrump),
            call(2, Strain::Clubs),
            call(2, Strain::Notrump),
            Call::Pass,
            call(3, Strain::Clubs),
            Call::Pass,
            call(4, Strain::Clubs),
            tail,
        ];
        let (c, floored) = best_call_with(&arm, &asked, "AQ32.KQ54.A4.K32");
        assert_eq!(c, call(4, Strain::Notrump));
        assert!(!floored, "the slam try's answer must come from the book");

        asked.extend([call(4, Strain::Notrump), Call::Pass]);
        let (c, floored) = best_call_with(&arm, &asked, responder);
        assert_eq!(c, call(5, Strain::Diamonds), "0-or-3 keycards");
        assert!(!floored, "the RKCB ladder must survive {tail:?}");
    }
}

#[test]
fn landy_bba_keeps_the_values_double_and_sweeps_the_escape() {
    let auction = [call(1, Strain::Notrump), call(2, Strain::Clubs)];
    // The values X is byte-identical to the stack's row.
    let (c, floored) = bid_landy_bba(false, &auction, "KQ32.43.KJ32.432");
    assert_eq!(c, Call::Double);
    assert!(!floored, "the values double must come from the book");
    // The weak 2♦ survives at the shipped band …
    let (c, _) = bid_landy_bba(false, &auction, "32.43.KQJ87.J432");
    assert_eq!(c, call(2, Strain::Diamonds));
    // … and the cap arm narrows it to hcp(..=6): the 7-count passes, the
    // 6-count keeps its escape.
    let (c, _) = bid_landy_bba(true, &auction, "32.43.KQJ87.J432");
    assert_eq!(c, Call::Pass);
    let (c, _) = bid_landy_bba(true, &auction, "32.43.KQJ87.5432");
    assert_eq!(c, call(2, Strain::Diamonds));
}

#[test]
fn landy_bba_takeout_answers_notrump_for_the_short_stopper() {
    let base = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        Call::Pass,
    ];
    // Opener with the bid (short) major stopped answers notrump even holding
    // a four-card minor …
    let (c, floored) = bid_landy_bba(false, &base, "A543.AJ4.KQ32.Q2");
    assert_eq!(c, call(2, Strain::Notrump));
    assert!(!floored, "the answer must come from the book");
    // … without it, the cheapest four-card minor …
    let (c, _) = bid_landy_bba(false, &base, "AQ54.432.AQ32.K2");
    assert_eq!(c, call(3, Strain::Diamonds));
    // … and with neither stopper nor minor, notrump is the forced catch-all.
    let (c, _) = bid_landy_bba(false, &base, "AQ54.5432.A32.K2");
    assert_eq!(c, call(2, Strain::Notrump));
    // The splinter answer is the same rule a level up.
    let spl = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(3, Strain::Hearts),
        Call::Pass,
    ];
    let (c, _) = bid_landy_bba(false, &spl, "A543.AJ4.KQ32.Q2");
    assert_eq!(c, call(3, Strain::Notrump));
}

#[test]
fn landy_bba_tails_survive_their_interference() {
    // Their X of a takeout takes no room: opener answers verbatim.
    let doubled = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        Call::Double,
    ];
    let (c, floored) = bid_landy_bba(false, &doubled, "A543.AJ4.KQ32.Q2");
    assert_eq!(c, call(2, Strain::Notrump));
    assert!(!floored, "the doubled takeout must still be answered");
    // Their raise gets the compressed ladder: notrump with the short-major
    // stopper, else the minor, else Pass — responder's game force comes again.
    let raised = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        call(2, Strain::Spades),
    ];
    let (c, _) = bid_landy_bba(false, &raised, "A543.AJ4.KQ32.Q2");
    assert_eq!(c, call(2, Strain::Notrump));
    let (c, _) = bid_landy_bba(false, &raised, "AQ54.432.AQ32.K2");
    assert_eq!(c, call(3, Strain::Diamonds));
    let (c, _) = bid_landy_bba(false, &raised, "AQ543.5432.A2.K2");
    assert_eq!(c, Call::Pass);
    // The doubled club transfer is still completed.
    let doubled_xfer = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Notrump),
        Call::Double,
    ];
    let (c, _) = bid_landy_bba(false, &doubled_xfer, "AQ32.KQ54.A4.432");
    assert_eq!(c, call(3, Strain::Clubs));
}

#[test]
fn landy_bba_makes_the_stack_knobs_inert() {
    let auction = [call(1, Strain::Notrump), call(2, Strain::Clubs)];
    // The GF five-card-minor hand the stack cues bids BBA's ungated 3NT on
    // the ladder — with or without the stack knobs armed on top.
    let hand = "432.A43.K32.AQJ54";
    let (c, _) = bid_landy_bba(false, &auction, hand);
    assert_eq!(c, call(3, Strain::Notrump));
    let mut arm = Agreements::default();
    arm.decision.their.two_clubs_landy = true;
    arm.competition.defense_2c_landy_bba = true;
    arm.competition.defense_2c_landy_cues = true;
    arm.competition.defense_2c_landy_hcp_rungs = true;
    let (c, _) = best_call_with(&arm, &auction, hand);
    assert_eq!(c, call(3, Strain::Notrump));
}

/// The §N1l arm: their `2♣` disclosed as Landy, the doubler's rebid ladder on.
fn landy_rebids_arm() -> Agreements {
    let mut arm = Agreements::default();
    arm.decision.their.two_clubs_landy = true;
    arm.competition.landy_doubler_rebids = true;
    pin_n1l_cells(&mut arm);
    arm
}

/// Pin the §N1l doubler seat as measured (2026-08-28): the `Pass`@0
/// catch-all on, no three-card cells.  §N1-lia's 2026-08-30 default flips
/// must not leak into the tests that pin the historical arms' rung sets.
fn pin_n1l_cells(arm: &mut Agreements) {
    arm.competition.landy_doubler_catchall = true;
    arm.competition.landy_doubler_three_honors = false;
    arm.competition.landy_doubler_three_small = false;
}

/// The §N1l flip's `px` arm: the penalty `X` and the catch-all, nothing else.
fn landy_px_arm() -> Agreements {
    let mut arm = Agreements::default();
    arm.decision.their.two_clubs_landy = true;
    arm.competition.landy_doubler_px = true;
    pin_n1l_cells(&mut arm);
    arm
}

/// The §N1l flip's `white` arm: `px` plus `3NT`, with the rest of the
/// constructive family gated non-vulnerable.
fn landy_white_arm() -> Agreements {
    let mut arm = Agreements::default();
    arm.decision.their.two_clubs_landy = true;
    arm.competition.landy_doubler_white = true;
    pin_n1l_cells(&mut arm);
    arm
}

/// The four calls that reach the doubler's rebid seat over their `2♥`
fn landy_doubler_seat() -> [Call; 6] {
    [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        Call::Double,
        call(2, Strain::Hearts),
        Call::Pass,
        Call::Pass,
    ]
}

/// The §N1l flip: the two arms the per-rung split asked for
///
/// The 2026-08-28 measurement was mixed **by rung** — the penalty `X` carried
/// the whole vulnerable plain win, every constructive rung dragged vulnerable —
/// so [`CompetitionKnobs::landy_doubler_px`][crate::bidding::agreements::CompetitionKnobs::landy_doubler_px]
/// keeps only the `X` and
/// [`landy_doubler_white`][crate::bidding::agreements::CompetitionKnobs::landy_doubler_white]
/// keeps the whole constructive family behind `!vulnerable()`.  The
/// divergence stream re-read by first differing call says the family splits by
/// **colour**, not by kind — every rung is positive white and negative red, and
/// the natural minors are the *cheaper* half white.  This pins each arm's rung
/// set on the same four hands, so a rung leaking into the wrong arm fails here
/// rather than in an A/B.
#[test]
fn landy_doubler_flip_arms_carry_their_own_rungs() {
    use contract_bridge::auction::RelativeVulnerability;
    let seat = landy_doubler_seat();
    // Four of their major — every arm's one shared rung.
    let doubles = "A54.KJ98.AQ3.J54";
    // 9 points with their suit stopped: the invitation.
    let invites = "KQ5.KJ8.943.T543";
    // 10 points with their suit stopped: the game bid.
    let games = "KQ5.KQ8.943.T543";
    // 8 points, five clubs, no stopper: the full ladder's natural minor.
    let minor = "K54.J98.83.KJ954";

    for (name, arm) in [("px", landy_px_arm()), ("white", landy_white_arm())] {
        let (c, floored) = best_call_with(&arm, &seat, doubles);
        assert_eq!(c, Call::Double, "{name} keeps the penalty X");
        assert!(!floored, "{name}'s X is authored, not the floor's");
    }

    // `px` deletes every constructive rung, colour or no colour.
    for hand in [invites, games, minor] {
        assert_eq!(best_call_with(&landy_px_arm(), &seat, hand).0, Call::Pass);
        assert_eq!(
            best_call_vul(&landy_px_arm(), RelativeVulnerability::WE, &seat, hand),
            Call::Pass,
        );
    }

    // `white` keeps the whole family — including the natural minors, which the
    // re-read prices as the *cheaper* half of it, not the drag.
    let white = landy_white_arm();
    assert_eq!(
        best_call_with(&white, &seat, invites).0,
        call(2, Strain::Notrump),
    );
    assert_eq!(
        best_call_with(&white, &seat, games).0,
        call(3, Strain::Notrump),
    );
    assert_eq!(
        best_call_with(&white, &seat, minor).0,
        call(3, Strain::Clubs)
    );

    // The gate: every constructive rung is white-only, and `3NT` — the table's
    // one game rung, 28 fires in 9.2M boards — is deliberately not gated.
    for (hand, red) in [
        (invites, Call::Pass),
        (minor, Call::Pass),
        (games, call(3, Strain::Notrump)),
    ] {
        assert_eq!(
            best_call_vul(&white, RelativeVulnerability::WE, &seat, hand),
            red,
            "the white arm's constructive rungs are non-vulnerable only",
        );
    }
    // The full ladder, kept for the comparison arm, still bids them red — that
    // is exactly what the flip is flipping.
    let full = landy_rebids_arm();
    assert_eq!(
        best_call_vul(&full, RelativeVulnerability::WE, &seat, invites),
        call(2, Strain::Notrump),
    );
    assert_eq!(
        best_call_vul(&full, RelativeVulnerability::WE, &seat, minor),
        call(3, Strain::Clubs),
    );
    // Vulnerability moves the `X` nowhere.
    assert_eq!(
        best_call_vul(&white, RelativeVulnerability::WE, &seat, doubles),
        Call::Double,
    );
}

/// §N1m's arms: **opener's** own seat, one call before the doubler's
fn landy_opener_arm(rungs: bool) -> Agreements {
    let mut arm = Agreements::default();
    arm.decision.their.two_clubs_landy = true;
    arm.competition.landy_opener_px = true;
    arm.competition.landy_opener_rungs = rungs;
    arm
}

/// Opener's penalty double of the major their advance named, and the gate the
/// oracle drew for it
///
/// `probe-landy-opener-oracle` prices defending their major **doubled** as the
/// winner of every four-plus-trump bucket at both vulnerabilities (+2.8…+8.1
/// IMPs/board over today's floor, PD flat) and −0.7…−4.5 on two or three
/// trumps, so the whole gate is `len(major, 4..)`: no HCP floor, no stopper.
/// The seat is the floor's by default and passes 98.5% of the time.
#[test]
fn landy_opener_doubles_four_of_their_advanced_major() {
    use contract_bridge::auction::RelativeVulnerability;
    let seat = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        Call::Double,
        call(2, Strain::Hearts),
    ];
    let arm = landy_opener_arm(false);

    // Four of their major doubles, on a bare minimum and on a maximum alike.
    for hand in ["AQ32.J432.AQ3.K3", "Q432.9432.AQ3.KJ3"] {
        let (c, floored) = best_call_with(&arm, &seat, hand);
        assert_eq!(c, Call::Double, "{hand} holds four of their hearts");
        assert!(!floored, "and the double is authored, not the floor's");
        assert_eq!(
            best_call_vul(&arm, RelativeVulnerability::WE, &seat, hand),
            Call::Double,
            "the gate is length, so colour moves nothing",
        );
    }
    // Three is not a trump stack — the oracle prices that double negative on
    // every HCP band but seventeen, where `3NT` matches it anyway.
    assert_eq!(
        best_call_with(&arm, &seat, "AQ32.A43.AQ32.K3").0,
        Call::Pass,
    );
    // The spade leg is the same table one step up.
    let spades = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        Call::Double,
        call(2, Strain::Spades),
    ];
    assert_eq!(
        best_call_with(&arm, &spades, "J432.AQ32.AQ3.K3").0,
        Call::Double,
    );

    // Opener's partner sits for it.
    let sat = [seat.as_slice(), &[Call::Double, Call::Pass]].concat();
    let (c, floored) = best_call_with(&arm, &sat, "5.KQ98.KT32.T543");
    assert_eq!(
        c,
        Call::Pass,
        "the doubler sits for opener's penalty double"
    );
    assert!(!floored, "and the sit is authored");

    // The package is the default since 2026-09-16, so the plain default arm
    // authors the same double; the off-switch is what hands the seat back.
    let mut default_arm = Agreements::default();
    default_arm.decision.their.two_clubs_landy = true;
    assert!(
        !best_call_with(&default_arm, &seat, "AQ32.J432.AQ3.K3").1,
        "the shipped default authors this seat",
    );
    let mut off = default_arm;
    off.competition.landy_opener_px = false;
    off.competition.landy_opener_rungs = false;
    assert!(
        best_call_with(&off, &seat, "AQ32.J432.AQ3.K3").1,
        "and turning it off keeps the floor-owned seat",
    );
}

/// `landy_opener_rungs_unless_favourable` silences both notrump rungs at
/// favourable and nowhere else
///
/// The four-cell run (2026-10-16) lost every scorer at `ew` only, every top
/// bucket a rung against a pass: their vulnerable `2M` pays 100 a trick.  The
/// penalty double above the rungs keeps firing.
#[test]
fn landy_opener_rungs_stay_silent_at_favourable() {
    use contract_bridge::auction::RelativeVulnerability as V;
    let seat = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        Call::Double,
        call(2, Strain::Hearts),
    ];
    let gated = landy_opener_arm(true);
    assert!(
        gated.competition.landy_opener_rungs_unless_favourable,
        "the gate is the default since 2026-10-17",
    );
    let mut shipped = gated;
    shipped.competition.landy_opener_rungs_unless_favourable = false;
    let three = call(3, Strain::Notrump);
    let two = call(2, Strain::Notrump);
    let both = V::WE | V::THEY;

    let max = "AQ32.AJ3.Q432.K3";
    assert_eq!(best_call_vul(&shipped, V::THEY, &seat, max), three);
    assert_eq!(best_call_vul(&gated, V::THEY, &seat, max), Call::Pass);
    for vul in [V::NONE, V::WE, both] {
        assert_eq!(
            best_call_vul(&gated, vul, &seat, max),
            three,
            "{vul:?}: the game rung is untouched off favourable",
        );
    }

    let min = "AQ32.AJ3.J432.K3";
    assert_eq!(best_call_vul(&shipped, V::THEY, &seat, min), two);
    assert_eq!(best_call_vul(&gated, V::THEY, &seat, min), Call::Pass);
    assert_eq!(best_call_vul(&gated, V::NONE, &seat, min), two);

    assert_eq!(
        best_call_vul(&gated, V::THEY, &seat, "AQ3.AJ32.Q432.K3"),
        Call::Double,
        "four trumps still double",
    );
}

/// Opener's two notrump rungs, and the three the oracle threw out
///
/// `3NT`@135 on `hcp(16..) & stopper_in` and `2NT`@120 on fifteen, white only.
/// The `X`@150 above them is what caps them at three trumps — the length cap
/// `has_stopper` cannot express, and the hole that refuted §N1k.
#[test]
fn landy_opener_rungs_declare_only_under_the_double() {
    use contract_bridge::auction::RelativeVulnerability;
    let seat = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        Call::Double,
        call(2, Strain::Hearts),
    ];
    let px = landy_opener_arm(false);
    let rungs = landy_opener_arm(true);

    // Sixteen with their suit stopped, three trumps: the game.
    let max = "AQ32.AJ3.Q432.K3";
    assert_eq!(best_call_with(&px, &seat, max).0, Call::Pass);
    assert_eq!(
        best_call_with(&rungs, &seat, max).0,
        call(3, Strain::Notrump),
    );
    // Fifteen with their suit stopped: the part-score, and white only.
    let min = "AQ32.AJ3.J432.K3";
    assert_eq!(
        best_call_with(&rungs, &seat, min).0,
        call(2, Strain::Notrump),
    );
    assert_eq!(
        best_call_vul(&rungs, RelativeVulnerability::WE, &seat, min),
        Call::Pass,
        "declaring from this seat is a non-vulnerable idea",
    );
    // Four trumps outrank both rungs — the ordering IS the length cap that
    // §N1k's `hcp(16..) & has_stopper` was missing.
    assert_eq!(
        best_call_with(&rungs, &seat, "AQ3.AJ32.Q432.K3").0,
        Call::Double,
    );
    // No stopper in their suit, no notrump.
    assert_eq!(
        best_call_with(&rungs, &seat, "AQ32.932.AQ3.KJ3").0,
        Call::Pass
    );
    // And the two rungs the oracle threw out are *absent*, not deferred: a
    // fifteen with five clubs bids the notrump part-score white and passes
    // red, never `3♣`; the same with five of the major they did not name
    // never bids `3♠`.  Both would have had a rung under the plan's sketch.
    for hand in ["AJ2.AJ3.32.KQ432", "AQJ32.AJ3.32.K32"] {
        assert_eq!(
            best_call_with(&rungs, &seat, hand).0,
            call(2, Strain::Notrump),
            "{hand} declares notrump, it does not bid a suit",
        );
        assert_eq!(
            best_call_vul(&rungs, RelativeVulnerability::WE, &seat, hand),
            Call::Pass,
            "{hand} defends red rather than bidding a suit",
        );
    }

    // Both rungs are sign-offs: partner passes them.
    for rung in [call(2, Strain::Notrump), call(3, Strain::Notrump)] {
        let after = [seat.as_slice(), &[rung, Call::Pass]].concat();
        let (c, floored) = best_call_with(&rungs, &after, "5.KQ98.KT32.T543");
        assert_eq!(c, Call::Pass, "the doubler passes opener's {rung}");
        assert!(!floored, "and that pass is authored");
        // `px` alone never asks, so it registers no answer either.
        assert!(
            best_call_with(&px, &after, "5.KQ98.KT32.T543").1,
            "px asks no {rung}, so its answer table is not registered",
        );
    }
}

/// An answer table is registered only where its question exists
///
/// A `2NT -` node under an arm with no `2NT` rung is a book node with finite
/// mass shadowing the floor for a call nobody makes
/// (docs/bidding-architecture.md).  The rung and its answer move together.
#[test]
fn landy_doubler_flip_registers_only_the_answers_it_asks_for() {
    let seat = landy_doubler_seat();
    let after = |rung: Call| [seat.as_slice(), &[rung, Call::Pass]].concat();
    let opener = "AQ54.A65.KQ4.Q83";

    // Every arm carries the `X`, so every arm carries opener's sit over it.
    for (name, arm) in [
        ("px", landy_px_arm()),
        ("white", landy_white_arm()),
        ("full", landy_rebids_arm()),
    ] {
        let (c, floored) = best_call_with(&arm, &after(Call::Double), opener);
        assert_eq!(c, Call::Pass, "{name}: the repeated double is penalty");
        assert!(!floored, "{name}: and the sit is authored");
    }

    for rung in [
        call(2, Strain::Notrump),
        call(3, Strain::Clubs),
        call(3, Strain::Diamonds),
    ] {
        let asked = after(rung);
        assert!(
            best_call_with(&landy_px_arm(), &asked, opener).1,
            "px asks no {rung}, so its answer table is not registered",
        );
        assert!(
            !best_call_with(&landy_white_arm(), &asked, opener).1,
            "white asks {rung}, so the answer is authored",
        );
    }

    // The `3m` answer itself — §N1l's completeness debt, paid here.  16
    // opposite a capped 8–9 with their suit stopped is the 25 that bids the
    // game; everything else passes the known minor fit.
    let clubs = after(call(3, Strain::Clubs));
    assert_eq!(
        best_call_with(&landy_white_arm(), &clubs, "AQ54.A65.KQ4.Q83").0,
        call(3, Strain::Notrump),
        "a maximum with their hearts stopped bids the game",
    );
    assert_eq!(
        best_call_with(&landy_white_arm(), &clubs, "AQ54.865.KQ4.Q83").0,
        Call::Pass,
        "without the stopper it passes the minor part-score",
    );
    assert_eq!(
        best_call_with(&landy_white_arm(), &clubs, "AQ54.A65.KQ4.983").0,
        Call::Pass,
        "and so does a minimum",
    );

    let quantitative = after(call(4, Strain::Notrump));
    for (name, arm) in [("px", landy_px_arm()), ("white", landy_white_arm())] {
        assert!(
            best_call_with(&arm, &quantitative, "AQ54.AK5.KQ4.J83").1,
            "{name} deletes the quantitative 4NT, so its answer goes too",
        );
    }
    assert!(
        !best_call_with(&landy_rebids_arm(), &quantitative, "AQ54.AK5.KQ4.J83").1,
        "the full ladder still asks it",
    );
}

/// The doubler's rebid once their advance has named the major — the ladder the
/// dying auction needs
///
/// `competition.landy_doubler_rebids`, default off (§N1l, A/B owed).  The seat
/// is the floor's today on every hand, and the floor bids `3NT` holding four of
/// *their* major rather than doubling, and passes both the 8–9 invitation and
/// the 8–9 five-card minor.
#[test]
fn landy_doubler_rebids_ladders_the_dying_auction() {
    let arm = landy_rebids_arm();
    let hearts = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        Call::Double,
        call(2, Strain::Hearts),
        Call::Pass,
        Call::Pass,
    ];
    // Four of their major is a penalty double against a pair who have shown
    // 4-4+ in the majors and then chosen this one.
    let (c, floored) = best_call_with(&arm, &hearts, "A54.KJ98.AQ3.J54");
    assert_eq!(c, Call::Double);
    assert!(!floored, "the ladder must come from the book");
    // 8-9 with their suit stopped invites; without a stopper it passes.
    assert_eq!(
        best_call_with(&arm, &hearts, "KQ5.KJ8.943.T543").0,
        call(2, Strain::Notrump)
    );
    assert_eq!(
        best_call_with(&arm, &hearts, "K54.982.Q83.J954").0,
        Call::Pass
    );
    // The natural minors — the only route for an 8-9 one-suiter, the wide
    // transfers above being game-forcing.  Clubs first when both.
    assert_eq!(
        best_call_with(&arm, &hearts, "K54.J98.83.KJ954").0,
        call(3, Strain::Clubs)
    );
    assert_eq!(
        best_call_with(&arm, &hearts, "K54.982.KQJ54.83").0,
        call(3, Strain::Diamonds)
    );

    // The spade leg is the same table one step up.
    let spades = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        Call::Double,
        call(2, Strain::Spades),
        Call::Pass,
        Call::Pass,
    ];
    assert_eq!(
        best_call_with(&arm, &spades, "KJ98.A54.AQ3.J54").0,
        Call::Double
    );
    assert_eq!(
        best_call_with(&arm, &spades, "KJ8.KQ5.943.T543").0,
        call(2, Strain::Notrump)
    );

    // And the escape leg: their artificial `2♦` pulled to a major by the
    // overcaller, which is what happens to it 79.4% of the time.
    let escape = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        Call::Double,
        call(2, Strain::Diamonds),
        Call::Pass,
        call(2, Strain::Hearts),
    ];
    assert_eq!(
        best_call_with(&arm, &escape, "A54.KJ98.AQ3.J54").0,
        Call::Double
    );

    // Opener's three answers: accept the invitation from the top, the
    // quantitative slam from the very top, and sit for the penalty double.
    let invited = [hearts.as_slice(), &[call(2, Strain::Notrump), Call::Pass]].concat();
    assert_eq!(
        best_call_with(&arm, &invited, "AQ54.A65.KQ4.Q83").0,
        call(3, Strain::Notrump)
    );
    assert_eq!(
        best_call_with(&arm, &invited, "AQ54.A65.KQ4.983").0,
        Call::Pass
    );
    let quantitative = [hearts.as_slice(), &[call(4, Strain::Notrump), Call::Pass]].concat();
    assert_eq!(
        best_call_with(&arm, &quantitative, "AQ54.AK5.KQ4.J83").0,
        call(6, Strain::Notrump)
    );
    let repeated = [hearts.as_slice(), &[Call::Double, Call::Pass]].concat();
    let (c, floored) = best_call_with(&arm, &repeated, "AQ54.A65.KQ4.Q83");
    assert_eq!(c, Call::Pass, "the repeated double is penalty; opener sits");
    assert!(!floored, "and the sit is authored, not the floor's");

    // The shipped default is `px` (2026-08-29) plus §N1-lia's cells
    // (2026-08-30): the penalty `X` on four-plus of their major and the
    // exactly-three cells below it, no catch-all.
    let mut shipped = Agreements::default();
    shipped.decision.their.two_clubs_landy = true;
    let (c, floored) = best_call_with(&shipped, &hearts, "A54.KJ98.AQ3.J54");
    assert_eq!(c, Call::Double, "px's penalty X is the shipped default");
    assert!(!floored, "and it is authored, not the floor's");

    // Three trumps to one top honor doubles from the small cell — §N1-lia
    // package A (2026-08-30) deleted the shadowing catch-all and re-bought
    // exactly-three trumps cell by cell, all under the one re-worded
    // `comp:landy-penalty` claim.
    let (c, floored) = best_call_with(&shipped, &hearts, "A543.KJ9.AQ3.J54");
    assert_eq!(c, Call::Double, "three trumps doubles from the small cell");
    assert!(!floored, "the cell is book, not the floor");

    // Off (`--no-ns-landy-doubler-px`) leaves the whole seat to the floor.
    let mut off = Agreements::default();
    off.decision.their.two_clubs_landy = true;
    off.competition.landy_doubler_px = false;
    let (c, floored) = best_call_with(&off, &hearts, "A54.KJ98.AQ3.J54");
    assert!(floored, "the off arm keeps the floor-owned seat (got {c})");
}

/// The polarity rule, stated as the asymmetry it is: the **same hand** doubles
/// for penalty after our own `X`, and does whatever the floor does after our
/// `P`
///
/// Nothing mechanises this split.  `penalty_x_reading_with_profile` — the
/// reader behind `penalty_latch` — requires *their* 1NT opening and returns
/// `None` at both of these auctions, so no latch converts anything here; the
/// authored node is the entire difference.  Assert it directly, because the
/// two branches look identical from responder's hand.
#[test]
fn landy_doubler_rebid_inverts_only_after_our_own_double() {
    let arm = landy_rebids_arm();
    let hand = "A54.KJ98.AQ3.J54";
    let doubled = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        Call::Double,
        call(2, Strain::Hearts),
        Call::Pass,
        Call::Pass,
    ];
    let passed = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        Call::Pass,
        call(2, Strain::Hearts),
        Call::Pass,
        Call::Pass,
    ];

    let (after_x, floored_x) = best_call_with(&arm, &doubled, hand);
    assert_eq!(
        after_x,
        Call::Double,
        "after our own X the rebid is penalty"
    );
    assert!(!floored_x, "and it comes from the authored node");

    let (_, floored_p) = best_call_with(&arm, &passed, hand);
    assert!(
        floored_p,
        "after our pass the seat is still the floor's takeout ladder",
    );
}

/// The penalty double is `X`-after-`X`, so its alert has to publish **length**
/// in their major — an unalerted second double reads as the takeout this lane's
/// polarity rule gives to the *pass* branch instead (`docs/pdi.md`).
#[test]
fn landy_doubler_rebid_alerts_publish_the_trump_length() {
    use crate::bidding::inference::{Inferences, Relative};
    use contract_bridge::Suit;
    use contract_bridge::auction::RelativeVulnerability;

    // Two scopes.  `All` (the default since 2026-08-16) reads the rule's own
    // `len(major, 4..)` back through the ordinary projection, so it would pass
    // even with the alert dropped; `Alerted` decodes alerted calls *only*, so
    // it is the arm that actually guards `LANDY_PENALTY`'s presence.  The
    // package invariant cannot: `unalerted_artificial` skips `Double` rules in
    // row-package fallbacks on purpose (the node key cannot witness which
    // strain a suffix-guarded double doubles).
    let read_arm = |mut arm: Agreements, scope, calls: &[Call]| {
        arm.decision.reading.scope = scope;
        let partnership = crate::bidding::american::american(&arm).bind();
        Inferences::read(&partnership.prefixed_context(RelativeVulnerability::NONE, calls))
    };
    let read_with = |scope, calls: &[Call]| read_arm(landy_rebids_arm(), scope, calls);
    let read = |calls: &[Call]| read_with(crate::bidding::inference::ReadingScope::All, calls);
    let after = |last: Call| {
        [
            call(1, Strain::Notrump),
            call(2, Strain::Clubs),
            Call::Double,
            call(2, Strain::Hearts),
            Call::Pass,
            Call::Pass,
            last,
            Call::Pass,
        ]
    };

    let penalty = read(&after(Call::Double));
    let partner = penalty.get(Relative::Partner);
    assert_eq!(
        partner.length(Suit::Hearts).min,
        4,
        "the repeated double shows four of their major",
    );

    // And the invitation below it denies exactly that, by the weight ordering.
    let invite = read(&after(call(2, Strain::Notrump)));
    assert!(
        invite.get(Relative::Partner).length(Suit::Hearts).max <= 3,
        "the `2NT` invitation denies the double it declined (got {:?})",
        invite.get(Relative::Partner).length(Suit::Hearts),
    );

    // Under `Alerted` the length survives only because the double carries
    // `LANDY_PENALTY`.  Drop the alert and this is the assertion that fails.
    let alerted_only = read_with(
        crate::bidding::inference::ReadingScope::Alerted,
        &after(Call::Double),
    );
    assert_eq!(
        alerted_only.get(Relative::Partner).length(Suit::Hearts).min,
        4,
        "the alert is what publishes the trump length to an alert-only reader",
    );

    // The `X` is the one rung the §N1l flip's two smaller arms keep, so the
    // alert has to survive into both of them — a rung set is not allowed to
    // change what a call means.
    for (name, arm) in [("px", landy_px_arm()), ("white", landy_white_arm())] {
        let read = read_arm(
            arm,
            crate::bidding::inference::ReadingScope::Alerted,
            &after(Call::Double),
        );
        assert_eq!(
            read.get(Relative::Partner).length(Suit::Hearts).min,
            4,
            "{name}'s penalty X publishes the trump length too",
        );
    }

    // §N1m shares the slug one seat earlier, and the claim is the same: four
    // of the major their advance named.  `artificial_calls_are_alerted` cannot
    // see this double either, for the same reason, so this is its only guard.
    let opener_seat = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        Call::Double,
        call(2, Strain::Hearts),
        Call::Double,
        Call::Pass,
    ];
    for scope in [
        crate::bidding::inference::ReadingScope::All,
        crate::bidding::inference::ReadingScope::Alerted,
    ] {
        let read = read_arm(landy_opener_arm(true), scope, &opener_seat);
        assert_eq!(
            read.get(Relative::Partner).length(Suit::Hearts).min,
            4,
            "opener's penalty X publishes the trump length under {scope:?}",
        );
    }
}

/// §N1-lia's arm: their `2♣` disclosed as Landy, the lia ladder on
fn landy_lia_arm() -> Agreements {
    let mut arm = Agreements::default();
    arm.decision.their.two_clubs_landy = true;
    arm.competition.defense_2c_landy_lia = true;
    arm
}

/// §N1-lia package A's arms: the catch-all deleted, then the three-card cells
fn landy_cells_arm(honors: bool, small: bool) -> Agreements {
    let mut arm = Agreements::default();
    arm.decision.their.two_clubs_landy = true;
    arm.competition.landy_doubler_catchall = false;
    arm.competition.landy_doubler_three_honors = honors;
    arm.competition.landy_doubler_three_small = small;
    arm
}

/// §N1-lia package C's arm: the jam riding South African Texas
fn landy_texas_arm() -> Agreements {
    let mut arm = Agreements::default();
    arm.decision.their.two_clubs_landy = true;
    arm.competition.landy_texas = true;
    arm
}

/// §N1-lia's direct seat, as refined on the lia2 forensic: six-card minors,
/// a values `X` that keeps the two-plus-majors hand, a two-band takeout under
/// it, and a diamond sign-off re-gated to excessive length
///
/// `competition.defense_2c_landy_lia`, default off (package B, A/B owed).
/// This is Lia's ladder as re-probed on 2026-09-01 — `2♥` UNBAL both minors,
/// `2♠`/`2NT` six-card minors invitational or better, `3♣`/`3♦` six-card
/// sign-offs — with the rung *order* re-cut on what her first build measured:
/// the club leg won (+0.0126/bd NV) and the diamond leg lost (−0.0201), and
/// the arm's two worst cells were both a weak diamond sign-off against the
/// base arm's wide transfer.
#[test]
fn landy_lia_re_rungs_the_minor_ladder() {
    let direct = [call(1, Strain::Notrump), call(2, Strain::Clubs)];

    // The minors split on strength at six cards: the invitational band and
    // everything above bid the low rung, the bust bids its suit one step
    // higher.
    let (c, floored) = bid_landy_lia(&direct, "K32.32.43.KQ5432");
    assert_eq!(c, call(2, Strain::Spades), "an invitational six rides 2♠");
    assert!(!floored, "the rung must come from the book");
    assert_eq!(
        bid_landy_lia(&direct, "A2.32.A32.KQJ432").0,
        call(2, Strain::Spades),
        "and so does the game force — the rung is uncapped",
    );
    let (c, floored) = bid_landy_lia(&direct, "432.32.43.KJ5432");
    assert_eq!(c, call(3, Strain::Clubs), "the bust signs off one step up");
    assert!(!floored, "the sign-off is authored too");
    assert_eq!(
        bid_landy_lia(&direct, "K32.32.KQJ543.32").0,
        call(2, Strain::Notrump),
        "the diamond rung mirrors the club one",
    );

    // Exactly five is not a rung at either end — Lia wants six, and package
    // B's forensic priced the five-card weak leg at −0.803 IMPs/fired red.
    assert_eq!(
        bid_landy_lia(&direct, "432.32.432.KJ543").0,
        Call::Pass,
        "exactly five clubs and a bust passes",
    );

    // **The values `X` keeps the two-plus-majors hand.**  Both minors and a
    // doubleton in each of their suits is defense, and with the takeout one
    // weight below the double it is the double that takes it — the split the
    // lia2 forensic priced at +1.854 plain / −1.305 PD IMPs per fired on
    // 8,113 NV boards, plain for the takeout and PD for the double.
    let (c, floored) = bid_landy_lia(&direct, "43.32.AQ32.Q8432");
    assert_eq!(c, Call::Double, "both minors with 2-2 majors doubles");
    assert!(!floored, "the double must come from the book");
    assert_eq!(
        bid_landy_lia(&direct, "A43.Q32.QJ32.432").0,
        Call::Double,
        "and the double takes no minor length at all",
    );

    // …so what reaches the takeout at strength is the hand with a short
    // major, and below it the weak band picks up the 5-4 minor hand no other
    // rung reaches: too short of diamonds for the escape, too short of clubs
    // for `3♣`.
    let (c, floored) = bid_landy_lia(&direct, "3.432.AQ32.Q8432");
    assert_eq!(c, call(2, Strain::Hearts), "a short major takes out");
    assert!(!floored, "the takeout is authored");
    let (c, floored) = bid_landy_lia(&direct, "32.32.Q432.KJ543");
    assert_eq!(c, call(2, Strain::Hearts), "and so does the weak 5-4 band");
    assert!(!floored, "the weak band is authored too");

    // Lia's shape contains the splinters', so the weights arbitrate and the
    // splinter — the more descriptive call — wins at game-forcing strength.
    assert_eq!(
        bid_landy_lia(&direct, "32.2.AQ32.KQ543").0,
        call(3, Strain::Hearts),
        "a game force with the singleton splinters instead",
    );
    // The 2=3=4=4 merge the first build let in still re-routes to the game,
    // now by the double's own shape term rather than by the takeout's.
    let (c, floored) = bid_landy_lia(&direct, "32.432.AQ32.KQ32");
    assert_eq!(
        c,
        call(3, Strain::Notrump),
        "the flat 12-count bids the game"
    );
    assert!(!floored, "and the re-route is authored, not the floor's");

    // **The diamond ladder, re-cut.**  `3♦` wants *excessive* diamonds —
    // seven, or six with two of the top three — because the lia2 arm's two
    // worst cells were both a merely-long sign-off against the base arm's
    // wide transfer (`3♣ → 2♦` −36,875 plain NV, `3♣ → 3♦` −36,119).  The
    // escape takes everything else it can reach, its ceiling raised to eight
    // HCP for exactly that.
    assert_eq!(
        bid_landy_lia(&direct, "32.432.AJ7654.32").0,
        call(2, Strain::Diamonds),
        "a merely-long six now escapes rather than signing off at the three",
    );
    let (c, floored) = bid_landy_lia(&direct, "32.432.KQ7654.32");
    assert_eq!(c, call(3, Strain::Diamonds), "two top honors is excessive");
    assert!(!floored, "the re-gated sign-off is authored");
    let (c, floored) = bid_landy_lia(&direct, "3.432.J987654.32");
    assert_eq!(
        c,
        call(3, Strain::Diamonds),
        "and so is a seventh diamond, below the escape's own five-HCP floor",
    );
    assert!(!floored, "the starved band still has its rung");
    // The band between them — six thin diamonds under the escape's floor —
    // is the re-gate's deliberate residue, and it passes.
    assert_eq!(
        bid_landy_lia(&direct, "32.432.QJ7654.32").0,
        Call::Pass,
        "six thin diamonds and three HCP has no rung",
    );
}

/// §N1-lia: the contested surface, restricted to the rungs that promise
/// something, with the residue reaching the floor by rejection
///
/// The 2026-09-01 build authored both seats over *every* rung and the lia2
/// A/B convicted half of that: over the rungs that promise nothing, the
/// authored `Pass`@0 was selling out to a floor that was competing correctly
/// — `1NT (2♣) 2♦ (2♥|2♠) -` alone cost −22,119 plain IMPs NV over 14,717
/// boards.  Those registrations are gone, and because the seats that remain
/// have no catch-all either, they are exact `Pattern::node`s: only an exact
/// node's rejection reaches the floor (package A's finding).
#[test]
fn landy_lia_authors_the_contested_surface() {
    let arm = landy_lia_arm();
    let nt = call(1, Strain::Notrump);
    let landy = call(2, Strain::Clubs);

    // Opener over their raise of the invitational rung: four of their major
    // is the double the oracle measured one seat over, and `3NT` is the
    // accept that does not vanish because they competed.
    let jammed = [nt, landy, call(2, Strain::Spades), call(3, Strain::Spades)];
    let (c, floored) = best_call_with(&arm, &jammed, "AQ42.KJ9.KQ6.T83");
    assert_eq!(c, Call::Double, "four of their major: take the money");
    assert!(!floored, "and the double is authored, not the floor's push");
    let (c, floored) = best_call_with(&arm, &jammed, "AK4.KQ4.A95.K632");
    assert_eq!(c, call(3, Strain::Notrump), "a maximum still accepts");
    assert!(!floored, "the accept is authored");
    // …and everything else **falls through**.  The table has three narrow
    // rungs and no catch-all, so a minimum with a doubleton in their suit is
    // the floor's decision, not an authored sell-out.
    let (_, floored) = best_call_with(&arm, &jammed, "A2.KJ94.KQ64.T83");
    assert!(floored, "the residue reaches the floor by rejection");

    // Over the six-card sign-off and over the escape, the whole seat is the
    // floor's — the registrations the forensic convicted.
    let signed = [nt, landy, call(3, Strain::Clubs), call(3, Strain::Spades)];
    let (_, floored) = best_call_with(&arm, &signed, "AQ42.KJ9.KQ6.T83");
    assert!(floored, "the weak sign-off's tail is no longer ours");
    let escaped = [
        nt,
        landy,
        call(2, Strain::Diamonds),
        call(2, Strain::Hearts),
    ];
    let (c, floored) = best_call_with(&arm, &escaped, "A2.KJ94.KQ64.T83");
    assert!(
        floored,
        "and neither is the escape's — the floor competes there (got {c})",
    );

    // The diamond rung keeps one rung the club rung never can: the
    // completion, while their entry has left it cheap enough to be legal.
    // `2NT (3♣)` is the only node in the package where it fires.
    let cheap = [nt, landy, call(2, Strain::Notrump), call(3, Strain::Clubs)];
    let (c, floored) = best_call_with(&arm, &cheap, "A54.KQ42.A95.J32");
    assert_eq!(
        c,
        call(3, Strain::Diamonds),
        "opener completes while it can"
    );
    assert!(!floored, "the completion rung is authored");
    // …and so is the seat it creates.  Responder is uncapped here, so leaving
    // it to the floor strands the top of the band — probed, the floor is sound
    // on strength but bids a phantom `4♥` on ~8% of the band, heart voids
    // included, and opener then answers it with `4♠` on every hand.
    let took = [cheap.as_slice(), &[call(3, Strain::Diamonds), Call::Pass]].concat();
    let (c, floored) = best_call_with(&arm, &took, "KQ5.KJ7.AJT964.8");
    assert_eq!(
        c,
        call(3, Strain::Notrump),
        "both majors stopped is still the game"
    );
    assert!(!floored, "responder captains over the completion too");
    let (c, floored) = best_call_with(&arm, &took, "K5.7.AJT9642.Q83");
    assert_eq!(
        c,
        call(4, Strain::Diamonds),
        "and the stopperless game force keeps its forcing rung"
    );
    assert!(!floored);
    let (c, floored) = best_call_with(&arm, &took, "952.J7.QJ8642.83");
    assert_eq!(c, Call::Pass, "the invitational hand defends");
    assert!(!floored);
    let forced = [took.as_slice(), &[call(4, Strain::Diamonds), Call::Pass]].concat();
    let (c, floored) = best_call_with(&arm, &forced, "A54.KQ42.A95.J32");
    assert_eq!(c, Call::Pass, "opener sits for the game force");
    assert!(!floored, "the §N1o sit rail rides this seat too");
    // Their double of the completion takes no room, so the same table answers.
    let doubled_take = [cheap.as_slice(), &[call(3, Strain::Diamonds), Call::Double]].concat();
    let (c, floored) = best_call_with(&arm, &doubled_take, "KQ5.KJ7.AJT964.8");
    assert_eq!(c, call(3, Strain::Notrump), "the (X) tail answers verbatim");
    assert!(!floored);

    // Responder is the captain: the game force always has a call, and the
    // invitational hand defends.
    let entered = [
        nt,
        landy,
        call(2, Strain::Spades),
        Call::Pass,
        call(3, Strain::Clubs),
        call(3, Strain::Hearts),
    ];
    let (c, floored) = best_call_with(&arm, &entered, "KQ5.KJ7.84.AJT96");
    assert_eq!(
        c,
        call(3, Strain::Notrump),
        "both majors stopped is the game"
    );
    assert!(!floored, "responder's seat must come from the book");
    assert_eq!(
        best_call_with(&arm, &entered, "KQ5.7.K84.AJT962").0,
        call(4, Strain::Clubs),
        "and a stopperless game force still has a forcing rung",
    );
    assert_eq!(
        best_call_with(&arm, &entered, "952.7.J843.QT962").0,
        Call::Pass,
        "the invitational hand defends",
    );
    assert_eq!(
        best_call_with(&arm, &entered, "5.KJ98.K84.AJT96").0,
        Call::Double,
        "no spade stopper and four of their major: take the money",
    );

    // Their double of opener's super-accept must not delete the retreat the
    // undoubled table offers one call earlier.
    let doubled = [
        nt,
        landy,
        call(2, Strain::Spades),
        Call::Pass,
        call(2, Strain::Notrump),
        Call::Double,
    ];
    let (c, floored) = best_call_with(&arm, &doubled, "J5.73.862.KQ9743");
    assert_eq!(
        c,
        call(3, Strain::Clubs),
        "the invitational hand still runs to its suit"
    );
    assert!(!floored, "the retreat is authored under the double too");

    // Their **balancing double** after responder passed opener's completion.
    let balanced = [
        nt,
        landy,
        call(2, Strain::Spades),
        Call::Pass,
        call(3, Strain::Clubs),
        Call::Pass,
        Call::Pass,
        Call::Double,
    ];
    let (c, floored) = best_call_with(&arm, &balanced, "AK4.KQ4.A95.K632");
    assert_eq!(c, call(3, Strain::Notrump), "opener can still accept");
    assert!(!floored, "the balancing arm is authored");
    let (_, floored) = best_call_with(&arm, &balanced, "A2.KJ94.KQ64.T83");
    assert!(floored, "and a minimum leaves the decision to the floor");
}

/// §N1-lia's minor rungs: opener super-accepts, accepts at `3NT`, or
/// completes — the **Max-break+** table that replaced the by-length answer
///
/// Length told responder which partscore to pick and never told it whether
/// this was a game, which is the one question an invitational rung asks; and
/// because responder declared its own suit, the length table also gave back
/// the right-siding the N1j transfer had (the lia2 arm's
/// same-contract-other-seat bucket, 26,664 NV boards at −0.0014/bd).  Here
/// the completion is opener's minimum default, so opener declares on the
/// common branch, the super-accept is the maximum with a nine-card fit, and
/// `3NT` is the maximum without one.  Responder then places — the `4m` slam
/// try re-hangs on every leg including the acceptance, which
/// `docs/minor-transfer-slam.md` requires of an uncapped rung.
#[test]
fn landy_lia_answers_the_minor_rungs_by_max_break() {
    let arm = landy_lia_arm();
    let clubs = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Spades),
        Call::Pass,
    ];

    // A maximum with three-card support super-accepts, and it outranks the
    // `3NT` accept: with a nine-card fit responder is the seat that knows
    // whether the game is notrump or five of a minor.
    let (c, floored) = best_call_with(&arm, &clubs, "A54.KQ4.A954.K32");
    assert_eq!(
        c,
        call(2, Strain::Notrump),
        "a maximum with support super-accepts"
    );
    assert!(!floored, "the super-accept must come from the book");
    let (c, floored) = best_call_with(&arm, &clubs, "AK54.KQ4.A954.32");
    assert_eq!(
        c,
        call(3, Strain::Notrump),
        "a maximum without support bids the game"
    );
    assert!(!floored, "the acceptance must come from the book");
    let (c, floored) = best_call_with(&arm, &clubs, "A54.KQ4.A954.J32");
    assert_eq!(c, call(3, Strain::Clubs), "a minimum completes");
    assert!(!floored, "the completion is the finite catch-all");
    assert_eq!(
        best_call_with(&arm, &clubs, "A54.KQ42.A954.J3").0,
        call(3, Strain::Clubs),
        "and completes on a doubleton too — the minimum has nothing to say",
    );

    // The `4m` above the acceptance, and its answer: the rung the minor
    // transfer rule owes, because an unauthored `4m` reads as nothing and the
    // floor's keycard ask is gated on an undisturbed auction.
    let accepted = [clubs.as_slice(), &[call(3, Strain::Notrump), Call::Pass]].concat();
    let (c, floored) = best_call_with(&arm, &accepted, "A2.K2.A2.AQJ7432");
    assert_eq!(
        c,
        call(4, Strain::Clubs),
        "the slam hand moves past the game"
    );
    assert!(!floored, "and the move is authored above the acceptance");
    let tried_high = [accepted.as_slice(), &[call(4, Strain::Clubs), Call::Pass]].concat();
    assert_eq!(
        best_call_with(&arm, &tried_high, "AK4.KQ42.K95.A32").0,
        call(4, Strain::Notrump),
        "and a maximum keycards over it",
    );

    let diamonds = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Notrump),
        Call::Pass,
    ];
    assert_eq!(
        best_call_with(&arm, &diamonds, "A54.KQ4.A954.K32").0,
        call(3, Strain::Clubs),
        "the diamond leg's super-accept is 3♣, one step below its completion",
    );
    assert_eq!(
        best_call_with(&arm, &diamonds, "A54.KQ4.A954.J32").0,
        call(3, Strain::Diamonds),
        "and its completion puts opener in responder's diamonds",
    );

    // Over the super-accept responder places: the retreat to three of the
    // minor is the finite catch-all (passing the diamond leg's `3♣` would
    // leave a six-one fit on the table), and the `3NT` gate drops to nine
    // because opener has published a maximum.
    let broken = [clubs.as_slice(), &[call(2, Strain::Notrump), Call::Pass]].concat();
    let (c, floored) = best_call_with(&arm, &broken, "K42.32.43.KJ5432");
    assert_eq!(c, call(3, Strain::Clubs), "eight-ish retreats to the fit");
    assert!(!floored, "the retreat is the finite rung");
    let retreated = [broken.as_slice(), &[call(3, Strain::Clubs), Call::Pass]].concat();
    let (c, floored) = best_call_with(&arm, &retreated, "AK4.KQ42.A95.K32");
    assert_eq!(c, Call::Pass, "opener sits for the retreat");
    assert!(!floored, "and the sit is authored, not the floor's");
    assert_eq!(
        best_call_with(&arm, &broken, "KQ5.KJ7.84.AJT96").0,
        call(3, Strain::Notrump),
        "nine opposite a declared maximum is the game",
    );
    assert_eq!(
        best_call_with(&arm, &broken, "A2.K2.A2.AQJ7432").0,
        call(4, Strain::Clubs),
        "and the source of tricks still starts the slam try",
    );

    // Over the completion responder rebids off the transfer table verbatim:
    // pass with the invitation judged, cue for a stopper, or bid the game.
    let completed = [clubs.as_slice(), &[call(3, Strain::Clubs), Call::Pass]].concat();
    let (c, floored) = best_call_with(&arm, &completed, "432.32.43.KJ5432");
    assert_eq!(c, Call::Pass, "opener's minimum is the invitation declined");
    assert!(!floored, "and the pass is the finite catch-all");
    assert_eq!(
        best_call_with(&arm, &completed, "A2.32.A32.KQJ432").0,
        call(3, Strain::Spades),
        "the game force cues the stopper it holds",
    );
    assert_eq!(
        best_call_with(&arm, &completed, "KQ5.KJ7.84.AJT96").0,
        call(3, Strain::Notrump),
        "and both stoppers held is the game",
    );

    // The direct six-card sign-off is opener's to pass, not to answer: left
    // to the floor this seat completes the N1j gadget the natural `3m`
    // replaced, a phantom `3♦` on every probed hand.
    let direct_signoff = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(3, Strain::Clubs),
        Call::Pass,
    ];
    let (c, floored) = best_call_with(&arm, &direct_signoff, "AK4.KQ42.A95.K32");
    assert_eq!(c, Call::Pass, "even a maximum passes the sign-off");
    assert!(!floored, "the sit is authored, not a phantom completion");
}

/// §N1-lia's takeout: the answer priority reverses, the invitational band
/// adds an acceptance on top and a pass at the bottom, and the weak band
/// adds a pull at the very bottom
///
/// Opener offers a four-card minor *before* notrump (the 4-4 fit is the
/// takeout's point), `2NT` claims the spade stopper specifically, and `2♠`
/// denies both (asking).  Responder resolves hearts with the reused `3♥` cue.
/// Lia's takeout is 8+ rather than a game force, so `3NT` sits above the
/// whole priority as the maximum's acceptance, and responder's placements
/// gain the `Pass` a game force never needed.
///
/// The refinement adds a second, **weak** band at 4-7 — five-plus clubs and
/// exactly four diamonds — and one rung answers it: `3♣`@60 pulls opener's
/// `2NT`, which denied a four-card minor and is therefore facing a five-two
/// club fit with no values.  Opener sits for the pull.
#[test]
fn landy_lia_reverses_the_takeout_answer() {
    let arm = landy_lia_arm();
    let takeout = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        Call::Pass,
    ];
    // A four-card minor now outranks the stopper answer — the reversal.
    let (c, floored) = best_call_with(&arm, &takeout, "A54.K42.A95.KJ32");
    assert_eq!(c, call(3, Strain::Clubs), "the minor comes before notrump");
    assert!(!floored);
    assert_eq!(
        best_call_with(&arm, &takeout, "A54.KQ42.A95.J32").0,
        call(2, Strain::Notrump),
        "minor-less with the spade stopper answers 2NT",
    );
    // …and above both, the acceptance: the same hand with a maximum is worth
    // the game opposite a takeout that has promised eight.
    let (c, floored) = best_call_with(&arm, &takeout, "A54.K42.A95.KQ32");
    assert_eq!(c, call(3, Strain::Notrump), "a maximum accepts instead");
    assert!(!floored, "the acceptance is authored, not the floor's");
    let (c, floored) = best_call_with(&arm, &takeout, "543.AKQ2.A95.K32");
    assert_eq!(c, call(2, Strain::Spades), "neither: the 2♠ ask");
    assert!(!floored, "the ask is authored, not the floor's");

    // Over the ask, responder needs its own spade stopper for notrump; with
    // it but no heart stopper, the cue asks opener for hearts, and opener
    // answers the game holding it.
    let asked = [takeout.as_slice(), &[call(2, Strain::Spades), Call::Pass]].concat();
    assert_eq!(
        best_call_with(&arm, &asked, "A2.K2.AQ32.Q432").0,
        call(3, Strain::Notrump),
        "both stoppers held: bid the game",
    );
    assert_eq!(
        best_call_with(&arm, &asked, "A2.32.AQ32.KQ32").0,
        call(3, Strain::Hearts),
        "spades only: cue for the heart stopper",
    );
    assert_eq!(
        best_call_with(&arm, &asked, "32.A2.AQ32.KQ432").0,
        call(3, Strain::Clubs),
        "no spade stopper anywhere: land in the minor fit at the three level",
    );
    let cued = [asked.as_slice(), &[call(3, Strain::Hearts), Call::Pass]].concat();
    assert_eq!(
        best_call_with(&arm, &cued, "543.AKQ2.A95.K32").0,
        call(3, Strain::Notrump),
        "opener supplies the heart stopper",
    );

    // Over the 2NT answer the live cue flips to hearts — opener's notrump
    // claimed spades, and nothing in lia's structure ever promises hearts.
    let shown = [takeout.as_slice(), &[call(2, Strain::Notrump), Call::Pass]].concat();
    assert_eq!(
        best_call_with(&arm, &shown, "A2.32.AQ32.KQ32").0,
        call(3, Strain::Hearts),
        "responder asks for the heart stopper over 2NT",
    );
    // …and the invitational hand passes it, which the game-forcing table
    // could not do: its `3NT`@100 catch-all forced 23 points to game.
    let (c, floored) = best_call_with(&arm, &shown, "32.43.QJ32.KJ32");
    assert_eq!(c, Call::Pass, "eight opposite a minimum stops in 2NT");
    assert!(!floored, "and the stop is authored");
    // The **weak** band does not sit it: opener denied a four-card minor, so
    // `2NT` is facing five-plus clubs opposite at most three.
    let (c, floored) = best_call_with(&arm, &shown, "32.32.Q432.KJ543");
    assert_eq!(
        c,
        call(3, Strain::Clubs),
        "the weak band pulls to its clubs"
    );
    assert!(!floored, "the pull is authored");
    let pulled = [shown.as_slice(), &[call(3, Strain::Clubs), Call::Pass]].concat();
    let (c, floored) = best_call_with(&arm, &pulled, "A54.KQ42.A95.J32");
    assert_eq!(c, Call::Pass, "and opener sits for it");
    assert!(!floored, "unauthored the floor bids a phantom 3♦ here");

    // Opener's minor pick is likewise passable now.
    let picked = [takeout.as_slice(), &[call(3, Strain::Clubs), Call::Pass]].concat();
    let (c, floored) = best_call_with(&arm, &picked, "32.43.QJ32.KJ32");
    assert_eq!(c, Call::Pass, "the invitational hand has its contract");
    assert!(!floored, "the pass is the finite catch-all, not the floor");
    assert_eq!(
        best_call_with(&arm, &picked, "A2.K3.QJ32.KJ32").0,
        call(3, Strain::Notrump),
        "game values with both majors held still bid it",
    );
}

/// §N1-lia's two-band takeout takes no contested table: the compressed
/// ladder's Pass was safe "because responder's game force guarantees another
/// turn", and the weak band broke the premise — its four-count never bids
/// again, so the `Pass`@0 there is the sell-out class the lia2 A/B convicted
/// and the free notrump-on-a-stopper is a game bid opposite nothing.  The
/// seat is the floor's, like the weak rungs' contested tails; the splinters
/// still promise `points(10..)` and keep the ladder.
#[test]
fn landy_lia_two_band_takeout_contested_seat_is_the_floors() {
    let arm = landy_lia_arm();
    let takeout = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
    ];
    for raise in [
        call(2, Strain::Spades),
        call(3, Strain::Hearts),
        call(3, Strain::Spades),
    ] {
        let contested = [takeout.as_slice(), &[raise]].concat();
        // The old table's 2NT/3NT rung fired on exactly this hand (a bare
        // stopper in the raised suit) opposite a possible four-count.
        let (_, floored) = best_call_with(&arm, &contested, "A54.KQ42.A95.J32");
        assert!(floored, "opener's seat over their raise is the floor's");
    }

    // The splinter's contested seat keeps the compressed ladder: responder is
    // game-forcing, so its doctrine holds.
    let splintered = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(3, Strain::Hearts),
        call(3, Strain::Spades),
    ];
    let (c, floored) = best_call_with(&arm, &splintered, "A54.KQ42.A95.J32");
    assert_eq!(
        c,
        call(3, Strain::Notrump),
        "the heart stopper answers notrump over their raise of a splinter"
    );
    assert!(
        !floored,
        "the splinter's contested ladder is still authored"
    );
}

/// §N1-lia package A: the catch-all knob and the three-card cells
///
/// `landy_doubler_catchall=false` un-shadows the floor below the rungs (the
/// measured −14,171-IMP suppression); the two cells then buy exactly-three
/// trumps back by top-honor class, each under the re-worded
/// `comp:landy-penalty` tag.
#[test]
fn landy_doubler_cells_split_three_trumps() {
    let seat = landy_doubler_seat();

    // Catch-all deleted, no cells: four trumps still double from the book,
    // three or fewer fall through to the floor the catch-all suppressed.
    let nocatch = landy_cells_arm(false, false);
    let (c, floored) = best_call_with(&nocatch, &seat, "A54.KJ98.AQ3.J54");
    assert_eq!(c, Call::Double, "the four-trump penalty X is untouched");
    assert!(!floored);
    let (c, floored) = best_call_with(&nocatch, &seat, "A54.KJ9.AQ3.J543");
    assert!(
        floored,
        "three trumps now reach the floor (got {c}, floored={floored})"
    );
    let (_, floored) = best_call_with(&nocatch, &seat, "A54.98.AQ32.KJ54");
    assert!(floored, "a doubleton reaches the floor in every arm");

    // The honors cell: two of the top three re-buys the double; one does not.
    let honors = landy_cells_arm(true, false);
    let (c, floored) = best_call_with(&honors, &seat, "A54.KQ9.AQ3.J543");
    assert_eq!(c, Call::Double, "KQx doubles under the honors cell");
    assert!(!floored);
    let (_, floored) = best_call_with(&honors, &seat, "A54.KJ9.AQ3.J543");
    assert!(floored, "a single top honor stays the floor's");

    // The small cell on top: zero-or-one top honor doubles too.
    let cells = landy_cells_arm(true, true);
    let (c, floored) = best_call_with(&cells, &seat, "A54.982.AQ3.KJ54");
    assert_eq!(c, Call::Double, "three small doubles under the small cell");
    assert!(!floored);
    let (c, _) = best_call_with(&cells, &seat, "A54.KJ9.AQ3.J543");
    assert_eq!(c, Call::Double, "one top honor is the small cell's too");

    // The shipped default (2026-08-30) is the full ladder: catch-all gone,
    // both cells on — the same hand doubles with no knob touched.
    let mut shipped = Agreements::default();
    shipped.decision.their.two_clubs_landy = true;
    let (c, floored) = best_call_with(&shipped, &seat, "A54.KJ9.AQ3.J543");
    assert_eq!(c, Call::Double, "the default ships the small cell");
    assert!(!floored);
    let (_, floored) = best_call_with(&shipped, &seat, "A54.98.AQ32.KJ54");
    assert!(floored, "a doubleton still reaches the floor by default");
}

/// §N1-lia package C: the jam rides South African Texas, the direct major is
/// the slam try, and 16+ drives keycard above the completion
#[test]
fn landy_texas_reroutes_the_four_level() {
    let arm = landy_texas_arm();
    let direct = [call(1, Strain::Notrump), call(2, Strain::Clubs)];

    // The jam hand transfers so opener declares; the pre-C arm jammed 4♠ from
    // responder's side, which is the +0.6…+0.7 IMPs/fired this package bought.
    let jam_hand = "AQJ543.32.432.A2";
    let mut pre_c = Agreements::default();
    pre_c.decision.their.two_clubs_landy = true;
    pre_c.competition.landy_texas = false;
    assert_eq!(
        best_call_with(&pre_c, &direct, jam_hand).0,
        call(4, Strain::Spades),
        "the direct jam declares from the wrong side",
    );
    let (c, floored) = best_call_with(&arm, &direct, jam_hand);
    assert_eq!(
        c,
        call(4, Strain::Diamonds),
        "under Texas the jam transfers"
    );
    assert!(!floored);

    // Fifteen takes the freed direct slam try; sixteen-plus transfers and
    // will drive its own keycard.  (Both hands leave hearts unstopped — the
    // gated `3NT`@180 outranks the whole four-level family, as it always has.)
    assert_eq!(
        best_call_with(&arm, &direct, "AQJ543.32.A32.A2").0,
        call(4, Strain::Spades),
        "the 15-count invites with the direct call",
    );
    assert_eq!(
        best_call_with(&arm, &direct, "AKJ543.32.A32.A2").0,
        call(4, Strain::Diamonds),
        "sixteen-plus transfers instead",
    );

    // Opener completes the transfer, doubled or not.
    let transfer = [direct.as_slice(), &[call(4, Strain::Diamonds), Call::Pass]].concat();
    let (c, floored) = best_call_with(&arm, &transfer, "A54.KQ42.A95.K32");
    assert_eq!(c, call(4, Strain::Spades), "opener completes");
    assert!(!floored);
    let doubled = [
        direct.as_slice(),
        &[call(4, Strain::Diamonds), Call::Double],
    ]
    .concat();
    assert_eq!(
        best_call_with(&arm, &doubled, "A54.KQ42.A95.K32").0,
        call(4, Strain::Spades),
        "their double takes no room; the completion stands",
    );

    // Above the completion: the game hand sits by authorship (the learned
    // floor must not pull a completed transfer — §N1o's forensic), and the
    // 16+ hand drives keycard.
    let completed = [transfer.as_slice(), &[call(4, Strain::Spades), Call::Pass]].concat();
    let (c, floored) = best_call_with(&arm, &completed, jam_hand);
    assert_eq!(c, Call::Pass, "the game hand passes the completion");
    assert!(!floored, "and the sit is authored, not the floor's");
    let (c, floored) = best_call_with(&arm, &completed, "AKJ543.32.A32.A2");
    assert_eq!(c, call(4, Strain::Notrump), "sixteen-plus drives keycard");
    assert!(!floored);

    // The direct try is opener-decides: a maximum launches keycard, a
    // minimum signs off in the game.
    let tried = [direct.as_slice(), &[call(4, Strain::Spades), Call::Pass]].concat();
    assert_eq!(
        best_call_with(&arm, &tried, "AK4.KQ42.A95.K32").0,
        call(4, Strain::Notrump),
        "a maximum accepts the try with RKCB",
    );
    assert_eq!(
        best_call_with(&arm, &tried, "A54.KQ42.A95.K32").0,
        Call::Pass,
        "a minimum signs off",
    );
}

/// §N1-lia's rungs publish sound readings: the minor rungs their suit and
/// length bands, the takeout its minors, and the ask no phantom spade suit
#[test]
fn landy_lia_rungs_publish_their_shapes() {
    use crate::bidding::inference::{Inferences, Relative};
    use contract_bridge::Suit;
    use contract_bridge::auction::RelativeVulnerability;

    let partnership = crate::bidding::american::american(&landy_lia_arm()).bind();
    let read = |calls: &[Call]| {
        Inferences::read(&partnership.prefixed_context(RelativeVulnerability::NONE, calls))
    };
    let base = [call(1, Strain::Notrump), call(2, Strain::Clubs)];

    // The 2♠ rung is six-plus clubs, not spades.
    let clubs = read(&[base.as_slice(), &[call(2, Strain::Spades), Call::Pass]].concat());
    let partner = clubs.get(Relative::Partner);
    assert!(
        partner.length(Suit::Clubs).min >= 6,
        "2♠ publishes six-plus clubs (got {:?})",
        partner.length(Suit::Clubs),
    );
    assert_eq!(
        partner.length(Suit::Spades).min,
        0,
        "and floors no phantom spade suit",
    );

    // The 2NT rung is six-plus diamonds.
    let diamonds = read(&[base.as_slice(), &[call(2, Strain::Notrump), Call::Pass]].concat());
    assert!(
        diamonds.get(Relative::Partner).length(Suit::Diamonds).min >= 6,
        "2NT publishes six-plus diamonds (got {:?})",
        diamonds.get(Relative::Partner).length(Suit::Diamonds),
    );

    // Opener's super-accept publishes both halves of its claim — a maximum
    // and a three-card floor — and nothing about the notrump it is spelled
    // as.  That is the whole reason it is alerted: the natural walk would
    // read `2NT` here as a balanced sign-off.
    let broken = read(
        &[
            base.as_slice(),
            &[
                call(2, Strain::Spades),
                Call::Pass,
                call(2, Strain::Notrump),
                Call::Pass,
            ],
        ]
        .concat(),
    );
    let support = broken.get(Relative::Partner).length(Suit::Clubs);
    assert!(
        support.min >= 3,
        "the super-accept shows a three-card club floor (got {support:?})",
    );
    assert!(
        broken.get(Relative::Partner).strength.hcp.min >= 15,
        "and the maximum it rides on (got {:?})",
        broken.get(Relative::Partner).strength.hcp,
    );

    // The takeout publishes both minors; opener's 2♠ ask floors no spades.
    let takeout = read(&[base.as_slice(), &[call(2, Strain::Hearts), Call::Pass]].concat());
    let partner = takeout.get(Relative::Partner);
    assert!(
        partner.length(Suit::Clubs).min >= 4 && partner.length(Suit::Diamonds).min >= 4,
        "the takeout publishes four-four minors (got ♣{:?} ♦{:?})",
        partner.length(Suit::Clubs),
        partner.length(Suit::Diamonds),
    );
    // …and **no** major claim, which is the refinement: Lia states the takeout
    // as shape in the minors and nothing else, and the shortness that used to
    // be spelled here is now implied by rung order — the values `X` one
    // weight above holds the two-plus-majors hands.  Publishing a cap the
    // rule does not carry would be a phantom.
    assert!(
        partner.length(Suit::Hearts).max == 13 && partner.length(Suit::Spades).max == 13,
        "the takeout claims no major length (got ♥{:?} ♠{:?})",
        partner.length(Suit::Hearts),
        partner.length(Suit::Spades),
    );
    // The double is where the majors are claimed now.
    let values = read(&[base.as_slice(), &[Call::Double, Call::Pass]].concat());
    let partner = values.get(Relative::Partner);
    assert!(
        partner.length(Suit::Hearts).min >= 2 && partner.length(Suit::Spades).min >= 2,
        "the values double publishes two-plus in each of their suits \
         (got ♥{:?} ♠{:?})",
        partner.length(Suit::Hearts),
        partner.length(Suit::Spades),
    );
    let ask = read(
        &[
            base.as_slice(),
            &[
                call(2, Strain::Hearts),
                Call::Pass,
                call(2, Strain::Spades),
                Call::Pass,
            ],
        ]
        .concat(),
    );
    assert!(
        ask.get(Relative::Partner).length(Suit::Spades).min <= 2,
        "the alerted ask adds no spade claim past the balanced opening (got {:?})",
        ask.get(Relative::Partner).length(Suit::Spades),
    );
}

/// §N1q's arm: their `2♣` disclosed as Landy, the strength-sorted majors on
fn landy_strength_arm(doubles: bool) -> Agreements {
    let mut arm = Agreements::default();
    arm.decision.their.two_clubs_landy = true;
    arm.competition.defense_2c_landy_strength_majors = true;
    arm.competition.defense_2c_landy_strength_doubles = doubles;
    arm
}

/// §N1q's direct seat: the two-level majors sorted by strength, not shortness
///
/// `competition.defense_2c_landy_strength_majors`, default off (A/B owed).
/// N1j spends both two-level rungs naming which major is the doubleton and
/// gates both at `points(10..)`, which leaves the weak both-minor hand and the
/// invitational four-four hand with no call at all — 1.77% and 2.67% of boards
/// on the lia3 control census.  This knob spends them on the strength split
/// instead.
#[test]
fn landy_strength_sorts_the_two_level_majors() {
    let direct = [call(1, Strain::Notrump), call(2, Strain::Clubs)];

    // The weak band: five-four or better in the minors, at most seven points.
    let (c, floored) = bid_landy_strength(false, &direct, "32.43.K432.Q5432");
    assert_eq!(c, call(2, Strain::Hearts), "the weak five-four takes out");
    assert!(!floored, "the rung must come from the book");
    // Four-four weak still passes — it has no second suit to run to, and the
    // diamond half of it has the escape a level cheaper.
    let (c, _) = bid_landy_strength(false, &direct, "32.432.K432.Q432");
    assert_eq!(c, Call::Pass);
    // A yarborough five-four passes too: the rung carries the escape's
    // `natural_floor`, so a bust does not bid at the two level over a live
    // overcall.
    let (c, _) = bid_landy_strength(false, &direct, "32.43.8432.97432");
    assert_eq!(c, Call::Pass);
    // Single-suited diamonds keep the escape — the weak rung needs both minors.
    let (c, _) = bid_landy_strength(false, &direct, "432.43.KQ432.432");
    assert_eq!(c, call(2, Strain::Diamonds));

    // The invitational band, four-four allowed, needs a short major.  N1j has
    // no rung for it: the takeouts are `points(10..)`, so this hand doubles.
    let inv = "4.K432.QJ32.Q432";
    let (c, floored) = bid_landy_strength(false, &direct, inv);
    assert_eq!(c, call(2, Strain::Spades), "the invitational four-four");
    assert!(!floored, "the rung must come from the book");
    let (c, _) = bid_landy_bba(false, &direct, inv);
    assert_eq!(
        c,
        Call::Double,
        "which the shipped ladder reaches only as X"
    );
    // The balanced-ish eight-count keeps the values double: the first A/B's
    // `X → 2♠` cell lost monotone in the short major.
    let (c, _) = bid_landy_strength(false, &direct, "K43.Q4.KJ32.8432");
    assert_eq!(c, Call::Double, "two-two majors defend at 8-9");
    // Ten-plus is N1j's game-forcing band, majors unconstrained.
    let (c, floored) = bid_landy_strength(false, &direct, "K43.Q4.KJ32.A432");
    assert_eq!(c, call(2, Strain::Spades), "the game force takes out");
    assert!(!floored, "the rung must come from the book");
    // A six-card minor at 8-9 keeps its transfer: the nine-card fit beats
    // opener's four-four pick.
    let (c, _) = bid_landy_strength(false, &direct, "43.2.KQ5432.Q432");
    assert_eq!(c, call(3, Strain::Clubs), "six diamonds transfer");

    // The splinters are unchanged and re-weighted above the new `2♠`: a
    // game-forcing hand with a short major makes the more descriptive call.
    let (c, _) = bid_landy_strength(false, &direct, "4.K432.KQ32.A432");
    assert_eq!(c, call(3, Strain::Spades));
    let (c, _) = bid_landy_strength(false, &direct, "K432.4.KQ32.A432");
    assert_eq!(c, call(3, Strain::Hearts));
}

/// §N1q's colour gate: vulnerable, the 8-9 short-major hand is the values `X`
///
/// `competition.defense_2c_landy_strength_nv_invite`, default on since 2026-09-21.
#[test]
fn landy_strength_nv_invite_gates_the_invitation() {
    use contract_bridge::auction::RelativeVulnerability;
    let direct = [call(1, Strain::Notrump), call(2, Strain::Clubs)];
    let gated = landy_strength_arm(false);
    let mut open = landy_strength_arm(false);
    open.competition.defense_2c_landy_strength_nv_invite = false;

    let inv = "4.K432.QJ32.Q432";
    let gf = "K43.Q4.KJ32.A432";
    for vul in [RelativeVulnerability::NONE, RelativeVulnerability::WE] {
        let red = vul == RelativeVulnerability::WE;
        assert_eq!(
            best_call_vul(&gated, vul, &direct, inv),
            if red {
                Call::Double
            } else {
                call(2, Strain::Spades)
            },
            "the gated invitation is `X` again vulnerable, not Pass or a transfer",
        );
        assert_eq!(
            best_call_vul(&open, vul, &direct, inv),
            call(2, Strain::Spades)
        );
        assert_eq!(
            best_call_vul(&gated, vul, &direct, gf),
            call(2, Strain::Spades),
            "ten-plus is unchanged at both colours",
        );
        assert_eq!(
            best_call_vul(&gated, vul, &direct, "4.K432.QJ32.J432"),
            call(2, Strain::Spades),
            "a seven-count the `X` refuses is not gated (run 4: it fell to Pass)",
        );
    }
}

/// §N1r step 0: `3NT` denies a four-card major at favourable only
///
/// `competition.landy_notrump_no_major_favourable`, default on since 2026-09-22.
#[test]
fn landy_notrump_no_major_favourable_gates_on_colour() {
    use contract_bridge::auction::RelativeVulnerability;
    let direct = [call(1, Strain::Notrump), call(2, Strain::Clubs)];
    let gated = landy_strength_arm(false);
    let mut open = landy_strength_arm(false);
    open.competition.landy_notrump_no_major_favourable = false;

    let hand = "KQ32.K54.J432.Q3";
    for vul in [
        RelativeVulnerability::NONE,
        RelativeVulnerability::WE,
        RelativeVulnerability::THEY,
        RelativeVulnerability::ALL,
    ] {
        let favourable = vul == RelativeVulnerability::THEY;
        assert_eq!(
            best_call_vul(&gated, vul, &direct, hand),
            if favourable {
                Call::Double
            } else {
                call(3, Strain::Notrump)
            },
        );
        assert_eq!(
            best_call_vul(&open, vul, &direct, hand),
            call(3, Strain::Notrump)
        );
        assert_eq!(
            best_call_vul(&gated, vul, &direct, "K32.K54.QJ32.Q32"),
            call(3, Strain::Notrump),
            "three-three in the majors declares at every colour",
        );
    }
}

/// `_doubles`' two tails: responder picks over their redouble, opener sits
/// over their `(3♠)` above the pick
#[test]
fn landy_strength_doubles_tails_are_authored() {
    let doubled = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        call(2, Strain::Spades),
        Call::Double,
    ];
    let redoubled: Vec<Call> = doubled.iter().copied().chain([Call::Redouble]).collect();
    let (c, floored) = bid_landy_strength(true, &redoubled, "32.43.K5432.Q432");
    assert_eq!(c, call(3, Strain::Diamonds), "the pick, not 2♠xx");
    assert!(!floored);
    let (c, _) = bid_landy_strength(true, &redoubled, "32.43.K432.Q5432");
    assert_eq!(c, call(3, Strain::Clubs));

    for minor in [Strain::Clubs, Strain::Diamonds] {
        let auction: Vec<Call> = doubled
            .iter()
            .copied()
            .chain([Call::Pass, call(3, minor), call(3, Strain::Spades)])
            .collect();
        let (c, floored) = bid_landy_strength(true, &auction, "432.AQ4.KQ32.AJ2");
        assert_eq!(c, Call::Pass, "{auction:?}");
        assert!(!floored, "{auction:?} must sit from the book");
    }
}

/// The shared-node rail: responder sits opener's `3NT` answer to its cue
///
/// `competition.landy_recue_signoff`, default off (A/B owed).
#[test]
fn landy_recue_signoff_sits_the_game() {
    let mut arm = landy_strength_arm(false);
    arm.competition.landy_recue_signoff = true;
    for (transfer, done) in [
        (call(2, Strain::Notrump), call(3, Strain::Clubs)),
        (call(3, Strain::Clubs), call(3, Strain::Diamonds)),
    ] {
        let auction = [
            call(1, Strain::Notrump),
            call(2, Strain::Clubs),
            transfer,
            Call::Pass,
            done,
            Call::Pass,
            call(3, Strain::Hearts),
            Call::Pass,
            call(3, Strain::Notrump),
            Call::Pass,
        ];
        let hand = if done == call(3, Strain::Clubs) {
            "432.AQ.43.KJ5432"
        } else {
            "432.AQ.KJ5432.43"
        };
        let (c, floored) = best_call_with(&arm, &auction, hand);
        assert_eq!(c, Call::Pass, "{auction:?}");
        assert!(!floored, "{auction:?} must sit from the book");
        arm.competition.landy_recue_signoff = false;
        let (_, floored) = best_call_with(&arm, &auction, hand);
        assert!(floored, "off, the seat is the floor's");
        arm.competition.landy_recue_signoff = true;
    }
}

/// §N1q's answer tables: minors only over the weak rung, size over the strong
#[test]
fn landy_strength_answers_split_by_band() {
    let weak = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        Call::Pass,
    ];
    // Opener picks a minor.  There is no notrump rung: the band starts at
    // zero, and a `2NT` on stoppers would be a game try opposite a bust —
    // the lia3 arm's both-vul catastrophe.
    let (c, floored) = bid_landy_strength(false, &weak, "AQ4.KQ4.A432.K32");
    assert_eq!(c, call(3, Strain::Diamonds));
    assert!(!floored, "the answer must come from the book");
    let (c, _) = bid_landy_strength(false, &weak, "AQ4.KQ43.A32.K432");
    assert_eq!(c, call(3, Strain::Clubs), "cheapest with both");

    let strong = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Spades),
        Call::Pass,
    ];
    // Both of their majors stopped describes `2NT` at any strength and leaves
    // the size to responder, who passes on 8-9 and raises on ten.  There is
    // no `3NT` accept: the first A/B convicted it (the accepted game failed
    // on 1,434 of 2,009 `X → 2♠` boards at both-vul).
    let (c, floored) = bid_landy_strength(false, &strong, "AQ4.KQ4.A432.K32");
    assert_eq!(c, call(2, Strain::Notrump), "a maximum describes too");
    assert!(!floored, "the answer must come from the book");
    let (c, _) = bid_landy_strength(false, &strong, "AQ4.KQ4.A432.432");
    assert_eq!(c, call(2, Strain::Notrump));
    let placed = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Spades),
        Call::Pass,
        call(2, Strain::Notrump),
        Call::Pass,
    ];
    let (c, _) = bid_landy_strength(false, &placed, "K43.Q4.KJ32.8432");
    assert_eq!(c, Call::Pass, "the four-four invitational hand sits");
    let (c, _) = bid_landy_strength(false, &placed, "K43.4.KJ32.87432");
    assert_eq!(
        c,
        call(3, Strain::Clubs),
        "a ninth trump is worth leaving 2NT"
    );
    let (c, _) = bid_landy_strength(false, &placed, "K43.Q4.KJ32.AQ32");
    assert_eq!(c, call(3, Strain::Notrump), "ten-plus raises");

    // Over opener's minor pick the eleven-trick game needs thirteen: the
    // first build's `5m` on ten was the `2♥ → 2♠` cell's whole loss.
    let picked = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Spades),
        Call::Pass,
        call(3, Strain::Clubs),
        Call::Pass,
    ];
    let (c, floored) = bid_landy_strength(false, &picked, "4.K432.KQ32.Q432");
    assert_eq!(c, Call::Pass, "ten without both stoppers sits in the fit");
    assert!(!floored, "the sit must come from the book");
    let (c, _) = bid_landy_strength(false, &picked, "43.K4.KQ32.KJ432");
    assert_eq!(c, call(5, Strain::Clubs), "thirteen bids the game");
    let (c, _) = bid_landy_strength(false, &picked, "43.K4.KQ32.AJ432");
    assert_eq!(
        c,
        call(4, Strain::Clubs),
        "fourteen-plus makes the slam move"
    );
    let (c, _) = bid_landy_strength(false, &picked, "K43.A4.KJ32.Q432");
    assert_eq!(
        c,
        call(3, Strain::Notrump),
        "both stoppers held bid the game"
    );
}

/// §N1q's second knob: opener's doubles, takeout over the weak rung and
/// penalty over the strong one
#[test]
fn landy_strength_doubles_carry_both_polarities() {
    // Their advancer raises over our weak `2♥`.  Opener holds three-plus in
    // each minor and no spade stopper: the takeout asks responder to name the
    // fit rather than guess the level.
    let weak_raised = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        call(2, Strain::Spades),
    ];
    let takeout = "432.AKQ.AQ32.K32";
    let (c, floored) = bid_landy_strength(true, &weak_raised, takeout);
    assert_eq!(c, Call::Double);
    assert!(!floored, "the takeout must come from the book");
    // Off, the same hand picks its minor instead.
    let (c, _) = bid_landy_strength(false, &weak_raised, takeout);
    assert_eq!(c, call(3, Strain::Diamonds));
    // Responder names the cheapest of its long minors over the takeout.
    let picked = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        call(2, Strain::Spades),
        Call::Double,
        Call::Pass,
    ];
    let (c, _) = bid_landy_strength(true, &picked, "32.43.K432.Q5432");
    assert_eq!(c, call(3, Strain::Clubs));

    // Their raise over our `2♠` is the opposite polarity: four of the major
    // they raised, with no stopper in it, is a penalty double.
    let strong_raised = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Spades),
        call(3, Strain::Hearts),
    ];
    let penalty = "AQ2.9843.KQ3.KQ2";
    let (c, floored) = bid_landy_strength(true, &strong_raised, penalty);
    assert_eq!(c, Call::Double);
    assert!(!floored, "the penalty double must come from the book");
    let (c, _) = bid_landy_strength(false, &strong_raised, penalty);
    assert_ne!(c, Call::Double, "off, the seat has no double at all");
}

/// §N1q's third arm: the seats where run 2's floor bid a phantom all sit from
/// the book
#[test]
fn landy_strength_rails_sit() {
    let over = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(2, Strain::Spades),
    ];
    let pass = Call::Pass;
    let opener = "AQ4.KQ4.A432.K32";
    let auctions: [(&[Call], &str); 5] = [
        // Opener over responder's raise of its own `2NT`.
        (
            &[
                pass,
                call(2, Strain::Notrump),
                pass,
                call(3, Strain::Notrump),
                pass,
            ],
            opener,
        ),
        // Opener over their balancing `3♠` of its pick.
        (
            &[
                pass,
                call(3, Strain::Clubs),
                pass,
                pass,
                call(3, Strain::Spades),
            ],
            opener,
        ),
        // A stopper below the maximum defends their raise.
        (&[call(3, Strain::Hearts)], "AQ4.KQ4.A432.432"),
        (&[call(3, Strain::Spades)], "AQ4.KQ4.A432.432"),
        (&[call(3, Strain::Spades)], "KQ4.AQ4.A432.432"),
    ];
    for (tail, hand) in auctions {
        let auction: Vec<Call> = over.iter().chain(tail).copied().collect();
        let (c, floored) = bid_landy_strength(false, &auction, hand);
        assert_eq!(c, pass, "{auction:?}");
        assert!(!floored, "{auction:?} must sit from the book");
    }
    // The maximum still bids the game over their raise.
    let raised = [over[0], over[1], over[2], call(3, Strain::Hearts)];
    assert_eq!(
        bid_landy_strength(false, &raised, opener).0,
        call(3, Strain::Notrump)
    );

    // The weak rung: opener sits over their jump raise, over their three-level
    // call above its pick, and over responder's run from the balancing double;
    // responder does not redouble that double.
    let weak = [over[0], over[1], call(2, Strain::Hearts)];
    let responder = "32.43.K5432.Q432";
    let auctions: [(&[Call], &str); 5] = [
        (&[call(3, Strain::Hearts)], opener),
        (&[call(3, Strain::Spades)], opener),
        (
            &[
                pass,
                call(3, Strain::Clubs),
                call(3, Strain::Spades),
                pass,
                pass,
            ],
            opener,
        ),
        (
            &[
                pass,
                call(3, Strain::Clubs),
                pass,
                pass,
                Call::Double,
                pass,
                pass,
                call(3, Strain::Diamonds),
                pass,
            ],
            opener,
        ),
        (
            &[
                pass,
                call(3, Strain::Diamonds),
                pass,
                pass,
                Call::Double,
                pass,
                pass,
            ],
            responder,
        ),
    ];
    for (tail, hand) in auctions {
        let auction: Vec<Call> = weak.iter().chain(tail).copied().collect();
        let (c, floored) = bid_landy_strength(true, &auction, hand);
        assert_eq!(c, pass, "{auction:?}");
        assert!(!floored, "{auction:?} must sit from the book");
    }
}

/// §N1q is a modifier of the BBA ladder and an alternative to §N1-lia's, so
/// it is inert without the first and under the second
#[test]
fn landy_strength_is_inert_off_its_own_ladder() {
    let direct = [call(1, Strain::Notrump), call(2, Strain::Clubs)];
    let inv = "K43.Q4.KJ32.8432";

    // Without the BBA ladder the knob reaches nothing.
    let mut no_ladder = landy_strength_arm(true);
    no_ladder.competition.defense_2c_landy_bba = false;
    assert_ne!(
        best_call_with(&no_ladder, &direct, inv).0,
        call(2, Strain::Spades)
    );

    // Under §N1-lia, which re-cuts the same two rungs, it is inert: `2♠` is
    // that ladder's six-card club rung and this hand has four.
    let mut both = landy_strength_arm(true);
    both.competition.defense_2c_landy_lia = true;
    assert_eq!(
        best_call_with(&both, &direct, inv).0,
        bid_landy_lia(&direct, inv).0,
        "lia wins the overlap, byte for byte",
    );

    // And their `2♣` must be disclosed as Landy for any of it to exist.
    let mut undeclared = landy_strength_arm(true);
    undeclared.decision.their.two_clubs_landy = false;
    assert_eq!(
        best_call_with(&undeclared, &direct, inv).0,
        bid(&direct, inv).0,
    );
}

/// §N1r row 1: responder's rebids over opener's answer to the splinter
///
/// `competition.landy_splinter_rebids`, default on since 2026-09-23.  The
/// census board: `.Q6.A98765.KQ973` splintered `3♠` and the floor rebid `4♠`
/// over opener's `3NT` on the void.
#[test]
fn landy_splinter_rebids_pass_notrump_and_raise_minor() {
    use contract_bridge::auction::RelativeVulnerability;
    let arm = landy_strength_arm(false);
    assert!(arm.competition.landy_splinter_rebids, "default on");
    let best = |auction: &[Call], hand: &str| {
        best_call_vul(&arm, RelativeVulnerability::NONE, auction, hand)
    };
    let p = Call::Pass;
    let void = ".Q6.A98765.KQ973";
    for splinter in [call(3, Strain::Hearts), call(3, Strain::Spades)] {
        let open = [
            call(1, Strain::Notrump),
            call(2, Strain::Clubs),
            splinter,
            p,
        ];
        let over = |answer: Call, then: Call| {
            let mut auction = open.to_vec();
            auction.push(answer);
            auction.push(then);
            auction
        };
        for then in [p, Call::Double] {
            assert_eq!(
                best(&over(call(3, Strain::Notrump), then), void),
                p,
                "the game is reached: sit over {splinter} - 3NT {then}"
            );
            assert_eq!(
                best(&over(call(3, Strain::Notrump), then), "A.Q6.A9876.KQ973"),
                p,
                "a stiff in the splinter suit sits too"
            );
            assert_eq!(
                best(&over(call(4, Strain::Clubs), then), void),
                call(5, Strain::Clubs),
                "opener's 4♣ is a game-force answer: raise"
            );
            assert_eq!(
                best(&over(call(4, Strain::Diamonds), then), void),
                call(5, Strain::Diamonds),
                "opener's 4♦ is a game-force answer: raise"
            );
        }
    }
    // Off, the node is the floor's.  Assert the provenance, not the floor's
    // pick (the census saw `4♠`; a retrain may change that, the leak is that
    // the seat is unauthored at all).
    let mut off = landy_strength_arm(false);
    off.competition.landy_splinter_rebids = false;
    let auction = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(3, Strain::Spades),
        p,
        call(3, Strain::Notrump),
        p,
    ];
    let hand: contract_bridge::Hand = void.parse().expect("valid test hand");
    let (_, provenance) = crate::bidding::american::american(&off)
        .bind()
        .classify_with_provenance(hand, RelativeVulnerability::NONE, &auction)
        .expect("a legal auction classifies");
    assert!(
        provenance.fallback.is_some(),
        "off, responder's rebid over 3NT is the floor's: {provenance:?}"
    );
}

/// §N1r row 1 tails: their action over the passed splinter `3NT`
///
/// `competition.landy_splinter_tails`, default on since 2026-09-23.
#[test]
fn landy_splinter_tails_sit_run_on_void_double_sacrifice() {
    use contract_bridge::auction::RelativeVulnerability;
    let arm = landy_strength_arm(false);
    assert!(arm.competition.landy_splinter_tails, "default on");
    let best = |auction: &[Call], hand: &str| {
        best_call_vul(&arm, RelativeVulnerability::NONE, auction, hand)
    };
    let p = Call::Pass;
    let x = Call::Double;
    let passed = |splinter: Strain, tail: &[Call]| {
        let mut auction = vec![
            call(1, Strain::Notrump),
            call(2, Strain::Clubs),
            call(3, splinter),
            p,
            call(3, Strain::Notrump),
            p,
            p,
        ];
        auction.extend_from_slice(tail);
        auction
    };
    let opener = "KQ4.A54.KJ3.QJ32";
    assert_eq!(
        best(&passed(Strain::Spades, &[x]), opener),
        p,
        "opener sits"
    );
    for (splinter, hand, want, why) in [
        (
            Strain::Spades,
            ".Q6.A98765.KQ973",
            call(5, Strain::Diamonds),
            "void, longer diamonds",
        ),
        (
            Strain::Hearts,
            "Q6..KQ973.A98765",
            call(5, Strain::Clubs),
            "void, longer clubs",
        ),
        (
            Strain::Hearts,
            "Q9632..AK98.KQ97",
            call(5, Strain::Clubs),
            "void, 4-4: clubs",
        ),
        (Strain::Spades, "A.Q6.A9876.KQ973", p, "a singleton sits"),
    ] {
        assert_eq!(best(&passed(splinter, &[x, p, p]), hand), want, "{why}");
    }
    let run = [x, p, p, call(5, Strain::Clubs), p];
    assert_eq!(
        best(&passed(Strain::Hearts, &run), "KQ4.A54.KJ32.Q32"),
        p,
        "opener sits the run, even with four diamonds"
    );
    for sac in [call(4, Strain::Hearts), call(4, Strain::Spades)] {
        assert_eq!(
            best(&passed(Strain::Spades, &[sac]), opener),
            x,
            "opener doubles {sac}"
        );
        assert_eq!(
            best(&passed(Strain::Spades, &[sac, x, p]), ".Q6.A98765.KQ973"),
            p,
            "responder leaves the double of {sac} in"
        );
        assert_eq!(
            best(&passed(Strain::Spades, &[x, p, sac]), ".Q6.A98765.KQ973"),
            x,
            "responder doubles the pulled {sac}"
        );
    }
}

/// §N1r row 1 arm 2: opener's `3NT` over the splinter needs a double stopper
///
/// `competition.landy_splinter_stopper`, default off (A/B owed).
#[test]
fn landy_splinter_stopper_single_stopper_picks_the_minor() {
    use contract_bridge::auction::RelativeVulnerability;
    let mut arm = landy_strength_arm(false);
    arm.competition.landy_splinter_stopper = true;
    let off = landy_strength_arm(false);
    let spades = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(3, Strain::Spades),
        Call::Pass,
    ];
    let hearts = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(3, Strain::Hearts),
        Call::Pass,
    ];
    let best = |a: &Agreements, auction: &[Call], hand: &str| {
        best_call_vul(a, RelativeVulnerability::NONE, auction, hand)
    };
    for (hand, want, why) in [
        (
            "A43.K54.KJ32.AQ2",
            call(4, Strain::Diamonds),
            "single stopper, four diamonds",
        ),
        (
            "A43.KQ4.KJ3.QJ32",
            call(4, Strain::Clubs),
            "single stopper, four clubs",
        ),
        (
            "A43.KQ54.KJ3.Q32",
            call(3, Strain::Notrump),
            "single stopper, no four-card minor",
        ),
        (
            "AQ3.K54.KJ32.Q32",
            call(3, Strain::Notrump),
            "two top honours: double stopper",
        ),
        (
            "KQ3.A54.KJ32.Q32",
            call(3, Strain::Notrump),
            "K-Q is a double stopper too",
        ),
        (
            "543.AK4.KJ32.AQ2",
            call(4, Strain::Diamonds),
            "no stopper picks the minor as before",
        ),
    ] {
        assert_eq!(best(&arm, &spades, hand), want, "{why}: {hand}");
    }
    assert_eq!(
        best(&off, &spades, "A43.K54.KJ32.AQ2"),
        call(3, Strain::Notrump),
        "off, any stopper declares"
    );
    assert_eq!(
        best(&arm, &hearts, "K54.A43.KJ32.AQ2"),
        call(4, Strain::Diamonds),
        "the heart splinter mirrors"
    );
}

/// §N1r row 9 (`competition.landy_doubler_game`): at favourable the values
/// `X` carries the ten-plus hand that holds a four-card major, so over their
/// runout a short-trump game hand bids `3NT` and the 8–9 hand's natural minor
/// is authored — which is what makes `X – 3♣` read `8..9` again.  Every other
/// colour keeps the floor, by face gate.
#[test]
fn landy_doubler_game_is_favourable_only() {
    use contract_bridge::auction::RelativeVulnerability;
    let mut arm = Agreements::default();
    arm.decision.their.two_clubs_landy = true;
    arm.competition.landy_doubler_game = true;
    let seat = landy_doubler_seat();
    let classify = |vul, auction: &[Call], hand: &str| {
        let (logits, prov) = crate::bidding::american::american(&arm)
            .bind()
            .classify_with_provenance(hand.parse().expect("valid test hand"), vul, auction)
            .expect("a legal auction classifies");
        let best = (&logits.0)
            .into_iter()
            .reduce(|best, next| if next.1 > best.1 { next } else { best })
            .map(|(call, _)| call)
            .expect("array is never empty");
        (best, prov.depth == 0 && prov.fallback.is_some())
    };
    let fav = RelativeVulnerability::THEY;

    // Ten points, two hearts, four spades: the hand `3NT` denied at favourable.
    let game = "KQ54.J8.K43.QT54";
    assert_eq!(
        classify(fav, &seat, game),
        (call(3, Strain::Notrump), false)
    );
    // Eight points, five clubs, short hearts: the authored sign-off.
    let minor = "K543.8.J83.KJ954";
    assert_eq!(classify(fav, &seat, minor), (call(3, Strain::Clubs), false));
    // Four hearts still doubles — the rung above both.
    assert_eq!(classify(fav, &seat, "A54.KJ98.Q43.J54").0, Call::Double);

    // Elsewhere the seat is the floor's, as before.
    for vul in [RelativeVulnerability::NONE, RelativeVulnerability::ALL] {
        assert!(classify(vul, &seat, minor).1, "{vul:?}: the floor keeps it");
    }

    // Opener: passes the game, and reads `3♣` as the capped 8–9 hand.
    let after = |rung: Call| [seat.as_slice(), &[rung, Call::Pass]].concat();
    let opener = "AQ54.A65.KQ4.Q83";
    assert_eq!(
        classify(fav, &after(call(3, Strain::Notrump)), opener),
        (Call::Pass, false)
    );
    let clubs = after(call(3, Strain::Clubs));
    assert_eq!(
        classify(fav, &clubs, opener),
        (call(3, Strain::Notrump), false)
    );
    let read = crate::bidding::american::american(&arm)
        .bind()
        .infer(fav, &clubs);
    assert_eq!(read.partner().strength.hcp.max, 9, "X – 3♣ is 8–9 again");
    assert!(classify(RelativeVulnerability::NONE, &clubs, opener).1);
}

fn landy_wilkosz_arm(on: bool) -> Agreements {
    let mut arm = Agreements::default();
    arm.decision.their.two_clubs_landy = true;
    arm.competition.landy_wilkosz = on;
    arm
}

/// §N1s: responder's game-forcing Wilkosz `1NT (2♣) 3♦`
///
/// `competition.landy_wilkosz`, default on since 2026-09-24.
#[test]
fn landy_wilkosz_responder_rung() {
    use contract_bridge::auction::RelativeVulnerability as Vul;
    let base = [call(1, Strain::Notrump), call(2, Strain::Clubs)];
    let five_five = "AQJ65.K3.KQ874.2";
    let best =
        |on: bool, vul: Vul, hand: &str| best_call_vul(&landy_wilkosz_arm(on), vul, &base, hand);
    assert_eq!(
        best(false, Vul::NONE, five_five),
        call(3, Strain::Notrump),
        "off, the 5-5 hand buries its major in 3NT",
    );
    for vul in [Vul::NONE, Vul::ALL, Vul::WE] {
        assert_eq!(
            best(true, vul, five_five),
            call(3, Strain::Diamonds),
            "{vul:?}"
        );
    }
    assert_eq!(
        best(true, Vul::THEY, five_five),
        Call::Double,
        "favourable keeps the values X",
    );
    assert_eq!(
        best(true, Vul::NONE, "KQJ54.AQ976.K3.2"),
        call(3, Strain::Diamonds),
        "both majors",
    );
    assert_ne!(
        best(true, Vul::NONE, "AQJ654.3.KQ874.2"),
        call(3, Strain::Diamonds),
        "a six-card suit keeps its transfer",
    );
    assert_ne!(
        best(true, Vul::NONE, "AQJ6.K3.KQ874.32"),
        call(3, Strain::Diamonds),
        "five-four is not a Wilkosz",
    );
}

/// §N1s: opener names a three-card major, responder raises or retreats, and
/// opener finds the other major over the retreat
#[test]
fn landy_wilkosz_continuations() {
    let arm = landy_wilkosz_arm(true);
    let p = Call::Pass;
    let x = Call::Double;
    let auction = |tail: &[Call]| {
        [
            &[
                call(1, Strain::Notrump),
                call(2, Strain::Clubs),
                call(3, Strain::Diamonds),
            ],
            tail,
        ]
        .concat()
    };
    let best = |tail: &[Call], hand: &str| best_call_with(&arm, &auction(tail), hand).0;

    for (hand, want, why) in [
        ("KQ4.A54.KJ3.QJ32", call(3, Strain::Hearts), "3-3: hearts"),
        (
            "KQ42.A54.KJ3.QJ3",
            call(3, Strain::Spades),
            "4-3: the longer",
        ),
        ("KQ.A54.KJ32.QJ32", call(3, Strain::Hearts), "hearts only"),
        ("KQ4.A5.KJ32.QJ32", call(3, Strain::Spades), "spades only"),
        ("KQ.A5.KJ432.QJ32", call(3, Strain::Notrump), "no major"),
    ] {
        assert_eq!(best(&[p], hand), want, "{why}");
        assert_eq!(best(&[x], hand), want, "{why}, over their X");
    }

    let hearts = [p, call(3, Strain::Hearts), p];
    assert_eq!(best(&hearts, "3.KQJ54.AQ976.K3"), call(4, Strain::Hearts));
    assert_eq!(best(&hearts, "AQJ65.K3.KQ874.2"), call(3, Strain::Notrump));
    let retreat = [&hearts[..], &[call(3, Strain::Notrump), p]].concat();
    assert_eq!(best(&retreat, "KQ4.A54.KJ3.QJ32"), call(4, Strain::Spades));
    assert_eq!(best(&retreat, "KQ.A54.KJ32.QJ32"), p);
    let corrected = [&retreat[..], &[call(4, Strain::Spades), p]].concat();
    assert_eq!(best(&corrected, "AQJ65.K3.KQ874.2"), p, "responder sits");
    let raised = [&hearts[..], &[call(4, Strain::Hearts), p]].concat();
    assert_eq!(
        best(&raised, "KQ4.A54.KJ3.QJ32"),
        p,
        "opener sits the raise"
    );
    assert_eq!(
        best(&[p, call(3, Strain::Notrump), p], "AQJ65.K3.KQ874.2"),
        p,
        "responder sits 3NT",
    );
}

/// §N1s: their raise of the Landy major over `3♦`
#[test]
fn landy_wilkosz_their_raise() {
    let arm = landy_wilkosz_arm(true);
    let p = Call::Pass;
    let x = Call::Double;
    let auction = |tail: &[Call]| {
        [
            &[
                call(1, Strain::Notrump),
                call(2, Strain::Clubs),
                call(3, Strain::Diamonds),
            ],
            tail,
        ]
        .concat()
    };
    let best = |tail: &[Call], hand: &str| best_call_with(&arm, &auction(tail), hand).0;
    let hearts = [call(3, Strain::Hearts)];
    assert_eq!(
        best(&hearts, "KQ4.A54.KJ3.QJ32"),
        call(3, Strain::Spades),
        "a spade fit"
    );
    assert_eq!(
        best(&hearts, "K4.A54.KJ32.QJ32"),
        call(3, Strain::Notrump),
        "a stopper"
    );
    assert_eq!(
        best(&hearts, "K4.Q54.AKJ2.KJ32"),
        call(3, Strain::Notrump),
        "Qxx stops"
    );
    assert_eq!(best(&hearts, "K4.J54.AKJ2.AQ32"), x, "neither");
    let doubled = [call(3, Strain::Hearts), x, p];
    assert_eq!(best(&doubled, "AQJ65.K3.KQ874.2"), call(3, Strain::Notrump));
    assert_eq!(best(&doubled, "AQJ65.32.KQ874.K"), p, "no stopper sits");

    let spades = [call(3, Strain::Spades)];
    assert_eq!(
        best(&spades, "KQ4.A54.KJ3.QJ32"),
        call(4, Strain::Hearts),
        "a heart fit"
    );
    let fitted = [call(3, Strain::Spades), call(4, Strain::Hearts), p];
    assert_eq!(best(&fitted, "3.KQJ54.AQ976.K3"), p, "five hearts sits");
    assert_eq!(
        best(&fitted, "AQJ65.K3.KQ874.2"),
        call(5, Strain::Diamonds),
        "runs"
    );
}

/// §N1s: the Wilkosz `3♦` publishes no diamonds — it is alerted and read
/// off its own shape union
#[test]
fn landy_wilkosz_reads_no_diamonds() {
    use crate::bidding::inference::{Inferences, Relative};
    use contract_bridge::Suit;
    use contract_bridge::auction::RelativeVulnerability;

    let partnership = crate::bidding::american::american(&landy_wilkosz_arm(true)).bind();
    let calls = [
        call(1, Strain::Notrump),
        call(2, Strain::Clubs),
        call(3, Strain::Diamonds),
        Call::Pass,
    ];
    let read = Inferences::read(&partnership.prefixed_context(RelativeVulnerability::NONE, &calls));
    let partner = read.get(Relative::Partner);
    assert_eq!(partner.length(Suit::Diamonds).min, 0, "no phantom diamonds");
    assert!(
        (0..4).all(|s| partner.length(Suit::ASC[s]).max <= 5),
        "no six-card suit: {partner:?}",
    );
}

/// `trap_pass_unless_unfavourable` waives the trap at unfavourable only: a
/// too-good stopper bids `3NT` when we are red against white, and still
/// traps at the other three cells
#[test]
fn the_trap_yields_to_game_at_unfavourable() {
    use contract_bridge::auction::RelativeVulnerability as V;
    let auction = [call(1, Strain::Notrump), call(2, Strain::Hearts)];
    // ♥AQxx: 6 HCP in their suit, game values, too long for the optional `X`.
    let trap = "K32.AQ54.K54.J32";
    let shipped = Agreements::default();
    assert!(shipped.competition.trap_pass_unless_unfavourable);
    let mut ungated = shipped;
    ungated.competition.trap_pass_unless_unfavourable = false;
    let nt = call(3, Strain::Notrump);
    for vul in [V::NONE, V::THEY, V::WE, V::WE | V::THEY] {
        assert_ne!(best_call_vul(&ungated, vul, &auction, trap), nt, "{vul:?}");
    }
    assert_eq!(best_call_vul(&shipped, V::WE, &auction, trap), nt);
    for vul in [V::NONE, V::THEY, V::WE | V::THEY] {
        assert_eq!(
            best_call_vul(&shipped, vul, &auction, trap),
            best_call_vul(&ungated, vul, &auction, trap),
            "{vul:?}: the trap is untouched",
        );
    }
}
