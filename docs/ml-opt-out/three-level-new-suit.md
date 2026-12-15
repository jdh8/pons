# Three-level bids against a pass

This file holds the trace, authoring and (later) A/B read for
`preempt_advance_new_suit` and `doubler_new_suit`, part of [the deterministic
campaign](../ml-opt-out.md); "§N" refers to that plan's sections.

## The three-level lane: traced and authored (2026-12-16)

**Scope and method.** The seventh worklist's lead. An ad hoc script read
`diff.floor.{none,both}.jsonl` of BBA anchor `cc2154cf` (409,600 boards, none
and both vulnerable), net minus ladder. A trace, not a measurement: boards
where both floors pass are absent. First divergence where the net bids three
of a suit and the ladder passes: 14,275 boards, +18,196 plain / +940 PD
(plain double-dummy IMPs / perfect-defense IMPs). Split by who on our side
had named the suit and whose bid is live:

| Class | Boards | Plain | PD | Reading |
| --- | ---: | ---: | ---: | --- |
| Fit bid over their live bid (suit named by partner or both), not a jump | 6,053 | +7,160 | -397 | Already authored: `three_level_fit` ([three-level-fit.md](three-level-fit.md)), on the flip ledger at `None`. |
| Raise of partner's live two-level bid (RHO passed or doubled) | 1,799 | +2,162 | -182 | An extension of `three_level_fit`, not authored here. |
| New suit over their live bid | 1,791 | +2,465 | -414 | Second tier. |
| New suit while partner's bid is live (RHO passed or doubled) | 997 | +2,166 | +1,592 | The lead; the only class positive on both scores. |
| Own-suit rebid over their bid | 933 | +1,145 | -310 | Not a lead. |
| Their suit, their bid live | 833 | +1,606 | +856 | Mostly an artifact or a misfiled fit. |
| Jumps | 1,000 | +721 | -259 | Mixed. |

The remaining about 870 boards are small cells (own-suit rebid or cue while
our bid is live, doubled bids).

**The classes that are not the lead.** Fit slice by true combined trumps
(plain / PD per board): eight 2,478 boards (+0.84 / -0.87), nine 2,429 (+1.45
/ +0.44), ten 915 (+1.45 / +0.80); this agrees with the `three_level_fit`
A/B, and the anchor's ladder arm runs without the flip ledger, so every
worklist lists the slice again. Raise of partner's live bid: four trumps on
1,408 of 1,799; carried by minors and by raises over their double
(`(1x) 2♣ - 3♣` live `2♣` 313 boards +533 / +237; live `2♦` doubled 293 +484
/ +11); `3♥`/`3♠` over partner's undoubled `2♥`/`2♠` loses PD (246 boards
+142 / -268 and 216 +202 / -107). New suit over their live bid: direct seat
1,163 (+1,788 / +253), pass-out seat 628 (+677 / -667); not vulnerable 1,198
(+1,968 / +144), vulnerable 593 (+497 / -558). Own-suit rebid: six cards on
12-14 HCP are the bulk, 267 boards at +0.34 / -1.06 a board
(`silent_rebid_length` stands). Their-suit class: 205 boards are
`(1♥) - (2NT) 3♥`, the net's bid derailing BBA's Jacoby auction (+302 /
+214), an artifact; much of the rest is a raise of partner's suit that they
cue-bid.

**The lead: a new suit while partner's bid is live.** 997 boards, +2,166 /
+1,592 (+0.0053 / +0.0039 IMPs/board over 409,600). By who we are:

| Role | Boards | Plain / PD |
| --- | ---: | ---: |
| Advancer of partner's overcall, we had not bid | 410 | +699 / +608 |
| Takeout doubler, after partner's advance | 219 | +484 / +395 |
| We opened, both have bid | 191 | +330 / +111 |
| Overcaller, after partner's advance | 87 | +534 / +505 |
| We opened and doubled | 63 | -5 / -70 |
| We opened, bidder silent so far | 27 | +124 / +43 |

Of the 410 advances, 365 follow their `2♦`/`2♥`/`2♠` or three-level opening
(+591 / +573), which `advance_new_suit` does not read (`overcall_shape` wants
a one-level opening). By HCP: 0-5 24 boards (-12 / +65); 6-8 90 (+114 / +82);
9-11 216 (+417 / +360); 12+ 35 (+72 / +66). By length: five 226 (+401 /
+305), six 87 (+208 / +241), four or fewer 41. By partner's live overcall:
`3♣` 127 (+130 / +103), `3♦` 85 (+181 / +196), `2♠` 71 (+164 / +143), `2NT`
45 (+26 / +56). Rule-shaped (five cards, a suit overcall, RHO passing): 9+
HCP 245 boards (+465 / +413); 6-8 HCP add 55 (-4 / -2). The doubler's 219: by
HCP 17-18 83 (+208 / +172), 19+ 52 (+160 / +199), 15-16 26 (+48 / +39), under
15 58 (+68 / -15); five cards 118 (+302 / +276), six 59 (+97 / +17), four 33
(+29 / +23). Rule-shaped (five cards, the doubler's first rebid, a suit
advance, RHO passing): 17+ HCP 100 boards (+292 / +253); 15-16 add 20 (+22 /
-4). Typical boards: `(2♠) 3♦ - 3♥` on `K8.QJ832.42.QJ87`; `(1♠) X - 2♥ - 3♦`
on `AKQ2.84.AK654.Q9`.

