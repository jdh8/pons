# Three-level fit raises

This file holds the trace, authoring, identity census, and `american()` pair
reads for `three_level_fit`, which competes to the three level on known
trumps. It is part of [the deterministic campaign](../ml-opt-out.md), and any
"§N" reference inside it points to that plan's sections.

## The three-level fit: traced and authored (2026-12-08)

**Scope and method.** Mirror of worklist item 2: after three-level gates
(`silent_rebid_length` 7, `reraise_fit` 9) cut ladder overbids, the third
worklist noted the other side growing: the net bids at three where the ladder
passes on 14,414 boards (+22,364 plain / +7,218 PD). An ad hoc script read
`diff.floor.{none,both}.jsonl` of BBA anchor `a8db8257` (409,600 boards,
vulnerabilities none and both), net minus ladder. A trace, not a measurement:
both-pass boards are absent; true trumps count both hands (bidder sees one).

**The slice.** The net bids three of a suit our side named (bidder, partner,
or both) over their live undoubled bid where the ladder passes: 7,418 boards,
+9,792 plain / +1,324 PD (+0.024 / +0.003 IMPs/board over 409,600), +1.32
plain a board fired. The two-level twin (1,196 boards, +967 / −386) is small,
PD-negative, left alone. Nine trumps turns PD positive: Law of Total Tricks.

| True trumps | Boards |  Plain |     PD | Plain/bd |
| ----------- | -----: | -----: | -----: | -------: |
| 7 or fewer  |    283 |    −55 |   −564 |    −0.19 |
| 8           |  2,854 | +2,851 | −1,416 |    +1.00 |
| 9           |  3,066 | +4,716 | +1,832 |    +1.54 |
| 10          |  1,074 | +1,789 | +1,064 |    +1.67 |
| 11 or more  |    141 |   +491 |   +408 |    +3.48 |

| Named by     | Boards |  Plain |     PD |
| ------------ | -----: | -----: | -----: |
| Partner only |  3,880 | +5,291 | +2,255 |
| Both         |  2,326 | +2,927 |   −743 |
| Bidder only  |  1,212 | +1,574 |   −188 |

By seat: direct 5,531 (+7,815 / +2,241); pass-out 1,887 (+1,977 / −917). By
vulnerability: none 4,696 (+6,889 / +1,844, +1.47/bd); both 2,722 (+2,903 /
−520, +1.07). By their live bid: `2♠` 2,436 (+3,090 / +959), `3♣` 1,510
(+1,344 / −827), `3♦` 1,169 (+1,492 / −108), `2♥` 955 (+1,544 / +1,016), `3♥`
626 (+1,456 / +49). Bidder HCP: under 12 on 5,631 of 7,418 (0-3: 270; 4-7:
2,090, +1.24/bd; 8-11: 3,271, +1.48); 12-15: 1,626 (+1.11, PD −1,074).

**Why the ladder passes.** The three-level raise asks three-card support, ten
points, and (on a minimum) nine known trumps via `reraise_fit`. The preemptive
raise jumps to game on five trumps and under 6 HCP. A weak hand with four
trumps for partner's overcall has no three-level bid: no rule bids to the fit.

**Authored (default off).** `decision.instinct.three_level_fit: Option<u8>` on
`InstinctProfile`, default `None` (byte-identical), no web toggle, CLI
`bba-gen --ns-three-level-fit TRUMPS`. Under `Some(n)`, over their live
undoubled suit bid when three is the cheapest level of a suit they have not
bid, it bids three on `n` known trumps (ours plus partner's shown minimum
from `Inferences`), regardless of points or who named it. Weight 118, below
the point-count raise ladder (120), so values for a higher raise still make
it. Never over notrump, a doubled bid, or a jump. `Some(9)` is the Law, sibling
of `game_level_fit` (four level on `n`, five on `n + 1`), A/B in flight. At
`Some(9)`: `(1♥) 1♠ (3♥)` with `Q743.62.K9872.83` (5 HCP, four spades) passes
off, bids `3♠` on; `Q74.62.K9872.853` (three spades, eight known) passes at 9,
bids `3♠` at `Some(8)`. Pass-out `1♠ (2♥) 2♠ (3♥) - -` with `J965.62.Q98.8532`
bids `3♠`; opener's `AQ743.62.K98.853` (5 facing 3-card raise, 8 known) passes.
`(1♥) 1♠ (2♥)` is unchanged (two level is the raise ladder). Caveats: rule
counts shown trumps, trace true ones, and partner's shown minimum understates
the fit, so `Some(9)` fires on fewer boards than nine-plus rows; raising on
trumps alone is partly obstruction (`docs/measurement.md`: double dummy cannot
price it), so a wash is not a refutation. Ship rule (ladder rule the net arm
never runs, §4 row 1): A/B on the ladder arm, `smoke-default` identity of
`american()` as guard. Test: `three_level_fit_bids_three_on_the_known_trumps`.

