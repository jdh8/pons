# Five queued follow-up leads (2026-12-11)

This file holds the batch authoring and A/B reads for five follow-up knobs
(`three_level_double_minor_support`, `three_level_double_shortness`,
`game_level_fit_over_five`, `three_level_fit_not_vulnerable`, and
`trusted_one_notrump_count`) spun off from earlier lanes. It is part of [the
deterministic campaign](../ml-opt-out.md), and any "§N" reference inside it
points to that plan's sections.

## Five queued leads: authored (2026-12-11)

The five leads the sections above left unqueued are now knobs of
`InstinctProfile` (`decision.instinct`), all default-off or default-unchanged,
so the ladder and `american()` are byte-identical until one is flipped. Each
is a ladder rule (§4, first row). The runners are ladder vs BBA
(`--our-floor american-instinct`), plain DD the verdict and PD the guard,
δ = 0.002 IMPs/board, one fresh seed each, with the decision rule
pre-registered in the runner's header. No number is read yet.

| Knob | `bba-gen` flag | What it does | Evidence | Runner, arms |
| --- | --- | --- | --- | --- |
| `three_level_double_minor_support` (`None`) | `--ns-three-level-double-minor-support` | `Some(n)`: no generic takeout double of their three-level bid with `n` cards in a minor partner bid (reading: natural) | pueue 37: 3,316 such doubles of 3,276,800, all 15+ HCP, −5,847 plain IMPs (−1.76 / −5.06 a board) | `ab-three-level-double-shape.sh`: `m3` |
| `three_level_double_shortness` (`None`) | `--ns-three-level-double-shortness` | `Some(n)`: no generic takeout double of their three-level suit bid with more than `n` cards in it | pueue 28: 15,070 doubles on 16+ HCP with a doubleton or longer, −11,670 plain IMPs | same runner: `s2`, `s1` |
| `game_level_fit_over_five` (on) | `--ns-no-game-level-fit-over-five` | off: `game_level_fit` answers their `4♥` and `4♠` only | pueue 35: 755 boards at ns over their five-level bid, −827 plain / −2,058 PD IMPs | `ab-game-level-fit-five.sh`: `cut` |
| `three_level_fit_not_vulnerable` (`None`) | `--ns-three-level-fit-not-vulnerable` | `Some(n)`: the `three_level_fit` threshold while we are not vulnerable | pueue 29: the ninth trump on top of ten, +0.0100 (none) / +0.0077 (ew) plain, a loss at ns and both | `ab-three-level-fit-split.sh`: `t10`, `split` |
| `trusted_one_notrump_count` (`None`) | `--ns-trusted-one-notrump-count` | `Some(n)`: `partner_notrump_stops` trusts a live `1NT` only when our HCP plus partner's shown floor reach `n` | pueue 31: 473 trusted `1NT` raises under 24 true combined HCP of 6,553,600 boards, −496 plain / −1,424 PD IMPs | `ab-trusted-notrump-count.sh`: `c26`, `c27` |

Scope. The minor-support bar is scoped to their three-level bid, where the
evidence is, and it counts our own minor that partner raised
(`1♦ (1♠) 2♦ (3♠)`), since the trace's raises included those. The two double
gates overlap and share one `base` arm; each is read against `base` and they
are not summed. The shortness gate binds the 17-point double (the shape
double is already short) and is silent over their `3NT`. The fit split runs
the cells none and ew only: at ns and both `split` is `t10` by construction,
and pueue 29 stands there. `three_level_fit` itself is held at `None` by its
`american()` pair, so a ladder win for the split flips nothing alone and
owes the split on `american()`. The notrump count is worth about +0.0001
plain IMPs/board if only the negative class goes, and it counts the shown
floor where the trace counted true HCP; a recorded wash is the expected
read. The double-shape and fit-split runs are 819,200 boards per arm per
cell, the other two 1,638,400.

Status: queued 2026-12-11 behind `anchor-f5237c0c` as
`three-level-double-shape`, `game-level-fit-five`, `three-level-fit-split`,
and `trusted-notrump-count`. All four are read (below).

**Measured (2026-12-11), the two double-shape gates: `m3` and `s2` win 4/4 on
plain and PD; `s1` wins 3/4 on plain (`non-inferior` at none) and splits on
vulnerability.** `scripts/ab-three-level-double-shape.sh` (pueue task
`three-level-double-shape`, worktree snapshot `9d51c7a6`, later committed as
`6a2132b4`, `SEED_BASE=1796921681949242298`, results
`ab-results/three-level-double-shape`) ran ladder
(`--our-floor american-instinct`) vs BBA over 819,200 boards/arm/cell across
the four cells (delta 0.002) with arms `base` (HCP floor 15, no shape gate),
`m3` (`three_level_double_minor_support = Some(3)`: pass instead of the
generic takeout double of their three-level bid with three or more cards in a
minor partner bid), `s2` (`three_level_double_shortness = Some(2)`: pass with
three or more cards in their suit), and `s1` (`Some(1)`: pass with a
doubleton too). Every divergent board (4,565 for `m3`, 9,203 for `s2`, 21,786
for `s1`, pooled over the four cells) parts at `base`'s double of their live
three-level bid where the arm passes; none parts elsewhere.

