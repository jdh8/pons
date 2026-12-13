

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

**Flipped (2026-12-13, jdh8).** `decision.instinct.own_suit_preemptive_jump`
on `InstinctProfile` now defaults to `false` (was `true`), adopting the
proposal of the measured block above (pueue `own-suit-jump`,
`scripts/ab-own-suit-jump.sh`, ladder vs BBA, 819,200 boards/arm/cell, read
2026-12-13, commit `ce97e53d`: off won plain DD and PD 4/4, plain +0.0026 /
+0.0050 / +0.0025 / +0.0047 and PD +0.0058 / +0.0091 / +0.0055 / +0.0084
IMPs/board at none / ns / ew / both over 5,441 divergent boards). The ladder's
preemptive jump to game (weight 130: four of partner's last suit, three or
more shown, five-card support, under 6 HCP) no longer fires in a suit the
bidder named first and partner merely raised; the weak raise of a suit partner
named first and the 6+ HCP weight-150 rule are unchanged (e.g.
`JT962.K53.T75.T4` after `(1♥) X - 1♠ (2♥) 2♠ -` now passes where it bid `4♠`;
over `(1♥) 1♠ (2♥)` it still bids `4♠`). In `bba-gen`,
`--ns-no-own-suit-preemptive-jump` is replaced by
`--ns-own-suit-preemptive-jump`, which turns the jump back on;
`scripts/ab-own-suit-jump.sh` spells it on its `base` arm so a rerun measures
the same pair, and test
`own_suit_preemptive_jump_off_keeps_the_jump_for_partners_suit` asserts the
new default and builds its on arm explicitly. `american_instinct()` moves by
design; `american()` may move because the ladder floors its constructive
lanes, where the leap also occurs (739 of the 1,799 scanned boards were
without our double, e.g. `1♣ (1♥) 1♠ - 2♠ - 4♠`). Guard queued as pueue
`smoke-own-suit-jump` (`scripts/smoke-identity.sh eba037fb
ab-results/smoke-own-suit-jump 400000 default`), read owed; `MOVED` owes an
`american()` pair (`scripts/ab-default-flip-american.sh ...
--ns-own-suit-preemptive-jump`).

**Identity read (2026-12-13): `american()` moved.** Guard pueue 0
`smoke-own-suit-jump` (`scripts/smoke-identity.sh eba037fb
ab-results/smoke-own-suit-jump 400000 default`) compared candidate `5b186b68`
(`decision.instinct.own_suit_preemptive_jump` default `false`) against control
`eba037fb` on seed 1 (`american()` in self-play) and returned `MOVED` on 136
of 400,000 auctions (0.034%; exit 1, so pueue shows `Failed` for the verdict,
not a crash). All 136 are uncontested or lightly contested constructive
auctions where the ladder floors `american()`, parting at control's four-level
leap by a hand under 6 HCP in a suit it named first and partner raised; the
candidate passes on 132, bids `3♠` on 3, and bids `3NT` on 1, changing the
final contract's last bid on 132 of the 136. Of the 136, 98 are the weak-two
opener bidding again over partner's raise (`2♠ - 3♠ - 4♠` 52, `2♥ - 3♥ - 4♥`
33, `2♦ - 3♦ - 4♦` 13, with any leading passes): under 6 HCP with a six-card
suit, opener's own cards passed for "five-card support" of partner's last
suit, the preempter bidding twice. The other 38 follow our one-level opening:
responder's bust leaping over opener's single raise (`1♣ - 1♠ - 2♠ - 4♠` 16,
`1♦ - 1♥ - 2♥ - 4♥` 8, `1♣ - 1♥ - 2♥ - 4♥` 5, `1♦ - 1♠ - 2♠ - 4♠` 4), 1 over a
jump raise (`1♣ - 1♠ - 3♠ - 4♠`), and 4 contested after their reopening double
(`4♠` became `3♠` on 3, `4♦` became `3NT` on 1). The ladder A/B never saw most
of these: its 5,441 boards were contested against BBA, and the weak-two
re-raise was not named in the scan. Owed under the project rule and queued:
the plain-DD non-inferiority pair on `american()` against BBA, pueue
`own-suit-jump-american` (`scripts/ab-default-flip-american.sh
ab-results/own-suit-jump-american --ns-own-suit-preemptive-jump`), four cells,
1,638,400 boards per arm per cell (about 550 fired a cell at this rate), fresh
seed; `flip` holds the old default, so `5b186b68` reads as `base` minus
`flip`. The default stays `false` meanwhile.

