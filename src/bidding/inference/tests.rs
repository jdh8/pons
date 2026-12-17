use super::*;
use crate::bidding::context::Context;
use contract_bridge::auction::{Call, RelativeVulnerability};
use contract_bridge::{Bid, Hand, Level, Strain, Suit};

pub(super) const fn bid(level: u8, strain: Strain) -> Call {
    Call::Bid(Bid {
        level: Level::new(level),
        strain,
    })
}

pub(super) fn read(auction: &[Call]) -> Inferences {
    Inferences::read(&Context::new(RelativeVulnerability::NONE, auction))
}

/// [`read`] under an explicit set of agreements.
pub(super) fn read_with(
    agreements: &crate::bidding::agreements::Agreements,
    auction: &[Call],
) -> Inferences {
    Inferences::read(
        &Context::new(RelativeVulnerability::NONE, auction).with_profile(agreements.decision),
    )
}

/// Read on a *prefixed* context, the trie access the projection pass needs to
/// read a convention off its authored rule — what the production search floor
/// hands `Inferences::read` (cf. `Partnership::prefixed_context`).  The plain `read`
/// above is keyless, so it sees no convention overlay.
pub(super) fn read_booked(auction: &[Call]) -> Inferences {
    read_booked_with(&crate::bidding::agreements::Agreements::default(), auction)
}

/// [`read_booked`], but under an explicit set of agreements — the shape a knob
/// that lives on [`Agreements`][crate::bidding::agreements::Agreements] rather
/// than in a thread-local cell has to be armed in.
pub(super) fn read_booked_with(
    agreements: &crate::bidding::agreements::Agreements,
    auction: &[Call],
) -> Inferences {
    let partnership = crate::american(agreements).bind();
    Inferences::read(&partnership.prefixed_context(RelativeVulnerability::NONE, auction))
}

/// The system's own choice at `auction` — the highest finite logit, book
/// and floor together (the in-crate twin of `examples/common::next_call`,
/// minus the legality filter: every call these tests expect is legal).
pub(super) fn chosen_call(
    partnership: &crate::bidding::Partnership,
    hand: Hand,
    auction: &[Call],
) -> Call {
    let (logits, _) = partnership
        .classify_with_provenance(hand, RelativeVulnerability::NONE, auction)
        .expect("the Gladiator node classifies");
    (&logits.0)
        .into_iter()
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).expect("logits are never NaN"))
        .map(|(call, _)| call)
        .expect("array is never empty")
}

/// The regime grid every behavioural reading sweep runs: reading scope ×
/// whether the forward strength folds keep their ceilings.
///
/// Phase 1 of docs/authored-reading-handoff.md added the second axis.  A
/// forward ceiling can only *tighten* a box, so it is the axis that can newly
/// exclude a hand its own bidder holds — either because a hand-written walk
/// stamp contradicts the rule it sits on, or because a gate's own gauge and
/// the axis it projects into are different numbers.  All four cells must be
/// green before the knob is measured, let alone shipped; this grid is the
/// general soundness gate the N2 testbed waits on.
const READING_REGIMES: [(ReadingScope, bool); 4] = [
    (ReadingScope::Alerted, false),
    (ReadingScope::Alerted, true),
    (ReadingScope::All, false),
    (ReadingScope::All, true),
];

/// Every Gladiator reading admits the hand that actually made the call.
///
/// The behavioural analogue of `authored_rules_eval_within_projection`,
/// which cannot cover this table: that sweep walks the shipped tries, and
/// `gladiator_advances` is only in one when the knob is on.  It also covers
/// what no static sweep can — the hand-written stamps in the post-walk
/// block, which may narrow past what the rules promise (this test is what
/// caught the relay's `0..=9` band deleting the game-forcing box).
#[test]
fn gladiator_readings_admit_the_bidder() {
    use rand::SeedableRng as _;

    let mut agreements = crate::bidding::agreements::Agreements::default();
    agreements.decision.reading.nt_overcall_gladiator = true;
    agreements.decision.reading.envelope_union = true;
    let node = [bid(1, Strain::Spades), bid(1, Strain::Notrump), Call::Pass];

    let mut rng = rand::rngs::StdRng::seed_from_u64(0x61AD);
    let hands: Vec<Hand> = crate::bidding::verify::random_hands(&mut rng)
        .take(256)
        .collect();

    let mut failures: Vec<String> = Vec::new();
    // The advancer sits two seats back once a pass follows their call, so
    // `Relative::Partner` is the seat that just bid.
    //
    // Every advance, not just the ones `gladiator_reading` decodes: the
    // card's *natural* advances are read by the walk, and the walk used to
    // read the game-forcing `3♣`/`3♦`/`3O` — authored `len(suit, 5..)` — as
    // a weak six-card jump, excluding every five-card advancer from its own
    // box.  Fixed by teaching the walk that our 1NT *overcall* takes the
    // same three-level reading as an opening 1NT (`over_one_notrump`), and
    // pinned here so the two layers cannot drift apart again.
    let check = |partnership: &crate::bidding::Partnership,
                 failures: &mut Vec<String>,
                 regime: &str,
                 hand: Hand,
                 auction: &[Call],
                 made: Call| {
        let mut read: Vec<Call> = auction.to_vec();
        read.push(made);
        read.push(Call::Pass);
        let inferences = partnership.infer(RelativeVulnerability::NONE, &read);
        if !inferences.admits(Relative::Partner, hand) && failures.len() < 16 {
            failures.push(format!(
                "[{}] ({regime}) reading excludes the hand that bid it: {hand}",
                contract_bridge::auction::display_calls(&read),
            ));
        }
    };

    // Both reading regimes.  Knob-on, the natural advances project their
    // authoring rule *on top of* the walk's reading, so a walk claim that
    // contradicts the rule empties the box instead of quietly overriding it
    // — the sweep is how `set_natural_reading` gets adjudicated per node.
    for (scope, ceilings) in READING_REGIMES {
        agreements.decision.reading.scope = scope;
        agreements.decision.reading.strength_ceilings = ceilings;
        let regime = format!("{scope:?} scope, ceilings {ceilings}");
        let partnership = crate::american(&agreements).bind();
        for &hand in &hands {
            let made = chosen_call(&partnership, hand, &node);
            check(&partnership, &mut failures, &regime, hand, &node, made);
            // Relayers carry on through the forced 2♦ — the only route to
            // the delayed cue, whose stamp is the other narrowing one.
            if made != bid(2, Strain::Clubs) {
                continue;
            }
            let sorted: Vec<Call> = node
                .iter()
                .copied()
                .chain([
                    bid(2, Strain::Clubs),
                    Call::Pass,
                    bid(2, Strain::Diamonds),
                    Call::Pass,
                ])
                .collect();
            let continued = chosen_call(&partnership, hand, &sorted);
            check(
                &partnership,
                &mut failures,
                &regime,
                hand,
                &sorted,
                continued,
            );
        }
        // The runout branch too — `(1♠) 1NT (X)` is authored, so its
        // escapes are read by the walk like any other natural call.
        let doubled = [
            bid(1, Strain::Spades),
            bid(1, Strain::Notrump),
            Call::Double,
        ];
        for &hand in &hands {
            let made = chosen_call(&partnership, hand, &doubled);
            check(&partnership, &mut failures, &regime, hand, &doubled, made);
        }
    }
    assert!(
        failures.is_empty(),
        "Gladiator readings exclude their own bidders:\n{}",
        failures.join("\n"),
    );
}