Per-cell deltas vs `base` in IMPs/board (95% CI), plus `s1 - s2` (the
doubleton alone: 12,706 boards, all with exactly two cards in their suit):

| Arm | Cell | Plain (95% CI) | PD (95% CI) | Fired |
| --- | --- | --- | --- | ---: |
| `m3` | none | +0.0008 ±0.0005 | +0.0096 ±0.0008 | 1,370 |
| `m3` | ns | +0.0028 ±0.0006 | +0.0083 ±0.0008 | 956 |
| `m3` | ew | +0.0021 ±0.0005 | +0.0113 ±0.0009 | 1,316 |
| `m3` | both | +0.0032 ±0.0006 | +0.0089 ±0.0008 | 923 |
| `s2` | none | +0.0022 ±0.0007 | +0.0195 ±0.0012 | 2,814 |
| `s2` | ns | +0.0044 ±0.0008 | +0.0142 ±0.0011 | 1,743 |
| `s2` | ew | +0.0061 ±0.0008 | +0.0233 ±0.0013 | 2,844 |
| `s2` | both | +0.0065 ±0.0008 | +0.0170 ±0.0012 | 1,802 |
| `s1` | none | +0.0005 ±0.0011 | +0.0390 ±0.0017 | 6,594 |
| `s1` | ns | +0.0078 ±0.0012 | +0.0308 ±0.0017 | 4,186 |
| `s1` | ew | +0.0072 ±0.0012 | +0.0454 ±0.0019 | 6,665 |
| `s1` | both | +0.0120 ±0.0012 | +0.0369 ±0.0018 | 4,341 |
| `s1 - s2` | none | -0.0018 ±0.0008 | +0.0195 | 3,815 |
| `s1 - s2` | ns | +0.0035 ±0.0009 | +0.0166 | 2,466 |
| `s1 - s2` | ew | +0.0012 ±0.0009 | +0.0221 | 3,860 |
| `s1 - s2` | both | +0.0055 ±0.0010 | +0.0199 | 2,565 |

Verdicts: `m3` and `s2` win 4/4 on plain and 4/4 on PD; `s1` is
`non-inferior` on plain at none (not a win) and wins at ns, ew, and both,
with PD win 4/4; `s1 - s2` is a plain `loss` at none and wins 4/4 on PD. PD
wins everywhere, leaving no PD loss to record.

Pre-registered rule applied: `m3` wins plain in all four cells and beats its
prediction of about +0.0018 plain IMPs/board (pooled +0.0022), so `Some(3)`
is proposed to jdh8 as the default. For shortness, the rule proposes the
tighter arm that wins plain 4/4 and is not beaten on plain by the other in
any cell beyond delta: `s1` fails 4/4 (none is only `non-inferior`), so it
stays off; `s2` wins 4/4, but `s1` beats it beyond delta at ns (+0.0035) and
both (+0.0055), so by the letter of the rule neither arm is proposed
outright. Reading the numbers, `Some(2)` is safe in every cell and a strict
improvement on `base`, while the doubleton pass is a vulnerability question
(it wins when we are vulnerable, loses at none, and is small at ew). Agent
recommendation: flip `Some(2)` now and treat the doubleton as a separate
vulnerable-only lead, which needs a new knob and its own fresh-seed A/B
because the vulnerability split is post hoc on this seed.

Class breakdown, pooled over the four cells (positive = the pass gains;
per-board values are plain or plain / PD):

- `m3` (4,565 boards, +7,288 plain IMPs, +1.60 / +6.83 a board): by HCP, 15
  is the only losing strength (768 boards, -0.20 / +4.22), while 16 is +1.42,
  17 +2.27, 18 +2.19, 19 +2.16, and 20+ +1.09 plain. By length in partner's
  minor: three 1,599 boards (+2.00), four 1,599 (+1.85), five 1,002 (+0.98),
  six 327 (+0.68), and seven or more 38 boards, negative (-71 plain IMPs). By
  who has acted: the doubler's first action facing partner's minor bid loses
  on plain (404 boards, -2.04 / +2.77, -823 plain IMPs), while after the
  doubler has already acted it gains +1.95 / +7.23 over 4,161 boards;
  exempting the doubler's first action would return about 823 plain IMPs over
  3,276,800 boards (+0.00025 a board), a small lead not authored. By their
  bid: `3♠` 2,233 boards (+2.50), `3♥` 1,767 (+1.07), `3♦` 510 (-0.35), `3♣`
  55 (-0.20) plain. By whose minor: partner bid it first 3,158 boards (+1.94
  / +7.46); doubler bid it first and partner raised 1,407 boards (+0.83 /
  +5.43). By length in their suit: positive at every length from void to five
  (singleton +1.48, doubleton +1.64, three +1.48, four +3.02 plain). By
  vulnerability: none +0.48, ew +1.33, ns +2.37, both +2.85 plain a board.
