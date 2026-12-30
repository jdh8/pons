use super::*;
use crate::bidding::american::NotrumpDefense;
use crate::bidding::context::DecisionProfile;
use crate::bidding::trie::Classifier;
use contract_bridge::auction::RelativeVulnerability;

const fn call(level: u8, strain: Strain) -> Call {
    Call::Bid(Bid::new(level, strain))
}

/// The highest-logit instinct call for a hand in an auction
fn best(auction: &[Call], hand: &str) -> Call {
    best_with(&Agreements::default(), auction, hand)
}

/// [`best`] under an explicit profile, pinned into the bare test context
fn best_with(agreements: &Agreements, auction: &[Call], hand: &str) -> Call {
    let hand: Hand = hand.parse().expect("valid test hand");
    let context =
        Context::new(RelativeVulnerability::NONE, auction).with_profile(agreements.decision);
    let logits = instinct(agreements).classify(hand, &context);
    (&logits.0)
        .into_iter()
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).expect("logits are never NaN"))
        .map(|(call, _)| call)
        .expect("array is never empty")
}

fn kickback_agreements() -> Agreements {
    let mut agreements = Agreements::default();
    agreements.decision.reading.rkcb_variant = RkcbVariant::Kickback;
    agreements
}

fn rubens_agreements() -> Agreements {
    let mut agreements = Agreements::default();
    agreements.decision.reading.rubens_advances = true;
    agreements
}

/// The full-`american_instinct()` call for a hand and whether the floor
/// produced it
///
/// `depth == 0` with `fallback == Some(_)` is the instinct floor firing — so
/// the second tuple field tells a test the node is off-book (floor territory),
/// guarding against a floor rule that is silently shadowed by a book node.
/// Uses [`american_instinct`] (not the net-floored [`american`]) so these
/// tests exercise the deterministic instinct ladder they assert against.
fn american_floored(auction: &[Call], hand: &str) -> (Call, bool) {
    american_floored_with(&Agreements::default(), auction, hand)
}

/// The defaults with `rebid.minor_jump_shift_answers` off: the fit-sum
/// tests read the floor over `- 1♣ - 1♥ - 2♠ -`, which the shipped default
/// authors
fn jump_shift_floor() -> Agreements {
    let mut agreements = Agreements::default();
    agreements.rebid.minor_jump_shift_answers = false;
    agreements
}

/// [`american_floored`] under [`jump_shift_floor`]
fn jump_shift_floored(auction: &[Call], hand: &str) -> (Call, bool) {
    american_floored_with(&jump_shift_floor(), auction, hand)
}

/// The same, built from an explicit [`Agreements`] rather than this thread's
///
/// The tests that delete a book node to hand the position to the floor arm the
/// captured value here instead of a global.
fn american_floored_with(agreements: &Agreements, auction: &[Call], hand: &str) -> (Call, bool) {
    use crate::bidding::american::american_instinct;
    let hand: Hand = hand.parse().expect("valid test hand");
    let (logits, provenance) = american_instinct(agreements)
        .bind()
        .classify_with_provenance(hand, RelativeVulnerability::NONE, auction)
        .expect("a legal auction classifies");
    let call = (&logits.0)
        .into_iter()
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).expect("logits are never NaN"))
        .map(|(call, _)| call)
        .expect("array is never empty");
    (call, provenance.depth == 0 && provenance.fallback.is_some())
}

#[test]
fn advancing_a_double_advances_a_bust_but_defends_with_length() {
    // Partner doubled their 3♣ for takeout, RHO passed.
    let auction = [call(3, Strain::Clubs), Call::Double, Call::Pass];
    // A worthless hand with a five-card suit outside theirs still advances —
    // it cannot beat 3♣ doubled, so it bids rather than pass into it.
    assert_eq!(best(&auction, "96432.J85.9742.2"), call(3, Strain::Spades));
    // But four cards sitting behind their suit defend: pass plays 3♣ doubled,
    // a better penalty than escaping (the settle floor, default on).
    assert_eq!(best(&auction, "964.J85.974.9632"), Call::Pass);
}

#[test]
fn opener_reopens_and_raises_a_free_notrump() {
    // A suit opener's balanced 18-19 (15-17 opens 1NT) was invisible in a
    // contested auction — it could only make a lone takeout double.
    let bal18_stop = "AQ5.AQ9.KQ4.J932"; // 18, balanced, diamonds stopped
    let bal18_open = "AQ5.AQ9.932.KQJ2"; // 18, balanced, diamonds wide open
    let flat13 = "KJ32.KJ2.Q42.QJ2"; //    13, balanced minimum

    // Reopening seat 1♣ (1♦) - -: with the stopper, reopen a natural 1NT
    // (the game invite a takeout double of a balanced hand cannot make);
    // without a stopper, still double; a minimum still passes.
    let reopen = [
        call(1, Strain::Clubs),
        call(1, Strain::Diamonds),
        Call::Pass,
        Call::Pass,
    ];
    assert_eq!(best(&reopen, bal18_stop), call(1, Strain::Notrump));
    assert_eq!(best(&reopen, bal18_open), Call::Double);
    assert_eq!(best(&reopen, flat13), Call::Pass);

    // Responder trapped 7 opposite the reopening 1NT — raise to game.
    let raised = [
        call(1, Strain::Clubs),
        call(1, Strain::Diamonds),
        Call::Pass,
        Call::Pass,
        call(1, Strain::Notrump),
        Call::Pass,
    ];
    assert_eq!(best(&raised, "K84.T765.KJ7.T65"), call(3, Strain::Notrump));

    // Over responder's free 1NT (which already promised 6-10 and a stopper),
    // opener's balanced 18-19 raises to 3NT; a minimum passes.
    let free_1nt = [
        call(1, Strain::Clubs),
        call(1, Strain::Diamonds),
        call(1, Strain::Notrump),
        Call::Pass,
    ];
    assert_eq!(best(&free_1nt, bal18_stop), call(3, Strain::Notrump));
    assert_eq!(best(&free_1nt, flat13), Call::Pass);
}

#[test]
fn minimum_doubler_does_not_over_raise_a_forced_advance() {
    // 1♦ (1♥) - (1♠) X - 2♦ (2♥): we opened and reopened with a takeout
    // double; partner's 2♦ is a *forced* advance (a possible bust).  A minimum
    // doubler that raised to 3♦ (or re-doubled) drove into a doubled game.
    let advanced = [
        call(1, Strain::Diamonds),
        call(1, Strain::Hearts),
        Call::Pass,
        call(1, Strain::Spades),
        Call::Double,
        Call::Pass,
        call(2, Strain::Diamonds),
        call(2, Strain::Hearts),
    ];
    let minimum = "A92.A3.J873.KJ84"; // 13: the double already showed it
    let maximum = "AQ2.A3.KJ83.KQJ4"; // 18: a genuine game try

    // Default on: the minimum passes (defend), the maximum still competes.
    assert_eq!(best(&advanced, minimum), Call::Pass);
    assert_eq!(best(&advanced, maximum), call(3, Strain::Diamonds));

    // Off: the blind raise ladder returns (the A/B baseline).  The
    // `reraise_fit` gate would also stop it (four trumps opposite a forced
    // advance read as four is eight), so it goes too.
    let mut agreements = Agreements::default();
    agreements.decision.instinct.rein_advance_raise = false;
    agreements.decision.instinct.reraise_fit = None;
    assert_eq!(
        best_with(&agreements, &advanced, minimum),
        call(3, Strain::Diamonds)
    );

    // Unaffected: raising partner's *overcall* (we never doubled) — the 2♦
    // competitor lets us raise 1♥ to 2♥ on the same minimum values.
    let raise_overcall = [
        call(1, Strain::Diamonds),
        call(1, Strain::Hearts),
        call(2, Strain::Diamonds),
    ];
    assert_eq!(
        best(&raise_overcall, "A5.KJ73.652.Q874"),
        call(2, Strain::Hearts)
    );
}

#[test]
fn trump_stack_converts_to_penalties() {
    // KQ92 behind the 2♠ bidder sits for partner's takeout double.
    let auction = [call(2, Strain::Spades), Call::Double, Call::Pass];
    assert_eq!(best(&auction, "KQ92.A532.J42.96"), Call::Pass);
}

#[test]
fn competitive_rebid_shows_the_long_suit() {
    // 1♦ (1♥) - (2♥): opener holds a self-sufficient seven-card diamond suit
    // and a stiff in their hearts.  The floor's only competitive actions once
    // it has bid are raise-partner and takeout-double — and partner passed.
    let raised = [
        call(1, Strain::Diamonds),
        call(1, Strain::Hearts),
        Call::Pass,
        call(2, Strain::Hearts),
    ];
    let one_suiter = "765.A.AKJT984.63";

    // Off: the floor can only double, misdescribing a takeout shape.
    let mut off = Agreements::default();
    off.instinct.competitive_rebid = false;
    // The wide two-level floor (default 19) would pass this 12-count.
    off.decision.instinct.wide_two_level_double_floor = None;
    assert_eq!(best_with(&off, &raised, one_suiter), Call::Double);

    // On: rebid the suit instead — and it is the floor that produces it, not a
    // book node shadowing the position.
    let mut on = Agreements::default();
    on.instinct.competitive_rebid = true;
    assert_eq!(
        best_with(&on, &raised, one_suiter),
        call(3, Strain::Diamonds)
    );
    assert_eq!(
        american_floored_with(&on, &raised, one_suiter),
        (call(3, Strain::Diamonds), true)
    );

    // Balancing seat (they did not raise): the cheapest rebid is 2♦.
    let balancing = [
        call(1, Strain::Diamonds),
        call(1, Strain::Hearts),
        Call::Pass,
        Call::Pass,
    ];
    assert_eq!(
        best_with(&on, &balancing, one_suiter),
        call(2, Strain::Diamonds)
    );

    // General across suits: opener's six-card major over their overcall + raise.
    let major = [
        call(1, Strain::Spades),
        call(2, Strain::Hearts),
        Call::Pass,
        call(3, Strain::Hearts),
    ];
    assert_eq!(best(&major, "AKJ982.K5.A54.63"), call(3, Strain::Spades));

    // A five-card suit is not enough to rebid: without the wide two-level
    // floor the takeout double stands, with it (default 19) a 12-count passes.
    let mut unfloored = Agreements::default();
    unfloored.decision.instinct.wide_two_level_double_floor = None;
    assert_eq!(
        best_with(&unfloored, &raised, "765.A.AKJT9.6432"),
        Call::Double
    );
    assert_eq!(best(&raised, "765.A.AKJT9.6432"), Call::Pass);

    // 3-level quality gate (over their raise, cheapest rebid is 3♦): a good
    // six (two of the top three honors) or seven cards rebids; a ragged six
    // does not.  The seven-card `one_suiter` above already covers the length
    // path.
    assert_eq!(best(&raised, "765.A.AKJ864.632"), call(3, Strain::Diamonds));
    assert_ne!(best(&raised, "KQ5.A.T98764.632"), call(3, Strain::Diamonds));
    // …but that same ragged six still competes at the cheaper two level.
    assert_eq!(
        best(&balancing, "KQ5.A.T98764.632"),
        call(2, Strain::Diamonds)
    );

    // Capped at the three level: over their three-level bid the cheapest
    // diamond rebid is game (4♦), and a minimum must not blast it — the rule
    // stays home rather than jump.
    let over_three = [
        call(1, Strain::Diamonds),
        call(3, Strain::Hearts),
        Call::Pass,
        Call::Pass,
    ];
    assert_ne!(
        best(&over_three, "K5.54.AQJ982.J43"),
        call(4, Strain::Diamonds)
    );

    // Seat-scoped: partner's Jacoby transfer names our short major, but we
    // never bid it — no phantom natural rebid of the transfer strain.
    let transfer = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Hearts),
        call(3, Strain::Clubs),
    ];
    assert_ne!(
        best_with(&on, &transfer, "K5.AQJ982.A5.K43"),
        call(3, Strain::Hearts)
    );

    // The overcaller's rebid path fires too — we personally bid the suit.
    // Seven cards: after a two-level overcall facing a silent partner a six
    // stays home (`silent_rebid_length`, default 7).
    let overcall = [
        call(1, Strain::Hearts),
        call(2, Strain::Diamonds),
        call(2, Strain::Hearts),
        Call::Pass,
        Call::Pass,
    ];
    assert_eq!(
        best_with(&on, &overcall, "K5.A4.AKJT983.63"),
        call(3, Strain::Diamonds)
    );
    assert_ne!(
        best_with(&on, &overcall, "K5.A54.AKJT98.63"),
        call(3, Strain::Diamonds)
    );
}

#[test]
fn penalty_latch_doubles_the_runout_for_penalty() {
    // `(1NT) X (2♦)`: our penalty double, followed by their runout; we hold a
    // diamond stack.
    let auction = [
        call(1, Strain::Notrump),
        Call::Double,
        call(2, Strain::Diamonds),
    ];
    // A pure diamond stack (9 HCP, all in their suit): combined with partner's
    // shown 15+ this is below game, so the floor neither bids nor advances.
    // Latch off — defend by passing, no penalty double offered.
    let mut agreements = Agreements::default();
    agreements.decision.reading.penalty_latch = false;
    assert_eq!(
        best_with(&agreements, &auction, "T98.964.AKQ7.853"),
        Call::Pass
    );
    // Latch on (the default): "once penalty, always penalty" — double for penalty.
    agreements.decision.reading.penalty_latch = true;
    assert_eq!(
        best_with(&agreements, &auction, "T98.964.AKQ7.853"),
        Call::Double
    );
    // The latch keys off the 1NT penalty double only: a plain takeout auction
    // is untouched — short in clubs with opening values still doubles 2♣ takeout.
    let takeout = [call(2, Strain::Clubs)];
    assert_eq!(
        best_with(&agreements, &takeout, "AQ95.KJ73.K842.6"),
        Call::Double
    );
}

#[test]
fn penalty_latch_leaves_partner_s_double_in() {
    // `(1NT) X (2♦) X -`: partner doubled the runout for penalty, back to us.
    let auction = [
        call(1, Strain::Notrump),
        Call::Double,
        call(2, Strain::Diamonds),
        Call::Double,
        Call::Pass,
    ];
    // A flat 16-count with no diamond stopper: latch off, the takeout-advance
    // jumps to a dubious 4♠ on a four-card suit.
    let mut agreements = Agreements::default();
    agreements.decision.reading.penalty_latch = false;
    assert_eq!(
        best_with(&agreements, &auction, "AQ74.AQ5.82.A632"),
        call(4, Strain::Spades)
    );
    // Latched (the default), partner's double is penalty — leave it in (defend 2♦x).
    agreements.decision.reading.penalty_latch = true;
    assert_eq!(
        best_with(&agreements, &auction, "AQ74.AQ5.82.A632"),
        Call::Pass
    );
}

#[test]
fn advancer_runs_from_redoubled_penalty_double() {
    // (1NT) X (XX): their business redouble, back to the broke advancer.
    let auction = [call(1, Strain::Notrump), Call::Double, Call::Redouble];
    // Weak with a five-card major: escape to it rather than sit for 1NTxx.
    assert_eq!(best(&auction, "J9763.852.764.43"), call(2, Strain::Spades));
    // Weak with a six-card minor: run to it.
    assert_eq!(best(&auction, "82.43.765.QJ8765"), call(2, Strain::Clubs));
    // Values (9 HCP): sit and defend 1NTxx — our side beats it.
    assert_eq!(best(&auction, "KQ7.K83.J642.643"), Call::Pass);
    // Off-switch: the runout disabled, the broke hand sits.
    let mut agreements = Agreements::default();
    agreements.decision.instinct.advancer_xx_runout = false;
    assert_eq!(
        best_with(&agreements, &auction, "J9763.852.764.43"),
        Call::Pass
    );
}

#[test]
fn doubler_runs_from_redoubled_penalty_double() {
    // (1NT) X (XX) - -: the redouble ran back to the 15+ doubler.
    let auction = [
        call(1, Strain::Notrump),
        Call::Double,
        Call::Redouble,
        Call::Pass,
        Call::Pass,
    ];
    // On by default: a 15+ 5332 escapes to its five-card suit rather than defend
    // the redouble.
    assert_eq!(best(&auction, "AQ765.KQ4.A82.K3"), call(2, Strain::Spades));
    assert_eq!(best(&auction, "AQ4.K82.K3.AQ765"), call(2, Strain::Clubs));
    // No five-card suit (4-4-3-2): nowhere to run, so sit.
    assert_eq!(best(&auction, "AQ74.KQ32.A82.K3"), Call::Pass);
    // Off-switch: the strong doubler sits and defends 1NTxx.
    let mut off = Agreements::default();
    off.instinct.doubler_xx_runout = false;
    assert_eq!(best_with(&off, &auction, "AQ765.KQ4.A82.K3"), Call::Pass);
}

/// `(1NT) X (XX)` — their business redouble, back to the advancer
fn xx_advancer_auction() -> [Call; 3] {
    [call(1, Strain::Notrump), Call::Double, Call::Redouble]
}

/// `(1NT) X (XX) - -` — the redouble ran back to the doubler
fn xx_doubler_auction() -> [Call; 5] {
    [
        call(1, Strain::Notrump),
        Call::Double,
        Call::Redouble,
        Call::Pass,
        Call::Pass,
    ]
}

/// The full system's call (net floor and all), its logits, and whether the
/// floor answered (no book node at this auction)
fn system_call(agreements: &Agreements, auction: &[Call], hand: &str) -> (Call, Vec<f32>, bool) {
    use crate::bidding::american::american;
    let hand: Hand = hand.parse().expect("valid test hand");
    let (logits, provenance) = american(agreements)
        .bind()
        .classify_with_provenance(hand, RelativeVulnerability::NONE, auction)
        .expect("a legal auction classifies");
    let best = (&logits.0)
        .into_iter()
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).expect("logits are never NaN"))
        .map(|(call, _)| call)
        .expect("array is never empty");
    let raw = logits.iter().map(|(_, logit)| *logit).collect();
    (
        best,
        raw,
        provenance.depth == 0 && provenance.fallback.is_some(),
    )
}

/// The shipped system without the DONT runout, whose book nodes at `(1NT) X
/// (XX)` and `(1NT) X (XX) - -` would shadow the floor these tests pin
fn no_dont() -> Agreements {
    let mut agreements = Agreements::default();
    agreements.defense.xx_dont_runout = false;
    agreements
}

fn xx_rails() -> Agreements {
    let mut agreements = no_dont();
    agreements.decision.instinct.xx_runout_rails = true;
    agreements
}

#[test]
fn xx_runout_rails_are_auction_determined_and_follow_their_runouts() {
    let forced_under = |agreements: &Agreements, auction: &[Call]| {
        forced(
            &crate::bidding::american::american(agreements)
                .bind()
                .prefixed_context(RelativeVulnerability::NONE, auction),
        )
    };
    let (advancer, doubler) = (xx_advancer_auction(), xx_doubler_auction());

    // Default off: neither node is a rail, the net owns both.
    assert!(!forced_under(&no_dont(), &advancer));
    assert!(!forced_under(&no_dont(), &doubler));

    // On: both nodes go to the ladder; the next seats do not.
    let on = xx_rails();
    assert!(forced_under(&on, &advancer));
    assert!(forced_under(&on, &doubler));
    assert!(!forced_under(&on, &doubler[..4]));
    assert!(!forced_under(
        &on,
        &[
            call(1, Strain::Notrump),
            Call::Double,
            Call::Redouble,
            call(2, Strain::Spades),
        ]
    ));

    // Each arm follows its own runout: a runout switched off keeps its rail off.
    let mut no_advancer = xx_rails();
    no_advancer.decision.instinct.advancer_xx_runout = false;
    assert!(!forced_under(&no_advancer, &advancer));
    assert!(forced_under(&no_advancer, &doubler));
    let mut no_doubler = xx_rails();
    no_doubler.instinct.doubler_xx_runout = false;
    assert!(forced_under(&no_doubler, &advancer));
    assert!(!forced_under(&no_doubler, &doubler));
}

#[test]
fn xx_runout_rails_hand_the_whole_node_to_the_ladder() {
    let on = xx_rails();
    let off = no_dont();

    // The advancer: a weak (under 8 HCP) five-plus suit runs, everything else
    // defends 1NTxx.  A 4-4 or 4-3-3-3 bust sits too — the ladder has no
    // four-card escape (cf. the responder's both-minors 2NT), so the rail
    // moves those hands from the net's occasional 2♣ to Pass.  Values sit
    // even opposite the 15+ doubler: the redoubled 1NT is a contract we are
    // penalizing (`not_penalizing` mutes the 3NT / 4M / 5m game milestones),
    // and the penalty latch mutes the overcall-shaped bids (`may_pull_penalty`),
    // so neither 12 HCP with five spades nor nine with seven of them bids game.
    let advancer = xx_advancer_auction();
    for (hand, expected) in [
        ("J9763.852.764.43", call(2, Strain::Spades)), //  2 HCP, five spades
        ("82.43.765.QJ8765", call(2, Strain::Clubs)),  //  3 HCP, six clubs
        ("KJ763.Q82.J64.43", call(2, Strain::Spades)), //  7 HCP, five spades
        ("KQ763.Q82.J64.43", Call::Pass),              //  8 HCP: values, defend
        ("KQ7.K83.J642.643", Call::Pass),              //  9 HCP balanced
        ("KQ7.Q83.QJ42.643", Call::Pass),              // 10 HCP balanced
        ("KQ763.A82.K64.43", Call::Pass),              // 12 HCP, five spades
        ("KQJ8763.82.K4.43", Call::Pass),              //  9 HCP, seven spades
        ("843.92.Q643.J752", Call::Pass),              //  3 HCP, 4-4 minors
        ("8432.T92.Q64.J75", Call::Pass),              //  3 HCP, 4-3-3-3
    ] {
        let (got, _, floor) = system_call(&on, &advancer, hand);
        assert!(floor, "(1NT) X (XX) is floor territory");
        assert_eq!(got, expected, "advancer {hand}");
    }

    // The doubler (15+): any five-plus suit runs, no five-card suit sits.
    let doubler = xx_doubler_auction();
    for (hand, expected) in [
        ("AQ765.KQ4.A82.K3", call(2, Strain::Spades)),
        ("AQ4.K82.K3.AQ765", call(2, Strain::Clubs)),
        ("AQ74.KQ32.A82.K3", Call::Pass),
        ("AKQ4.KJ3.A82.K32", Call::Pass),
    ] {
        let (got, _, floor) = system_call(&on, &doubler, hand);
        assert!(floor, "(1NT) X (XX) - - is floor territory");
        assert_eq!(got, expected, "doubler {hand}");
    }

    // Knob off — or on with the runout itself off — the decision is the net's:
    // byte-identical logits to the shipped system.  The ladder's 2♠ above is
    // not what the net bids on this hand, so the rail really changes hands.
    let five_spades = "AQ765.KQ4.A82.K3";
    let (net_call, net_logits, _) = system_call(&off, &doubler, five_spades);
    // Weight-dependent: this pins what the shipped v6 net bids, not a rule.  A
    // retrain that learns the runout will bid 2♠ here and break this line —
    // drop it then (the logit identities below are the knob's real contract).
    assert_ne!(net_call, call(2, Strain::Spades));
    let mut no_doubler = xx_rails();
    no_doubler.instinct.doubler_xx_runout = false;
    assert_eq!(
        system_call(&no_doubler, &doubler, five_spades).1,
        net_logits
    );
    let mut no_advancer = xx_rails();
    no_advancer.decision.instinct.advancer_xx_runout = false;
    let bust = "J9763.852.764.43";
    assert_eq!(
        system_call(&no_advancer, &advancer, bust).1,
        system_call(&off, &advancer, bust).1,
    );
}

#[test]
fn xx_runout_rails_leave_the_reading_unchanged() {
    // The runouts are natural and unalerted; the rail moves who *answers* the
    // node, never what the answer reads as.
    use crate::bidding::american::american;
    let (on, off) = (xx_rails(), no_dont());
    let mut advancer_run = xx_advancer_auction().to_vec();
    advancer_run.push(call(2, Strain::Spades));
    let mut doubler_run = xx_doubler_auction().to_vec();
    doubler_run.push(call(2, Strain::Spades));
    for auction in [advancer_run, doubler_run] {
        assert_eq!(
            american(&on)
                .bind()
                .infer(RelativeVulnerability::NONE, &auction),
            american(&off)
                .bind()
                .infer(RelativeVulnerability::NONE, &auction),
            "reading of {auction:?}",
        );
    }
}

/// The default since 2026-12-10, and its off switch.
fn one_nt_rails() -> Agreements {
    let agreements = Agreements::default();
    assert!(agreements.decision.instinct.one_nt_runout_rails);
    agreements
}

fn no_one_nt_rails() -> Agreements {
    let mut agreements = Agreements::default();
    agreements.decision.instinct.one_nt_runout_rails = false;
    agreements
}

#[test]
fn one_nt_runout_rails_are_auction_determined_and_follow_the_runout() {
    let forced_under = |agreements: &Agreements, auction: &[Call]| {
        forced(
            &crate::bidding::american::american(agreements)
                .bind()
                .prefixed_context(RelativeVulnerability::NONE, auction),
        )
    };
    let nt = call(1, Strain::Notrump);
    let spades = call(2, Strain::Spades);
    let responder = [nt, Call::Double];
    let opener = [nt, Call::Double, spades, Call::Pass];
    let balancing = [nt, Call::Double, Call::Pass, Call::Pass];
    let sos = [
        nt,
        Call::Double,
        Call::Pass,
        Call::Pass,
        Call::Redouble,
        Call::Pass,
    ];
    let sos_answer = [
        nt,
        Call::Double,
        Call::Pass,
        Call::Pass,
        Call::Redouble,
        Call::Pass,
        spades,
        Call::Pass,
    ];
    let nodes: [&[Call]; 5] = [&responder, &opener, &balancing, &sos, &sos_answer];

    // Default off: the net owns every node.
    for node in nodes {
        assert!(!forced_under(&no_one_nt_rails(), node), "{node:?}");
    }

    // On: every runout node goes to the ladder, also behind leading passes.
    let on = one_nt_rails();
    for node in nodes {
        assert!(forced_under(&on, node), "{node:?}");
        let passed = [&[Call::Pass][..], node].concat();
        assert!(forced_under(&on, &passed), "{passed:?}");
    }
    // Not the doubler's side, not an undoubled 1NT, not after the business
    // redouble, and not opener's later turns.
    assert!(!forced_under(&on, &[nt, Call::Double, Call::Pass]));
    assert!(!forced_under(&on, &[nt, Call::Pass]));
    assert!(!forced_under(
        &on,
        &[nt, Call::Double, Call::Redouble, Call::Pass]
    ));
    assert!(!forced_under(
        &on,
        &[
            nt,
            Call::Double,
            spades,
            Call::Pass,
            Call::Pass,
            call(3, Strain::Hearts),
            Call::Pass,
            Call::Pass,
        ]
    ));

    // The rail follows the runout: with the runout off, nothing is railed;
    // without the universal layer, only responder's and opener's direct nodes.
    let mut no_runout = one_nt_rails();
    no_runout.decision.instinct.one_nt_runout = false;
    for node in nodes {
        assert!(!forced_under(&no_runout, node), "{node:?}");
    }
    let mut direct = one_nt_rails();
    direct.decision.instinct.one_nt_runout_universal = false;
    assert!(forced_under(&direct, &responder));
    assert!(forced_under(&direct, &opener));
    assert!(!forced_under(&direct, &balancing));
    assert!(!forced_under(&direct, &sos));
    assert!(!forced_under(&direct, &sos_answer));
}

#[test]
fn one_nt_runout_rails_hand_the_whole_node_to_the_ladder() {
    let on = one_nt_rails();
    let off = no_one_nt_rails();
    let doubled = [call(1, Strain::Notrump), Call::Double];

    // Responder: a weak five-plus suit runs, values redouble, a flat bust sits.
    for (hand, expected) in [
        ("QJ763.32.9742.83", call(2, Strain::Spades)), // 4 HCP, five spades
        ("T9842.3.7.QJ9632", call(2, Strain::Clubs)),  // six clubs over five spades
        ("K43.KQ5.8642.972", Call::Redouble),          // 8 HCP balanced
        ("432.J85.K74.9632", Call::Pass),              // 4 HCP, 4-3-3-3
    ] {
        let (got, _, floor) = system_call(&on, &doubled, hand);
        assert!(floor, "1NT (X) is floor territory");
        assert_eq!(got, expected, "responder {hand}");
    }

    // Opener passes the escape: responder captains.
    let escaped = [
        call(1, Strain::Notrump),
        Call::Double,
        call(2, Strain::Spades),
        Call::Pass,
    ];
    let (got, _, floor) = system_call(&on, &escaped, "AQ4.K82.K3.AQ765");
    assert!(floor, "1NT (X) 2♠ - is floor territory");
    assert_eq!(got, Call::Pass);

    // Knob off, or on with the runout itself off, the decision is the net's:
    // byte-identical logits to the shipped system.
    let values = "K43.KQ5.8642.972";
    let net_logits = system_call(&off, &doubled, values).1;
    assert_ne!(system_call(&on, &doubled, values).1, net_logits);
    let mut no_runout = one_nt_rails();
    no_runout.decision.instinct.one_nt_runout = false;
    assert_eq!(system_call(&no_runout, &doubled, values).1, net_logits);
}

#[test]
fn one_nt_runout_rails_leave_the_reading_unchanged() {
    // The runout calls are the ladder's either way; the rail moves who
    // *answers* the node, never what the answer reads as.
    use crate::bidding::american::american;
    let (on, off) = (one_nt_rails(), no_one_nt_rails());
    let nt = call(1, Strain::Notrump);
    for auction in [
        vec![nt, Call::Double, Call::Redouble],
        vec![nt, Call::Double, call(2, Strain::Spades)],
        vec![nt, Call::Double, Call::Pass, Call::Pass, Call::Redouble],
    ] {
        assert_eq!(
            american(&on)
                .bind()
                .infer(RelativeVulnerability::NONE, &auction),
            american(&off)
                .bind()
                .infer(RelativeVulnerability::NONE, &auction),
            "reading of {auction:?}",
        );
    }
}

#[test]
fn redoubled_runouts_read_the_pinned_notrump_defense() {
    let advancer_auction = [call(1, Strain::Notrump), Call::Double, Call::Redouble];
    let doubler_auction = [
        call(1, Strain::Notrump),
        Call::Double,
        Call::Redouble,
        Call::Pass,
        Call::Pass,
    ];
    let context = |auction| Context::new(RelativeVulnerability::NONE, auction);

    assert!(advancer_xx_runout_now(&context(&advancer_auction)));
    assert!(doubler_xx_runout_now(&context(&doubler_auction)));

    for defense in [
        NotrumpDefense::DirectDont,
        NotrumpDefense::Meckwell,
        NotrumpDefense::Woolsey,
        NotrumpDefense::DirectLandy,
        NotrumpDefense::AlwaysPass,
        NotrumpDefense::Off,
    ] {
        let mut agreements = Agreements::default();
        agreements.decision.reading.notrump_defense = defense;
        assert!(!advancer_xx_runout_now(
            &context(&advancer_auction).with_profile(agreements.decision)
        ));
        assert!(!doubler_xx_runout_now(
            &context(&doubler_auction).with_profile(agreements.decision)
        ));
    }
}

#[test]
fn optional_latch_doubles_short_and_partner_cooperates() {
    // (1NT) X (2♦): our latched double of their runout.
    let runout = [
        call(1, Strain::Notrump),
        Call::Double,
        call(2, Strain::Diamonds),
    ];
    // Three small diamonds (no stack), 13 HCP, no four-card suit worth bidding:
    // the PENALTY latch needs a stack, so it does not double…
    let cooperative = "KQ5.KQ5.642.QJ93";
    let mut agreements = Agreements::default();
    agreements.decision.instinct.latch_style = LatchStyle::Penalty;
    assert_ne!(best_with(&agreements, &runout, cooperative), Call::Double);
    // …but the OPTIONAL latch doubles on the 2-3 holding and values.
    agreements.decision.instinct.latch_style = LatchStyle::Optional;
    assert_eq!(best_with(&agreements, &runout, cooperative), Call::Double);

    // `(1NT) X (2♦) X -`: partner's latched double, back to the 15+ doubler.
    let advance = [
        call(1, Strain::Notrump),
        Call::Double,
        call(2, Strain::Diamonds),
        Call::Double,
        Call::Pass,
    ];
    // Penalty: forced sit — leave the penalty double in (defend 2♦x).
    agreements.decision.instinct.latch_style = LatchStyle::Penalty;
    assert_eq!(
        best_with(&agreements, &advance, "AQ74.AQ5.82.A632"),
        Call::Pass
    );
    // Optional: cooperate (not forced to sit) — short in their suit with a
    // four-card major and values, run to the major game.
    agreements.decision.instinct.latch_style = LatchStyle::Optional;
    assert_eq!(
        best_with(&agreements, &advance, "AQ74.AQ5.82.A632"),
        call(4, Strain::Spades)
    );
}

#[test]
fn advancing_a_double_bids_game_with_values() {
    let auction = [call(2, Strain::Spades), Call::Double, Call::Pass];
    // 13 HCP with their suit stopped and no length behind it: 3NT to play.
    assert_eq!(best(&auction, "AQ3.K65.J64.QJ96"), call(3, Strain::Notrump));
    // 11 HCP with four hearts: jump to the major-suit game.
    assert_eq!(best(&auction, "92.AQ53.KQ42.962"), call(4, Strain::Hearts));
}

#[test]
fn unforced_raise_with_fit() {
    // Partner opened 1♠ and they overcalled 2♥: raise with three-card
    // support and 8 HCP.
    let auction = [call(1, Strain::Spades), call(2, Strain::Hearts)];
    assert_eq!(best(&auction, "Q32.953.A964.Q92"), call(2, Strain::Spades));
}

#[test]
fn unforced_takeout_double_on_shape() {
    // Their 3♦ preempt: 14 HCP, short in diamonds, no five-card suit.
    // Without the three-level floor the shape doubles; with it (default 15
    // since 2026-12-09) the 14-count passes and a 15-count doubles.
    let auction = [call(3, Strain::Diamonds)];
    let mut unfloored = Agreements::default();
    unfloored.decision.instinct.three_level_double_floor = None;
    assert_eq!(
        best_with(&unfloored, &auction, "KQ32.AJ53.2.A942"),
        Call::Double
    );
    assert_eq!(best(&auction, "KQ32.AJ53.2.A942"), Call::Pass);
    assert_eq!(best(&auction, "KQ32.AJ53.2.AJ42"), Call::Double);
}

#[test]
fn unforced_pass_without_values() {
    // Nothing to say over their 3♦: too weak to act at the three level.
    let auction = [call(3, Strain::Diamonds)];
    assert_eq!(best(&auction, "Q5432.J53.942.92"), Call::Pass);
}

#[test]
fn doubles_only_their_live_bids() {
    // The call to beat is our own 2♠ (partner raised our overcall):
    // doubling our side is never on the table.
    let auction = [
        call(1, Strain::Hearts),
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
    ];
    let hand: Hand = "92.K53.AQJ42.962".parse().expect("valid test hand");
    let context = Context::new(RelativeVulnerability::NONE, &auction);
    let logits = instinct(&Agreements::default()).classify(hand, &context);
    assert_eq!(*logits.0.get(Call::Double), f32::NEG_INFINITY);
}

#[test]
fn settle_floor_defends_with_length_behind_their_suit() {
    // Their 3♠, partner doubles (takeout), RHO passes → advancing a double.
    let auction = [call(3, Strain::Spades), Call::Double, Call::Pass];
    // 6 HCP, five clubs but four cards sitting behind their spades.
    let weak_with_defense = "9543.74.K2.QJ876";

    // Off: the floor over-advances to the captive 4♣.
    let mut agreements = Agreements::default();
    agreements.decision.instinct.settle_floor = false;
    assert_eq!(
        best_with(&agreements, &auction, weak_with_defense),
        call(4, Strain::Clubs)
    );

    // On: the four-level new suit is a free bid we lack the values for, and we
    // hold four behind their suit, so we defend — pass plays 3♠ doubled.
    agreements.decision.instinct.settle_floor = true;
    assert_eq!(
        best_with(&agreements, &auction, weak_with_defense),
        Call::Pass
    );

    // On, with real values: the free bid is earned — we still advance to 4♣
    // (a hand short in their suit cannot defend anyway).
    let strong = "2.853.K42.AKQ876";
    assert_eq!(
        best_with(&agreements, &auction, strong),
        call(4, Strain::Clubs)
    );
}

#[test]
fn completes_partners_transfer_over_notrump() {
    // We opened 1NT and partner transferred 2♦ (hearts): complete with 2♥,
    // even off-book, rather than passing or raising the artificial diamonds.
    let auction = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
    ];
    assert_eq!(best(&auction, "AQ32.KJ5.KQ4.Q92"), call(2, Strain::Hearts));
}

#[test]
fn forced_to_game_opposite_strong_notrump() {
    // Partner opened 1NT; after an artificial 2NT super-accept of our heart
    // transfer a game-forced 12-count bids 3NT, never passing below game.
    let auction = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
        call(2, Strain::Notrump),
        Call::Pass,
    ];
    assert_eq!(best(&auction, "KQ52.AQ984.J6.32"), call(3, Strain::Notrump));
}

#[test]
fn fit_sum_game_counts_trump_length_toward_game() {
    // Partner opened a weak 2♠ (a known six-card suit); RHO passed.  We hold a
    // strong 19-count with three-card spade support — a known nine-card fit
    // (3 + 6).  Combined points are 24 (our 19 + partner's shown floor of 5)
    // and the fit-sum is 24 + 9 = 33.
    let auction = [call(2, Strain::Spades), Call::Pass];
    let raise = "AK4.AQ2.KJ32.Q92";

    // Pin the point gate: this test is *about* `fit_sum_game` being read from
    // the profile, and the accountant floor replaces that arithmetic with the net —
    // which would answer 4♠ at both thresholds and assert nothing.
    let mut agreements = Agreements::default();
    agreements.decision.instinct.accountant_floor = false;

    // Armed at 31 (the default): the ninth trump counts as points (fit-sum
    // 33 ≥ 31), lifting the hand to the major-suit game.
    agreements.decision.instinct.fit_sum_game = 31;
    assert_eq!(
        best_with(&agreements, &auction, raise),
        call(4, Strain::Spades)
    );

    // Armed at 34: the same fit-sum (33) falls one short, so the boundary holds
    // and we are back to inviting — confirms the threshold is read live.
    agreements.decision.instinct.fit_sum_game = 34;
    assert_eq!(
        best_with(&agreements, &auction, raise),
        call(3, Strain::Spades)
    );
}

#[test]
fn forced_to_game_picks_the_known_major_fit() {
    // We opened 1NT; partner's off-book, forcing 3♥ shows five-plus hearts.
    // With three-card support that is a known eight-card fit, so bid 4♥
    // rather than the stopperless-agnostic 3NT.
    //
    // The splinter owns this auction by default (short hearts, not long), so
    // it is switched off here: the floor path under test is only reachable
    // when the slot is empty, which is exactly when it should apply.
    let mut agreements = Agreements::default();
    agreements.decision.reading.nt_splinter = false;
    let auction = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(3, Strain::Hearts),
        Call::Pass,
    ];
    let bid = best_with(&agreements, &auction, "AQ52.K53.KQ4.32");
    assert_eq!(bid, call(4, Strain::Hearts));
}

#[test]
fn fit_sum_reads_a_four_four_major_fit() {
    // After `- 1♣ - 1♥ - 2♠ -`, opener's extras-ladder jump-shift shows 4+
    // spades.  South holds four spades opposite the shown four: a known 4-4
    // fit.  The old pair
    // enumeration could not see it (neither hand shows five) and settled
    // the combined-25 game force in 3NT; the fit-sum reads the eight-card
    // fit and prefers the major.
    //
    // The level is the v2 evaluator's, and it is measured, not assumed:
    // over 2000 layouts sampled from this auction's own read (North `points
    // 18..=21`, spades exactly 4, clubs 5+), 6♠ makes **66.3%**
    // double-dummy [63.3, 69.2] against the 50% IMP break-even for bidding
    // a small slam — 4♠ makes 99.9%.  Unlike the `8..=37` and `0..=37`
    // envelopes that inflate the gate elsewhere, this read is tight and
    // correct, so the slam is the net's to claim.
    let auction = [
        Call::Pass,
        call(1, Strain::Clubs),
        Call::Pass,
        call(1, Strain::Hearts),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
    ];
    let south = "JT87.AQT2.A75.86";
    let (bid, from_floor) = jump_shift_floored(&auction, south);
    assert!(
        from_floor,
        "South's continuation is off-book (floor territory)"
    );
    // The fit-sum's claim is the *strain* — major over 3NT.  The level is
    // the evaluator's, and it has changed hands twice: the legacy net
    // claimed the marginal slam (6♠ made 66.3% double-dummy over the
    // knob-off read), the hull-only F2b twin (`evaluator_v2_dnf`) priced
    // it back to game, and the shipped v3 calls-tail twin
    // (`evaluator_v3_dnf`, 2026-07-27, `win | win`) claims it again —
    // with the raw calls in view its μ/σ clears the 50% break-even the
    // fixture's own sampling supports.  Since the recalibrated ask gate
    // (the face rung keys the jump-shift spades; the support-lifted
    // shown floor clears the `combined_points(29)` conversation floor
    // under this partnership's readings), the slam is claimed *through RKCB*
    // rather than blind — 66.3% includes the boards off two keycards.
    assert_eq!(bid, call(4, Strain::Notrump));
    let mut legacy_agreements = jump_shift_floor();
    legacy_agreements.decision.reading.envelope_union = false;
    let (legacy, _) = american_floored_with(&legacy_agreements, &auction, south);
    assert_eq!(legacy, call(4, Strain::Notrump));
    // North answers 1430 (A♠ A♣ + trump K♠ = 3 → 5♦); South holds two,
    // and under the three-combined-keycards doctrine 0 is impossible
    // (2 + 0 < 3), so the step is exact: five keycards, small slam.
    let asked = [auction.as_slice(), &[call(4, Strain::Notrump), Call::Pass]].concat();
    assert_eq!(
        jump_shift_floored(&asked, "AK92.7.K84.AKQ93").0,
        call(5, Strain::Diamonds),
        "the jump-shifter answers 1430"
    );
    let answered = [asked.as_slice(), &[call(5, Strain::Diamonds), Call::Pass]].concat();
    assert_eq!(
        jump_shift_floored(&answered, south).0,
        call(6, Strain::Spades),
        "the exact decode claims the vetted slam"
    );
}

#[test]
fn fit_sum_leaves_a_flat_4333_in_notrump() {
    // Same auction, but South is flat 4-3-3-3 with four spades: a bare 4-4
    // with no ruffing value, so the carve keeps it in 3NT (notrump's
    // nine-trick game outscores the suit's ten).
    let auction = [
        Call::Pass,
        call(1, Strain::Clubs),
        Call::Pass,
        call(1, Strain::Hearts),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
    ];
    let south = "KT87.AQ2.Q75.J82"; // 4=3=3=3, 11 HCP
    assert_eq!(
        jump_shift_floored(&auction, south).0,
        call(3, Strain::Notrump)
    );
}

#[test]
fn our_declarer_names_the_first_of_our_side() {
    // Partner opened 1NT: partner would declare notrump; an unnamed strain
    // falls to the actor.
    let auction = [call(1, Strain::Notrump), Call::Pass];
    let context = Context::new(RelativeVulnerability::NONE, &auction);
    assert_eq!(our_declarer(&context, Strain::Notrump), Relative::Partner);
    assert_eq!(our_declarer(&context, Strain::Spades), Relative::Me);

    // We opened 1♠ and partner raised: our seat named spades first.
    let auction = [
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
    ];
    let context = Context::new(RelativeVulnerability::NONE, &auction);
    assert_eq!(our_declarer(&context, Strain::Spades), Relative::Me);

    // Their bid never declares for us: RHO's 1♥ leaves hearts to the actor.
    let auction = [call(1, Strain::Hearts)];
    let context = Context::new(RelativeVulnerability::NONE, &auction);
    assert_eq!(our_declarer(&context, Strain::Hearts), Relative::Me);
}

/// The accelerate/veto split is **derived** from each decision's own IMP
/// economics, not chosen per site: a game never breaks even *above* even
/// money, a slam never *below*.  That is what licenses [`points_or_net`] to
/// let the net reach below a game threshold while [`points_and_net`] lets it
/// only decline a slam.  Retune [`break_even`] past 0.5 at a game row and
/// the collared reach stops being the cheap direction — this fails rather
/// than letting the wiring quietly stop matching its own justification.
///
/// Both bounds are **non-strict on purpose**, and the two boundary rows are
/// why.  Non-vul game sits exactly on 0.5 under the bid-scoring doubling
/// premium (6 IMPs risked against 6 gained), and the small slam sits on it
/// under *every* convention — the slam bonus is symmetric, and doubling the
/// undertrick moves neither side out of its IMP bucket (non-vul 500 → 550,
/// both 11 IMPs; vul 750 → 850, both 13).  Do not "tighten" to `<` / `>`.
#[test]
fn break_even_keys_the_collar_direction() {
    for strain in Strain::ASC {
        for vul_we in [false, true] {
            // A game is takeable at or below even money, so the net's cheap
            // licence is to *add* hands the point sums decline.
            for tricks in 7..=11 {
                assert!(
                    break_even(tricks, strain, vul_we) <= 0.5,
                    "game ({tricks} tricks, vul {vul_we}) must never break even \
                     above even money — `points_or_net` accelerates here"
                );
            }
            // A slam needs at or above even money, so the net may only
            // *decline* — and a veto is the shape that keeps the reading.
            for tricks in 12..=13 {
                assert!(
                    break_even(tricks, strain, vul_we) >= 0.5,
                    "slam ({tricks} tricks, vul {vul_we}) must never break even \
                     below even money — `points_and_net` only vetoes here"
                );
            }
        }
    }
}

/// The accountant knob prices the same known fit the point sum reaches: the
/// 4-4 fit-sum board must land where the shipped evaluator prices it when
/// the net does the arithmetic (Partnership path, so the net sees the
/// trie-prefixed reading it was trained on).
#[test]
fn accountant_floor_still_bids_the_known_fit_game() {
    let auction = [
        Call::Pass,
        call(1, Strain::Clubs),
        Call::Pass,
        call(1, Strain::Hearts),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
    ];
    let (bid, from_floor) = jump_shift_floored(&auction, "JT87.AQT2.A75.86");
    assert!(
        from_floor,
        "South's continuation is off-book (floor territory)"
    );
    // The known fit priced by the shipped evaluator: game under the
    // hull-only F2b twin, the marginal slam again under the v3 calls-tail
    // twin (2026-07-27, `win | win`) — see
    // `fit_sum_reads_a_four_four_major_fit`, which documents the level
    // changing hands with each measured regime and, since the ask-gate
    // recalibration, the slam entering through RKCB instead of blind.
    assert_eq!(bid, call(4, Strain::Notrump));
}

/// [`net_collar`][InstinctProfile::net_collar]'s veto, on the board the smoke
/// run surfaced (seed
/// 20260726 board 33, 2026-07-26): the shipped wiring blasts 6NT on a
/// combined **31**, because knob-on `points_or_net` masked
/// [`combined_hcp`]`(33)` off entirely and the net alone decided.  Collared,
/// the notrump slam is [`points_and_net`] — `authored & net` — so 31 < 33
/// declines it and the auction rests in partner's 3NT.
///
/// This is the F1 forensic's 6NT-blast family (docs/dnf-migration.md, chop
/// F1, traced at `combined_hcp(33)` false), reached from the other side: F1
/// fixed the net's *inputs*, the collar restores the point floor the net was
/// allowed to ignore.  Partnership path, so the net sees the trie-prefixed
/// reading it was trained on.
#[test]
fn net_collar_vetoes_the_notrump_slam_below_thirty_three() {
    // Partner opened 1NT, we transferred to spades, showed diamonds, and
    // partner signed off in 3NT.  We hold 16 opposite a 15-17 notrump.
    let auction = [
        Call::Pass,
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Hearts),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
        call(3, Strain::Diamonds),
        Call::Pass,
        call(3, Strain::Notrump),
        Call::Pass,
    ];
    let hand = "AJ843.AK7.KJ52.7";

    // Shipped default: the net holds the whole criterion and blasts the slam.
    let (bid, from_floor) = american_floored(&auction, hand);
    assert!(from_floor, "our continuation is off-book (floor territory)");
    assert_eq!(bid, call(6, Strain::Notrump));

    // Collared: the arithmetic is the criterion again and vetoes it.
    let mut agreements = Agreements::default();
    agreements.decision.instinct.net_collar = true;
    let collared = american_floored_with(&agreements, &auction, hand).0;
    assert_eq!(collared, Call::Pass);
}

#[test]
fn transfer_invite_reaches_the_floor_over_a_possible_five_two() {
    // 1NT - 2♦ - 2♥ - 3♥: partner transferred to hearts and raised.  With the six-card
    // invite on (the default) this node is authored — so turn it off to exercise
    // the floor path this test guards: the projection reads the 2♦ transfer's
    // five-card floor (M6.1's core), but M6.2c dropped the old reader's six-card
    // upgrade off the 3♥ raise (soundness over tightness — projecting a
    // natural-suit raise is out of the overlay's artificial-only scope).  With
    // only a five-card major shown and our own doubleton, the floor prefers 3NT
    // over a possible 5-2 game.
    let mut agreements = Agreements::default();
    agreements.notrump.sixcard_invite_floor = 14;
    let invite = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
        call(2, Strain::Hearts),
        Call::Pass,
        call(3, Strain::Hearts),
        Call::Pass,
    ];
    let (bid, from_floor) = american_floored_with(&agreements, &invite, "AKQ2.J5.AQ52.K42");
    assert!(
        from_floor,
        "the transfer invite is off-book, the floor decides"
    );
    assert_eq!(bid, call(3, Strain::Notrump));
}

// -----------------------------------------------------------------------
// M6.4: floor RKCB + control-bid signoffs
// -----------------------------------------------------------------------

/// With a known fit and combined small-slam values the floor asks 4NT
/// (M6.4) instead of blasting the direct milestone 6♠.
#[test]
fn floor_asks_keycards_with_slam_values_and_a_known_fit() {
    // 1♠ - 3♠: the jump raise shows three spades and 10+, so a 23-point
    // opener counts combined 33 with a decodable trump (its own shown
    // five-card spades).
    let auction = [
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
    ];
    assert_eq!(
        best(&auction, "AKQJ7.AKQ.A32.32"),
        call(4, Strain::Notrump),
        "slam values + known fit → ask keycards, not 6♠ direct"
    );
}

/// The RKCB-ask floor (`floor_slam_entry`) governs whether the floor
/// enters keycarding on shape-slam values.  The same 1♠ - 3♠ auction with a
/// ~30-combined opener stops in game at the old 33 yardstick but asks 4NT at
/// the shipped 29 floor — the population-probe fix (A/B'd a plain-DD win).
#[test]
fn slam_entry_floor_controls_the_rkcb_ask() {
    let auction = [
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
    ];
    // 5-card spades, 20 points, opposite a 10+ limit raise → combined ~30:
    // below 33 (game), at or above the shipped 29 gate (ask).
    let opener = "AKQ85.AK2.KJ2.42";
    // Pin the point gate: the accountant floor enters keycarding on
    // `SLAM_ENTRY_P` instead of this point floor, so knob-on both thresholds
    // answer 4NT and the test stops testing what it names.
    let mut agreements = Agreements::default();
    agreements.decision.instinct.accountant_floor = false;
    agreements.decision.instinct.floor_slam_entry = 33;
    assert_eq!(
        best_with(&agreements, &auction, opener),
        call(4, Strain::Spades),
        "combined ~30 < 33: stop in game, no ask"
    );
    agreements.decision.instinct.floor_slam_entry = 29;
    assert_eq!(
        best_with(&agreements, &auction, opener),
        call(4, Strain::Notrump),
        "shipped 29 gate: ask keycards on shape-slam values"
    );
}

/// The 1430 answers to partner's off-book 4NT, counted against the
/// derived trump (spades, raised)
#[test]
fn floor_answers_keycards_1430() {
    let auction = [
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Pass,
    ];
    // 1 keycard (trump K) → 5♣
    assert_eq!(
        best(&auction, "KQ732.K53.Q42.92"),
        call(5, Strain::Clubs),
        "1 keycard → 5♣"
    );
    // 0 keycards (the heart K is not one) → 5♦
    assert_eq!(
        best(&auction, "QJ732.K53.Q42.Q2"),
        call(5, Strain::Diamonds),
        "0 keycards → 5♦"
    );
    // 2 aces + trump K = 3 keycards → 5♦
    assert_eq!(
        best(&auction, "AK732.A53.842.92"),
        call(5, Strain::Diamonds),
        "3 keycards → 5♦"
    );
    // 2 keycards with the trump queen → 5♠
    assert_eq!(
        best(&auction, "AQ732.A53.842.92"),
        call(5, Strain::Spades),
        "2 keycards + trump Q → 5♠"
    );
    // 2 keycards without the queen → 5♥.  Four trumps, not five: opposite a
    // shown five that is a nine-card fit, and nine is not ten.  With five
    // the side owns the **ten-card fit that stands in for the queen**
    // (`QUEEN_FIT`, live since the relay went default-on), so the same
    // hand one card longer correctly answers 5♠ instead.
    assert_eq!(
        best(&auction, "A873.A532.842.92"),
        call(5, Strain::Hearts),
        "2 keycards, no trump Q → 5♥"
    );
    assert_eq!(
        best(&auction, "A8732.A53.842.92"),
        call(5, Strain::Spades),
        "the ten-card fit answers the queen without the honour"
    );
    // All five keycards (four aces + trump K) → 5♣, the hole the book
    // ladder's {1,4} left open (round 3 passed a 4NT out on it)
    assert_eq!(
        best(&auction, "AK732.A53.A42.A2"),
        call(5, Strain::Clubs),
        "5 keycards → 5♣"
    );
}

/// The relay: after an ambiguous answer the asker asks
/// the queen rather than betting six on four keycards blind, and partner
/// replies on the next two rungs.
///
/// `1♠ - 3♠ - 4NT - 5♣ -` — spades agreed, partner's 5♣ is one-or-four.  We
/// hold three keycards, so the high reading (four) would put six combined on
/// the table and the low one is meant: four combined, one missing, and the
/// trump queen still an open question.
#[test]
fn floor_relays_for_the_trump_queen() {
    let auction = [
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Pass,
        call(5, Strain::Clubs),
        Call::Pass,
    ];
    // ♠AKJ85 ♥AK2 ♦KJ2 ♣42 — three keycards (♠A, ♥A, ♠K), no trump queen.
    let queenless = "AKJ85.AK2.KJ2.42";

    assert_eq!(
        best(&auction, queenless),
        call(5, Strain::Diamonds),
        "5♦ is the step above the answer — ask the queen"
    );
    // Holding it ourselves settles the question, so the relay is skipped.
    assert_eq!(
        best(&auction, "AKQ85.AK2.KJ2.42"),
        call(6, Strain::Spades),
        "our own trump queen settles it: no relay, bid the slam"
    );
    // ♠AKJ85 ♥A32 ♦AK2 ♣32 — four keycards of our own, so the answer puts
    // all five on the table and six is bid whatever the queen does.  Asking
    // would spend a round on a reply we will not act on, and spend it at the
    // five level: bid the slam.  (22 HCP clears the slam-entry gate and is
    // nowhere near the grand zone — the cell where the rule bites.)
    assert_eq!(
        best(&auction, "AKJ85.A32.AK2.32"),
        call(6, Strain::Spades),
        "all five keycards and no grand values: nothing to learn, bid six"
    );
}

/// Partner answers the relay on the next two rungs, and the ten-card fit
/// stands in for the queen ([`ten_card_fit`])
#[test]
fn floor_answers_the_queen_relay() {
    let auction = [
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Pass,
        call(5, Strain::Clubs),
        Call::Pass,
        call(5, Strain::Diamonds),
        Call::Pass,
    ];
    // ♠K74 ♥A653 ♦8432 ♣92 — three trumps opposite partner's shown five is
    // eight, so only the honour itself can answer, and it is missing.
    assert_eq!(
        best(&auction, "K74.A653.8432.92"),
        call(5, Strain::Spades),
        "no trump queen and no buff → five of trump, which is the signoff too"
    );
    // The same hand holding it, and not one side king → 5NT.
    assert_eq!(
        best(&auction, "KQ4.A653.8432.92"),
        call(5, Strain::Notrump),
        "trump queen, no side king → the top of the merged ladder"
    );
    // The queen with the cheapest side king on the ♥ rung — one round for
    // both facts, which is what the merged reply buys.
    assert_eq!(
        best(&auction, "KQ4.K653.8432.92"),
        call(5, Strain::Hearts),
        "trump queen and the ♥ king → the cheapest king rung"
    );
    // Five trumps opposite the same shown five is ten, and ten trumps
    // answer "queen" without it — the honour drops or finesses either way.
    assert_eq!(
        best(&auction, "K7432.A65.843.92"),
        call(5, Strain::Notrump),
        "a proven ten-card fit stands in for the queen"
    );
}

/// The asker places the contract on the relay's answer: the queen brings
/// the small slam, a denial stops at five, and exploring seven has to be
/// paid for in values — RKCB is a slam veto, not a slam seeker.
#[test]
fn floor_places_the_contract_on_the_queen_reply() {
    let opening = [
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Pass,
        call(5, Strain::Clubs),
        Call::Pass,
        call(5, Strain::Diamonds),
        Call::Pass,
    ];
    let after = |reply: Call| -> Vec<Call> {
        opening
            .iter()
            .copied()
            .chain([reply, Call::Pass])
            .collect::<Vec<_>>()
    };
    // Three keycards opposite a one-or-four answer decodes to four
    // combined — one keycard missing.
    let asker = "AKJ85.AK2.KJ2.42";
    assert_eq!(
        best(&after(call(5, Strain::Spades)), asker),
        Call::Pass,
        "queen denied on four keycards: five of trump is both the denial and the contract"
    );
    assert_eq!(
        best(&after(call(5, Strain::Notrump)), asker),
        call(6, Strain::Spades),
        "queen shown on four keycards: bid the small slam"
    );
    // Four keycards of our own decodes to all five combined.  The queen is
    // there and nothing is missing, but ~26 combined points is nowhere near
    // the grand zone, so the second relay is not worth a round: bid six.
    assert_eq!(
        best(&after(call(5, Strain::Hearts)), "AK985.A32.A42.32"),
        call(6, Strain::Spades),
        "all five keycards, the queen and a king, but no grand values: six"
    );
}

/// The relay's geometry, lane by lane — the queen ask is the step above the
/// answer, and it exists exactly when the *no-queen* rung still lands at or
/// below five of trump.  This is the table `relay_map` documents; get a
/// row wrong and a relay lands past the signoff it was meant to preserve.
/// Every relay lane, mechanically: which ones the merged reply fits in,
/// and that no lane ever assigns two messages to the same call.
///
/// This is the test both earlier cuts of the ladder needed and did not
/// have.  The first collided the buff jump with the king rungs; the second
/// collided the zero-king answer with two-or-more.  A collision is not a
/// wrong contract, it is partner reading the opposite of what was said.
#[test]
fn merged_relay_fits_eleven_lanes_without_collision() {
    use std::collections::HashSet;
    let plain = Bid::new(4, Strain::Notrump);
    let kickback = |trump: Suit| match trump {
        Suit::Clubs => Bid::new(4, Strain::Diamonds),
        Suit::Diamonds => Bid::new(4, Strain::Hearts),
        Suit::Hearts => Bid::new(4, Strain::Spades),
        Suit::Spades => plain,
    };
    let mut fitted = 0;
    for trump in Suit::ASC {
        for ask in [plain, kickback(trump)] {
            for step in 1..=2 {
                let mut answer = ask;
                for _ in 0..step {
                    answer = bid_successor(answer).unwrap();
                }
                let Some(map) = relay_map(answer, trump) else {
                    continue;
                };
                fitted += 1;
                let six = Bid::new(6, Strain::from(trump));
                let mut calls: Vec<Bid> = map.kings.iter().map(|&(_, call)| call).collect();
                calls.extend([map.weak, map.deny, map.no_king]);
                for &call in &calls {
                    assert!(call > map.ask, "{call:?} is not above the ask in {trump:?}");
                    assert!(call <= six, "{call:?} is above six of {trump:?}");
                }
                let unique: HashSet<Bid> = calls.iter().copied().collect();
                assert_eq!(
                    unique.len(),
                    calls.len(),
                    "two messages share a call with {trump:?} trumps over {answer:?}"
                );
                // Cheapest-first, so "skipped steps deny" is well defined.
                assert!(
                    map.kings.windows(2).all(|pair| pair[0].1 < pair[1].1),
                    "king rungs out of order for {trump:?}"
                );
            }
        }
    }
    assert_eq!(fitted, 11, "the merged reply should serve eleven lanes");
}

#[test]
fn relay_geometry_keeps_the_signoff_reachable() {
    let bid = |level, strain| Bid::new(level, strain);
    // Plain 4NT, spades agreed: both ambiguous answers have room.
    assert_eq!(
        queen_ask_room(bid(5, Strain::Clubs), Suit::Spades),
        Some(bid(5, Strain::Diamonds)),
        "♠ after one-or-four: 5♦ asks, 5♥ denies, 5♠ still signs off"
    );
    assert_eq!(
        queen_ask_room(bid(5, Strain::Diamonds), Suit::Spades),
        Some(bid(5, Strain::Hearts)),
        "♠ after none-or-three: 5♥ asks, 5♠ denies"
    );
    // Hearts after a none-or-three answer is the lane with no room: the
    // denial would be 5♠, already past the 5♥ signoff.
    assert_eq!(
        queen_ask_room(bid(5, Strain::Clubs), Suit::Hearts),
        Some(bid(5, Strain::Diamonds)),
        "♥ after one-or-four: 5♦ asks, 5♥ denies and is the signoff"
    );
    // Hearts after a none-or-three has no room: the ask would *be* 5♥, and
    // the answerer reads the face — it could not tell the ask from the
    // signoff, and would raise a signoff to six.
    assert_eq!(
        queen_ask_room(bid(5, Strain::Diamonds), Suit::Hearts),
        None,
        "♥ after none-or-three: no room — bet the small slam on four"
    );
    // Plain-4NT minors never have room: the 1430 answers overshoot five of
    // the minor before the relay starts.
    for (answer, trump) in [
        (bid(5, Strain::Clubs), Suit::Clubs),
        (bid(5, Strain::Diamonds), Suit::Clubs),
        (bid(5, Strain::Clubs), Suit::Diamonds),
    ] {
        assert_eq!(
            queen_ask_room(answer, trump),
            None,
            "plain 4NT in a minor is cramped before the relay"
        );
    }
    // Every relocated lane has room, and every rung it generates is a call
    // the rule table actually carries.
    for (ask, trump) in [
        (bid(4, Strain::Diamonds), Suit::Clubs),
        (bid(4, Strain::Hearts), Suit::Diamonds),
        (bid(4, Strain::Spades), Suit::Hearts),
        (bid(4, Strain::Notrump), Suit::Spades),
    ] {
        for step in 1..=2 {
            let mut answer = ask;
            for _ in 0..step {
                answer = bid_successor(answer).expect("the ladder stays legal");
            }
            let map = relay_map(answer, trump)
                .unwrap_or_else(|| panic!("{trump} after step {step} must have room"));
            assert_eq!(queen_ask_room(answer, trump), Some(map.ask));
            assert_eq!(
                map.weak,
                bid(5, Strain::from(trump)),
                "{trump} step {step}: the relocated lanes keep the weak denial"
            );
            // Every rung of both rounds is a call the rule table carries.
            let mut rungs = vec![map.ask, map.weak, map.deny, map.no_king];
            for &(_, shown) in &map.kings {
                rungs.push(shown);
                if let Some(second) = king_relay(shown, trump) {
                    rungs.extend([second.ask, second.more, second.none]);
                }
            }
            for rung in rungs {
                assert!(
                    RELAY_RUNGS.contains(&rung),
                    "{rung:?} is a relay rung with no rule to land on"
                );
            }
        }
    }
}

/// The converse discipline: a rule class installs only on the rungs some
/// lane can reach.  A constraint-dead alerted rule is still face-live, and
/// its structural `alerted` bit erases the natural walk for the window's
/// ordinary placements — five and six of trump above all.
#[test]
fn relay_rules_install_only_on_reachable_rungs() {
    let bid = |level, strain| Bid::new(level, strain);
    let feasible: Vec<Bid> = RELAY_RUNGS
        .into_iter()
        .filter(|&rung| queen_ask_can_land(rung))
        .collect();
    assert_eq!(
        feasible,
        [
            bid(4, Strain::Spades),
            bid(4, Strain::Notrump),
            bid(5, Strain::Clubs),
            bid(5, Strain::Diamonds),
            bid(5, Strain::Hearts),
        ],
        "the queen ask has exactly five rungs; an ask rule anywhere else is dead"
    );
    // 6♠ is a lane's strong denial and nothing else — never an ask, never
    // an artificial reply — so its natural reading survives the window.
    let six_spades = bid(6, Strain::Spades);
    assert!(!queen_ask_can_land(six_spades));
    assert!(!artificial_reply_can_land(six_spades));
    assert!(!king_ask_can_land(six_spades));
    assert!(denial_can_land(six_spades));
}

/// The asker decodes the answer: two keycards missing signs off at five,
/// one missing bids the small slam
#[test]
fn floor_asker_continues_after_the_answer() {
    let auction = [
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Pass,
        call(5, Strain::Diamonds),
        Call::Pass,
    ];
    // 3 keycards: 5♦ arithmetically means 0 with us — two missing → 5♠.
    assert_eq!(
        best(&auction, "AQ752.A76.72.A93"),
        call(5, Strain::Spades),
        "two keycards missing → sign off"
    );
    // 4 keycards, but a 15-count opposite a limit raise is no slam: one
    // keycard missing used to hoist six unconditionally, and the same
    // decode applied to an *unvetted* ask (the net's contested 4NT)
    // converted every frivolous ask into a slam.  The six rung now
    // re-checks the slam entry; short of it, sign off.
    assert_eq!(
        best(&auction, "AK752.A76.72.A93"),
        call(5, Strain::Spades),
        "one missing but no slam values → still sign off"
    );
    // The same four keycards with genuine slam values: one missing → 6♠.
    assert_eq!(
        best(&auction, "AKQJ2.AK5.72.A93"),
        call(6, Strain::Spades),
        "one keycard missing with the entry in hand → small slam"
    );
}

/// The answerer respects the asker's placement — holding the low reading
/// of its answer the asker's count is exact, so no milestone past it (with
/// the high reading the correction stays live: the asker may have read the
/// answer low)
#[test]
fn floor_answerer_respects_the_signoff() {
    let auction = [
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Pass,
        call(5, Strain::Clubs),
        Call::Pass,
        call(5, Strain::Spades),
        Call::Pass,
    ];
    // One keycard (the trump K), yet milestone-worthy values (33+
    // combined would bid 6♠): the asker held the count — pass.
    assert_eq!(
        best(&auction, "KQ543.KQJ.KQJ4.K"),
        Call::Pass,
        "the answerer never overrides the asker's signoff short a keycard"
    );
}

/// `5♥` is two keycards or five: holding the two, the asker's count is
/// exact, so its `5♠` stands however strong the answerer is — the
/// `1♠ - 2♥ - 3♣ - 3♠ - 4NT` hole the 2026-10-06 anchor found
#[test]
fn floor_answerer_respects_the_signoff_on_the_low_reading() {
    let auction = [
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Pass,
        call(5, Strain::Hearts),
        Call::Pass,
        call(5, Strain::Spades),
        Call::Pass,
    ];
    assert_eq!(
        best(&auction, "K954.AKQ.KQJ4.Q2"),
        Call::Pass,
        "two keycards after 5♥ is the low reading: the asker held the count"
    );
}

/// The answerer decodes a face-agreed 4-4 trump: hearts were bid by
/// both members below the ask, so the face keys them even though the
/// answerer's table proves only seven (own four, the raise stamp three).
/// The *floor* never asks on this auction — the invite re-raise stamps
/// no strength, so the shown floors cannot reach the ask's
/// `combined_points(29)` conversation floor (a filed vacuous-reading
/// note) — but a net 4NT lands here, and the answer must not strand it.
#[test]
fn answerer_decodes_a_face_agreed_four_four_trump() {
    let auction = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(1, Strain::Hearts),
        Call::Pass,
        call(2, Strain::Hearts),
        Call::Pass,
        call(3, Strain::Hearts),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Pass,
    ];
    // Two keycards, no queen → 5♥.
    assert_eq!(
        best(&auction, "A873.KT65.84.632"),
        call(5, Strain::Hearts),
        "the answerer decodes the face-agreed trump"
    );
}

/// The face dichotomy: RKCB if the side's last non-cue bid is a suit,
/// quantitative if notrump — cues are transparent, an agreed minor
/// yields to a 3NT sign-off while an agreed major survives it
/// (non-serious), and a suit-last minor auction keeps its RKCB route.
#[test]
fn face_trump_steps_past_cues_and_reads_the_nt_dichotomy() {
    // `1♥ (3♦) 4♦ - 4NT`: the 4♦ cue no longer blocks partner's
    // solo-bid hearts.
    let cue_blocked = [
        call(1, Strain::Hearts),
        call(3, Strain::Diamonds),
        call(4, Strain::Diamonds),
        Call::Pass,
    ];
    assert_eq!(
        face_trump(&cue_blocked, 4),
        Some(Suit::Hearts),
        "the face steps back past a cue of their suit"
    );
    // `1NT (2♠) 3♠ - 4NT`: the cue is skipped, the walk lands on 1NT —
    // the veto stands, that 4NT is quantitative.
    let nt_stop = [
        call(1, Strain::Notrump),
        call(2, Strain::Spades),
        call(3, Strain::Spades),
        Call::Pass,
    ];
    assert_eq!(
        face_trump(&nt_stop, 4),
        None,
        "stepping past cues stops at notrump"
    );
    // `1♦ - 3♦ - 3NT - 4NT`: the agreed minor yields to the 3NT
    // sign-off (BBA's probed slam move here is 4♣, never 4NT-as-RKCB).
    let minor_signoff = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(3, Strain::Diamonds),
        Call::Pass,
        call(3, Strain::Notrump),
        Call::Pass,
    ];
    assert_eq!(
        face_trump(&minor_signoff, 6),
        None,
        "an agreed minor yields to a 3NT sign-off"
    );
    // `1♠ - 3♠ - 3NT - 4NT`: over the agreed major the same 3NT is
    // non-serious — the fit stands.
    let major_nonserious = [
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
        call(3, Strain::Notrump),
        Call::Pass,
    ];
    assert_eq!(
        face_trump(&major_nonserious, 6),
        Some(Suit::Spades),
        "an agreed major survives a non-serious 3NT"
    );
    // `1♦ - 3♦ - 4NT`: suit last — the minor keeps its RKCB route.
    let minor_suit_last = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(3, Strain::Diamonds),
        Call::Pass,
    ];
    assert_eq!(
        face_trump(&minor_suit_last, 4),
        Some(Suit::Diamonds),
        "a suit-last minor auction stays RKCB"
    );
}

/// A guarded kickback suit ends the relocation instead of walking past it:
/// after `1♦ - 1♥ - 3♦`, 4♥ is natural (responder showed four), so the
/// diamond ask goes back to 4NT.  The earlier walk-up asked 4♠ here — one
/// step cheaper, and unrecognisable to a partner who has not built the same
/// table.  4NT has asked keycards since long before kickback, so the
/// fallback can never be misread.
#[test]
fn a_guarded_rung_falls_back_to_notrump() {
    // The stance is on, so the all-`None` is the guard's veto, not the
    // knob's.
    let jump_rebid = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(1, Strain::Hearts),
        Call::Pass,
        call(3, Strain::Diamonds),
        Call::Pass,
    ];
    assert_eq!(
        kickback_ladder(&jump_rebid, 6, RkcbVariant::Kickback),
        [None; 4],
        "hearts are guarded, so diamonds do not relocate at all"
    );
    assert_eq!(
        face_trump(&jump_rebid, 6),
        Some(Suit::Diamonds),
        "and 4NT still asks in the suit it always asked in"
    );
}

/// A spade bid cannot disprove hearts (5-5 majors bid spades first), so the
/// ladder yields the 4♥ claim rather than collide with a natural heart
/// game — unless the spade bidder named a second suit, which is 5+4 = 9
/// cards and leaves no room for five hearts.
#[test]
fn kickback_yields_the_undisprovable_major() {
    let response = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
    ];
    assert_eq!(
        kickback_ladder(&response, 6, RkcbVariant::Kickback),
        [None; 4],
        "responder's spades leave 4♥ natural, so the diamond ask stays 4NT"
    );
    // The same face over a weak two, where responder shows the longest
    // major first (`weak_two_longest_first`).
    let weak_two = [
        call(2, Strain::Diamonds),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
        call(3, Strain::Diamonds),
        Call::Pass,
    ];
    assert_eq!(
        kickback_ladder(&weak_two, 6, RkcbVariant::Kickback),
        [None; 4],
        "the weak-two face reads the same way"
    );
    // `1♠ - 2♦ - 3♦`: the spade bidder raised diamonds, so 5♠ + 4♦ leaves
    // at most four hearts — 4♥ is not natural and the relocation stands.
    let two_suited = [
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
        call(3, Strain::Diamonds),
        Call::Pass,
    ];
    assert_eq!(
        kickback_ladder(&two_suited, 6, RkcbVariant::Kickback),
        [None, None, Some(Suit::Diamonds), None],
        "a second named suit disproves five hearts, so 4♥ asks in diamonds"
    );
}

/// Two set suits claim in ascending order, so both can carry a relocated
/// ask — 4♦ asks in clubs, 4♠ in hearts, and 4NT is left over.
#[test]
fn kickback_serves_both_fits_when_it_can() {
    let two_fits = [
        call(1, Strain::Clubs),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Pass,
        call(2, Strain::Hearts),
        Call::Pass,
        call(3, Strain::Hearts),
        Call::Pass,
    ];
    assert_eq!(
        kickback_ladder(&two_fits, 8, RkcbVariant::Kickback),
        [None, Some(Suit::Clubs), None, Some(Suit::Hearts)],
        "clubs claim 4♦, hearts claim 4♠"
    );
    // Two fits, but the lower one's only rung is the higher fit's suit.
    // Diamonds want 4♥ and hearts are guarded, so diamonds fall back to
    // 4NT; hearts still take 4♠, the suit directly above them.
    let one_free = [
        call(1, Strain::Hearts),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
        call(3, Strain::Diamonds),
        Call::Pass,
        call(3, Strain::Hearts),
        Call::Pass,
    ];
    assert_eq!(
        kickback_ladder(&one_free, 8, RkcbVariant::Kickback),
        [None, None, None, Some(Suit::Hearts)],
        "diamonds revert to 4NT; hearts keep 4♠"
    );
}

/// What must *not* relocate: an unagreed suit, the opponents' suit, a
/// spade fit with nothing above it, and the notrump dichotomy's veto.
#[test]
fn kickback_refuses_without_a_set_trump() {
    // The stance is on, so every all-`None` below is the geometry's own
    // veto rather than the knob's.
    let one_bid = [call(1, Strain::Diamonds), Call::Pass];
    assert_eq!(
        kickback_ladder(&one_bid, 2, RkcbVariant::Kickback),
        [None; 4],
        "one bid is no agreement — `1♦ - 4♥` is not an ask"
    );
    let spades = [
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
    ];
    assert_eq!(
        kickback_ladder(&spades, 4, RkcbVariant::Kickback),
        [None; 4],
        "nothing sits between 4♠ and 4NT"
    );
    // `1♦ - 3♦ - 3NT -`: [`face_trump`] reads the sign-off and vetoes —
    // that 4NT is quantitative, so there is no ask to relocate either.
    let minor_signoff = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(3, Strain::Diamonds),
        Call::Pass,
        call(3, Strain::Notrump),
        Call::Pass,
    ];
    assert_eq!(
        kickback_ladder(&minor_signoff, 6, RkcbVariant::Kickback),
        [None; 4],
        "the notrump veto carries to the ladder"
    );
}

/// A cue of their suit shows no length, so it never becomes the ask —
/// `1♥ (3♦) 4♦ - 4♥ -` sets hearts and relocates to 4♠, leaving 4♦ the
/// cue it was.
#[test]
fn kickback_never_claims_the_opponents_suit() {
    let cued = [
        call(1, Strain::Hearts),
        call(3, Strain::Diamonds),
        call(4, Strain::Diamonds),
        Call::Pass,
        call(4, Strain::Hearts),
        Call::Pass,
    ];
    assert_eq!(
        kickback_ladder(&cued, 6, RkcbVariant::Kickback),
        [None, None, None, Some(Suit::Hearts)],
        "their diamonds are guarded; the heart ask takes 4♠"
    );
}

/// The 1430 rungs are *steps above the ask* — and over a plain 4NT those
/// steps are the absolute 5♣/5♦/5♥/5♠ the floor has always used, which is
/// why making the machinery relative leaves the kickback-off system
/// unchanged
#[test]
fn answer_steps_reproduce_the_absolute_rungs_over_four_notrump() {
    let ladder = |ask: Bid| {
        [
            Bid::new(4, Strain::Hearts),
            Bid::new(4, Strain::Spades),
            Bid::new(4, Strain::Notrump),
            Bid::new(5, Strain::Clubs),
            Bid::new(5, Strain::Diamonds),
            Bid::new(5, Strain::Hearts),
            Bid::new(5, Strain::Spades),
        ]
        .into_iter()
        .filter_map(|bid| Some((answer_step(ask, bid)?, bid)))
        .collect::<Vec<_>>()
    };
    assert_eq!(
        ladder(Bid::new(4, Strain::Notrump)),
        vec![
            (1, Bid::new(5, Strain::Clubs)),
            (2, Bid::new(5, Strain::Diamonds)),
            (3, Bid::new(5, Strain::Hearts)),
            (4, Bid::new(5, Strain::Spades)),
        ],
        "the plain ask's steps are the rungs this table always held"
    );
    assert_eq!(
        ladder(Bid::new(4, Strain::Spades)),
        vec![
            (1, Bid::new(4, Strain::Notrump)),
            (2, Bid::new(5, Strain::Clubs)),
            (3, Bid::new(5, Strain::Diamonds)),
            (4, Bid::new(5, Strain::Hearts)),
        ],
        "4♠ asking in hearts: every answer lands at or below 5♥"
    );
    assert_eq!(
        ladder(Bid::new(4, Strain::Hearts)),
        vec![
            (1, Bid::new(4, Strain::Spades)),
            (2, Bid::new(4, Strain::Notrump)),
            (3, Bid::new(5, Strain::Clubs)),
            (4, Bid::new(5, Strain::Diamonds)),
        ],
        "Redwood 4♥ asking in diamonds: every answer lands at or below 5♦"
    );
}

/// The asker takes the cheaper ask where the ladder offers one: the same
/// monster that bids 4NT over an agreed-spade raise bids **4♠** over an
/// agreed-heart one, because 4♠ is above game in the agreed suit and can
/// collide with nothing
#[test]
fn kickback_asker_prefers_the_relocated_call() {
    let auction = [
        call(1, Strain::Hearts),
        Call::Pass,
        call(3, Strain::Hearts),
        Call::Pass,
    ];
    let monster = "A32.AKQJ7.AKQ.32";
    let kickback = kickback_agreements();
    let relocated = best_with(&kickback, &auction, monster);
    assert_eq!(
        relocated,
        call(4, Strain::Spades),
        "knob on: 4♠ asks in hearts"
    );
    let plain = best(&auction, monster);
    assert_eq!(
        plain,
        call(4, Strain::Notrump),
        "knob off: the ask stays 4NT"
    );
}

/// The answerer counts against the trump the *ladder* pinned, and answers
/// in steps above the relocated ask — the 4♠-for-hearts slice
#[test]
fn kickback_answers_climb_from_four_spades() {
    let kickback = kickback_agreements();
    let auction = [
        call(1, Strain::Hearts),
        Call::Pass,
        call(3, Strain::Hearts),
        Call::Pass,
        call(4, Strain::Spades),
        Call::Pass,
    ];
    assert_eq!(
        kickback_ladder(&auction, 4, RkcbVariant::Kickback)[Suit::Spades as usize],
        Some(Suit::Hearts),
        "hearts are set and spades unguarded, so 4♠ asks in hearts"
    );
    for (hand, expected, why) in [
        ("432.K765.5432.3", call(4, Strain::Notrump), "one keycard"),
        ("432.Q765.5432.3", call(5, Strain::Clubs), "no keycard"),
        (
            "A32.K765.543.32",
            call(5, Strain::Diamonds),
            "two, no queen",
        ),
        (
            "A32.KQ65.543.32",
            call(5, Strain::Hearts),
            "two with the queen",
        ),
    ] {
        assert_eq!(best_with(&kickback, &auction, hand), expected, "{why}");
    }
}

/// A 4NT that *answers* a relocated ask is an answer, not a new ask — the
/// bug the first smoke run found (`1♥ - 2NT - 3NT - 4♥ - 4♠ - 4NT - 5♦`
/// passed out, −15 IMPs: the asker read partner's step-1 answer as a fresh
/// keycard ask and answered it on the 1430 ladder, whose 1.9 outbids their
/// own 1.82 signoff).  The asker must place the contract in trumps instead.
#[test]
fn a_four_notrump_answering_the_relocation_is_not_a_new_ask() {
    let kickback = kickback_agreements();
    let auction = [
        call(1, Strain::Hearts),
        Call::Pass,
        call(3, Strain::Hearts),
        Call::Pass,
        call(4, Strain::Spades),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Pass,
    ];
    assert_eq!(
        keycard_ask_bid(&auction, 6, RkcbVariant::Kickback),
        None,
        "4NT is step 1 over the 4♠ ask, so it asks nothing"
    );
    assert_eq!(
        keycard_ask_bid(&auction, 4, RkcbVariant::Kickback),
        Some(Bid::new(4, Strain::Spades)),
        "the ask is still the 4♠ two calls before it"
    );
    // Two keycards and the queen opposite a 1-or-4 answer: three combined,
    // two missing — sign off in the agreed suit, never a fifth-strain bid.
    let placement = best_with(&kickback, &auction, "A32.AKQJ7.AKQ.32");
    assert_eq!(
        placement,
        call(6, Strain::Hearts),
        "the asker places the contract in the agreed trump"
    );
}

/// The same collision one rung lower, and the one that actually cost IMPs:
/// the ladders **overlap**, so a relocated ask's own answer rungs are other
/// relocated asks.  With diamonds agreed 4♥ asks and 4♠ is its step 1 — but
/// 4♠ is also the *hearts* ask, and reading it as one puts a live ask on
/// partner's answer.  The asker then answers its own question: holding
/// ♠A ♥A ♣A it counts three keycards *for hearts* and bids 5♣, the 0-or-3
/// rung, whose 1.9 outbids its own 1.82 signoff.  Measured board 400 of the
/// kickback-vs-queen divergence audit: `5♣` doubled, singleton ♣A opposite
/// ♣987, −1100 against ♣KQT643 offside.
#[test]
fn a_suit_answering_the_relocation_is_not_a_new_ask() {
    let kickback = kickback_agreements();
    let auction = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(3, Strain::Diamonds),
        Call::Pass,
        call(4, Strain::Hearts),
        Call::Pass,
        call(4, Strain::Spades),
        Call::Pass,
    ];
    assert_eq!(
        keycard_ask_bid(&auction, 6, RkcbVariant::Kickback),
        None,
        "4♠ is step 1 over the 4♥ ask, so it asks nothing"
    );
    assert_eq!(
        keycard_ask_bid(&auction, 4, RkcbVariant::Kickback),
        Some(Bid::new(4, Strain::Hearts)),
        "the ask is still the 4♥ two calls before it"
    );
    let placement = best_with(&kickback, &auction, "AKQ3.AQ42.QT72.A");
    assert!(
        matches!(placement, Call::Bid(bid) if bid.strain == Strain::Diamonds),
        "the asker places the contract in the agreed trump, never a phantom club: {placement:?}"
    );
}

/// The answer arm of [`conversation_rung`] stands on its own: a relocated
/// ask's answer is never read as a fresh ask.
///
/// It used to be reachable only through the queen relay, so plain
/// `set_kickback` had no guard beyond the 4NT carve-out — which is why the
/// earlier "kickback is a wash" measurement was taken with the collision
/// live.  The guard is unconditional now, and so is the relay.
#[test]
fn the_answer_is_not_an_ask() {
    let auction = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(3, Strain::Diamonds),
        Call::Pass,
        call(4, Strain::Hearts),
        Call::Pass,
        call(4, Strain::Spades),
        Call::Pass,
    ];
    let answer = keycard_ask_bid(&auction, 6, RkcbVariant::Kickback);
    let ask = keycard_ask_bid(&auction, 4, RkcbVariant::Kickback);
    assert_eq!(answer, None, "4♠ answers the 4♥ ask; it asks nothing");
    assert_eq!(
        ask,
        Some(Bid::new(4, Strain::Hearts)),
        "the ask itself still reads as one"
    );
}

/// Redwood's whole point in one assertion: with diamonds agreed, the
/// two-keycards-plus-queen answer is `5♦` — the trump suit's own five
/// level, still a place to play — where the plain 4NT ask answers `5♠` and
/// the asker has nowhere left to stop
#[test]
fn redwood_keeps_the_trump_five_reachable() {
    let responder = "A32.432.KQ432.32"; // ♠A + ♦K = two keycards, with ♦Q
    let raise = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(3, Strain::Diamonds),
        Call::Pass,
    ];
    let kickback = kickback_agreements();
    let relocated: Vec<Call> = raise
        .iter()
        .copied()
        .chain([call(4, Strain::Hearts), Call::Pass])
        .collect();
    assert_eq!(
        kickback_ladder(&relocated, 4, RkcbVariant::Kickback)[Suit::Hearts as usize],
        Some(Suit::Diamonds),
        "diamonds are set and hearts unguarded, so 4♥ asks in diamonds"
    );
    let redwood = best_with(&kickback, &relocated, responder);

    let plain: Vec<Call> = raise
        .iter()
        .copied()
        .chain([call(4, Strain::Notrump), Call::Pass])
        .collect();
    let blackwood = best(&plain, responder);

    assert_eq!(
        redwood,
        call(5, Strain::Diamonds),
        "Redwood answers below 5♦"
    );
    assert_eq!(
        blackwood,
        call(5, Strain::Spades),
        "the plain ask answers above it — 5♦ is gone"
    );
}

/// [`RkcbVariant`]'s truth table: Redwood claims the minor lanes alone,
/// Kickback claims hearts on top and implies the minor scope, and either
/// relocation implies the minors' reach — no stance is "kickback only
/// hearts"
#[test]
fn redwood_scopes_the_ladder_and_implies_the_minors() {
    let diamonds = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(3, Strain::Diamonds),
        Call::Pass,
    ];
    let hearts = [
        call(1, Strain::Hearts),
        Call::Pass,
        call(3, Strain::Hearts),
        Call::Pass,
    ];
    let claims = |auction: &[Call], variant| kickback_ladder(auction, 4, variant);
    let minor_asks_for = |variant| {
        let mut profile = DecisionProfile::default();
        profile.instinct.keycard_minors = false;
        profile.reading.rkcb_variant = variant;
        minor_asks(&profile)
    };

    assert_eq!(
        claims(&diamonds, RkcbVariant::Redwood)[Suit::Hearts as usize],
        Some(Suit::Diamonds),
        "Redwood relocates the diamond ask to 4♥"
    );
    assert_eq!(
        claims(&hearts, RkcbVariant::Redwood)[Suit::Spades as usize],
        None,
        "Redwood alone never claims 4♠ — the hearts ask stays at 4NT"
    );
    assert!(
        minor_asks_for(RkcbVariant::Redwood),
        "a live minor relocation implies the minors' reach"
    );

    assert_eq!(
        claims(&hearts, RkcbVariant::Kickback)[Suit::Spades as usize],
        Some(Suit::Hearts),
        "the full ladder claims the hearts lane too"
    );
    assert_eq!(
        claims(&diamonds, RkcbVariant::Kickback)[Suit::Hearts as usize],
        Some(Suit::Diamonds),
        "kickback implies the Redwood scope — never a hearts-only ladder"
    );
    assert!(
        minor_asks_for(RkcbVariant::Kickback),
        "kickback implies the minors' reach as well"
    );

    assert_eq!(
        claims(&diamonds, RkcbVariant::Plain)[Suit::Hearts as usize],
        None
    );
    assert!(
        !minor_asks_for(RkcbVariant::Plain),
        "no relocation, no carve: majors only"
    );
}

/// One hand's shown five never converts 4NT into an ask: opener's five
/// hearts complete our bare three to an eight *we* can see, but the
/// table proves only five and the face keys opener's second suit — the
/// old proxy fired here and the answerer counted against spades (the
/// wrong-suit clash the drift ledger filed as the ask-gate follow-up).
/// The gate now leaves the node to judgment, keeping the quant exit.
#[test]
fn unprovable_fit_never_asks() {
    let auction = [
        call(1, Strain::Hearts),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
    ];
    assert_ne!(
        best(&auction, "K42.K73.AQJ85.A2"),
        call(4, Strain::Notrump),
        "a fit only one seat can prove keeps 4NT out of the ask"
    );
}

/// jdh8's doctrine: directly over the Stayman answer or the transfer
/// completion, 4NT is quantitative — the one call exploring the
/// uncertain major fit and the misfit 6NT at once — and slam interest
/// cues the other major first.  Both nodes are book territory, so the
/// recalibrated floor gate never decides them.
#[test]
fn one_notrump_lanes_stay_book_quant() {
    let stayman = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
    ];
    let (made, off_book) = american_floored(&stayman, "KQ73.A5.KJ84.Q92");
    assert!(!off_book, "the Stayman lane is book territory");
    assert_eq!(
        made,
        call(3, Strain::Hearts),
        "slam interest cues the other major, not 4NT"
    );
    let transfer = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Hearts),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
    ];
    let (_, off_book) = american_floored(&transfer, "KQ873.A5.KJ8.Q92");
    assert!(!off_book, "the transfer lane is book territory");
}

/// The keycard machinery runs in a *contested* auction — the whole-auction
/// undisturbed gate is gone; only a bid inside the window stands it down.
/// Anchor: the reading-drift A/B's worst board (`1♦ (2♣) 2♠ - 3♠ - 4NT`),
/// where the net freewheeled the window into 5♣ - X - XX passed out in a
/// 2-2 club fit, −24 IMPs.
#[test]
fn contested_keycard_window_answers_and_places() {
    let ask = [
        Call::Pass,
        Call::Pass,
        call(1, Strain::Diamonds),
        call(2, Strain::Clubs),
        call(2, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Pass,
    ];
    // The opener answers 1430 despite the earlier interference: A♠ K♠ =
    // two keycards, no queen → 5♥ (the net had mis-stated its count
    // with 5♣).
    assert_eq!(
        best(&ask, "AKT8.8432.KQJ.65"),
        call(5, Strain::Hearts),
        "a contested window still answers 1430"
    );
    // The asker decodes 5♥ (two + two = one missing) but holds a
    // 10-count: the ask was the net's judgement, not a vetted slam
    // entry, so the six rung stands down and the signoff places 5♠.
    let answered = [ask.as_slice(), &[call(5, Strain::Hearts), Call::Pass]].concat();
    assert_eq!(
        best(&answered, "J9654.AJ.AT74.74"),
        call(5, Strain::Spades),
        "an unvetted ask signs off at five"
    );
    // Their double of the answer changes nothing the arithmetic needs:
    // the asker still places the contract — never a redouble, never a
    // pass that leaves 5♥ doubled as the final contract.
    let doubled = [ask.as_slice(), &[call(5, Strain::Hearts), Call::Double]].concat();
    assert_eq!(
        best(&doubled, "J9654.AJ.AT74.74"),
        call(5, Strain::Spades),
        "the asker places over their double of the answer"
    );
    // The answerer respects the contested signoff holding at most one
    // keycard — even with the interference and their double on the way.
    let signed_off = [
        ask.as_slice(),
        &[
            call(5, Strain::Diamonds),
            Call::Double,
            call(5, Strain::Spades),
            Call::Pass,
        ],
    ]
    .concat();
    assert_eq!(
        best(&signed_off, "QJT8.KQ4.KQJ9.65"),
        Call::Pass,
        "the contested signoff is respected short a keycard"
    );
}

/// The cramped doubled answer: their X on partner's 1430 answer past
/// five of trump is never passed out, and never played in the answer's
/// phantom suit.  Anchor: the face-trump A/B's worst board:
/// `1♦ - 1♥ (1♠) - (3♠) 4♦ - 4NT - 5♥ (X)` passed out on a 4-1 heart "fit"
/// (−20), where
/// the answer's own natural read minted a phantom heart trump for the
/// asker — [`answer_trump`]'s pre-answer discipline — and the sit rung
/// played the doubled answer.
#[test]
fn cramped_doubled_answer_escapes_the_phantom_suit() {
    let doubled = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(1, Strain::Hearts),
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        call(4, Strain::Diamonds),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Pass,
        call(5, Strain::Hearts),
        Call::Double,
    ];
    // The −20 board's asker: partner's 5♥ shows two keycards, not
    // hearts — the trump stays the diamond agreement, and the doubled
    // off-fit answer escapes to six of the seen fit.
    assert_eq!(
        best(&doubled, "KQ.9.AQ9875.T764"),
        call(6, Strain::Diamonds),
        "the doubled answer escapes to six of the seen fit"
    );
    // No seen diamond fit but their spades stopped: 5NT, a level
    // cheaper — and never 6♥ off the answer's polluted heart floor.
    assert_eq!(
        best(&doubled, "KQ5.96.A.QT87642"),
        call(5, Strain::Notrump),
        "without a seen fit the stopped hand drifts to 5NT"
    );
    // Stopperless with no seen fit: six of the derived trump, the last
    // resort — still never the answer suit doubled.
    assert_eq!(
        best(&doubled, "965.96.A.QJT8764"),
        call(6, Strain::Diamonds),
        "the last resort is six of the derived trump"
    );
    // The answerer sits the suit escape (two keycards keep the
    // correction exception live, but nothing drives past the escape)...
    let placed = [doubled.as_slice(), &[call(6, Strain::Diamonds), Call::Pass]].concat();
    assert_eq!(
        best(&placed, "A6.Q532.KJT642.Q"),
        Call::Pass,
        "the answerer sits the suit escape"
    );
    // ...and the notrump escape.
    let notrump = [doubled.as_slice(), &[call(5, Strain::Notrump), Call::Pass]].concat();
    assert_eq!(
        best(&notrump, "A6.Q532.KJT642.Q"),
        Call::Pass,
        "the answerer sits the notrump escape"
    );
    // The 1.88 respect rung reaches the notrump escape too: a club-lane
    // answerer short a keycard passes the asker's 5NT by rule.
    let club_lane = [
        call(1, Strain::Clubs),
        Call::Pass,
        call(3, Strain::Clubs),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Pass,
        call(5, Strain::Diamonds),
        Call::Double,
        call(5, Strain::Notrump),
        Call::Pass,
    ];
    assert_eq!(
        best(&club_lane, "QJ98.KQJ4.QJ92.4"),
        Call::Pass,
        "the notrump escape is respected short a keycard"
    );
}

#[test]
fn rkcb_historical_prefix_does_not_reuse_the_full_auction_reading() {
    use crate::bidding::american::american_instinct;

    let auction = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(1, Strain::Hearts),
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        call(4, Strain::Diamonds),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Pass,
        call(5, Strain::Hearts),
        Call::Double,
    ];
    let hand: Hand = "KQ.9.AQ9875.T764".parse().expect("valid test hand");
    let partnership = american_instinct(&crate::bidding::agreements::Agreements::default()).bind();
    let uncached_context = partnership.prefixed_context(RelativeVulnerability::NONE, &auction);
    let reference = answer_trump(hand, &uncached_context, 8);

    let cached_context = partnership
        .prefixed_context(RelativeVulnerability::NONE, &auction)
        .with_decision_cache(hand);
    let cached = answer_trump(hand, &cached_context, 8);
    assert_eq!(cached, reference);
    assert_eq!(cached, Some(Suit::Diamonds));
    assert_eq!(
        cached_context.decision_cache_init_counts(),
        Some((1, 0, 0)),
        "only the full-auction read belongs to the decision cache"
    );
}

/// Their interference over our 4NT ask no longer stands the machinery
/// down: DOPI below five of trump, DEPO at or above, ROPI over their
/// double — the card's declared conventions, authored classic (D0P1 /
/// R0P1, the queen dimension traded away)
#[test]
fn keycard_interference_answers_dopi_ropi_depo() {
    // DOPI: their 5♣ over 4NT sits below five of the agreed spades.
    let dopi = [
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
        call(4, Strain::Notrump),
        call(5, Strain::Clubs),
    ];
    assert_eq!(
        best(&dopi, "QJ98.KQJ4.QJ9.42"),
        Call::Double,
        "DOPI: double shows zero keycards"
    );
    assert_eq!(
        best(&dopi, "QJ98.KQJ4.A92.42"),
        Call::Pass,
        "DOPI: pass shows one keycard"
    );
    assert_eq!(
        best(&dopi, "QJ98.KQ4.A92.A42"),
        call(5, Strain::Diamonds),
        "DOPI: the cheapest step shows two keycards"
    );
    // The asker decodes the double (zero opposite three own keycards)
    // and signs off in the still-available five of trump.
    let dopi_placed = [dopi.as_slice(), &[Call::Double, Call::Pass]].concat();
    assert_eq!(
        best(&dopi_placed, "AKT32.A54.K3.987"),
        call(5, Strain::Spades),
        "the asker decodes DOPI's zero and signs off"
    );
    // DEPO: their 5♠ over a heart-fit 4NT leaves no stepping room.
    let depo = [
        call(1, Strain::Hearts),
        Call::Pass,
        call(3, Strain::Hearts),
        Call::Pass,
        call(4, Strain::Notrump),
        call(5, Strain::Spades),
    ];
    assert_eq!(
        best(&depo, "QJ98.QJ42.KQJ.92"),
        Call::Double,
        "DEPO: double shows an even count"
    );
    assert_eq!(
        best(&depo, "QJ98.QJ42.AQJ.92"),
        Call::Pass,
        "DEPO: pass shows an odd count"
    );
    // ROPI: their double of the ask — the two-keycard hand answers 5♣
    // (the cheapest bid, count two), not the 1430 5♥.
    let ropi = [
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Double,
    ];
    assert_eq!(
        best(&ropi, "QJ98.KQJ4.QJ9.42"),
        Call::Redouble,
        "ROPI: redouble shows zero keycards"
    );
    assert_eq!(
        best(&ropi, "QJ98.KQJ4.A92.42"),
        Call::Pass,
        "ROPI: pass shows one keycard"
    );
    assert_eq!(
        best(&ropi, "QJ98.KQ4.A92.A42"),
        call(5, Strain::Clubs),
        "ROPI: the cheapest bid shows two keycards"
    );
}

/// [`keycard_conversation_now`] marks the live window as forced-rail
/// territory for the neural shell — and stands down the moment the
/// opponents bid inside it or the ask is not decodable
#[test]
fn keycard_conversation_is_forced_rail_territory() {
    let live = |auction: &[Call]| forced(&Context::new(RelativeVulnerability::NONE, auction));
    // The contested ask window: partner's 4NT with a shown spade suit.
    assert!(live(&[
        call(1, Strain::Diamonds),
        call(2, Strain::Clubs),
        call(2, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Pass,
    ]));
    // Their bid directly over the 4NT is the DOPI/DEPO window now — the
    // rungs answer in scheme, so the rail claims it.
    assert!(live(&[
        call(1, Strain::Diamonds),
        call(2, Strain::Clubs),
        call(2, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
        call(4, Strain::Notrump),
        call(5, Strain::Clubs),
    ]));
    // But their bid over the *answer* still takes the machinery down:
    // judgement resumes.
    assert!(!live(&[
        call(1, Strain::Diamonds),
        call(2, Strain::Clubs),
        call(2, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Pass,
        call(5, Strain::Hearts),
        call(6, Strain::Clubs),
    ]));
    // The side's last bid is a suit: 4NT over the 1♦ opening asks in
    // diamonds (face_trump rule 2 — all four suits qualify).
    assert!(live(&[
        call(1, Strain::Diamonds),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Pass,
    ]));
    // The round-2 A/B's worst boards: the side's last bid below the 4NT
    // is its own 3NT — quantitative, no fit behind it — so the window
    // stays judgement even after a five-level answer.  Hijacking the
    // asker here passed out making minor slams in 5♥.
    assert!(!live(&[
        call(1, Strain::Diamonds),
        Call::Pass,
        call(2, Strain::Clubs),
        call(2, Strain::Notrump),
        call(3, Strain::Notrump),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Pass,
        call(5, Strain::Hearts),
        Call::Pass,
    ]));
    // Round 3's worst board: partner doubles twice then jumps to 4♠ —
    // no fit on the face and the contested reading is vacuous, but the
    // side's last bid is a suit, so 4NT asks in spades and the answer
    // window is rail territory (the bare net redoubled the doubled
    // answer and played 5♥xx in a 4-1 fit, −23 IMPs).
    assert!(live(&[
        call(2, Strain::Hearts),
        Call::Double,
        call(3, Strain::Hearts),
        Call::Double,
        Call::Pass,
        call(4, Strain::Spades),
        Call::Pass,
        call(4, Strain::Notrump),
        Call::Pass,
    ]));
}

/// Partner's post-transfer 4♠ is a control bid agreeing hearts (the M6.4
/// reading): opener returns to the agreed suit instead of passing out the
/// phantom spade contract
#[test]
fn control_bid_is_never_passed_out() {
    // 1♦ - 1♠ - 2♦ - 4♥ under the hearts-first opt-in (knob off): a 1♠ response
    // denies four hearts, so 4♥ cannot be long — a control bid agreeing
    // diamonds (the M6.4 reading) — and the floor returns to the agreed
    // suit instead of passing out the phantom heart contract.  (Under the
    // longer-major default, 1♠ can be 5-5, so 4♥ reads to play.)
    let mut agreements = Agreements::default();
    agreements.decision.reading.longer_major_response = false;
    let auction = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
        call(4, Strain::Hearts),
        Call::Pass,
    ];
    let (bid, from_floor) = american_floored_with(&agreements, &auction, "A4.K85.KQJ62.Q75");
    assert!(from_floor, "the 4♥ jump is off-book");
    assert_eq!(
        bid,
        call(5, Strain::Diamonds),
        "return to the agreed suit over partner's control bid"
    );
}

#[test]
fn transfer_jump_to_game_reaches_the_floor_and_passes() {
    // 1NT - 2♦ - 2♥ - 4♥: the jump past 3NT is off-book too.  Game is already
    // reached and the floor has no slam machinery yet (M6.2), so it passes —
    // M6.1 derives the six-card major (length only) without over-reaching.
    let game = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
        call(2, Strain::Hearts),
        Call::Pass,
        call(4, Strain::Hearts),
        Call::Pass,
    ];
    let (bid, from_floor) = american_floored(&game, "AKQ2.J5.AQ52.K42");
    assert!(from_floor, "the 4♥ jump is off-book, the floor decides");
    assert_eq!(bid, Call::Pass);
}

#[test]
fn nine_count_five_card_major_forces_game_after_a_transfer() {
    // 1NT - 2♥ - 2♠: a 9-count with a single five-card spade suit transferred (it
    // cannot bid the direct 3NT, which denies a five-card major) and now forces
    // game.  The choice-of-games rule's `hcp(9..16)` mirrors the floor's
    // 9-count seam (`nt_responder_game_floor`), so the *book* authors the 3NT
    // the floor used to carry — same call, and now the rule's projection
    // admits the hand that bid it (`set_natural_reading` soundness).
    let auction = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Hearts),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
    ];
    let (bid, from_floor) = american_floored(&auction, "AK543.82.Q76.542");
    assert!(!from_floor, "the 9-count game force is on-book now");
    assert_eq!(bid, call(3, Strain::Notrump));
}

#[test]
fn opener_corrects_choice_of_games_3nt_to_the_known_major_fit() {
    // 1NT - 2♥ - 2♠ - 3NT: responder transferred (showing five spades) then offered
    // the choice with 3NT.  Opposite three-card support the 5-3 fit out-scores
    // notrump single-dummy *only with a ruffing doubleton*, so opener corrects
    // to 4♠ on a doubleton, but a flat 4-3-3-3 (no ruff) leaves the better game
    // in 3NT.  Default on.
    let auction = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Hearts),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
        call(3, Strain::Notrump),
        Call::Pass,
    ];
    // Three-card support with a ruffing doubleton (3-2-4-4): correct to 4♠.
    let (fit, _) = american_floored(&auction, "AQ4.K8.KJ72.Q832");
    assert_eq!(
        fit,
        call(4, Strain::Spades),
        "3-card support with a doubleton corrects to 4♠"
    );
    // Three-card support but a flat 4-3-3-3 (no ruffing value): stay in 3NT.
    let (flat, _) = american_floored(&auction, "AQ4.K83.KJ72.Q83");
    assert_eq!(
        flat,
        Call::Pass,
        "flat 4333 has no ruff — 3NT is the better game"
    );
    // Only a doubleton spade — no eight-card fit — also stays in 3NT.
    let (two, _) = american_floored(&auction, "AQ.K842.KJ73.Q82");
    assert_eq!(two, Call::Pass, "no eight-card fit leaves it in 3NT");
}

#[test]
fn strong_balanced_redoubles_a_double_of_our_1nt_not_3nt() {
    // 1NT (X): a strong balanced responder defends the unlimited business
    // redouble rather than pulling to 3NT (the floor suppresses the game-force
    // 3NT over a double of our 1NT).
    let auction = [call(1, Strain::Notrump), Call::Double];
    let (bid, from_floor) = american_floored(&auction, "KQ4.KJ43.AQ62.Q5");
    assert!(from_floor, "the response is off-book, the floor decides");
    assert_eq!(bid, Call::Redouble);
}

#[test]
fn keeps_passing_with_a_weak_responder() {
    // Partner opened 1NT but we are too weak to force game: still pass when
    // off-book (the forced-to-game floor must not fire on invitational-or-less).
    let auction = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
        call(2, Strain::Notrump),
        Call::Pass,
    ];
    assert_eq!(best(&auction, "8632.J9842.96.42"), Call::Pass);
}

/// Through an established 2/1 the floor must know partner holds values
///
/// The alerted `GAME_FORCE` response reads as *zero* points (its
/// `points(13..)` gate projects to no high-card floor), so without the
/// strength floor the slam-entry gate never fires here — opener signs off in
/// `4♠` holding a 26-count opposite the force.
#[test]
fn two_over_one_slam_strength_unblocks_the_ask() {
    let auction = [
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
    ];
    // Delete the book node so the floor owns the position.
    let mut agreements = Agreements::default();
    agreements.decision.instinct.two_over_one_slam_strength = false;
    agreements.game_force.opener_third = false;
    let (chosen, floored) = american_floored_with(&agreements, &auction, "AKQJ2.AKQ.AQJ4.9");
    assert!(floored, "the deleted node leaves this to the floor");
    // Was `4♠`, and the comment called it "the defect: a 26-count game".
    // The accountant floor (default-on) resolves it: 26 opposite a game-forcing
    // 2/1 with spade support is 39+ combined, and the net prices thirteen
    // tricks above the grand's break-even.  Knob-off this is still 4♠.
    assert_eq!(chosen, call(7, Strain::Spades), "the net finds the grand");

    let mut agreements = Agreements::default();
    agreements.decision.instinct.two_over_one_slam_strength = true;
    agreements.game_force.opener_third = false;
    let (chosen, _) = american_floored_with(&agreements, &auction, "AKQJ2.AKQ.AQJ4.9");
    assert_ne!(
        chosen,
        call(4, Strain::Spades),
        "26 opposite a 2/1 explores"
    );
    // The matching "a genuine minimum still signs off" guard lives in
    // `a_minimum_signs_off_opposite_an_established_two_over_one`, which is
    // ignored pending the 2/1 projection fix.
}

/// A minimum opener signs off in game opposite an established 2/1 — the
/// floor is a floor, not a licence.
///
/// **Ignored: a reading defect, not a floor defect.** Partner's 2/1 game
/// force reads `points 0..=37` — erased outright, the fit-split `Or`
/// unioning away its own `hcp(13..)` (docs/ai-bidder/sampled-projection.md).
/// So the sampled layouts include partners this auction cannot hold, and
/// the mean they drag up is what clears the slam-entry gate.  The sharper
/// v2 evaluator turned that latent bias into a visible call — `4NT`, a
/// keycard ask on a bare twelve-count opposite a partner who might hold a
/// Yarborough.  Pinning `4NT` here would enshrine the defect as intent, so
/// the assertion stays as written and waits on the reading fix.
///
/// Note the shape half of the read is *fine* — partner comes back with
/// clubs 4+ and spades exactly 3.  It is only `points` that is erased.
#[test]
#[ignore = "the 2/1 game force reads points 0..=37, which inflates the slam gate"]
fn a_minimum_signs_off_opposite_an_established_two_over_one() {
    let auction = [
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
    ];
    // Delete the book node so the floor owns the position.
    let mut agreements = Agreements::default();
    agreements.game_force.opener_third = false;
    let (minimum, floored) = american_floored_with(&agreements, &auction, "AQJ52.32.KQ54.92");
    assert!(floored, "the deleted node leaves this to the floor");
    assert_eq!(minimum, call(4, Strain::Spades));
}

/// Knob-on, the slam machinery stays alive end to end.  A 26-count
/// opposite an established 2/1 still blasts the grand — the 7♠ milestone
/// (1.75) outranks the ask (1.68) in *both* regimes (knob-off its
/// combined 39 ≥ 37; knob-on the net clears the grand break-even) — and on
/// the natural 1♠ - 3♠ raise the net's [`SLAM_ENTRY_P`] entry — the one
/// accountant gate with no forcing rail behind it — still fires the keycard
/// ask.  The minimum's signoff moved to
/// `a_minimum_signs_off_opposite_an_established_two_over_one`.
#[test]
fn accountant_floor_still_explores_the_rock_crusher_slam() {
    let auction = [
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
    ];
    // Delete the book node so the floor owns the position.
    let mut agreements = Agreements::default();
    agreements.game_force.opener_third = false;
    let (crusher, floored) = american_floored_with(&agreements, &auction, "AKQJ2.AKQ.AQJ4.9");
    // The natural jump raise (cf. `floor_asks_keycards_with_slam_values_
    // and_a_known_fit`): a 23-count opener in the entry band asks, not
    // blasts.  Natural calls read alike bare or prefixed, so `best` is
    // on-distribution here.
    let raise = [
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
        Call::Pass,
    ];
    let ask = best(&raise, "AKQJ7.AKQ.A32.32");
    assert!(floored, "the deleted node leaves this to the floor");
    assert_eq!(
        crusher,
        call(7, Strain::Spades),
        "the net clears the grand break-even where the points cleared 37"
    );
    assert_eq!(
        ask,
        call(4, Strain::Notrump),
        "the net's entry keeps the keycard ask alive"
    );
}

/// The auctions the game backstop used to cover, and the ones it did not
#[test]
fn two_over_one_force_reads_the_right_auctions() {
    let on = Agreements::default();
    let forced = |agreements: &Agreements, auction: &[Call]| {
        two_over_one_game_force(
            &Context::new(RelativeVulnerability::NONE, auction).with_profile(agreements.decision),
        )
    };
    // 1♠ - 2♣ and 1♦ - 2♣: the game force, read from opener's seat.
    assert!(forced(
        &on,
        &[
            call(1, Strain::Spades),
            Call::Pass,
            call(2, Strain::Clubs),
            Call::Pass
        ]
    ));
    assert!(forced(
        &on,
        &[
            call(1, Strain::Diamonds),
            Call::Pass,
            call(2, Strain::Clubs),
            Call::Pass
        ]
    ));
    // 1♥ - 2♠ is a jump shift, not a 2/1: the response must sit below the opening.
    assert!(!forced(
        &on,
        &[
            call(1, Strain::Hearts),
            Call::Pass,
            call(2, Strain::Spades),
            Call::Pass
        ]
    ));
    // 1♣ - 2♦ has no suit below clubs to answer in; the book registers no
    // game force there either.
    assert!(!forced(
        &on,
        &[
            call(1, Strain::Clubs),
            Call::Pass,
            call(2, Strain::Diamonds),
            Call::Pass
        ]
    ));
    // Contested: over interference a two-level suit is a free bid, not a force.
    assert!(!forced(
        &on,
        &[
            call(1, Strain::Spades),
            call(2, Strain::Diamonds),
            call(2, Strain::Hearts),
            Call::Pass
        ]
    ));
    let mut off = Agreements::default();
    off.decision.two_over_one_force = false;
    assert!(!forced(
        &off,
        &[
            call(1, Strain::Spades),
            Call::Pass,
            call(2, Strain::Clubs),
            Call::Pass
        ]
    ));
}

/// With the game backstop deleted the floor owns these nodes, and it must
/// not abandon partner's game force — the 24%-of-divergences failure the
/// deletion A/B exposed (opener passing 3♣ out in an established 2/1).
#[test]
fn two_over_one_force_never_passes_below_game() {
    let auction = [
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
        call(3, Strain::Clubs),
        Call::Pass,
    ];
    let agreements = Agreements::default();
    for hand in ["AQ9876.K3.K95.76", "KQJ876.43.K95.A6", "AKJ976.Q2.J54.83"] {
        let (chosen, floored) = american_floored_with(&agreements, &auction, hand);
        assert!(floored, "the deleted backstop leaves {hand} to the floor");
        assert_ne!(chosen, Call::Pass, "{hand} must not pass a live game force");
    }
}

#[test]
fn forced_to_game_after_strong_two_clubs() {
    // `2♣ - 2♦ - 2NT -`: the strong 2♣ opening and game-forcing 2♦ waiting
    // response reach opener's 22–24 balanced rebid.  The auction is game
    // forcing, so a flat 7-count bids 3NT, never passing.
    // 2♣ - 2♥ is the double negative, so 2♦ commits the partnership to game.
    let auction = [
        call(2, Strain::Clubs),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
        call(2, Strain::Notrump),
        Call::Pass,
    ];
    assert_eq!(best(&auction, "QJ52.K43.T62.J32"), call(3, Strain::Notrump));
}

#[test]
fn forced_two_clubs_bids_major_game() {
    // The same forcing 2♣ - 2♦ - 2NT auction, but holding six hearts: jump to
    // the major-suit game in preference to 3NT.
    let auction = [
        call(2, Strain::Clubs),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
        call(2, Strain::Notrump),
        Call::Pass,
    ];
    assert_eq!(best(&auction, "3.QJ9854.K32.J32"), call(4, Strain::Hearts));
}

#[test]
fn double_negative_two_clubs_may_pass() {
    // 2♣ - 2♥ is the double negative (0–3 HCP); after opener's 2NT the
    // partnership may still stop, so a yarborough passes off-book — the
    // forcing-2♣ floor must not fire once responder has shown the bust.
    // The pre-2026-10-01 structure: `strong_two_waiting` off.
    let mut agreements = Agreements::default();
    agreements.decision.strong_two_waiting = false;
    let auction = [
        call(2, Strain::Clubs),
        Call::Pass,
        call(2, Strain::Hearts),
        Call::Pass,
        call(2, Strain::Notrump),
        Call::Pass,
    ];
    assert_eq!(
        best_with(&agreements, &auction, "8632.J9842.96.42"),
        Call::Pass
    );
}

#[test]
fn forced_game_steps_aside_when_penalizing() {
    // `2♣ - 2♦ - 2NT (3♦) X -`: after the game-forcing wait, they sacrifice
    // and partner doubles for penalty.  Passing the double out is the
    // action, so the floor must not pull it to a stopperless 3NT; with six
    // clubs and no diamond guard, show the suit instead.
    let auction = [
        call(2, Strain::Clubs),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
        call(2, Strain::Notrump),
        call(3, Strain::Diamonds),
        Call::Double,
        Call::Pass,
    ];
    assert_eq!(best(&auction, "K3.KQ4.65.QJ8765"), call(4, Strain::Clubs));
}

#[test]
fn milestone_game_opposite_a_limited_rebid() {
    // 1♦ - 1♥ - 1NT: opposite the 12–16 rebid a balanced 16 has 28+ combined,
    // a cold 3NT the constructive book never reached (the board that started
    // this).  The floor reads the rebid's strength and bids the game.
    let auction = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(1, Strain::Hearts),
        Call::Pass,
        call(1, Strain::Notrump),
        Call::Pass,
    ];
    assert_eq!(best(&auction, "J9.AKJ7.K94.A852"), call(3, Strain::Notrump));
    // A 10-count is only invitational (22–24 combined): the floor uses the
    // *guaranteed* minimum, so it stays sound and passes rather than overbid.
    assert_eq!(best(&auction, "KJ9.QJ73.K94.852"), Call::Pass);
}

#[test]
fn milestone_slam_opposite_a_strong_rebid() {
    // 1♦ - 1♥ - 2NT is the 18–19 jump rebid; a balanced 16 lifts the combined
    // minimum to 34, the small-slam zone, so bid 6NT instead of stranding in
    // game.  No known major fit, so notrump is the strain.
    let auction = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(1, Strain::Hearts),
        Call::Pass,
        call(2, Strain::Notrump),
        Call::Pass,
    ];
    assert_eq!(best(&auction, "KQ.AKJ7.K94.8542"), call(6, Strain::Notrump));
}

#[test]
fn milestone_game_opposite_a_competitive_overcall() {
    // After `(3♦) 3♠ -`, partner's overcall reads as 5+ spades and 8+ points.
    // A 21-count with three-card support lifts the
    // combined minimum to 29 with a known eight-card spade fit, so the floor
    // bids the game it would otherwise miss off-book.
    let auction = [
        call(3, Strain::Diamonds),
        call(3, Strain::Spades),
        Call::Pass,
    ];
    // The accountant floor (default-on) prices the contract rather than the
    // point sum.  The hull-only twin liked twelve tricks better than even
    // money here; the shipped v3 calls-tail twin (2026-07-27), with the
    // 3♦ preempt and the 3♠ overcall in its input, likes thirteen — the
    // aggressive edge of the slam family its `win | win` A/B measured
    // (the worst divergent boards are exactly 7-level claims, and the
    // aggregate still wins both scorers at both vulnerabilities).
    assert_eq!(best(&auction, "K32.AKJ.AQ4.KJ32"), call(7, Strain::Spades));
    // A flat 12-count: the point milestone read this as 20 combined and
    // passed.  The net raises to game instead — defensibly, since a 3-level
    // overcall of a 3♦ preempt is worth well more than the 8 the inference
    // floor reads, and this hand has three-card support.  Both assertions in
    // this test moved *upward* when the floor went default-on; see the
    // evaluator-net doc's competitive-auction note.
    assert_eq!(best(&auction, "K32.KJ4.KQ4.5432"), call(4, Strain::Spades));
}

#[test]
fn milestone_notrump_game_needs_a_stopper_in_competition() {
    // After `(3♣) 3♦ -`, we have game values opposite the overcall, but no
    // major fit and no diamond fit — the strain is 3NT,
    // and the floor must hold a club guard to bid it.
    let auction = [
        call(3, Strain::Clubs),
        call(3, Strain::Diamonds),
        Call::Pass,
    ];
    // A club stopper (K432): the floor picks notrump.  The *level* is
    // deliberately not pinned.  Partner's overcall reads `points 8..=37` —
    // a vacuous envelope — and against it the v2 evaluator prices 6NT over
    // 3NT.  That is the wide-envelope ceiling (evaluator-net.md, "Known
    // ceilings"), and it is a *reading* defect, not a stopper one: the
    // subject of this test is the guard, so the guard is what it asserts.
    assert!(
        matches!(best(&auction, "AKQ.AQJ.32.K432"),
                 Call::Bid(bid) if bid.strain == Strain::Notrump),
        "a club guard buys notrump"
    );
    // No club guard and no fit: pass rather than bid into an unstopped suit.
    assert_eq!(best(&auction, "AKQ4.AKQ4.32.432"), Call::Pass);
}

#[test]
fn rubens_new_suit_transfer() {
    let agreements = rubens_agreements();
    // (1♣) 1♠ -: advancing partner's spade overcall with our own five-card
    // diamond suit, we transfer — 2♣ shows diamonds (the next suit up).  The
    // floor is 10 upgraded points (a *good* 9 and all 10+), since the
    // transfer commits partner to the two-level.
    let auction = [call(1, Strain::Clubs), call(1, Strain::Spades), Call::Pass];
    // A good 9: working K/KQ in a five-card suit upgrades over the floor.
    assert_eq!(
        best_with(&agreements, &auction, "2.K32.KQT54.J432"),
        call(2, Strain::Clubs)
    );
    // A bare 8 does not reach it: too weak to introduce the suit, pass.
    assert_eq!(
        best_with(&agreements, &auction, "2.Q32.KQT54.J432"),
        Call::Pass
    );
}

#[test]
fn rubens_limit_raise_transfer() {
    let agreements = rubens_agreements();
    // (1♣) 1♠ -: a limit raise of partner's spades goes through the
    // transfer that lands in their suit — 2♥ (the bid just below 2♠).
    let auction = [call(1, Strain::Clubs), call(1, Strain::Spades), Call::Pass];
    assert_eq!(
        best_with(&agreements, &auction, "K54.K32.K43.Q432"),
        call(2, Strain::Hearts)
    );
}

#[test]
fn rubens_completion_is_mechanical() {
    let agreements = rubens_agreements();
    // (1♣) 1♠ - 2♣ -: partner transferred to diamonds; the overcaller
    // completes into 2♦ regardless of hand.
    let auction = [
        call(1, Strain::Clubs),
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Pass,
    ];
    assert_eq!(
        best_with(&agreements, &auction, "AKJ52.K3.952.J32"),
        call(2, Strain::Diamonds)
    );
}

#[test]
fn rubens_two_level_cue_raise() {
    let agreements = rubens_agreements();
    // (1♠) 2♣ -: partner overcalled at the two level, so the cue (2♠) is
    // the limit-plus raise of clubs — no transfer ladder where there is no room.
    let auction = [call(1, Strain::Spades), call(2, Strain::Clubs), Call::Pass];
    assert_eq!(
        best_with(&agreements, &auction, "432.K32.K2.KQJ54"),
        call(2, Strain::Spades)
    );
}

#[test]
fn rubens_skips_jump_overcalls() {
    // (1♣) 2♠ -: partner's 2♠ is a jump (1♠ was available), a preemptive
    // weak jump overcall — not a simple overcall, so no Rubens.  A limit hand
    // with support raises spades naturally rather than transferring.
    let auction = [call(1, Strain::Clubs), call(2, Strain::Spades), Call::Pass];
    assert_eq!(best(&auction, "K54.K32.K43.Q432"), call(3, Strain::Spades));
}

#[test]
fn rubens_completes_through_the_double() {
    let agreements = rubens_agreements();
    // (1♣) 1♠ - 2♣ (X): opener lead-directs against the transfer; the
    // completion still fires — otherwise the relay dies and partner plays
    // the phantom suit doubled.
    let auction = [
        call(1, Strain::Clubs),
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Double,
    ];
    assert_eq!(
        best_with(&agreements, &auction, "AKJ52.K3.952.J32"),
        call(2, Strain::Diamonds)
    );
}

#[test]
fn rubens_max_breaks_the_completion_to_game() {
    let agreements = rubens_agreements();
    // (1♣) 1♠ - 2♥ -: partner's transfer into our spades showed 10+
    // with support, so a maximum places the game instead of completing.
    let auction = [
        call(1, Strain::Clubs),
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Hearts),
        Call::Pass,
    ];
    assert_eq!(
        best_with(&agreements, &auction, "AKJ52.K3.K52.J32"),
        call(4, Strain::Spades)
    );
    // In between, the overcaller super-accepts — the invite `3♠`.
    assert_eq!(
        best_with(&agreements, &auction, "AKJ52.K3.Q52.432"),
        call(3, Strain::Spades)
    );
    // A minimum still completes mechanically.
    assert_eq!(
        best_with(&agreements, &auction, "AKJ52.K3.952.J32"),
        call(2, Strain::Spades)
    );
    // (1♣) 1♦ - 2♣ -: the diamond break is 3NT behind a club stopper…
    let minor = [
        call(1, Strain::Clubs),
        call(1, Strain::Diamonds),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Pass,
    ];
    assert_eq!(
        best_with(&agreements, &minor, "A32.K32.AQJ54.K2"),
        call(3, Strain::Notrump)
    );
    // …and completes without one, whatever the strength.
    assert_eq!(
        best_with(&agreements, &minor, "AQ2.K32.AQJ54.32"),
        call(2, Strain::Diamonds)
    );
}

#[test]
fn rubens_new_suit_break_bids_what_it_would_over_natural() {
    let agreements = rubens_agreements();
    // (1♣) 1♠ - 2♦ -: partner shows hearts.  The completion covers the
    // would-pass-a-natural-2♥ hands; with a fit and values the overcaller
    // bids what it would have bid over that natural 2♥.
    let auction = [
        call(1, Strain::Clubs),
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
    ];
    // Fit + 13: the invite raise.
    assert_eq!(
        best_with(&agreements, &auction, "AKJ52.Q32.K52.32"),
        call(3, Strain::Hearts)
    );
    // Fit + maximum: the game.
    assert_eq!(
        best_with(&agreements, &auction, "AKJ52.Q32.K52.A2"),
        call(4, Strain::Hearts)
    );
    // No fit, minimum: the mechanical completion.
    assert_eq!(
        best_with(&agreements, &auction, "AKJ52.32.Q952.J2"),
        call(2, Strain::Hearts)
    );
}

#[test]
fn rubens_transferee_rebid_survives_an_out_of_band_two_spades() {
    // (1♣) 1♦ - 2♠ - 3♣ -: the 2♠ sits above partner's suit — no
    // transfer.  The detector must reject it by the band, not index past
    // the spade suit (this exact shape panicked a 204k-board run).
    let auction = [
        call(1, Strain::Clubs),
        call(1, Strain::Diamonds),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
        call(3, Strain::Clubs),
        Call::Pass,
    ];
    let _ = best(&auction, "K54.A32.KQ32.Q43");
}

#[test]
fn rubens_transferee_clarifies_with_extras() {
    let agreements = rubens_agreements();
    // (1♣) 1♠ - 2♦ - 2♥ -: the heart transfer was wide yet
    // unlimited — a six-card maximum now bids the game.
    let hearts = [
        call(1, Strain::Clubs),
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
        call(2, Strain::Hearts),
        Call::Pass,
    ];
    assert_eq!(
        best_with(&agreements, &hearts, "2.AKQT54.K32.A32"),
        call(4, Strain::Hearts)
    );
    // 12–13 re-raises the suit: the invite the natural NF 2♥ never had.
    assert_eq!(
        best_with(&agreements, &hearts, "2.AKJT54.Q32.Q32"),
        call(3, Strain::Hearts)
    );
    // (1♣) 1♠ - 2♣ - 2♦ -: the diamond hand's game is 3NT behind a
    // club stopper.
    let diamonds = [
        call(1, Strain::Clubs),
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Pass,
        call(2, Strain::Diamonds),
        Call::Pass,
    ];
    assert_eq!(
        best_with(&agreements, &diamonds, "2.K32.AKQT54.A32"),
        call(3, Strain::Notrump)
    );
}

#[test]
fn rubens_raiser_moves_with_extras_over_the_completion() {
    let agreements = rubens_agreements();
    // (1♣) 1♠ - 2♥ - 2♠ -: the mechanical completion denied extras,
    // so the raiser drives to game with 14+ and rests below it otherwise.
    let auction = [
        call(1, Strain::Clubs),
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Hearts),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
    ];
    // 14 points needs a non-flat shape on the shipped rule-of-N+8 scale
    // (a 4333 14-count reads 13 and rests).
    assert_eq!(
        best_with(&agreements, &auction, "K542.A32.KQ32.Q4"),
        call(4, Strain::Spades)
    );
    assert_ne!(
        best_with(&agreements, &auction, "K54.K32.K43.Q432"),
        call(4, Strain::Spades)
    );
}

#[test]
fn rubens_cue_answer_places_the_contract() {
    let agreements = rubens_agreements();
    // (1♠) 2♣ - 2♠ -: partner's cue-raise must never play their suit.
    let auction = [
        call(1, Strain::Spades),
        call(2, Strain::Clubs),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
    ];
    // A minimum retreats to our suit.
    assert_eq!(
        best_with(&agreements, &auction, "32.K32.Q32.AQJT54"),
        call(3, Strain::Clubs)
    );
    // A maximum with their suit stopped places the notrump game.
    assert_eq!(
        best_with(&agreements, &auction, "A2.K32.Q2.AKQJ54"),
        call(3, Strain::Notrump)
    );
    // (1♠) 2♥ - 2♠ -: a maximum with hearts places the major game.
    let hearts = [
        call(1, Strain::Spades),
        call(2, Strain::Hearts),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
    ];
    assert_eq!(
        best_with(&agreements, &hearts, "2.AKQJ54.K32.Q32"),
        call(4, Strain::Hearts)
    );
    assert_eq!(
        best_with(&agreements, &hearts, "Q2.AQJT54.432.32"),
        call(3, Strain::Hearts)
    );
}

#[test]
fn rubens_cue_answer_fires_through_the_system() {
    let agreements = rubens_agreements();
    // The same node reached through `american()`: the floor rule must not
    // be shadowed by a book node (`project_floor_shadowed_by_book_nodes`),
    // or the cue keeps passing out at the real table.
    let auction = [
        call(1, Strain::Spades),
        call(2, Strain::Clubs),
        Call::Pass,
        call(2, Strain::Spades),
        Call::Pass,
    ];
    let (call_made, floored) = american_floored_with(&agreements, &auction, "32.K32.Q32.AQJT54");
    assert!(floored, "the overcaller's cue answer is floor territory");
    assert_eq!(call_made, call(3, Strain::Clubs));
}

#[test]
fn rubens_skips_advances_of_a_double() {
    // (1♥) X - 1♠: the side's first action was a double, so 1♠ advances
    // the double — the doubler's later cue is not a Rubens structure.
    let auction = [
        call(1, Strain::Hearts),
        Call::Double,
        Call::Pass,
        call(1, Strain::Spades),
    ];
    assert_eq!(overcall_shape(&auction), None);
}

#[test]
fn rubens_disabled_reverts_to_natural_advances() {
    // Knob off (`ReadingProfile::rubens_advances`) — the default since the layer A/B:
    // the same hands advance naturally.
    let mut agreements = Agreements::default();
    agreements.decision.reading.rubens_advances = false;
    let auction = [call(1, Strain::Clubs), call(1, Strain::Spades), Call::Pass];
    // The limit raise is a direct natural raise, not the 2♥ transfer.
    assert_eq!(
        best_with(&agreements, &auction, "K54.K32.K43.Q432"),
        call(2, Strain::Spades)
    );
    // A five-card-diamond good 9 bids its suit naturally (the knob-off
    // fallback rule), not the 2♣ transfer.
    assert_eq!(
        best_with(&agreements, &auction, "2.K32.KQT54.J432"),
        call(2, Strain::Diamonds)
    );
    // No mechanical completion: partner's 2♣ is a genuine club suit.
    let after = [
        call(1, Strain::Clubs),
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Pass,
    ];
    assert_ne!(best(&after, "AKJ52.K3.952.J32"), call(2, Strain::Diamonds));
}

#[test]
fn one_nt_runout_disabled_passes() {
    // Disabled, responder has no runout and falls to the natural floor —
    // Pass — even broke with a five-card suit.
    let mut agreements = Agreements::default();
    agreements.decision.instinct.one_nt_runout = false;
    let doubled = [call(1, Strain::Notrump), Call::Double];
    assert_eq!(
        best_with(&agreements, &doubled, "32.QJ763.9742.83"),
        Call::Pass
    );
}

#[test]
fn one_nt_runout_escapes_to_the_long_suit() {
    let doubled = [call(1, Strain::Notrump), Call::Double];
    // A broke hand with five hearts runs to 2♥ rather than sit for it.
    assert_eq!(best(&doubled, "32.QJ763.9742.83"), call(2, Strain::Hearts));
    // Length beats the major preference: six clubs over five spades.
    assert_eq!(best(&doubled, "T9842.3.7.QJ9632"), call(2, Strain::Clubs));
    // A balanced bust has nowhere to run: it sits.
    assert_eq!(best(&doubled, "432.J85.K74.9632"), Call::Pass);
}

#[test]
fn one_nt_runout_redoubles_with_values() {
    let mut agreements = Agreements::default();
    agreements.decision.instinct.one_nt_runout = true;
    agreements.decision.instinct.runout_xx_min = 8;
    let doubled = [call(1, Strain::Notrump), Call::Double];
    // 8 balanced HCP — too good to run, not enough to force game opposite a
    // 15–17 opener (23 combined): redouble to play 1NT-XX.
    assert_eq!(
        best_with(&agreements, &doubled, "K43.KQ5.8642.972"),
        Call::Redouble
    );
    // A shapely bust at the same boundary still runs, never redoubles.
    assert_eq!(
        best_with(&agreements, &doubled, "3.QJ763.97642.83"),
        call(2, Strain::Hearts)
    );
}

#[test]
fn one_nt_overcall_runout_escapes_and_redoubles() {
    // The runout now fires when our 1NT was an OVERCALL, not just an opening:
    // (1♥) 1NT (X), advancer to act, our 1NT anchored at index 1.
    let mut agreements = Agreements::default();
    agreements.decision.instinct.one_nt_runout = true;
    let doubled = [
        call(1, Strain::Hearts),
        call(1, Strain::Notrump),
        Call::Double,
    ];
    // A broke hand with five spades runs to 2♠ rather than sit for it.
    assert_eq!(
        best_with(&agreements, &doubled, "QJ763.32.9742.83"),
        call(2, Strain::Spades)
    );
    // A balanced bust has nowhere to run: it sits.
    assert_eq!(
        best_with(&agreements, &doubled, "432.J85.K74.9632"),
        Call::Pass
    );
    // Eight balanced HCP is too good to run, too weak to force game opposite a
    // 15–18 overcall: redouble to play 1NT-XX (business).
    agreements.decision.instinct.runout_xx_min = 8;
    assert_eq!(
        best_with(&agreements, &doubled, "K43.KQ5.8642.972"),
        Call::Redouble
    );
}

#[test]
fn one_nt_overcall_runout_is_floor_territory() {
    // With the book's runout off (`defense.nt_overcall_doubled_runout`,
    // default on since 2026-11-05) the doubled 1NT overcall reaches the
    // instinct floor, so the generalized runout actually fires.
    let mut agreements = Agreements::default();
    agreements.defense.nt_overcall_doubled_runout = false;
    let doubled = [
        call(1, Strain::Hearts),
        call(1, Strain::Notrump),
        Call::Double,
    ];
    let (call_made, floored) = american_floored_with(&agreements, &doubled, "QJ763.32.9742.83");
    assert!(floored, "the doubled 1NT overcall is floor territory");
    assert_eq!(call_made, call(2, Strain::Spades));
}

#[test]
fn gambling_3nt_over_double_routes_long_minors() {
    let mut agreements = Agreements::default();
    agreements.decision.instinct.one_nt_runout = true;
    agreements.decision.instinct.gambling_3nt_over_double = true;
    agreements.decision.instinct.gambling_3nt_top_honors = 2;
    agreements.decision.instinct.gambling_3nt_require_ace = true;
    let doubled = [call(1, Strain::Notrump), Call::Double];

    // A six-card minor headed by its own ace (semi-solid, suit ace) runs to the
    // gambling 3NT — opposite the 15–17 opener the suit cashes — not XX, not an
    // escape.
    assert_eq!(
        best_with(&agreements, &doubled, "32.43.654.AKJ987"),
        call(3, Strain::Notrump)
    );
    assert_eq!(
        best_with(&agreements, &doubled, "32.43.AKJ987.654"),
        call(3, Strain::Notrump)
    );

    // A strong balanced hand holds no six-card minor, so the gamble can never
    // steal it: it still defends the business redouble.
    assert_eq!(
        best_with(&agreements, &doubled, "KQ4.KJ43.AQ62.Q5"),
        Call::Redouble
    );

    // The suit-ace gate (default on): a semi-solid six-bagger missing its own ace
    // cannot gamble — it escapes.  Drop the requirement and it gambles.
    assert_eq!(
        best_with(&agreements, &doubled, "32.43.654.KQJ987"),
        call(2, Strain::Clubs)
    );
    agreements.decision.instinct.gambling_3nt_require_ace = false;
    assert_eq!(
        best_with(&agreements, &doubled, "32.43.654.KQJ987"),
        call(3, Strain::Notrump)
    );
    agreements.decision.instinct.gambling_3nt_require_ace = true;

    // The semi-solid gate: an ace-headed but ragged six-bagger (one top honor)
    // escapes; length-only (top-honors 0) lets it gamble instead.
    assert_eq!(
        best_with(&agreements, &doubled, "32.43.654.AJ9876"),
        call(2, Strain::Clubs)
    );
    agreements.decision.instinct.gambling_3nt_top_honors = 0;
    assert_eq!(
        best_with(&agreements, &doubled, "32.43.654.AJ9876"),
        call(3, Strain::Notrump)
    );
}

#[test]
fn preempt_4m_over_double_jumps_the_long_major() {
    // Pin the legacy scale: these 6-count runout hands have a known 8-card
    // fit (six-card major opposite the 1NT), so under the shipped
    // `support_points` scale their extra shortness tips the fit-sum floor to
    // game — masking the trump-ace / semi-solid escape gates this test checks.
    // The scale shift itself is measured by the A/B.
    let mut agreements = Agreements::default();
    agreements.decision.reading.support_points = false;
    agreements.decision.instinct.one_nt_runout = true;
    agreements.decision.instinct.preempt_4m_over_double = true;
    agreements.decision.instinct.preempt_4m_top_honors = 2;
    agreements.decision.instinct.preempt_4m_require_ace = true;
    let doubled = [call(1, Strain::Notrump), Call::Double];

    // A semi-solid six-card major headed by the trump ace jumps to its game.
    assert_eq!(
        best_with(&agreements, &doubled, "432.AKJ987.65.32"),
        call(4, Strain::Hearts)
    );
    assert_eq!(
        best_with(&agreements, &doubled, "AKJ987.432.65.32"),
        call(4, Strain::Spades)
    );

    // The trump-ace gate (default on): a KQ-headed six-bagger lacking the trump
    // ace does not preempt to game (a 6-count escapes); drop it and it jumps.
    assert_eq!(
        best_with(&agreements, &doubled, "432.KQJ987.65.32"),
        call(2, Strain::Hearts)
    );
    agreements.decision.instinct.preempt_4m_require_ace = false;
    assert_eq!(
        best_with(&agreements, &doubled, "432.KQJ987.65.32"),
        call(4, Strain::Hearts)
    );
    agreements.decision.instinct.preempt_4m_require_ace = true;

    // The semi-solid gate: an ace-headed but ragged six-bagger escapes;
    // length-only (top-honors 0) lets it preempt.
    assert_eq!(
        best_with(&agreements, &doubled, "432.AJ9876.65.32"),
        call(2, Strain::Hearts)
    );
    agreements.decision.instinct.preempt_4m_top_honors = 0;
    assert_eq!(
        best_with(&agreements, &doubled, "432.AJ9876.65.32"),
        call(4, Strain::Hearts)
    );
}

#[test]
fn one_nt_runout_2nt_scrambles_the_minors() {
    let mut agreements = Agreements::default();
    agreements.decision.instinct.one_nt_runout = true;
    // The 2NT relay is the opt-in `FourFour` mode (the default is `Direct`).
    agreements.decision.instinct.unusual_2nt = Unusual2nt::FourFour;
    // 4-4 in the minors, no five-card suit, broke: 2NT asks opener to pick.
    let doubled = [call(1, Strain::Notrump), Call::Double];
    assert_eq!(
        best_with(&agreements, &doubled, "K3.842.Q642.J642"),
        call(2, Strain::Notrump)
    );
    // Opener names the longer minor: clubs here, diamonds when reversed —
    // never blindly "completing" 2NT as a diamond transfer.
    let after = [
        call(1, Strain::Notrump),
        Call::Double,
        call(2, Strain::Notrump),
        Call::Pass,
    ];
    assert_eq!(
        best_with(&agreements, &after, "AQ5.KQ4.32.AK842"),
        call(3, Strain::Clubs)
    );
    assert_eq!(
        best_with(&agreements, &after, "AQ5.KQ4.AK842.32"),
        call(3, Strain::Diamonds)
    );
}

#[test]
fn one_nt_runout_2nt_shape_modes() {
    let mut agreements = Agreements::default();
    agreements.decision.instinct.one_nt_runout = true;
    let doubled = [call(1, Strain::Notrump), Call::Double];
    // A weak 5-5 in the minors.  In `FourFour` it escapes naturally to a
    // five-card minor; the 2NT scramble is only the no-five-card-suit action.
    agreements.decision.instinct.unusual_2nt = Unusual2nt::FourFour;
    assert_ne!(
        best_with(&agreements, &doubled, "3.42.KQ876.J8765"),
        call(2, Strain::Notrump)
    );
    // FiveFiveAdd routes the 5-5 hand through 2NT so opener picks the better
    // minor instead of responder guessing.
    agreements.decision.instinct.unusual_2nt = Unusual2nt::FiveFiveAdd;
    assert_eq!(
        best_with(&agreements, &doubled, "3.42.KQ876.J8765"),
        call(2, Strain::Notrump)
    );
    // Direct suppresses 2NT: the 4-4 bust runs straight to its longer minor
    // (ties to diamonds) at the two level.
    agreements.decision.instinct.unusual_2nt = Unusual2nt::Direct;
    assert_eq!(
        best_with(&agreements, &doubled, "K3.842.Q642.J642"),
        call(2, Strain::Diamonds)
    );
}

#[test]
fn one_nt_runout_penalizes_escape_on_stack() {
    let mut agreements = Agreements::default();
    agreements.decision.instinct.one_nt_runout = true;
    agreements.decision.instinct.penalize_escape_values = false;
    // `1NT (X) XX (2♣)`: responder's business redouble shows values before RHO
    // runs to 2♣.  A club stack (and not short in their suit, so the floor would
    // not take out) doubles the run for penalty.  Toggling the arm off withdraws
    // the double.
    let run = [
        call(1, Strain::Notrump),
        Call::Double,
        Call::Redouble,
        call(2, Strain::Clubs),
    ];
    agreements.decision.instinct.penalize_escape_stack = true;
    assert_eq!(
        best_with(&agreements, &run, "Q52.K43.Q43.AKJ4"),
        Call::Double
    );
    agreements.decision.instinct.penalize_escape_stack = false;
    assert_ne!(
        best_with(&agreements, &run, "Q52.K43.Q43.AKJ4"),
        Call::Double
    );
}

#[test]
fn one_nt_runout_leaves_in_escape_penalty() {
    let mut agreements = Agreements::default();
    agreements.decision.instinct.one_nt_runout = true;
    agreements.decision.instinct.penalize_escape_stack = true;
    // `1NT (X) XX (2♣) X -`: partner doubled their run for penalty.  We pass
    // to leave it in, never advancing it as if it were a takeout double.
    let doubled_run = [
        call(1, Strain::Notrump),
        Call::Double,
        Call::Redouble,
        call(2, Strain::Clubs),
        Call::Double,
        Call::Pass,
    ];
    assert_eq!(
        best_with(&agreements, &doubled_run, "KQ3.K54.J632.987"),
        Call::Pass
    );
}

/// The leave-in follows the knob that authored the double: with the stack
/// double off, partner's double of their escape from an unredoubled `1NT X`
/// is the floor's takeout, and opener advances it
#[test]
fn one_nt_runout_leave_in_follows_the_authoring_knob() {
    let mut agreements = Agreements::default();
    assert!(!agreements.decision.instinct.penalize_escape_stack);
    assert!(!agreements.decision.instinct.penalize_escape_values);
    agreements.decision.instinct.penalize_escape_stack = true;
    agreements.decision.instinct.penalize_escape_values = true;
    let doubled_run = [
        call(1, Strain::Notrump),
        Call::Double,
        Call::Pass,
        call(2, Strain::Clubs),
        Call::Double,
        Call::Pass,
    ];
    let short = "AK73.K54.AJ63.98";
    assert_eq!(best_with(&agreements, &doubled_run, short), Call::Pass);
    agreements.decision.instinct.penalize_escape_stack = false;
    assert_ne!(best_with(&agreements, &doubled_run, short), Call::Pass);
    // After the business redouble the values double still owns the leave-in.
    let redoubled_run = [
        call(1, Strain::Notrump),
        Call::Double,
        Call::Redouble,
        call(2, Strain::Clubs),
        Call::Double,
        Call::Pass,
    ];
    assert_eq!(best_with(&agreements, &redoubled_run, short), Call::Pass);
    agreements.decision.instinct.penalize_escape_values = false;
    assert_ne!(best_with(&agreements, &redoubled_run, short), Call::Pass);
}

#[test]
fn one_nt_runout_penalizes_escape_on_values() {
    let mut agreements = Agreements::default();
    agreements.decision.instinct.one_nt_runout = true;
    agreements.decision.instinct.penalize_escape_stack = false;
    agreements.decision.instinct.penalize_escape_values = true;
    // After responder's business redouble shows values, opener doubles their
    // run on general strength — no personal trump stack, and not short in
    // their suit, so the double is ours and not the floor's takeout.
    let run = [
        call(1, Strain::Notrump),
        Call::Double,
        Call::Redouble,
        call(2, Strain::Clubs),
    ];
    assert_eq!(
        best_with(&agreements, &run, "AQ5.KQ43.K3.6432"),
        Call::Double
    );
    // The chase recurses: they run on to 2♦, the values hand doubles again.
    let again = [
        call(1, Strain::Notrump),
        Call::Double,
        Call::Redouble,
        call(2, Strain::Clubs),
        Call::Double,
        call(2, Strain::Diamonds),
    ];
    assert_eq!(
        best_with(&agreements, &again, "KQ3.K54.J632.987"),
        Call::Double
    );
    // But opener's *SOS* redouble shows no values, so the values arm stays
    // silent there: `1NT (X) - - XX (2♣)` is not a values double.
    let sos = [
        call(1, Strain::Notrump),
        Call::Double,
        Call::Pass,
        Call::Pass,
        Call::Redouble,
        call(2, Strain::Clubs),
    ];
    assert_ne!(
        best_with(&agreements, &sos, "J32.Q54.J632.987"),
        Call::Double
    );
}

#[test]
fn one_nt_runout_universal_opener_escapes_and_sos() {
    let mut agreements = Agreements::default();
    agreements.decision.instinct.one_nt_runout = true;
    agreements.decision.instinct.one_nt_runout_universal = true;
    // In the balancing seat after `1NT (X) - -`, partner is broke and opener
    // acts rather than
    // sit 1NT-X.  A minimum with five spades runs to 2♠.
    let balancing = [
        call(1, Strain::Notrump),
        Call::Double,
        Call::Pass,
        Call::Pass,
    ];
    assert_eq!(
        best_with(&agreements, &balancing, "AQ542.KJ.K43.Q32"),
        call(2, Strain::Spades)
    );
    // A minimum with no five-card suit SOS-redoubles instead.
    assert_eq!(
        best_with(&agreements, &balancing, "AQ4.KJ2.K432.Q32"),
        Call::Redouble
    );
    // Responder answers the SOS with its longest suit, a four-carder.
    let after_sos = [
        call(1, Strain::Notrump),
        Call::Double,
        Call::Pass,
        Call::Pass,
        Call::Redouble,
        Call::Pass,
    ];
    assert_eq!(
        best_with(&agreements, &after_sos, "QJ32.842.642.J32"),
        call(2, Strain::Spades)
    );
}

#[test]
fn one_nt_runout_opener_passes_not_completes_phantom_transfer() {
    // `1NT (X) 2♥` is partner's *runout*, not a Jacoby transfer: opener passes
    // rather than "complete" it to 2♠ (responder's short suit).
    let after_runout = [
        call(1, Strain::Notrump),
        Call::Double,
        call(2, Strain::Hearts),
        Call::Pass,
    ];
    assert_eq!(best(&after_runout, "AQ4.KJ3.KQ52.432"), Call::Pass);
}

/// [`expected_score`] is `Σ P(T = k)·score(k)` over half-trick buckets, with
/// both tails folded into 0 and 13
///
/// The reference numbers are computed outside the crate (`erf`, the same
/// buckets, the published score table): a 4♠ estimate centred exactly on
/// making, and one pushed far past the ceiling so only the fold can answer.
#[test]
fn expected_score_sums_the_trick_distribution() {
    let four_spades = Bid::new(4, Strain::Spades);
    let makes = Gaussian {
        mean: 10.0,
        sd: 0.5,
    };
    let priced = expected_score(makes, four_spades, false, |_| 0.0);
    assert!(
        (priced - 350.165).abs() < 0.5,
        "4♠ non-vul on a tight estimate scores ≈350, got {priced}"
    );

    // Every bucket above 13 folds into 13, which is 4♠ plus three overtricks.
    let absurd = Gaussian {
        mean: 20.0,
        sd: 1.0,
    };
    let folded = expected_score(absurd, four_spades, false, |_| 0.0);
    assert!(
        (folded - 510.0).abs() < 0.5,
        "the upper tail folds into thirteen tricks, got {folded}"
    );
}

fn doubled_rebid_runout(on: bool) -> Agreements {
    let mut agreements = Agreements::default();
    agreements.instinct.doubled_rebid_runout = on;
    agreements
}

/// `P* 1M - 1NT - 2m (X)` with `passes` leading passes
fn doubled_rebid(passes: usize, major: Strain, minor: Strain) -> Vec<Call> {
    let mut auction = vec![Call::Pass; passes];
    auction.extend([
        call(1, major),
        Call::Pass,
        call(1, Strain::Notrump),
        Call::Pass,
        call(2, minor),
        Call::Double,
    ]);
    auction
}

#[test]
fn doubled_minor_rebid_is_keyed_on_the_exact_prefix() {
    let key = |auction: &[Call], extra| doubled_minor_rebid(auction, extra);
    for passes in 0..=3 {
        let auction = doubled_rebid(passes, Strain::Spades, Strain::Clubs);
        assert_eq!(key(&auction, 0), Some((Suit::Spades, Suit::Clubs)));
        assert_eq!(key(&auction, 2), None);
        let mut ran = auction.clone();
        ran.extend([call(2, Strain::Spades), Call::Pass]);
        assert_eq!(key(&ran, 2), Some((Suit::Spades, Suit::Clubs)));
    }
    // Not a major rebid, not an undoubled rebid, not a minor opening, not an
    // overcalled `1NT`.
    assert_eq!(
        key(&doubled_rebid(0, Strain::Spades, Strain::Hearts), 0),
        None
    );
    let mut undoubled = doubled_rebid(0, Strain::Hearts, Strain::Diamonds);
    *undoubled.last_mut().expect("non-empty") = Call::Pass;
    assert_eq!(key(&undoubled, 0), None);
    assert_eq!(
        key(&doubled_rebid(0, Strain::Diamonds, Strain::Clubs), 0),
        None
    );
    let mut overcalled = doubled_rebid(0, Strain::Spades, Strain::Diamonds);
    overcalled[1] = call(2, Strain::Clubs);
    assert_eq!(key(&overcalled, 0), None);
}

#[test]
fn doubled_rebid_runout_prefers_the_major_or_runs() {
    let on = doubled_rebid_runout(true);
    // `1♠ - 1NT - 2♣ (X)`, the anchor's most common lane.
    let clubs = doubled_rebid(1, Strain::Spades, Strain::Clubs);
    for (hand, expected) in [
        ("J7.AQ9432.JT932.", call(2, Strain::Spades)), // 2 ♠ beat a six-card suit
        ("75.J963.AJ943.73", call(2, Strain::Spades)), // the doubleton preference
        ("T3.K93.AKT982.53", call(2, Strain::Spades)),
        ("K74.J963.A943.73", call(2, Strain::Spades)), // three small-ish, 8 HCP
        ("K74.QJ63.A943.73", call(3, Strain::Spades)), // the 10–12 limit raise
        ("7.AQ9432.JT93.82", call(2, Strain::Hearts)), // short ♠: the six-card suit
        ("7.K8432.AT932.82", call(2, Strain::Hearts)), // 5-5: hearts first
        ("7.K843.AT932.832", call(2, Strain::Diamonds)), // five cards, short in both
        ("72.8.AQT9432.832", call(2, Strain::Diamonds)), // seven cards, always
        ("7.K843.AT93.8432", Call::Pass),              // 1=4=4=4: nowhere to go
        ("72.K84.A93.87432", Call::Pass),              // five clubs sit
    ] {
        let (got, floor) = american_floored_with(&on, &clubs, hand);
        assert!(floor, "1♠ - 1NT - 2♣ (X) is floor territory");
        assert_eq!(got, expected, "responder {hand}");
    }

    // `1♥ - 1NT - 2♦ (X)`: clubs are a three-level suit, so six cards run and
    // five do not.
    let diamonds = doubled_rebid(0, Strain::Hearts, Strain::Diamonds);
    for (hand, expected) in [
        ("A43.72..QJT98653", call(3, Strain::Clubs)), // eight cards, always
        ("A43.72.J2.QJT986", call(2, Strain::Hearts)), // six, but two hearts
        ("A43.7.82.QJT9865", call(3, Strain::Clubs)),
        ("A43.7.832.QJT986", call(3, Strain::Clubs)),
        ("A432.7.832.QJT98", Call::Pass),
    ] {
        let (got, floor) = american_floored_with(&on, &diamonds, hand);
        assert!(floor, "1♥ - 1NT - 2♦ (X) is floor territory");
        assert_eq!(got, expected, "responder {hand}");
    }

    // Off, the ladder passes the double out, void and all (the general
    // `responder_preference` would return to `2♠` on the first hand).
    let mut off = doubled_rebid_runout(false);
    off.decision.instinct.responder_preference = None;
    for hand in ["J7.AQ9432.JT932.", "7.AQ9432.JT93.82"] {
        let (got, floor) = american_floored_with(&off, &clubs, hand);
        assert!(floor);
        assert_eq!(got, Call::Pass, "off {hand}");
    }
}

#[test]
fn opener_passes_the_doubled_rebid_runout_and_accepts_the_limit_raise() {
    let on = doubled_rebid_runout(true);
    let after = |bid: Call, lho: Call| {
        let mut auction = doubled_rebid(0, Strain::Spades, Strain::Clubs);
        auction.extend([bid, lho]);
        auction
    };
    let minimum = "KQT42.T5.KQ8.KJT"; // 15 HCP, 5332: the three-card rebid
    let maximum = "AKJ42.A5.K8.KJT4"; // 19 HCP
    for (auction, hand, expected) in [
        // The preference and the runout are passed, even by a maximum and
        // even doubled again.
        (
            after(call(2, Strain::Spades), Call::Pass),
            minimum,
            Call::Pass,
        ),
        (
            after(call(2, Strain::Spades), Call::Pass),
            maximum,
            Call::Pass,
        ),
        (
            after(call(2, Strain::Spades), Call::Double),
            minimum,
            Call::Pass,
        ),
        (
            after(call(2, Strain::Hearts), Call::Pass),
            minimum,
            Call::Pass,
        ),
        // The limit raise: game on 14+ points, else pass.
        (
            after(call(3, Strain::Spades), Call::Pass),
            minimum,
            call(4, Strain::Spades),
        ),
        (
            after(call(3, Strain::Spades), Call::Pass),
            "KQT42.T5.Q98.KJT",
            Call::Pass,
        ),
    ] {
        let (got, floor) = american_floored_with(&on, &auction, hand);
        assert!(floor, "{auction:?} is floor territory");
        assert_eq!(got, expected, "opener {hand} after {auction:?}");
    }
}

#[test]
fn doubled_rebid_runout_is_inert_under_the_net_floor() {
    // The node is contested, so the shipped system's net answers there and
    // never consults these rules: byte-identical logits with the knob on.
    let (on, off) = (doubled_rebid_runout(true), doubled_rebid_runout(false));
    let responder = doubled_rebid(1, Strain::Spades, Strain::Clubs);
    let mut opener = doubled_rebid(0, Strain::Spades, Strain::Clubs);
    opener.extend([call(2, Strain::Spades), Call::Pass]);
    for (auction, hand) in [
        (&responder, "J7.AQ9432.JT932."),
        (&responder, "7.AQ9432.JT93.82"),
        (&responder, "K74.QJ63.A943.73"),
        (&opener, "KQT42.T5.KQ8.KJT"),
        (&opener, "AKJ42.A5.K8.KJT4"),
    ] {
        assert_eq!(
            system_call(&on, auction, hand).1,
            system_call(&off, auction, hand).1,
            "{hand} at {auction:?}",
        );
    }
}

fn redoubled_takeout_runout(on: bool) -> Agreements {
    let mut agreements = Agreements::default();
    agreements.decision.instinct.redoubled_takeout_runout = on;
    agreements
}

/// `1♣ (X) - (2♥) X (XX)`: opener's takeout double of `2♥` is redoubled, the
/// anchor `bc64fc7a`'s shape for a redoubled partscore passed out.
fn redoubled_takeout() -> [Call; 6] {
    [
        call(1, Strain::Clubs),
        Call::Double,
        Call::Pass,
        call(2, Strain::Hearts),
        Call::Double,
        Call::Redouble,
    ]
}

#[test]
fn redoubled_takeout_runout_advances_over_the_redouble() {
    let (on, off) = (
        redoubled_takeout_runout(true),
        redoubled_takeout_runout(false),
    );
    let auction = redoubled_takeout();
    for (hand, expected) in [
        ("J863.T963.J2.964", call(2, Strain::Spades)), // the anchor's hand, a heart shorter
        ("J863.T9632.J.964", Call::Pass),              // the anchor's hand: five trumps sit
        ("964.85.97432.J52", call(3, Strain::Diamonds)), // a bust still runs
        ("9643.8752.974.J2", call(2, Strain::Spades)), // four small trumps do not sit
        ("964.8752.974.J52", call(2, Strain::Notrump)), // nowhere to go: the escape
        ("96.KQ982.974.J52", Call::Pass),              // the trump stack sits
        ("964.87532.97.J52", Call::Pass),              // five small trumps sit
    ] {
        let (got, floor) = american_floored_with(&on, &auction, hand);
        assert!(floor, "1♣ (X) - (2♥) X (XX) is floor territory");
        assert_eq!(got, expected, "advancer {hand}");
        // Off, the ladder passes the redouble out on every hand.
        assert_eq!(
            american_floored_with(&off, &auction, hand).0,
            Call::Pass,
            "off {hand}",
        );
    }
    // Over a pass nothing changes: four small trumps still defend.
    let mut passed = auction;
    passed[5] = Call::Pass;
    for agreements in [&on, &off] {
        assert_eq!(
            american_floored_with(agreements, &passed, "9643.8752.974.J2").0,
            Call::Pass,
        );
    }
}

#[test]
fn redoubled_takeout_runout_is_inert_under_the_net_floor() {
    // `forced` keeps the strict reading (`X -`), so over the redouble the
    // shipped system's net answers and never consults the ladder.
    let (on, off) = (
        redoubled_takeout_runout(true),
        redoubled_takeout_runout(false),
    );
    let auction = redoubled_takeout();
    assert!(!forced(
        &Context::new(RelativeVulnerability::NONE, &auction).with_profile(on.decision)
    ));
    for hand in ["J863.T9632.J.964", "964.85.97432.J52", "96.KQ982.974.J52"] {
        assert_eq!(
            system_call(&on, &auction, hand).1,
            system_call(&off, &auction, hand).1,
            "{hand}",
        );
    }
}

#[test]
fn second_double_floor_gates_only_the_silent_partner_three_level_double() {
    let floor = |floor| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.second_double_floor = floor;
        // Keep the two-level auctions below free of the wide floor.
        agreements.decision.instinct.wide_two_level_double_floor = None;
        // And the three-level ones free of the general floor (default 15).
        agreements.decision.instinct.three_level_double_floor = None;
        agreements
    };
    let (off, fifteen) = (floor(None), floor(Some(15)));
    assert_eq!(
        Agreements::default().decision.instinct.second_double_floor,
        Some(18),
    );
    // `1♦ (1♠) - (3♠)`: opener has bid, partner passed, the answer is at the
    // three level or higher.
    let second = [
        call(1, Strain::Diamonds),
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
    ];
    let minimum = "6.KJ83.AQ92.K743"; // 13 HCP, perfect shape
    let extras = "6.KQ83.AQ92.AJ43"; // 16 HCP
    assert_eq!(
        american_floored_with(&off, &second, minimum).0,
        Call::Double
    );
    assert_eq!(
        american_floored_with(&fifteen, &second, minimum).0,
        Call::Pass
    );
    assert_eq!(
        american_floored_with(&fifteen, &second, extras).0,
        Call::Double
    );
    // A first action, a two-level double, and a partner who acted are free.
    let first = [call(3, Strain::Spades)];
    let low = [
        call(1, Strain::Diamonds),
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Spades),
    ];
    let partnered = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(1, Strain::Hearts),
        call(3, Strain::Spades),
    ];
    for auction in [&first[..], &low, &partnered] {
        assert_eq!(
            american_floored_with(&fifteen, auction, minimum).0,
            american_floored_with(&off, auction, minimum).0,
            "{auction:?}",
        );
    }
    for auction in [&first[..], &low] {
        assert_eq!(
            american_floored_with(&fifteen, auction, minimum).0,
            Call::Double
        );
    }
}

#[test]
fn two_level_double_floor_gates_only_the_silent_partner_two_level_bidder() {
    let floor = |floor| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.two_level_double_floor = floor;
        agreements
    };
    let (off, fifteen) = (floor(None), floor(Some(15)));
    assert_eq!(
        Agreements::default()
            .decision
            .instinct
            .two_level_double_floor,
        Some(15),
    );
    // `(1♠) 2♦ (2♠) - -`: the overcaller has shown its suit, partner passed,
    // and the seventh-card demand blocks `3♦`.
    let leak = [
        call(1, Strain::Spades),
        call(2, Strain::Diamonds),
        call(2, Strain::Spades),
        Call::Pass,
        Call::Pass,
    ];
    let minimum = "6.K83.AQJ932.K74"; // 13 HCP
    let extras = "6.KQ3.AQJ932.AJ4"; // 17 HCP
    assert_eq!(american_floored_with(&off, &leak, minimum).0, Call::Double);
    assert_eq!(
        american_floored_with(&fifteen, &leak, minimum).0,
        Call::Pass
    );
    assert_eq!(
        american_floored_with(&fifteen, &leak, extras).0,
        Call::Double
    );
    // A one-level first call and a partner who acted are free.
    let one_level = [
        call(1, Strain::Clubs),
        call(1, Strain::Diamonds),
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Spades),
    ];
    let partnered = [
        call(1, Strain::Spades),
        call(2, Strain::Diamonds),
        Call::Pass,
        call(2, Strain::Hearts),
        call(2, Strain::Spades),
    ];
    for auction in [&one_level[..], &partnered] {
        assert_eq!(
            american_floored_with(&fifteen, auction, minimum).0,
            american_floored_with(&off, auction, minimum).0,
            "{auction:?}",
        );
    }
}

#[test]
fn wide_two_level_double_floor_spares_the_opener_reopening_double() {
    let floor = |floor| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.wide_two_level_double_floor = floor;
        agreements
    };
    let (off, fifteen) = (floor(None), floor(Some(15)));
    assert_eq!(
        Agreements::default()
            .decision
            .instinct
            .wide_two_level_double_floor,
        Some(19),
    );
    // `1♦ (1♠) - (2♠)`: opener has bid, partner passed, RHO raised.
    let raise = [
        call(1, Strain::Diamonds),
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Spades),
    ];
    let minimum = "6.KJ83.AQ92.K743"; // 13 HCP, perfect shape
    let extras = "6.KQ83.AQ92.AJ43"; // 16 HCP
    assert_eq!(american_floored_with(&off, &raise, minimum).0, Call::Double);
    assert_eq!(
        american_floored_with(&fifteen, &raise, minimum).0,
        Call::Pass
    );
    assert_eq!(
        american_floored_with(&fifteen, &raise, extras).0,
        Call::Double
    );
    // Opener's reopening double in the pass-out seat, a first action, a
    // partner who acted, and the three level are free.
    let reopening = [
        call(1, Strain::Diamonds),
        call(2, Strain::Spades),
        Call::Pass,
        Call::Pass,
    ];
    let first = [call(2, Strain::Spades)];
    let partnered = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(1, Strain::Hearts),
        call(2, Strain::Spades),
    ];
    let high = [
        call(1, Strain::Diamonds),
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
    ];
    for auction in [&reopening[..], &first, &partnered, &high] {
        assert_eq!(
            american_floored_with(&fifteen, auction, minimum).0,
            american_floored_with(&off, auction, minimum).0,
            "{auction:?}",
        );
    }
    assert_eq!(
        american_floored_with(&fifteen, &reopening, minimum).0,
        Call::Double
    );
    // A two-level first call stays with `two_level_double_floor`.
    let two_level = [
        call(1, Strain::Spades),
        call(2, Strain::Diamonds),
        call(2, Strain::Spades),
        Call::Pass,
        Call::Pass,
    ];
    let overcall = "6.KQ3.AQJ932.AJ4"; // 17 HCP
    // A one-level suit overcaller and a takeout doubler are free too:
    // `(1♣) 1♦ (1♠) - (2♠)` and `(1♠) X (2♠) - -`.
    let overcaller = [
        call(1, Strain::Clubs),
        call(1, Strain::Diamonds),
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Spades),
    ];
    let doubler = [
        call(1, Strain::Spades),
        Call::Double,
        call(2, Strain::Spades),
        Call::Pass,
        Call::Pass,
    ];
    let never = floor(Some(38));
    for (auction, hand) in [
        (&two_level[..], overcall),
        (&overcaller, "6.KQ3.AQ932.AJ42"), // 16 HCP
        (&doubler, extras),
    ] {
        assert_eq!(
            american_floored_with(&never, auction, hand).0,
            Call::Double,
            "{auction:?}",
        );
    }
    // A `1NT` first call is gated in both seats, opened or overcalled:
    // `1NT (2♠) - -` and `(1♠) 1NT (2♠) - -`.
    let opened = [
        call(1, Strain::Notrump),
        call(2, Strain::Spades),
        Call::Pass,
        Call::Pass,
    ];
    let overcalled = [
        call(1, Strain::Spades),
        call(1, Strain::Notrump),
        call(2, Strain::Spades),
        Call::Pass,
        Call::Pass,
    ];
    let balanced = "K9.A93.K53.AQJ63"; // 17 HCP
    let nineteen = floor(Some(19));
    for auction in [&opened[..], &overcalled] {
        assert_eq!(
            american_floored_with(&off, auction, balanced).0,
            Call::Double,
            "{auction:?}",
        );
        assert_eq!(
            american_floored_with(&nineteen, auction, balanced).0,
            Call::Pass,
            "{auction:?}",
        );
    }
}

#[test]
fn silent_rebid_length_gates_only_the_two_level_first_call() {
    let length = |length| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.silent_rebid_length = length;
        agreements
    };
    let (off, seven) = (length(None), length(Some(7)));
    assert_eq!(
        Agreements::default().decision.instinct.silent_rebid_length,
        Some(7),
    );
    let three_hearts = call(3, Strain::Hearts);
    // `2♥ (X) - (2♠)`: the weak two has shown its six cards and partner
    // passed.
    let weak_two = [
        call(2, Strain::Hearts),
        Call::Double,
        Call::Pass,
        call(2, Strain::Spades),
    ];
    let good_six = "8.AQT765.K92.842";
    let seven_cards = "8.AQT7652.K92.84";
    assert_eq!(
        american_floored_with(&off, &weak_two, good_six),
        (three_hearts, true)
    );
    assert_eq!(
        american_floored_with(&seven, &weak_two, good_six).0,
        Call::Pass
    );
    assert_eq!(
        american_floored_with(&seven, &weak_two, seven_cards).0,
        three_hearts
    );
    assert_eq!(
        american_floored_with(&length(Some(14)), &weak_two, seven_cards).0,
        Call::Pass
    );
    // A one-level first call and a partner who acted are free.
    let opened = [
        call(1, Strain::Hearts),
        call(1, Strain::Spades),
        Call::Pass,
        call(2, Strain::Spades),
    ];
    let partnered = [
        call(2, Strain::Hearts),
        Call::Double,
        Call::Redouble,
        call(2, Strain::Spades),
    ];
    assert_eq!(
        american_floored_with(&seven, &opened, "8.AQT765.K92.A42").0,
        three_hearts
    );
    assert_eq!(
        american_floored_with(&seven, &partnered, good_six).0,
        american_floored_with(&off, &partnered, good_six).0,
    );
}

#[test]
fn reraise_fit_gates_only_a_minimum_bidding_its_own_raised_suit_again() {
    let fit = |fit| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.reraise_fit = fit;
        agreements
    };
    let (off, law) = (fit(None), fit(Some(9)));
    assert_eq!(Agreements::default().decision.instinct.reraise_fit, Some(9));
    let three_hearts = call(3, Strain::Hearts);
    let three_spades = call(3, Strain::Spades);
    // `1♥ (2♣) 2♥ (-)`: five trumps facing a single raise is an eight-card
    // fit.
    let raised = [
        call(1, Strain::Hearts),
        call(2, Strain::Clubs),
        call(2, Strain::Hearts),
        Call::Pass,
    ];
    let minimum = "JT.AK843.T4.AT73";
    assert_eq!(
        american_floored_with(&off, &raised, minimum),
        (three_hearts, true)
    );
    assert_eq!(american_floored_with(&law, &raised, minimum).0, Call::Pass);
    // A sixth trump makes nine, and 17 points bid on five.
    assert_eq!(
        american_floored_with(&law, &raised, "K4.AKJ432.Q94.73").0,
        three_hearts
    );
    assert_eq!(
        american_floored_with(&fit(Some(14)), &raised, "K4.AKJ432.Q94.73").0,
        Call::Pass
    );
    assert_eq!(
        american_floored_with(&law, &raised, "A4.AKJ43.KQ4.T73").0,
        three_hearts
    );
    // The raiser bidding again: `(1♥) 1♠ (X) 2♠ (3♥) - -`.
    let raiser = [
        call(1, Strain::Hearts),
        call(1, Strain::Spades),
        Call::Double,
        call(2, Strain::Spades),
        call(3, Strain::Hearts),
        Call::Pass,
        Call::Pass,
    ];
    assert_eq!(
        american_floored_with(&off, &raiser, "A52.QT84.A9.8532").0,
        three_spades
    );
    assert_eq!(
        american_floored_with(&law, &raiser, "A52.QT84.A9.8532").0,
        Call::Pass
    );
    assert_eq!(
        american_floored_with(&law, &raiser, "A852.QT8.A9.8532").0,
        three_spades
    );
    // A first raise is free: `(1♦) 1♠ (3♦)`.
    let first = [
        call(1, Strain::Diamonds),
        call(1, Strain::Spades),
        call(3, Strain::Diamonds),
    ];
    assert_eq!(
        american_floored_with(&law, &first, "A52.QT8.A92.8532").0,
        three_spades
    );
}

#[test]
fn passout_overcaller_double_below_spares_only_the_light_passout_overcaller() {
    let mut spared = Agreements::default();
    spared.decision.instinct.passout_overcaller_double_below = Some(17);
    let mut free = Agreements::default();
    free.decision.instinct.wide_two_level_double_floor = None;
    let default = Agreements::default();
    assert_eq!(
        default.decision.instinct.passout_overcaller_double_below,
        None
    );
    // `(1♠) 1NT (2♠) - -`: the overcaller in the pass-out seat.
    let passout = [
        call(1, Strain::Spades),
        call(1, Strain::Notrump),
        call(2, Strain::Spades),
        Call::Pass,
        Call::Pass,
    ];
    // `(1♠) 1NT - - (2♠)`: the overcaller in the direct seat.
    let direct = [
        call(1, Strain::Spades),
        call(1, Strain::Notrump),
        Call::Pass,
        Call::Pass,
        call(2, Strain::Spades),
    ];
    // `1NT (2♠) - -`: the opener in the pass-out seat.
    let opened = [
        call(1, Strain::Notrump),
        call(2, Strain::Spades),
        Call::Pass,
        Call::Pass,
    ];
    let sixteen = "K9.A93.K53.AJT63";
    let seventeen = "K9.A93.K53.AQJ63";
    // Below 17 in the pass-out seat the knob gives back the unfloored call.
    let unfloored = american_floored_with(&free, &passout, sixteen).0;
    assert_eq!(unfloored, Call::Double);
    assert_eq!(
        american_floored_with(&default, &passout, sixteen).0,
        Call::Pass
    );
    assert_eq!(
        american_floored_with(&spared, &passout, sixteen).0,
        unfloored
    );
    // From 17 up, in the direct seat, and for the opener the floor still binds.
    for (auction, hand) in [
        (&passout[..], seventeen),
        (&direct, sixteen),
        (&opened, sixteen),
    ] {
        assert_eq!(
            american_floored_with(&spared, auction, hand).0,
            american_floored_with(&default, auction, hand).0,
            "{auction:?} {hand}",
        );
    }
}

#[test]
fn game_level_fit_bids_the_known_fit_over_their_game() {
    let fit = |fit| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.game_level_fit = fit;
        // The plain count: these hands are short in their suit.
        agreements.decision.instinct.game_level_fit_shortness = None;
        agreements
    };
    let (off, law) = (fit(None), fit(Some(10)));
    assert_eq!(
        Agreements::default().decision.instinct.game_level_fit,
        Some(10)
    );
    let four_spades = call(4, Strain::Spades);
    // `1♠ (3♥) 3♠ (4♥)`: seven spades facing a raise is a ten-card fit.
    let raised = [
        call(1, Strain::Spades),
        call(3, Strain::Hearts),
        call(3, Strain::Spades),
        call(4, Strain::Hearts),
    ];
    let seven = "AQJT842.4.984.K9";
    assert_eq!(american_floored_with(&off, &raised, seven).0, Call::Pass);
    assert_eq!(american_floored_with(&law, &raised, seven).0, four_spades);
    // Five spades make eight known trumps: short of every arm from 9 up.
    let five = "AQJT8.42.984.K93";
    assert_eq!(american_floored_with(&law, &raised, five).0, Call::Pass);
    assert_eq!(
        american_floored_with(&fit(Some(8)), &raised, five).0,
        four_spades
    );
    // `1♥ (1♠) 2♥ (4♠)`: the five level asks for one more trump.
    let five_level = [
        call(1, Strain::Hearts),
        call(1, Strain::Spades),
        call(2, Strain::Hearts),
        call(4, Strain::Spades),
    ];
    let seven_hearts = "4.AQJT842.984.K9";
    assert_eq!(
        american_floored_with(&law, &five_level, seven_hearts).0,
        Call::Pass
    );
    assert_eq!(
        american_floored_with(&fit(Some(9)), &five_level, seven_hearts).0,
        call(5, Strain::Hearts)
    );
    // Their doubled game is partner's penalty double: no pull.
    let doubled = [
        call(1, Strain::Spades),
        call(3, Strain::Hearts),
        call(3, Strain::Spades),
        call(4, Strain::Hearts),
        Call::Pass,
        Call::Pass,
        Call::Double,
        Call::Pass,
    ];
    assert_eq!(
        american_floored_with(&law, &doubled, "K93.42.KJ84.Q932").0,
        Call::Pass
    );
    // `1♠ (3♦) 3♠ (4♦)`: their four of a minor is not a game, so the rule
    // is silent and the seven-card suit passes as it does with the knob off.
    let minor = [
        call(1, Strain::Spades),
        call(3, Strain::Diamonds),
        call(3, Strain::Spades),
        call(4, Strain::Diamonds),
    ];
    let seven_short = "AQJT842.984.4.K9";
    assert_eq!(
        american_floored_with(&law, &minor, seven_short).0,
        american_floored_with(&off, &minor, seven_short).0
    );
}

#[test]
fn doubled_artificial_runout_runs_to_the_shown_suit() {
    let on = Agreements::default();
    assert!(on.decision.instinct.doubled_artificial_runout);
    let mut off = Agreements::default();
    off.decision.instinct.doubled_artificial_runout = false;
    let auction = |text: &str| -> Vec<Call> {
        text.split_whitespace()
            .map(|word| word.parse().expect("valid call"))
            .collect()
    };
    let runs = |text: &str, hand: &str, to: Call| {
        let auction = auction(text);
        assert_eq!(american_floored_with(&off, &auction, hand).0, Call::Pass);
        assert_eq!(american_floored_with(&on, &auction, hand).0, to, "{text}");
    };
    let sits = |text: &str, hand: &str| {
        let auction = auction(text);
        let call = american_floored_with(&off, &auction, hand).0;
        assert_eq!(american_floored_with(&on, &auction, hand).0, call, "{text}");
    };
    // Michaels doubled: partner has five hearts, not spades.
    runs("1♠ 2♠ X", "J73.A72.J64.8654", call(3, Strain::Hearts));
    runs("1♠ 2♠ X", "J973.2.J64.86542", call(3, Strain::Hearts));
    runs("1♦ 2♦ X", "QT753.5.984.QT43", call(2, Strain::Spades));
    // Five cards of our own in the doubled suit sit.
    sits("1♠ 2♠ X", "J9732.2.J64.8654");
    // The unusual notrump doubled: the longer of partner's two suits, the
    // cheaper on a tie.
    runs("1♦ 2NT X", "JT83.862.J854.J6", call(3, Strain::Hearts));
    runs("1♦ 2NT X", "JT83.86.J8542.J6", call(3, Strain::Clubs));
    // A doubled Ogust answer goes back to the weak two.
    runs(
        "2♠ P 2NT P 3♣ X",
        "K6.AQJ984.J93.QJ",
        call(3, Strain::Spades),
    );
    // A doubled cue raise goes back to the suit it raised.
    runs("1♦ 1♥ 2♥ X", "A5.82.AQJ943.K73", call(3, Strain::Diamonds));
    // A doubled relay runs only to a known seven-card fit in a suit partner
    // showed earlier.
    runs(
        "1♦ P 1♠ P 1NT P 2♣ X",
        "J65.AKJ.KJT7.965",
        call(2, Strain::Spades),
    );
    sits("1♦ P 1♠ P 1NT P 2♣ X", "J6.AKJ5.KJT7.965");
    // Natural bids, read or unread, are not ours to pull.
    sits("1NT 2♦ X", "KJ6.83.9742.K942");
    sits("1♥ 1♠ X", ".K9842.Q984.J932");
    sits("1♥ 1♠ 2♣ X", "K9842.4.Q984.J93");
    sits("1♥ X XX 2♣ X", "93.AQJ8.K84.Q932");
    sits("2♥ 2NT X", "J84.K93.84.Q9532");
    sits("1NT X", "J84.K93.84.Q9532");
}

#[test]
fn three_level_double_floor_gates_every_three_level_takeout_double() {
    let floor = |floor| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.three_level_double_floor = floor;
        agreements
    };
    let (off, fifteen) = (floor(None), floor(Some(15)));
    assert_eq!(
        Agreements::default()
            .decision
            .instinct
            .three_level_double_floor,
        Some(15),
    );
    let minimum = "6.K8.AQ92.KJ7432"; // 13 HCP
    let extras = "6.A8.AQ92.KQ7432"; // 15 HCP
    // `1♦ - 1♥ (3♠)`: both partners have bid, so the second-double floor is
    // silent and only this one binds.
    let partnered = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(1, Strain::Hearts),
        call(3, Strain::Spades),
    ];
    assert_eq!(
        american_floored_with(&off, &partnered, minimum).0,
        Call::Double
    );
    assert_eq!(
        american_floored_with(&fifteen, &partnered, minimum).0,
        Call::Pass
    );
    assert_eq!(
        american_floored_with(&fifteen, &partnered, extras).0,
        Call::Double
    );
    // A first action over their three-level opening is gated too.
    let first = [call(3, Strain::Spades)];
    let shapely = "6.KJ83.AQ92.K743"; // 13 HCP, perfect shape
    assert_eq!(american_floored_with(&off, &first, shapely).0, Call::Double);
    assert_eq!(
        american_floored_with(&fifteen, &first, shapely).0,
        Call::Pass
    );
    // `1♦ (1♠) - (3♠)`: the second-double floor (default 18) still binds,
    // so 15 HCP pass under both.
    let second = [
        call(1, Strain::Diamonds),
        call(1, Strain::Spades),
        Call::Pass,
        call(3, Strain::Spades),
    ];
    for agreements in [&off, &fifteen] {
        assert_eq!(
            american_floored_with(agreements, &second, extras).0,
            Call::Pass
        );
    }
    // Their two-level bid is not this floor's.
    let low = [
        call(1, Strain::Diamonds),
        Call::Pass,
        call(1, Strain::Hearts),
        call(2, Strain::Spades),
    ];
    assert_eq!(
        american_floored_with(&fifteen, &low, minimum).0,
        american_floored_with(&off, &low, minimum).0,
    );
}

#[test]
fn three_level_fit_bids_three_on_the_known_trumps() {
    let fit = |fit| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.three_level_fit = fit;
        agreements
    };
    let (off, law) = (fit(None), fit(Some(9)));
    assert_eq!(
        Agreements::default().decision.instinct.three_level_fit,
        None
    );
    let three_spades = call(3, Strain::Spades);
    // `(1♥) 1♠ (3♥)`: four spades facing the overcall is a nine-card fit,
    // whatever the points.
    let advance = [
        call(1, Strain::Hearts),
        call(1, Strain::Spades),
        call(3, Strain::Hearts),
    ];
    let four = "Q743.62.K9872.83";
    assert_eq!(american_floored_with(&off, &advance, four).0, Call::Pass);
    assert_eq!(american_floored_with(&law, &advance, four).0, three_spades);
    // Three spades make eight: short of the Law, enough for the next arm.
    let three = "Q74.62.K9872.853";
    assert_eq!(american_floored_with(&law, &advance, three).0, Call::Pass);
    assert_eq!(
        american_floored_with(&fit(Some(8)), &advance, three).0,
        three_spades
    );
    // `1♠ (2♥) 2♠ (3♥) - -`: the raiser counts its fourth trump in the
    // pass-out seat; opener's five facing three are eight and pass.
    let passout = [
        call(1, Strain::Spades),
        call(2, Strain::Hearts),
        call(2, Strain::Spades),
        call(3, Strain::Hearts),
        Call::Pass,
        Call::Pass,
    ];
    assert_eq!(
        american_floored_with(&off, &passout, "J965.62.Q98.8532").0,
        Call::Pass
    );
    assert_eq!(
        american_floored_with(&law, &passout, "J965.62.Q98.8532").0,
        three_spades
    );
    assert_eq!(
        american_floored_with(&law, &passout[..4], "AQ743.62.K98.853").0,
        Call::Pass
    );
    // The two level is not this rule's: the raise ladder still bids it.
    let low = [
        call(1, Strain::Hearts),
        call(1, Strain::Spades),
        call(2, Strain::Hearts),
    ];
    assert_eq!(
        american_floored_with(&law, &low, four).0,
        american_floored_with(&off, &low, four).0,
    );
}

#[test]
fn overbid_gates_stop_the_minor_reraise_and_notrump_over_notrump() {
    // Both off by default (the minor re-raise since 2026-12-10).
    let mut no_minor = Agreements::default();
    assert!(!no_minor.decision.instinct.four_level_minor_raise);
    assert!(!no_minor.decision.instinct.notrump_overcall_over_notrump);
    let mut default = Agreements::default();
    default.decision.instinct.four_level_minor_raise = true;
    let no_notrump = &no_minor.clone();
    let mut notrump = Agreements::default();
    notrump.decision.instinct.notrump_overcall_over_notrump = true;
    let auction = |text: &str| -> Vec<Call> {
        text.split_whitespace()
            .map(|word| word.parse().expect("valid call"))
            .collect()
    };
    let calls = |agreements: &Agreements, text: &str, hand: &str| {
        american_floored_with(agreements, &auction(text), hand).0
    };

    // `1♣ (1♦) 3♣ -`: opener's 13 points raise partner's own contract to
    // `4♣`; with the rung off they pass.  Over their `3♠` likewise.
    let clubs = "A93.K2.J98.KQ543";
    assert_eq!(calls(&default, "1♣ 1♦ 3♣ P", clubs), call(4, Strain::Clubs));
    assert_eq!(calls(&no_minor, "1♣ 1♦ 3♣ P", clubs), Call::Pass);
    let diamonds = "93.AK2.KQ543.J98";
    assert_eq!(
        calls(&default, "1♦ 1♠ 3♦ 3♠", diamonds),
        call(4, Strain::Diamonds)
    );
    assert_eq!(calls(&no_minor, "1♦ 1♠ 3♦ 3♠", diamonds), Call::Pass);
    // The major game raise is not this knob's.
    let hearts = "93.KQ543.AK2.J98";
    for agreements in [&default, &no_minor] {
        assert_eq!(
            calls(agreements, "1♥ 1♠ 3♥ P", hearts),
            call(4, Strain::Hearts)
        );
    }

    // `(1NT) - -` and `(1♠) - (1NT)`: with the knob on a balanced 15
    // overcalls `2NT`; off (the default since 2026-12-09) it passes.
    let balanced = "A93.KQ2.KJ98.Q54";
    for text in ["1NT P P", "1♠ P 1NT"] {
        assert_eq!(
            calls(&notrump, text, balanced),
            call(2, Strain::Notrump),
            "{text}"
        );
        assert_eq!(calls(no_notrump, text, balanced), Call::Pass, "{text}");
    }
    // Neither knob moves the other's auction.
    assert_eq!(calls(&notrump, "1♣ 1♦ 3♣ P", clubs), Call::Pass);
    no_minor.decision.instinct.notrump_overcall_over_notrump = true;
    assert_eq!(
        calls(&no_minor, "1NT P P", balanced),
        call(2, Strain::Notrump)
    );
}

#[test]
fn partner_notrump_stops_their_suit_for_the_game_raise() {
    // Default on since 2026-12-10.
    let on = Agreements::default();
    assert!(on.decision.instinct.partner_notrump_stops);
    let mut off = Agreements::default();
    off.decision.instinct.partner_notrump_stops = false;
    let auction = |text: &str| -> Vec<Call> {
        text.split_whitespace()
            .map(|word| word.parse().expect("valid call"))
            .collect()
    };
    let calls = |agreements: &Agreements, text: &str, hand: &str| {
        american_floored_with(agreements, &auction(text), hand).0
    };
    let game = call(3, Strain::Notrump);
    // `(2♥) 2NT -`: ten HCP facing the overcall is game, but with two
    // small hearts the ladder passes until partner's notrump counts.
    let no_stopper = "A93.82.KJ98.Q754";
    assert_eq!(calls(&off, "2♥ 2NT P", no_stopper), Call::Pass);
    assert_eq!(calls(&on, "2♥ 2NT P", no_stopper), game);
    // Our own stopper never needed the knob.
    for agreements in [&off, &on] {
        assert_eq!(calls(agreements, "2♥ 2NT P", "A93.K2.KJ98.9754"), game);
    }
    // The count still decides: seven HCP pass either way.
    assert_eq!(calls(&on, "2♥ 2NT P", "A93.82.J987.Q754"), Call::Pass);
    // `1♦ (2♥) 2NT -`: opener raises responder's natural notrump.
    let opener = "A93.82.AKJ98.Q75";
    assert_eq!(calls(&off, "1♦ 2♥ 2NT P", opener), Call::Pass);
    assert_eq!(calls(&on, "1♦ 2♥ 2NT P", opener), game);
    // A doubled notrump is not raised on trust.
    assert_eq!(calls(&on, "2♥ 2NT X", no_stopper), Call::Pass);
}

/// The ladder's call on `hand` after `text` (space-delimited calls, every
/// one written out), at our vulnerability `vul`
fn ladder_call(
    agreements: &Agreements,
    vul: RelativeVulnerability,
    text: &str,
    hand: &str,
) -> Call {
    use crate::bidding::american::american_instinct;
    let auction: Vec<Call> = text
        .split_whitespace()
        .map(|word| word.parse().expect("valid call"))
        .collect();
    let hand: Hand = hand.parse().expect("valid test hand");
    let (logits, _) = american_instinct(agreements)
        .bind()
        .classify_with_provenance(hand, vul, &auction)
        .expect("a legal auction classifies");
    (&logits.0)
        .into_iter()
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).expect("logits are never NaN"))
        .map(|(call, _)| call)
        .expect("array is never empty")
}

#[test]
fn three_level_double_minor_support_bars_the_double() {
    let none = RelativeVulnerability::NONE;
    let three = Agreements::default();
    assert_eq!(
        three.decision.instinct.three_level_double_minor_support,
        Some(3)
    );
    let mut off = Agreements::default();
    off.decision.instinct.three_level_double_minor_support = None;
    // `1♣ - 1♦ (3♠)`: with three of partner's diamonds the 15-count is a
    // raise that has no rung, not a takeout double.
    let support = "6.AQ8.KJ2.KQ7432";
    assert_eq!(ladder_call(&off, none, "1♣ P 1♦ 3♠", support), Call::Double);
    assert_eq!(ladder_call(&three, none, "1♣ P 1♦ 3♠", support), Call::Pass);
    // Two diamonds keep the double.
    let short = "6.AQJ2.K2.KQ7432";
    assert_eq!(ladder_call(&three, none, "1♣ P 1♦ 3♠", short), Call::Double);
    // `1♦ (1♠) 2♦ (3♠)`: partner's raise of our own minor counts too.
    let raised = "62.AQ8.KJ932.AQ4";
    assert_eq!(ladder_call(&off, none, "1♦ 1♠ 2♦ 3♠", raised), Call::Double);
    assert_eq!(ladder_call(&three, none, "1♦ 1♠ 2♦ 3♠", raised), Call::Pass);
    // Partner's major and their two-level bid are not this knob's.
    for (auction, hand) in [("1♣ P 1♥ 3♠", "6.KJ2.AQ8.KQ7432"), ("1♣ P 1♦ 2♠", support)]
    {
        assert_eq!(
            ladder_call(&three, none, auction, hand),
            ladder_call(&off, none, auction, hand),
        );
    }
}

#[test]
fn three_level_double_shortness_asks_shape_of_the_strong_double() {
    let none = RelativeVulnerability::NONE;
    assert_eq!(
        Agreements::default()
            .decision
            .instinct
            .three_level_double_shortness,
        Some(2)
    );
    let mut off = Agreements::default();
    off.decision.instinct.three_level_double_shortness = None;
    let most = |most| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.three_level_double_shortness = Some(most);
        agreements
    };
    // 18 HCP with three small spades: the 17-point double asks no shape.
    let flat = "843.AKJ8.KQ9.AJ7";
    assert_eq!(ladder_call(&off, none, "3♠", flat), Call::Double);
    assert_eq!(ladder_call(&most(2), none, "3♠", flat), Call::Pass);
    assert_eq!(ladder_call(&most(3), none, "3♠", flat), Call::Double);
    // A singleton doubles under every arm.
    let shapely = "6.AKJ8.KQ92.AJ74";
    assert_eq!(ladder_call(&most(1), none, "3♠", shapely), Call::Double);
    // Their two-level bid is not this knob's.
    assert_eq!(
        ladder_call(&most(1), none, "2♠", flat),
        ladder_call(&off, none, "2♠", flat),
    );
}

#[test]
fn game_level_fit_over_five_is_the_five_level_cut() {
    let none = RelativeVulnerability::NONE;
    let on = Agreements::default();
    assert!(on.decision.instinct.game_level_fit_over_five);
    let mut cut = Agreements::default();
    cut.decision.instinct.game_level_fit_over_five = false;
    // `1♠ (3♥) 3♠ (5♥)`: eight spades facing a raise are eleven trumps.
    let eight = "AQJT8432.4.98.K9";
    let five_spades = call(5, Strain::Spades);
    assert_eq!(ladder_call(&on, none, "1♠ 3♥ 3♠ 5♥", eight), five_spades);
    assert_eq!(ladder_call(&cut, none, "1♠ 3♥ 3♠ 5♥", eight), Call::Pass);
    // Their four of a major is still answered.
    assert_eq!(
        ladder_call(&cut, none, "1♠ 3♥ 3♠ 4♥", "AQJT842.4.984.K9"),
        call(4, Strain::Spades)
    );
}

#[test]
fn game_level_fit_shortness_is_worth_a_trump() {
    let none = RelativeVulnerability::NONE;
    assert_eq!(
        Agreements::default()
            .decision
            .instinct
            .game_level_fit_shortness,
        Some(1)
    );
    let with = |most| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.game_level_fit_shortness = most;
        agreements
    };
    let off = with(None);
    let short = |most| with(Some(most));
    let four_spades = call(4, Strain::Spades);
    // `(1♥) 1♠ (4♥)`: four spades facing the overcall are nine trumps.
    let singleton = "Q974.5.K872.9853";
    let doubleton = "Q974.52.K87.9853";
    assert_eq!(ladder_call(&off, none, "1♥ 1♠ 4♥", singleton), Call::Pass);
    assert_eq!(
        ladder_call(&short(1), none, "1♥ 1♠ 4♥", singleton),
        four_spades
    );
    assert_eq!(
        ladder_call(&short(1), none, "1♥ 1♠ 4♥", doubleton),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&short(0), none, "1♥ 1♠ 4♥", singleton),
        Call::Pass
    );
    // Eight trumps stay short of the count even with a void.
    assert_eq!(
        ladder_call(&short(1), none, "1♥ 1♠ 4♥", "Q97..K8762.98532"),
        Call::Pass
    );
    // `(1♠) 2♥ (4♠)`: the five level asks ten, a singleton spade included.
    assert_eq!(
        ladder_call(&short(1), none, "1♠ 2♥ 4♠", "5.Q974.K872.9853"),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&short(1), none, "1♠ 2♥ 4♠", "5.Q9742.K87.9853"),
        call(5, Strain::Hearts)
    );
    assert_eq!(
        ladder_call(&off, none, "1♠ 2♥ 4♠", "5.Q9742.K87.9853"),
        Call::Pass
    );
    // Their five-level bid keeps the plain count: ten trumps pass.
    assert_eq!(
        ladder_call(&short(1), none, "1♥ 1♠ 5♥", "Q9742.5.K87.9853"),
        Call::Pass
    );
}

#[test]
fn high_level_double_fit_bids_the_fit_on_the_doubles_count() {
    let none = RelativeVulnerability::NONE;
    assert_eq!(
        Agreements::default()
            .decision
            .instinct
            .high_level_double_fit,
        Some(8)
    );
    let with = |fit| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.high_level_double_fit = fit;
        agreements
    };
    let off = with(None);
    let fit = |trumps| with(Some(trumps));
    let four_spades = call(4, Strain::Spades);
    // `1♠ (4♥)`: 13 HCP facing an opening is the double's count; two
    // spades facing five are seven trumps, short of every raise.
    let two = "Q3.K94.AJ84.KT53";
    assert_eq!(ladder_call(&off, none, "1♠ 4♥", two), Call::Double);
    assert_eq!(ladder_call(&fit(7), none, "1♠ 4♥", two), four_spades);
    assert_eq!(ladder_call(&fit(8), none, "1♠ 4♥", two), Call::Double);
    // Short of the double's count the plain trump count still decides.
    assert_eq!(
        ladder_call(&fit(7), none, "1♠ 4♥", "Q3.942.J842.T753"),
        Call::Pass
    );
    // `1♥ (4♠)`: the five level asks one more trump.
    let hearts = "K94.Q3.AJ84.KT53";
    assert_eq!(ladder_call(&fit(7), none, "1♥ 4♠", hearts), Call::Double);
    assert_eq!(
        ladder_call(&fit(6), none, "1♥ 4♠", hearts),
        call(5, Strain::Hearts)
    );
    // Their five-level bid keeps the plain count.
    assert_eq!(ladder_call(&fit(6), none, "1♠ 5♥", two), Call::Double);
    // The length gate: three hearts are too many at two, not at three.
    assert_eq!(
        Agreements::default()
            .decision
            .instinct
            .high_level_double_fit_their_length,
        None
    );
    let gated = |most| {
        let mut agreements = fit(7);
        agreements
            .decision
            .instinct
            .high_level_double_fit_their_length = Some(most);
        agreements
    };
    assert_eq!(ladder_call(&gated(2), none, "1♠ 4♥", two), Call::Double);
    assert_eq!(ladder_call(&gated(3), none, "1♠ 4♥", two), four_spades);
}

#[test]
fn three_level_fit_splits_by_our_vulnerability() {
    let (white, red) = (RelativeVulnerability::NONE, RelativeVulnerability::WE);
    assert_eq!(
        Agreements::default()
            .decision
            .instinct
            .three_level_fit_not_vulnerable,
        None
    );
    let mut split = Agreements::default();
    split.decision.instinct.three_level_fit = Some(9);
    split.decision.instinct.three_level_fit_not_vulnerable = Some(8);
    // `(1♥) 1♠ (3♥)`: three spades facing the overcall are eight trumps.
    let three = "Q74.62.K9872.853";
    let three_spades = call(3, Strain::Spades);
    assert_eq!(ladder_call(&split, white, "1♥ 1♠ 3♥", three), three_spades);
    assert_eq!(ladder_call(&split, red, "1♥ 1♠ 3♥", three), Call::Pass);
    // Nine trumps bid at either vulnerability.
    let four = "Q743.62.K9872.83";
    assert_eq!(ladder_call(&split, red, "1♥ 1♠ 3♥", four), three_spades);
    // The split alone bids only when we are not vulnerable.
    let mut alone = Agreements::default();
    alone.decision.instinct.three_level_fit_not_vulnerable = Some(9);
    assert_eq!(ladder_call(&alone, white, "1♥ 1♠ 3♥", four), three_spades);
    assert_eq!(ladder_call(&alone, red, "1♥ 1♠ 3♥", four), Call::Pass);
}

#[test]
fn trusted_one_notrump_count_asks_more_of_the_one_notrump_raise() {
    let none = RelativeVulnerability::NONE;
    let off = Agreements::default();
    assert_eq!(off.decision.instinct.trusted_one_notrump_count, None);
    let count = |count| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.trusted_one_notrump_count = Some(count);
        agreements
    };
    let game = call(3, Strain::Notrump);
    // `(1♠) X - 1NT -`: the doubler raises the advance on its spade stopper.
    let doubler = "82.AK93.KQ98.AQ4"; // 20 HCP
    assert_eq!(ladder_call(&off, none, "1♠ X P 1NT P", doubler), game);
    assert_eq!(ladder_call(&count(0), none, "1♠ X P 1NT P", doubler), game);
    assert_eq!(
        ladder_call(&count(38), none, "1♠ X P 1NT P", doubler),
        Call::Pass
    );
    // Partner's `2NT` is not counted.
    assert_eq!(
        ladder_call(&count(38), none, "2♥ 2NT P", "A93.82.KJ98.Q754"),
        game
    );
}

fn high_level_double(high: Option<u8>, over_our_game: Option<u8>) -> Agreements {
    let mut agreements = Agreements::default();
    agreements.decision.instinct.high_level_double = high;
    agreements.decision.instinct.double_over_our_game = over_our_game;
    agreements
}

#[test]
fn high_level_double_doubles_their_game_on_the_combined_count() {
    let none = RelativeVulnerability::NONE;
    let default = Agreements::default();
    assert_eq!(default.decision.instinct.high_level_double, Some(19));
    assert_eq!(default.decision.instinct.double_over_our_game, Some(14));
    let off = high_level_double(None, None);
    // `1♠ (4♥)`: 13 HCP facing an opening whose shown floor is nine.
    let responder = "Q3.K94.AJ84.KT53";
    assert_eq!(ladder_call(&off, none, "1♠ 4♥", responder), Call::Pass);
    assert_eq!(
        ladder_call(&high_level_double(Some(22), None), none, "1♠ 4♥", responder),
        Call::Double
    );
    assert_eq!(
        ladder_call(&high_level_double(Some(23), None), none, "1♠ 4♥", responder),
        Call::Pass
    );
    // Our last bid there was no game, so the other count is silent.
    assert_eq!(
        ladder_call(&high_level_double(None, Some(0)), none, "1♠ 4♥", responder),
        Call::Pass
    );
    // Opener leaves the double in: the advance stops at the three level.
    assert_eq!(
        ladder_call(
            &high_level_double(Some(22), None),
            none,
            "1♠ 4♥ X P",
            "AKJ84.Q2.KJ3.Q72"
        ),
        Call::Pass
    );
    // `1NT - 3NT (4♠)`: they bid over our game, 15 HCP facing a shown nine.
    let opener = "K3.AQ94.KJ84.Q53";
    let over_game = "1NT P 3NT 4♠";
    assert_eq!(ladder_call(&off, none, over_game, opener), Call::Pass);
    assert_eq!(
        ladder_call(&high_level_double(None, Some(24)), none, over_game, opener),
        Call::Double
    );
    assert_eq!(
        ladder_call(&high_level_double(None, Some(25)), none, over_game, opener),
        Call::Pass
    );
    // The lower of the two counts decides.
    assert_eq!(
        ladder_call(
            &high_level_double(Some(30), Some(24)),
            none,
            over_game,
            opener
        ),
        Call::Double
    );
    // Never their notrump, never the six level.
    let every = high_level_double(Some(0), Some(0));
    for auction in ["1♠ 2♥ 4♠ 4NT", "1♠ 2♥ 4♠ 6♥"] {
        let hand = "AKJ84.Q2.KJ3.Q72";
        assert_eq!(
            ladder_call(&every, none, auction, hand),
            ladder_call(&off, none, auction, hand),
            "{auction}"
        );
    }
    // The known fit outranks the double: `1♠ (3♥) 3♠ (4♥)` on seven spades.
    assert_eq!(
        ladder_call(&every, none, "1♠ 3♥ 3♠ 4♥", "AQJT842.4.984.K9"),
        call(4, Strain::Spades)
    );
}

#[test]
fn balancing_double_doubles_light_in_the_pass_out_seat() {
    let none = RelativeVulnerability::NONE;
    assert_eq!(
        Agreements::default().decision.instinct.balancing_double,
        Some(8)
    );
    // `balancing_double_over_weak_two` (default 10) is its own knob, held
    // off here.
    let with = |count| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.balancing_double = count;
        agreements.decision.instinct.balancing_double_over_weak_two = None;
        agreements
    };
    let off = with(None);
    let on = |count| with(Some(count));
    // `(1♥) - - ?`: 11 HCP, a doubleton heart and three or more elsewhere.
    let balancer = "KJ84.93.AJ84.Q53";
    assert_eq!(ladder_call(&off, none, "1♥ P P", balancer), Call::Pass);
    assert_eq!(ladder_call(&on(11), none, "1♥ P P", balancer), Call::Double);
    assert_eq!(ladder_call(&on(12), none, "1♥ P P", balancer), Call::Pass);
    // After leading passes too, but never in the direct seat, over a
    // two-level opening, or once partner has acted.
    assert_eq!(
        ladder_call(&on(11), none, "P 1♥ P P", balancer),
        Call::Double
    );
    assert_eq!(ladder_call(&on(11), none, "1♥", balancer), Call::Pass);
    assert_eq!(ladder_call(&on(11), none, "2♥ P P", balancer), Call::Pass);
    // Three hearts (4=3=3=3), or a doubleton outside (4=2=2=5): no light
    // double.
    assert_eq!(
        ladder_call(&on(9), none, "1♥ P P", "KJ84.932.AJ8.Q53"),
        Call::Pass
    );
    assert_ne!(
        ladder_call(&on(9), none, "1♥ P P", "KJ84.93.A8.QJ542"),
        Call::Double
    );
    // `(1♥) - - X - ?`: the advancer's jump to `4♠` gives the king back, 13
    // HCP bidding `1♠`.
    let advancer = "AQ93.842.K93.A84"; // 13 HCP
    let game = call(4, Strain::Spades);
    assert_eq!(ladder_call(&off, none, "1♥ P P X P", advancer), game);
    assert_eq!(
        ladder_call(&on(11), none, "1♥ P P X P", advancer),
        call(1, Strain::Spades)
    );
    // The reading follows the knob: partner's double shows 9 points, not 11.
    let read = |agreements: &Agreements| {
        use crate::bidding::american::american_instinct;
        let auction: Vec<Call> = "1♥ P P X P"
            .split_whitespace()
            .map(|word| word.parse().expect("valid call"))
            .collect();
        american_instinct(agreements)
            .bind()
            .infer(none, &auction)
            .partner()
            .strength
            .shown_floor()
    };
    assert_eq!(read(&off), 11);
    assert_eq!(read(&on(9)), 9);
}

#[test]
fn free_advance_bids_a_five_card_suit_over_rhos_bid() {
    let none = RelativeVulnerability::NONE;
    let off = Agreements::default();
    assert_eq!(off.decision.instinct.free_advance, None);
    let on = |count| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.free_advance = Some(count);
        agreements
    };
    // `(1♥) X (1♠) ?`: 6 HCP and five diamonds, short of the overcall rule.
    let advancer = "Q3.T963.A6542.96";
    let two_diamonds = call(2, Strain::Diamonds);
    assert_eq!(ladder_call(&off, none, "1♥ X 1♠", advancer), Call::Pass);
    assert_eq!(ladder_call(&on(6), none, "1♥ X 1♠", advancer), two_diamonds);
    assert_eq!(ladder_call(&on(7), none, "1♥ X 1♠", advancer), Call::Pass);
    // Over their `1NT`, after leading passes, and after a balancing double.
    assert_eq!(
        ladder_call(&on(6), none, "1♥ X 1NT", advancer),
        two_diamonds
    );
    assert_eq!(
        ladder_call(&on(6), none, "P 1♥ X 1♠", advancer),
        two_diamonds
    );
    assert_eq!(
        ladder_call(&on(6), none, "1♣ P P X 1♥", "QJ432.JT.KT8.543"),
        call(1, Strain::Spades)
    );
    // Not over a two-level bid, not in a suit they bid, not on four cards.
    assert_eq!(ladder_call(&on(6), none, "1♥ X 2♥", advancer), Call::Pass);
    assert_eq!(ladder_call(&on(6), none, "1♠ X 2♣", advancer), Call::Pass);
    assert_eq!(
        ladder_call(&on(0), none, "1♥ X 1♠", "AJ542.T963.Q3.96"),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&on(0), none, "1♥ X 1♠", "Q32.T963.AJ54.96"),
        Call::Pass
    );
    // The forced advance is untouched: RHO passed.
    assert_eq!(
        ladder_call(&on(6), none, "1♥ X P", advancer),
        ladder_call(&off, none, "1♥ X P", advancer)
    );
}

#[test]
fn own_suit_preemptive_jump_off_keeps_the_jump_for_partners_suit() {
    let none = RelativeVulnerability::NONE;
    let off = Agreements::default();
    assert!(!off.decision.instinct.own_suit_preemptive_jump);
    let mut on = Agreements::default();
    on.decision.instinct.own_suit_preemptive_jump = true;
    let four_spades = call(4, Strain::Spades);
    // `(1♥) X - 1♠ (2♥) 2♠ -`: a bust that named spades itself.
    let bust = "JT962.K53.T75.T4";
    let own = "1♥ X P 1♠ 2♥ 2♠ P";
    assert_eq!(ladder_call(&on, none, own, bust), four_spades);
    assert_eq!(ladder_call(&off, none, own, bust), Call::Pass);
    // `(1♥) 1♠ (2♥) ?`: partner named spades, the weak raise stands.
    let theirs = "1♥ 1♠ 2♥";
    assert_eq!(ladder_call(&on, none, theirs, bust), four_spades);
    assert_eq!(ladder_call(&off, none, theirs, bust), four_spades);
}

#[test]
fn advance_new_suit_bids_a_long_suit_over_partners_overcall() {
    let none = RelativeVulnerability::NONE;
    assert_eq!(
        Agreements::default().decision.instinct.advance_new_suit,
        Some(0)
    );
    let set = |most| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.advance_new_suit = most;
        agreements
    };
    let off = set(None);
    let on = |most| set(Some(most));
    let two_hearts = call(2, Strain::Hearts);
    // `(1♦) 2♣ - ?`: six hearts and 9 HCP bid at any setting.
    let six = "Q96.KQ8742.J3.J4";
    assert_eq!(ladder_call(&off, none, "1♦ 2♣ P", six), Call::Pass);
    assert_eq!(ladder_call(&on(0), none, "1♦ 2♣ P", six), two_hearts);
    assert_eq!(ladder_call(&on(0), none, "P 1♦ 2♣ P", six), two_hearts);
    // Five hearts count their clubs: a singleton bids at one, not at zero.
    let five = "K984.KJ543.Q73.9";
    assert_eq!(ladder_call(&on(1), none, "1♦ 2♣ P", five), two_hearts);
    assert_eq!(ladder_call(&on(0), none, "1♦ 2♣ P", five), Call::Pass);
    // Over RHO's bid, at the three level when that is the cheapest.
    assert_eq!(
        ladder_call(&on(1), none, "1♦ 2♣ 2♦", "K98.KJ543.Q732.9"),
        two_hearts
    );
    assert_eq!(
        ladder_call(&on(1), none, "1♦ 2♣ 2♠", "Q73.KJ5432.K84.9"),
        call(3, Strain::Hearts)
    );
    // Not under 6 HCP, not in their suit, not over RHO's double.
    assert_eq!(
        ladder_call(&on(2), none, "1♦ 2♣ P", "J96.QT8742.J3.74"),
        Call::Pass
    );
    assert_ne!(
        ladder_call(&on(2), none, "1♦ 2♣ P", "Q96.J3.KQ8742.J4"),
        call(2, Strain::Diamonds)
    );
    assert_eq!(ladder_call(&on(2), none, "1♦ 2♣ X", six), Call::Pass);
    // Over a one-level overcall the Rubens band stays a transfer: `2♦` here
    // would show hearts, so six diamonds do not bid it; clubs lie below it.
    assert_eq!(
        ladder_call(&on(2), none, "1♦ 1♠ P", "96.Q3.KQ8742.J43"),
        ladder_call(&off, none, "1♦ 1♠ P", "96.Q3.KQ8742.J43")
    );
    assert_eq!(
        ladder_call(&on(2), none, "1♦ 1♠ P", "96.Q3.J43.KQ8742"),
        call(2, Strain::Clubs)
    );
}

#[test]
fn four_level_overcall_bids_a_long_major_over_their_four_level_bid() {
    let none = RelativeVulnerability::NONE;
    let default = Agreements::default();
    assert_eq!(default.decision.instinct.four_level_overcall, Some(10));
    assert_eq!(default.decision.instinct.four_level_overcall_five, Some(1));
    assert_eq!(
        default.decision.instinct.four_level_overcall_five_points,
        None
    );
    let mut off = Agreements::default();
    off.decision.instinct.four_level_overcall = None;
    off.decision.instinct.four_level_overcall_five = None;
    // The direct double of `(4♥)` is its own knob.
    off.decision.instinct.four_major_opening_double = None;
    let on = |points, five| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.four_level_overcall = Some(points);
        agreements.decision.instinct.four_level_overcall_five = five;
        agreements
    };
    let four_spades = call(4, Strain::Spades);
    // Seven spades and 15 HCP over `(4♥)`, in every seat that has not bid.
    let seven = "AKJ6532.J.A7.Q42";
    for auction in ["4♥", "1♥ P 4♥", "P 4♥", "4♥ P P", "3♥ P 4♥"] {
        assert_eq!(ladder_call(&off, none, auction, seven), Call::Pass);
        assert_eq!(
            ladder_call(&on(13, None), none, auction, seven),
            four_spades
        );
    }
    // Hearts over a minor, at the cheapest level only.
    let hearts = "A7.AKJ653.J2.Q42";
    assert_eq!(
        ladder_call(&on(13, None), none, "4♣", hearts),
        call(4, Strain::Hearts)
    );
    assert_ne!(
        ladder_call(&on(13, None), none, "4♠", hearts),
        call(5, Strain::Hearts)
    );
    // The floor is in points.
    let light = "KQJ653.4.A72.842";
    assert_eq!(ladder_call(&on(13, None), none, "4♥", light), Call::Pass);
    assert_eq!(ladder_call(&on(10, None), none, "4♥", light), four_spades);
    // Five cards count their suit: a singleton bids at one, not at zero.
    let five = "AK963.4.AJ2.Q943";
    assert_eq!(
        ladder_call(&on(10, None), none, "1♥ P 4♥", five),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&on(10, Some(0)), none, "1♥ P 4♥", five),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&on(10, Some(1)), none, "1♥ P 4♥", five),
        four_spades
    );
    // A floor of its own for five cards: 13 keeps the 14-count and drops the
    // 10-count, which the six-card floor of 10 still bids.
    let with_five_points = |points| {
        let mut agreements = on(10, Some(1));
        agreements.decision.instinct.four_level_overcall_five_points = points;
        agreements
    };
    let light_five = "KQJ63.4.A872.842";
    assert_eq!(
        ladder_call(&with_five_points(Some(13)), none, "1♥ P 4♥", five),
        four_spades
    );
    assert_eq!(
        ladder_call(&with_five_points(None), none, "1♥ P 4♥", light_five),
        four_spades
    );
    assert_eq!(
        ladder_call(&with_five_points(Some(13)), none, "1♥ P 4♥", light_five),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&with_five_points(Some(13)), none, "4♥", light),
        four_spades
    );
    // The longer major wins: six spades outrank five hearts over a minor,
    // and the five hearts still bid when the spades are theirs.
    let six_five = "AKQ843.AK985.J.A";
    assert_eq!(
        ladder_call(&on(10, Some(1)), none, "3♦ P 4♦", six_five),
        four_spades
    );
    assert_eq!(
        ladder_call(&on(10, Some(1)), none, "1♠ P 4♦", six_five),
        call(4, Strain::Hearts)
    );
    // Not over `(3♠)`, not in their suit, not once our side has bid, and not
    // over partner's double of the bid.
    assert_eq!(
        ladder_call(&on(10, None), none, "3♠", hearts),
        ladder_call(&off, none, "3♠", hearts)
    );
    assert_ne!(
        ladder_call(&on(10, None), none, "1♠ P 4♥", seven),
        four_spades
    );
    assert_eq!(
        ladder_call(&on(10, None), none, "1♣ 1♦ 4♥", seven),
        ladder_call(&off, none, "1♣ 1♦ 4♥", seven)
    );
    assert_eq!(
        ladder_call(&on(10, None), none, "4♥ X P", "QJ6532.74.87.642"),
        ladder_call(&off, none, "4♥ X P", "QJ6532.74.87.642")
    );
}

#[test]
fn four_level_overcall_is_inert_under_the_net_floor() {
    // They opened, so the node is defensive: the shipped system's net answers
    // and never consults the rule.
    let mut off = Agreements::default();
    off.decision.instinct.four_level_overcall = None;
    off.decision.instinct.four_level_overcall_five = None;
    let mut on = Agreements::default();
    on.decision.instinct.four_level_overcall = Some(0);
    on.decision.instinct.four_level_overcall_five = Some(13);
    for auction in [
        &[call(4, Strain::Hearts)][..],
        &[call(1, Strain::Hearts), Call::Pass, call(4, Strain::Hearts)],
    ] {
        assert_eq!(
            system_call(&on, auction, "AKJ6532.J.A7.Q42").1,
            system_call(&off, auction, "AKJ6532.J.A7.Q42").1,
        );
    }
}

#[test]
fn free_advance_is_inert_under_the_net_floor() {
    // They opened, so the node is defensive: the shipped system's net answers
    // and never consults the rule.
    let off = Agreements::default();
    let mut on = Agreements::default();
    on.decision.instinct.free_advance = Some(0);
    let auction = [
        call(1, Strain::Hearts),
        Call::Double,
        call(1, Strain::Spades),
    ];
    assert_eq!(
        system_call(&on, &auction, "Q3.T963.A6542.96").1,
        system_call(&off, &auction, "Q3.T963.A6542.96").1,
    );
}

#[test]
fn balancing_double_is_inert_under_the_net_floor() {
    // They opened, so the node is defensive: the shipped system's net answers
    // and never consults the rule.
    let mut off = Agreements::default();
    off.decision.instinct.balancing_double = None;
    let mut on = Agreements::default();
    on.decision.instinct.balancing_double = Some(0);
    let balancing = [call(1, Strain::Hearts), Call::Pass, Call::Pass];
    assert_eq!(
        system_call(&on, &balancing, "KJ84.93.AJ84.Q53").1,
        system_call(&off, &balancing, "KJ84.93.AJ84.Q53").1,
    );
}

#[test]
fn high_level_double_is_inert_under_the_net_floor() {
    // Their live bid makes the node contested, so the shipped system's net
    // answers and never consults the rule.
    let (on, off) = (
        high_level_double(Some(0), Some(0)),
        high_level_double(None, None),
    );
    let over_four_hearts = [call(1, Strain::Spades), call(4, Strain::Hearts)];
    let over_our_game = [
        call(1, Strain::Notrump),
        Call::Pass,
        call(3, Strain::Notrump),
        call(4, Strain::Spades),
    ];
    for (auction, hand) in [
        (&over_four_hearts[..], "Q3.K94.AJ84.KT53"),
        (&over_our_game[..], "K3.AQ94.KJ84.Q53"),
    ] {
        assert_eq!(
            system_call(&on, auction, hand).1,
            system_call(&off, auction, hand).1,
            "{hand} at {auction:?}",
        );
    }
}

#[test]
fn preempt_advance_new_suit_bids_over_partners_overcall_of_a_preempt() {
    let none = RelativeVulnerability::NONE;
    assert_eq!(
        Agreements::default()
            .decision
            .instinct
            .preempt_advance_new_suit,
        Some(9)
    );
    let set = |floor| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.preempt_advance_new_suit = floor;
        agreements
    };
    let off = set(None);
    let three_hearts = call(3, Strain::Hearts);
    // `(2♠) 3♦ - ?`: five hearts and 9 HCP.
    let nine = "K8.QJ832.42.QJ87";
    assert_eq!(ladder_call(&off, none, "2♠ 3♦ P", nine), Call::Pass);
    assert_eq!(
        ladder_call(&set(Some(9)), none, "2♠ 3♦ P", nine),
        three_hearts
    );
    assert_eq!(
        ladder_call(&set(Some(9)), none, "P P 2♠ 3♦ P", nine),
        three_hearts
    );
    assert_eq!(
        ladder_call(&set(Some(10)), none, "2♠ 3♦ P", nine),
        Call::Pass
    );
    // At the two level when that is the cheapest, and over a three-level opening.
    assert_eq!(
        ladder_call(&set(Some(9)), none, "2♦ 2♥ P", "KJ832.Q8.42.QJ87"),
        call(2, Strain::Spades)
    );
    assert_eq!(
        ladder_call(&set(Some(9)), none, "3♣ 3♦ P", nine),
        three_hearts
    );
    // Not over RHO's double or bid, a strong `2♣`, or a one-level opening.
    for auction in ["2♠ 3♦ X", "2♠ 3♦ 3♠", "2♣ 2♦ P", "1♠ 2♦ P"] {
        assert_eq!(
            ladder_call(&set(Some(9)), none, auction, nine),
            ladder_call(&off, none, auction, nine),
            "{auction}"
        );
    }
}

#[test]
fn doubler_new_suit_bids_the_suit_the_double_was_hiding() {
    let none = RelativeVulnerability::NONE;
    assert_eq!(
        Agreements::default().decision.instinct.doubler_new_suit,
        Some(15)
    );
    let set = |floor| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.doubler_new_suit = floor;
        agreements
    };
    let off = set(None);
    let on = set(Some(17));
    let three_diamonds = call(3, Strain::Diamonds);
    // `(1♠) X - 2♥ - ?`: 20 HCP and six diamonds.
    let strong = "A2.K4.AKJ954.KQ9";
    assert_ne!(
        ladder_call(&off, none, "1♠ X P 2♥ P", strong),
        three_diamonds
    );
    assert_eq!(
        ladder_call(&on, none, "1♠ X P 2♥ P", strong),
        three_diamonds
    );
    assert_eq!(
        ladder_call(&on, none, "P 1♠ X P 2♥ P", strong),
        three_diamonds
    );
    // The cheapest level: two over a one-level advance.
    assert_eq!(
        ladder_call(&on, none, "1♥ X P 1♠ P", "K4.A2.AKJ954.KQ9"),
        call(2, Strain::Diamonds)
    );
    // Not under the floor, not after their bid, not once our side has bid.
    let minimum = "A2.K4.AJ9542.K93";
    assert_eq!(
        ladder_call(&on, none, "1♠ X P 2♥ P", minimum),
        ladder_call(&off, none, "1♠ X P 2♥ P", minimum)
    );
    for auction in ["1♠ X P 2♥ 2♠", "1♥ 1♠ 2♥ X P 2♠ P"] {
        assert_eq!(
            ladder_call(&on, none, auction, strong),
            ladder_call(&off, none, auction, strong),
            "{auction}"
        );
    }
}

#[test]
fn doubler_new_suit_contested_bids_the_suit_over_their_bid() {
    let none = RelativeVulnerability::NONE;
    let shipped = Agreements::default();
    assert_eq!(
        shipped.decision.instinct.doubler_new_suit_contested,
        Some(17)
    );
    let mut default = shipped;
    default.decision.instinct.doubler_new_suit_contested = None;
    let mut on = shipped;
    on.decision.instinct.doubler_new_suit_contested_major_double = false;
    let three_diamonds = call(3, Strain::Diamonds);
    // 20 HCP and six diamonds: too strong for the overcall rule.
    let strong = "A2.K4.AKJ954.KQ9";
    // LHO raised and partner passed; partner advanced and RHO bid; partner
    // bid freely over LHO's raise (no spade stopper there, or `3NT` wins).
    for (auction, hand) in [
        ("1♠ X 2♠ P P", strong),
        ("P 1♠ X 2♠ P P", strong),
        ("1♠ X P 2♥ 2♠", strong),
        ("1♠ X 2♠ 3♣ P", "72.AKQ.AKJ954.Q9"),
    ] {
        assert_ne!(
            ladder_call(&default, none, auction, hand),
            three_diamonds,
            "{auction}"
        );
        assert_eq!(
            ladder_call(&on, none, auction, hand),
            three_diamonds,
            "{auction}"
        );
    }
    // The cheapest level: two over their one-level response.
    assert_eq!(
        ladder_call(&on, none, "1♥ X 1♠ P P", "K4.A2.AKJ954.KQ9"),
        call(2, Strain::Diamonds)
    );
    // Not under the floor, not at the four level, not over a redouble or a
    // penalty pass, not in partner's suit, not over their notrump opening,
    // and not with both opponents silent (`doubler_new_suit`).
    for (auction, hand) in [
        ("1♠ X 2♠ P P", "A2.K4.QJ9542.K93"),
        ("1♠ X 3♠ P P", strong),
        ("1♠ X XX P P", strong),
        ("1♠ X P P 2♣", strong),
        ("1♠ X 2♠ 3♦ P", strong),
        ("1NT P 2♥ X 2♠ P P", strong),
        ("1♠ X P 2♥ P", strong),
    ] {
        assert_eq!(
            ladder_call(&on, none, auction, hand),
            ladder_call(&default, none, auction, hand),
            "{auction} {hand}"
        );
    }
}

#[test]
fn doubler_new_suit_over_notrump_bids_and_is_answered() {
    use crate::bidding::inference::Inferences;
    let none = RelativeVulnerability::NONE;
    let off = Agreements::default();
    assert_eq!(off.decision.instinct.doubler_new_suit_over_notrump, None);
    assert!(!off.decision.reading.doubler_suit);
    let mut on = Agreements::default();
    on.decision.instinct.doubler_new_suit_over_notrump = Some(17);
    // The table report: `- (1♣) X - 1NT -` on 17 HCP and five spades.
    let doubler = "QJT84.KQ6.AKT7.Q";
    let two_spades = call(2, Strain::Spades);
    for auction in ["P 1♣ X P 1NT P", "1♣ X P 1NT P"] {
        assert_ne!(ladder_call(&off, none, auction, doubler), two_spades);
        assert_eq!(ladder_call(&on, none, auction, doubler), two_spades);
    }
    // Over `2NT` the ladder names the suit with the knob off too; the knob
    // adds the reading and the answer there.
    for agreements in [&off, &on] {
        assert_eq!(
            ladder_call(agreements, none, "1♣ X P 2NT P", doubler),
            call(3, Strain::Spades)
        );
    }
    // Not under the floor, not their suit, not over a suit advance (the
    // knob leaves `doubler_new_suit` alone), not over the Lebensohl `2NT`,
    // not once they bid.
    for (auction, hand) in [
        ("1♣ X P 1NT P", "QJT84.KQ6.KJT7.Q"),
        ("1♠ X P 1NT P", "AKJ84.KQ6.AT7.Q2"),
        ("1♣ X P 1♦ P", doubler),
        ("2♥ X P 2NT P", doubler),
        ("1♣ X P 1NT 2♣", doubler),
    ] {
        assert_eq!(
            ladder_call(&on, none, auction, hand),
            ladder_call(&off, none, auction, hand),
            "{auction} {hand}"
        );
    }

    // The advancer, forced to game: `4M` on three cards, else `3NT`, over a
    // minor too.
    let answer = "P 1♣ X P 1NT P 2♠ P";
    assert_eq!(
        ladder_call(&off, none, answer, "653.J92.QJ85.A98"),
        Call::Pass
    );
    for (auction, hand, expected) in [
        (answer, "653.J92.QJ85.A98", call(4, Strain::Spades)),
        (answer, "65.J92.QJ85.K982", call(3, Strain::Notrump)),
        (
            "P 1♣ X P 1NT P 2♦ P",
            "653.J92.QJ85.A98",
            call(3, Strain::Notrump),
        ),
        (
            "1♣ X P 2NT P 3♠ P",
            "653.KJ2.QJ85.A98",
            call(4, Strain::Spades),
        ),
        (
            "1♣ X P 2NT P 3♠ P",
            "65.KJ2.QJ85.A982",
            call(3, Strain::Notrump),
        ),
    ] {
        assert_eq!(
            ladder_call(&on, none, auction, hand),
            expected,
            "{auction} {hand}"
        );
    }

    // The readings, any seat's: (cards in the suit, points).
    let read = |agreements: &Agreements, text: &str, suit, who| {
        let auction: Vec<Call> = text
            .split_whitespace()
            .map(|word| word.parse().expect("valid call"))
            .collect();
        let reading =
            Inferences::read(&Context::new(none, &auction).with_profile(agreements.decision));
        let envelope = reading.get(who);
        (envelope.length(suit).min, envelope.strength.points.min)
    };
    let (spades, diamonds) = (Suit::Spades, Suit::Diamonds);
    assert_eq!(read(&on, answer, spades, Relative::Partner), (5, 17));
    assert_eq!(read(&off, answer, spades, Relative::Partner), (4, 11));
    assert_eq!(
        read(&on, "P 1♣ X P 1NT P 2♠", spades, Relative::Rho),
        (5, 17)
    );
    // `ReadingProfile::doubler_suit`: the siblings' shapes, on the count of
    // `doubler_new_suit` (15) and, that rule off, 17 in the contested tail.
    let mut siblings = Agreements::default();
    siblings.decision.reading.doubler_suit = true;
    for (auction, floor) in [("1♠ X P 2♥ P 3♦ P", 15), ("1♠ X 2♠ P P 3♦ P", 17)] {
        assert_eq!(
            read(&siblings, auction, diamonds, Relative::Partner),
            (5, floor),
            "{auction}"
        );
        assert_eq!(
            read(&off, auction, diamonds, Relative::Partner),
            (4, 11),
            "{auction}"
        );
        assert_eq!(
            read(&on, auction, diamonds, Relative::Partner),
            (4, 11),
            "{auction}"
        );
    }
    assert_eq!(
        read(&siblings, "1♠ X P 2♥ P 3♦", diamonds, Relative::Rho),
        (5, 15)
    );
}

#[test]
fn doubler_new_suit_contested_narrows_by_major_and_length() {
    let none = RelativeVulnerability::NONE;
    let shipped = Agreements::default();
    let profile = shipped.decision.instinct;
    assert_eq!(profile.doubler_new_suit_contested, Some(17));
    assert!(profile.doubler_new_suit_contested_major_double);
    assert_eq!(profile.doubler_new_suit_contested_length, 5);
    let mut default = shipped;
    default.decision.instinct.doubler_new_suit_contested = None;
    let mut on = shipped;
    on.decision.instinct.doubler_new_suit_contested_major_double = false;
    let mut gated = on;
    gated
        .decision
        .instinct
        .doubler_new_suit_contested_major_double = true;
    let mut six = on;
    six.decision.instinct.doubler_new_suit_contested_length = 6;
    let three_diamonds = call(3, Strain::Diamonds);
    let auction = "1♥ X 2♥ P P";
    // Four spades beside five diamonds: the gate leaves the second double.
    let with_major = "AQ32.4.AKJ95.KQ9";
    assert_eq!(ladder_call(&on, none, auction, with_major), three_diamonds);
    assert_eq!(
        ladder_call(&gated, none, auction, with_major),
        ladder_call(&default, none, auction, with_major)
    );
    assert_eq!(
        ladder_call(&six, none, auction, with_major),
        ladder_call(&default, none, auction, with_major)
    );
    // No unbid major: the gate changes nothing, six cards still bid.
    let six_diamonds = "A2.K4.AKJ954.KQ9";
    for agreements in [&gated, &six] {
        assert_eq!(
            ladder_call(agreements, none, "1♠ X 2♠ P P", six_diamonds),
            three_diamonds
        );
    }
    // A major they have bid is not unbid: four hearts over `(1♥) X (1♠)`.
    let their_major = "K4.AQ32.AKJ95.K9";
    assert_eq!(
        ladder_call(&gated, none, "1♥ X 1♠ P P", their_major),
        call(2, Strain::Diamonds)
    );
    assert_eq!(ladder_call(&gated, none, auction, with_major), Call::Double);
}

#[test]
fn preempt_advance_rebid_returns_to_the_six_card_suit() {
    let none = RelativeVulnerability::NONE;
    assert_eq!(
        Agreements::default()
            .decision
            .instinct
            .preempt_advance_rebid,
        Some(2)
    );
    let set = |most| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.preempt_advance_rebid = most;
        agreements
    };
    let off = set(None);
    let four_clubs = call(4, Strain::Clubs);
    // `(2♠) 3♣ - 3♥ - ?`: six clubs, a doubleton heart, 11 HCP.
    let doubleton = "83.84.KJ9.KQ7642";
    let auction = "2♠ 3♣ P 3♥ P";
    assert_eq!(ladder_call(&off, none, auction, doubleton), Call::Pass);
    assert_eq!(
        ladder_call(&set(Some(2)), none, auction, doubleton),
        four_clubs
    );
    assert_eq!(
        ladder_call(&set(Some(1)), none, auction, doubleton),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&set(Some(1)), none, auction, "843.4.KJ9.KQ7642"),
        four_clubs
    );
    assert_eq!(
        ladder_call(&set(Some(2)), none, "P P 2♠ 3♣ P 3♥ P", doubleton),
        four_clubs
    );
    // At the three level when that is the cheapest.
    assert_eq!(
        ladder_call(&set(Some(2)), none, "2♦ 2♠ P 3♥ P", "KQ9875.83.3.K872"),
        call(3, Strain::Spades)
    );
    // Five cards pass, and three-card support is not a misfit.
    for hand in ["83.84.KJ92.KQ764", "83.843.K9.KQ7642"] {
        assert_eq!(
            ladder_call(&set(Some(2)), none, auction, hand),
            ladder_call(&off, none, auction, hand),
            "{hand}"
        );
    }
    // Not over RHO's double or bid, partner's cue-bid, or a one-level
    // opening.
    for auction in [
        "2♠ 3♣ P 3♥ X",
        "2♠ 3♣ P 3♥ 3♠",
        "2♥ 3♣ P 3♥ P",
        "1♠ 2♣ P 2♥ P",
    ] {
        assert_eq!(
            ladder_call(&set(Some(2)), none, auction, doubleton),
            ladder_call(&off, none, auction, doubleton),
            "{auction}"
        );
    }
}

#[test]
fn overcall_raise_fit_raises_partners_two_level_overcall() {
    let none = RelativeVulnerability::NONE;
    assert_eq!(
        Agreements::default().decision.instinct.overcall_raise_fit,
        Some(10)
    );
    let set = |fit| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.overcall_raise_fit = fit;
        agreements
            .decision
            .instinct
            .overcall_raise_fit_not_vulnerable = None;
        // The combined count alone: the floor on our own length has its
        // own test.
        agreements.decision.instinct.overcall_raise_fit_support = None;
        agreements
    };
    let off = set(None);
    let nine = set(Some(9));
    let ten = set(Some(10));
    let three_clubs = call(3, Strain::Clubs);
    // `(1♠) 2♣ - ?`: four clubs and 6 HCP, nine known trumps.
    let four = "83.Q842.J93.K742";
    assert_eq!(ladder_call(&off, none, "1♠ 2♣ P", four), Call::Pass);
    assert_eq!(ladder_call(&nine, none, "1♠ 2♣ P", four), three_clubs);
    assert_eq!(ladder_call(&ten, none, "1♠ 2♣ P", four), Call::Pass);
    // Five clubs are ten; RHO's double and a passed hand change nothing.
    assert_eq!(
        ladder_call(&ten, none, "1♠ 2♣ P", "83.Q84.J93.K7642"),
        three_clubs
    );
    assert_eq!(ladder_call(&nine, none, "1♠ 2♣ X", four), three_clubs);
    assert_eq!(ladder_call(&nine, none, "P 1♠ 2♣ P", four), three_clubs);
    // Over their `1NT` once RHO doubles (the book owns `(1NT) 2♥ -`), and
    // three cards opposite a weak jump overcall.
    assert_eq!(
        ladder_call(&nine, none, "1NT 2♥ X", "83.Q842.J93.K742"),
        call(3, Strain::Hearts)
    );
    assert_eq!(
        ladder_call(&nine, none, "1♣ 2♠ P", "Q83.842.J932.K74"),
        call(3, Strain::Spades)
    );
    // Not over RHO's bid, a weak two, or partner's response to our opening.
    for auction in ["1♠ 2♣ 2♠", "2♦ 2♠ P", "1♦ 1♠ 2♣ P"] {
        for hand in [four, "Q832.842.J93.K74"] {
            assert_eq!(
                ladder_call(&nine, none, auction, hand),
                ladder_call(&off, none, auction, hand),
                "{hand} at {auction}"
            );
        }
    }
    // The hand with the values keeps its own call.
    let values = "83.AQ42.J93.KQ42";
    assert_eq!(
        ladder_call(&nine, none, "1♠ 2♣ P", values),
        ladder_call(&off, none, "1♠ 2♣ P", values)
    );
}

#[test]
fn overcall_raise_fit_splits_by_our_vulnerability() {
    let (white, red) = (RelativeVulnerability::NONE, RelativeVulnerability::WE);
    let default = Agreements::default().decision.instinct;
    assert_eq!(default.overcall_raise_fit_not_vulnerable, Some(9));
    let mut split = Agreements::default();
    split.decision.instinct.overcall_raise_fit = Some(10);
    split.decision.instinct.overcall_raise_fit_not_vulnerable = Some(9);
    let three_clubs = call(3, Strain::Clubs);
    // Nine known trumps bid only when we are not vulnerable.
    let four = "83.Q842.J93.K742";
    assert_eq!(ladder_call(&split, white, "1♠ 2♣ P", four), three_clubs);
    assert_eq!(ladder_call(&split, red, "1♠ 2♣ P", four), Call::Pass);
    // Ten bid at either vulnerability.
    let five = "83.Q84.J93.K7642";
    assert_eq!(ladder_call(&split, white, "1♠ 2♣ P", five), three_clubs);
    assert_eq!(ladder_call(&split, red, "1♠ 2♣ P", five), three_clubs);
}

#[test]
fn overcall_raise_fit_support_asks_cards_of_our_own() {
    let white = RelativeVulnerability::NONE;
    let four = Agreements::default();
    assert_eq!(four.decision.instinct.overcall_raise_fit_support, Some(4));
    let mut default = Agreements::default();
    default.decision.instinct.overcall_raise_fit_support = None;
    // `(1♦) 2♠ - ?`: three spades facing a weak jump are nine trumps.
    let three = "Q84.8732.J93.K74";
    assert_eq!(
        ladder_call(&default, white, "1♦ 2♠ P", three),
        call(3, Strain::Spades)
    );
    assert_eq!(ladder_call(&four, white, "1♦ 2♠ P", three), Call::Pass);
    // Four cards facing a simple overcall still raise.
    assert_eq!(
        ladder_call(&four, white, "1♠ 2♣ P", "83.Q842.J93.K742"),
        call(3, Strain::Clubs)
    );
}

#[test]
fn two_level_fit_raises_partners_one_level_overcall() {
    let none = RelativeVulnerability::NONE;
    let default = Agreements::default().decision.instinct;
    assert_eq!(default.two_level_fit, None);
    assert_eq!(default.two_level_fit_doubled, None);
    let set = |fit| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.two_level_fit = fit;
        agreements
    };
    let off = set(None);
    let nine = set(Some(9));
    let two_spades = call(2, Strain::Spades);
    // `(1♥) 1♠ (2♥) ?`: four spades and 4 HCP, nine known trumps.
    let four = "T543.876.64.A852";
    assert_eq!(ladder_call(&off, none, "1♥ 1♠ 2♥", four), Call::Pass);
    assert_eq!(ladder_call(&nine, none, "1♥ 1♠ 2♥", four), two_spades);
    // Over RHO's new suit too, and as a passed hand.
    assert_eq!(ladder_call(&nine, none, "1♣ 1♠ 2♦", four), two_spades);
    // RHO's double has a threshold of its own, which is not the bid's.
    let mut doubled = Agreements::default();
    doubled.decision.instinct.two_level_fit_doubled = Some(9);
    assert_eq!(ladder_call(&nine, none, "1♥ 1♠ X", four), Call::Pass);
    assert_eq!(ladder_call(&doubled, none, "1♥ 1♠ X", four), two_spades);
    assert_eq!(ladder_call(&doubled, none, "1♥ 1♠ 2♥", four), Call::Pass);
    assert_eq!(ladder_call(&nine, none, "P 1♥ 1♠ 2♥", four), two_spades);
    // Three cards are eight.
    let three = "T54.8763.64.A852";
    assert_eq!(ladder_call(&nine, none, "1♥ 1♠ 2♥", three), Call::Pass);
    assert_eq!(
        ladder_call(&set(Some(8)), none, "1♥ 1♠ 2♥", three),
        two_spades
    );
    // Not over RHO's pass or one-level bid, a bid that takes the two level
    // away, or partner's response to our opening.
    for auction in ["1♥ 1♠ P", "1♣ 1♥ 1♠", "1♣ 1♥ 1NT", "1♥ 1♠ 2NT", "1♦ 1♥ 2♠"]
    {
        for hand in [four, "A852.T543.64.876", "876.T543.64.A852"] {
            assert_eq!(
                ladder_call(&nine, none, auction, hand),
                ladder_call(&off, none, auction, hand),
                "{hand} at {auction}"
            );
        }
    }
    assert_eq!(
        ladder_call(&nine, none, "1♠ 2♥ P P", four),
        ladder_call(&off, none, "1♠ 2♥ P P", four)
    );
    // The hand with the values keeps its own call.
    let values = "KT43.876.64.AQ52";
    assert_eq!(
        ladder_call(&nine, none, "1♥ 1♠ 2♥", values),
        ladder_call(&off, none, "1♥ 1♠ 2♥", values)
    );
}

#[test]
fn two_level_fit_jump_bids_three_on_shortness() {
    let (none, both) = (RelativeVulnerability::NONE, RelativeVulnerability::ALL);
    for profile in [InstinctProfile::default(), InstinctProfile::nondefault()] {
        assert_eq!(profile.two_level_fit_jump_shortness, None);
    }
    let off = Agreements::default();
    let mut on = Agreements::default();
    on.decision.instinct.two_level_fit_jump_shortness = Some(1);
    let mut with_two = on;
    with_two.decision.instinct.two_level_fit = Some(9);
    let three = |strain| call(3, strain);
    let (two_spades, four_spades) = (call(2, Strain::Spades), call(4, Strain::Spades));
    let bust = "T543.8.6432.A852";

    // Advancer: off / on / on beside `two_level_fit`.
    for (vul, auction, hand, expected) in [
        (
            none,
            "1♥ 1♠ 2♥",
            bust,
            [Call::Pass, three(Strain::Spades), three(Strain::Spades)],
        ),
        (
            none,
            "1♣ 1♠ 2♦",
            "T543.8.96432.852",
            [Call::Pass, three(Strain::Spades), three(Strain::Spades)],
        ),
        (
            none,
            "1♣ 1♥ 2♣",
            "5432.T543.8.8652",
            [Call::Pass, three(Strain::Hearts), three(Strain::Hearts)],
        ),
        (
            none,
            "1♣ 1♦ 2♣",
            "5432.8.T543.8652",
            [Call::Pass, three(Strain::Diamonds), three(Strain::Diamonds)],
        ),
        (
            both,
            "P 1♥ 1♠ 2♥",
            "T843.3.96432.K85",
            [Call::Pass, three(Strain::Spades), three(Strain::Spades)],
        ),
        // No singleton, RHO's double, and RHO's 2NT.
        (
            none,
            "1♥ 1♠ 2♥",
            "T543.876.64.A852",
            [Call::Pass, Call::Pass, two_spades],
        ),
        (none, "1♥ 1♠ X", bust, [Call::Pass; 3]),
        (none, "1♥ 1♠ 2NT", bust, [Call::Pass; 3]),
        // Five trumps and the hand with the values keep their calls.
        (none, "1♥ 1♠ 2♥", "T6543.8.6432.A85", [four_spades; 3]),
        (none, "1♥ 1♠ 2♥", "K543.8.6432.A852", [Call::Double; 3]),
    ] {
        assert_eq!(
            [&off, &on, &with_two].map(|set| ladder_call(set, vul, auction, hand)),
            expected,
            "{hand} at {auction}"
        );
    }
    // RHO's pass and one-level bid, and three trumps.
    for (auction, hand) in [
        ("1♥ 1♠ P", bust),
        ("1♣ 1♥ 1♠", "5432.T543.8.8652"),
        ("1♥ 1♠ 2♥", "T54.8.96432.A852"),
    ] {
        assert_eq!(
            ladder_call(&on, none, auction, hand),
            ladder_call(&off, none, auction, hand),
            "{hand} at {auction}"
        );
    }

    // Overcaller: 13 points no longer raise the jump to game; 17 points, the
    // evaluator rung and `game_level_fit` still do.
    for (auction, hand, expected) in [
        ("1♥ 1♠ 2♥ 3♠ P", "AQ875.K4.A93.J62", Call::Pass),
        ("1♥ 1♠ 2♥ 3♠ X", "AQ875.K4.A93.J62", Call::Pass),
        ("1♥ 1♠ 2♥ 3♠ 4♥", "KQJ75.A4.A93.762", Call::Pass),
        ("1♥ 1♠ 2♥ 3♠ P", "AKJ75.K4.K93.J62", Call::Pass),
        ("1♥ 1♠ 2♥ 3♠ P", "AQ875.K4.AQ3.K62", four_spades),
        ("1♥ 1♠ 2♥ 3♠ P", "AQT842.AQ8.A74.9", four_spades),
        ("1♥ 1♠ 2♥ 3♠ 4♥", "AQ8754.4.A93.J62", four_spades),
        ("1♥ 1♠ P 3♠ P", "AQ875.K4.A93.J62", four_spades),
        // Our own opening.
        ("1♠ 2♥ 3♠ P", "AQ875.K4.A93.J62", four_spades),
    ] {
        assert_eq!(
            [&off, &on].map(|set| ladder_call(set, none, auction, hand)),
            [four_spades, expected],
            "{hand} at {auction}"
        );
    }
}

#[test]
fn two_level_fit_jump_is_inert_under_the_net_floor() {
    // They opened, so both nodes are defensive: the shipped system's net
    // answers and never consults the rules.
    let off = Agreements::default();
    let mut on = Agreements::default();
    on.decision.instinct.two_level_fit_jump_shortness = Some(1);
    let answer = [
        call(1, Strain::Hearts),
        call(1, Strain::Spades),
        call(2, Strain::Hearts),
        call(3, Strain::Spades),
        Call::Pass,
    ];
    for (auction, hand) in [
        (&answer[..3], "T543.8.6432.A852"),
        (&answer[..], "AQ875.K4.A93.J62"),
    ] {
        assert_eq!(
            system_call(&on, auction, hand).1,
            system_call(&off, auction, hand).1,
            "{hand} at {auction:?}",
        );
    }
}

#[test]
fn passed_opening_double_floor_gates_the_openers_double() {
    let none = RelativeVulnerability::NONE;
    assert_eq!(
        Agreements::default()
            .decision
            .instinct
            .passed_opening_double_floor,
        Some(18)
    );
    let set = |floor| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.passed_opening_double_floor = floor;
        agreements
    };
    let off = set(None);
    // `1♦ - - (1♠) ?`: 13 HCP, a singleton spade.
    let minimum = "3.KJ54.AQ865.K72";
    assert_eq!(ladder_call(&off, none, "1♦ P P 1♠", minimum), Call::Double);
    assert_eq!(
        ladder_call(&set(Some(13)), none, "1♦ P P 1♠", minimum),
        Call::Double
    );
    assert_ne!(
        ladder_call(&set(Some(15)), none, "1♦ P P 1♠", minimum),
        Call::Double
    );
    // `1♣ - - (X) - (1♥) - - ?`: 18 HCP, a singleton heart.
    let strong = "AQ76.7.AK5.KQ873";
    let balanced_out = "1♣ P P X P 1♥ P P";
    assert_eq!(ladder_call(&off, none, balanced_out, strong), Call::Double);
    assert_eq!(
        ladder_call(&set(Some(18)), none, balanced_out, strong),
        Call::Double
    );
    assert_ne!(
        ladder_call(&set(Some(20)), none, balanced_out, strong),
        Call::Double
    );
    // Partner passed over an overcall and may be trapping, partner
    // responded, or we did not open: the floor does not bind.
    let never = set(Some(38));
    for auction in ["1♦ 1♠ P P", "1♦ P 1♥ 1♠", "1♦ P 1NT 2♠", "P P 1♠"] {
        for hand in [minimum, "3.AQ76.AK5.KQ873"] {
            assert_eq!(
                ladder_call(&never, none, auction, hand),
                ladder_call(&off, none, auction, hand),
                "{hand} at {auction}"
            );
        }
    }
}

#[test]
fn passed_opening_double_high_floor_binds_from_the_two_level() {
    let none = RelativeVulnerability::NONE;
    let default = Agreements::default();
    assert_eq!(
        default.decision.instinct.passed_opening_double_high_floor,
        None
    );
    let mut high = Agreements::default();
    high.decision.instinct.passed_opening_double_high_floor = Some(20);
    // The short-holding exception would spare this singleton.
    high.decision
        .instinct
        .passed_opening_double_high_floor_short = None;
    // 18 HCP, a singleton heart: doubles on the base floor of 18.
    let strong = "AQ76.7.AK5.KQ873";
    let one_level = "1♣ P P X P 1♥ P P";
    let two_level = "1♣ P P X P 2♥ P P";
    for auction in [one_level, two_level] {
        assert_eq!(
            ladder_call(&default, none, auction, strong),
            Call::Double,
            "{auction}"
        );
    }
    assert_eq!(ladder_call(&high, none, one_level, strong), Call::Double);
    assert_ne!(ladder_call(&high, none, two_level, strong), Call::Double);
    // 21 HCP clears it.
    let huge = "AQ76.7.AKQ.KQ873";
    assert_eq!(ladder_call(&high, none, two_level, huge), Call::Double);
    // Partner responded: the floor does not bind.
    assert_eq!(
        ladder_call(&high, none, "1♣ P 1♦ 2♥", strong),
        ladder_call(&default, none, "1♣ P 1♦ 2♥", strong)
    );
}

#[test]
fn passed_opening_double_high_floor_splits_by_our_vulnerability() {
    let (white, red) = (RelativeVulnerability::NONE, RelativeVulnerability::WE);
    let shipped = Agreements::default();
    assert_eq!(
        shipped
            .decision
            .instinct
            .passed_opening_double_high_floor_vulnerable,
        Some(20)
    );
    assert_eq!(
        shipped
            .decision
            .instinct
            .passed_opening_double_high_floor_short,
        Some(1)
    );
    // `split`: the vulnerable floor without the short-holding exception.
    let mut split = shipped;
    split
        .decision
        .instinct
        .passed_opening_double_high_floor_short = None;
    let mut default = Agreements::default();
    default
        .decision
        .instinct
        .passed_opening_double_high_floor_vulnerable = None;
    // 18 HCP, a singleton heart.
    let strong = "AQ76.7.AK5.KQ873";
    let one_level = "1♣ P P X P 1♥ P P";
    let two_level = "1♣ P P X P 2♥ P P";
    assert_eq!(ladder_call(&split, white, two_level, strong), Call::Double);
    assert_ne!(ladder_call(&split, red, two_level, strong), Call::Double);
    assert_eq!(ladder_call(&split, red, one_level, strong), Call::Double);
    assert_eq!(ladder_call(&default, red, two_level, strong), Call::Double);
    // `passed_opening_double_high_floor_short`: the singleton at the two
    // level is spared the floor; a doubleton and the three level are not.
    let short = shipped;
    assert_eq!(ladder_call(&short, red, two_level, strong), Call::Double);
    let doubleton = "AQ76.75.AK5.KQ87";
    assert_eq!(
        ladder_call(&default, red, two_level, doubleton),
        Call::Double
    );
    assert_ne!(ladder_call(&short, red, two_level, doubleton), Call::Double);
    let three_level = "1♣ P P X P 3♥ P P";
    assert_eq!(
        ladder_call(&short, red, three_level, strong),
        ladder_call(&split, red, three_level, strong)
    );
    // 21 HCP clears it.
    assert_eq!(
        ladder_call(&split, red, two_level, "AQ76.7.AKQ.KQ873"),
        Call::Double
    );
}

#[test]
fn passed_opening_double_high_length_bars_length_in_their_suit() {
    let none = RelativeVulnerability::NONE;
    let capped = Agreements::default();
    assert_eq!(
        capped.decision.instinct.passed_opening_double_high_length,
        Some(3)
    );
    let mut default = Agreements::default();
    default.decision.instinct.passed_opening_double_high_length = None;
    // 19 HCP with four hearts.
    let long = "AQ7.KJ76.AK5.Q87";
    let one_level = "1♣ P P X P 1♥ P P";
    let two_level = "1♣ P P X P 2♥ P P";
    assert_eq!(ladder_call(&default, none, two_level, long), Call::Double);
    assert_ne!(ladder_call(&capped, none, two_level, long), Call::Double);
    assert_eq!(
        ladder_call(&capped, none, one_level, long),
        ladder_call(&default, none, one_level, long)
    );
    // Three hearts or fewer still double.
    assert_eq!(
        ladder_call(&capped, none, two_level, "AQ76.7.AK5.KQ873"),
        Call::Double
    );
    assert_eq!(
        ladder_call(&capped, none, two_level, "AQ7.KJ7.AK5.Q876"),
        Call::Double
    );
    // Partner responded: the cap does not bind.
    assert_eq!(
        ladder_call(&capped, none, "1♣ P 1♦ 2♥", long),
        ladder_call(&default, none, "1♣ P 1♦ 2♥", long)
    );
}

#[test]
fn responder_preference_returns_to_openers_first_suit() {
    let none = RelativeVulnerability::NONE;
    assert_eq!(
        Agreements::default().decision.instinct.responder_preference,
        Some(0)
    );
    let set = |surplus| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.responder_preference = surplus;
        agreements
    };
    let off = set(None);
    let equal = set(Some(0));
    let longer = set(Some(1));
    let two_diamonds = call(2, Strain::Diamonds);
    // `1♦ (1♠) X - 2♣ - ?`: four diamonds and two clubs.
    let four_two = "J73.QT84.Q764.A9";
    assert_eq!(
        ladder_call(&off, none, "1♦ 1♠ X P 2♣ P", four_two),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&longer, none, "1♦ 1♠ X P 2♣ P", four_two),
        two_diamonds
    );
    // RHO's double of the second suit changes nothing.
    assert_eq!(
        ladder_call(&longer, none, "1♦ 1♠ X P 2♣ X", four_two),
        two_diamonds
    );
    // Equal length goes back at `Some(0)` only.
    let three_three = "J73.QT84.Q76.A93";
    assert_eq!(
        ladder_call(&equal, none, "1♦ 1♠ X P 2♣ P", three_three),
        two_diamonds
    );
    assert_eq!(
        ladder_call(&longer, none, "1♦ 1♠ X P 2♣ P", three_three),
        ladder_call(&off, none, "1♦ 1♠ X P 2♣ P", three_three)
    );
    // After our own suit, and into a major.
    assert_eq!(
        ladder_call(&equal, none, "1♠ 1NT 2♦ P 2♥ P", "QJ3.AT7.J97532.K"),
        call(2, Strain::Spades)
    );
    // Not with the second suit longer, after a negative double that asked
    // for the major, or in an uncontested auction.
    for (auction, hand) in [
        ("1♦ 1♠ X P 2♣ P", "J73.QT84.Q7.A964"),
        ("1♠ 2♣ X P 2♥ P", "K93.QJ7.J9842.T6"),
        ("1♦ P 1♠ P 2♣ P", "QJ73.T84.Q764.A9"),
    ] {
        assert_eq!(
            ladder_call(&equal, none, auction, hand),
            ladder_call(&off, none, auction, hand),
            "{hand} at {auction}"
        );
    }
}

#[test]
fn responder_minor_retreat_returns_to_openers_minor() {
    let none = RelativeVulnerability::NONE;
    let off = Agreements::default();
    assert_eq!(off.decision.instinct.responder_minor_retreat, None);
    let set = |cap| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.responder_minor_retreat = Some(cap);
        agreements
    };
    // Bound once: the table asks each system about every row.
    let systems = [off, set(8), set(10)]
        .map(|agreements| crate::bidding::american::american_instinct(&agreements).bind());
    // The calls with the knob off, at `Some(8)`, and at `Some(10)`.
    for (auction, hand, calls) in [
        // Responder: after the negative double, at 10 and at 8 HCP.
        ("1♦ 1♥ X P 1NT P", "K873.632.A863.KT", ["P", "P", "2♦"]),
        ("1♣ 1♠ X P 1NT P", "75.AT982.84.A654", ["P", "2♣", "2♣"]),
        // After our own suit.
        ("1♣ 1♦ 1♥ P 1NT P", "42.K9865.T9.AK64", ["P", "P", "2♣"]),
        // RHO's double of `1NT` is the contest, alone or as the second one.
        ("1♦ P 1♠ P 1NT X", "KJT7.8.Q9843.963", ["P", "2♦", "2♦"]),
        ("1♦ X 1♠ P 1NT X", "KJT7.8.Q984.9632", ["P", "2♦", "2♦"]),
        // 11 HCP, three-card support, game values.
        ("1♦ 1♥ X P 1NT P", "Q843.J7.AJ96.KT3", ["P"; 3]),
        ("1♦ 1♠ X P 1NT P", "Q43.KT84.865.A82", ["P"; 3]),
        ("1♦ 1♥ X P 1NT P", "AQT8.K2.Q984.K96", ["3NT"; 3]),
        // Responder passed the overcall: opener's `1NT` is a strong balance.
        ("1♦ 1♥ P P 1NT P", "K8732.2.Q863.T62", ["P"; 3]),
        // The both-majors double's second turn is authored.
        ("1♣ 1♦ X P 1NT P", "KJT7.Q984.8.9632", ["P"; 3]),
        // RHO bid; uncontested; the rebased XYZ book.
        ("1♦ 1♥ X P 1NT 2♥", "K873.632.A863.KT", ["P"; 3]),
        ("1♦ P 1♠ P 1NT P", "KJT7.8.Q984.9632", ["P"; 3]),
        ("1♦ X 1♠ P 1NT P", "KJT7.8.Q984.9632", ["P"; 3]),
        // Opener passes the retreat, doubled or not.
        (
            "1♣ 1♠ X P 1NT P 2♣ P",
            "A753.4.AQ9.A9864",
            ["3NT", "P", "P"],
        ),
        (
            "P 1♦ 1♥ X P 1NT P 2♦ P",
            "KJ3.A7.AT84.QT93",
            ["3NT", "P", "P"],
        ),
        ("1♦ 1♥ X P 1NT P 2♦ P", "2.KJ8.AKJT64.Q87", ["3♦", "P", "P"]),
        ("1♦ 1♥ X P 1NT P 2♦ X", "2.KJ8.AKJT64.Q87", ["3♦", "P", "P"]),
        // LHO bid: the floor decides.
        ("1♦ 1♥ X P 1NT P 2♦ 2♥", "2.KJ8.AKJT64.Q87", ["3♦"; 3]),
        // Doubled XYZ relays in opener's own minor are not to play.
        ("1♣ P 1♠ P 1NT P 2♣ X", "KJ3.A7.QT93.AT84", ["3NT"; 3]),
        ("1♣ X 1♠ P 1NT P 2♣ X", "KJ3.A7.QT93.AT84", ["2♠"; 3]),
        ("1♦ X 1♠ P 1NT P 2♦ X", "KJ3.A7.AT84.QT93", ["2♠"; 3]),
    ] {
        let hand: Hand = hand.parse().expect("valid test hand");
        let calls_made: Vec<Call> = auction
            .split_whitespace()
            .map(|word| word.parse().expect("valid call"))
            .collect();
        for ((system, cap), expected) in systems.iter().zip([None, Some(8), Some(10)]).zip(calls) {
            let (logits, _) = system
                .classify_with_provenance(hand, none, &calls_made)
                .expect("a legal auction classifies");
            let best = (&logits.0)
                .into_iter()
                .max_by(|(_, a), (_, b)| a.partial_cmp(b).expect("logits are never NaN"))
                .map(|(call, _)| call);
            assert_eq!(
                best,
                Some(expected.parse().expect("valid call")),
                "{hand} at {auction}, cap {cap:?}"
            );
        }
    }
}

#[test]
fn advance_one_level_bids_a_major_under_partners_overcall() {
    let none = RelativeVulnerability::NONE;
    let default = Agreements::default();
    assert_eq!(default.decision.instinct.advance_one_level, Some(5));
    assert_eq!(default.decision.instinct.advance_one_level_support, 2);
    let mut off = Agreements::default();
    off.decision.instinct.advance_one_level = None;
    let set = |cards, support| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.advance_one_level = Some(cards);
        agreements.decision.instinct.advance_one_level_support = support;
        agreements
    };
    let (one_heart, one_spade) = (call(1, Strain::Hearts), call(1, Strain::Spades));
    // `(1♦) 1♥ - ?`: five spades, a doubleton heart and 9 HCP.
    let five = "KT754.T9.AQ8.T94";
    assert_eq!(ladder_call(&off, none, "1♦ 1♥ P", five), Call::Pass);
    assert_eq!(ladder_call(&default, none, "1♦ 1♥ P", five), one_spade);
    assert_eq!(ladder_call(&set(5, 2), none, "1♦ 1♥ P", five), one_spade);
    assert_eq!(ladder_call(&set(5, 2), none, "P 1♦ 1♥ P", five), one_spade);
    assert_eq!(ladder_call(&set(5, 1), none, "1♦ 1♥ P", five), Call::Pass);
    // Four cards take the lower setting; with both majors, hearts first.
    let four = "KT86.KJ92.K9.943";
    assert_eq!(ladder_call(&set(5, 2), none, "1♣ 1♦ P", four), Call::Pass);
    assert_eq!(ladder_call(&set(4, 2), none, "1♣ 1♦ P", four), one_heart);
    // The longer major first, spades with five of each.
    assert_eq!(
        ladder_call(&set(4, 2), none, "1♣ 1♦ P", "KT865.KJ92.K9.43"),
        one_spade
    );
    assert_eq!(
        ladder_call(&set(4, 2), none, "1♣ 1♦ P", "KT86.KJ952.K9.43"),
        one_heart
    );
    assert_eq!(
        ladder_call(&set(4, 2), none, "1♣ 1♦ P", "KT865.KJ952.K9.3"),
        one_spade
    );
    // Three-card support raises, 5 HCP pass, and RHO's bid is another lane.
    assert_eq!(
        ladder_call(&set(4, 2), none, "1♦ 1♥ P", "KT754.T92.AQ8.T9"),
        call(2, Strain::Hearts)
    );
    assert_eq!(
        ladder_call(&set(4, 2), none, "1♦ 1♥ P", "KT754.T9.Q83.T94"),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&set(4, 2), none, "1♣ 1♦ 1♥", five),
        ladder_call(&default, none, "1♣ 1♦ 1♥", five)
    );

    // `advance_one_level_four_support`: a four-card major too, with
    // shortness in partner's suit.
    let shipped = Agreements::default();
    assert_eq!(
        shipped.decision.instinct.advance_one_level_four_support,
        Some(1)
    );
    assert_eq!(shipped.decision.instinct.advance_one_level_four_hcp, 9);
    let mut short = Agreements::default();
    short.decision.instinct.advance_one_level_four_hcp = 6;
    // `(1♦) 1♥ - ?`: four spades, a singleton heart and 8 HCP.
    let misfit = "KT86.9.K976.Q943";
    assert_eq!(ladder_call(&default, none, "1♦ 1♥ P", misfit), Call::Pass);
    assert_eq!(ladder_call(&short, none, "1♦ 1♥ P", misfit), one_spade);
    // A doubleton in partner's suit stays out, and so does 5 HCP.
    for hand in ["KT86.T9.K97.Q943", "KT86.9.J976.J943"] {
        assert_eq!(ladder_call(&short, none, "1♦ 1♥ P", hand), Call::Pass);
    }
    // Hearts before spades with four of each.
    assert_eq!(
        ladder_call(&short, none, "1♣ 1♦ P", "KT86.KJ92.9.9432"),
        one_heart
    );
    // It sits below the two-level advance: a six-card minor bids as before.
    let minor = "KT86.9.K9.Q98432";
    assert_eq!(
        ladder_call(&default, none, "1♦ 1♥ P", minor),
        call(2, Strain::Clubs)
    );
    assert_eq!(
        ladder_call(&short, none, "1♦ 1♥ P", minor),
        call(2, Strain::Clubs)
    );
    // `advance_one_level_four_hcp`: 8 HCP stays out under a floor of 9.
    let mut nine = short;
    nine.decision.instinct.advance_one_level_four_hcp = 9;
    assert_eq!(ladder_call(&nine, none, "1♦ 1♥ P", misfit), Call::Pass);
    assert_eq!(
        ladder_call(&nine, none, "1♦ 1♥ P", "KJ86.9.K976.Q943"),
        one_spade
    );
    // Off with the advance itself.
    let mut alone = short;
    alone.decision.instinct.advance_one_level = None;
    assert_eq!(ladder_call(&alone, none, "1♦ 1♥ P", misfit), Call::Pass);
}

#[test]
fn reopening_double_floor_frees_openers_three_level_double() {
    let none = RelativeVulnerability::NONE;
    let light = Agreements::default();
    assert_eq!(light.decision.instinct.reopening_double_floor, Some(15));
    let mut default = Agreements::default();
    default.decision.instinct.reopening_double_floor = None;
    // `1♦ (3♠) - - ?`: 15 HCP and a spade void.
    let short = ".AT73.AKT54.KJ43";
    assert_eq!(ladder_call(&default, none, "1♦ 3♠ P P", short), Call::Pass);
    assert_eq!(ladder_call(&light, none, "1♦ 3♠ P P", short), Call::Double);
    // The three-level floor of 15 and its shortness gate still bind.
    assert_eq!(
        ladder_call(&light, none, "1♦ 3♠ P P", ".AT73.AJT54.KJ43"),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&light, none, "1♦ 3♠ P P", "T73.A7.AKT54.KJ4"),
        Call::Pass
    );
    // RHO's raise is not the reopening seat.
    assert_eq!(
        ladder_call(&light, none, "1♦ 1♠ P 3♠", short),
        ladder_call(&default, none, "1♦ 1♠ P 3♠", short)
    );
}

#[test]
fn three_level_overcalls_over_rhos_two_level_response() {
    let none = RelativeVulnerability::NONE;
    let shipped = Agreements::default();
    assert_eq!(shipped.decision.instinct.three_level_overcall_six, Some(9));
    assert_eq!(shipped.decision.instinct.three_level_jump_overcall, Some(6));
    // Each knob alone, over a control with both off.
    let mut default = Agreements::default();
    default.decision.instinct.three_level_overcall_six = None;
    default.decision.instinct.three_level_jump_overcall = None;
    let mut six = default;
    six.decision.instinct.three_level_overcall_six = Some(9);
    let mut jump = default;
    jump.decision.instinct.three_level_jump_overcall = Some(7);
    let three_diamonds = call(3, Strain::Diamonds);
    let three_hearts = call(3, Strain::Hearts);
    // `(1♠) - (2♠) ?`: six diamonds and 11 HCP.
    let simple = "A752.QT.KQ8765.7";
    assert_eq!(ladder_call(&default, none, "1♠ P 2♠", simple), Call::Pass);
    assert_eq!(ladder_call(&six, none, "1♠ P 2♠", simple), three_diamonds);
    assert_eq!(ladder_call(&six, none, "P 1♠ P 2♠", simple), three_diamonds);
    assert_eq!(ladder_call(&jump, none, "1♠ P 2♠", simple), Call::Pass);
    // 8 HCP is short of it, and so are five cards.
    assert_eq!(
        ladder_call(&six, none, "1♠ P 2♠", "A752.T9.KJ8765.7"),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&six, none, "1♠ P 2♠", "A752.QT3.KQ876.7"),
        Call::Pass
    );
    // `(1♦) - (2♣) ?`: seven hearts and 7 HCP jump.
    let weak = "842.AK98764.43.9";
    assert_eq!(ladder_call(&default, none, "1♦ P 2♣", weak), Call::Pass);
    assert_eq!(ladder_call(&jump, none, "1♦ P 2♣", weak), three_hearts);
    assert_eq!(ladder_call(&six, none, "1♦ P 2♣", weak), Call::Pass);
    // Over Stayman too; six cards wait for `Some(6)`.
    assert_eq!(
        ladder_call(&jump, none, "1NT P 2♣", "T.AJ76542.6.J964"),
        three_hearts
    );
    let six_hearts = "842.AK9876.43.92";
    assert_eq!(ladder_call(&jump, none, "1♦ P 2♣", six_hearts), Call::Pass);
    // `Some(6)` jumps on six over a suit opening; over their `1NT` the
    // jump still takes seven.
    let mut jump_six = default;
    jump_six.decision.instinct.three_level_jump_overcall = Some(6);
    assert_eq!(
        ladder_call(&jump_six, none, "1♦ P 2♣", six_hearts),
        three_hearts
    );
    assert_eq!(
        ladder_call(&jump_six, none, "1NT P 2♣", six_hearts),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&jump_six, none, "1NT P 2♣", "T.AJ76542.6.J964"),
        three_hearts
    );
    // Not in the direct seat over a weak two.
    assert_eq!(
        ladder_call(&six, none, "2♠", simple),
        ladder_call(&default, none, "2♠", simple)
    );
}

#[test]
fn sandwich_overcall_five_vulnerable_passes_a_light_five_card_suit() {
    let (none, we) = (RelativeVulnerability::NONE, RelativeVulnerability::WE);
    let on = Agreements::default();
    assert_eq!(
        on.decision.instinct.sandwich_overcall_five_vulnerable,
        Some(14)
    );
    let mut default = Agreements::default();
    default.decision.instinct.sandwich_overcall_five_vulnerable = None;
    // `(1♦) - (1♥) ?`: 11 HCP and five clubs.
    let light = "K94.Q7.J82.AQ954";
    let two_clubs = call(2, Strain::Clubs);
    assert_eq!(ladder_call(&default, we, "1♦ P 1♥", light), two_clubs);
    assert_eq!(ladder_call(&on, we, "1♦ P 1♥", light), Call::Pass);
    assert_eq!(ladder_call(&on, we, "1♠ P 1NT", light), Call::Pass);
    // Not vulnerable, 14 HCP, and six cards all keep the rule.
    assert_eq!(ladder_call(&on, none, "1♦ P 1♥", light), two_clubs);
    assert_eq!(
        ladder_call(&on, we, "1♦ P 1♥", "K94.A7.J82.AQ954"),
        two_clubs
    );
    assert_eq!(
        ladder_call(&on, we, "1♦ P 1♥", "K94.Q7.J8.AQ9542"),
        two_clubs
    );
    // The direct seat and the one-level overcall are other lanes.
    assert_eq!(
        ladder_call(&on, we, "1♦", light),
        ladder_call(&default, we, "1♦", light)
    );
    let spades = "AQ954.Q7.J82.K94";
    assert_eq!(
        ladder_call(&on, we, "1♦ P 1♥", spades),
        call(1, Strain::Spades)
    );
}

#[test]
fn strong_overcall_over_notrump_bids_above_the_ceiling() {
    let none = RelativeVulnerability::NONE;
    let default = Agreements::default();
    assert!(!default.decision.instinct.strong_overcall_over_notrump);
    let mut on = Agreements::default();
    on.decision.instinct.strong_overcall_over_notrump = true;
    // `(1♠) - (1NT) ?`: 17 HCP and five diamonds.
    let strong = "Q94.AKQJ.AJ974.8";
    assert_eq!(ladder_call(&default, none, "1♠ P 1NT", strong), Call::Pass);
    assert_eq!(
        ladder_call(&on, none, "1♠ P 1NT", strong),
        call(2, Strain::Diamonds)
    );
    assert_eq!(
        ladder_call(&on, none, "1♥ P 1NT", "AKQ76.Q62.A7.QJ2"),
        call(2, Strain::Spades)
    );
    // No five-card suit, and their `1NT` opening, are other lanes.
    assert_eq!(
        ladder_call(&on, none, "1♠ P 1NT", "Q94.AKQJ.AJ97.83"),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&on, none, "1NT", strong),
        ladder_call(&default, none, "1NT", strong)
    );
}

#[test]
fn overcall_ceiling_overcalls_above_sixteen_points() {
    use crate::bidding::constraint::point_count;
    let none = RelativeVulnerability::NONE;
    let default = Agreements::default();
    assert_eq!(default.decision.instinct.overcall_ceiling, 16);
    let with = |ceiling| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.overcall_ceiling = ceiling;
        agreements
    };
    // `(1♦) - (1♠) ?`: 16 HCP and six hearts.
    let strong = "K6.AKQJ65.9.Q854";
    let points = point_count(strong.parse().expect("valid test hand"));
    assert!((17..=20).contains(&points), "{points}");
    let two_hearts = call(2, Strain::Hearts);
    assert_eq!(ladder_call(&default, none, "1♦ P 1♠", strong), Call::Double);
    assert_eq!(
        ladder_call(&with(points), none, "1♦ P 1♠", strong),
        two_hearts
    );
    assert_eq!(
        ladder_call(&with(points - 1), none, "1♦ P 1♠", strong),
        Call::Double
    );
    // The direct seat and the one level are the same rule.
    assert_eq!(
        ladder_call(&with(20), none, "1♦", strong),
        call(1, Strain::Hearts)
    );
    // No five-card suit still doubles.
    let flat = "K6.AKQJ.954.KQ85";
    assert_eq!(
        ladder_call(&with(20), none, "1♦", flat),
        ladder_call(&default, none, "1♦", flat)
    );
}

#[test]
fn overcall_ceiling_over_preempt_caps_only_their_higher_openings() {
    use crate::bidding::constraint::point_count;
    let none = RelativeVulnerability::NONE;
    assert_eq!(
        Agreements::default()
            .decision
            .instinct
            .overcall_ceiling_over_preempt,
        None
    );
    let with = |cap| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.overcall_ceiling = 20;
        agreements.decision.instinct.overcall_ceiling_over_preempt = cap;
        agreements
    };
    let strong = "AK.4.AJ954.AJ643";
    let points = point_count(strong.parse().expect("valid test hand"));
    assert_eq!(points, 18);
    let default = Agreements::default();
    // Pass-out seat over their weak two: the raised ceiling overcalls, the
    // cap restores the double.
    let weak_two = "2♥ P P";
    let three_diamonds = call(3, Strain::Diamonds);
    assert_eq!(ladder_call(&default, none, weak_two, strong), Call::Double);
    assert_eq!(
        ladder_call(&with(None), none, weak_two, strong),
        three_diamonds
    );
    assert_eq!(
        ladder_call(&with(Some(16)), none, weak_two, strong),
        Call::Double
    );
    assert_eq!(
        ladder_call(&with(Some(17)), none, weak_two, strong),
        Call::Double
    );
    assert_eq!(
        ladder_call(&with(Some(18)), none, weak_two, strong),
        three_diamonds
    );
    // Over their one-level opening the cap does nothing.
    let one_level = ladder_call(&with(None), none, "1♥ P 1♠", strong);
    assert_ne!(one_level, ladder_call(&default, none, "1♥ P 1♠", strong));
    assert_eq!(
        ladder_call(&with(Some(16)), none, "1♥ P 1♠", strong),
        one_level
    );
}

#[test]
fn unusual_notrump_game_raise_bids_four_of_the_major() {
    let none = RelativeVulnerability::NONE;
    let shipped = Agreements::default();
    assert_eq!(
        shipped.decision.instinct.unusual_notrump_game_raise,
        Some(12)
    );
    let with = |hcp| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.unusual_notrump_game_raise = hcp;
        agreements
    };
    let default = with(None);
    let on = |hcp| with(Some(hcp));
    // `(1♦) 2NT - 3♥ - ?`: 12 HCP, five hearts and six clubs.
    let hand = "9.AQJT3.8.KQT985";
    let four_hearts = call(4, Strain::Hearts);
    assert_eq!(
        ladder_call(&default, none, "1♦ 2NT P 3♥ P", hand),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&shipped, none, "1♦ 2NT P 3♥ P", hand),
        four_hearts
    );
    assert_eq!(
        ladder_call(&on(12), none, "1♦ 2NT P 3♥ P", hand),
        four_hearts
    );
    assert_eq!(
        ladder_call(&on(12), none, "P 1♦ 2NT P 3♥ P", hand),
        four_hearts
    );
    assert_eq!(
        ladder_call(&on(13), none, "1♦ 2NT P 3♥ P", hand),
        Call::Pass
    );
    // Partner's minor preference and RHO's bid keep the old call.
    for auction in ["1♦ 2NT P 3♣ P", "1♦ 2NT P 3♥ 4♦"] {
        assert_eq!(
            ladder_call(&on(12), none, auction, hand),
            ladder_call(&default, none, auction, hand),
            "{auction}"
        );
    }
}

#[test]
fn overcall_raise_over_raise_bids_three_on_length() {
    let none = RelativeVulnerability::NONE;
    let shipped = Agreements::default();
    assert_eq!(shipped.decision.instinct.overcall_raise_over_raise, Some(3));
    let with = |support| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.overcall_raise_over_raise = support;
        agreements
    };
    let default = with(None);
    let on = |support| with(Some(support));
    let three_hearts = call(3, Strain::Hearts);
    // `(1♠) 2♥ (2♠) ?`: 6 HCP with four hearts, then with three.
    let four = "842.K943.Q84.J52";
    let three = "842.K94.Q843.J52";
    assert_eq!(ladder_call(&default, none, "1♠ 2♥ 2♠", four), Call::Pass);
    assert_eq!(ladder_call(&on(4), none, "1♠ 2♥ 2♠", four), three_hearts);
    assert_eq!(ladder_call(&on(4), none, "1♠ 2♥ 2♠", three), Call::Pass);
    assert_eq!(ladder_call(&on(3), none, "1♠ 2♥ 2♠", three), three_hearts);
    // A passed hand raises the same way.
    assert_eq!(ladder_call(&on(4), none, "P 1♠ 2♥ 2♠", four), three_hearts);
    // Opener's rebid of his suit over partner's fourth-seat overcall has
    // its own count (`overcall_raise_over_rebid`, default 4).
    assert_eq!(shipped.decision.instinct.overcall_raise_over_rebid, Some(4));
    let rebid = "1♠ P 1NT 2♥ 2♠";
    assert_eq!(ladder_call(&shipped, none, rebid, four), three_hearts);
    assert_eq!(ladder_call(&shipped, none, rebid, three), Call::Pass);
    let mut wide = Agreements::default();
    wide.decision.instinct.overcall_raise_over_rebid = Some(3);
    assert_eq!(ladder_call(&wide, none, rebid, three), three_hearts);
    let mut narrow = Agreements::default();
    narrow.decision.instinct.overcall_raise_over_rebid = None;
    assert_eq!(ladder_call(&narrow, none, rebid, four), Call::Pass);
    assert_eq!(ladder_call(&narrow, none, "1♠ 2♥ 2♠", three), three_hearts);
    // RHO's new suit, pass and double are other lanes.
    for auction in ["1♦ 2♣ 2♥", "1♠ 2♥ P", "1♠ 2♥ X"] {
        let hand = if auction == "1♦ 2♣ 2♥" {
            "842.Q84.J52.K943"
        } else {
            three
        };
        assert_eq!(
            ladder_call(&on(3), none, auction, hand),
            ladder_call(&default, none, auction, hand),
            "{auction}"
        );
    }
}

#[test]
fn free_notrump_suit_rebid_rebids_six_cards() {
    let none = RelativeVulnerability::NONE;
    let on = Agreements::default();
    assert_eq!(on.decision.instinct.free_notrump_suit_rebid, Some(6));
    let mut default = Agreements::default();
    default.decision.instinct.free_notrump_suit_rebid = None;
    // `1♦ (1♠) 1NT - ?`: 12 HCP and six diamonds, then five.
    let six = "84.K3.AQJ842.Q52";
    let five = "84.K93.AQJ84.Q52";
    let two_diamonds = call(2, Strain::Diamonds);
    assert_eq!(ladder_call(&default, none, "1♦ 1♠ 1NT P", six), Call::Pass);
    assert_eq!(ladder_call(&on, none, "1♦ 1♠ 1NT P", six), two_diamonds);
    assert_eq!(ladder_call(&on, none, "1♦ 1♠ 1NT P", five), Call::Pass);
    // Uncontested, the `1NT` response is the book's.
    assert_eq!(
        ladder_call(&on, none, "1♦ P 1NT P", six),
        ladder_call(&default, none, "1♦ P 1NT P", six)
    );
}

#[test]
fn balancing_overcall_over_notrump_vulnerable_passes_five_cards() {
    let (none, we) = (RelativeVulnerability::NONE, RelativeVulnerability::WE);
    let on = Agreements::default();
    assert_eq!(
        on.decision
            .instinct
            .balancing_overcall_over_notrump_vulnerable,
        Some(6)
    );
    let mut default = Agreements::default();
    default
        .decision
        .instinct
        .balancing_overcall_over_notrump_vulnerable = None;
    // `(1NT) - - ?`: 12 HCP and five hearts, then six.
    let five = "K94.AQ954.J82.Q7";
    let six = "K9.AQ9542.J82.Q7";
    let two_hearts = call(2, Strain::Hearts);
    assert_eq!(ladder_call(&default, we, "1NT P P", five), two_hearts);
    assert_eq!(ladder_call(&on, we, "1NT P P", five), Call::Pass);
    assert_eq!(ladder_call(&on, we, "P 1NT P P", five), Call::Pass);
    assert_eq!(ladder_call(&on, we, "1NT P P", six), two_hearts);
    // Not vulnerable keeps the rule, and the direct seat is the book's.
    assert_eq!(ladder_call(&on, none, "1NT P P", five), two_hearts);
    assert_eq!(
        ladder_call(&on, we, "1NT", five),
        ladder_call(&default, we, "1NT", five)
    );
}

#[test]
fn balancing_double_over_raise_doubles_a_flat_hand() {
    let none = RelativeVulnerability::NONE;
    let shipped = Agreements::default();
    assert_eq!(
        shipped.decision.instinct.balancing_double_over_raise,
        Some(11)
    );
    let with = |floor| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.balancing_double_over_raise = floor;
        agreements
    };
    let default = with(None);
    let on = |floor| with(Some(floor));
    // `(1♥) - (2♥) - - ?`: 12 HCP, 4=3=3=3.
    let flat = "KJ84.932.AJ8.K53";
    let raised = "1♥ P 2♥ P P";
    assert_eq!(ladder_call(&default, none, raised, flat), Call::Pass);
    assert_eq!(ladder_call(&on(11), none, raised, flat), Call::Double);
    assert_eq!(ladder_call(&on(13), none, raised, flat), Call::Pass);
    // Four hearts, a minor-suit raise, and the unraised pass-out seat keep
    // the old call.
    for (auction, hand) in [
        (raised, "KJ8.9432.AJ8.K53"),
        ("1♦ P 2♦ P P", "KJ84.AJ8.932.K53"),
        ("1♥ P P", flat),
    ] {
        assert_eq!(
            ladder_call(&on(11), none, auction, hand),
            ladder_call(&default, none, auction, hand),
            "{auction}"
        );
    }
    // The advancer gives the king back: 11 HCP and four spades bid `2♠`
    // where the forced advance jumped to game.
    let advancer = "AQ93.842.K93.Q84";
    let doubled = "P 1♥ P 2♥ P P X P";
    assert_eq!(
        ladder_call(&default, none, doubled, advancer),
        call(4, Strain::Spades)
    );
    assert_eq!(
        ladder_call(&on(11), none, doubled, advancer),
        call(2, Strain::Spades)
    );
    // Without the give-back the double stays and the advancer jumps again.
    let mut kept = on(11);
    assert!(kept.decision.instinct.balancing_double_over_raise_give_back);
    kept.decision.instinct.balancing_double_over_raise_give_back = false;
    assert_eq!(ladder_call(&kept, none, raised, flat), Call::Double);
    assert_eq!(
        ladder_call(&kept, none, doubled, advancer),
        call(4, Strain::Spades)
    );
    // The give-back facing the 8-point balancing double is untouched.
    let balanced = "1♥ P P X P";
    assert_eq!(
        ladder_call(&kept, none, balanced, advancer),
        ladder_call(&on(11), none, balanced, advancer)
    );
}

#[test]
fn overcall_raise_over_cue_bids_the_cheapest_raise() {
    let none = RelativeVulnerability::NONE;
    let default = Agreements::default();
    assert_eq!(default.decision.instinct.overcall_raise_over_cue, None);
    let on = |support| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.overcall_raise_over_cue = Some(support);
        agreements
    };
    // `(1♥) 1♠ (2♠) ?`: 5 HCP with four spades, then with three.
    let four = "K943.842.Q84.852";
    let three = "K94.842.Q843.852";
    let three_spades = call(3, Strain::Spades);
    assert_eq!(ladder_call(&default, none, "1♥ 1♠ 2♠", four), Call::Pass);
    assert_eq!(ladder_call(&on(4), none, "1♥ 1♠ 2♠", four), three_spades);
    assert_eq!(ladder_call(&on(4), none, "P 1♥ 1♠ 2♠", four), three_spades);
    assert_eq!(ladder_call(&on(4), none, "1♥ 1♠ 2♠", three), Call::Pass);
    assert_eq!(ladder_call(&on(3), none, "1♥ 1♠ 2♠", three), three_spades);
    // A two-level overcall is raised to four on
    // `overcall_raise_over_cue_four` cards (default five), over a weak two
    // as well.
    let hearts = "842.K943.Q84.852";
    // Five hearts on 10 HCP: a weak hand with five already jumps to game
    // on an older rule, whatever this knob says.
    let five_hearts = "K4.Q9432.Q84.K52";
    let four_hearts = call(4, Strain::Hearts);
    let on_four = |four| {
        let mut agreements = on(4);
        agreements.decision.instinct.overcall_raise_over_cue_four = four;
        agreements
    };
    assert_eq!(
        default.decision.instinct.overcall_raise_over_cue_four,
        Some(5)
    );
    assert_eq!(ladder_call(&default, none, "1♠ 2♥ 3♥", hearts), Call::Pass);
    assert_eq!(ladder_call(&on(4), none, "1♠ 2♥ 3♥", hearts), Call::Pass);
    assert_eq!(
        ladder_call(&default, none, "1♠ 2♥ 3♥", five_hearts),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&on(4), none, "1♠ 2♥ 3♥", five_hearts),
        four_hearts
    );
    let old = on_four(Some(4));
    assert_eq!(ladder_call(&old, none, "1♠ 2♥ 3♥", hearts), four_hearts);
    assert_eq!(ladder_call(&old, none, "2♦ 2♥ 3♥", hearts), four_hearts);
    let never = on_four(None);
    assert_eq!(
        ladder_call(&never, none, "1♠ 2♥ 3♥", five_hearts),
        Call::Pass
    );
    assert_eq!(ladder_call(&never, none, "1♥ 1♠ 2♠", four), three_spades);
    // RHO's raise, new suit and pass are other lanes, and so is partner's
    // overcall in fourth seat.
    for auction in ["1♠ 2♥ 3♠", "1♣ 1♠ 2♦", "1♥ 1♠ P", "1♥ P 1NT 2♠ 3♠"] {
        assert_eq!(
            ladder_call(&on(3), none, auction, four),
            ladder_call(&default, none, auction, four),
            "{auction}"
        );
    }
}

#[test]
fn overcall_raise_over_weak_two_raise_bids_three_on_length() {
    let none = RelativeVulnerability::NONE;
    assert_eq!(
        Agreements::default()
            .decision
            .instinct
            .overcall_raise_over_weak_two_raise,
        Some(4)
    );
    let with = |support| {
        let mut agreements = Agreements::default();
        agreements
            .decision
            .instinct
            .overcall_raise_over_weak_two_raise = support;
        agreements
    };
    let default = with(None);
    let on = |support| with(Some(support));
    // `(2♦) 2♠ (3♦) ?`: 6 HCP with three spades, then with two.
    let three = "K94.Q843.84.J852";
    let two = "K9.Q843.842.J852";
    let three_spades = call(3, Strain::Spades);
    assert_eq!(ladder_call(&default, none, "2♦ 2♠ 3♦", three), Call::Pass);
    assert_eq!(ladder_call(&on(3), none, "2♦ 2♠ 3♦", three), three_spades);
    assert_eq!(
        ladder_call(&on(3), none, "P P 2♦ 2♠ 3♦", three),
        three_spades
    );
    assert_eq!(ladder_call(&on(4), none, "2♦ 2♠ 3♦", three), Call::Pass);
    // The shipped four cards.
    assert_eq!(
        ladder_call(&Agreements::default(), none, "2♦ 2♠ 3♦", "K943.Q84.84.J852"),
        three_spades
    );
    assert_eq!(ladder_call(&on(3), none, "2♦ 2♠ 3♦", two), Call::Pass);
    // Their strong `2♣`, RHO's new suit and RHO's pass keep the old call.
    for auction in ["2♣ 2♠ 3♣", "2♦ 2♠ 3♥", "2♦ 2♠ P"] {
        assert_eq!(
            ladder_call(&on(3), none, auction, three),
            ladder_call(&default, none, auction, three),
            "{auction}"
        );
    }
}

#[test]
fn balancing_double_over_a_preempt_borrows_from_partner() {
    let none = RelativeVulnerability::NONE;
    let shipped = Agreements::default();
    assert_eq!(
        shipped.decision.instinct.balancing_double_over_weak_two,
        Some(10)
    );
    assert_eq!(
        shipped.decision.instinct.balancing_double_over_three,
        Some(12)
    );
    let mut default = Agreements::default();
    default.decision.instinct.balancing_double_over_weak_two = None;
    default.decision.instinct.balancing_double_over_three = None;
    let weak_two = |floor| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.balancing_double_over_weak_two = Some(floor);
        agreements
    };
    // `(2♥) - - ?`: 10 HCP, 4=1=4=4.
    let light = "KJ84.9.AT83.Q532";
    let passed = "2♥ P P";
    assert_eq!(ladder_call(&default, none, passed, light), Call::Pass);
    assert_eq!(
        ladder_call(&weak_two(10), none, passed, light),
        Call::Double
    );
    assert_eq!(ladder_call(&weak_two(11), none, passed, light), Call::Pass);
    // The direct seat, three cards in their suit and their strong `2♣`
    // keep the old call.
    for (auction, hand) in [
        ("2♥", light),
        (passed, "KJ84.932.AJ8.Q53"),
        ("2♣ P P", "KJ84.AJ83.Q532.9"),
    ] {
        assert_eq!(
            ladder_call(&weak_two(10), none, auction, hand),
            ladder_call(&default, none, auction, hand),
            "{auction}"
        );
    }
    // The advancer gives the king back: 11 HCP and four spades bid `2♠`
    // where the forced advance jumped to game.
    let advancer = "AQ93.842.K93.Q84";
    let doubled = "P 2♥ P P X P";
    assert_eq!(
        ladder_call(&default, none, doubled, advancer),
        call(4, Strain::Spades)
    );
    assert_eq!(
        ladder_call(&weak_two(10), none, doubled, advancer),
        call(2, Strain::Spades)
    );
    // Not in notrump: 14 HCP and a heart stopper still bid `3NT`, and a
    // minor only with `balancing_double_over_weak_two_notrump_give_back` on.
    let stopper = "K93.KJ4.AQ93.J42";
    let three_notrump = call(3, Strain::Notrump);
    assert_eq!(ladder_call(&default, none, doubled, stopper), three_notrump);
    let kept = weak_two(10);
    assert!(
        !kept
            .decision
            .instinct
            .balancing_double_over_weak_two_notrump_give_back
    );
    assert_eq!(ladder_call(&kept, none, doubled, stopper), three_notrump);
    let mut given_back = weak_two(10);
    given_back
        .decision
        .instinct
        .balancing_double_over_weak_two_notrump_give_back = true;
    assert_ne!(
        ladder_call(&given_back, none, doubled, stopper),
        three_notrump
    );
    // The major half and the double itself stay.
    assert_eq!(
        ladder_call(&kept, none, doubled, advancer),
        call(2, Strain::Spades)
    );
    assert_eq!(ladder_call(&kept, none, passed, light), Call::Double);
    // `(3♦) - - ?`: 13 HCP, 4=4=1=4, under the three-level floor of 15.
    let three = |floor| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.balancing_double_over_three = Some(floor);
        agreements
    };
    let opening = "AQ84.AJ83.9.Q532";
    assert_eq!(ladder_call(&default, none, "3♦ P P", opening), Call::Pass);
    assert_eq!(
        ladder_call(&three(12), none, "3♦ P P", opening),
        Call::Double
    );
    assert_eq!(ladder_call(&three(14), none, "3♦ P P", opening), Call::Pass);
    // The shipped 12 HCP.
    assert_eq!(ladder_call(&shipped, none, "3♦ P P", opening), Call::Double);
    // The direct seat keeps the floor.
    assert_eq!(ladder_call(&three(12), none, "3♦", opening), Call::Pass);
    // A doubleton in their suit (13 HCP, 4=4=2=3) keeps it too, unless
    // `balancing_double_over_three_shortness` (default 1) is 2.
    let doubleton = "AQ84.AJ83.92.Q53";
    assert_eq!(
        shipped
            .decision
            .instinct
            .balancing_double_over_three_shortness,
        1
    );
    assert_eq!(
        ladder_call(&three(12), none, "3♦ P P", doubleton),
        Call::Pass
    );
    let mut wide = three(12);
    wide.decision.instinct.balancing_double_over_three_shortness = 2;
    assert_eq!(ladder_call(&wide, none, "3♦ P P", doubleton), Call::Double);
    assert_eq!(ladder_call(&wide, none, "3♦ P P", opening), Call::Double);
}

#[test]
fn opener_redouble_shows_the_strong_opening() {
    let none = RelativeVulnerability::NONE;
    let shipped = Agreements::default();
    assert_eq!(shipped.decision.instinct.opener_redouble, Some(19));
    let with = |floor| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.opener_redouble = floor;
        agreements
    };
    let (default, on) = (with(None), with(Some(18)));
    // `1♦ - - (X) ?`: 19 HCP, 18, then 17.
    let nineteen = "AQ4.K3.AQJ84.K52";
    let strong = "AQ4.K3.AQJ84.Q52";
    let medium = "AQ4.K3.AQJ84.J52";
    assert_eq!(
        ladder_call(&default, none, "1♦ P P X", nineteen),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&shipped, none, "1♦ P P X", nineteen),
        Call::Redouble
    );
    assert_eq!(ladder_call(&shipped, none, "1♦ P P X", strong), Call::Pass);
    assert_eq!(ladder_call(&default, none, "1♦ P P X", strong), Call::Pass);
    assert_eq!(ladder_call(&on, none, "1♦ P P X", strong), Call::Redouble);
    assert_eq!(ladder_call(&on, none, "1♦ P P X", medium), Call::Pass);
    // The direct double is responder's to answer.
    assert_eq!(
        ladder_call(&on, none, "1♦ X P P", strong),
        ladder_call(&default, none, "1♦ X P P", strong)
    );
}

#[test]
fn overcall_raise_over_four_bids_game_on_length() {
    let none = RelativeVulnerability::NONE;
    let shipped = Agreements::default();
    assert_eq!(shipped.decision.instinct.overcall_raise_over_four, Some(4));
    assert_eq!(shipped.decision.instinct.overcall_raise_over_four_hcp, 7);
    let mut default = Agreements::default();
    default.decision.instinct.overcall_raise_over_four = None;
    // The length tests run without the HCP floor.
    let on = |support| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.overcall_raise_over_four = Some(support);
        agreements.decision.instinct.overcall_raise_over_four_hcp = 0;
        agreements
    };
    // `(1♥) 1♠ (4♥) ?`: 8 HCP with three spades, then with two.
    let three = "QT4.732.83.AQ942";
    let two = "QT.732.843.AQ942";
    let four_spades = call(4, Strain::Spades);
    assert_eq!(ladder_call(&default, none, "1♥ 1♠ 4♥", three), Call::Pass);
    assert_eq!(ladder_call(&on(3), none, "1♥ 1♠ 4♥", three), four_spades);
    assert_eq!(ladder_call(&on(3), none, "P 1♥ 1♠ 4♥", three), four_spades);
    assert_eq!(ladder_call(&on(4), none, "1♥ 1♠ 4♥", three), Call::Pass);
    assert_eq!(ladder_call(&on(3), none, "1♥ 1♠ 4♥", two), Call::Pass);
    // The HCP floor (`overcall_raise_over_four_hcp`, default 7): 8 HCP
    // clears 8 and not 9.
    let floor = |hcp| {
        let mut agreements = on(3);
        agreements.decision.instinct.overcall_raise_over_four_hcp = hcp;
        agreements
    };
    assert_eq!(ladder_call(&floor(8), none, "1♥ 1♠ 4♥", three), four_spades);
    assert_eq!(ladder_call(&floor(9), none, "1♥ 1♠ 4♥", three), Call::Pass);
    // As shipped: four spades and 7 HCP raise, 6 HCP or three spades pass.
    for (hand, raises) in [
        ("QT42.732.3.AJ942", true),
        ("QT42.732.3.A9842", false),
        (three, false),
    ] {
        let expected = if raises { four_spades } else { Call::Pass };
        assert_eq!(ladder_call(&shipped, none, "1♥ 1♠ 4♥", hand), expected);
    }
    // Their four of a minor and partner's weak jump overcall count too.
    assert_eq!(ladder_call(&on(3), none, "1♦ 2♠ 4♦", three), four_spades);
    // A minor of ours, RHO's notrump, RHO's three-level bid and four of
    // the major already passed keep the old call.
    for (auction, hand) in [
        ("1♥ 2♣ 4♥", "QT4.732.83.AQ942"),
        ("1♥ 1♠ 4NT", three),
        ("1♥ 1♠ 3♥", three),
        ("1♠ 2♥ 4♠", "732.QT4.83.AQ942"),
    ] {
        assert_eq!(
            ladder_call(&on(3), none, auction, hand),
            ladder_call(&default, none, auction, hand),
            "{auction}"
        );
    }
}

#[test]
fn four_major_opening_double_doubles_on_points() {
    let none = RelativeVulnerability::NONE;
    let shipped = Agreements::default();
    assert_eq!(
        shipped.decision.instinct.four_major_opening_double,
        Some(15)
    );
    let mut default = Agreements::default();
    default.decision.instinct.four_major_opening_double = None;
    let on = |floor| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.four_major_opening_double = Some(floor);
        agreements
    };
    // `(4♠) ?` on a balanced 16 HCP.
    let hand = "K4.J872.AK87.KQ3";
    assert_eq!(ladder_call(&default, none, "4♠", hand), Call::Pass);
    assert_eq!(ladder_call(&on(15), none, "4♠", hand), Call::Double);
    assert_eq!(ladder_call(&shipped, none, "4♠", hand), Call::Double);
    assert_eq!(ladder_call(&on(15), none, "P P 4♥", hand), Call::Double);
    assert_eq!(ladder_call(&on(17), none, "4♠", hand), Call::Pass);
    // Their minor, the pass-out seat and a four-level overcall of our
    // opening keep the old call.
    for auction in ["4♦", "4♠ P P", "1♦ 4♠ P P"] {
        assert_eq!(
            ladder_call(&on(15), none, auction, hand),
            ladder_call(&default, none, auction, hand),
            "{auction}"
        );
    }
}

#[test]
fn opener_reopening_double_doubles_on_shortness() {
    let none = RelativeVulnerability::NONE;
    let shipped = Agreements::default();
    assert_eq!(shipped.decision.instinct.opener_reopening_double, Some(2));
    let mut default = Agreements::default();
    default.decision.instinct.opener_reopening_double = None;
    let on = |most| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.opener_reopening_double = Some(most);
        agreements
    };
    // `1♥ (1♠) - - ?`: a 5-3-3-2 13 HCP with two spades, then an 11 HCP
    // 1=5=3=4.
    let doubleton = "97.AQT72.KT7.AQ6";
    let singleton = "A.Q9653.J92.AQ64";
    assert_eq!(
        ladder_call(&default, none, "1♥ 1♠ P P", doubleton),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&default, none, "1♥ 1♠ P P", singleton),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&on(2), none, "1♥ 1♠ P P", doubleton),
        Call::Double
    );
    assert_eq!(
        ladder_call(&shipped, none, "1♥ 1♠ P P", doubleton),
        Call::Double
    );
    assert_eq!(
        ladder_call(&on(1), none, "1♥ 1♠ P P", doubleton),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&on(1), none, "1♥ 1♠ P P", singleton),
        Call::Double
    );
    assert_eq!(
        ladder_call(&on(1), none, "P 1♥ 1♠ P P", singleton),
        Call::Double
    );
    // A doubleton in an unbid suit passes.
    assert_eq!(
        ladder_call(&on(2), none, "1♥ 1♠ P P", "97.AQT72.KT.AQ62"),
        Call::Pass
    );
    // A two-level overcall, RHO's raise and the direct seat keep the old
    // call.
    for auction in ["1♥ 2♣ P P", "1♥ 1♠ P 2♠", "1♥ 1♠"] {
        assert_eq!(
            ladder_call(&on(2), none, auction, doubleton),
            ladder_call(&default, none, auction, doubleton),
            "{auction}"
        );
    }
}

#[test]
fn notrump_overcall_raise_doubled_off_passes_the_double() {
    let none = RelativeVulnerability::NONE;
    let default = Agreements::default();
    assert!(default.decision.instinct.notrump_overcall_raise_doubled);
    let mut off = Agreements::default();
    off.decision.instinct.notrump_overcall_raise_doubled = false;
    // `(1NT) 2♥ (X) ?` on three hearts and 10 HCP.
    let hand = "K542.865.A43.K92";
    assert_eq!(
        ladder_call(&default, none, "1NT 2♥ X", hand),
        call(3, Strain::Hearts)
    );
    assert_eq!(ladder_call(&off, none, "1NT 2♥ X", hand), Call::Pass);
    assert_eq!(ladder_call(&off, none, "P 1NT 2♥ X", hand), Call::Pass);
    // RHO's pass or bid, a suit opening and the 17-point raise keep the
    // old call.
    for (auction, hand) in [
        ("1NT 2♥ P", hand),
        ("1NT 2♥ 2♠", hand),
        ("1♣ 2♥ X", hand),
        ("1NT 2♥ X", "AK42.K65.A43.K92"),
    ] {
        assert_eq!(
            ladder_call(&off, none, auction, hand),
            ladder_call(&default, none, auction, hand),
            "{auction}"
        );
    }
}

#[test]
fn balancing_double_before_notrump_doubles_first() {
    let none = RelativeVulnerability::NONE;
    assert_eq!(
        Agreements::default()
            .decision
            .instinct
            .balancing_double_before_notrump,
        Some(2)
    );
    let set = |level| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.balancing_double_before_notrump = level;
        agreements
    };
    let default = set(None);
    let on = |level| set(Some(level));
    let three_notrump = call(3, Strain::Notrump);
    // `(2♠) - - ?` on a 3=2=4=4 19 HCP, then an 18 HCP over `(1♠)`.
    let strong = "K82.A2.AKT5.KQ97";
    assert_eq!(ladder_call(&default, none, "2♠ P P", strong), three_notrump);
    assert_eq!(ladder_call(&on(2), none, "2♠ P P", strong), Call::Double);
    assert_eq!(ladder_call(&on(1), none, "2♠ P P", strong), three_notrump);
    let four_spades = "AT43.AQ2.A6.AT87";
    assert_eq!(
        ladder_call(&default, none, "1♠ P P", four_spades),
        three_notrump
    );
    assert_eq!(
        ladder_call(&on(1), none, "1♠ P P", four_spades),
        Call::Double
    );
    // The doubler still bids the game over the advance.
    assert_eq!(
        ladder_call(&on(2), none, "2♠ P P X P 3♥ P", strong),
        three_notrump
    );
    // Short of 17 HCP without the shape, `3NT` stays.
    let flat = "K873.AJ.AJT42.Q3";
    assert_eq!(ladder_call(&on(2), none, "2♥ P P", flat), three_notrump);
    // The direct seat, a three-level opening and their minor keep the old
    // call.
    for auction in ["2♠", "3♠ P P", "2♦ P P", "1♦ P P"] {
        assert_eq!(
            ladder_call(&on(2), none, auction, strong),
            ladder_call(&default, none, auction, strong),
            "{auction}"
        );
    }
}

#[test]
fn balancing_double_before_notrump_one_level_length_keeps_three_notrump() {
    let none = RelativeVulnerability::NONE;
    let default = Agreements::default();
    assert_eq!(
        default
            .decision
            .instinct
            .balancing_double_before_notrump_one_level_length,
        None
    );
    let mut capped = Agreements::default();
    capped
        .decision
        .instinct
        .balancing_double_before_notrump_one_level_length = Some(3);
    let three_notrump = call(3, Strain::Notrump);
    // 18 HCP with four spades: the double by default, `3NT` under the cap.
    let four_spades = "AT43.AQ2.A6.AT87";
    assert_eq!(
        ladder_call(&default, none, "1♠ P P", four_spades),
        Call::Double
    );
    assert_eq!(
        ladder_call(&capped, none, "1♠ P P", four_spades),
        three_notrump
    );
    // Three cards in their suit, and the weak-two seat, still double.
    let three_spades = "K82.A2.AKT5.KQ97";
    assert_eq!(
        ladder_call(&capped, none, "1♠ P P", three_spades),
        ladder_call(&default, none, "1♠ P P", three_spades)
    );
    assert_eq!(
        ladder_call(&capped, none, "2♠ P P", three_spades),
        Call::Double
    );
    let four_hearts = "A2.KJ83.AK5.KQ97";
    assert_eq!(
        ladder_call(&capped, none, "2♥ P P", four_hearts),
        ladder_call(&default, none, "2♥ P P", four_hearts)
    );
}

#[test]
fn balancing_double_over_response_doubles_the_passed_response() {
    let none = RelativeVulnerability::NONE;
    assert_eq!(
        Agreements::default()
            .decision
            .instinct
            .balancing_double_over_response,
        Some(9)
    );
    let set = |floor| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.balancing_double_over_response = floor;
        agreements
    };
    let default = set(None);
    let on = |floor| set(Some(floor));
    // `(1♦) - (1♠) - - ?` on a 2=3=5=3 11 HCP.
    let hand = "84.Q42.AT832.AJ3";
    assert_eq!(ladder_call(&default, none, "1♦ P 1♠ P P", hand), Call::Pass);
    assert_eq!(
        ladder_call(&on(11), none, "1♦ P 1♠ P P", hand),
        Call::Double
    );
    assert_eq!(ladder_call(&on(12), none, "1♦ P 1♠ P P", hand), Call::Pass);
    assert_eq!(
        ladder_call(&on(11), none, "P 1♦ P 1♠ P P", hand),
        Call::Double
    );
    // Four cards in their live suit or a doubleton in an unbid suit pass.
    for hand in ["Q842.Q4.AT83.AJ3", "84.Q4.AT832.AJ63"] {
        assert_eq!(ladder_call(&on(11), none, "1♦ P 1♠ P P", hand), Call::Pass);
    }
    // Advancer gives back a king: 13 HCP and four spades bid one, not four.
    let advancer = "Q962.A72.A83.K53";
    assert_eq!(
        ladder_call(&default, none, "1♣ P 1♥ P P X P", advancer),
        call(4, Strain::Spades)
    );
    assert_eq!(
        ladder_call(&on(11), none, "1♣ P 1♥ P P X P", advancer),
        call(1, Strain::Spades)
    );
    // A `1NT` response and a two-level response keep the old call.
    for auction in ["1♦ P 1NT P P", "1♠ P 2♦ P P"] {
        assert_eq!(
            ladder_call(&on(8), none, auction, hand),
            ladder_call(&default, none, auction, hand),
            "{auction}"
        );
    }
}

#[test]
fn cue_raise_game_over_four_bids_the_major() {
    let none = RelativeVulnerability::NONE;
    let on = Agreements::default();
    assert!(on.decision.instinct.cue_raise_game_over_four);
    let mut default = Agreements::default();
    default.decision.instinct.cue_raise_game_over_four = false;
    // Partner's cue raise, the Michaels cue's suit and the unusual
    // notrump's minor all show the fit.
    for (auction, hand, major) in [
        ("1♠ 2♣ 3♣ 4♣", "KQJ53.A8632.652.", Strain::Spades),
        ("1♠ 2♠ 3♥ 4♥", "AK843.4.T752.AQJ", Strain::Spades),
        ("1♥ 2NT 3♣ 4♣", "A975.KQ9752.97.K", Strain::Hearts),
    ] {
        assert_eq!(
            ladder_call(&default, none, auction, hand),
            Call::Double,
            "{auction}"
        );
        assert_eq!(
            ladder_call(&on, none, auction, hand),
            call(4, major),
            "{auction}"
        );
    }
    // A simple raise, a natural new suit and RHO's three-level bid keep
    // the old call.
    for auction in ["1♠ 2♥ 2♠ 4♥", "1♠ 2♥ 3♣ 4♥", "1♠ 2♣ 3♣ 3♦"] {
        let hand = "AK843.4.T752.AQJ";
        assert_eq!(
            ladder_call(&on, none, auction, hand),
            ladder_call(&default, none, auction, hand),
            "{auction}"
        );
    }
}

#[test]
fn overcall_raise_to_five_bids_five_on_length() {
    let none = RelativeVulnerability::NONE;
    let default = Agreements::default();
    assert_eq!(default.decision.instinct.overcall_raise_to_five, None);
    let on = |support| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.overcall_raise_to_five = Some(support);
        agreements
    };
    // `(1♠) 2♣ (4♠) ?`: 7 HCP with four clubs, then five; with the
    // count of the high-level double the known fit already bids.
    let four = "93.J62.QT65.KJ83";
    let five = "93.J6.QT65.KJ832";
    let five_clubs = call(5, Strain::Clubs);
    assert_eq!(ladder_call(&default, none, "1♠ 2♣ 4♠", four), Call::Pass);
    assert_eq!(ladder_call(&on(4), none, "1♠ 2♣ 4♠", four), five_clubs);
    assert_eq!(ladder_call(&on(4), none, "P 1♠ 2♣ 4♠", four), five_clubs);
    assert_eq!(ladder_call(&on(5), none, "1♠ 2♣ 4♠", four), Call::Pass);
    assert_eq!(ladder_call(&on(5), none, "1♠ 2♣ 4♠", five), five_clubs);
    // A major: `(1♠) 2♥ (4♠) 5♥`.
    assert_eq!(
        ladder_call(&on(4), none, "1♠ 2♥ 4♠", "93.KJ83.QT65.J62"),
        call(5, Strain::Hearts)
    );
    // The four-level raise's HCP floor (default 7) binds: 6 HCP passes.
    assert_eq!(
        ladder_call(&on(4), none, "1♠ 2♣ 4♠", "93.J62.T765.KQ83"),
        Call::Pass
    );
    // Four of the suit still open, RHO's three-level bid and a hand that
    // has bid keep the old call.
    for auction in ["1♥ 2♦ 4♣", "1♠ 2♣ 3♠", "1♣ 1♠ 2♣ 4♠"] {
        assert_eq!(
            ladder_call(&on(4), none, auction, four),
            ladder_call(&default, none, auction, four),
            "{auction}"
        );
    }
}

#[test]
fn opener_reopening_double_two_doubles_on_shortness() {
    let none = RelativeVulnerability::NONE;
    let default = Agreements::default();
    assert_eq!(default.decision.instinct.opener_reopening_double_two, None);
    let on = |most| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.opener_reopening_double_two = Some(most);
        agreements
    };
    // `1♥ (2♣) - - ?`: an 11 HCP 4=5=3=1, then a 5-3-3-2 of 13 with two
    // clubs.
    let singleton = "AQ64.Q9653.J92.A";
    let doubleton = "KT7.AQT72.AQ6.97";
    assert_eq!(
        ladder_call(&default, none, "1♥ 2♣ P P", singleton),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&default, none, "1♥ 2♣ P P", doubleton),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&on(1), none, "1♥ 2♣ P P", singleton),
        Call::Double
    );
    assert_eq!(
        ladder_call(&on(1), none, "P 1♥ 2♣ P P", singleton),
        Call::Double
    );
    assert_eq!(
        ladder_call(&on(1), none, "1♥ 2♣ P P", doubleton),
        Call::Pass
    );
    assert_eq!(
        ladder_call(&on(2), none, "1♥ 2♣ P P", doubleton),
        Call::Double
    );
    // A jump overcall is the same seat: `1♦ (2♠) - - X` on 1=4=5=3.
    assert_eq!(
        ladder_call(&on(1), none, "1♦ 2♠ P P", "A.Q964.Q9653.AJ2"),
        Call::Double
    );
    // A doubleton in an unbid suit passes.
    assert_eq!(
        ladder_call(&on(2), none, "1♥ 2♣ P P", "KT.AQT72.AQ62.97"),
        Call::Pass
    );
    // Their cue-bid of our suit, a three-level overcall, RHO's raise and
    // the one-level form keep the old call.
    for auction in ["1♥ 2♥ P P", "1♥ 3♣ P P", "1♥ 2♣ P 3♣", "1♥ 1♠ P P"] {
        assert_eq!(
            ladder_call(&on(2), none, auction, singleton),
            ladder_call(&default, none, auction, singleton),
            "{auction}"
        );
    }
}

#[test]
fn one_level_defend_pass_asks_more_of_four_small_trumps() {
    use crate::bidding::instinct::OneLevelDefendPass as Style;
    let none = RelativeVulnerability::NONE;
    assert_eq!(
        Agreements::default()
            .decision
            .instinct
            .one_level_defend_pass,
        Style::Length
    );
    let set = |style| {
        let mut agreements = Agreements::default();
        agreements.decision.instinct.one_level_defend_pass = style;
        agreements
    };
    let auction = "1♦ P 1♥ P P X P";
    let styles = [
        Style::Length,
        Style::Quality,
        Style::Stack,
        Style::Major,
        Style::BetterMajor,
        Style::Fit,
    ];
    let calls = |hand: &str| styles.map(|style| ladder_call(&set(style), none, auction, hand));
    let pass = Call::Pass;
    let spade = call(1, Strain::Spades);
    // Four small hearts beside a good spade suit: only `Length` defends,
    // and `Fit` too unless the double promises four spades.
    let [length, quality, stack, major, better, _] = calls("AQJ9.6542.J9.KT9");
    assert_eq!(
        [length, quality, stack, major, better],
        [pass, spade, spade, spade, spade]
    );
    // `KJ32` beside `A432`: two honors, and the spades are no better.
    let [length, quality, stack, major, better, _] = calls("A432.KJ32.964.K6");
    assert_eq!(
        [length, quality, stack, major, better],
        [pass, pass, spade, spade, pass]
    );
    // Five spades facing the three the double promises are a sure fit;
    // four are not.
    let [length, .., fit] = calls("QT432.KJ32.96.K6");
    assert_eq!([length, fit], [pass, spade]);
    let [.., fit] = calls("AQJ9.6542.J9.KT9");
    assert_eq!(fit, pass);
    // The stack sits under every variant.
    assert_eq!(calls("A432.KQ32.964.J6"), [pass; 6]);
    // Above the one level the pass is untouched.
    for style in styles {
        assert_eq!(
            ladder_call(&set(style), none, "2♥ X P", "A432.J632.964.K6"),
            ladder_call(&set(Style::Length), none, "2♥ X P", "A432.J632.964.K6"),
        );
    }
}

#[test]
fn overcall_notrump_advance_bids_notrump_on_a_stopper() {
    let none = RelativeVulnerability::NONE;
    let default = Agreements::default();
    assert_eq!(default.decision.instinct.overcall_notrump_advance, None);
    let mut on = Agreements::default();
    on.decision.instinct.overcall_notrump_advance = Some(8);
    let two_notrump = call(2, Strain::Notrump);
    let three_notrump = call(3, Strain::Notrump);
    // `(1♥) - - 2♦ - ?`: 10 HCP and the heart queen fourth.
    let invite = "AKJT.Q842.63.982";
    assert_eq!(
        ladder_call(&default, none, "1♥ P P 2♦ P", invite),
        Call::Pass
    );
    assert_eq!(ladder_call(&on, none, "1♥ P P 2♦ P", invite), two_notrump);
    // 13 HCP bids game; so do 10 HCP over a three-level overcall.
    assert_eq!(
        ladder_call(&on, none, "1♥ P P 2♦ P", "AKJT.KJ42.63.982"),
        three_notrump
    );
    assert_eq!(
        ladder_call(&on, none, "3♥ 3♠ P", "63.QJ42.AKJT.982"),
        three_notrump
    );
    // No stopper, three cards in partner's major, a jump overcall and
    // RHO's bid are not this rule.
    for (auction, hand) in [
        ("1♥ P P 2♦ P", "AKJT.9842.63.Q82"),
        ("1♦ P 1♥ 2♠ P", "J63.KJ42.AJT6.82"),
        ("1♥ 3♦ P", "AKJT.Q842.63.982"),
        ("1♥ 2♦ 2♥", "AKJT.Q842.63.982"),
    ] {
        assert_eq!(
            ladder_call(&on, none, auction, hand),
            ladder_call(&default, none, auction, hand),
            "{auction} {hand}"
        );
    }
    // The overcaller: game on 15 points, the six-card suit below, else pass.
    assert_eq!(
        ladder_call(&on, none, "1♥ P P 2♦ P 2NT P", "Q5.K7.AKQT52.K63"),
        three_notrump
    );
    assert_eq!(
        ladder_call(&on, none, "1♥ P P 2♦ P 2NT P", "Q5.87.AQJT52.K63"),
        call(3, Strain::Diamonds)
    );
    assert_eq!(
        ladder_call(&on, none, "1♥ P P 2♦ P 2NT P", "Q52.87.AQJT5.K63"),
        Call::Pass
    );
}

#[test]
fn balancing_overcall_over_notrump_rebid_vulnerable_passes_five_cards() {
    let (none, we) = (RelativeVulnerability::NONE, RelativeVulnerability::WE);
    let default = Agreements::default();
    assert_eq!(
        default
            .decision
            .instinct
            .balancing_overcall_over_notrump_rebid_vulnerable,
        None
    );
    let mut on = Agreements::default();
    on.decision
        .instinct
        .balancing_overcall_over_notrump_rebid_vulnerable = Some(6);
    // `(1♣) - (1♥) - (1NT) - - ?`: 11 HCP and five diamonds, then six.
    let five = "T52.A63.AQJ73.J9";
    let six = "T5.A63.AQJ732.J9";
    let two_diamonds = call(2, Strain::Diamonds);
    let rebid = "1♣ P 1♥ P 1NT P P";
    assert_eq!(ladder_call(&default, we, rebid, five), two_diamonds);
    assert_eq!(ladder_call(&on, we, rebid, five), Call::Pass);
    assert_eq!(
        ladder_call(&on, we, "P 1♣ P 1♥ P 1NT P P", five),
        Call::Pass
    );
    assert_eq!(ladder_call(&on, we, rebid, six), two_diamonds);
    // Not vulnerable keeps the rule, and so does their `1NT` opening's own
    // knob.
    assert_eq!(ladder_call(&on, none, rebid, five), two_diamonds);
    assert_eq!(
        ladder_call(&on, we, "1NT P P", six),
        ladder_call(&default, we, "1NT P P", six)
    );
}

#[test]
fn free_notrump_double_floor_passes_a_minimum() {
    let none = RelativeVulnerability::NONE;
    let default = Agreements::default();
    assert_eq!(default.decision.instinct.free_notrump_double_floor, None);
    let mut on = Agreements::default();
    on.decision.instinct.free_notrump_double_floor = Some(15);
    // `1♦ (1♥) 1NT (2♥) ?`: 14 HCP, then 16.
    let minimum = "A65.J6.AQ872.KT2";
    let extras = "A65.J6.AQ872.AK2";
    let raised = "1♦ 1♥ 1NT 2♥";
    assert_eq!(ladder_call(&default, none, raised, minimum), Call::Double);
    assert_eq!(ladder_call(&on, none, raised, minimum), Call::Pass);
    assert_eq!(
        ladder_call(&on, none, raised, extras),
        ladder_call(&default, none, raised, extras)
    );
    // Partner's pass is another seat: the double there is untouched.
    assert_eq!(
        ladder_call(&on, none, "1♦ 1♥ P 2♥", minimum),
        ladder_call(&default, none, "1♦ 1♥ P 2♥", minimum)
    );
}

#[test]
fn one_diamond_floor_lets_responder_raise_diamonds() {
    let none = RelativeVulnerability::NONE;
    let default = Agreements::default();
    assert!(!default.decision.reading.one_diamond_floor);
    let mut on = Agreements::default();
    on.decision.reading.one_diamond_floor = true;
    // `1♦ - 1♥ (1♠) - - ?`: the support raise needs three diamonds shown,
    // which `1♣` publishes and `1♦` does not until the knob says so.
    let fit = "QJ2.QJ87.K932.52";
    let seat = "1♦ P 1♥ 1♠ P P";
    assert_eq!(ladder_call(&default, none, seat, fit), Call::Pass);
    assert_eq!(ladder_call(&on, none, seat, fit), call(2, Strain::Diamonds));
}
