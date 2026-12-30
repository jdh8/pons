//! Integration tests for two-suited overcalls, their advances, and responsive doubles
//! in the 2/1 defensive book

mod common;
use common::*;

use contract_bridge::auction::Auction;
use pons::bidding::agreements::Agreements;

/// The single highest-logit *legal* call the system assigns the hand
///
/// Mirrors the real bidder: illegal calls are filtered before the argmax, so an
/// authored-but-illegal bid (e.g. a shared builder's `Double` in a context where
/// our side already doubled) is skipped rather than chosen.
fn best_call(system: &impl Bidder, auction: &[Call], hand: &str) -> Call {
    let hand: Hand = hand.parse().expect("valid test hand");
    let logits: Logits = system
        .classify(hand, RelativeVulnerability::NONE, auction)
        .expect("system covers this auction");
    let mut prefix = Auction::new();
    for &c in auction {
        prefix.push(c);
    }
    (&logits.0)
        .into_iter()
        .filter(|&(call, logit)| logit.is_finite() && prefix.can_push(call).is_ok())
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).expect("logits are never NaN"))
        .map(|(call, _)| call)
        .expect("at least one legal call")
}

// --- Michaels cue-bid -------------------------------------------------------

/// (1♦) with 5-5 majors → Michaels 2♦
#[test]
fn test_michaels_over_minor() {
    let system = partnership();
    // 11 HCP, five spades and five hearts over their 1♦
    assert_eq!(
        best_call(&system, &[call(1, Strain::Diamonds)], "KQJ54.AJ965.2.92"),
        call(2, Strain::Diamonds),
    );
}

// --- Unusual 2NT ------------------------------------------------------------

/// (1♠) with 5-5 minors → Unusual 2NT
#[test]
fn test_unusual_2nt_over_spades() {
    let system = partnership();
    // 11 HCP, five diamonds and five clubs over their 1♠
    assert_eq!(
        best_call(&system, &[call(1, Strain::Spades)], "2.95.KQJ54.AJ965"),
        call(2, Strain::Notrump),
    );
}

// --- Michaels over major ----------------------------------------------------

/// (1♥) with spades + clubs → Michaels 2♥
#[test]
fn test_michaels_over_heart() {
    let system = partnership();
    // 11 HCP, five spades and five clubs over their 1♥
    assert_eq!(
        best_call(&system, &[call(1, Strain::Hearts)], "KQJ54.2.95.AJ965"),
        call(2, Strain::Hearts),
    );
}

// --- Responsive double ------------------------------------------------------

/// (1♥) X (2♥) with 4-4 minors → responsive double
#[test]
fn test_responsive_double() {
    let system = partnership();
    // 11 HCP, four-four in clubs and diamonds; partner made takeout double
    assert_eq!(
        best_call(
            &system,
            &[
                call(1, Strain::Hearts),
                Call::Double,
                call(2, Strain::Hearts),
            ],
            "KQ5.32.K964.QJ92"
        ),
        Call::Double,
    );
}

/// (1♥) 2♣ (2♥) with 4-4 in the unbid suits → overcall responsive double,
/// on by default; the toggle off floors it, not a double
#[test]
fn test_responsive_overcall_double_toggle() {
    // 10 HCP, four spades and four diamonds (the two suits unbid by opener and the
    // 2♣ overcaller); partner overcalled 2♣, they raised to 2♥.
    let auction = [
        call(1, Strain::Hearts),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
    ];
    let hand = "KQ54.32.KQ54.932";

    let mut on = Agreements::default();
    on.defense.responsive_overcall_enabled = true;
    assert_eq!(
        best_call(&american(&on).bind(), &auction, hand),
        Call::Double
    );

    let mut off = Agreements::default();
    off.defense.responsive_overcall_enabled = false;
    assert_ne!(
        best_call(&american(&off).bind(), &auction, hand),
        Call::Double
    );
}

/// The two opt-in gates on the responsive double after an overcall: three
/// cards in partner's suit, and an HCP floor under the points band
#[test]
fn test_responsive_overcall_double_gates() {
    let auction = [
        call(1, Strain::Hearts),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
    ];
    let best = |agreements: &Agreements, hand: &str| {
        best_call(&american(agreements).bind(), &auction, hand)
    };
    let default = Agreements::default();
    // Three clubs, 10 HCP: a double by default, the floor's with the gate.
    let three = "KQ54.32.KQ54.932";
    assert_eq!(best(&default, three), Call::Double);
    let mut deny = Agreements::default();
    deny.defense.responsive_overcall_deny_three = true;
    assert_ne!(best(&deny, three), Call::Double);
    assert_eq!(best(&deny, "KQ54.32.KQ543.93"), Call::Double);
    // 7 HCP made up to 8 points by shape: a double by default, not on 8+ HCP.
    let light = "K954.3.KJ954.32";
    assert_eq!(best(&default, light), Call::Double);
    let mut floor = Agreements::default();
    floor.defense.responsive_overcall_hcp_floor = 8;
    assert_ne!(best(&floor, light), Call::Double);
    assert_eq!(best(&floor, three), Call::Double);
}

