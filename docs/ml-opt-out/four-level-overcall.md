# The four-level overcall

This file holds the trace, authoring and (later) A/B read for
`four_level_overcall` and `four_level_overcall_five`, part of
[the deterministic campaign](../ml-opt-out.md); "§N" refers to that
plan's sections.

## The four-level overcall: traced and authored (2026-12-14)

**Scope and method.** Sixth worklist's lane "net bids `4♠` / `4♥`, ladder
passes". An ad hoc script over `diff.floor.{none,both}.jsonl` of BBA anchor
`7b8296d9` (409,600 boards, none and both vulnerable), net minus ladder. It is
a trace, not a measurement: boards where both floors pass are absent. The net
bids `4♥` or `4♠` where the ladder passes on 3,257 boards, +7,705 / +4,688
(the worklist's `4♠` 1,786, +5,336 / +3,706; `4♥` 1,471, +2,369 / +982). By
who on our side had named the major before:

| Named by | Boards | Plain | PD |
|---|---:|---:|---:|
| Nobody | 1,073 | +3,169 | +2,452 |
| Partner only | 981 | +2,587 | +1,324 |
| Bidder only | 552 | +474 | +37 |
| Both | 298 | +478 | +96 |

The other 353 boards are in a major the opponents named. Slice: the major is
named by nobody, our side has not bid (doubles do not count), the bid is at
the cheapest level, their suit bid is live, and the ladder passes or doubles.
That is 471 boards, +1,515 / +932: 123 (+178 / +54) over their three-level bid
(`(3♠)` then `4♥`), and 348 (+1,337 / +878; +0.0033 / +0.0021 a board on
409,600) over their four-level bid. On the 348, the ladder passes on 299
(+1,159 / +765) and doubles on 49 (+178 / +113). The 348 by holding:

| Holding | Boards | Plain | PD | Plain/bd |
|---|---:|---:|---:|---:|
| Six or more cards | 210 | +834 | +527 | +3.97 |
| Five, at most a singleton in their suit | 97 | +380 | +255 | +3.92 |
| Five, two or more in their suit | 41 | +123 | +96 | +3.00 |

The first two holdings by HCP:

| Holding | HCP | Boards | Plain | PD |
|---|---|---:|---:|---:|
| Six or more cards | Under 10 | 60 | +53 | +63 |
| Six or more cards | 10 to 12 | 57 | +220 | +150 |
| Six or more cards | 13 to 15 | 48 | +325 | +220 |
| Six or more cards | 16 or more | 45 | +236 | +94 |
| Five, at most a singleton | Under 10 | 24 | +9 | -7 |
| Five, at most a singleton | 10 to 12 | 24 | +102 | +50 |
| Five, at most a singleton | 13 to 15 | 31 | +163 | +148 |
| Five, at most a singleton | 16 or more | 18 | +106 | +64 |

Totals matching the arms: six or more with 13+ HCP is 93 boards, +561 / +314
(+0.0014 / +0.0008 a board); six or more with 10+ HCP is 150, +781 / +464
(+0.0019 / +0.0011); adding five-card suits with at most a singleton and 10+
HCP (73, +371 / +262) gives 223, +1,152 / +726 (+0.0028 / +0.0018). Splits of
the 150 (six or more, 10+ HCP): direct seat 134 (+681 / +393), balancing 16
(+100 / +71); their bid `4♥` 91 (+478 / +361), `4♣` 34 (+192 / +64), `4♦` 25
(+111 / +39); none vulnerable 80 (+399 / +252), both 70 (+382 / +212); ladder
passes 129 (+688 / +404), doubles 21 (+93 / +60). Largest shapes on the 150:
`(3x) - (4x)` 51 (+226 / +78), `(4x)` 32 (+160 / +70), `(2x) - (4x)` 24
(+137 / +83), `(1x) - (4x)` 16 (+111 / +120); the bidder had doubled earlier
on `(1x) X (4x) - -` 7 (+35 / +10) and `(2x) X (4x) - -` 6 (+42 / +48). Splits
of the 73 (five, at most a singleton, 10+ HCP): direct 55 (+283 / +223),
balancing 18 (+88 / +39); over `4♥` 65 (+330 / +247); `(1x) - (4x)` 26
(+159 / +139), `(2x) - (4x)` 16 (+90 / +73).

**Why the ladder passes.** Its overcall rule is a table of level and points,
(1, 8), (2, 10), (3, 13), on a five-card suit with at most 16 points, anchored
on `we_have_not_bid`. It has no row for the four level. `game_level_fit`
(default `Some(10)`, less one for shortness, eight with the high-level
double's count) counts combined trumps from partner's shown length, which is
zero while partner is silent, so even a seven-card suit falls short. The
generic game rule needs 25 combined points with partner's shown floor. The
high-level double needs 19 HCP (`high_level_double = Some(19)`). So
`AKJ6532.J.A7.Q42` passes over `(4♥)`.

**Authored (default off).** Two knobs on `InstinctProfile`, both default
`None` (byte-identical), no web toggle.
`decision.instinct.four_level_overcall: Option<u8>` (CLI
`bba-gen --ns-four-level-overcall POINTS`) bids `4♥` or `4♠`, a major they
have not bid, under `Some(p)` on `p` points and six cards when our side has
not bid (a double is not a bid, so a hand that doubled earlier, or whose
partner did, qualifies), the penalty latch is not in force
(`may_pull_penalty`), and their live undoubled bid is a four-level suit bid
(`4♣`, `4♦` or `4♥`). Points are the ladder's point count, the overcall
table's currency (HCP plus upgrades), not raw HCP.
`decision.instinct.four_level_overcall_five: Option<u8>` (CLI
`bba-gen --ns-four-level-overcall-five CARDS`, requiring the first flag) adds
under `Some(n)` five cards with at most `n` cards in the suit of their live
bid, on the same points; it does nothing while `four_level_overcall` is
`None`. Weight is 105 (100 plus the major bonus), the overcall rule's weight:
above the high-level double (85) and pass, and below `game_level_fit` (125)
and the forced advances of partner's double (145). Natural, to play, no alert,
no upper limit. Examples at `Some(13)`: `AKJ6532.J.A7.Q42` bids `4♠` over
`(4♥)`, `(1♥) - (4♥)`, `(3♥) - (4♥)` and `(4♥) - -`; `A7.AKJ653.J2.Q42` bids
`4♥` over `(4♣)`. `KQJ653.4.A72.842` (10 HCP) passes at 13 and bids at 10.
With five: `AK963.4.AJ2.Q943` over `(1♥) - (4♥)` bids `4♠` at
`four_level_overcall_five = Some(1)` and passes at `Some(0)` or `None`. Fixed,
not knobs: majors only; their bid at the four level only (not `(3♠) 4♥`, where
the trace found +178 / +54 on 123 boards); not once our side has bid; not
while partner's double of their bid is live (the forced-advance rules own
that). Continuations, checked by probe and not authored: partner passes
`(4♥) 4♠ -` on a flat 12 HCP and on 17 HCP with a doubleton spade, so there is
no slam try (a named ceiling); over `(4♥) 4♠ (5♥)` the existing
`double_over_our_game` count doubles; `(4♥) 4♠ (X)` is passed. Caveats: the
trace counts the net's choices, not this rule's (boards where both floors pass
are absent, and the trace bands are HCP while the rule counts points);
double-dummy cannot price what `4♠` does to their five-level decision. Tests:
`four_level_overcall_bids_a_long_major_over_their_four_level_bid` and
`four_level_overcall_is_inert_under_the_net_floor`.

**The A/B.** `scripts/ab-four-level-overcall.sh`, queued 2026-12-14 as
`four-level-overcall`: the ladder (`--our-floor american-instinct`) against
BBA, 819,200 boards per arm per cell, four vulnerability cells, one fresh
seed. Arms: `base` (off), `p13` (`Some(13)`), `p10` (`Some(10)`), `f1`
(`Some(10)` with `four_level_overcall_five = Some(1)`). Results in
`ab-results/four-level-overcall`. Pre-registered in the runner's header: the
widest arm that wins plain in all four cells, and whose step from the next
narrower arm is not a plain loss in any cell, is proposed to jdh8 as the
default (the flip is his and owes `scripts/smoke-identity.sh` with `default`);
otherwise both knobs stay `None`, and a plain loss in any cell owes a trace of
the worst boards by class. Upper-bound predictions, plain / PD IMPs a board:
`p13` +0.0014 / +0.0008, `p10` +0.0019 / +0.0011, `f1` +0.0028 / +0.0018, each
on under 0.1% of boards. The node is defensive (they opened), so the shipped
`american()` answers with the net and should never consult the rule; a unit
test asserts it and the flip's smoke identity will check it. Read below.

**Smoke identity of the default-off add (read 2026-12-15).** Pueue 2
`smoke-four-level-overcall` (`scripts/smoke-identity.sh cc2154cf`, snapshot
`1a914f99`, the tree landed on `main` unchanged; `smoke-default`, seed 1,
400,000 boards per arm): `IDENTICAL` on `default` (`american()`) and
`IDENTICAL` on `instinct` (the ladder arm). With both knobs `None` the add
moves no call on either arm, so it owes KR1 nothing further; a flip owes its
own identity run.

**The A/B, read 2026-12-15.** Pueue 3 `four-level-overcall`, `7a028b61` (main
tree), `scripts/ab-four-level-overcall.sh`, `SEED_BASE=1797277763851346966`,
ladder (`--our-floor american-instinct`) vs BBA, 819,200 boards/arm/cell
(`none`/`ns`/`ew`/`both`), δ = 0.002 IMPs/board. Arms: `base` (both off),
`p13` (`four_level_overcall = Some(13)`), `p10` (`Some(10)`), `f1`
(`Some(10)`, `four_level_overcall_five = Some(1)`). Plain / PD IMPs/board
±95% CI (`ab-dump-diff`; `NI` = non-inferior). Read-first: all 1,097 (`p13`),
2,608 (`p10`), 5,278 (`f1`) divergent boards vs `base` parted at 4♥/4♠ (`base`
pass/X) over their live undoubled 4♣/4♦/4♥ before our side bid; no exception.

| Arm | Cell | Fired | Plain           | PD              | Verdict   |
| --- | ---- | ----: | --------------- | --------------- | --------- |
| p13 | none |   286 | +0.0018 ±0.0003 | +0.0012 ±0.0003 | win / win |
| p13 | ns   |   220 | +0.0016 ±0.0003 | +0.0012 ±0.0003 | win / win |
| p13 | ew   |   330 | +0.0025 ±0.0004 | +0.0014 ±0.0004 | win / win |
| p13 | both |   261 | +0.0019 ±0.0004 | +0.0012 ±0.0003 | win / win |
| p10 | none |   643 | +0.0027 ±0.0005 | +0.0019 ±0.0004 | win / win |
| p10 | ns   |   585 | +0.0018 ±0.0005 | +0.0010 ±0.0005 | win / win |
| p10 | ew   |   716 | +0.0038 ±0.0006 | +0.0023 ±0.0005 | win / win |
| p10 | both |   664 | +0.0027 ±0.0006 | +0.0015 ±0.0005 | win / win |
| f1  | none | 1,312 | +0.0044 ±0.0007 | +0.0027 ±0.0007 | win / win |
| f1  | ns   | 1,162 | +0.0021 ±0.0008 | +0.0003 ±0.0008 | win / NI  |
| f1  | ew   | 1,450 | +0.0068 ±0.0008 | +0.0041 ±0.0008 | win / win |
| f1  | both | 1,354 | +0.0042 ±0.0009 | +0.0018 ±0.0008 | win / win |

Every arm beat its trace upper bound (plain / PD, `none` and `both`: `p13`
+0.0014 / +0.0008, `p10` +0.0019 / +0.0011, `f1` +0.0028 / +0.0018; measured
plain: +0.0018 and +0.0019, +0.0027 and +0.0027, +0.0044 and +0.0042). The
trace counted only net-bid boards; the rule also bid hands the net passed.

| Step    | Cell | Fired | Plain           | PD              | Verdict   |
| ------- | ---- | ----: | --------------- | --------------- | --------- |
| p10-p13 | none |   357 | +0.0009 ±0.0004 | +0.0007 ±0.0003 | win / win |
| p10-p13 | ns   |   365 | +0.0002 ±0.0004 | -0.0002 ±0.0004 | NI / NI   |
| p10-p13 | ew   |   386 | +0.0014 ±0.0004 | +0.0009 ±0.0004 | win / win |
| p10-p13 | both |   403 | +0.0008 ±0.0005 | +0.0003 ±0.0004 | win / NI  |
| f1-p10  | none |   679 | +0.0017 ±0.0005 | +0.0008 ±0.0005 | win / win |
| f1-p10  | ns   |   583 | +0.0003 ±0.0005 | -0.0007 ±0.0006 | NI / LOSS |
| f1-p10  | ew   |   743 | +0.0030 ±0.0006 | +0.0017 ±0.0006 | win / win |
| f1-p10  | both |   695 | +0.0015 ±0.0006 | +0.0003 ±0.0006 | win / NI  |

`f1` vs `base` (5,278 boards, total IMPs plain / PD): +14,394 / +7,316 (+2.73
/ +1.39 per fired). `base`: pass 4,891 (+12,559 / +5,838), X 387 (+1,835 /
+1,478). Seat: direct 3,398 (+11,113 / +6,943), balancing 1,880 (+3,281 /
+373). Bid: 4♥ 3,585 (+9,106 / +6,082), 4♦ 1,011 (+3,331 / +939), 4♣ 682
(+1,957 / +295). Earlier X: none 4,751 (+11,853 / +5,588), bidder 340 (+1,607
/ +927), partner 187 (+934 / +801). Holding: 7+ 544 (+2,727 / +1,890), 6
2,027 (+6,224 / +3,569), 5 (<=1 theirs) 2,707 (+5,443 / +1,857). Their suit,
6+: 0: 413 (+2,014 / +1,741), 1: 1,015 (+4,361 / +3,056), 2: 829 (+2,085 /
+820), 3: 240 (+350 / -156), 4: 61 (+181 / +96), 5: 13 (-40 / -98); 5-card:
0: 720 (+2,607 / +1,463), 1: 1,987 (+2,836 / +394). HCP (ladder pts, <10 on
upgrades), 6+: <10 624 (+1,177 / +962), 10-12 1,082 (+2,511 / +1,283), 13-15
457 (+2,578 / +1,633), 16+ 408 (+2,685 / +1,581); 5-card: <10 679 (+568 /
+122), 10-12 1,116 (+379 / -724), 13-15 470 (+2,229 / +1,227), 16+ 442
(+2,267 / +1,232). Final contract (`f1`): our 4M undbl 1,417 (+6,412 / +250),
our 4M X 1,182 (-5,465 / -6,410), their 5-level X 1,880 (+10,914 / +10,838),
their 5-level undbl 532 (+1,774 / +2,280), our 5+ 101 (+318 / -85), their
slam 115 (+424 / +480), their 4♠ 51 (+17 / -37). BBA bid five on 2,412 of
5,278 (46%, +12,688 of +14,394 plain); our 4M (2,599) netted +947 / -6,160.

| Cell | f1 vs base            | Their 5-level X     | Our 4M X            |
| ---- | --------------------- | ------------------- | ------------------- |
| none | 1,312 +3,640 / +2,189 | 485 +2,320 / +2,441 | 269 -1,091 / -1,317 |
| ns   | 1,162 +1,703 / +274   | 246 +596 / +1,002   | 308 -2,042 / -2,270 |
| ew   | 1,450 +5,594 / +3,357 | 664 +4,912 / +4,370 | 280 -631 / -859     |
| both | 1,354 +3,457 / +1,496 | 485 +3,086 / +3,025 | 325 -1,701 / -1,964 |

`ns` was weakest: BBA at favourable vul saved least profitably for us and our
4M X cost most. Step `f1-p10` by cell and HCP: `none` <10 162 (+175 / +108),
10-12 273 (+100 / -169), 13-15 119 (+550 / +344), 16+ 119 (+547 / +328); `ns`
<10 163 (-92 / -223), 10-12 247 (-399 / -669), 13-15 90 (+322 / +180), 16+ 78
(+378 / +162); `ew` <10 172 (+338 / +248), 10-12 300 (+655 / +338), 13-15 135
(+739 / +425), 16+ 130 (+713 / +420); `both` <10 182 (+147 / -11), 10-12 282
(-14 / -243), 13-15 116 (+514 / +202), 16+ 111 (+577 / +311). At `ns`: bal
260 (-120 / -452), direct 318 (+329 / -98); singleton 428 (-186 / -746), void
150 (+395 / +196). The 5-card step earned plain on 13+ HCP in every cell; <13
HCP was flat-to-negative vul (`ns` 410, -491 / -892; `both` 464, +133 / -254)
and positive non-vul; no 13-point 5-card arm was run (lead, not measurement).

**Verdict.** By the pre-registered rule, `f1` is widest, won plain in all 4
cells, with no plain `f1-p10` loss (win, non-inferior, win, win);
`four_level_overcall = Some(10)` with `four_level_overcall_five = Some(1)` is
proposed to jdh8 as ladder default. `ns` step PD loss (-0.0007 ±0.0006) is
recorded, no veto vs BBA. Flip is jdh8's and owes `scripts/smoke-identity.sh`
`default`; inert under net floor, so `american()` should read `IDENTICAL`.

- **Flag 1 (opponent dependence).** 88% of plain gain (+12,688 of +14,394) was
  BBA bidding five over 4M, mostly doubled. Real vs BBA (its doubles and saves
  are already in plain) but BBA's behaviour; BEN has not seen this rule, and
  DD cannot say whether another opponent takes the same push.
- **Flag 2 (defect, unfixed).** On 6-5 majors, `f1` bid the 5-card suit: 21
  `f1` vs `p10` boards parted between overcalls (+17 / -1): `AKQ843.AK985.J.A`
  over `(3♦) - (4♦)` bid 4♥ (`f1`) vs 4♠ (`p10`), `QT9854.AK964.AQ.` over
  `(3♣) - (4♣)` likewise; both weigh 105, ties went to hearts. Proposed
  reversible default: 5-card yields to qualifying 6-card major (21/3.3M).

**Six-five in the majors, fixed 2026-12-15.** Flag 2 of the A/B read found 21
boards of 3.3 million (`f1` vs `p10`, +17 / -1 total IMPs, plain / PD) where
six of one major and five of the other bid the five-card suit: both rules
weigh 105 and hearts are tried first. Fixed in `four_level_overcall`
(`src/bidding/instinct.rs`): the rule for a major now stands aside when the
other major is strictly longer and opponents have not bid it. Over
`(3♦) - (4♦)`, 6♠5♥ and 7♠6♥ now bid 4♠ (`AKQ843.AK985.J.A` bids 4♠ under
`f1`); when opponents have bid the longer major (`(1♠) - (4♦)`), the five
hearts still bid 4♥. Equal lengths (5-5, 6-6) are unchanged: both rules
qualify and hearts go first (jdh8 chose to leave that as measured). Not
separately measured (too few boards); covered by the flip's smoke identity
and new assertions in
`four_level_overcall_bids_a_long_major_over_their_four_level_bid`.

**Flipped 2026-12-15.** `InstinctProfile::default()` now has
`four_level_overcall: Some(10)` and `four_level_overcall_five: Some(1)`
(arm `f1`), per jdh8's 2026-12-15 decision under the pre-registered rule. On
the ladder arm (`american_instinct()`) vs BBA (819,200 boards/arm/cell, pueue
`four-level-overcall`), `f1` gained plain +0.0044 / +0.0021 / +0.0068 /
+0.0042 and PD +0.0027 / +0.0003 / +0.0041 / +0.0018 (none / ns / ew / both)
on 0.14% to 0.18% of boards. Recorded trade-offs: the five-card step lost
-0.0007 ±0.0006 PD at ns, and 88% of the plain gain is BBA bidding five over
our 4M (accepted on BBA evidence without a prior BEN check; BEN sees it at
its next re-anchor). `american()` is expected unchanged: the rule is inert
under the net floor (`four_level_overcall_is_inert_under_the_net_floor`).
The flip's smoke identity, read 2026-12-15: **IDENTICAL** on `american()`
(pueue `smoke-four-level-overcall-flip`, `scripts/smoke-identity.sh f75b986c
ab-results/smoke-four-level-overcall-flip 400000 default`, seed 1; arm
`default` only since the ladder arm moves by design, against control
`f75b986c` on main before the six-five fix so the run covers both the fix
and the flip).
`bba-gen` flags `--ns-four-level-overcall POINTS` and
`--ns-four-level-overcall-five CARDS` now override the default only when
given (the second no longer requires the first); new
`--ns-no-four-level-overcall` turns the rule off and new
`--ns-no-four-level-overcall-five` restores six cards only.
`scripts/ab-four-level-overcall.sh` pins every arm with these flags so a
rerun measures the same four arms. No web toggle, no alert, and no
convention-card change (the call is natural).

**The five-card floor, authored and queued 2026-12-15.** In the A/B trace,
the five-card step (`f1 - p10`) earned plain on 13+ HCP in every cell; under
13 HCP it lost vulnerable (ns: 410 boards, -491 / -892 total IMPs, plain /
PD; both: 464, +133 / -254) and gained non-vulnerable (none: 435, +275 / -61;
ew: 472, +993 / +586). New knob
`decision.instinct.four_level_overcall_five_points: Option<u8>` defaults to
`None` (byte-identical: five cards need `four_level_overcall`'s points);
`Some(p)` requires `p` ladder points on five cards while six cards still need
`four_level_overcall`'s (ladder count, not raw HCP as in the trace bands).
CLI: `bba-gen --ns-four-level-overcall-five-points POINTS`. Over
`(1♥) - (4♥)` at `Some(13)`, `AK963.4.AJ2.Q943` (14 HCP) still bids 4♠,
while a five-card 10-count (`KQJ63.4.A872.842`) bids at `None` and passes
at `Some(13)` (new assertions in
`four_level_overcall_bids_a_long_major_over_their_four_level_bid`).
Default-off smoke identity, read 2026-12-15: **IDENTICAL** on both arms
(pueue `smoke-four-level-five-points`, `scripts/smoke-identity.sh 61590cb4`,
400,000 boards, seed 1, control = the flip commit).

- **Run.** `scripts/ab-four-level-overcall-five.sh`, pueue
  `four-level-overcall-five`, results `ab-results/four-level-overcall-five`:
  ladder arm vs BBA, 819,200 boards/arm/cell, four cells, one fresh seed.
- **Arms.** `base` (flipped default: `Some(10)`, five at `Some(1)`) and `q13`
  (`--ns-four-level-overcall-five-points 13`). jdh8 chose one arm, 13 points
  at every vulnerability, over a vulnerable-only gate (the ladder's overcall
  table has no vulnerability-dependent row anywhere else).
- **Pre-registered rule (2026-12-15).** `q13` replaces the default only on a
  plain win in all four cells; otherwise the knob stays `None`. If `q13` wins
  plain at ns and both and loses at none and ew, a vulnerable-only floor is
  proposed to jdh8, not built.
- **Expected size and read order.** From the trace (an upper bound in the
  vulnerable cells): about +0.0006 plain at ns, about -0.0002 at both, and
  losses of about -0.0003 at none and -0.0012 at ew; a 4/4 win is not the
  expected outcome, and the run measures the split. Every divergent board
  parts at `base`'s five-card 4♥/4♠ where `q13` passes or doubles; break down
  first by cell, points, seat, and final contract.

**The five-card floor, read 2026-12-15: `q13` wins plain only at ns and loses
at ew; the knob stays `None`.** Pueue `four-level-overcall-five`
(`scripts/ab-four-level-overcall-five.sh`, snapshot `48b73cc9`,
`SEED_BASE=1797339588264980403`), 819,200 boards per arm per cell vs BBA,
delta 0.002 IMPs/board (`q13` vs `base`, IMPs/board ±95%; cells named by who
is vulnerable: none, ns (we), ew (they), both).

| Cell | Plain | PD | Divergent | IMPs plain / PD |
| --- | --- | --- | --- | --- |
| none | -0.0001 ±0.0004 (non-inferior) | +0.0003 ±0.0004 (non-inferior) | 395 | -77 / +235 |
| ns | +0.0005 ±0.0004 (win) | +0.0013 ±0.0005 (win) | 402 | +449 / +1,036 |
| ew | -0.0009 ±0.0005 (loss) | -0.0005 ±0.0004 (loss) | 423 | -742 / -440 |
| both | -0.0001 ±0.0005 (non-inferior) | +0.0004 ±0.0005 (non-inferior) | 451 | -114 / +364 |

Outcome of `base`'s `4M` (boards: plain / PD IMPs for `q13`):

| Outcome | none | ns | ew | both |
| --- | --- | --- | --- | --- |
| `base`'s `4M` doubled | 111: +727 / +781 | 120: +1,131 / +1,188 | 103: +506 / +551 | 132: +1,049 / +1,117 |
| `base`'s `4M` undoubled | 82: -235 / +121 | 125: -371 / +286 | 57: +6 / +322 | 99: -296 / +232 |
| BBA bid on over `base`'s `4M` | 202: -569 / -667 | 157: -311 / -438 | 263: -1,254 / -1,313 | 220: -867 / -985 |

`q13` saves the doubled `4M` and gives up the boards where BBA bids five over
it; the cell sign is which of the two is bigger. BBA bids on most at ew (62%
of boards) and least at ns (39%). The read-first check passed: every
divergent board (all 1,671) parts at `base`'s `4♥` or `4♠` on a five-card
suit where `q13` passes (373 / 390 / 395 / 432 across none / ns / ew / both)
or doubles (22 / 12 / 28 / 19). The doubles lose in every cell (-100 / -94 /
-116 / -119 plain).

Splits by seat and overcaller's HCP (boards: plain / PD IMPs across none | ns
| ew | both): direct seat 220: -176 / -59 | 213: +84 / +393 | 232: -468 / -392
| 243: -210 / +4; balancing seat 175: +99 / +294 | 189: +365 / +643 | 191:
-274 / -48 | 208: +96 / +360. Dropping the balancing overcall does better
for `q13` than dropping the direct one in every cell. By HCP: 10-12 HCP 220: -6 / +196 |
207: +270 / +643 | 245: -379 / -126 | 234: -5 / +295; 9 or fewer 175: -71 /
+39 | 195: +179 / +393 | 178: -363 / -314 | 217: -109 / +69.

Verdict: one plain win (ns), one plain loss (ew), and two non-inferior, so
`q13` is not a plain win in all four cells; the knob stays `None` and the
default is unchanged. The vulnerable-only proposal's condition is not met
either (both and none are non-inferior, not a win and a loss), so nothing is
proposed. The prediction held in sign and roughly in size at ns and ew. The
ns gain replicates the earlier trace's vulnerable loss of the light five-card
overcall, and the recorded ns PD trade-off of the flip (-0.0007 ±0.0006) is
what `q13` would repair (+0.0013 ±0.0005 PD at ns), at the cost of ew. The
knob stays as an opt-in. Like the flip itself, the result leans on BBA
bidding five over our `4M`; BEN sees it at its next re-anchor.

**Leads left by the same trace.** Not authored and not measured; each figure
is plain / PD on the same 409,600 boards. The net pulls partner's `3NT` to
`4♥` or `4♠` in a major nobody named on 311 boards, +794 / +931 (six cards
124, +435 / +479; five 126, +218 / +247); untraced, and it may be a transfer
the ladder does not read. The same four-level major after our side has bid
(`(1x) 2y (4z) 4M`) occurs on 131 boards, +624 / +478; outside this rule,
which needs `we_have_not_bid`. A first-action five of a minor over their
four-level bid is 55 boards, +214 / +168. A first-action four of a minor over
their three-level bid is 113 boards, +186 / -178, negative on PD. Below the
three level (the net bids a one- or two-level suit where the ladder passes on
9,848 boards, +11,510 / +2,146 before `advance_new_suit` took its share):
opener's two-level rebid over partner's free `1NT`, `1x (1y) 1NT - 2z`, is 403
boards, +307 / +513; the sandwich overcall over `(1x) - (1NT)` is 101 boards,
+402 / +297; the free advance of partner's double is 658 boards, +981 / +662,
which `free_advance` already measured as a plain loss; opener's reopening bid
is 1,430 boards, +750 / -618, negative on PD.
