# Responder's preference

This file holds the trace, authoring and (later) A/B read for
`responder_preference`, part of [the deterministic campaign](../ml-opt-out.md);
"§N" refers to that plan's sections.

## The preference to opener's first suit: traced and authored (2026-12-17)

**Scope and method.** A small class of "the net acts, the ladder passes"
at the ninth anchor, picked because the hole is plain: the ladder has no
preference in a contested auction. An ad hoc script read
`diff.floor.{none,both}.jsonl` of BBA anchor `b8a0adab` (409,600 boards,
none and both vulnerable), net minus ladder, plain double-dummy IMPs /
perfect-defense IMPs. A trace, not a measurement: boards where both floors
pass are absent. The slice: we opened one of a suit, responder has already
acted, opener's bid in a second strain is the last bid, and the net bids
two of opener's first suit.

**The class.** Over opener's two-level second suit the ladder passes on
122 boards, +336 / +442 (+0.0008 / +0.0011 IMPs/board over 409,600). By
responder's lengths in the first and second suit:

| Lengths | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| First suit longer | 49 | +233 | +306 |
| Equal (2-2, 3-3) | 35 | +44 | +66 |
| Second suit longer (2-3, 2-4) | 32 | +21 | +21 |

(Six boards sit in smaller cells.) The longer first suit is 3-2 on 20
boards, +103 / +125, and 4-2 or 4-3 on 18, +78 / +111. RHO passed the
second suit on 100 boards, +207 / +292, and doubled it on 22, +129 / +150.
Responder's first call was a negative double on 70, +145 / +235, a suit on
47, +165 / +187, `1NT` on 5. By suits: diamonds over `2♣` 79 boards, +207 /
+307; spades over `2♥` 31, +67 / +79; hearts over `2♦` 9, +65 / +59. One
sequence loses: `1♠ (2♣) X - 2♥ - 2♠`, 16 boards, -6 / -10. The negative
double asked for hearts, so opener's `2♥` is the fit and not a second suit.
Every HCP count from 6 to 11 is flat or gains.

**Not authored.** Over opener's `1NT` rebid the net returns to two of
opener's minor where the ladder passes on 38 boards, +103 / +149, 36 of
them on four-card support. That is a retreat from notrump, not a
preference, and is left for its own trace. On 22 more boards the ladder
jumps to `3NT` where the net gives the preference (+121 / +167): the
ladder's game rule, not this one.

**Authored, default off.** `decision.instinct.responder_preference`, an
`Option<u8>` on `InstinctProfile`, default `None` (byte-identical), CLI
`bba-gen --ns-responder-preference CARDS`, no web toggle. Under `Some(n)`
responder bids two of opener's first suit when partner opened it at the
one level, an opponent has bid or doubled, we have already acted without
bidding that suit, partner's two-level bid of a lower new suit is the last
bid and RHO passed or doubled it, and we hold two or more cards in the
first suit and at least `n` more than in the second. Weight 110: below the
raises (120) and the game milestones (140), above pass. Natural, no alert.
Not after our negative double when the second suit is a major. Examples:
`1♦ (1♠) X - 2♣ -` with `J73.QT84.Q764.A9` passes off and bids `2♦` at
`Some(1)`; `J73.QT84.Q76.A93` (3-3) bids `2♦` at `Some(0)` only;
`1♠ (1NT) 2♦ - 2♥ -` with `QJ3.AT7.J97532.K` bids `2♠` at `Some(0)`. Out
of scope: an uncontested auction (the book's), a three-level second suit,
opener's jump. Test:
`responder_preference_returns_to_openers_first_suit`.

**The A/B.** `scripts/ab-responder-preference.sh`, queued 2026-12-17 as
`responder-preference`: ladder (`--our-floor american-instinct`) vs BBA,
819,200 boards/arm/cell, four vulnerability cells, one fresh seed, arms
`base`, `p1`, `p0` (`responder_preference` at 1 and 0), results in
`ab-results/responder-preference`. Upper-bound prediction: `p1` at most
+0.0006 plain / +0.0007 PD a board on 0.012% of boards, `p0` at most
+0.0007 / +0.0009 on 0.02%; a cell holds about a hundred traced boards, so
it will more likely read non-inferior than a win. Pre-registered in the
runner header (the agent's proposal; jdh8 may replace it before the read):
each arm is read against `base`, and the step `p0 - p1`, worst cell per
scorer. `p0` is proposed as the default if it is a plain win, or plain
non-inferior with a PD win, and its step from `p1` is not a plain loss in
any cell; else `p1` on the same test. Non-inferior everywhere without a
win leaves the knob `None` and the naturalness tiebreak to jdh8. A plain
loss in any cell owes a trace of the worst boards first. The flip is
jdh8's and owes `scripts/smoke-identity.sh` with `default`: the node is
competitive (we opened), so shipped `american()` answers with the net and
should not consult the rule. Read owed.