**The A/B.** `scripts/ab-three-level-fit.sh` (queued 2026-12-08,
`three-level-fit`): ladder (`--our-floor american-instinct`) vs BBA, 819,200
boards/arm/cell, 4 vul cells, one fresh seed, arms `base`, `t10`, `t9`, `t8`,
results in `ab-results/three-level-fit`. No prediction. Pre-registered in
runner header: widest arm winning plain 4/4 and not beaten on plain by a
narrower arm beyond delta (0.002) is proposed as default; PD loss vs BBA is
recorded, not a veto; else off, worst boards traced by class.

**Measured (2026-12-09): `t10` wins plain 4/4; proposed as the default.** Run
pueue 29 (`three-level-fit`, `scripts/ab-three-level-fit.sh`, snapshot
`af88d435`, `SEED_BASE=1796730112940744907`) compared `base`, `t10`, `t9`,
and `t8` on the ladder arm (`--our-floor american-instinct`) against BBA over
819,200 boards per arm per vulnerability cell (none, ns, ew, both; we sit
N/S, so ns and both are vulnerable for us). Plain DD is the verdict scorer
and PD (perfect defense) is the guard, with delta = 0.002 IMPs/board. Arm
minus `base` in IMPs/board (95% CI half-width):

| Arm | Cell | Plain (95% CI) | PD (95% CI) | Fired | Plain / PD verdict |
| --- | --- | --- | --- | --- | --- |
| `t10` | none | +0.0041 (0.0007) | +0.0024 (0.0007) | 2,568 | win / win |
| `t10` | ns | +0.0035 (0.0007) | +0.0001 (0.0008) | 2,406 | win / non-inferior |
| `t10` | ew | +0.0039 (0.0008) | +0.0024 (0.0009) | 2,563 | win / win |
| `t10` | both | +0.0031 (0.0008) | +0.0001 (0.0009) | 2,388 | win / non-inferior |
| `t9` | none | +0.0141 (0.0015) | -0.0031 (0.0017) | 13,687 | win / loss |
| `t9` | ns | +0.0028 (0.0016) | -0.0213 (0.0019) | 12,476 | win / loss |
| `t9` | ew | +0.0116 (0.0018) | -0.0052 (0.0021) | 13,664 | win / loss |
| `t9` | both | +0.0004 (0.0018) | -0.0231 (0.0022) | 12,383 | non-inferior / loss |

`t8` loses in every cell on both scorers: plain -0.0068 / -0.0641 / -0.0206 /
-0.0763 and PD -0.0855 / -0.1596 / -0.0982 / -0.1678 across none / ns / ew /
both. On the marginal ninth trump (`t9` minus `t10`, plain / PD), none is
+0.0100 / -0.0055, ns is -0.0007 / -0.0215 (plain inconclusive), ew is
+0.0077 / -0.0076, and both is -0.0027 / -0.0232 (plain loss): the ninth
trump wins plain when we are not vulnerable and loses PD everywhere. The
marginal eighth trump (`t8` minus `t9`) loses every cell on both scorers.

Read-first check passes with one exception: 9,883 of the 9,925 divergent
`t10` boards (four cells pooled) part at our three-level suit bid where
`base` passes over their live undoubled suit bid. On the other 42 boards,
`base` doubles instead of passing because the rule's weight 118 sits above
the generic takeout double; those 42 boards total -49 plain / -107 PD IMPs.
In `t9` minus `t10`, that double-displaced class is 956 boards totaling -364
plain / +326 PD IMPs.

