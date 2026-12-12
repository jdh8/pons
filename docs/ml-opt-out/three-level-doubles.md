# Three-level takeout doubles

This file holds the trace, authoring, and ladder plus `american()` A/B reads
for `three_level_double_floor`, which sets an HCP floor on generic three-level
takeout doubles. It is part of [the deterministic campaign](../ml-opt-out.md),
and any "§N" reference inside it points to that plan's sections.

## The ladder's three-level doubles: traced and authored (2026-12-08)

**Scope and method.** Read `diff.floor.{none,both}.jsonl` of BBA anchor
`a8db8257` (409,600 boards, vulnerabilities none and both) with an ad hoc
script, net minus ladder. A trace, not a measurement: boards where both floors
double or both pass are not in the diff. "Net passes, ladder doubles" is still
the largest PD pair of the third worklist: 5,982 boards (+9,885 plain /
+28,257 PD), all suit-bid doubles. Worklist item 1 gated `second_double_floor`
18, `two_level_double_floor` 15, `wide_two_level_double_floor` 19. By level
of their doubled bid: one 828 (+766 / +2,207, +0.93 plain/bd), two 2,553
(+2,251 / +8,433, +0.88), three 2,601 (+6,868 / +17,617, +2.64). Three level
is 43% of boards, 69% of plain, 62% of PD worth; net wins 1,658, loses 784.

**The slice.** Three-level only, by who on our side acted before the double
(`we bid, partner silent` is gated at 18 HCP by `second_double_floor`):

| Prior action on our side | Boards | Plain | PD | Plain/bd |
|---|---:|---:|---:|---:|
| We bid, partner bid | 1,219 | +3,603 | +8,913 | +2.96 |
| Nobody acted | 616 | +1,774 | +3,715 | +2.88 |
| Partner bid, we silent | 284 | +505 | +1,711 | +1.78 |
| We bid, partner doubled | 229 | +612 | +1,652 | +2.67 |
| We bid, partner silent | 157 | +108 | +977 | +0.69 |
| We doubled, partner bid | 55 | +98 | +269 | +1.78 |
| We doubled, partner silent | 41 | +168 | +380 | +4.10 |

By doubler HCP, top two classes (loss does not fall with strength in trace):

| HCP | Both bid (bds) | Plain/bd | Nobody acted (bds) | Plain/bd |
|---|---:|---:|---:|---:|
| 12-13 | 613 | +3.00 | 377 | +3.18 |
| 14-15 | 328 | +2.98 | 155 | +2.35 |
| 16-17 | 231 | +2.97 | 53 | +2.34 |
| 18-19 | 45 | +2.07 | 28 | +3.43 |

Other three-level cuts: direct seat 1,731 (+2.81/bd) vs pass-out 870 (+2.30).
Vulnerable (both) costs over twice none per board: with partner having bid,
716 at +3.85 vs 842 at +1.72. By length in their suit (partner having bid):
singleton 268 (+1.89), doubleton 649 (+2.74), three cards 551 (+3.05).

**Why the ladder doubles.** Generic takeout double is two rules: shortness in
their suits with 12 HCP (weight 90) and any 17 points (weight 80), both live
through their 3-level bid whoever acted. `second_double_floor` binds only when
we acted and partner only passed. Once both bid, a minimum with a doubleton in
their suit and no fit doubles; partner must answer at the three or four level.

**Authored (default off).** `decision.instinct.three_level_double_floor`
(`Option<u8>` on `InstinctProfile`), default `None` (byte-identical), CLI
`bba-gen --ns-three-level-double-floor HCP`, no web toggle. `Some(n)` demands
`n` raw HCP of either generic takeout double over their live three-level bid,
whoever has acted; it stacks with `second_double_floor` (higher applies where
it binds). `Some(38)` never makes the generic three-level double. Book doubles
(negative, responsive, authored takeout), penalty-latch doubles, and two-level
doubles are untouched. At `Some(15)`: `1♦ - 1♥ (3♠)` with `6.K8.AQ92.KJ7432`
(13 HCP) doubles off, passes on, while `6.A8.AQ92.KQ7432` (15 HCP) doubles;
first action over `(3♠)` with `6.KJ83.AQ92.K743` (13 HCP) doubles off, passes
on; `1♦ (1♠) - (3♠)` (15 HCP) passes either way (`second_double_floor`, 18).
Test: `three_level_double_floor_gates_every_three_level_takeout_double`. Ship
rule: ladder rule the net arm never runs, so §4 row 1 applies (A/B on ladder
arm; `smoke-default` identity of `american()` as guard).