/// Every reading admits the hand that actually made the call — the
/// table-driven regime-2 invariant of `docs/reading-drift-handoff.md`.
///
/// At each node the *bidder* is replayed over seeded hands and partner's
/// reading of the chosen call must admit the hand, in both reading regimes
/// — the only check that catches an authored-natural rule contradicting the
/// walk's shape-guess (`authored_rules_eval_within_projection` compares a
/// rule to *its own* projection and is blind to the walk).  Default knobs;
/// the knob-gated twin is `gladiator_readings_admit_the_bidder`.
///
/// A row lands **together with the repair that makes it green** — the
/// unrepaired queue lives in the handoff doc's ledger, not here.
#[test]
fn readings_admit_the_bidder() {
    use rand::SeedableRng as _;

    let mut agreements = crate::bidding::agreements::Agreements::default();
    agreements.decision.reading.envelope_union = true;

    // (what the node is, the auction up to the seat replayed).  Multi-call
    // seats are route-filtered below: a hand counts only when replaying
    // the seat's *earlier* decisions reproduces the script, so the reading
    // of the whole lane is tested against hands that actually bid it.
    let nodes: &[(&str, &[Call])] = &[
        ("opening", &[]),
        ("second-seat opening", &[Call::Pass]),
        ("response to 1♠", &[bid(1, Strain::Spades), Call::Pass]),
        ("response to 1♥", &[bid(1, Strain::Hearts), Call::Pass]),
        // A raise of a preempt is two-way (furthering or to-make), so the
        // walk stamps no band and no support floor on it — the `1..=11`
        // cap used to exclude every to-make raiser of `3♥ - 4♥`.
        (
            "raise of a 3♥ preempt",
            &[bid(3, Strain::Hearts), Call::Pass],
        ),
        (
            "raise of a 3♠ preempt",
            &[bid(3, Strain::Spades), Call::Pass],
        ),
        ("raise of a weak 2♥", &[bid(2, Strain::Hearts), Call::Pass]),
        // Delayed preferences/raises of a shown 5-6 suit floor at two (the
        // false preference on Hx is the norm) — the blanket 3-card stamp
        // excluded 81% of the actual preference bidders.
        (
            "preference after forcing NT, 2♦ rebid",
            &[
                bid(1, Strain::Spades),
                Call::Pass,
                bid(1, Strain::Notrump),
                Call::Pass,
                bid(2, Strain::Diamonds),
                Call::Pass,
            ],
        ),
        (
            "preference after forcing NT, 2♥ rebid",
            &[
                bid(1, Strain::Spades),
                Call::Pass,
                bid(1, Strain::Notrump),
                Call::Pass,
                bid(2, Strain::Hearts),
                Call::Pass,
            ],
        ),
        (
            "raise of the jump rebid",
            &[
                bid(1, Strain::Spades),
                Call::Pass,
                bid(1, Strain::Notrump),
                Call::Pass,
                bid(3, Strain::Spades),
                Call::Pass,
            ],
        ),
        (
            "raise of opener's rebid suit",
            &[
                bid(1, Strain::Hearts),
                Call::Pass,
                bid(1, Strain::Spades),
                Call::Pass,
                bid(2, Strain::Hearts),
                Call::Pass,
            ],
        ),
        // The XYZ 2M rebid is authored five-plus on both routes; the
        // walk's sixth-card stamp excluded every 5-carder.
        (
            "XYZ relay then 2♠ invite",
            &[
                bid(1, Strain::Diamonds),
                Call::Pass,
                bid(1, Strain::Spades),
                Call::Pass,
                bid(1, Strain::Notrump),
                Call::Pass,
                bid(2, Strain::Clubs),
                Call::Pass,
                bid(2, Strain::Diamonds),
                Call::Pass,
            ],
        ),
        (
            "XYZ direct 2♠ sign-off",
            &[
                bid(1, Strain::Diamonds),
                Call::Pass,
                bid(1, Strain::Spades),
                Call::Pass,
                bid(1, Strain::Notrump),
                Call::Pass,
            ],
        ),
        // Post-transfer continuations fall under the notrump-structure
        // blanket — the artificial 2♦ used to count as a first diamond
        // bid, reading responder's 3♦ as a six-card rebid.
        (
            "responder's second suit after a transfer",
            &[
                bid(1, Strain::Notrump),
                Call::Pass,
                bid(2, Strain::Diamonds),
                Call::Pass,
                bid(2, Strain::Hearts),
                Call::Pass,
            ],
        ),
        // The support double's `support(3..=3)` projects under the
        // bidder's at-the-time context — the reader-context skew used to
        // stamp the exactly-3 on the opened minor (100% exclusion).
        (
            "opener's support double",
            &[
                bid(1, Strain::Diamonds),
                Call::Pass,
                bid(1, Strain::Hearts),
                bid(1, Strain::Spades),
            ],
        ),
        // Cue raises: the same skew put the `support(n..)` atom on the
        // cue suit itself, excluding every cue-bidder over a minor.
        (
            "cue raise over their 1♠",
            &[bid(1, Strain::Hearts), bid(1, Strain::Spades)],
        ),
        (
            "cue raise over their 2♦",
            &[bid(1, Strain::Spades), bid(2, Strain::Diamonds)],
        ),
        (
            "cue raise over their 1♦",
            &[bid(1, Strain::Clubs), bid(1, Strain::Diamonds)],
        ),
        // Two of the three Phase 4 witnesses — nodes whose top tier is a
        // catch-all reading ⊤ until the exclusion fold hands it the heavier
        // tiers' complements.  (The third, opener's rebid over Jacoby, is red
        // in *both* exclusion arms under the legacy `Alerted` scope, where the
        // call is never decoded at all; it is pinned as a knob-off/knob-on
        // witness by `bid_exclusion_admits_the_jacoby_sign_off` instead.)
        (
            "asker's sign-off after the Ogust answer",
            &[
                bid(2, Strain::Hearts),
                Call::Pass,
                bid(2, Strain::Notrump),
                Call::Pass,
                bid(3, Strain::Clubs),
                Call::Pass,
            ],
        ),
        (
            "responder's action over the strong 2♣ opener's 2♥",
            &[
                bid(2, Strain::Clubs),
                Call::Pass,
                bid(2, Strain::Diamonds),
                Call::Pass,
                bid(2, Strain::Hearts),
                Call::Pass,
            ],
        ),
        (
            "advance of our 1NT overcall (systems on)",
            &[bid(1, Strain::Spades), bid(1, Strain::Notrump), Call::Pass],
        ),
        (
            "runout of our doubled 1NT overcall (systems on)",
            &[
                bid(1, Strain::Spades),
                bid(1, Strain::Notrump),
                Call::Double,
            ],
        ),
        // A rebid of our own suit shows a sixth card only where a cheaper call
        // was passed up.  Partner's cue raise agreed the suit, so the
        // overcaller's return to it places the contract; partner's takeout
        // double asks this seat to describe, so the return is the "nothing
        // better to say" answer, at a level the opponents set.
        (
            "overcaller's answer to our cue raise",
            &[
                bid(2, Strain::Hearts),
                bid(2, Strain::Spades),
                Call::Pass,
                bid(3, Strain::Hearts),
                Call::Pass,
            ],
        ),
        (
            "opener's major rebid over partner's negative double",
            &[
                bid(1, Strain::Hearts),
                bid(1, Strain::Spades),
                Call::Double,
                Call::Pass,
            ],
        ),
        (
            "opener's minor rebid over partner's negative double",
            &[
                bid(1, Strain::Diamonds),
                bid(1, Strain::Hearts),
                Call::Double,
                Call::Pass,
            ],
        ),
        // The Ogust ladder describes range and trump quality; `3♣` is not
        // clubs.  Unalerted, the walk stamped four-plus in the answer's face
        // suit and excluded 77-95 % of the answerers from their own box.
        (
            "Ogust answer over our weak 2♥",
            &[
                bid(2, Strain::Hearts),
                Call::Pass,
                bid(2, Strain::Notrump),
                Call::Pass,
            ],
        ),
        (
            "Ogust answer over our weak 2♦",
            &[
                bid(2, Strain::Diamonds),
                Call::Pass,
                bid(2, Strain::Notrump),
                Call::Pass,
            ],
        ),
        // Our unauthored first-action `2NT` — sandwich Unusual, doubled
        // Unusual, natural over a weak two — is advanced by preference or
        // systems-on; the walk stamped four-plus (six on a jump, three on a
        // "raise") in the advance's face suit (`defenders_nt_blanket`).
        (
            "advance of a sandwich 2NT",
            &[
                bid(1, Strain::Hearts),
                Call::Pass,
                bid(1, Strain::Spades),
                bid(2, Strain::Notrump),
                Call::Pass,
            ],
        ),
        (
            "advance of 2NT over a weak 2♠",
            &[bid(2, Strain::Spades), bid(2, Strain::Notrump), Call::Pass],
        ),
        (
            "advance of a doubled Unusual 2NT",
            &[bid(1, Strain::Clubs), bid(2, Strain::Notrump), Call::Double],
        ),
    ];

    // The four 5-5-major witnesses that caught the strip's keyless re-read
    // (each bids the authored both-majors 3♦ off `points(8..)` on the
    // upgrade scale), then a random sweep.
    let mut rng = rand::rngs::StdRng::seed_from_u64(0x5EAD);
    let hands: Vec<Hand> = [
        "Q9632.AT985.T53.",
        "QJ862.96543.K5.Q",
        "KJT84.AQ653.87.T",
        "KQ853.T7542.9.QJ",
    ]
    .iter()
    .map(|text| text.parse().expect("a hand"))
    .chain(crate::bidding::verify::random_hands(&mut rng).take(256))
    .collect();

    let mut failures: Vec<String> = Vec::new();
    // Phase 4's fold only ever *tightens* a box, so it is the third axis this
    // sweep has to gate — same discipline as the ceilings.
    for exclusion in [false, true] {
        agreements.decision.reading.bid_exclusion = exclusion;
        for (scope, ceilings) in READING_REGIMES {
            agreements.decision.reading.scope = scope;
            agreements.decision.reading.strength_ceilings = ceilings;
            // Under `Alerted` the natural walk stamps 5+ on the minors
            // takeout's four-card jump to `3m` (17+).  The shipped scope reads
            // the rule; alerting a natural call to buy the reading is the
            // move docs/authored-reading-handoff.md forbids.
            agreements.competition.other_major_takeout_double = scope != ReadingScope::Alerted;
            // Likewise the strong `1♥ - 2♠` (default 15 since 2026-11-29):
            // natural and unalerted, so under `Alerted` the walk reads the
            // jump as the weak one and excludes a 19-count that bid it.
            agreements.response.heart_spade_strong_jump_shift =
                (scope != ReadingScope::Alerted).then_some(15);
            let partnership = crate::american(&agreements).bind();
            for &(what, node) in nodes {
                for &hand in &hands {
                    // Honest route only: the seat's earlier calls in the
                    // script must be the ones this hand actually chooses.
                    if (node.len() % 4..node.len())
                        .step_by(4)
                        .any(|i| chosen_call(&partnership, hand, &node[..i]) != node[i])
                    {
                        continue;
                    }
                    // No deal holds this hand: the other seats' announced
                    // minimums leave it too few of the 40 HCP.  A reading
                    // owes nothing to an impossible bidder.
                    let before = partnership.infer(RelativeVulnerability::NONE, node);
                    let others: u8 = [Relative::Lho, Relative::Partner, Relative::Rho]
                        .into_iter()
                        .map(|who| before.announced(who).strength.hcp.min)
                        .sum();
                    if others + crate::bidding::constraint::raw_hcp(hand) > 40 {
                        continue;
                    }
                    let made = chosen_call(&partnership, hand, node);
                    // After `made` and a pass, the seat to act is the bidder's
                    // partner, so `Relative::Partner` is the seat replayed.
                    let mut read: Vec<Call> = node.to_vec();
                    read.push(made);
                    read.push(Call::Pass);
                    let inferences = partnership.infer(RelativeVulnerability::NONE, &read);
                    if !inferences.admits(Relative::Partner, hand) && failures.len() < 16 {
                        failures.push(format!(
                            "{what} [{}] ({scope:?} scope, ceilings {ceilings}, exclusion {exclusion}) excludes the hand that bid it: {hand}",
                            contract_bridge::auction::display_calls(&read),
                        ));
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "readings exclude their own bidders:\n{}",
        failures.join("\n"),
    );
}

/// Phase 4's sharpest witness: opener's sign-off over Jacoby `2NT`.
///
/// `4♥` is authored `hcp(0..)` at weight 50 under four heavier tiers (the
/// `3x` splinters at 220/200, the `3M` extras rebid at 150, `3NT` at 140), so
/// its projection is ⊤ and the call falls back to the natural walk — which
/// guesses a Jacoby rebid at `points 16..21` and excludes every minimum that
/// actually signs off.  Under
/// [`bid_exclusion`][crate::bidding::ReadingProfile::bid_exclusion] it reads
/// what those tiers *denied* instead, and the minimum is admitted.
///
/// Not a row in [`readings_admit_the_bidder`]: the repair only reaches the
/// shipped [`ReadingScope::All`], and under the legacy `Alerted` scope this
/// call carries no alert, is never decoded, and keeps the walk's guess in
/// both arms.
#[test]
fn bid_exclusion_admits_the_jacoby_sign_off() {
    let node = [
        bid(1, Strain::Hearts),
        Call::Pass,
        bid(2, Strain::Notrump),
        Call::Pass,
    ];
    // Two 4-5-2-2 twelve-counts: sound openers, nowhere near a slam try.
    let hands: Vec<Hand> = ["AK72.JT873.A7.T9", "AT62.JT943.K5.K8"]
        .iter()
        .map(|text| text.parse().expect("a hand"))
        .collect();

    for exclusion in [false, true] {
        let mut agreements = crate::bidding::agreements::Agreements::default();
        agreements.decision.reading.envelope_union = true;
        agreements.decision.reading.bid_exclusion = exclusion;
        let partnership = crate::american(&agreements).bind();
        for &hand in &hands {
            assert_eq!(
                chosen_call(&partnership, hand, &[]),
                bid(1, Strain::Hearts),
                "{hand} must open 1♥ for this witness to be about its rebid",
            );
            let made = chosen_call(&partnership, hand, &node);
            assert_eq!(made, bid(4, Strain::Hearts), "{hand} signs off in 4♥");
            let mut read: Vec<Call> = node.to_vec();
            read.push(made);
            read.push(Call::Pass);
            let inferences = partnership.infer(RelativeVulnerability::NONE, &read);
            assert_eq!(
                inferences.admits(Relative::Partner, hand),
                exclusion,
                "[{}] with exclusion {exclusion}: the walk's 16..21 guess must \
                 hold off and the fold must admit {hand} on",
                contract_bridge::auction::display_calls(&read),
            );
        }
    }
}

/// A cheap Michaels advance is preference for partner's shown five-card suit,
/// not a promise of three-card support.  Its authored reading is the exact
/// complement of the heavier game raise: weak with any length, or stronger
/// with at most a doubleton.
#[test]
fn michaels_preference_does_not_promise_three_cards() {
    let cases = [
        (
            Suit::Spades,
            bid(1, Strain::Hearts),
            bid(2, Strain::Hearts),
            bid(2, Strain::Spades),
            "AK.432.AQJ.98765",
            "AK2.432.AQJ.9876",
        ),
        (
            Suit::Hearts,
            bid(1, Strain::Spades),
            bid(2, Strain::Spades),
            bid(3, Strain::Hearts),
            "432.AK.AQJ.98765",
            "432.AK2.AQJ.9876",
        ),
    ];
    for (suit, opening, cue, preference, strong_two, strong_three) in cases {
        let auction = [opening, cue, Call::Pass, preference, Call::Pass];
        for exclusion in [false, true] {
            let mut agreements = crate::bidding::agreements::Agreements::default();
            agreements.decision.reading.envelope_union = true;
            agreements.decision.reading.bid_exclusion = exclusion;
            let inferences = read_booked_with(&agreements, &auction);
            assert_eq!(inferences.partner().length(suit), Range::FULL_LENGTH);
            let weak_three: Hand = "432.432.432.5432".parse().expect("a hand");
            assert!(inferences.admits(Relative::Partner, weak_three));
            assert!(inferences.admits(Relative::Partner, strong_two.parse().expect("a hand")));
            assert!(!inferences.admits(Relative::Partner, strong_three.parse().expect("a hand")));
        }
    }
}

/// Arm the node context's decision cache so one `Inferences::read` serves the
/// whole node
///
/// [`Inferences::read`] is hand-independent, but a bare [`Context`] has no
/// decision scope, so every `rule.eval(hand, context)` and every projection
/// re-derived the identical read — 1.26M of them across the book walks, ~91%
/// of the suite's wall clock.  Arming the scope at the node makes it one read
/// per node, shared by every rule and every probe hand.
///
/// [`Hand::EMPTY`] on purpose: the hand key gates only
/// `Context::trick_estimates`, and no 13-card probe hand equals it, so that
/// slot keeps computing live exactly as it did uncached.  The knob snapshot
/// the cache takes is likewise inert — every walker below flips knobs
/// *around* the walk, never inside it, and `assert_fixed_call` fails loudly in
/// debug if that ever stops being true.
fn node_context<'a>(
    trie: &'a crate::bidding::trie::Trie,
    auction: &'a [Call],
    profile: crate::bidding::context::DecisionProfile,
) -> Context<'a> {
    Context::new(RelativeVulnerability::NONE, auction)
        .with_prefixes(trie.common_prefixes(auction))
        .with_profile(profile)
        .with_decision_cache(Hand::EMPTY)
}

/// The memoised node read is the uncached read, and it happens once
///
/// [`node_context`]'s whole saving rests on two claims that no other test
/// would notice breaking: the memoised [`Inferences`] equals what the
/// uncached path derives (else every soundness net above goes *silently*
/// green against a stale reading), and the decision scope actually stays live
/// across the node's rules (else the walk quietly falls back to 1.26M reads
/// and the suite is back to twelve minutes).  Equality catches the first,
/// the init count catches the second.
#[test]
fn node_context_memoises_the_uncached_read() {
    use crate::bidding::american::american;

    let mut agreements = crate::bidding::agreements::Agreements::default();
    agreements.decision.reading.envelope_union = true;
    let american = american(&agreements);
    let trie = &american.constructive.0;
    let mut checked = 0usize;
    for (auction, classifier) in trie {
        let auction: &[Call] = &auction;
        if classifier.as_rules().is_none() {
            continue;
        }
        let bare = Context::new(RelativeVulnerability::NONE, auction)
            .with_prefixes(trie.common_prefixes(auction))
            .with_profile(agreements.decision);
        let cached = node_context(trie, auction, agreements.decision);
        let where_ = || contract_bridge::auction::display_calls(auction);
        assert_eq!(
            *cached.inferences(),
            Inferences::read(&bare),
            "the memoised node read differs from the uncached read at [{}]",
            where_(),
        );
        // Second touch: the scope must serve, not re-derive.
        let _ = cached.inferences();
        assert_eq!(
            cached.decision_cache_init_counts().map(|counts| counts.0),
            Some(1),
            "the node decision scope stopped memoising at [{}]",
            where_(),
        );
        checked += 1;
        // ponytail: a prefix of the trie is plenty — the claim is structural,
        // not node-specific, and this test must stay off the critical path.
        if checked >= 256 {
            break;
        }
    }
    assert!(checked > 0, "the walk found no authored rule nodes");
}

/// Walk every authored rule of a book trie under its authoring-time context
///
/// The shared chassis of the book-wide invariant tests below: iterate the
/// trie's `(auction, classifier)` nodes, skip non-rule classifiers, build the
/// node's [`Context`] (with common prefixes), and visit each rule.
fn for_each_authored_rule(
    trie: &crate::bidding::trie::Trie,
    profile: crate::bidding::context::DecisionProfile,
    mut visit: impl FnMut(&[Call], &Context<'_>, &crate::bidding::rules::Rule),
) {
    for (auction, classifier) in trie {
        let auction: &[Call] = &auction;
        let Some(rules) = classifier.as_rules() else {
            continue;
        };
        let context = node_context(trie, auction, profile);
        for rule in rules.rules() {
            visit(auction, &context, rule);
        }
    }
}

/// The fallback sibling of [`for_each_authored_rule`]: walk every authored
/// rule wired through a guarded [`Fallback::Classify`][crate::bidding::fallback::Fallback]
///
/// Iterates [`Trie::fallbacks`][crate::bidding::trie::Trie::fallbacks],
/// keeps the classifiers that expose authored
/// [`Rules`][crate::bidding::rules::Rules] via `as_rules`, and visits each
/// rule under the **node-key context** — the same authoring-time
/// approximation the exact-node chassis makes (the fallback actually fires
/// on longer auctions; the sniffer's `claims()` filters already exclude
/// context-dependent atoms).  Classifiers with `as_rules() == None` are
/// reported to `opaque` with their guard label: that list is the residue no
/// rule walk can meter, and the conversion worklist for the pass-reading
/// campaign (`docs/ai-bidder/sampled-projection.md`).
fn for_each_fallback_rule(
    trie: &crate::bidding::trie::Trie,
    profile: crate::bidding::context::DecisionProfile,
    mut visit: impl FnMut(&[Call], &Context<'_>, &crate::bidding::rules::Rule),
    mut opaque: impl FnMut(&[Call], Option<String>),
) {
    for (auction, guard, fallback) in trie.fallbacks() {
        let crate::bidding::fallback::Fallback::Classify(classifier) = fallback else {
            continue;
        };
        let auction: &[Call] = &auction;
        let Some(rules) = classifier.as_rules() else {
            opaque(auction, guard.describe());
            continue;
        };
        let context = node_context(trie, auction, profile);
        for rule in rules.rules() {
            visit(auction, &context, rule);
        }
    }
}

/// The alert-invariant worklist for one trie: rules whose projection the
/// structural [`artificial`] detector flags but which carry no `.alert(...)`
///
/// Walks under the **legacy hull projection**
/// ([`ReadingProfile::envelope_union`] disabled):
/// the detector's "floors a suit it did not name" reading was defined
/// against hulls, and knob-on box unions (the fit-split's major floors,
/// `envelope_union_upgrade` boxes) legitimately carry other-suit information that
/// would false-positive it.
fn unalerted_artificial(
    label: &str,
    trie: &crate::bidding::trie::Trie,
    mut profile: crate::bidding::context::DecisionProfile,
) -> Vec<String> {
    profile.reading.envelope_union = false;
    let mut worklist = Vec::new();
    let mut visit =
        |auction: &[Call], context: &Context<'_>, rule: &crate::bidding::rules::Rule| {
            let made = rule.call();
            let doubled = context.last_bid().map(|last| last.strain);
            // Two witnesses, both sound-sufficient and neither complete: the
            // projection floors some *other* suit at four (a takeout double, a
            // Landy `2♣`), or it publishes possible shortness in the suit it
            // *names* (a splinter, which floors nothing but its own shortness
            // and so is vacuously invisible to the first).
            let projection = rule.project(context);
            if (super::artificial(&projection, made, doubled)
                || super::names_short(&projection, made, 1))
                && rule.alert().is_none()
                && !rule.declared_natural()
            {
                worklist.push(format!(
                    "{label}: [{}] {made}  (label: {:?})",
                    contract_bridge::auction::display_calls(auction),
                    rule.label(),
                ));
            }
        };
    for_each_authored_rule(trie, profile, &mut visit);
    // Row packages lower `Pattern::after`/`table` entries to guarded
    // fallbacks, so a convention wired that way (the Landy counter, the
    // interference tails) is invisible to the exact-node walk above.  Two
    // exemptions, both structural:
    //
    // - the `(always)` rails are the instinct floor's rule tables, not book
    //   disclosure — their Stayman/transfer rules are deliberately unalerted
    //   (an always-present alerted rule would suppress the natural reading of
    //   every floor-classified call — the kickback §7.3.1 poison);
    // - `Double`/`Redouble` rules are checked at exact nodes only: the
    //   node-key context cannot witness the strain a suffix-guarded double
    //   actually doubles (a penalty X of their `(2♦)` overcall would read as
    //   doubling partner's `2♣` at the key), so `artificial`'s named suit is
    //   wrong exactly there.
    for (auction, guard, fallback) in trie.fallbacks() {
        if guard.describe().as_deref() == Some("(always)") {
            continue;
        }
        let crate::bidding::fallback::Fallback::Classify(classifier) = fallback else {
            continue;
        };
        let Some(rules) = classifier.as_rules() else {
            continue;
        };
        let auction: &[Call] = &auction;
        let context = node_context(trie, auction, profile);
        for rule in rules.rules() {
            if !matches!(rule.call(), Call::Double | Call::Redouble) {
                visit(auction, &context, rule);
            }
        }
    }
    worklist
}

/// Census: unalerted suit-naming rules that publish **no** length in the suit
/// they name — the worklist for the "publish assured length" campaign
///
/// Throwaway instrument, `#[ignore]`d.  Run with
/// `cargo test --all-features --lib silent_natural_suits -- --ignored --nocapture`.
#[test]
#[ignore = "census, not an assertion"]
fn silent_natural_suits() {
    use crate::bidding::american::american;
    use std::collections::BTreeMap;

    let mut agreements = crate::bidding::agreements::Agreements::default();
    agreements.decision.reading.envelope_union = true;
    let profile = agreements.decision;

    for (label, system) in [
        ("american", american(&agreements)),
        ("watermelon", american(&watermelon(agreements))),
    ] {
        // (call, rule label) -> (silent nodes, nodes that publish a floor)
        let mut tally: BTreeMap<(String, String), (usize, usize)> = BTreeMap::new();
        {
            let mut visit =
                |_auction: &[Call], context: &Context<'_>, rule: &crate::bidding::rules::Rule| {
                    if rule.alert().is_some() {
                        return;
                    }
                    let Call::Bid(bid) = rule.call() else { return };
                    let Some(named) = bid.strain.suit() else {
                        return;
                    };
                    let range = rule.project(context).length(named);
                    if bid.level.get() > 3 {
                        return;
                    }
                    let key = (
                        rule.call().to_string(),
                        format!(
                            "[{}] {}",
                            contract_bridge::auction::display_calls(_auction),
                            rule.label()
                        ),
                    );
                    let slot = tally.entry(key).or_default();
                    if range == crate::bidding::inference::Range::FULL_LENGTH {
                        slot.0 += 1;
                    } else {
                        slot.1 += 1;
                    }
                };
            for trie in [&system.constructive.0, &system.defensive.0] {
                for_each_authored_rule(trie, profile, &mut visit);
            }
        }
        let (silent, published) = tally
            .values()
            .fold((0usize, 0usize), |(a, b), (x, y)| (a + x, b + y));
        println!("== {label}: {silent} silent, {published} published");
        let mut rows: Vec<_> = tally
            .into_iter()
            .filter(|(_, (silent, _))| *silent > 0)
            .collect();
        rows.sort_by_key(|(_, (silent, _))| std::cmp::Reverse(*silent));
        for ((call, rule), (silent, published)) in rows {
            println!("  {silent:6} silent {published:6} pub  {call:5}  {rule}");
        }
    }
}

/// Assert an alert worklist is empty, listing the offenders
fn assert_all_alerted(what: &str, mut worklist: Vec<String>) {
    worklist.sort();
    worklist.dedup();
    assert!(
        worklist.is_empty(),
        "{} {what} artificial calls lack an alert:\n{}",
        worklist.len(),
        worklist.join("\n"),
    );
}

/// Retirement invariant for [`artificial`]: every call the structural
/// detector would read as artificial is *also* alerted by its authoring rule.
///
/// `artificial(project(rule), call) ⟹ rule.alert().is_some()`, walked over
/// every authored rule in the shipped `american()` book (all three phase
/// tries).  This now holds with zero counterexamples, so `|| artificial(p,
/// made)` has been dropped from the decode gate: alerts alone carry the "decode
/// this call" signal (alert-by-disclosed-meaning, the move modern bridge made
/// retiring "X is self-alerting").
///
/// Kept as a **permanent regression guard**: a future artificial bid added
/// without an `.alert(...)` makes this fail (the panic lists the exact call),
/// rather than silently losing its decoding now that the structural fallback is
/// gone.
#[test]
fn artificial_calls_are_alerted() {
    use crate::bidding::american::american;

    let agreements = crate::bidding::agreements::Agreements::default();
    let system = american(&agreements);
    let mut worklist = Vec::new();
    for (phase, trie) in [
        ("constructive", &system.constructive.0),
        ("competitive", &system.competitive.0),
        ("defensive", &system.defensive.0),
    ] {
        worklist.extend(unalerted_artificial(phase, trie, agreements.decision));
    }
    assert_all_alerted("american", worklist);
}

#[test]
fn deviation_knobs_preserve_alert_invariant() {
    use crate::bidding::american::american;

    let mut agreements = crate::bidding::agreements::Agreements::default();
    agreements.opening.one_notrump_offshape = true;
    agreements.opening.weak_two_wild = true;
    agreements.defense.overcall_four_card = true;
    let system = american(&agreements);

    let mut worklist = Vec::new();
    for (phase, trie) in [
        ("constructive", &system.constructive.0),
        ("competitive", &system.competitive.0),
        ("defensive", &system.defensive.0),
    ] {
        worklist.extend(unalerted_artificial(phase, trie, agreements.decision));
    }
    assert_all_alerted("american deviation knobs", worklist);
}

/// The same alert invariant over gated books the default walk never builds:
/// profiles a shipped arm can actually field.
///
/// [`artificial_calls_are_alerted`] walks `Agreements::default()`, so a rule
/// behind a non-default gate is invisible to it.  The proof this matters: the
/// Landy counter (`their.two_clubs_landy` — **true in the anchor**, derived
/// off BBA's measured behavior in `bba-gen`) shipped a whole alerted subtree
/// no default-build sweep ever visited.  Each 1NT-defense variant and the
/// RKCB relocation are the other gates a live arm fields; any gadget added
/// behind a new `TheirDisclosures` field belongs in this list.
#[test]
fn gated_profiles_preserve_alert_invariant() {
    use crate::bidding::agreements::Agreements;
    use crate::bidding::american::{NotrumpDefense, american};

    let mut profiles: Vec<(&str, Agreements)> = Vec::new();
    let base = Agreements::default();
    {
        let mut a = base;
        a.decision.their.two_clubs_landy = true;
        profiles.push(("their-landy", a));
    }
    {
        let mut a = base;
        a.decision.their.two_diamonds_multi = true;
        profiles.push(("their-multi", a));
    }
    {
        let mut a = base;
        a.decision.their.two_diamonds_multi = true;
        a.competition.multi_weak_escape = Some(6);
        profiles.push(("their-multi-escape", a));
    }
    {
        let mut a = base;
        a.decision.their.two_diamonds_multi = true;
        a.competition.multi_balance = true;
        profiles.push(("their-multi-balance", a));
    }
    {
        let mut a = base;
        a.decision.their.two_diamonds_multi = true;
        a.competition.multi_kokish_kraft = true;
        profiles.push(("their-multi-kokish-kraft", a));
    }
    {
        let mut a = base;
        a.decision.their.two_diamonds_multi = true;
        a.competition.multi_kokish_kraft = true;
        a.competition.multi_doubler_major = true;
        profiles.push(("their-multi-doubler-major", a));
    }
    {
        let mut a = base;
        a.decision.their.two_diamonds_multi = true;
        a.competition.multi_kokish_kraft = true;
        a.competition.multi_px_split = true;
        profiles.push(("their-multi-px-split", a));
    }
    {
        let mut a = base;
        a.decision.their.two_clubs_landy = true;
        a.competition.landy_doubler_rebids = true;
        profiles.push(("their-landy-doubler-rebids", a));
    }
    // The §N1l flip's two arms: the same penalty `X` reading with fewer rungs
    // above it, so a lost alert or a shrunken projection shows here as a
    // profile diff rather than silently on the smallest arm only.
    {
        let mut a = base;
        a.decision.their.two_clubs_landy = true;
        a.competition.landy_doubler_px = true;
        profiles.push(("their-landy-doubler-px", a));
    }
    {
        let mut a = base;
        a.decision.their.two_clubs_landy = true;
        a.competition.landy_doubler_white = true;
        profiles.push(("their-landy-doubler-white", a));
    }
    // §N1m — the same penalty alert one seat earlier, so a reading that only
    // survives at the doubler's node shows up here as a profile diff.
    {
        let mut a = base;
        a.decision.their.two_clubs_landy = true;
        a.competition.landy_opener_px = true;
        profiles.push(("their-landy-opener-px", a));
    }
    {
        let mut a = base;
        a.decision.their.two_clubs_landy = true;
        a.competition.landy_opener_px = true;
        a.competition.landy_opener_rungs = true;
        profiles.push(("their-landy-opener-rungs", a));
    }
    // §N1-lia: the ladder permutation and its Texas four-level (each riding
    // the shipped N1j table, then together), and the doubler's three-card
    // cells over the deleted catch-all — every arm the campaign's four
    // packages can field.
    {
        let mut a = base;
        a.decision.their.two_clubs_landy = true;
        a.competition.defense_2c_landy_lia = true;
        profiles.push(("their-landy-lia", a));
    }
    {
        let mut a = base;
        a.decision.their.two_clubs_landy = true;
        a.competition.landy_texas = true;
        profiles.push(("their-landy-texas", a));
    }
    {
        let mut a = base;
        a.decision.their.two_clubs_landy = true;
        a.competition.defense_2c_landy_lia = true;
        a.competition.landy_texas = true;
        profiles.push(("their-landy-lia-texas", a));
    }
    // §N1q: the strength-sorted two-level majors and their opener doubles —
    // two new slugs on responder's side and the penalty tag one seat later.
    {
        let mut a = base;
        a.decision.their.two_clubs_landy = true;
        a.competition.defense_2c_landy_strength_majors = true;
        profiles.push(("their-landy-strength", a));
    }
    {
        let mut a = base;
        a.decision.their.two_clubs_landy = true;
        a.competition.defense_2c_landy_strength_majors = true;
        a.competition.defense_2c_landy_strength_doubles = true;
        profiles.push(("their-landy-strength-doubles", a));
    }
    {
        let mut a = base;
        a.decision.their.two_clubs_landy = true;
        a.competition.landy_doubler_catchall = false;
        a.competition.landy_doubler_three_honors = true;
        a.competition.landy_doubler_three_small = true;
        profiles.push(("their-landy-doubler-cells", a));
    }
    for (name, defense) in [
        ("woolsey", NotrumpDefense::Woolsey),
        ("meckwell", NotrumpDefense::Meckwell),
        ("direct-dont", NotrumpDefense::DirectDont),
        ("direct-landy", NotrumpDefense::DirectLandy),
    ] {
        let mut a = base;
        a.decision.reading.notrump_defense = defense;
        profiles.push((name, a));
    }
    // The Woolsey completion knobs and the Landy overlay: the Woolsey tails'
    // alerted pass-or-corrects and the `landy:2d-relay` on both relays.
    {
        let mut a = base;
        a.decision.reading.notrump_defense = NotrumpDefense::Woolsey;
        a.defense.woolsey_muiderberg_sit = true;
        a.defense.woolsey_tails = true;
        profiles.push(("woolsey-complete", a));
    }
    {
        let mut a = base;
        a.decision.reading.landy = true;
        profiles.push(("landy", a));
    }
    {
        let mut a = base;
        a.decision.reading.floor_rkcb = true;
        profiles.push(("kickback", a));
    }
    {
        let mut a = base;
        a.response.drury = true;
        profiles.push(("drury", a));
    }
    // The DONT-style runout after `(1NT) X (XX)` ships on with `Longer`; the
    // package as first built (`Off`) is the mode left to cover.
    {
        let mut a = base;
        a.defense.xx_dont_major_first = crate::bidding::american::XxMajorFirst::Off;
        profiles.push(("xx-dont-runout-minor-first", a));
    }

    let mut worklist = Vec::new();
    for (name, agreements) in profiles {
        let system = american(&agreements);
        for (phase, trie) in [
            ("constructive", &system.constructive.0),
            ("competitive", &system.competitive.0),
            ("defensive", &system.defensive.0),
        ] {
            worklist.extend(unalerted_artificial(
                &format!("{name}/{phase}"),
                trie,
                agreements.decision,
            ));
        }
    }
    assert_all_alerted("gated profiles", worklist);
}

/// Under `completion_alerts`, every completion lane's reading admits the
/// hand that bid it — the completion-family twin of
/// [`readings_admit_the_bidder`]
///
/// The structural `artificial` witness cannot see a forced completion (its
/// constraint is vacuous, so nothing floors a foreign suit), which is exactly
/// how the Lebensohl `3♣` read as four clubs for months.  No predicate can
/// derive "this face is not a holding" from a `hcp(0..)` rule — so the check
/// is behavioural instead: replay the *bidder* through each completion lane
/// on the knob-on build and require the reading to admit the hand.  A future
/// completion authored without its `.alert_if(completion_alerts, ...)` tag
/// goes red here (the walk stamps its face suit; real hands get excluded)
/// rather than silently lying to every net downstream.
///
/// Knob-on only: at the default (off) the family deliberately keeps the old
/// readings until its A/B ships — this test is the repair's pin, not the
/// default's.
#[test]
fn completion_readings_admit_the_bidder() {
    use rand::SeedableRng as _;

    let mut agreements = crate::bidding::agreements::Agreements::default();
    agreements.decision.reading.envelope_union = true;
    agreements.decision.reading.completion_alerts = true;

    let nodes: &[(&str, &[Call])] = &[
        (
            "Jacoby heart completion",
            &[
                bid(1, Strain::Notrump),
                Call::Pass,
                bid(2, Strain::Diamonds),
                Call::Pass,
            ],
        ),
        (
            "Jacoby spade completion",
            &[
                bid(1, Strain::Notrump),
                Call::Pass,
                bid(2, Strain::Hearts),
                Call::Pass,
            ],
        ),
        (
            "Jacoby completion over their double",
            &[
                bid(1, Strain::Notrump),
                Call::Pass,
                bid(2, Strain::Diamonds),
                Call::Double,
            ],
        ),
        (
            "Stayman answer",
            &[
                bid(1, Strain::Notrump),
                Call::Pass,
                bid(2, Strain::Clubs),
                Call::Pass,
            ],
        ),
        (
            "Texas completion",
            &[
                bid(1, Strain::Notrump),
                Call::Pass,
                bid(4, Strain::Diamonds),
                Call::Pass,
            ],
        ),
        (
            "minor-transfer answer (2♠ → clubs)",
            &[
                bid(1, Strain::Notrump),
                Call::Pass,
                bid(2, Strain::Spades),
                Call::Pass,
            ],
        ),
        (
            "diamond-transfer answer (2NT)",
            &[
                bid(1, Strain::Notrump),
                Call::Pass,
                bid(2, Strain::Notrump),
                Call::Pass,
            ],
        ),
        (
            "Puppet answer",
            &[
                bid(1, Strain::Notrump),
                Call::Pass,
                bid(3, Strain::Clubs),
                Call::Pass,
            ],
        ),
        (
            "advance-sohl completion (their weak two, our X)",
            &[
                bid(2, Strain::Spades),
                Call::Double,
                Call::Pass,
                bid(2, Strain::Notrump),
                Call::Pass,
            ],
        ),
        (
            "lebensohl-family completion over their 2♠",
            &[
                bid(1, Strain::Notrump),
                bid(2, Strain::Spades),
                bid(2, Strain::Notrump),
                Call::Pass,
            ],
        ),
    ];

    let mut rng = rand::rngs::StdRng::seed_from_u64(0xC0);
    let hands: Vec<Hand> = crate::bidding::verify::random_hands(&mut rng)
        .take(256)
        .collect();

    let mut failures: Vec<String> = Vec::new();
    for (scope, ceilings) in READING_REGIMES {
        agreements.decision.reading.scope = scope;
        agreements.decision.reading.strength_ceilings = ceilings;
        let partnership = crate::american(&agreements).bind();
        for &(what, node) in nodes {
            for &hand in &hands {
                // Honest route only, as in `readings_admit_the_bidder`.
                if (node.len() % 4..node.len())
                    .step_by(4)
                    .any(|i| chosen_call(&partnership, hand, &node[..i]) != node[i])
                {
                    continue;
                }
                let made = chosen_call(&partnership, hand, node);
                let mut read: Vec<Call> = node.to_vec();
                read.push(made);
                read.push(Call::Pass);
                let inferences = partnership.infer(RelativeVulnerability::NONE, &read);
                if !inferences.admits(Relative::Partner, hand) && failures.len() < 16 {
                    failures.push(format!(
                        "{what} [{}] ({scope:?} scope, ceilings {ceilings}) excludes the hand that bid it: {hand}",
                        contract_bridge::auction::display_calls(&read),
                    ));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} completion readings exclude their own bidders:\n{}",
        failures.len(),
        failures.join("\n"),
    );
}

/// Disclosure tripwire: the alerted call sites of the default `american()`
/// book, counted per alert slug, against `tests/fixtures/alert-sites.txt`
///
/// [`card`][crate::bidding::card] generates our `.bbsa` disclosure from the
/// live knob state, so a row that *has* a knob can no longer drift.  What
/// generation cannot catch is authoring a convention and never giving it a
/// row at all — the card then silently under-describes us to BBA.  This is
/// the artifact that fires on that: any new (or deleted) alerted rule moves
/// a count, and the failure sends the author to the generator.
///
/// Counts, not the call-site list: the list runs to four figures and would
/// make every unrelated node edit an unreviewable diff, which is how a
/// fixture degrades into a rubber stamp.  Counts are also the granularity
/// that *works* — `Alert("splinter")` is shared by the major-raise splinter
/// and the 1NT splinter, so the slug **set** was unchanged when
/// `ReadingProfile::nt_splinter` shipped, and only the count moved.
///
/// The `[their-landy]` section is the **anchor delta**: the fixture's flat
/// list is the default build, but the anchor arms `their.two_clubs_landy`
/// and `their.two_diamonds_multi` (derived off BBA's measured 2♣/2♦ in
/// `bba-gen`), and a gadget gated on a `TheirDisclosures` field is invisible
/// to the default count — the Landy counter shipped three slugs this file
/// never carried, the Multi counter three more.  The section lists each slug
/// whose count moves under that gate, so the fielded system's disclosure
/// surface is what the tripwire actually watches.  `[multi-stopper]` is the
/// default-off stopper-ask delta; both continuation modes must expose the
/// same artificial ask sites.  `[kokish-kraft]` is the shipped whole-table
/// counter-defense delta.  Both variant sections are measured from the **v7**
/// table rather than from the anchor, because K–K ships default-on and the
/// anchor therefore already plays it — see the comment at the base.
#[test]
fn alerted_call_sites_match_the_disclosure_fixture() {
    use crate::bidding::agreements::Agreements;
    use crate::bidding::american::american;
    use std::collections::{BTreeMap, BTreeSet};

    fn alert_site_counts(agreements: &Agreements) -> BTreeMap<&'static str, usize> {
        let system = american(agreements);
        let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
        for trie in [
            &system.constructive.0,
            &system.competitive.0,
            &system.defensive.0,
        ] {
            let mut visit =
                |_auction: &[Call], _context: &Context<'_>, rule: &crate::bidding::rules::Rule| {
                    if let Some(alert) = rule.alert() {
                        *counts.entry(alert.0).or_default() += 1;
                    }
                };
            for_each_authored_rule(trie, agreements.decision, &mut visit);
            // Fallback-attached rules too: row packages lower their patterns
            // to guarded fallbacks, and an exact-node count under-describes
            // the fielded book (the Landy counter has no exact node at all).
            for_each_fallback_rule(trie, agreements.decision, &mut visit, |_auction, _guard| {});
        }
        counts
    }

    let default_counts = alert_site_counts(&Agreements::default());
    let mut anchor = Agreements::default();
    anchor.decision.their.two_clubs_landy = true;
    anchor.decision.their.two_diamonds_multi = true;
    let anchor_counts = alert_site_counts(&anchor);
    // The two variant sections below are deltas over **v7**, not over the
    // anchor.  K–K ships default-on, so the anchor already plays it: measured
    // from there, `[kokish-kraft]` would be empty and `[multi-stopper]` too
    // (the ask goes inert under K–K, by design), and two tripwires would
    // silently stop watching anything.  From v7 each still describes the
    // change its name claims, and `[their-landy]` above stays the *fielded*
    // anchor delta — which now includes K–K, as it should.
    let mut v7 = anchor;
    v7.competition.multi_kokish_kraft = false;
    let v7_counts = alert_site_counts(&v7);
    let mut search = v7;
    search.competition.multi_stopper_ask = crate::bidding::american::MultiStopperAsk::FitSearch;
    let search_counts = alert_site_counts(&search);
    let mut place = v7;
    place.competition.multi_stopper_ask = crate::bidding::american::MultiStopperAsk::OpenerPlaces;
    let place_counts = alert_site_counts(&place);
    assert_eq!(
        search_counts, place_counts,
        "both stopper continuations must expose the same artificial calls"
    );

    let mut found = default_counts
        .iter()
        .map(|(slug, count)| format!("{slug} {count}\n"))
        .collect::<String>();
    found.push_str("\n[their-landy]\n");
    let slugs: BTreeSet<&str> = default_counts
        .keys()
        .chain(anchor_counts.keys())
        .copied()
        .collect();
    for slug in slugs {
        let before = default_counts.get(slug).copied().unwrap_or_default();
        let after = anchor_counts.get(slug).copied().unwrap_or_default();
        if before != after {
            found.push_str(&format!("{slug} {before} -> {after}\n"));
        }
    }
    found.push_str("\n[multi-stopper]\n");
    let slugs: BTreeSet<&str> = v7_counts
        .keys()
        .chain(search_counts.keys())
        .copied()
        .collect();
    for slug in slugs {
        let before = v7_counts.get(slug).copied().unwrap_or_default();
        let after = search_counts.get(slug).copied().unwrap_or_default();
        if before != after {
            found.push_str(&format!("{slug} {before} -> {after}\n"));
        }
    }
    found.push_str("\n[kokish-kraft]\n");
    let slugs: BTreeSet<&str> = v7_counts
        .keys()
        .chain(anchor_counts.keys())
        .copied()
        .collect();
    for slug in slugs {
        let before = v7_counts.get(slug).copied().unwrap_or_default();
        let after = anchor_counts.get(slug).copied().unwrap_or_default();
        if before != after {
            found.push_str(&format!("{slug} {before} -> {after}\n"));
        }
    }
    assert_eq!(
        found,
        include_str!("../../../tests/fixtures/alert-sites.txt"),
        "the book's alerted call sites moved.  If you authored or retired a \
         convention, give it a row in `src/bidding/card.rs` (or record there \
         why BBA's schema cannot express it), then bless this fixture:\n\n{found}",
    );
}

/// Per-column reading-leak lists over a set of book tries
///
/// A **leak** is an authored rule whose [`Constraint::describe`] names an
/// axis while **no box** of its [`Rule::project_band_union`] band constrains
/// that axis.  Per-box (not hull) on purpose: a disjunction that constrains
/// the axis in every arm — the fit-split's `points | support points` — is a
/// *sound* reading knob-on even though its hull is full, but knob-off the
/// band is a single hull box, so the same predicate degenerates to the
/// original hull check.
///
/// Columns: one per strength gauge (`HCP`, `points`, `support points` —
/// each noun checked against **its own** gauge), `length` (suit-symbol
/// atoms), `suit HCP` ("HCP in ♠" atoms against the per-suit HCP axis),
/// and `support` ("card support for partner", resolved through
/// [`Context::partner_last_suit`]).
///
/// "Names an axis" is sniffed off the rendered atoms — `describe_int_range`
/// puts the noun last, so the describe strings are **load-bearing test
/// infrastructure**: reword a noun and this sniffer must follow.  The
/// exclusions that keep the signal usable: per-suit gauges read "… in ♠"
/// (excluded from `length`; "HCP in ♠" meters on its own `suit HCP`
/// column), partner-facing atoms end in "partner"
/// (excluded from every gauge column), vacuous `0+` floors are ⊤
/// *correctly*, and `points` awards an atom to the most specific noun
/// (`support points` is not a `points` claim).
/// The rule walk `axis_leaks_with` meters over — exact-node or fallback
type RuleWalk = fn(
    &crate::bidding::trie::Trie,
    crate::bidding::context::DecisionProfile,
    &mut dyn FnMut(&[Call], &Context<'_>, &crate::bidding::rules::Rule),
);

fn axis_leaks(
    tries: &[(&str, &crate::bidding::trie::Trie)],
    profile: crate::bidding::context::DecisionProfile,
) -> std::collections::BTreeMap<&'static str, Vec<String>> {
    axis_leaks_with(tries, profile, |trie, profile, visit| {
        for_each_authored_rule(trie, profile, visit);
    })
}

fn axis_leaks_with(
    tries: &[(&str, &crate::bidding::trie::Trie)],
    profile: crate::bidding::context::DecisionProfile,
    walk: RuleWalk,
) -> std::collections::BTreeMap<&'static str, Vec<String>> {
    use crate::bidding::constraint::Description;

    /// Flatten a description tree into its leaf atoms.
    fn atoms(description: &Description, out: &mut Vec<String>) {
        match description {
            Description::Atom(text) => out.push(text.to_string()),
            Description::Not(inner) => atoms(inner, out),
            Description::All(parts) | Description::Any(parts) => {
                for part in parts {
                    atoms(part, out);
                }
            }
            Description::Opaque => {}
        }
    }

    /// A non-vacuous claim of `noun`: `describe_int_range` puts the noun last.
    fn claims(atom: &str, noun: &str) -> bool {
        atom.ends_with(noun) && !atom.starts_with("0+")
    }

    let mut leaks = std::collections::BTreeMap::<&'static str, Vec<String>>::new();
    for &(system, trie) in tries {
        walk(trie, profile, &mut |_, context, rule| {
            let mut leaves = Vec::new();
            atoms(&rule.describe(), &mut leaves);
            let band = rule.project_band_union(context);
            let boxes = band.boxes();
            let text = leaves.join(" | ");
            let entry = format!("{system}: {} :: {text}", rule.call());

            type Vacuous = fn(&Strength) -> bool;
            let gauges: [(&'static str, Vacuous); 3] = [
                ("HCP", |s| s.hcp == Range::FULL_POINTS),
                ("points", |s| s.points == Range::FULL_POINTS),
                ("support points", |s| {
                    s.support_points
                        .iter()
                        .all(|slot| *slot == Range::FULL_POINTS)
                }),
            ];
            for (noun, vacuous) in gauges {
                let named = leaves.iter().any(|atom| {
                    claims(atom, noun) && (noun != "points" || !claims(atom, "support points"))
                });
                if named && boxes.iter().all(|b| vacuous(&b.strength)) {
                    leaks.entry(noun).or_default().push(entry.clone());
                }
            }

            for suit in Suit::ASC {
                let symbol = suit.to_string();
                let named = leaves.iter().any(|atom| {
                    claims(atom, &symbol)
                        // Per-suit gauges read "… in ♠" and meter on their
                        // own columns; "partner's last suit is ♠" is a
                        // *context* claim, not a hand one; "≤13 ♠" is a
                        // deliberate no-op cap (`len(x, ..14)` for gating
                        // symmetry) — all vacuous on the length axis.
                        && !atom.contains(" in ")
                        && !atom.contains("last suit is")
                        && !atom.starts_with("≤13 ")
                });
                if named && boxes.iter().all(|b| b.length(suit) == Range::FULL_LENGTH) {
                    leaks
                        .entry("length")
                        .or_default()
                        .push(format!("{system}: {symbol} {} :: {text}", rule.call()));
                    break;
                }
            }

            for suit in Suit::ASC {
                let noun = format!("HCP in {suit}");
                let named = leaves.iter().any(|atom| claims(atom, &noun));
                if named
                    && (boxes.iter())
                        .all(|b| b.strength.suit_hcp[suit as usize] == Range::FULL_SUIT_HCP)
                {
                    leaks
                        .entry("suit HCP")
                        .or_default()
                        .push(format!("{system}: {suit} {} :: {text}", rule.call()));
                    break;
                }
            }

            if let Some(suit) = context.partner_last_suit() {
                let named = leaves
                    .iter()
                    .any(|atom| claims(atom, "card support for partner"));
                if named && boxes.iter().all(|b| b.length(suit) == Range::FULL_LENGTH) {
                    leaks.entry("support").or_default().push(entry.clone());
                }
            }
        });
    }
    for column in leaks.values_mut() {
        column.sort();
        column.dedup();
    }
    leaks
}

/// E0: book-wide soundness — a finite `eval` implies strict membership of
/// the knob-on projection, forward and band, for every authored rule of
/// the shipped systems.
///
/// This is the safety net under the whole DNF wave: every projection
/// upgrade (complement halves, De Morgan, shape unions, `Support`'s
/// forward box, `tidy`'s pruning) claims *at most* what its gate enforces,
/// and here each claim is replayed against random hands — a hand the rule
/// accepts must lie in some box of the rule's own reading, on **every**
/// gauge ([`Envelope::accepts`]).  A few extreme hands ride along to probe
/// the gauge ceilings (a 37-HCP maximum, a 13-0-0-0 freak).
#[test]
fn authored_rules_eval_within_projection() {
    use crate::bidding::american::american;
    use rand::SeedableRng as _;

    // ponytail: 128 hands is the whole cost dial.  The sweep is ~72s, and
    // measured, that is 110 368 (auction, rule) pairs × 132 hands: ~41s in
    // `Envelope::accepts` (13.9M calls, of which ~6s is re-reading the
    // reading profile out of thread-locals per box), ~29s in `Rule::eval`,
    // and under 1s each in projection and in `Inferences::read` — the reads
    // are memoised per node by `node_context` above, 5 042 of them rather
    // than 1.26M.  So the pool scales the sweep almost linearly and nothing
    // else here is cacheable.  Crank it when hunting a specific leak.
    let mut rng = rand::rngs::StdRng::seed_from_u64(0xE0);
    let mut hands: Vec<Hand> = crate::bidding::verify::random_hands(&mut rng)
        .take(128)
        .collect();
    hands.extend(
        [
            "AKQJ.AKQJ.AKQ.AK",
            "AKQJT98765432...",
            "..AKQJT98765432.",
            "AKQ2.K53.QJ4.T92",
        ]
        .map(|text| text.parse::<Hand>().unwrap_or_else(|_| unreachable!())),
    );

    let mut agreements = crate::bidding::agreements::Agreements::default();
    agreements.decision.reading.envelope_union = true;
    let american = american(&agreements);
    let watermelon = crate::bidding::american::american(&watermelon(agreements));
    let tries: [(&str, &crate::bidding::trie::Trie); 4] = [
        ("american constructive", &american.constructive.0),
        ("american competitive", &american.competitive.0),
        ("american defensive", &american.defensive.0),
        ("watermelon constructive", &watermelon.constructive.0),
    ];

    fn check(
        failures: &mut Vec<String>,
        hands: &[Hand],
        system: &str,
        auction: &[Call],
        context: &Context<'_>,
        rule: &crate::bidding::rules::Rule,
    ) {
        let forward = rule.project_union(context);
        let band = rule.project_band_union(context);
        for &hand in hands {
            if !rule.eval(hand, context).is_finite() {
                continue;
            }
            for (fold, union) in [("project", &forward), ("band", &band)] {
                if !union.boxes().iter().any(|envelope| envelope.accepts(hand))
                    && failures.len() < 16
                {
                    failures.push(format!(
                        "{system}: [{}] {} {fold} excludes accepted hand {hand}",
                        contract_bridge::auction::display_calls(auction),
                        rule.call(),
                    ));
                }
            }
        }
    }

    let mut failures: Vec<String> = Vec::new();
    for (system, trie) in tries {
        for_each_authored_rule(trie, agreements.decision, |auction, context, rule| {
            check(&mut failures, &hands, system, auction, context, rule);
        });
        // The same soundness claim for fallback-authored rules — the layer
        // the exact-node walk cannot see (`docs/ai-bidder/sampled-projection.md`
        // census: the meter blind spot).  Asserts, not pins: soundness has
        // no acceptable nonzero.
        for_each_fallback_rule(
            trie,
            agreements.decision,
            |auction, context, rule| {
                check(&mut failures, &hands, system, auction, context, rule);
            },
            |_, _| {},
        );
    }

    // Phase 1's general soundness gate: the same book-wide claim with the
    // forward strength folds two-sided
    // ([`strength_ceilings`][field@crate::bidding::ReadingProfile::strength_ceilings]).
    //
    // The algebra says this must hold — under the knob the three point
    // gauges' forward fold *is* `project_band`, which the sweep above
    // already replays book-wide, and every combinator builds its forward
    // fold out of its arms' — but "must hold" is exactly the reasoning that
    // put a floor-only ceiling in the book for two years.  A quarter of the
    // hand pool, because the sweep is hand-proportional and this axis only
    // moves the strength bounds: 36 hands over ~110k (auction, rule) pairs
    // still replays every ceiling in the book many times over.
    let ceilinged = &hands[..32.min(hands.len())]
        .iter()
        .copied()
        .chain(hands[hands.len() - 4..].iter().copied())
        .collect::<Vec<Hand>>();
    let mut with_ceilings = agreements.decision;
    with_ceilings.reading.strength_ceilings = true;
    for (system, trie) in tries {
        for_each_authored_rule(trie, with_ceilings, |auction, context, rule| {
            check(&mut failures, ceilinged, system, auction, context, rule);
        });
        for_each_fallback_rule(
            trie,
            with_ceilings,
            |auction, context, rule| {
                check(&mut failures, ceilinged, system, auction, context, rule);
            },
            |_, _| {},
        );
    }

    assert!(
        failures.is_empty(),
        "unsound projections (eval ⊄ reading):\n{}",
        failures.join("\n"),
    );
}

/// Sibling invariant to [`artificial_calls_are_alerted`]: an authored rule that
/// *gates* on an axis must not *read* as ⊤ on that axis.
///
/// The fit-split bug is the motivating case (see
/// `docs/ai-bidder/sampled-projection.md`): `hcp(13..) | (support(3..) &
/// support_points(13..))` is a correct bidding rule that measured as a win, yet
/// its projection says nothing about points at all — `Or::project` is the union,
/// and one box holding a union is the bounding box, so the union is `0..=37`.
/// Nothing errored and no test went red; the reading simply stopped knowing
/// anything and kept a straight face.  The principle this pins down: the
/// machinery may be *imprecise*, but never imprecise **invisibly**.
///
/// The leak notion and its describe-sniffing caveats live on [`axis_leaks`].
/// The walk covers the shipped `american()` books plus the constructive trie
/// with the Watermelon knobs on ([`watermelon`]: 5542, the wide 1♣,
/// Odwrotka, the Multi — the overlays the default walk never sees), and runs
/// **twice**:
///
/// - **union off** ([`ReadingProfile::envelope_union`]) — the legacy reading;
///   the
///   byte-identity guard.  These counts must not move *in either direction*:
///   a fall means a knob-off hull tightened, which is a bidding change that
///   must ship through measurement, not slip in as a refactor.
/// - **knob-on** — the migration meter.  DNF-wave chops drive these toward
///   zero; each re-pin is recorded in `docs/dnf-migration.md`'s ledger.
///
/// **Pinned exactly, not as a `<=` ratchet**: a fix-one-add-one swap cannot
/// hide, at the price of consciously re-pinning (same commit, ledger row)
/// whenever authoring legitimately moves a count.
#[test]
fn authored_calls_read_what_they_gate() {
    use crate::bidding::american::american;

    let american = american(&crate::bidding::agreements::Agreements::default());
    let watermelon = crate::bidding::american::american(&watermelon(
        crate::bidding::agreements::Agreements::default(),
    ));
    let tries: [(&str, &crate::bidding::trie::Trie); 4] = [
        ("american constructive", &american.constructive.0),
        ("american competitive", &american.competitive.0),
        ("american defensive", &american.defensive.0),
        ("watermelon constructive", &watermelon.constructive.0),
    ];

    let mut off_profile = crate::bidding::context::DecisionProfile::default();
    off_profile.reading.envelope_union = false;
    let off = axis_leaks(&tries, off_profile);
    let mut on_profile = off_profile;
    on_profile.reading.envelope_union = true;
    let on = axis_leaks(&tries, on_profile);

    // (column, knob-off pin, knob-on pin) — re-pins go in the
    // docs/dnf-migration.md ledger.  Chop G drove every knob-on column to
    // **zero**: comparative staircases, reroute `envelope_union_upgrade` boxes,
    // `top_honors`/`Points` gauge floors, and `Balanced`'s unbalanced
    // complement.  Knob-off pins are the byte-identity guard; `length`
    // dropped 71 → 59 when the sniffer stopped counting context claims
    // ("partner's last suit is ♠") and deliberate no-op caps ("≤13 ♠") —
    // a meter-precision change, not a reading change (the dump diff
    // stayed clean).  The 2026-07-25 `Points13` gate default (the major
    // no-fit 2/1 now gauges `points(13..)`, not `hcp(13..)`) swaps six
    // legacy-`Or` leaks from HCP (17 → 11) to points (3 → 9); the knob-on
    // The envelope-union box pins both axes exactly, so both knob-on columns stay 0.
    let pinned: [(&str, usize, usize); 6] = [
        // 11/0 → 20/9 when the queen relay went default-on (2026-08-02).
        // The nine new leaks are the same three calls in each column —
        // the asker's continuations over a 1430 answer, which *gate* on
        // `19+ HCP` (the grand-zone strength bar) but *read* as keycard
        // counts and "the queen cannot change the call".  The reading is
        // the honest one; the HCP conjunct is a strength floor that the
        // reading deliberately does not project, so the meter scores it a
        // leak.  **Recorded, not resolved** — closing it means either
        // projecting the strength bar (which would over-narrow partner's
        // hand at every keycard answer) or dropping it (which would let
        // the relay fire without the values).  See
        // docs/ai-bidder/bba-kickback.md §7.7.
        // 20/9 → 24/13 when `notrump.two_notrump_super_accept` shipped
        // (2026-11-23): the same `19+ HCP` bar on the `5♦` queen relay of
        // `asker_after_5c_facing_strong`, per major, in the two
        // constructive columns.
        ("HCP", 24, 13),
        // 59 → 65 when the diamond splinters after `1NT - 2NT` went
        // default-on (2026-08-13).  The six are the same two calls (`3♥`,
        // `3♠`) in each of american constructive/defensive and the (then-)Dutch trie: they
        // gate on the `2NT` transfer's shape class, whose `6+ ♦ | 5+ ♦ & 4+
        // ♣` disjunction the legacy hull cannot pin on the length axis.
        // Knob-on stays 0 — the envelope union projects the union exactly,
        // which is the whole point of the DNF migration.
        // 65 → 67 and points 9 → 11 when the two Michaels preferences
        // acquired their exact `!(10+ points & 3+ trumps)` readings.  The
        // legacy hull cannot preserve either disjunct; envelope union does.
        // 67 → 75 when N3's `1NT (3x)` table shipped default-on (2026-08-18):
        // its seven natural-suit rules gate `at_least_as_long`, a comparative
        // staircase the legacy hull cannot pin on the length axis, and its
        // takeout `X` over a minor gates the `4+ ♥ | 4+ ♠` disjunction.  The
        // fielded reading is unaffected — `envelope_union` ships on and its
        // column stays 0, which is what the migration bought.
        // 75 → 85 when opener's three N3 answer tables took the same guard
        // (2026-08-19): five rules per major (`3+`/`4+`/`4+ & 17+ points`
        // tolerance and jump rungs of the double answer, the `5+` rung of the
        // four-level-minor answer) now gate `at_least_as_long` against the
        // rival major, so a 5-4 answers in its five-carder instead of losing
        // the cross-call weight tie to the call encoding.  Same staircase, same
        // blind spot, knob-on still 0.
        // 85 → 88 when the supported minor-transfer slam try admitted the
        // `5+ ♦ & 4+ ♣` arm already promised by `2NT`: the same `4♦`
        // rule appears in american constructive/defensive and the (then-)Dutch trie.  The
        // legacy hull loses the disjunction; envelope union keeps it exact.
        // 88 → 86 when the natural jump shifts replaced Meckstroth as the
        // default (2026-09-27): the adjunct's `5+ ♣ | 5+ ♦` opener shape-out
        // `3NT` left the american constructive and defensive tries.
        // 86 → 88 when `notrump.strong_two_notrump_floors` shipped
        // (2026-10-01): over the `2♣` rebid's `2NT` the 3-level Stayman is
        // its own rule (`3+ HCP`, not `5+`), the same not-4333 leak metered
        // once more in the american and Watermelon constructive tries.
        // Knob-on stays 0.
        // 88 → 90 when `response.two_over_one_minor_before_spades` shipped
        // (2026-10-05): `1♥ - 1♠` withholds the game force with four spades
        // and a longer minor, `!(≤4 ♠ & 13+ points & (5+ ♣ | (5+ ♦ & ≤3
        // ♣)))`, a negated disjunction the legacy hull cannot keep, metered
        // in the american and Watermelon constructive tries.  Knob-on stays 0.
        // 90 → 92 when `rebid.heart_rebid_invite_accept` shipped (2026-10-07):
        // opener's `4♥` over `1♥ - 1♠ - 2♥ - 3♥` is `13+ points | (7+ ♥ & 12+
        // points)`, whose seven-heart arm the legacy hull cannot keep (opener
        // has shown six already), in the same two tries.  Knob-on stays 0.
        // 92 → 96 when `defense.xx_dont_runout` shipped with `Longer`
        // (2026-10-21): the forcing pass, `2♠` and the `2♣`/`2♦` two-suiters
        // at `(1NT) X (XX)` exclude the major-first hands, a negated
        // disjunction past the legacy hull, in the american defensive try.
        // Knob-on stays 0.
        // 96 → 120 when `rebid.xyz_notrump_invite_floor` 11 shipped
        // (2026-11-06): XYZ's `2♣` and `Pass` at the six `1x - 1y - 1NT`
        // nodes split the 10-count on a disjunction of suit invites, `Pass`
        // on its negation, past the legacy hull, in the american and
        // Watermelon constructive tries.  Knob-on stays 0.
        // 120 → 124 when `rebid.major_jump_rebid_shape` shipped (2026-11-07):
        // opener's `4M` over `3M - 3NT` on seven, or on six with a singleton
        // or void (`7+ | 6+ & shortness_outside`), is a disjunction past the
        // legacy hull, in the american and Watermelon constructive tries.
        // Knob-on stays 0.
        // 124 → 128 when `rebid.minor_jump_shift_answers` shipped
        // (2026-11-07): responder's `5m` over `1m - 1M - 3x` (`4+ m &
        // shortness_outside`, a singleton or void in any side suit) is a
        // disjunction past the legacy hull, in the american and Watermelon
        // constructive tries.  Knob-on stays 0.
        // 128 → 132 when `rebid.minor_jump_shift_slam` shipped (2026-11-07):
        // responder's `4NT` raise of a major second suit (`4+ M & (13+ |
        // 11+ & not 4333)`) negates the flat shape past the legacy hull, in
        // the ♥ and ♠ lanes of the american and Watermelon constructive
        // tries.  Knob-on stays 0.
        // 132 → 134 when `rebid.spade_raise_game` shipped (2026-11-09):
        // `4♠` over `1♥ - 1♠ - 2♠` on `11+ | (5+ ♠ & 10+)`, a length term
        // inside a disjunction, in the american and Watermelon constructive
        // tries.  Knob-on stays 0.
        // 134 → 140 when `rebid.spade_raise_splinter` shipped (2026-11-10):
        // responder's `4NT` over each of the three splinter suits asks on a
        // lower points ladder with `5+ ♠`, a length term inside a
        // disjunction, in the american and Watermelon constructive tries.
        // Knob-on stays 0.
        // 140 → 146 when `rebid.heart_raise_splinter` shipped (2026-11-11):
        // the same `4NT` ladder with `5+ ♥` over the four heart splinters,
        // in the american and Watermelon constructive tries.  Knob-on stays 0.
        // 146 → 148 when `response.heart_spade_strong_jump_shift` shipped
        // (2026-11-29): opener's `3♦` over `1♥ - 2♠` on `5+ ♦ | (4+ ♦ & ≤3
        // ♣)`, a club term inside a disjunction, in the american and
        // Watermelon constructive tries.  Knob-on stays 0.
        // 148 → 188 when `defense.responsive_overcall_enabled` shipped
        // (2026-11-29): overcaller's fit answers to the responsive double
        // break a tie between doubler's suits with `at least as long as` /
        // `longer than`, a relative term the band cannot hold; each answer
        // still reads its 4+ suit.  Knob-on stays 0.
        ("length", 188, 0),
        // 11 → 13 when `rebid.spade_jump_rebid_invite` shipped (2026-11-25):
        // opener's `4♠` over `1♥ - 1♠ - 2m - 3♠` on `3+ ♠ | (2+ ♠ & 13+)`, a
        // points term inside a disjunction, in the american and Watermelon
        // constructive tries.  Knob-on stays 0.
        ("points", 13, 0),
        // 0/0 measured at birth (2026-07-25): every `suit_hcp` gate the
        // walk reaches (Ogust, the Lebensohl trap pass) is `&`-chained, and
        // the exact base-axis projection is ungated, so even the knob-off
        // hull keeps the band.  The `Or`-shaped gates (UVU double, penalty
        // X, SOS runouts) are wired as `Fallback::classify` and the walk
        // never sees them — a pre-existing meter blind spot on EVERY
        // column, recorded in docs/dnf-migration.md.
        // 0 → 6 knob-off when `rebid.spade_raise_splinter` shipped
        // (2026-11-10): responder's `4NT` over each of the three splinter
        // suits gates on K/Q/J waste there, an ace-or-not `Or` of `suit_hcp`
        // bands on an exact node, in the american and Watermelon constructive
        // tries.  Knob-on stays 0.  6 → 12 when `rebid.heart_raise_splinter`
        // shipped (2026-11-11): the same gate over the heart splinters, its
        // `♠` waste new.  Knob-on stays 0.
        ("suit HCP", 12, 0),
        // 84 → 107 when the direct-seat `(≤2♠)` guard became one exact
        // table per overcall (2026-08-06): its 23 cue/raise rules — the
        // same rules, the same hulls — moved from the fallback layer
        // (where this walk never saw them, and where the fallback sibling
        // metered them under the guard-key context whose
        // `partner_last_suit()` is `None`, sniffing no support atom) onto
        // exact `1x (overcall)` nodes where the support axis is live.
        // The knob-on column stays 0: the envelope union projects support
        // exactly.  107 → 115 when the C6 batch (negX answer, strong-two
        // competition, high-overcall, free-bid answer) followed the same
        // guard-to-exact path: eight raise rules of the answer tables
        // surface identically.  Ledger rows in docs/dnf-migration.md.
        // 115 → 116 when the Dutch system was retired into knobs
        // (2026-09-24): the walk's fourth trie became american with the
        // Watermelon knobs on, whose wide-1♣ response table keeps
        // american's preemptive `3♣` raise (`5+ support & ≤9 support
        // points`), so that rule is metered twice where the old Dutch
        // table, which had no raise, metered it once.  Knob-on stays 0.
        // 116 → 118 when Reverse Drury shipped default-on (2026-10-01):
        // the passed-hand `2♣!` (`3+ support & 10+ support points`) on
        // each major's passed-hand responder table.  Knob-on stays 0.
        // 118 → 121 when `decision.strong_two_waiting` shipped (2026-10-01):
        // the double negative's raises (`4+ support` at `2♣ - 2♥ - x`) left
        // and the waiting raises over `2♣ - 2♦ - 2M` (`3M` on 4+ HCP, `4M`
        // on 0–3) arrived, in the american and Watermelon constructive
        // tries.  Knob-on stays 0.
        // 121 → 125 when `rebid.strong_two_positive` shipped (2026-10-01):
        // the bare `3+ support` gates below a natural positive — opener's
        // `4NT` ask for responder's major and responder's `4M` raise of
        // opener's — in the same two tries.  Knob-on stays 0.
        // 125 → 131 when `rebid.spade_raise_splinter` shipped (2026-11-10):
        // opener's splinters over `1x - 1♠` (`4+ support`, the `4♠` raise's
        // points, shortness) in the same two tries.  Knob-on stays 0.
        // 131 → 133 when `rebid.heart_raise_splinter` shipped (2026-11-11):
        // the `3♠` splinter over `1m - 1♥` in the same two tries; the `4m`
        // splinters' text was already metered.  Knob-on stays 0.
        ("support", 133, 0),
        ("support points", 18, 0),
    ];
    let count = |leaks: &std::collections::BTreeMap<&str, Vec<String>>, column| {
        leaks.get(column).map_or(0, Vec::len)
    };
    let dump = |leaks: &std::collections::BTreeMap<&str, Vec<String>>, column| {
        leaks.get(column).map_or_else(String::new, |v| v.join("\n"))
    };
    let mut mismatches = Vec::new();
    for (column, pin_off, pin_on) in pinned {
        let (got_off, got_on) = (count(&off, column), count(&on, column));
        if got_off != pin_off || got_on != pin_on {
            mismatches.push(format!(
                "{column}: knob-off {got_off} (pinned {pin_off}), \
                 knob-on {got_on} (pinned {pin_on})\n\
                 --- knob-off ---\n{}\n--- knob-on ---\n{}",
                dump(&off, column),
                dump(&on, column),
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "axis leak counts moved:\n{}",
        mismatches.join("\n\n"),
    );
}

/// The fallback-layer twin of [`authored_calls_read_what_they_gate`]: the
/// same axis-leak meter over every rule wired through a guarded
/// [`Fallback::classify`][crate::bidding::fallback::Fallback::classify] —
/// the layer the exact-node walk cannot see (every contested convention:
/// UVU, penalty-X and SOS runouts, transfer competition).
///
/// Pinned exactly like its sibling, in a **separate table** so the
/// exact-node pins never re-pin for fallback churn.  Pin-first discipline:
/// the initial nonzero counts *are* the worklist
/// (`docs/ai-bidder/sampled-projection.md`), not failures to fix before
/// landing the meter.  The opaque census below is the residue even this
/// walk cannot meter — closures with no `as_rules()` — pinned with labels
/// so a new dark classifier is a conscious act; that list is the
/// conversion worklist for the pass-reading campaign.
#[test]
fn fallback_rules_read_what_they_gate() {
    use crate::bidding::american::american;

    let american = american(&crate::bidding::agreements::Agreements::default());
    let watermelon = crate::bidding::american::american(&watermelon(
        crate::bidding::agreements::Agreements::default(),
    ));
    let tries: [(&str, &crate::bidding::trie::Trie); 4] = [
        ("american constructive", &american.constructive.0),
        ("american competitive", &american.competitive.0),
        ("american defensive", &american.defensive.0),
        ("watermelon constructive", &watermelon.constructive.0),
    ];
    let walk: RuleWalk = |trie, profile, visit| {
        for_each_fallback_rule(trie, profile, visit, |_, _| {});
    };

    let mut off_profile = crate::bidding::context::DecisionProfile::default();
    off_profile.reading.envelope_union = false;
    let off = axis_leaks_with(&tries, off_profile, walk);
    let mut on_profile = off_profile;
    on_profile.reading.envelope_union = true;
    let on = axis_leaks_with(&tries, on_profile, walk);

    // Pinned at birth (2026-07-27) — the meter getting honest, not a
    // regression: these are the worklist the exact-node walk never saw.
    // The knob-on residue (14 HCP, 19 length, 2 points) is dominated by
    // the competitive free-bid/responsive-double package and the 4NT
    // quantitative fallback; `suit HCP`'s two knob-off leaks (the UVU
    // double) already close knob-on.  Re-pins ride the
    // docs/dnf-migration.md ledger like the sibling's.
    //
    // `points` went 2 → 8 → **0** over 2026-08-02.  All three numbers are
    // one mechanism: the keycard ask carried
    // `announced(slam_entry_reached(), points(11..))`, whose *agreement*
    // half is pure disclosure — the judgment is the support-point entry
    // bar, so the 11 was never a gate on anything.  Two leaks while only
    // 4NT asked, eight once kickback added three more asks across the two
    // constructive columns, and none at all once `set_rkcb_announce` was
    // deleted for announcing a floor the ask does not honour.  Deleting a
    // false announcement closed the leak outright rather than deferring
    // it, which is why this row is not on the §7.7 worklist with the
    // sibling's nine HCP-axis leaks.
    let pinned: [(&str, usize, usize); 6] = [
        ("HCP", 14, 14),
        // 28/19 → 9/0 when the direct-seat `(≤2♠)` guard became exact
        // per-overcall nodes (2026-08-06) and left this walk: 19 of the
        // knob-off leaks and the *entire* knob-on residue were its
        // negative-double/free-bid arms — the named OR-projection wall.
        // Per column each table keeps a single arm, so the wall does not
        // reappear in the exact-node sibling's length row (59 holds).
        // Ledger row in docs/dnf-migration.md.
        // 9 → 10 when the Dutch system was retired into knobs (2026-09-24):
        // the fourth trie now carries the Multi `2♦` overlay, whose rebase
        // fallbacks the old default-off Dutch walk never compiled.  Knob-on
        // stays 0.
        // 10 → 11 when `defense.nt_overcall_stayman_doubled` shipped
        // (2026-12-18): the Stayman bidder's `XX` re-ask on `4+ ♥ | 4+ ♠`,
        // the twin of the one over our own `1NT`, in the american defensive
        // try.  Knob-on stays 0.
        ("length", 11, 0),
        ("points", 0, 0),
        ("suit HCP", 2, 0),
        ("support", 0, 0),
        ("support points", 0, 0),
    ];
    let count = |leaks: &std::collections::BTreeMap<&str, Vec<String>>, column| {
        leaks.get(column).map_or(0, Vec::len)
    };
    let dump = |leaks: &std::collections::BTreeMap<&str, Vec<String>>, column| {
        leaks.get(column).map_or_else(String::new, |v| v.join("\n"))
    };
    let mut mismatches = Vec::new();
    for (column, pin_off, pin_on) in pinned {
        let (got_off, got_on) = (count(&off, column), count(&on, column));
        if got_off != pin_off || got_on != pin_on {
            mismatches.push(format!(
                "{column}: knob-off {got_off} (pinned {pin_off}), \
                 knob-on {got_on} (pinned {pin_on})\n\
                 --- knob-off ---\n{}\n--- knob-on ---\n{}",
                dump(&off, column),
                dump(&on, column),
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "fallback axis leak counts moved:\n{}",
        mismatches.join("\n\n"),
    );

    // The opaque census: `Fallback::classify` installations whose
    // classifier exposes no rules.  Counts installations (a shared entry
    // under seat-fanned prefixes rows once per node key), labelled by the
    // guard's describe().
    let mut opaque = Vec::new();
    for (system, trie) in tries {
        for_each_fallback_rule(
            trie,
            crate::bidding::context::DecisionProfile::default(),
            |_, _, _| {},
            |auction, label| {
                opaque.push(format!(
                    "{system}: [{}] guard: {}",
                    contract_bridge::auction::display_calls(auction),
                    label.unwrap_or_else(|| "<unlabelled>".into()),
                ));
            },
        );
    }
    opaque.sort();
    // Census at birth (2026-07-27), the residue worklist for the
    // pass-reading campaign: the seat-fanned `[1NT 2♣]`
    // competition-over-Stayman closure (×4), and the two root `(always)`
    // catch-alls — the competitive and defensive floor layers, exactly the
    // `Fallback::classify` blind spot the ⊤-census named.  Converting one
    // to `Rules` shrinks this pin and grows the metered tables above.
    assert_eq!(
        opaque.len(),
        6,
        "opaque classify-fallback census moved (re-pin consciously):\n{}",
        opaque.join("\n"),
    );
}

/// The same alert invariant, but for the opt-in Gladiator book (off by default,
/// so the walk above never sees it).  A Gladiator artificial call added without
/// `.alert(...)` fails here.
#[test]
fn gladiator_artificial_calls_are_alerted() {
    use crate::bidding::american::american;

    let mut agreements = crate::bidding::agreements::Agreements::default();
    agreements.decision.reading.nt_overcall_gladiator = true;
    let system = american(&agreements);

    assert_all_alerted(
        "Gladiator",
        unalerted_artificial("defensive", &system.defensive.0, agreements.decision),
    );
}

/// The shipped agreements with every Watermelon knob on: the 5542 partition,
/// the wide 1♣ and its relay, Odwrotka, and the Multi `2♦` in its champion
/// variant — the constructive overlays the default walk never sees.
pub(crate) fn watermelon(
    mut agreements: crate::bidding::agreements::Agreements,
) -> crate::bidding::agreements::Agreements {
    agreements.opening.five_five_four_two = true;
    agreements.opening.wide_one_club = true;
    agreements.opening.multi_two_diamonds = true;
    agreements.rebid.odwrotka = true;
    agreements
}

/// The same alert invariant for the Watermelon overlays' constructive book
/// (5542, the wide 1♣, Odwrotka), which the default walk never sees.
#[test]
fn watermelon_artificial_calls_are_alerted() {
    use crate::bidding::american::american;

    let mut agreements = watermelon(crate::bidding::agreements::Agreements::default());
    agreements.opening.multi_two_diamonds = false;
    let system = american(&agreements);
    assert_all_alerted(
        "Watermelon",
        unalerted_artificial("constructive", &system.constructive.0, agreements.decision),
    );
}

/// The same alert invariant for Strawberry Polish Club's own books, which
/// the default walk never sees.
#[test]
fn strawberry_artificial_calls_are_alerted() {
    let agreements = crate::bidding::agreements::Agreements::default();
    let system = crate::bidding::strawberry::strawberry(&agreements);
    for (label, trie) in [
        ("constructive", &system.constructive.0),
        ("competitive", &system.competitive.0),
    ] {
        assert_all_alerted(
            "Strawberry",
            unalerted_artificial(label, trie, agreements.decision),
        );
    }
}

/// The same alert invariant for the opt-in Multi `2♦`, in **both** variants
///
/// The default walk has the Multi knob off, so it never sees a single Multi
/// row.  An unalerted artificial call here would be the phantom-diamond
/// disaster the invariant exists to prevent — the whole point of the `2♦` is
/// that opener has no diamonds.
#[test]
fn multi_artificial_calls_are_alerted() {
    use crate::bidding::american::american;

    for champion in [false, true] {
        let mut agreements = crate::bidding::agreements::Agreements::default();
        agreements.opening.multi_two_diamonds = true;
        agreements.opening.multi_two_diamonds_champion = champion;
        let system = american(&agreements);
        assert_all_alerted(
            if champion {
                "Multi 2♦ (champion)"
            } else {
                "Multi 2♦ (BBA-verbatim)"
            },
            unalerted_artificial("constructive", &system.constructive.0, agreements.decision),
        );
    }
}

/// The same alert invariant for the opt-in New Minor Forcing book (off by
/// default, so the shipped-system walk never sees it).  Guards the one
/// artificial call NMF adds — responder's `2`-of-the-new-minor checkback —
/// against losing its `.alert(...)` and reading as a phantom minor suit.
#[test]
fn new_minor_forcing_artificial_calls_are_alerted() {
    use crate::bidding::american::american;

    let mut agreements = crate::bidding::agreements::Agreements::default();
    agreements.rebid.new_minor_forcing = true;
    let system = american(&agreements);

    assert_all_alerted(
        "New Minor Forcing",
        unalerted_artificial("constructive", &system.constructive.0, agreements.decision),
    );
}

/// The same alert invariant for the opt-in choice-of-games 3NT and 2/1
/// fit-leg books (off by default, so the shipped-system walk never sees
/// them).
#[test]
fn choice_of_games_artificial_calls_are_alerted() {
    use crate::bidding::american::american;

    let mut agreements = crate::bidding::agreements::Agreements::default();
    agreements.response.major_choice_of_games = true;
    let system = american(&agreements);

    assert_all_alerted(
        "choice-of-games",
        unalerted_artificial("constructive", &system.constructive.0, agreements.decision),
    );
}

/// The same alert invariant for the opt-in **European** 1NT minor scheme — the
/// opponent model in [`european`][crate::bidding::american::notrump::european].
///
/// `artificial_calls_are_alerted` walks `american()` at the Puppet default and
/// never sees a European row, which is how that scheme's club-transfer
/// continuations kept an unalerted rung for months.
#[test]
fn european_minors_artificial_calls_are_alerted() {
    use crate::bidding::american::{EUROPEAN, american};

    let mut agreements = crate::bidding::agreements::Agreements::default();
    agreements.decision.reading.notrump_minors = EUROPEAN;
    let system = american(&agreements);

    assert_all_alerted(
        "European minors",
        unalerted_artificial("constructive", &system.constructive.0, agreements.decision),
    );
}

/// `reading.completion_alerts` (né `lebensohl_completion_alert`) — the forced `3♣` completion of a
/// sohl `2NT` relay is a puppet, but constrained `hcp(0..)` it projects
/// nothing, dodges the artificiality witness, and (unalerted) is read by the
/// natural walk as a **club holding**.  The knob alerts it, which decodes it
/// as ⊤ and suppresses the club read.
///
/// Asserted in the lane where the defect is *live*: advance-sohl, where our
/// side did not open and no notrump-structure blanket applies.  (After our
/// own `1NT` opening the whole structure is already walk-blanketed, so the
/// same completion is latent there under every minors scheme.)
#[test]
fn lebensohl_completion_alert_suppresses_the_club_reading() {
    use crate::bidding::inference::envelope::Range;

    // (2♠) X - 2NT - 3♣ -: their weak two, our takeout double, the advancer's
    // sohl relay, and partner's forced completion; advancer to act.
    let auction = [
        bid(2, Strain::Spades),
        Call::Double,
        Call::Pass,
        bid(2, Strain::Notrump),
        Call::Pass,
        bid(3, Strain::Clubs),
        Call::Pass,
    ];
    let mut arm = crate::bidding::agreements::Agreements::default();

    // On: the double claimed no shape, and the puppet claims none either.
    arm.decision.reading.completion_alerts = true;
    let on = read_booked_with(&arm, &auction);
    assert_eq!(on.partner().length(Suit::Clubs), Range::FULL_LENGTH);

    // Off — the shipped default — is the defect this knob exists to fix: the
    // forced completion reads as four real clubs.
    arm.decision.reading.completion_alerts = false;
    let off = read_booked_with(&arm, &auction);
    assert_eq!(off.partner().length(Suit::Clubs), Range::new(4, 13));
}

/// N4e's floorless escape must stay out of `(1x) 1NT (2♦)`.
///
/// Their `(2♦)` there is a response to their own one-suit opening, never the
/// Multi `their.two_diamonds_multi` declares — but the systems-on strip
/// re-reads the lane against the competition book, whose `1NT (2♦)` leg is
/// chosen Multi-or-natural at *build* time, so clearing the profile flag
/// cannot un-compile the Multi table.  It published the escape and the
/// inference-aware floor bid it: 26 of 260 divergent boards foreign on the
/// campaign's isolation gate, replicated 27/267 on a second seed
/// (`docs/one-notrump-competitive.md` §N4e).  The strip declines this one
/// shape now, so the knob is invisible here — and still live in the lane it
/// owns.
#[test]
fn multi_weak_escape_stays_out_of_the_overcall_lane() {
    let mut base = crate::bidding::agreements::Agreements::default();
    base.decision.their.two_diamonds_multi = true;
    base.competition.multi_weak_escape = None; // pinned: the escape is default-on since 2026-08-22
    let mut armed = base;
    armed.competition.multi_weak_escape = Some(6);

    // `(1♥) 1NT (2♦) 2♠ (3♦)` and its minor twin: both foreign-board shapes
    // off the gate. The knob must not move a single range.
    let overcall_lane: [&[Call]; 2] = [
        &[
            bid(1, Strain::Hearts),
            bid(1, Strain::Notrump),
            bid(2, Strain::Diamonds),
            bid(2, Strain::Spades),
            bid(3, Strain::Diamonds),
        ],
        &[
            bid(1, Strain::Clubs),
            bid(1, Strain::Notrump),
            bid(2, Strain::Diamonds),
            bid(2, Strain::Hearts),
            bid(3, Strain::Clubs),
        ],
    ];
    for auction in overcall_lane {
        assert_eq!(
            read_booked_with(&base, auction),
            read_booked_with(&armed, auction),
            "the escape leaked into the 1NT-overcall lane: {auction:?}",
        );
    }

    // The lane the package does own — our `1NT` *opening* — still moves.
    let opening_lane = [
        bid(1, Strain::Notrump),
        bid(2, Strain::Diamonds),
        bid(2, Strain::Spades),
        bid(3, Strain::Diamonds),
    ];
    assert_ne!(
        read_booked_with(&base, &opening_lane),
        read_booked_with(&armed, &opening_lane),
        "the escape stopped reading in the lane it owns",
    );
}

/// The Multi advance ladder: every rung of their pass-or-correct suppresses
/// the phantom suit it names.
///
/// Measured (`probe-bba-constraints --mode custom --seat 3 --calls
/// "1NT 2♦ 2♠"`, 6000 hands): their `3♥` is **♥ 2–5, median 3** — so the
/// natural walk's `♥ 6..13` is false across most of the band — and their `4♦`
/// names no diamonds at all.  Suppression only: the `♥3+ & ♠3+` claim a first
/// build published on the jump rungs is refuted by the same probe (`3♥` is
/// `♠ 2–4`) and measured negative in all eight A/B cells.
#[test]
fn multi_advance_ladder_suppresses_the_whole_ladder() {
    use crate::bidding::inference::Relative;

    let mut base = crate::bidding::agreements::Agreements::default();
    base.decision.their.two_diamonds_multi = true;
    base.decision.reading.their_multi_reading = true;
    let mut armed = base;
    armed.decision.reading.their_multi_advance_reading = true;

    // The advancer is RHO from the seat about to act.
    let advance = |level, strain| {
        [
            bid(1, Strain::Notrump),
            bid(2, Strain::Diamonds),
            Call::Double,
            bid(level, strain),
        ]
    };

    for (level, strain, suit) in [
        (3, Strain::Hearts, Suit::Hearts),
        (3, Strain::Spades, Suit::Spades),
        (4, Strain::Clubs, Suit::Clubs),
        (4, Strain::Diamonds, Suit::Diamonds),
    ] {
        let auction = advance(level, strain);
        assert_ne!(
            read_booked_with(&base, &auction)
                .get(Relative::Rho)
                .length(suit),
            Range::FULL_LENGTH,
            "the shipped reader invents {suit} on their {level}{strain:?}",
        );
        assert_eq!(
            read_booked_with(&armed, &auction)
                .get(Relative::Rho)
                .length(suit),
            Range::FULL_LENGTH,
            "the phantom {suit} must be gone on their {level}{strain:?}",
        );
    }

    // No positive claim rides on any rung — refuted by probe and by A/B.
    let jump = advance(3, Strain::Hearts);
    let rho = *read_booked_with(&armed, &jump).get(Relative::Rho);
    assert_eq!(rho.length(Suit::Spades), Range::FULL_LENGTH);
    assert_eq!(rho.strength.points, Range::FULL_POINTS);

    // The two-level preference is already covered by the shipped reader.
    let two = advance(2, Strain::Hearts);
    assert_eq!(
        read_booked_with(&base, &two).get(Relative::Rho),
        read_booked_with(&armed, &two).get(Relative::Rho),
        "the knob must not move the rung the shipped reader already covers",
    );
}

/// Our values double of their declared Multi is authored `hcp(6..)`, but the
/// generic `DoubleStyle` reader publishes the flat 8+ for every `1NT (2X) X`.
///
/// Pinned to the **v7** table: shipped K–K authors that double at `hcp 8+`,
/// which coincides with the `DoubleStyle` floor, so under the default the two
/// readings agree and the case cannot tell them apart.  v7 is the lane where
/// the authored floor and the generic one differ, so it is the lane that
/// proves the knob reads the authored one.
#[test]
fn multi_values_double_reads_its_own_floor() {
    let mut base = crate::bidding::agreements::Agreements::default();
    base.decision.their.two_diamonds_multi = true;
    base.competition.multi_kokish_kraft = false;
    base.decision.reading.their_multi_reading = true;
    let mut armed = base;
    armed.decision.reading.their_multi_double_reading = true;

    // `1NT (2♦) X -` — opener reads partner's double.
    let multi = [
        bid(1, Strain::Notrump),
        bid(2, Strain::Diamonds),
        Call::Double,
        Call::Pass,
    ];
    assert_eq!(
        read_booked_with(&base, &multi)
            .partner()
            .strength
            .points
            .min,
        8
    );
    assert_eq!(
        read_booked_with(&armed, &multi)
            .partner()
            .strength
            .points
            .min,
        6,
        "the Multi values double is authored hcp(6..), not the DoubleStyle 8",
    );

    // A natural overcall is untouched: that double really is 8+.
    let natural = [
        bid(1, Strain::Notrump),
        bid(2, Strain::Spades),
        Call::Double,
        Call::Pass,
    ];
    assert_eq!(
        read_booked_with(&base, &natural).partner(),
        read_booked_with(&armed, &natural).partner(),
        "the knob must fire only on the declared Multi",
    );
}

// ── The per-call reading channel (v7 tokens) ─────────────────────────────────

/// Every per-call union must be *sound*: a call's own claim can only be wider
/// than the seat fold that composed it with the rest of that seat's calls.
///
/// This is the invariant a v7 token rests on.  If it failed, a token would tell
/// the net something the reading itself denies.
#[test]
fn per_call_unions_are_sound_against_the_seat_fold() {
    let auctions: [&[Call]; 6] = [
        // Stayman, then a transfer — two artificial calls with real content.
        &[bid(1, Strain::Notrump), Call::Pass, bid(2, Strain::Clubs)],
        &[
            bid(1, Strain::Notrump),
            Call::Pass,
            bid(2, Strain::Diamonds),
        ],
        // A natural constructive auction.
        &[
            bid(1, Strain::Spades),
            Call::Pass,
            bid(2, Strain::Spades),
            Call::Pass,
        ],
        // Landy over their notrump, and a Michaels cue.
        &[bid(1, Strain::Notrump), bid(2, Strain::Clubs)],
        &[bid(1, Strain::Spades), bid(2, Strain::Spades)],
        // The systems-on strip lane: our overcall of their opening.
        &[
            bid(1, Strain::Diamonds),
            bid(1, Strain::Notrump),
            Call::Pass,
            bid(2, Strain::Clubs),
        ],
    ];

    for auction in auctions {
        let reading = read_booked(auction);
        for index in 0..auction.len() {
            let Some(union) = reading.call_union(index) else {
                continue;
            };
            let who = relative_of(auction.len(), index);
            let seat = reading.announced(who);
            let hull = union.hull();
            // The seat's fold is this call intersected with its siblings, so it
            // is contained in this call's own claim on every axis.
            for suit in Suit::ASC {
                assert!(
                    hull.length(suit).min <= seat.length(suit).min
                        && hull.length(suit).max >= seat.length(suit).max,
                    "call {index} of {auction:?} claims {:?} in {suit:?}, \
                     tighter than the {who:?} fold {:?}",
                    hull.length(suit),
                    seat.length(suit),
                );
            }
            assert!(
                hull.strength.points.min <= seat.strength.points.min
                    && hull.strength.points.max >= seat.strength.points.max,
                "call {index} of {auction:?} claims {:?} points, tighter than \
                 the {who:?} fold {:?}",
                hull.strength.points,
                seat.strength.points,
            );
        }
    }
}

/// The channel reads each call **alone**: in `1♠ - 2♠`, the opening carries
/// its own five spades and 11-21, the raise carries three-card support and no
/// range, and neither is contaminated by the other.
#[test]
fn per_call_unions_read_each_call_alone() {
    let auction = [
        bid(1, Strain::Spades),
        Call::Pass,
        bid(2, Strain::Spades),
        Call::Pass,
    ];
    let reading = read_booked(&auction);

    let opening = reading
        .call_union(0)
        .expect("a 1♠ opening is authored")
        .hull();
    assert_eq!(opening.length(Suit::Spades), Range::new(5, 13));
    assert_eq!(opening.strength.points, Range::new(11, 21));

    // The raise promises support and says nothing about the opener's range —
    // the seat fold would have carried 11-21 here; this call alone does not.
    let raise = reading.call_union(2).expect("a raise is authored").hull();
    assert_eq!(raise.length(Suit::Spades), Range::new(3, 13));
    assert_eq!(raise.strength.points, Range::FULL_POINTS);
    assert!(reading.call_authored(2) && !reading.call_artificial(2));

    // A pass is never `authored` (the mask records `!is_pass`), whatever band
    // the pass gate gave it — and here it gave one.
    assert!(!reading.call_authored(1) && !reading.call_artificial(1));
    assert_eq!(
        reading
            .call_union(1)
            .expect("the pass gate bands a pass")
            .hull()
            .strength
            .points,
        Range::new(0, 19)
    );
}

/// A transfer is the artificial witness: it promises a suit it did not name.
#[test]
fn per_call_reads_a_transfer_as_its_target_suit() {
    let auction = [bid(1, Strain::Notrump), Call::Pass, bid(2, Strain::Hearts)];
    let reading = read_booked(&auction);
    let transfer = reading
        .call_union(2)
        .expect("a Jacoby transfer is authored")
        .hull();
    assert_eq!(transfer.length(Suit::Spades), Range::new(5, 13));
    assert!(reading.call_artificial(2), "a transfer is alerted");
}

/// The channel records the **projection**, so calls the natural walk reads —
/// notably the opponents' natural openings — contribute ⊤.
///
/// Our own openings resolve to authored rules and do project (the tests above);
/// an opponent's natural opening is decoded by the mirror book only when it is
/// conventional, so a plain `1NT` or `1♣` by them lands here as "says nothing".
/// That is the designed fallback, not a defect: the token still names the call
/// through its one-hot, so the net learns natural meaning from call identity
/// exactly as BEN does, and the static block carries the cumulative announced
/// hull.  Pinned so a reading change that closes the gap is noticed.
#[test]
fn per_call_is_empty_where_the_natural_walk_reads() {
    // Length 3 puts the opening at LHO — an opponent's natural notrump.
    let theirs = [
        bid(1, Strain::Notrump),
        Call::Pass,
        bid(2, Strain::Diamonds),
    ];
    let reading = read_booked(&theirs);
    assert_eq!(relative_of(theirs.len(), 0), Relative::Lho);
    assert!(
        reading.call_union(0).is_none(),
        "an opponent's natural 1NT opening is walk-read, so it projects nothing"
    );
    // ...while their *conventional* call in the same auction is decoded.
    assert!(reading.call_artificial(2), "their transfer is still read");

    // Length 4 puts the same opening at our own seat, where it does project.
    let ours = [
        bid(1, Strain::Notrump),
        Call::Pass,
        bid(2, Strain::Clubs),
        Call::Pass,
    ];
    let reading = read_booked(&ours);
    assert_eq!(relative_of(ours.len(), 0), Relative::Me);
    assert!(
        reading.call_union(0).is_some(),
        "our own 1NT opening resolves to an authored rule"
    );
}

/// The systems-on strip reads a *shorter* auction, so its per-call channel
/// comes back keyed one index low.  Re-inflation must line the channel back up
/// with the real auction — off by one, every token past the opening would name
/// the wrong call, which is exactly the phantom-suit failure mode.
#[test]
fn per_call_survives_the_systems_on_strip() {
    // The strip needs `(len - (open + 1))` even, so this length is deliberate.
    let auction = [
        bid(1, Strain::Diamonds),
        bid(1, Strain::Notrump),
        Call::Pass,
        bid(2, Strain::Hearts),
        Call::Pass,
    ];
    let reading = read_booked(&auction);
    assert!(
        reading.call_union(auction.len()).is_none(),
        "the channel must not run past the auction"
    );
    // Index 3 is the transfer on the grafted 1NT structure.  Shifted by one it
    // would land on a pass, which is never artificial — so this pins the
    // re-inflation.
    assert!(
        reading.call_artificial(3),
        "the grafted transfer must stay at its own index"
    );
    assert!(
        !reading.call_artificial(2) && !reading.call_artificial(4),
        "the passes either side of it must not inherit the alert"
    );
}

/// `blind_opponents` withholds the opponents' *content*, and the per-call
/// channel is keyed by auction index, so it needs the wipe the seat arrays get.
#[test]
fn per_call_honours_blind_opponents() {
    let auction = [bid(1, Strain::Notrump), bid(2, Strain::Clubs), Call::Pass];
    let profile = crate::bidding::ReadingProfile {
        blind_opponents: true,
        ..crate::bidding::ReadingProfile::default()
    };
    let agreements = crate::bidding::agreements::Agreements::default();
    let partnership = crate::american(&agreements).bind();
    let mut decision = partnership.profile();
    decision.reading = profile;
    let reading = Inferences::read(
        &partnership
            .prefixed_context(RelativeVulnerability::NONE, &auction)
            .with_profile(decision),
    );
    for index in 0..auction.len() {
        if matches!(
            relative_of(auction.len(), index),
            Relative::Lho | Relative::Rho
        ) {
            assert!(
                reading.call_union(index).is_none(),
                "call {index} is an opponent's and must read as ⊤ when blinded"
            );
        }
    }
}

/// Every Watermelon overlay is ours alone: an undeclared opponent's natural
/// calls read identically with all four knobs on (the mirror book resets them).
#[test]
fn watermelon_overlays_do_not_read_their_calls() {
    use crate::bidding::agreements::Agreements;
    use crate::bidding::american::american;

    let plain = american(&Agreements::default()).bind();
    let melon = american(&watermelon(Agreements::default())).bind();
    for text in [
        "1♣ - 1♥ - 2♦",
        "1♣ - 1♠ - 2♦ - 2♥",
        "1♣ - 1♦",
        "1♣ - 1♦ - 1♥",
        "2♦",
        "- 2♦",
        "2♦ - 2NT",
        "1♦ - 1♥ - 2♣",
    ] {
        let auction: Vec<Call> = text
            .split_whitespace()
            .map(|w| w.parse().expect("a call"))
            .collect();
        assert_eq!(
            melon.infer(RelativeVulnerability::NONE, &auction),
            plain.infer(RelativeVulnerability::NONE, &auction),
            "{text}: our overlay leaked into their reading"
        );
    }
}

/// The forcing-NT jump-shift package: the natural `3x` reads as its suit and
/// 18+, and the alerted `3NT!` reads as six-plus of opener's major, not as a
/// notrump hand.
#[test]
fn forcing_nt_jump_shift_readings() {
    let mut agreements = crate::bidding::agreements::Agreements::default();
    agreements.rebid.meckstroth_adjunct = false;
    agreements.rebid.forcing_nt_jump_shifts = true;
    let base = [
        bid(1, Strain::Spades),
        Call::Pass,
        bid(1, Strain::Notrump),
        Call::Pass,
    ];

    let mut auction = base.to_vec();
    auction.extend([bid(3, Strain::Clubs), Call::Pass]);
    let shift = read_booked_with(&agreements, &auction)
        .call_union(4)
        .expect("the jump shift is authored")
        .hull();
    assert_eq!(shift.length(Suit::Clubs).min, 4);
    assert_eq!(shift.strength.points.min, 18);

    let mut auction = base.to_vec();
    auction.extend([bid(3, Strain::Notrump), Call::Pass]);
    let reading = read_booked_with(&agreements, &auction);
    assert!(reading.call_artificial(4));
    let long = reading
        .call_union(4)
        .expect("the long-major 3NT is authored")
        .hull();
    assert_eq!(long.length(Suit::Spades).min, 6);
    assert_eq!(long.strength.points.min, 18);
}

/// `Agreements::basic()`'s alert set is a fixed whitelist (`docs/system-variants.md` §1)
///
/// "Simple" has an objective proxy: the alerted calls a beginner must read at
/// the table.  Equality, not inclusion, so a tag retired from the card and a
/// gadget that joined it unnoticed both fail here.  Puppet, plain Lebensohl
/// and Smolen stay because their natural off-states are unauthored holes.
#[test]
fn basic_alert_set_is_the_whitelist() {
    use crate::bidding::american::american;

    const WHITELIST: &[&str] = &[
        "1ntd:unusual-2nt",
        "both-majors",
        "comp:cue-raise",
        "comp:lebensohl-completion",
        "comp:lebensohl-cue",
        "comp:lebensohl-relay",
        "comp:negative-double",
        "completion",
        "forcing-nt-3nt-long-major",
        "forcing-nt-five-five-invite",
        "forcing-nt-jump-shift-4c-fit",
        "fourth-suit-forcing",
        "game-force",
        "inverted-minor",
        "jacoby-2nt",
        "jacoby-transfer",
        "michaels",
        "nt-overcall:runout-minors",
        "ogust",
        "opener-jump-shift",
        "opener-reverse",
        "puppet",
        "rebid-checkback",
        "rkcb",
        "shortness",
        "slam-try",
        "smolen",
        "splinter",
        "staydef:x-clubs",
        "stayman",
        "strong-2c",
        "strong-2c:waiting",
        "takeout-double",
        "texas",
        "unusual-2nt",
        "weak-jump-overcall",
        "weak-jump-shift",
        "xyz-completion",
        "xyz-game-force",
        "xyz-relay",
    ];
    let agreements = crate::bidding::agreements::Agreements::basic();
    let system = american(&agreements);
    let mut alerts = std::collections::BTreeSet::new();
    for trie in [
        &system.constructive.0,
        &system.competitive.0,
        &system.defensive.0,
    ] {
        for_each_authored_rule(
            trie,
            agreements.decision,
            &mut |_: &[Call], _: &Context<'_>, rule: &crate::bidding::rules::Rule| {
                if let Some(alert) = rule.alert() {
                    alerts.insert(alert.0);
                }
            },
        );
    }
    let alerts: Vec<&str> = alerts.into_iter().collect();
    assert_eq!(
        alerts, WHITELIST,
        "basic's alert set drifted from the whitelist"
    );
}

/// The heart splinter (`rebid.heart_raise_splinter`, default on) reads off its
/// authored rule: `1♣ - 1♥ - 3♠` is four hearts and short spades, not a spade suit.
#[test]
fn heart_splinter_reads_as_shortness() {
    let mut agreements = crate::bidding::agreements::Agreements::default();
    agreements.rebid.heart_raise_splinter = Some(4);
    let auction = [
        bid(1, Strain::Clubs),
        Call::Pass,
        bid(1, Strain::Hearts),
        Call::Pass,
        bid(3, Strain::Spades),
        Call::Pass,
    ];
    let inferences = read_booked_with(&agreements, &auction);
    let admits = |hand: &str| inferences.admits(Relative::Partner, hand.parse().expect("a hand"));
    // ♠7 ♥KQ84 ♦AJ87 ♣AQ53 — the splinter itself.
    assert!(admits("7.KQ84.AJ87.AQ53"));
    // ♠AKJ8 ♥K84 ♦A7 ♣AQ53 — a natural spade hand with three hearts.
    assert!(!admits("AKJ8.K84.A7.AQ53"));
}