Pooled `t10` minus `base` breakdowns on those 9,883 boards (count, plain / PD
IMPs per board; no class is negative on plain): suit previously named by
partner only 7,134 (+0.99 / +0.28), both 2,313 (+1.71 / +0.57), bidder only
161 (+1.78 / +1.17), nobody (fit known from the reading) 275 (+2.41 / +2.41);
seat direct 6,656 (+1.20 / +0.38), pass-out 3,227 (+1.24 / +0.49); their bid
`2♦` 290 (+1.13 / +0.76), `2♥` 1,462 (+1.14 / +0.28), `2♠` 2,372 (+1.37 /
+0.74), `3♣` 2,559 (+1.05 / +0.19), `3♦` 1,981 (+1.20 / +0.57), `3♥` 1,219
(+1.38 / +0.13); bidder's HCP 0-5 850 (+1.41 / +1.18), 6-8 7,009 (+1.03 /
+0.12; PD -0.26 at ns, -0.32 at both), 9-11 1,879 (+1.75 / +1.16), 12+ 145
(+2.01 / +0.92); outcome our three-level bid stands 2,122 (+2.83 / +0.30), we
buy higher 1,863 (+3.07 / +0.47), they buy the contract 5,898 (+0.04 /
+0.45). The plain win comes from the contracts we play; pushing them a level
higher is a plain wash (double dummy cannot see the obstruction) with a small
PD gain.

Double-dummy caveat (stated in the runner before the read): a three-level
raise on trumps alone is partly obstruction, which double dummy cannot see,
so `t9`'s result is not a refutation of nine trumps (the Law of Total
Tricks). Its not-vulnerable plain gain over `t10` (+0.0100 at none, +0.0077
at ew) is a lead for a vulnerability-split threshold, not queued.

Status: under the first branch of the pre-registered rule (widest arm winning
plain in all four cells and not beaten on plain by a narrower arm beyond
delta), `t10` is proposed to jdh8 as the default for
`decision.instinct.three_level_fit`. The flip is his decision and owes
`scripts/smoke-identity.sh`.

**Identity (2026-12-09): the flip to `Some(10)` moves `american()`; held.**
After pueue 29 won plain 4/4 on the ladder arm, jdh8 decided the flip to
`Some(10)` on 2026-12-09, conditional on `scripts/smoke-identity.sh`. Pueue
32 (`smoke-runout-fit`) tested `48cd4ddb` plus the two authored flips
`doubled_artificial_runout = true` and `three_level_fit = Some(10)`
(`ab-results/pending-flips/flip1.patch`, `flip3.patch`) on `smoke-default`
(the shipped `american()`, 400,000 boards, seed 1):
`scripts/smoke-identity.sh 48cd4ddb ab-results/smoke-runout-fit` returned
MOVED on 7 auctions (the script exits 1 on a move, so pueue lists the task as
Failed; that is the verdict, not a crash). Pueue 33 (`smoke-runout`, the
`doubled_artificial_runout` flip alone against the same control) was
IDENTICAL, so all seven belong to `three_level_fit`. On all seven (about one
board in 57,000), 1NT opener bids three of responder's transfer suit over
their overcall where the control passes: `1NT - 2♦ (2♠) 3♥` six times and
`1NT - 2♥ (3♥) 3♠` once. Control -> candidate by deal index: 78217
`1NT - 2♥ (3♥) - - -` -> `1NT - 2♥ (3♥) 3♠ - - -`; 91858
`1NT - 2♦ (2♠) - (3♠) - - -` -> `1NT - 2♦ (2♠) 3♥ (3♠) 4♥ - - -`; 146926
`1NT - 2♦ (2♠) - (3♥) - (4♠) - - -` -> `1NT - 2♦ (2♠) 3♥ (3♠) - - -`;
299048 and 343071 `1NT - 2♦ (2♠) - - -` -> `1NT - 2♦ (2♠) 3♥ - - -`; 342497
`1NT - 2♦ (2♠) - (4♠) - - -` -> `1NT - 2♦ (2♠) 3♥ (3♠) 4♥ (4♠) 5♥ - - -`;
370130 `1NT - 2♦ (2♠) - - 3♥ - 4♥ - - -` -> `1NT - 2♦ (2♠) 3♥ - 4♥ - - -`.

