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

**Authored; default on since 2026-12-16** (jdh8 took both flips on the A/B
below: `preempt_advance_new_suit = Some(9)`, `doubler_new_suit = Some(15)`;
`american()` is guarded by the smoke identity, the ladder arm moves by
design). Two knobs on `InstinctProfile`, both `Option<u8>`, `None` the
opt-out, no web toggle.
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
identity checks that. Read below.

**The A/B, read 2026-12-16.** Pueue 14 `three-level-new-suit`, snapshot
`c4997937` (the tree of main `cc88aa08`), `scripts/ab-three-level-new-suit.sh`,
`SEED_BASE=1797372431829344356`, ladder (`--our-floor american-instinct`) vs
BBA, 819,200 boards/arm/cell (`none`, `ns`, `ew`, `both`; `ns` = our side
vulnerable), delta = 0.002 IMPs/board, plain DD the verdict and PD the guard,
about four hours. The pre-registered header was not changed between queueing
and the read. Arms: `base` (both knobs `None`); `p9`, `p6`
(`preempt_advance_new_suit` `Some(9)`, `Some(6)`); `d17`, `d15`
(`doubler_new_suit` `Some(17)`, `Some(15)`). Plain and PD are IMPs/board with
95% CI half-width (`NI` = non-inferior). Read-first check passes with no
exception: all 3,119 divergent boards of `p9`, 1,452 of `p6 - p9`, 1,969 of
`d17`, and 477 of `d15 - d17` part where the arm bids a suit nobody has named
and the other arm passes (never a double), at the advancer's first turn after
partner's suit overcall of their `2♦`/`2♥`/`2♠`/3-level opening with RHO
passing (`p` arms) or at the doubler's first turn after partner's suit
advance with RHO passing (`d` arms); no divergent board lies outside the
rule's shape.

| Pair     | Cell | Fired | Plain            | PD               | Verdicts    |
| -------- | ---- | ----: | ---------------- | ---------------- | ----------- |
| p9-base  | none | 1,157 | +0.0012 +-0.0004 | +0.0005 +-0.0005 | win / NI    |
| p9-base  | ns   |   356 | +0.0011 +-0.0003 | +0.0008 +-0.0004 | win / win   |
| p9-base  | ew   | 1,211 | +0.0014 +-0.0004 | +0.0007 +-0.0006 | win / win   |
| p9-base  | both |   395 | +0.0012 +-0.0004 | +0.0008 +-0.0004 | win / win   |
| p6-base  | none | 1,608 | +0.0008 +-0.0005 | -0.0006 +-0.0007 | win / NI    |
| p6-base  | ns   |   577 | +0.0009 +-0.0004 | +0.0001 +-0.0005 | win / NI    |
| p6-base  | ew   | 1,732 | +0.0010 +-0.0005 | -0.0005 +-0.0007 | win / NI    |
| p6-base  | both |   654 | +0.0010 +-0.0005 | +0.0000 +-0.0006 | win / NI    |
| p6-p9    | none |   451 | -0.0004 +-0.0003 | -0.0011 +-0.0004 | loss / loss |
| p6-p9    | ns   |   221 | -0.0002 +-0.0003 | -0.0007 +-0.0003 | NI / loss   |
| p6-p9    | ew   |   521 | -0.0004 +-0.0003 | -0.0012 +-0.0004 | loss / loss |
| p6-p9    | both |   259 | -0.0002 +-0.0003 | -0.0008 +-0.0004 | NI / loss   |
| d17-base | none |   507 | +0.0012 +-0.0003 | +0.0013 +-0.0003 | win / win   |
| d17-base | ns   |   486 | +0.0015 +-0.0004 | +0.0014 +-0.0004 | win / win   |
| d17-base | ew   |   498 | +0.0012 +-0.0003 | +0.0014 +-0.0004 | win / win   |
| d17-base | both |   478 | +0.0015 +-0.0004 | +0.0015 +-0.0004 | win / win   |
| d15-base | none |   625 | +0.0013 +-0.0003 | +0.0015 +-0.0004 | win / win   |
| d15-base | ns   |   611 | +0.0018 +-0.0004 | +0.0017 +-0.0005 | win / win   |
| d15-base | ew   |   614 | +0.0014 +-0.0003 | +0.0016 +-0.0004 | win / win   |
| d15-base | both |   596 | +0.0018 +-0.0004 | +0.0018 +-0.0005 | win / win   |
| d15-d17  | none |   118 | +0.0002 +-0.0001 | +0.0002 +-0.0002 | win / NI    |
| d15-d17  | ns   |   125 | +0.0003 +-0.0002 | +0.0002 +-0.0002 | win / NI    |
| d15-d17  | ew   |   116 | +0.0002 +-0.0001 | +0.0002 +-0.0002 | win / win   |
| d15-d17  | both |   118 | +0.0003 +-0.0002 | +0.0003 +-0.0002 | win / win   |