- `s2` (9,203 boards, +15,704 plain IMPs, +1.71 / +6.59 a board): positive in
  every class, covering every HCP 15 to 20+ (+0.87 to +2.19 plain), every
  length (three 7,427 boards +1.37, four 1,350 +2.94, five 314 +4.29), all
  four opponent suits (`3♠` +2.38, `3♣` +1.65, `3♥` +1.62, `3♦` +1.04), every
  acted class (weakest: second action with partner silent, 1,699 boards
  +0.86), and every cell (none +0.65, ew +1.75, ns +2.05, both +2.96).
- Doubleton (`s1 - s2`, 12,706 boards, +6,861 plain IMPs, +0.54 / +5.04 a
  board): by cell, none -0.38, ew +0.25, ns +1.15, both +1.76 plain a board.
  Losing classes on plain: doubler's first action with partner silent (2,908
  boards, -0.93), 20+ HCP (1,206 boards, -0.97), their `3♣` (2,004 boards,
  -0.38), and their `3♦` (2,899 boards, -0.45). Winning classes on plain:
  after doubler has acted and partner has bid (6,306 boards, +1.41), their
  `3♠` (3,798 boards, +1.66), and their `3♥` (4,005 boards, +0.65).

Overlap and proposal: `m3` and `s2` share 1,174 divergent boards (363 / 228 /
361 / 222 by cell: none / ns / ew / both), with the same auction on all but
2. Counting the union of their divergent boards once gives 12,594 boards for
+0.0026 / +0.0065 / +0.0074 / +0.0089 plain and +0.0262 / +0.0205 / +0.0311 /
+0.0236 PD IMPs/board (none / ns / ew / both); this is arithmetic on the two
measured arms, not a measured combined arm. Proposed to jdh8: flip
`three_level_double_minor_support` to `Some(3)` (per rule) and
`three_level_double_shortness` to `Some(2)` (agent recommendation), leaving
`Some(1)` off and deferring the vulnerable-only doubleton to a new knob and
fresh-seed A/B. Nothing is flipped; both flips are jdh8's decision. Each flip
owes `scripts/smoke-identity.sh <control> <out> 400000 default` (the guard
that `american()` does not move); no follow-up A/B was queued.

**Flipped (2026-12-11, jdh8).**
`decision.instinct.three_level_double_minor_support` now defaults to `Some(3)`
and `decision.instinct.three_level_double_shortness` now defaults to `Some(2)`
(both were `None` on `InstinctProfile`). In `bba-gen`,
`--ns-three-level-double-minor-support CARDS` and
`--ns-three-level-double-shortness CARDS` now override only when given
(before, an absent flag wrote `None` over the crate default); `14` cards of
support and `13` of their suit never bar, and
`scripts/ab-three-level-double-shape.sh` now spells both flags out on its
arms (`base` is `14` and `13`) so reruns measure the same pairs. In pueue
`three-level-double-shape` (tree `9d51c7a6`, ladder vs BBA, 819,200
boards/arm/cell, read 2026-12-11, commit `0b881ae2`; arm minus base, none /
ns / ew / both), `m3` won 4/4 on plain (+0.0008 / +0.0028 / +0.0021 /
+0.0032, 4,565 fired) and PD (+0.0096 / +0.0083 / +0.0113 / +0.0089),
matching the pre-registered rule's proposal; `s2` won 4/4 on plain (+0.0022 /
+0.0044 / +0.0061 / +0.0065, 9,203 fired) and PD (+0.0195 / +0.0142 /
+0.0233 / +0.0170) and every class, flipped by jdh8's call because by the
rule's letter neither shortness arm was proposed (`s1`, `Some(1)`, beats `s2`
beyond delta at ns and both, yet is only non-inferior on plain at none at
+0.0005 ±0.0011 and stays off). The two gates were measured separately, never
as one arm: they share 1,174 divergent boards, and the arithmetic union is
+0.0026 / +0.0065 / +0.0074 / +0.0089 plain IMPs/board (a recorded gap, not a
measurement). Open lead, not authored: the doubleton pass (`Some(1)`) pays
only when we are vulnerable (`s1` minus `s2` plain -0.0018 / +0.0035 /
+0.0012 / +0.0055), which would need a vulnerability-split knob and a
fresh-seed A/B. Both are ladder rules with no web toggle:
`american_instinct()` moves by design. `american()` moves too:
`smoke-double-shape` (`scripts/smoke-identity.sh` with
`0b881ae2 ab-results/smoke-double-shape 400000 default`, candidate
`5b1c6f39`, read 2026-12-12) is `MOVED default`, 244 of 400,000 auctions.
All 244 are one call: the notrump opener's takeout double of their
three-level overcall after responder has acted, which becomes a pass (243
after our `1NT`, one after `2NT`). By their bid: `3♣` 172, `3♦` 44, `3♥` 19,
`3♠` 9; 150 are `1NT (2♣) 2♦ (3♣)` and `1NT (2♣) 2♥ (3♣)`, their raised
overcall. The smoke run cannot say which of the two gates bars it. So the
flip owes its pair on `american()`: queued as
`three-level-double-shape-american`
(`scripts/ab-default-flip-american.sh` with
`--ns-three-level-double-minor-support 14 --ns-three-level-double-shortness
13`, the old defaults as the `flip` arm, so the flip made here is read as
`base - flip`).