**Pair read (2026-12-13): off wins plain and PD 4/4 on `american()`; `false`
stands by the rule.** Pueue 2 `own-suit-jump-american`
(`scripts/ab-default-flip-american.sh ab-results/own-suit-jump-american
--ns-own-suit-preemptive-jump`), `american()` (shipped net-floor system) vs
BBA, four vulnerability cells, 1,638,400 boards/arm/cell,
`SEED_BASE=1797149008281743407`, worktree snapshot `16f22882` (unsigned twin
of `a924a39e`). The `flip` arm is the old default (jump on): knob
`decision.instinct.own_suit_preemptive_jump` was flipped to `false` on
2026-12-13 (`5b186b68`), moving 136 of 400,000 `american()` smoke identity
auctions, so numbers are base minus flip (what the flip made). By cell
none/ns/ew/both: fired 149/243/168/248 (808 of 6,553,600; 0.012%). Plain DD
total IMPs (IMPs/board +- 95% half-width): +330 (+0.000201 +-0.000060), +669
(+0.000408 +-0.000100), +431 (+0.000263 +-0.000065), +682 (+0.000416
+-0.000101); PD: +675 (+0.000412 +-0.000089), +1,451 (+0.000886 +-0.000152),
+825 (+0.000504 +-0.000096), +1,485 (+0.000906 +-0.000153); pooled +2,112
plain / +4,436 PD IMPs. Pre-registered rule (delta 0.002 IMPs/board): flip
wins plain 4/4, or plain non-inferior 4/4 with PD win 4/4 -> the flip goes
ahead. Here plain wins 4/4 (every lower bound above 0), PD wins 4/4, and no
cell is void: first branch, `false` stands on `american()`, nothing owed on
this flip. The effect is real but tiny: at most +0.0004 plain IMPs/board,
about 1 board in 8,100. Read-first check: 798 of 808 divergent boards part at
flip's four-level leap in its own raised suit against base's pass (e.g.
`2♠ - 3♠ - 4♠` flip vs `2♠ - 3♠ - -` base; `1♣ - 1♥ - 2♥ - 4♥` vs
`1♣ - 1♥ - 2♥ - -`); the other 10 are the advancer of our takeout double
bidding four of its raised minor (flip) where base bids 3NT (e.g.
`(1♥) X - 2♣ - 3♣ (3♥) - - X -` flip `4♣`, base `3NT`): -56 plain / -81 PD
for base on those 10, the only slice where off loses, and they are 5 distinct
deals repeated across cells (cells share the seed, so deals recur). On the
798 by our opening (boards, plain / PD IMPs, per board): weak two 573, +1,459
/ +3,157 (+2.55 / +5.51), with BBA passing out 565 (+1,482 / +3,163) and
acting on 8 (-23 / -6); one-level 225, +709 / +1,360 (+3.15 / +6.04), with
BBA passing out 182 (+564 / +1,076) and acting (a reopening double) on 43
(+145 / +284). BBA lets the partscore play 747 of 798 times, so the gain is
simply the game that goes down not being bid. By leap suit (all 808): 4♠ 341
(+896 / +1,839), 4♥ 312 (+868 / +1,815), 4♦ 148 (+403 / +852), 4♣ 7 (-55 /
-70). The conditional free-advance re-run is not queued: its suit lane
without the leap is at most +0.0002 plain IMPs/board, under resolution.