/// `(1♦) 2♥`: the weak jump's point floor is a knob; six hearts on 6 HCP
/// jump by default (floor 5) and pass under the old floor of 8
#[test]
fn test_weak_jump_overcall_floor() {
    let auction = [call(1, Strain::Diamonds)];
    let hand = "32.KQT983.J32.32";
    let default = Agreements::default();
    assert_eq!(
        best_call(&american(&default).bind(), &auction, hand),
        Call::Bid(Bid::new(2, Strain::Hearts))
    );
    let mut high = Agreements::default();
    high.defense.weak_jump_overcall_points = 8;
    assert_eq!(
        best_call(&american(&high).bind(), &auction, hand),
        Call::Pass
    );
}

/// `(1♣) 3♥`: the seven-card double jump is on by default
#[test]
fn test_double_jump_overcall() {
    let auction = [call(1, Strain::Clubs)];
    let hand = "3.KQJ9832.A2.432";
    let default = Agreements::default();
    assert_eq!(
        best_call(&american(&default).bind(), &auction, hand),
        Call::Bid(Bid::new(3, Strain::Hearts))
    );
    let mut off = Agreements::default();
    off.defense.double_jump_overcall = false;
    assert_eq!(
        best_call(&american(&off).bind(), &auction, hand),
        Call::Bid(Bid::new(1, Strain::Hearts))
    );
}

/// `(2♠) X - ?`: by default a weak hand relays instead of converting the
/// double; a trump stack still sits, and the relay finds a four-card heart
/// suit.  The knob off restores the converting pass
#[test]
fn test_advance_sohl_forced() {
    let auction = [call(2, Strain::Spades), Call::Double, Call::Pass];
    let weak = "J432.9764.K9.975";
    let mut off = Agreements::default();
    off.defense.advance_sohl_forced = false;
    assert_eq!(
        best_call(&american(&off).bind(), &auction, weak),
        Call::Pass
    );
    let system = american(&Agreements::default()).bind();
    assert_eq!(
        best_call(&system, &auction, weak),
        Call::Bid(Bid::new(2, Strain::Notrump))
    );
    assert_eq!(best_call(&system, &auction, "KQ98.32.K32.J432"), Call::Pass);
    let relay = [
        call(2, Strain::Spades),
        Call::Double,
        Call::Pass,
        call(2, Strain::Notrump),
        Call::Pass,
        call(3, Strain::Clubs),
        Call::Pass,
    ];
    assert_eq!(
        best_call(&system, &relay, weak),
        Call::Bid(Bid::new(3, Strain::Hearts))
    );
}

/// `(2♦) X - 2NT - 3♣ (X) ?`: with `advance_sohl_doubled` advancer signs off
/// over their double of the puppet on both floors, and the doubler sits for
/// advancer's pass of it; off, the ladder passes the puppet out doubled
#[test]
fn test_advance_sohl_doubled() {
    let puppet = [
        call(2, Strain::Diamonds),
        Call::Double,
        Call::Pass,
        call(2, Strain::Notrump),
        Call::Pass,
        call(3, Strain::Clubs),
        Call::Double,
    ];
    let weak = "JT8763.T42.843.5";
    assert_eq!(
        best_call(&american(&Agreements::default()).bind(), &puppet, weak),
        Call::Pass
    );
    let mut on = Agreements::default();
    on.defense.advance_sohl_doubled = true;
    // `american` here is the ladder (see `common`); `pons::american` the net.
    for system in [american(&on).bind(), pons::american(&on).bind()] {
        assert_eq!(
            best_call(&system, &puppet, weak),
            Call::Bid(Bid::new(3, Strain::Spades))
        );
        let mut passed = puppet.to_vec();
        passed.extend([Call::Pass, Call::Pass]);
        assert_eq!(best_call(&system, &passed, "KQ3.AJ8.AQ43.KJ8"), Call::Pass);
    }
}