**Read on `american()` (2026-12-12): the flip holds.** Pueue task
`three-level-double-shape-american` (`scripts/ab-default-flip-american.sh`,
commit `2c757fe2`, `SEED_BASE=1797022623115334032`,
`ab-results/three-level-double-shape-american`) ran `american()` vs BBA over
1,638,400 boards per arm per vulnerability cell with
`--ns-three-level-double-minor-support 14
--ns-three-level-double-shortness 13` (old defaults) as `flip`; positive base
minus flip favors the new defaults. Across none/ns/ew/both, 494 boards fired
(148/95/153/98): +260/+454/+203/+478 plain DD IMPs (+0.000159 ±0.000092,
+0.000277 ±0.000089, +0.000124 ±0.000113, +0.000292 ±0.000101 IMPs/board,
95%; +1.76/+4.78/+1.33/+4.88 per fired board, larger when we are vulnerable)
and +863/+868/+796/+874 perfect-defense (PD) IMPs (+0.000527 ±0.000136,
+0.000530 ±0.000131, +0.000486 ±0.000154, +0.000533 ±0.000140). Under the
pre-registered rule (delta 0.002 IMPs/board, plain DD verdict, PD guard), all
four cells win plain and PD, none void; nothing to revert. All 494 part at
opener passing instead of a takeout double of a three-level overcall after
responder acted: 490 after `1NT`, 4 after `2♣` (`2♣ - 2♦ (3♣)`, -2 plain IMPs
each). Every doubler held 3+ cards in their suit (3/4/5 on 438/48/8 boards;
plain/PD +2.67/+6.69, +3.90/+8.40, +5.00/+8.25), so only the shortness gate
fired (transfers leave no natural minor). Gains hold across bids (`3♣` 216,
+1.61/+6.46; `3♦` 174, +3.63/+7.32; `3♥` 54, +3.57/+6.44; `3♠` 50,
+4.46/+7.68) and top prefixes (`1NT - 2♦ (3♣)` 115, +1.57; `1NT - 2♥ (3♦)`
100, +5.10; `1NT - 2♥ (3♣)` 84, +1.54; `1NT - 2♦ (3♦)` 57, +0.49 plain).

**Measured (2026-12-11), the five-level cut: `cut` loses plain in three of
four vulnerability cells, so `game_level_fit_over_five` stays on and no
default changes.**

Run via `scripts/ab-game-level-fit-five.sh` (pueue task
`game-level-fit-five`, worktree snapshot `69da3b7b`, the tree of `6a2132b4`,
`SEED_BASE=1796937954711853214`, results `ab-results/game-level-fit-five`).
Ladder (`--our-floor american-instinct`) vs BBA, 1,638,400 boards/arm/cell,
four vulnerability cells, delta 0.002 IMPs/board. Arm `base` is the default
(`game_level_fit` 10 answers their `4♥`, `4♠`, and any five-level suit bid);
arm `cut` uses `--ns-no-game-level-fit-over-five` (`game_level_fit_over_five`
off: their `4♥` and `4♠` only). Sanity: all 4,907 divergent boards (pooled
over four cells) part at `base`'s five-level suit bid over their live,
undoubled five-level suit bid where `cut` passes; none parts elsewhere.
Per-cell `cut - base` in IMPs/board (95% CI), reader verdicts, and fired
counts:

| Cell | Plain IMPs/board (95% CI) | PD IMPs/board (95% CI) | Fired |
| --- | --- | --- | ---: |
| none | -0.0010 ±0.0003 (loss) | +0.0004 ±0.0003 (win) | 1,317 |
| ns | +0.0008 ±0.0003 (win) | +0.0016 ±0.0003 (win) | 933 |
| ew | -0.0025 ±0.0004 (loss) | -0.0002 ±0.0004 (non-inferior) | 1,471 |
| both | -0.0006 ±0.0004 (loss) | +0.0007 ±0.0004 (win) | 1,186 |