**Not authored: the doubled Lebensohl puppet.** 48 boards (+445 / +401) carry
`3♣` doubled after a `2NT` relay, mostly `(2M) X - 2NT - 3♣ (X)`. They are
two seats and two judgements, not one bug: on about a dozen the relay bidder
passes the doubled puppet where the net names its suit; on about twenty the
relay bidder's pass is common to both floors and the net doubler pulls. 39 of
the overcaller class's 87 boards are these. Left for its own trace.

**Why the ladder passes.** The overcall rule (five cards, 8 / 10 / 13 points
at the one / two / three level, capped at 16 because stronger hands double
first) anchors on `we_have_not_bid`, false once partner has bid.
`advance_new_suit` (default `Some(0)`) reopens it for the advancer only after
a simple overcall of a one-level opening. The doubler has rules to raise the
advance, none for the suit the double was hiding.

**Authored (default off).** Two knobs on `InstinctProfile`, both
`Option<u8>`, default `None` (byte-identical), no web toggle.
`decision.instinct.preempt_advance_new_suit`, CLI
`bba-gen --ns-preempt-advance-new-suit HCP`: under `Some(n)`, when they
opened `2♦`, `2♥`, `2♠` or three of a suit (never `2♣`, which is strong),
partner overcalled in a suit below the four level, RHO passed and it is our
first turn, the advancer bids a suit neither side has named at the cheapest
level, two or three, on five cards and `n` HCP.
`decision.instinct.doubler_new_suit`, CLI
`bba-gen --ns-doubler-new-suit HCP`: under `Some(n)`, when our takeout double
of their suit bid was our side's first action, LHO passed, partner advanced
in a suit and RHO passed, the doubler bids a suit neither side has named at
the cheapest level, one to three, on five cards and `n` HCP. Both at weight
110 (plus the major bonus), the weight of `advance_new_suit`: below the
raises (120) and `three_level_fit` (118). Natural, no alert; the natural
reading applies. Examples: `(2♠) 3♦ -` with `K8.QJ832.42.QJ87` passes off,
bids `3♥` at `Some(9)`, passes at `Some(10)`; `(2♦) 2♥ -` with
`KJ832.Q8.42.QJ87` bids `2♠`; `(1♠) X - 2♥ -` with `A2.K4.AKJ954.KQ9` bids
`3♦` at `Some(17)`; `(1♥) X - 1♠ -` with `K4.A2.AKJ954.KQ9` bids `2♦`. Out of
scope: RHO's double or bid, partner's notrump overcall or advance, a double
made after our side had bid, the overcaller's second suit, partner's answer
(left to the existing ladder). Caveats: the trace counts the net's three-level
choices, not these rules'; the rules also bid at the one and two level, which
the trace did not see; whether the ladder treats the new suit as forcing was
not checked. Tests:
`preempt_advance_new_suit_bids_over_partners_overcall_of_a_preempt`,
`doubler_new_suit_bids_the_suit_the_double_was_hiding`.

**The A/B.** `scripts/ab-three-level-new-suit.sh`, queued 2026-12-16 as
`three-level-new-suit`: ladder (`--our-floor american-instinct`) vs BBA,
819,200 boards/arm/cell, four vulnerability cells, one fresh seed, arms
`base`, `p9`, `p6` (`preempt_advance_new_suit` at 9 and 6), `d17`, `d15`
(`doubler_new_suit` at 17 and 15), results in
`ab-results/three-level-new-suit`. Pre-registered in the runner header (the
agent's proposal; jdh8 may replace it before the read): the knobs are judged
separately; per knob the widest arm that wins plain in all four cells, and
whose step from the narrower arm is not a plain loss in any cell, is proposed
to jdh8 as the default (his flip, owing `scripts/smoke-identity.sh` with
`default`); else the knob stays `None`, and a plain loss in any cell owes a
trace of the worst boards by class. Upper-bound prediction: `p9` +0.0011
plain / +0.0010 PD a board on 0.06% of boards, `d17` +0.0007 / +0.0006 on
0.02%. Both nodes are defensive (they opened), so shipped `american()`
answers with the net and should not consult the rules; the flip's smoke
identity checks that. Read owed.