/// `(1x) 1♠ (2x) X - ?`: overcaller's answer to the responsive double is
/// authored, so the floor's jump to game in the overcalled suit is gone
#[test]
fn test_responsive_overcall_answer() {
    let mut on = Agreements::default();
    on.defense.responsive_overcall_enabled = true;
    let system = american(&on).bind();
    let answer = |open: Strain, their: Call, hand: &str| {
        let auction = [
            call(1, open),
            call(1, Strain::Spades),
            call(2, open),
            Call::Double,
            their,
        ];
        best_call(&system, &auction, hand)
    };
    let (hearts, diamonds) = (Strain::Hearts, Strain::Diamonds);

    // Partner has the minors.  Four clubs take them at the cheapest level.
    assert_eq!(
        answer(hearts, Call::Pass, "AQJ54.32.K4.Q932"),
        call(3, Strain::Clubs)
    );
    // No fit: the cheapest rebid, on a hand the floor took to `4♠`, and with
    // four trumps behind opener there is still no penalty pass.
    assert_eq!(
        answer(hearts, Call::Pass, "AKJ954.A2.KJ4.32"),
        call(2, Strain::Spades)
    );
    assert_eq!(
        answer(hearts, Call::Pass, "AQJ54.KJ98.K4.32"),
        call(2, Strain::Spades)
    );
    // Partner has hearts and clubs.  A heart fit bids two, invites with a
    // jump on 13-15 and bids game on 16+; the longer suit comes first.
    assert_eq!(
        answer(diamonds, Call::Pass, "AQ954.K932.32.32"),
        call(2, hearts)
    );
    assert_eq!(
        answer(diamonds, Call::Pass, "AQ954.KQ32.32.K2"),
        call(3, hearts)
    );
    assert_eq!(
        answer(diamonds, Call::Pass, "AKJ54.AQ32.32.K2"),
        call(4, hearts)
    );
    assert_eq!(
        answer(diamonds, Call::Pass, "AQ954.K932..J432"),
        call(2, hearts)
    );
    assert_eq!(
        answer(diamonds, Call::Pass, "AQ954.K93.2.J432"),
        call(3, Strain::Clubs)
    );
    // Their redouble changes nothing.
    assert_eq!(
        answer(hearts, Call::Redouble, "AQJ54.32.K4.Q932"),
        call(3, Strain::Clubs)
    );
    assert_eq!(
        answer(hearts, Call::Redouble, "AKJ954.A2.KJ4.32"),
        call(2, Strain::Spades)
    );
}

/// What doubler reads: the fit answer shows four, the catch-all rebid no
/// sixth card
#[test]
fn test_responsive_overcall_answer_reading() {
    use contract_bridge::Suit;
    use pons::bidding::inference::Relative;

    let mut on = Agreements::default();
    on.defense.responsive_overcall_enabled = true;
    let system = american(&on).bind();
    let lengths = |answer: Call| {
        let auction = [
            call(1, Strain::Hearts),
            call(1, Strain::Spades),
            call(2, Strain::Hearts),
            Call::Double,
            Call::Pass,
            answer,
            Call::Pass,
        ];
        let read = system.infer(RelativeVulnerability::NONE, &auction);
        let partner = read.get(Relative::Partner);
        (
            partner.length(Suit::Spades).min,
            partner.length(Suit::Clubs).min,
        )
    };
    // (spades, clubs) minimums.
    assert_eq!(lengths(call(3, Strain::Clubs)), (5, 4));
    assert_eq!(lengths(call(2, Strain::Spades)), (5, 0));
}

// --- Unusual 2NT advance ----------------------------------------------------

/// (1♠) 2NT - with diamonds longer than clubs → 3♦
#[test]
fn test_unusual_nt_advance_longer_diamond() {
    let system = partnership();
    // 7 HCP, three diamonds and two clubs — prefer the longer suit
    assert_eq!(
        best_call(
            &system,
            &[
                call(1, Strain::Spades),
                call(2, Strain::Notrump),
                Call::Pass,
            ],
            "Q432.Q765.K54.92"
        ),
        call(3, Strain::Diamonds),
    );
}

// --- Regression: single five-card suit still overcalls naturally ------------

/// (1♣) with only one five-card suit → 1♠, not a two-suited bid
#[test]
fn test_regression_single_suit_overcall() {
    let system = partnership();
    // 9 HCP, five spades only — should still overcall 1♠, not Michaels
    assert_eq!(
        best_call(&system, &[call(1, Strain::Clubs)], "AQJ32.853.Q42.92"),
        call(1, Strain::Spades),
    );
}

// --- Defense to a weak two --------------------------------------------------

/// (2♠) with opening values and short spades → takeout double
#[test]
fn test_weak_two_takeout_double() {
    let system = partnership();
    // 14 HCP, a spade doubleton — the workhorse takeout double
    assert_eq!(
        best_call(&system, &[call(2, Strain::Spades)], "32.AKJ5.KJ54.Q92"),
        Call::Double,
    );
}