By the pre-registered rule, `cut` loses plain in three cells (second branch),
so `game_level_fit_over_five` stays on; nothing is proposed and no default
changes. Only the ew loss exceeds delta at its lower bound (-0.0029). One
clause of the rule was wrong and is flagged: it stated that after a plain
loss, "the loss at ns in pueue 35 is then one seed's". It is not: the ns
result replicated on this fresh seed (in pueue 35, the five-level bids at ns
were 755 boards for -827 plain / -2,058 PD IMPs; here cutting them at ns
gains +1,288 plain / +2,615 PD IMPs over 933 boards, +1.38 / +2.80 a board).
The five-level bid therefore loses at unfavourable vulnerability only (we
vulnerable, they not) and gains in the other three cells; at both vulnerable
`cut` still loses (-0.77 plain a board), so it is not simply "when we are
vulnerable". Open lead, not authored: an unfavourable-only cut is worth
about +0.0008 plain IMPs/board in one cell of four (about +0.0002 averaged),
under delta, and would need a vulnerability-split knob and its own run;
recommendation: not worth a knob. PD favours `cut` in three cells, meaning
the five-level bid would lose to perfect doubling, but against BBA the real
doubles are already in plain, so PD is recorded and is not a veto
(`docs/measurement.md`). DD caveat: the bid is part push, which double dummy
cannot price. Pooled over four cells, the 4,907 divergent boards total
-5,366 plain / +4,113 PD IMPs (-1.09 / +0.84 a board; positive means the
pass in `cut` gains, per-board values are plain / PD):

- By cell: none -1.28 / +0.52; ns +1.38 / +2.80; ew -2.75 / -0.27; both
  -0.77 / +1.01.
- By their bid: `5♣` 1,791 boards (-1.08 / +0.87), `5♦` 1,768 (-1.01 / +0.87),
  `5♥` 1,348 (-1.22 / +0.76). No bid of theirs favours `cut` on plain.
- By our suit: a major 4,663 boards (-1.08 / +0.88), of which `5♠` 3,183
  (-0.96 / +1.01) and `5♥` 1,480 (-1.34 / +0.61); a minor (`5♦` over their
  `5♣`) 244 boards (-1.31 / +0.06).
- By true combined trumps (counted from the deal, not the shown count the rule
  uses): eleven 4,070 boards (-0.56 / +1.44), twelve 791 (-3.53 / -2.02),
  thirteen 39 (-7.33 / -4.62), ten or fewer 7 boards. The pass costs more with
  each extra trump.
- By seat: directly over their bid 2,022 boards (-1.14 / +0.52); in the
  pass-out seat 2,885 (-1.06 / +1.06).
- By who buys the contract in `base`: we play five doubled 3,112 boards
  (+0.42 / +1.87: the only large class where passing gains on plain); we play
  five undoubled 1,164 (-4.52 / +0.42: most of the loss, -5,267 plain IMPs);
  they bid on to six 549 (-2.08 / -3.85: pushing them a level gains for the
  bid even at PD); the remaining 82 boards are scattered (they play five 23,
  they play seven 12, we play six or seven 47).
- By vulnerability and buyer: at ns, where we buy in `base`, 865 boards are
  +1.44 / +3.04 for the pass; at ew, 1,256 boards are -2.79 / +0.47.
- By the bidder's HCP (post hoc on this seed): with 1 to 5 HCP the pass gains
  (804 boards, +1,067 plain IMPs, +1.33 a board); with 6 or more it loses
  (4,085 boards, -6,323 plain IMPs, -1.55 a board), worst at 14+.

Status: default unchanged (`game_level_fit_over_five` on); the knob stays as
the opt-in cut. No follow-up queued.

**Measured (2026-12-11), the not-vulnerable fit split: `split` wins plain
against `t10` in both not-vulnerable cells, replicating pueue 29 on a fresh
seed and recording `three_level_fit = Some(10)` with
`three_level_fit_not_vulnerable = Some(9)` as the better ladder setting;
nothing flips yet pending the `american()` pair.**

Run `scripts/ab-three-level-fit-split.sh` (pueue task `three-level-fit-split`,
worktree snapshot `1d26c87e`, the tree of `6a2132b4`,
`SEED_BASE=1796950056062201549`, results `ab-results/three-level-fit-split`)
compared ladder (`--our-floor american-instinct`) against BBA at 819,200
boards/arm/cell with delta 0.002 IMPs/board. Only the none and ew cells were
run: we sit N/S, so at ns and both `split` is `t10` by construction and pueue
29 stands there. Arms: `base` (default, `three_level_fit` `None`: the
three-level raise asks ten points), `t10` (`--ns-three-level-fit 10`), and
`split` (`--ns-three-level-fit 10 --ns-three-level-fit-not-vulnerable 9`:
the fit bid on nine shown trumps while we are not vulnerable). Sanity: of the
21,385 `split - t10` divergent boards pooled over the two cells, 21,381 part
at `split`'s three-level suit bid where `t10` passes (20,849) or doubles
(532); the other 4 (two deals, each in both cells) part where the fit bid
replaces another bid of ours (`2♠`, `3♠`), +8 plain IMPs together. True
combined length in the suit (from the deal; the rule counts shown trumps) is
nine on 18,919 boards, ten on 2,260, and eleven or twelve on 202. Per-cell
results below are in IMPs/board (95% CI), with reader verdict in parentheses.