**The A/B.** `scripts/ab-three-level-double-floor.sh`, queued 2026-12-08 as
`three-level-double-floor`: ladder (`--our-floor american-instinct`) vs BBA,
819,200 boards/arm/cell, four vul cells, one fresh seed, arms `base`, `d15`,
`d18`, `never` (38), results in `ab-results/three-level-double-floor`. No
prediction: trace sees only net-pass boards; floor also removes doubles the
net makes. Pre-registered in runner header: highest arm winning plain 4/4 not
beaten on plain by a lower arm beyond delta (0.002) is proposed as default; a
PD loss vs BBA is recorded, not a veto; if none wins 4/4 it stays off and the
classes are read separately (a winning class is the next knob).

**Measured (2026-12-09): `d15` wins plain 4/4 and PD 4/4; proposed as the
default.** Knob `decision.instinct.three_level_double_floor` (`Option<u8>`,
default `None`) with `Some(n)` demands `n` HCP of the deterministic ladder's
generic takeout doubles whenever their live bid is at the three level. Pueue
28 `three-level-double-floor` (`scripts/ab-three-level-double-floor.sh`,
snapshot `5d33cd58`, tree of commit `11ef7411`,
`SEED_BASE=1796717027273325159`) tested the ladder arm
(`--our-floor american-instinct`) against BBA over 819,200 boards per arm per
cell across four vulnerability cells (`none`, `ns`, `ew`, `both`; we sit N/S,
so `ns` and `both` are the cells where we are vulnerable). Arms were `base`,
`d15` (floor 15), `d18` (18), and `never` (38, never doubles). Plain DD is the
verdict scorer at delta = 0.002 IMPs/board and PD (perfect defense) is the
guard. Arm minus base in IMPs/board (95% CI half-width in parentheses):

| arm | cell | plain | PD | fired |
| --- | --- | --- | --- | --- |
| `d15` | none | +0.0021 (0.0011) | +0.0372 (0.0017) | 7,356 |
| `d15` | ns | +0.0135 (0.0012) | +0.0376 (0.0018) | 5,256 |
| `d15` | ew | +0.0060 (0.0012) | +0.0413 (0.0018) | 7,386 |
| `d15` | both | +0.0169 (0.0013) | +0.0431 (0.0019) | 5,444 |
| `d18` | none | -0.0006 (0.0014) [inconclusive] | +0.0588 (0.0021) | 11,751 |
| `d18` | ns | +0.0166 (0.0016) | +0.0549 (0.0022) | 8,085 |
| `d18` | ew | +0.0074 (0.0016) | +0.0662 (0.0024) | 11,776 |
| `d18` | both | +0.0217 (0.0017) | +0.0631 (0.0023) | 8,278 |
| `never` | none | -0.0052 (0.0017) [loss] | +0.0755 (0.0025) | 15,511 |
| `never` | ns | +0.0176 (0.0018) | +0.0695 (0.0025) | 10,574 |
| `never` | ew | +0.0054 (0.0018) | +0.0848 (0.0027) | 15,691 |
| `never` | both | +0.0244 (0.0020) | +0.0811 (0.0026) | 10,897 |

All three arms win PD 4/4, while only `d15` wins plain 4/4. On the marginal
plain bands (none / ns / ew / both), `d18` minus `d15` is -0.0028 / +0.0031 /
+0.0014 / +0.0048 and `never` minus `d18` is -0.0046 / +0.0011 / -0.0019 /
+0.0027: when we are vulnerable (`ns`, `both`), every higher floor still
gains, while at `none` the 15 to 17 HCP doubles earn their keep. The
read-first check passed: all 25,442 `d15` and all 52,673 `never` divergent
boards across the four cells part at `base`'s double of their three-level bid
where the arm passes.

The pooled `never` minus `base` trace (52,673 boards) prices every double from
the side of the arm that drops it, so a positive value means the double loses.
Plain IMPs per board by the doubler's length in their suit crossed with HCP
band:

| length in their suit | 12-13 | 14-15 | 16-17 | 18-19 | 20+ |
| --- | --- | --- | --- | --- | --- |
| void | -0.37 | -1.62 | -2.19 | -2.24 | -4.26 |
| singleton | +0.34 | -0.71 | -1.24 | -1.08 | -2.76 |
| doubleton | +1.52 | +0.63 | +0.50 | +0.22 | -0.88 |
| three or more | +2.39 | +1.94 | +1.69 | +1.73 | +0.59 |

By who has acted (boards, plain / PD IMPs per board), doubles lose when both
partners have bid (23,667, +1.45 / +5.70), when we bid and partner doubled
(3,431, +1.24 / +5.76), or when only partner acted (4,597, +0.64 / +5.17),
whereas they win plain when only we acted and partner stayed silent (7,082,
-0.12 / +4.04) or when nobody on our side acted (13,896, -0.43 / +3.44). By
seat, direct (32,531, +0.70 / +4.79) and pass-out (20,142, +0.58 / +4.91)
behave similarly.