The ladder floors opener's seat over interference with our transfer in the
shipped system, so the earlier statement ("expected identical for
`american()`, a ladder rule the net arm never runs") is false for this knob.
Under `docs/measurement.md`'s ship rule, the flip owes an `american()` pair
before it ships default-on; the ladder pair (pueue 29) keeps the campaign
credit. Default stays `None` and `flip3.patch` stays uncommitted. The pair
is queued as `three-level-fit-american-flip`
(`scripts/ab-default-flip-american.sh`, control build against a build with
the default flipped); 0 boards fired in a cell is void there, since the
identity shows the flip does move `american()`.

**Pair inert (2026-12-10).** Pueue 40 `three-level-fit-american-flip`
(`scripts/ab-default-flip-american.sh`, 48df6a5a plus only
`decision.instinct.three_level_fit` = `Some(10)`, 1,638,400/arm/cell,
`SEED_BASE=1796846023783851018`, none/ns/ew/both vs BBA) fired 0 boards per
cell, with all 6,553,600 board records identical. Neither VOID nor identity:
the run measured nothing. In `examples/bba-gen/main.rs`, `arm_knobs` assigns
`three_level_fit` from `--ns-three-level-fit` unconditionally, so without a
flag both builds ran `None` and overwrote `Some(10)` (`smoke-default` reads
the crate default, so pueue 32 moved 7 of 400,000). The same overwrite covers
`game_level_fit`, `partner_notrump_stops`, and `three_level_double_floor`,
making the two-build runner inert for any knob `bba-gen` sets from a flag;
pueue 34 used a CLI arm and is unaffected. Flip stays held (`flip3.patch`
uncommitted, default `None`); runner converts to CLI arms and re-queues
`three-level-fit-american` with `--ns-three-level-fit 10`.

**The CLI pair (2026-12-10): non-inferior, not a win; default stays `None`.**
Pueue 46 (`three-level-fit-american`, `scripts/ab-default-flip-american.sh`,
snapshot `2ff841c6`, content equal to `d6c65038`,
`SEED_BASE=1796895226678138130`) re-ran the inert two-build pair (pueue 40)
with CLI arms at 1,638,400 boards/arm/cell of shipped `american()` (net
floor) vs BBA, `flip` (`--ns-three-level-fit 10`, `Some(10)`) minus `base`
(`decision.instinct.three_level_fit = None`): none (17 fired) plain +10 IMPs
(+0.000006 ±0.000029), PD -2 (-0.000001 ±0.000031); ns (12) plain -6
(-0.000004 ±0.000023), PD -20 (-0.000012 ±0.000029); ew (17) plain +14
(+0.000009 ±0.000033), PD -5 (-0.000003 ±0.000034); both (12) plain -5
(-0.000003 ±0.000025), PD -16 (-0.000010 ±0.000030) (95% CIs in IMPs/board).
Under the pre-registered runner rule (delta = 0.002 IMPs/board), the knob is
non-inferior 4/4 on plain DD and 4/4 on PD with no void cell, but wins plain
in 0/4 cells (two positive, two negative, every interval straddles 0) and PD
in 0/4 (negative 4/4). Neither flip branch ("plain win 4/4" or "plain
non-inferior 4/4 with PD win 4/4") is met, so the "anything else" branch
applies: default stays `None`, `ab-results/pending-flips/flip3.patch` stays
uncommitted, and the ladder win (pueue 29, `t10` won plain 4/4 on
`american_instinct()`) ships opt-in with a §6 flip-ledger row, to be turned
on at the flip. Under the net floor the knob is close to inert: 58 fired
cell-boards over 6,553,600 (17 distinct deals; the 12 NS-vulnerable are a
subset), about 1 in 96,000 to 137,000 per cell vs ~29 per cell expected from
the identity census (7 of 400,000, pueue 32). Every divergent board parts at
the knob's call, always first-seat 1NT opener's fifth call (dealer North or
South; no leading pass fired), bidding three of responder's transfer suit
over their overcall; seat/actor collapses to this single position, where the
ladder floors `american()` (matching the identity census). Pooled over the
four cells: 24 boards over a two-level overcall (-44 plain / -39 PD) and 34
over a three-level overcall (+57 / -4); by base action, base passes on 46
(+36 plain / -17 PD) and doubles on 12 (-23 / -26). The largest single swing
is one deal (`1NT - 2♦ (2♠) 3♥ (4♠) X` vs base
`1NT - 2♦ (2♠) - (4♠) 5♣ (5♠) X`), scoring -12 to -14 plain in all four cells
(-52 of the -44 on the `(2♠)` row). Too thin to read any class; no trace is
owed and none is queued.

| Opener's call (pooled) | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| `1NT - 2♦ (2♠) 3♥` | 24 | -44 | -39 |
| `1NT - 2♥ (3♣) 3♠` | 8 | +2 | -4 |
| `1NT - 2♥ (3♦) 3♠` | 10 | +4 | -14 |
| `1NT - 2♥ (3♥) 3♠` | 8 | +25 | -8 |
| `1NT - 2♦ (3♣) 3♥` | 4 | +22 | +28 |
| `1NT - 2♦ (3♦) 3♥` | 4 | +4 | -6 |
| Total | 58 | +13 | -43 |