| Pair | Cell | Plain (95% CI) | PD (95% CI) | Fired |
| --- | --- | --- | --- | ---: |
| `split - t10` | none | +0.0105 ±0.0013 (win) | -0.0037 ±0.0015 (loss) | 10,693 |
| `split - t10` | ew | +0.0090 ±0.0015 (win) | -0.0053 ±0.0018 (loss) | 10,692 |
| `split - base` | none | +0.0146 ±0.0014 (win) | -0.0012 ±0.0016 (inconclusive) | 13,344 |
| `split - base` | ew | +0.0130 ±0.0017 (win) | -0.0029 ±0.0020 (loss) | 13,325 |
| `t10 - base` | none | +0.0041 ±0.0007 (win) | +0.0025 ±0.0007 (win) | 2,653 |
| `t10 - base` | ew | +0.0040 ±0.0008 (win) | +0.0025 ±0.0009 (win) | 2,635 |

By the pre-registered rule (first branch), `split` wins plain against `t10`
in both cells, so `three_level_fit = Some(10)` with
`three_level_fit_not_vulnerable = Some(9)` is recorded as the better ladder
setting. The pre-registered prediction from pueue 29's seed was about +0.009
plain / -0.007 PD; the fresh seed gives +0.0105 / +0.0090 plain and -0.0037 /
-0.0053 PD, so pueue 29's gain replicated. Nothing flips on this run:
`three_level_fit` itself is held at `None` by its `american()` pair
(non-inferior, no win), so the pair owed next is `split` on `american()`. The
PD loss against BBA is recorded, not a veto (the real doubles are already in
plain; `docs/measurement.md`). DD caveat: a three-level raise on trumps alone
is part obstruction, which double dummy cannot see, so plain if anything
understates it.

- Pooled `split - t10` (both cells): 21,381 boards, +16,015 plain / -7,419 PD
  IMPs (+0.75 / -0.35 a board). Positive means the nine-trump bid gains;
  per-board values below are plain / PD.
- By cell: none 10,691 boards (+0.81 / -0.28); ew 10,690 (+0.69 / -0.41).
- By what `t10` did instead: pass 20,849 boards (+0.79 / -0.33); double 532
  (-0.66 / -1.14), the one losing class of size: the fit bid replaces a
  double there.
- By who named the suit: partner 19,030 boards (+0.75 / -0.33); the bidder,
  re-raising his own suit, 1,885 (+0.84 / -0.40); nobody (a new suit) 466
  (+0.48 / -0.78).
- By seat: directly over their bid 14,062 boards (+0.78 / -0.27); in the
  pass-out seat 7,319 (+0.69 / -0.50).
- By their bid: `2♥` 2,919 boards (+1.13 / +0.22), `2♠` 4,845
  (+0.95 / -0.09), `2♦` 921 (+0.95 / +0.40), `3♣` 5,613 (+0.61 / -0.44),
  `3♦` 4,265 (+0.61 / -0.48), `3♥` 2,818 (+0.43 / -1.23). Positive on plain
  over every bid of theirs; the jump over a two-level bid is worth more than
  the three-over-three.
- By our bid: `3♦` 4,367 boards (+1.21 / +0.40), `3♣` 3,199 (+0.97 / +0.10),
  `3♥` 6,469 (+0.67 / -0.47), `3♠` 7,346 (+0.45 / -0.88). The minors win on
  PD too; the PD loss is in the majors.
- By the bidder's HCP: 0 to 4 is flat on plain (2,697 boards, -123 plain
  IMPs, -0.05 a board; PD -1.19 a board), 5 to 7 gains (9,504 boards, +5,573,
  +0.59), 8 to 9 gains most (8,343 boards, +10,599, +1.27, and positive on
  PD); 15 or more loses (649 boards, -0.36 / -1.21).
- By the bidder's own trumps: three 4,007 boards (+0.40 / -0.39), four 15,788
  (+0.81 / -0.32), five 1,188 (+0.98 / -0.69).
