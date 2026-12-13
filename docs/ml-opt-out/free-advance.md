

**Follow-up authored (2026-12-13): the jump in our own suit.** Part of the
loss (`f0` minus `base`, leap over a two-level raise: 573 boards, -1,688
plain / -2,741 PD IMPs) came from the weight-130 preemptive jump firing on a
suit the bidder named first. Scanning `base-none` counts 1,799 boards of
819,200 where 5 HCP or fewer makes this leap (1,060 after our double, 739
without; count only); the 6+ HCP weight-150 rule is untouched.
`decision.instinct.own_suit_preemptive_jump` (default `true`;
`--ns-no-own-suit-preemptive-jump`) requires partner to have named the suit
first. `scripts/ab-own-suit-jump.sh` (pueue `own-suit-jump`, `--our-floor
american-instinct` against BBA, four cells, 819,200 boards/arm/cell, fresh
seed) prices obstruction because BBA bids over the preempt; only play is
double-dummy. Pre-registered: 4/4 plain DD win proposes off (jdh8's flip,
owing `scripts/smoke-identity.sh` with `default`); otherwise stays on, with
worst boards traced on any plain loss.

**Measured (2026-12-13): off wins plain and PD 4/4, off proposed.** Pueue 1
`own-suit-jump` (`scripts/ab-own-suit-jump.sh ab-results/own-suit-jump`,
snapshot `e9d26836`, `--our-floor american-instinct` vs BBA, four cells x
819,200 boards/arm, `SEED_BASE=1797119060457991465`) compared `off`
(`decision.instinct.own_suit_preemptive_jump = false` via
`--ns-no-own-suit-preemptive-jump`) minus `base` (default `true`), with
delta = 0.002 IMPs/board, plain DD as verdict, and PD as guard (table:
IMPs/board with 95% half-width in parentheses, then total IMPs). Pooled across
3,276,800 boards, `off` fired on 5,441 (0.17%) for +12,133 plain / +23,591 PD
IMPs (+2.23 / +4.34 per fired board), roughly twice as large when we are
vulnerable (`ns`, `both`) as when not, confirming the prior `free-advance`
subset (-1,688 plain / -2,741 PD on 573 boards) over the whole rule.

| cell | fired | plain | PD | verdict |
| --- | ---: | ---: | ---: | --- |
| none | 1,368 | +0.002649 (0.000520), +2,170 | +0.005801 (0.000622), +4,752 | win / win |
| ns | 1,354 | +0.004961 (0.000647), +4,064 | +0.009121 (0.000802), +7,472 | win / win |
| ew | 1,368 | +0.002511 (0.000583), +2,057 | +0.005507 (0.000673), +4,511 | win / win |
| both | 1,351 | +0.004690 (0.000677), +3,842 | +0.008369 (0.000803), +6,856 | win / win |

- **Read-first check:** all 5,441 divergent boards part at `base`'s four-level
  bid in a suit the bidder named first and partner raised directly on the
  previous round; none parts elsewhere or at an opponent's call. `off` passes
  on 5,415, bids three of the suit on 23, and doubles on 3.
- **By suit:** major (`4♥`/`4♠`) 4,072, +8,990 / +17,554 (+2.21 / +4.31 per
  board); minor (`4♣`/`4♦`) 1,369, +3,143 / +6,037 (+2.30 / +4.41).
- **By opener:** we 3,339, +7,005 / +14,564 (+2.10 / +4.36); they 2,102,
  +5,128 / +9,027 (+2.44 / +4.29).
- **By whether our side had doubled:** yes 3,360, +7,426 / +13,671 (+2.21 /
  +4.07); no 2,081, +4,707 / +9,920 (+2.26 / +4.77).
- **By partner's raise level:** two-level 2,460, +7,031 / +13,411 (+2.86 /
  +5.45); three-level 2,981, +5,102 / +10,180 (+1.71 / +3.41).
- **By call on the bidder's right:** pass 2,895, +5,284 / +11,332; bid 2,004,
  +5,199 / +9,257; double 542, +1,650 / +3,002.
- **By what followed `base`'s leap:** passed out 3,702, +4,445 / +16,193
  (+1.20 / +4.37); BBA doubled 1,109, +8,255 / +8,446 (+7.44 / +7.62); BBA bid
  on 619, -552 / -1,041 (-0.89 / -1.68); we moved again 11, -15 / -7.
- **In `off` after our pass (5,415 boards):** BBA also passed 3,957, +9,008 /
  +17,098; BBA bid 1,363, +2,930 / +6,244; BBA doubled 95, +151 / +203.
- **Reading:** no slice is negative for `off` except the 619 boards where BBA
  bid over the leap (the only place the preempt worked as obstruction, earning
  under 1 IMP a board). BBA doubles the leap on a fifth of the boards and
  collects 7.4 IMPs each; when BBA passes it out, the contract simply fails
  more than the partscore would have cost. The loss is uniform across majors
  and minors, openers and overcallers, with or without our double, so it is
  the rule's shape (a bust counting its own five cards as support), not one
  lane. Double-dummy is blind to obstruction, but BBA's real calls over the
  leap are in the plain number.

**Status.** The pre-registered rule (4/4 plain DD win) holds, so
`decision.instinct.own_suit_preemptive_jump = false` is proposed to jdh8 as
the default. Nothing flips on this read: the knob stays `true` until jdh8
decides. Flipping it is his call and owes `scripts/smoke-identity.sh` with
`default` (the ladder floors `american()` in the constructive lanes, where the
leap also occurs, so `american()` may move). The conditional re-run of the
free advance without the `(1NT)` lane stays a proposal until jdh8 flips this
knob.