Pooled over the four cells (3,276,800 boards, plain / PD total IMPs): `p9`
+4,000 / +2,244 on 3,119 boards (0.095%, +0.0012 / +0.0007 a board, +1.28 /
+0.72 a fired board); `p6` +2,992 / -820 on 4,571; `d17` +4,384 / +4,680 on
1,969 (0.060%, +0.0013 / +0.0014 a board, +2.23 / +2.38 a fired board); `d15`
+5,158 / +5,393 on 2,446 (0.075%, +0.0016 / +0.0016 a board). Against the
upper-bound prediction: `p9` predicted at most +0.0011 / +0.0010 on 0.06% of
boards and measured +0.0012 / +0.0007 on 0.095%; `d17` predicted at most
+0.0007 / +0.0006 on 0.02% and measured +0.0013 / +0.0014 on 0.060%. Both
rules fire more often than the trace of the net's three-level bids suggested
(the rules also bid at the one and two level, and the trace saw only two
cells' net choices); the doubler's rule earned about twice its bound.

`preempt_advance_new_suit` (`p9 - base`, 3,119 boards, +4,000 / +2,244 total
IMPs plain / PD). By our vulnerability: not vulnerable (`none` + `ew`) 2,368
(+2,124 / +921; +0.90 / +0.39 a fired board), vulnerable (`ns` + `both`) 751
(+1,876 / +1,323; +2.50 / +1.76); the rule fires a third as often vulnerable
(partner's overcall of the preempt is rarer there) and earns almost three
times as much per board. Level: two 216 (+266 / +228), three 2,903 (+3,734 /
+2,016). Suit: major 1,934 (+3,058 / +2,118), minor 1,185 (+942 / +126).
Length: five 2,467 (+2,756 / +1,043), six 574 (+1,011 / +946), seven or more
78 (+233 / +255). Their opening: `2♦` 1,251 (+1,175 / +336), `2♥` 1,052
(+1,551 / +971), `2♠` 620 (+707 / +436), `3♣` 153 (+298 / +225), `3♦` 43
(+269 / +276). Partner's overcall: `3♣` 1,120 (+1,382 / +844), `2♠` 914
(+891 / +28), `3♦` 571 (+892 / +642), `2♥` 425 (+452 / +333), `3♥` 89 (+383 /
+397). Final contract: our new suit 2,160 (+1,372 / +353), notrump 554
(+1,940 / +1,461), partner's suit 327 (+472 / +14), theirs 75 (+198 / +397),
another suit of ours 3 (+18 / +19). Partner passes the new suit and it is the
final contract on 1,656 boards (53%, -965 / -2,013); on the other 1,463
boards, where the auction goes on, +4,965 / +4,257: the whole gain is in the
auctions that continue. Step `p6 - p9` (1,452 boards, -1,008 / -3,064): major
836 (-194 / -1,279), minor 616 (-814 / -1,785); partner's overcall `2♠` 437
(-717 / -1,683), `3♣` 471 (-249 / -822), `3♦` 237 (-67 / -300), `2♥` 235
(-133 / -425), `3♥` 72 (+158 / +166); passed out in the new suit 685 (-1,076
/ -1,943), auction continues 767 (+68 / -1,121); final contract notrump 312
(-327 / -1,108).

| Pair    | HCP   | Boards | Plain IMPs | PD IMPs |
| ------- | ----- | -----: | ---------: | ------: |
| p6-p9   | 6     |    297 |       -503 |  -1,100 |
| p6-p9   | 7     |    443 |       -153 |    -755 |
| p6-p9   | 8     |    712 |       -352 |  -1,209 |
| p9-base | 9     |    877 |       +473 |    -102 |
| p9-base | 10    |    929 |     +1,039 |    +474 |
| p9-base | 11    |    833 |     +1,079 |    +591 |
| p9-base | 12-14 |    397 |     +1,053 |    +939 |
| p9-base | 15+   |     83 |       +356 |    +342 |

`doubler_new_suit` (`d17 - base`, 1,969 boards, +4,384 / +4,680 total IMPs
plain / PD). Firing rate is flat across cells (478 to 507). Level: one 209
(+891 / +847), two 926 (+1,558 / +1,533), three 834 (+1,935 / +2,300). Suit:
major 979 (+3,035 / +3,099), minor 990 (+1,349 / +1,581). Length: five 1,449
(+3,029 / +3,199), six 456 (+1,142 / +1,182), seven or more 64 (+213 / +299).
Partner's advance: `1♠` 414 (+396 / +156), `2♣` 318 (+753 / +930), `2♥` 308
(+615 / +739), `1♥` 263 (+789 / +693), `2♦` 174 (+227 / +301), `2♠` 167
(+397 / +443), `3♣` 149 (+426 / +556), `3♦` 93 (+396 / +446), `3♥` 43 (+159 /
+188), `1♦` 40 (+226 / +228). Their doubled bid: `1♦` 515 (+953 / +821), `1♠`
416 (+531 / +755), `1♣` 313 (+850 / +569), `1♥` 213 (+502 / +648), `2♦` 168
(+510 / +619), `2♥` 162 (+413 / +510), `3♣` 84 (+269 / +310), `2♠` 75 (+246 /
+322), `3♦` 23 (+110 / +126). Final contract: our new suit 1,449 (+3,008 /
+3,193), notrump 252 (+916 / +789), partner's suit 167 (-8 / -189), theirs 99
(+448 / +867), another suit of ours 2 (+20 / +20). Passed out in the new suit
1,135 boards (58%, +1,305 / +1,891); auction continues 834 (+3,079 / +2,789):
unlike the advance, the doubler's suit gains even when partner passes it. Step
`d15 - d17` (477 boards, +774 / +713): major 179 (+642 / +671), minor 298
(+132 / +42); level one 6 (+66 / +70), two 95 (+272 / +350), three 376 (+436 /
+293); final contract our new suit 328 (+559 / +679), notrump 90 (+75 / -115).

| Pair     | HCP | Boards | Plain IMPs | PD IMPs |
| -------- | --- | -----: | ---------: | ------: |
| d15-d17  | 15  |    156 |        +28 |     -50 |
| d15-d17  | 16  |    321 |       +746 |    +763 |
| d17-base | 17  |    366 |       +861 |  +1,135 |
| d17-base | 18  |    682 |     +1,812 |  +2,043 |
| d17-base | 19  |    503 |       +912 |    +733 |
| d17-base | 20  |    241 |       +351 |    +359 |
| d17-base | 21+ |    177 |       +448 |    +410 |

**Verdict.** By the pre-registered rule (knobs judged separately): for
`preempt_advance_new_suit`, `p9` and `p6` both win plain 4/4 against `base`,
but the step `p6 - p9` is a plain loss at `none` and `ew` (and a PD loss in
all four), so `p9` is the widest qualifying arm and `Some(9)` is proposed to
jdh8 as the default. For `doubler_new_suit`, `d15` wins plain and PD 4/4 and
its step `d15 - d17` wins plain 4/4 with no PD loss, so `Some(15)` is
proposed. Both flips are jdh8's and each owes `scripts/smoke-identity.sh`
with `default` (the nodes are defensive, so `american()` should be
byte-identical). No trace of worst boards is owed (no qualifying arm lost
plain in a cell). The two knobs fire at disjoint nodes (advancer of an
overcall, doubler after an advance); no combined arm was run.

**Flags.** None blocks the proposal. (1) Partner's pass of the preempt
advance: on 53% of `p9`'s boards (1,656 of 3,119) the new suit is passed out
and that class loses (-965 / -2,013) while the continuing auctions carry the
gain (+4,965 / +4,257). The authoring left partner's answer to the existing
ladder and did not check whether the ladder treats the new suit as forcing;
this measures that it does not. An authored answer by the overcaller (raise,
rebid, notrump with their suit stopped) is the natural follow-up and is not
authored. (2) The 15-HCP doubler: the step `d15 - d17` is earned at 16 HCP
(+746 / +763 on 321 boards); at 15 it is flat (+28 / -50 on 156). `Some(15)`
and `Some(16)` are not distinguishable on plain in this run; the
pre-registered rule names 15 as the widest arm measured. (3) Nine HCP in the
advance is the thin end (+473 / -102 on 877 boards), still positive on plain.
(4) The anchor's "three-level bids against a pass" lane was 14,275 boards and
+18,196 plain at `cc2154cf`; these two rules address the 584-board part that
was positive on both scores. The rest of the lane (the fit bid on the flip
ledger, the raise of partner's live two-level bid, the doubled Lebensohl
puppet) is untouched.

## The overcaller's answer: traced and authored (2026-12-16)

**Scope and method.** Flag (1) of the A/B above. An ad hoc script read
`diff.p9.vs.base.{none,ns,ew,both}.jsonl` of `three-level-new-suit`: 3,119
divergent boards over 3,276,800. Each swing is the advance arm minus the old
base, and the old base passes and plays partner's overcall. So the numbers
price the contract reached after the advance against the overcall as the
contract; they price no alternative answer. A trace, not a measurement.

**Where the pass loses.** By the overcaller's call after `(preempt) overcall
- advance -` (opener passed on 3,109 of the 3,119 boards): pass 1,721 boards,
-1,075 / -1,938; raise 497, +2,569 / +2,606; notrump 562, +2,032 / +1,556; a
rebid of our suit 327, +448 / -6 (319 of them jumps to game). The pass loses
on the misfit and nowhere else. Passed-out boards by the overcaller's length
in the overcall suit and support for partner's:

| Our length | Support | Boards | Plain |     PD |
| ---------- | ------- | -----: | ----: | -----: |
| 5          | 0-1     |    187 |  -457 |   -881 |
| 5          | 2       |    572 |   +91 |   +112 |
| 5          | 3+      |    344 |  +550 |   +896 |
| 6+         | 0-1     |    175 |  -816 | -1,316 |
| 6+         | 2       |    338 |  -520 |   -871 |
| 6+         | 3+      |    105 |   +77 |   +122 |

Six cards with at most a doubleton are 513 boards, -1,336 / -2,187. By the
level a rebid would need: support 0-1, three level (a major) 51 boards -224 /
-320, four level (a minor) 124, -592 / -996; support 2, three level 81, -188
/ -338, four level 257, -332 / -533. The loss does not depend on the
overcaller's strength: every HCP count up to 15 loses 1.9 to 3.2 plain IMPs
a board in the six-card class (16 or more is 24 boards, flat). In that class the advancer held
two cards in the overcaller's suit on 259 boards (-818 / -1,357) and three or
more on 121 (-422 / -627): the eight-card fit was in the first suit.

**What the ladder already answers.** The raise ladder (three-card support,
weight 120) and the game milestones (weight 140: `3NT` behind a stopper, or a
suit game on the combined count) fire over the advance and carry its whole
gain. Passing with three-card support is positive. Nothing corrects a misfit:
the competitive rebid rule is anchored on the opponents' live bid, and here
partner's bid is live.

**Authored; default on since 2026-12-17** (jdh8 took the flip on the A/B
below: `preempt_advance_rebid = Some(2)`).
`decision.instinct.preempt_advance_rebid`, an `Option<u8>` on
`InstinctProfile`, `None` the opt-out, CLI
`bba-gen --ns-preempt-advance-rebid CARDS`, no web toggle. Under `Some(n)`,
when they opened `2♦`, `2♥`, `2♠` or three of a suit (never `2♣`, which is
strong), we overcalled in a suit, partner advanced in a new suit and both
opponents passed, the overcaller rebids the overcall suit at the cheapest
level, three or four, on six cards with at most `n` cards in partner's suit.
Weight 110 plus the major bonus, the weight of the advance: below the raises
and the game milestones, above pass. Natural, no alert; the natural reading
already reads a repeated suit as six. Examples: `(2♠) 3♣ - 3♥ -` with
`83.84.KJ9.KQ7642` passes off, bids `4♣` at `Some(2)`, passes at `Some(1)`;
`(2♦) 2♠ - 3♥ -` with `KQ9875.83.3.K872` bids `3♠` at `Some(2)`. Out of
scope: opener's double or bid over the advance, a five-card suit, a
one-level opening. Test: `preempt_advance_rebid_returns_to_the_six_card_suit`.

**Not authored.** Two findings are recorded without a rule. (1) A five-card
suit with a singleton or void in partner's (187 boards, -457 / -881): a
five-card rebid would break the six-card reading of a repeated suit, and it
returns to five cards opposite at most two, one level higher. (2) The
advancer's side: a five-card advance holding three or more cards in
partner's suit is 640 boards, -351 / -1,247 (368 of them over a `3♣`
overcall, -92 / -648). Capping the advance at a doubleton in partner's suit
has a plain upper bound of +0.0001 IMPs a board and would bar the natural
major-suit advance over partner's minor; it is left alone.

**The A/B.** `scripts/ab-preempt-advance-rebid.sh`, queued 2026-12-16 as
`preempt-advance-rebid`: ladder (`--our-floor american-instinct`) vs BBA,
819,200 boards/arm/cell, four vulnerability cells, one fresh seed, arms
`base`, `r2`, `r1` (`preempt_advance_rebid` at 2 and 1), results in
`ab-results/preempt-advance-rebid`. Upper-bound prediction (it prices the
rebid as the overcall itself, and the rebid plays one level higher; expect
about half): `r2` at most +0.0004 plain / +0.0007 PD a board on 0.016% of
boards, `r1` at most +0.0002 / +0.0004 on 0.005%. Where we are vulnerable
the class is about 47 boards a cell, an upper bound near +0.00015 a board,
so those two cells will likely read non-inferior and not a win.
Pre-registered in the runner header (the agent's proposal; jdh8 may replace
it before the read): each arm is read against `base`, and the step
`r2 - r1`, worst cell per scorer. `r2` is proposed as the default if it is a
plain win, or plain non-inferior with a PD win, and its step from `r1` is
not a plain loss in any cell; else `r1` on the same test. Non-inferior
everywhere without a win leaves the knob `None` and the naturalness tiebreak
to jdh8. A plain loss in any cell owes a trace of the worst boards first.
The flip is jdh8's and owes `scripts/smoke-identity.sh` with `default`: the
node is defensive (they opened), so shipped `american()` answers with the
net and should not consult the rule. Read owed.

**The A/B, read 2026-12-17.** Pueue 1 `preempt-advance-rebid`, snapshot
`a9f29b7d`, `scripts/ab-preempt-advance-rebid.sh`,
`SEED_BASE=1797436963256167655`. Ladder (`--our-floor american-instinct`) vs
BBA, 819,200 boards/arm/cell, delta = 0.002 IMPs/board, plain DD the verdict
and PD the guard, two and a half hours. The pre-registered header was not
changed between queueing and the read.

Arms: `base` (the knob `None`), `r2` (`preempt_advance_rebid` at `Some(2)`),
and `r1` (`Some(1)`). The read-first check passes with no exception: all 545
divergent boards of `r2`, 220 of `r1`, and 325 of `r2 - r1` part at the
overcaller's turn after `(preempt) overcall - advance -`, where the arm
rebids its overcall suit and the other arm passes.

Plain and PD are IMPs/board with 95% CI half-width (`NI` = non-inferior):

| Pair    | Cell | Fired | Plain            | PD               | Verdicts  |
| ------- | ---- | ----: | ---------------- | ---------------- | --------- |
| r2-base | none |   220 | +0.0003 +-0.0001 | +0.0005 +-0.0002 | win / win |
| r2-base | ns   |    49 | +0.0001 +-0.0001 | +0.0001 +-0.0001 | win / win |
| r2-base | ew   |   227 | +0.0004 +-0.0001 | +0.0006 +-0.0002 | win / win |
| r2-base | both |    49 | +0.0001 +-0.0001 | +0.0001 +-0.0001 | win / NI  |
| r1-base | none |    90 | +0.0003 +-0.0001 | +0.0005 +-0.0002 | win / win |
| r1-base | ns   |    18 | +0.0001 +-0.0001 | +0.0002 +-0.0001 | win / win |
| r1-base | ew   |    94 | +0.0003 +-0.0001 | +0.0006 +-0.0002 | win / win |
| r1-base | both |    18 | +0.0001 +-0.0001 | +0.0002 +-0.0001 | win / win |
| r2-r1   | none |   130 | -0.0000 +-0.0001 | -0.0000 +-0.0001 | NI / NI   |
| r2-r1   | ns   |    31 | +0.0000 +-0.0001 | -0.0000 +-0.0001 | NI / NI   |
| r2-r1   | ew   |   133 | +0.0000 +-0.0001 | -0.0000 +-0.0001 | NI / NI   |
| r2-r1   | both |    31 | +0.0000 +-0.0001 | -0.0000 +-0.0001 | NI / NI   |

In IMPs over the four cells: `r2` +745 plain / +1,125 PD, `r1` +700 / +1,194,
and the doubleton step `r2 - r1` +45 / -69 (by cell: -3 / +15 / +20 / +13
plain and -35 / -15 / -3 / -16 PD).

**The gain is the singleton and the void.** Splitting `r2` (545 boards) by
the overcaller's support for partner's suit, by rebid level, and by final
contract:

- Support for partner's suit: void 35 boards (+177 / +342); singleton 185
  (+523 / +852); doubleton 325 (+45 / -69).
- Rebid level: three level 151 boards (+281 / +395); four level 394
  (+464 / +730).
- Final contract: our suit at the rebid's level 491 boards (+652 / +1,047);
  our suit higher (partner raised to game) 53 (+79 / +62); their contract
  doubled 1 (+14 / +16).

BBA never doubled the rebid: it passed on 544 of the 545 boards and bid `5♣`
once.

The doubleton step (`r2 - r1`, 325 boards, +45 / -69) splits by level,
strain, and our length:

- Level of the rebid: three level 80 boards (+85 / +79); four level 245
  (-40 / -148).
- Strain: major 102 boards (+182 / +158); minor 223 (-137 / -227).
- Our length: six cards 263 boards (-41 / -186); seven 59 (+56 / +81);
  eight 3 (+30 / +36).

**Against the prediction.** `r2` was bounded at +0.0004 / +0.0007 a board on
513 boards per 3,276,800 and measured +0.00023 / +0.00034 on 545, about half
as expected. `r1` was bounded at +0.0002 / +0.0004 on 175 and measured
+0.00021 / +0.00036 on 220, the whole bound: with a void or a singleton, the
misfit keeps its gain one level higher.

**Verdict.** By the pre-registered rule, `r2` is a plain win in every cell
and its step from `r1` is not a plain loss in any cell, so
`preempt_advance_rebid = Some(2)` is the proposal to jdh8. Recorded beside
it: the whole gain is `r1`'s. The doubleton step adds 325 boards for +45
plain / -69 PD IMPs, gaining where the rebid is a three-level major and
giving it back where it is a four-level minor; `Some(1)` carries the same
IMPs on 40% of the boards. A split by level (the doubleton at the three
level only) is worth about +0.00003 plain IMPs a board and is not authored.

**Flipped 2026-12-17; guard owed.** jdh8 took the flip on the read above;
`preempt_advance_rebid = Some(2)` is the crate default, `None` the opt-out.
The ladder arm moves by design; `american()`'s smoke-identity guard is still
queued: pueue `smoke-preempt-advance-rebid` (`scripts/smoke-identity.sh`,
arm `default`, 400,000 boards against `09d26d1f`), read owed. The runner's
`base` arm is no longer the off arm at HEAD; rerun from a pre-flip checkout.