- By who buys the contract under `split`: they do on 11,436 boards (+0.67 /
  +1.32); we do on 9,945 (+0.84 / -2.26). When we buy: three undoubled 4,663
  boards (+1.27 / -2.12), three doubled 1,708 (+0.10 / -2.04), four undoubled
  2,572 (+1.28 / -2.76), four doubled 933 (-1.57 / -2.44). When they buy: at
  the three level 3,973 boards (+1.72 / +2.05), at four 5,512 (+0.27 /
  +0.91), at five 1,558 (+0.41 / +1.86), in a slam 348 (-3.40 plain a board,
  -1,183 plain IMPs). The whole PD loss is the contracts we buy; BBA doubles
  2,641 of the 9,945.

Open leads from the breakdown (post hoc on this seed, not authored): the 532
boards where the fit bid replaces `t10`'s double, the bidder with 0 to 4 HCP
(flat on plain, the bulk of the PD loss per board), and the bidder with 15 or
more. Status: nothing flips; `three_level_fit` stays `None` and
`three_level_fit_not_vulnerable` stays `None`. Owed next is the `split` pair
on `american()`, queued 2026-12-11 as `three-level-fit-split-american`
(`scripts/ab-default-flip-american.sh` with both flags, 1,638,400
boards/arm/cell).

**Measured (2026-12-12), the not-vulnerable fit split on `american()`:
non-inferior on plain in all four cells with no win 4/4 and no PD win, so
both knobs stay `None` and the split joins the flip ledger (§6).**

Run `scripts/ab-default-flip-american.sh` (pueue task
`three-level-fit-split-american`, tree `6a9f49c1`,
`SEED_BASE=1797000515839628704`, results
`ab-results/three-level-fit-split-american`): `american()` against BBA,
`flip` = `--ns-three-level-fit 10 --ns-three-level-fit-not-vulnerable 9`,
1,638,400 boards/arm/cell, delta 0.002 IMPs/board. `flip - base`, total IMPs
(IMPs/board ± 95%):

| Cell | Fired | Plain | PD |
| --- | ---: | --- | --- |
| none | 119 | +79 (+0.000048 ±0.000077) | +79 (+0.000048 ±0.000083) |
| ns | 10 | +25 (+0.000015 ±0.000025) | −3 (−0.000002 ±0.000023) |
| ew | 110 | +2 (+0.000001 ±0.000089) | −4 (−0.000002 ±0.000099) |
| both | 10 | +63 (+0.000038 ±0.000028) | +37 (+0.000023 ±0.000026) |

No cell is void. The reader calls plain a win at both and non-inferior in
the other three, and PD non-inferior in all four: the pre-registered
"anything else" branch. The split is a ladder win (above) that ships opt-in.
Where we are vulnerable the arm is `t10` again and fires on 10 boards, as
pueue 46 did on 12; the ninth trump adds about 105 boards a cell where we
are not.

All 249 divergent boards part at the knob's call, and all are the `1NT`
opener bidding three of responder's transfer suit over their overcall
(first seat on 247, second on 2). Pooled over none and ew (229 boards):

- Over their three-level bid, where `base` passes: 84 boards, +81 plain /
  −50 PD IMPs.
- Over their three-level bid, where `base` doubles: 67 boards, −86 / −41.
- Over their two-level bid, where `base` doubles: 66 boards, +80 / +165.
- Over their two-level bid, where `base` passes: 12 boards, +6 / +1.

As on the ladder arm, the fit bid loses where it replaces a double of their
three-level bid and gains elsewhere. A fifth of an IMP a board on 249
boards is too thin to read further. So the ladder floors `american()` here
only at the notrump opener's rebid over an overcall of a transfer, which is
also where the double-shape flip moved it (above).

Status: `three_level_fit` and `three_level_fit_not_vulnerable` stay `None`;
turning them on waits for the flip, or for jdh8.

**Measured (2026-12-11), the trusted `1NT` count: both raised thresholds lose
plain and PD in all four cells, so `trusted_one_notrump_count` stays `None`
and the pueue 31 lead is refuted in this form.**

`scripts/ab-trusted-notrump-count.sh` (pueue task `trusted-notrump-count`,
worktree snapshot `61175245`, the tree of `6a2132b4`,
`SEED_BASE=1796954963639705355`, results `ab-results/trusted-notrump-count`)
ran Ladder (`--our-floor american-instinct`) vs BBA, 1,638,400
boards/arm/cell, four cells, delta 0.002 IMPs/board. Arms: `base` (default
`trusted_one_notrump_count` `None`: `partner_notrump_stops` trusts partner's
live `1NT` when our HCP plus his shown floor reach 25), `c26`
(`--ns-trusted-one-notrump-count 26`), and `c27`
(`--ns-trusted-one-notrump-count 27`). Sanity: every divergent board (2,751
for `c26 - base`, 386 for `c27 - c26`, pooled over four cells; 3,137 for
`c27 - base`) parts at `base`'s `3NT` over partner's live `1NT` after RHO's
pass, where the arm passes instead (always a pass, never an invitation). None
parts elsewhere, and all are contested auctions. Table values are IMPs/board;
the reader's verdict is `loss` on plain and on PD in every row.