Length in their suit sorts these doubles better than strength: pooled `never`
minus `base` goes from void (2,388, -1.66 / +0.90) and singleton (12,806,
-0.68 / +2.85) to doubleton (22,817, +0.82 / +5.20) and three or more (14,662,
+1.94 / +6.64), while by HCP it runs 12-13 (19,176, +1.41 / +5.34), 14-15
(11,319, +0.61 / +4.63), 16-17 (9,395, +0.28 / +4.71), 18-19 (9,935, +0.15 /
+4.60), and 20+ (2,848, -1.25 / +3.47). With three or more cards in their suit
the double loses in every HCP band, and with a doubleton it loses in every
band under 20; with a void it wins in every band, and with a singleton from 14
HCP up. The floor at 15 cuts across length (`d15` minus `base`: void 918,
-0.58 / +0.88; singleton 5,709, +0.19 / +3.13; doubleton 12,212, +1.35 /
+5.63; three cards 6,603, +2.19 / +6.53), leaving 15,070 doubles on 16+ HCP
with a doubleton or longer in place for a loss of 11,670 plain IMPs over the
four cells.

Lead (read off this run, not a verdict): a shortness gate on the three-level
double (at most one card in their suit, perhaps two when both partners are
silent) is the candidate next knob; it needs authoring and a fresh-seed A/B
and is not queued. Status: under the pre-registered rule's first branch, `d15`
(the highest arm winning plain in all four cells) is proposed to jdh8 as the
default; the flip is his decision and owes `scripts/smoke-identity.sh`.

**The `american()` pair (2026-12-09): the flip does not move the shipped
system.** Pueue 34 (`three-level-double-floor-american`,
`scripts/ab-three-level-double-floor-american.sh`, snapshot `7514e275`,
`SEED_BASE=1796770135764637885`) compared `base` against `d15`
(`--ns-three-level-double-floor 15`) on `american()` vs BBA over 819,200
boards/arm/cell across none, ns, ew, and both. In every cell, 0 boards fired:
the two arms bid all 3,276,800 boards identically (plain and PD +0.0000,
`non-inferior` 4/4 on both). The net floor owns the takeout double of their
three-level bid in the shipped system; the ladder rule this knob gates is
not reached there.

The premise the pair was queued on was a misreading.
`test_takeout_double_of_preempt` (`tests/american_instinct.rs`) does fail
with the default at `Some(15)`, but `tests/common/mod.rs` re-exports
`pons::american_instinct` under the name `american`, so that test pins the
ladder arm, not the shipped system. Probed 2026-12-09 on `main`,
`pons::american()` doubles `KQ32.AJ53.2.A942` over `(3♦)` with the crate
default and the `Agreements` value each at `None` or `Some(15)`, all four
combinations, with identical logits; `american_instinct()` follows the
`Agreements` value. (An entry committed earlier the same day, `2828d372`,
called this run void and reported a knob discrepancy in `american()`; both
claims came from the same alias and are withdrawn. There is no discrepancy.)

Status: the pre-registered branches assumed the flip moves `american()`;
it does not, so the ladder-rule ship rule applies (ladder pair pueue 28, 4/4
plain and PD, plus a byte-identical `american()`). The flip to `Some(15)`
(jdh8, 2026-12-09) owes only the seeded `scripts/smoke-identity.sh`, queued
as `smoke-double-floor`; `ab-results/pending-flips/flip2.patch` stays
uncommitted until it reads IDENTICAL.

**Flipped (2026-12-10, jdh8).** Pueue 41 `smoke-double-floor`
(`scripts/smoke-identity.sh`, 400,000 boards, seed 1, control e9c57310) is
IDENTICAL on `american()`, clearing jdh8's 2026-12-09 gated approval.
`decision.instinct.three_level_double_floor` flips to `Some(15)`: the ladder
needs 15 HCP for any takeout double of their three-level bid (over `(3♦)`,
14-count `KQ32.AJ53.2.A942` passes and 15-count `KQ32.AJ53.2.AJ42` doubles).
Pueue 28 (`scripts/ab-three-level-double-floor.sh`, ladder vs BBA) won 4/4 on
plain DD (+0.0021 to +0.0169 plain IMPs/board) and 4/4 on perfect defense.
Shipped `american()` does not move across pueue 34 (CLI-arm pair, 3,276,800
boards, 0 fired) or this identity. CLI `--ns-three-level-double-floor HCP`
now overrides only when given (`0` is no floor, `38` never doubles), and the
runner's `base` arm is spelled `--ns-three-level-double-floor 0`.