/// (2♠) with 15–18 balanced and a stopper → natural 2NT overcall
#[test]
fn test_weak_two_notrump_overcall() {
    let system = partnership();
    // 17 HCP, 3=3=4=3 with a spade stopper
    assert_eq!(
        best_call(&system, &[call(2, Strain::Spades)], "KQ5.AQ5.KJ54.Q92"),
        call(2, Strain::Notrump),
    );
}

/// (2♠) with a five-card minor and modest values → natural 3♣ overcall
#[test]
fn test_weak_two_suit_overcall() {
    let system = partnership();
    // 11 HCP, five clubs — overcall at the cheapest level, a rung up
    assert_eq!(
        best_call(&system, &[call(2, Strain::Spades)], "432.32.K54.AKJ54"),
        call(3, Strain::Clubs),
    );
}

// --- Advancing a takeout double of a weak two -------------------------------

/// (2♠) X - with a weak spade stack → pass for penalty
#[test]
fn test_advance_double_penalty_pass() {
    let system = partnership();
    // 6 HCP, KQJ9x of spades sitting over the weak two and nothing else — convert
    // for penalty. The default Transfer Lebensohl keeps this weak penalty pass;
    // only stopper-plus-game-values hands push on to 3NT (see below).
    assert_eq!(
        best_call(
            &system,
            &[call(2, Strain::Spades), Call::Double, Call::Pass],
            "KQJ95.J32.432.32"
        ),
        Call::Pass,
    );
}

/// (2♠) X - with a stopper and game values → 3NT
#[test]
fn test_advance_double_three_notrump() {
    let system = partnership();
    // 14 HCP, balanced with a spade stopper and no four-card major
    assert_eq!(
        best_call(
            &system,
            &[call(2, Strain::Spades), Call::Double, Call::Pass],
            "A32.K32.KQ54.Q92"
        ),
        call(3, Strain::Notrump),
    );
}

/// (2♠) X - with four hearts and game values → 3♠ cue (Stayman)
#[test]
fn test_advance_double_major_cue() {
    let system = partnership();
    // 14 HCP, four hearts opposite the takeout double — the default Transfer
    // Lebensohl bids the 3♠ cue (Stayman) to find the heart fit, rather than
    // jumping blind to 4♥.
    assert_eq!(
        best_call(
            &system,
            &[call(2, Strain::Spades), Call::Double, Call::Pass],
            "A32.KQ54.K32.Q92"
        ),
        call(3, Strain::Spades),
    );
}

/// Recognition (default, `agreements.competition.delayed_cue` off): a partner who plays the delayed
/// cue — `(2♠) X - 2NT - 3♣ - 3♠` = Stayman with a spade stopper — is answered
/// even though the bot never bids it itself. With four hearts the answerer shows
/// the fit (4♥, since 3♥ is below the 3♠ cue).
#[test]
fn test_recognize_delayed_cue_major_fit() {
    let system = partnership();
    let auction = [
        call(2, Strain::Spades),
        Call::Double,
        Call::Pass,
        call(2, Strain::Notrump),
        Call::Pass,
        call(3, Strain::Clubs),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
    ];
    // Doubler with four hearts opposite the delayed cue → 4♥ (the fit).
    assert_eq!(
        best_call(&system, &auction, "32.KQ54.AK32.Q92"),
        call(4, Strain::Hearts),
    );
    // No four-card major → 3NT (partner promised the spade stopper).
    assert_eq!(
        best_call(&system, &auction, "K2.KJ2.AQ32.KJ32"),
        call(3, Strain::Notrump),
    );
}

/// The same advance machinery answers over a one-level opening: (1♦) X -
/// with a weak five-card major → cheapest-level natural advance 1♠
#[test]
fn test_advance_double_over_one_bid() {
    let system = partnership();
    // 6 HCP, five spades — pick the major at the one level
    assert_eq!(
        best_call(
            &system,
            &[call(1, Strain::Diamonds), Call::Double, Call::Pass],
            "KQJ54.432.32.432"
        ),
        call(1, Strain::Spades),
    );
}

// --- Woolsey completion knobs -----------------------------------------------

/// Our Woolsey defense to their 1NT, with the two completion knobs set
fn woolsey(sit: bool, tails: bool) -> Agreements {
    let mut agreements = Agreements::default();
    agreements.decision.reading.notrump_defense = pons::bidding::american::NotrumpDefense::Woolsey;
    agreements.defense.woolsey_muiderberg_sit = sit;
    agreements.defense.woolsey_tails = tails;
    agreements
}