| Pair         | Cell | Plain (95% CI)  | PD (95% CI)     | Fired |
| ------------ | ---- | --------------- | --------------- | ----: |
| `c26 - base` | none | -0.0007 ±0.0002 | -0.0004 ±0.0002 |   542 |
| `c26 - base` | ns   | -0.0019 ±0.0003 | -0.0014 ±0.0003 |   851 |
| `c26 - base` | ew   | -0.0005 ±0.0002 | -0.0003 ±0.0002 |   527 |
| `c26 - base` | both | -0.0018 ±0.0003 | -0.0012 ±0.0003 |   831 |
| `c27 - base` | none | -0.0009 ±0.0002 | -0.0006 ±0.0002 |   635 |
| `c27 - base` | ns   | -0.0024 ±0.0003 | -0.0018 ±0.0004 |   954 |
| `c27 - base` | ew   | -0.0008 ±0.0002 | -0.0005 ±0.0002 |   619 |
| `c27 - base` | both | -0.0022 ±0.0003 | -0.0016 ±0.0004 |   929 |
| `c27 - c26`  | none | -0.0002 ±0.0001 | -0.0002 ±0.0001 |    93 |
| `c27 - c26`  | ns   | -0.0005 ±0.0001 | -0.0004 ±0.0001 |   103 |
| `c27 - c26`  | ew   | -0.0002 ±0.0001 | -0.0002 ±0.0001 |    92 |
| `c27 - c26`  | both | -0.0004 ±0.0001 | -0.0004 ±0.0001 |    98 |

By the pre-registered rule (third branch), both arms lose plain in all four
cells, so `trusted_one_notrump_count` stays `None`. The header expected a
recorded wash; it is a loss instead, and on PD too. `c27` exceeds delta at ns
and both (-0.0024, -0.0022), which owes a trace; the breakdown below is that
trace, and it finds no unauthored continuation or over-broad trigger beyond
the gate itself: the raises the count removes are good raises. The lead from
pueue 31 is closed as refuted in this form. Why it failed: the knob counts
our HCP plus partner's shown floor, whereas the trace in pueue 31 counted
true combined HCP. The raises at a shown count of exactly 25 (the
`c26 - base` boards) are 2,751 boards worth +8,097 plain / +5,380 PD IMPs to
the raise (+2.94 / +1.96 a board); at a shown count of exactly 26 (the
`c27 - c26` boards), 386 boards worth +2,144 / +2,007 (+5.55 / +5.20 a
board). The shown floor understates partner far more often than it overstates
him. Class breakdown of `c26 - base` (pooled over four cells, 2,751 boards,
-8,097 plain / -5,380 PD IMPs, -2.94 / -1.96 a board; positive = the arm's
pass gains; per-board values are plain / PD):

- By true combined HCP: under 24, 456 boards, +655 plain / +1,683 PD IMPs
  (+1.44 / +3.69 a board): the negative class of pueue 31 replicates (there
  473 boards of 6,553,600, here 456), and passing it does gain. Exactly 24:
  644 boards (-0.84 / +0.36). 25: 679 (-3.48 / -2.66). 26: 528 (-5.20 /
  -4.75). 27 or more: 444 boards, -3,094 plain IMPs (-6.97 a board). Only 17%
  of the boards at a shown count of 25 are truly under 24, and 1,651 of 2,751
  (60%) are truly 25 or more.
- By who opened: the `3NT` bidder (partner's `1NT` is a response over their
  overcall) 1,463 boards (-3.25 / -2.35); partner (his `1NT` rebid) 589
  (-1.59 / -0.32); they opened and partner overcalled `1NT` 699 boards
  (-3.45 / -2.50; RHO opened 647, LHO 52).
- By our vulnerability: none -2.05 / -1.29 (542 boards); ew -1.68 / -0.85
  (527); ns -3.72 / -2.62 (851); both -3.53 / -2.42 (831). Worse when we are
  vulnerable, as a missed game is.
- By where the arm ends: we play `1NT` on 2,272 boards (-3.57 / -2.72, -8,104
  plain IMPs, the whole loss); they buy the contract on 263 boards (+370
  plain IMPs together); we play something else on 216.
- `c27 - c26` (shown count exactly 26; 386 boards, -5.55 / -5.20 a board):
  every true count is 26 or more and every class loses; by cell none -3.74,
  ew -3.76, ns -7.21, both -7.21 plain a board.

Open lead (not authored, post hoc): the arithmetic runs the other way. If a
shown count of 25 is worth +2.94 plain a board and 26 is +5.55, a shown count
of 24 may still pay, which is a question about the `3NT` raise's own gate and
not this knob. Status: default unchanged (`trusted_one_notrump_count`
`None`); the knob stays as an opt-in. No follow-up queued.