/// (1NT) 2♥ (X) with a doubleton heart: `defense.woolsey_muiderberg_sit` sits
/// 2♥x (the 5-2 fit); off, the advancer escapes through the 2NT minor-ask
#[test]
fn test_woolsey_muiderberg_sit_toggle() {
    let auction = [
        call(1, Strain::Notrump),
        call(2, Strain::Hearts),
        Call::Double,
    ];
    let hand = "Q432.32.J432.J43";
    assert_eq!(
        best_call(&american(&woolsey(true, false)).bind(), &auction, hand),
        Call::Pass
    );
    assert_eq!(
        best_call(&american(&woolsey(false, false)).bind(), &auction, hand),
        call(2, Strain::Notrump)
    );
}

/// (1NT) 2♦ (2♥) with spade tolerance: `defense.woolsey_tails` bids
/// the 2♠ pass-or-correct (BBA's call); off, the floor passes
#[test]
fn test_woolsey_tails_toggle() {
    let auction = [
        call(1, Strain::Notrump),
        call(2, Strain::Diamonds),
        call(2, Strain::Hearts),
    ];
    let hand = "KJ432.32.J43.Q43";
    assert_eq!(
        best_call(&american(&woolsey(false, true)).bind(), &auction, hand),
        call(2, Strain::Spades)
    );
    assert_eq!(
        best_call(&american(&woolsey(false, false)).bind(), &auction, hand),
        Call::Pass
    );
}

// --- DONT-style runout after (1NT) X (XX) ----------------------------------

/// `(1NT) X (XX)` with `defense.xx_dont_runout` on, played call by call: a
/// broke 4-3-3-3 makes the forcing pass, the doubler relays `2♣`, the advancer
/// names its four-card suit, and the doubler sits; a 4-4 two-suiter bids its
/// two-suiter directly instead, and the doubler rescues a doubled one with the
/// SOS redouble.
#[test]
fn test_xx_dont_runout_end_to_end() {
    let mut agreements = Agreements::default();
    agreements.defense.xx_dont_runout = true;
    let system = american(&agreements).bind();
    let (nt, p, x, xx) = (
        call(1, Strain::Notrump),
        Call::Pass,
        Call::Double,
        Call::Redouble,
    );
    let (c2, h2, s2) = (
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        call(2, Strain::Spades),
    );
    let advancer = "J432.432.432.432";
    let doubler = "AKQ2.KQ5.AJ4.932";

    let mut auction = vec![nt, x, xx];
    assert_eq!(best_call(&system, &auction, advancer), p);
    auction.extend([p, p]);
    assert_eq!(best_call(&system, &auction, doubler), c2);
    auction.extend([c2, p]);
    assert_eq!(best_call(&system, &auction, advancer), s2);
    auction.extend([s2, x]);
    assert_eq!(best_call(&system, &auction, doubler), p);

    // Both majors 4-4: 2♥ at once; doubled, a doubler short in hearts
    // corrects to spades rather than redoubling.
    assert_eq!(best_call(&system, &[nt, x, xx], "Q432.J432.432.32"), h2);
    assert_eq!(
        best_call(&system, &[nt, x, xx, h2, x], "AQ32.KQ5.K43.Q32"),
        s2
    );
    // Clubs and hearts: 2♣; doubled, a two-club doubler redoubles SOS and
    // the advancer bids its hearts.
    assert_eq!(best_call(&system, &[nt, x, xx], "32.Q432.32.J5432"), c2);
    assert_eq!(
        best_call(&system, &[nt, x, xx, c2, x], "AQ32.KQ5.KJ43.92"),
        xx
    );
    assert_eq!(
        best_call(&system, &[nt, x, xx, c2, x, xx, p], "32.Q432.32.J5432"),
        h2
    );
}

/// `- - (2♠) X - ?`: the weak hand converts the double over a third-seat
/// weak two and relays over a weak two in any other seat
#[test]
fn test_advance_sohl_forced_skips_third_seat() {
    let weak = "J432.9764.K9.975";
    let system = american(&Agreements::default()).bind();
    let third = [
        Call::Pass,
        Call::Pass,
        call(2, Strain::Spades),
        Call::Double,
        Call::Pass,
    ];
    assert_eq!(best_call(&system, &third, weak), Call::Pass);
    for passes in [0, 1, 3] {
        let mut auction = vec![Call::Pass; passes];
        auction.extend([call(2, Strain::Spades), Call::Double, Call::Pass]);
        assert_eq!(
            best_call(&system, &auction, weak),
            Call::Bid(Bid::new(2, Strain::Notrump)),
            "{passes} leading passes",
        );
    }
}
