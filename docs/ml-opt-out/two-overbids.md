# Two overbids: minor re-raise and notrump over notrump

This file holds the trace, authoring, and A/B reads for
`four_level_minor_raise` and `notrump_overcall_over_notrump`, including the
`d15` rerun and `american()` pair. It is part of [the deterministic
campaign](../ml-opt-out.md), and any "§N" reference inside it points to that
plan's sections.

## Two overbids: the minor re-raise and notrump over notrump (2026-12-08)

**Scope and method.** Read `diff.floor.{none,both}.jsonl` of BBA anchor
`a8db8257` (409,600 boards, vul none and both) with an ad hoc script, net minus
ladder (positive IMPs are what the ladder gives up). A trace, not a
measurement. Both lanes sit in "net passes, ladder acts" (26,993 boards,
+0.0509 plain / +0.1836 PD/board, third worklist), where the fix is a gate.

**The four-level minor raise.** The ladder bids `4♣` or `4♦` where the net
passes on 1,778 boards, +3,481 plain / +7,750 PD (`4♣` 862, +1,806 / +4,028;
`4♦` 916, +1,675 / +3,722), every one in a suit our side had already named.

| Live call | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| Partner's 3-level bid, undoubled | 977 | +1,770 | +3,863 |
| Partner's 3-level bid, doubled | 125 | +649 | +834 |
| Their bid | 674 | +1,062 | +3,053 |

Bidder holds 12 to 15 HCP on 1,233 of the 1,778. Largest auctions are opener
raising an uncontested jump raise: `1♣ (1♦) 3♣ -` then `4♣` (115, +277 plain
/ +611 PD), `1♣ (1♥) 3♣ -` (119, +221 / +586), `1♦ (1♠) 3♦ -` (116, +195 /
+433), `1♦ (1♥) 3♦ -` (104, +162 / +455), `1♣ (1♠) 3♣ -` (89, +159 / +399).
Raise ladder rungs are two level on 6 points, three level on 10, four level on
13, each with three-card support, in any suit. The top rung is the major game
raise; in a minor it is a level short of game and past `3NT`, and over
partner's own live `3m` raises a contract nobody was contesting.

**Notrump over their notrump.** The ladder bids `2NT` where the net passes on
337 boards, +1,114 plain / +2,642 PD (15 to 17 HCP on 318; nobody on our side
has acted on 334). Their live bid is `1NT` on 217 boards (+850 / +1,899, +3.9
plain a board): `(1NT) - -` (94, +339 / +838), `(1♠) - (1NT)` (48, +176 /
+370), `(1♥) - (1NT)` (33, +129 / +299), `(1♦) - (1NT)` (30, +123 / +273).
After their `1NT` and a two-level response: 40 more boards (+226 / +332). The
natural notrump overcall (15 to 18 HCP, balanced, their suits stopped, weight
105) bids notrump at the cheapest level, and the stopper test is vacuous when
they have bid no suit. Over their `1NT`, cheapest is `2NT`: a balanced 15
facing a passed or silent partner, a level higher than the contract they bid.

**Authored (defaults unchanged).** Two booleans on `InstinctProfile`, both
default `true` (today's behaviour, byte-identical), no web toggle:
`decision.instinct.four_level_minor_raise` (`false` keeps the 13-point
four-level rung for majors only; `bba-gen --ns-no-four-level-minor-raise`) and
`decision.instinct.notrump_overcall_over_notrump` (`false` gates the natural
notrump overcall on their not having bid notrump; CLI
`bba-gen --ns-no-notrump-overcall-over-notrump`). Neither adds a bid: the hand
falls to whatever else the ladder has (pass, `3NT` or `5m` off the game rules,
a double). Examples: `1♣ (1♦) 3♣ -` with `A93.K2.J98.KQ543` bids `4♣` by
default and passes with the rung off; `1♦ (1♠) 3♦ (3♠)` with `93.AK2.KQ543.J98`
bids `4♦` then passes; `1♥ (1♠) 3♥ -` with `93.KQ543.AK2.J98` bids `4♥`
either way; `(1NT) - -` and `(1♠) - (1NT)` with `A93.KQ2.KJ98.Q54` bid `2NT`
by default and pass with the knob off; over `(1NT) - (2♣)` it doubles instead.
Test: `overbid_gates_stop_the_minor_reraise_and_notrump_over_notrump`. Both are
ladder rules the net arm never runs, so §4's first row applies: A/B on the
ladder arm, `smoke-default` identity of `american()` as the guard.

**The A/B.** `scripts/ab-ladder-overbids.sh`, queued 2026-12-08 as
`ladder-overbids`: ladder (`--our-floor american-instinct`) vs BBA, 819,200
boards/arm/cell, four vulnerability cells, one fresh seed, arms `base`, `no4m`,
`no2nt`, results in `ab-results/ladder-overbids`. Lanes share no auction, so
each arm is read against `base` alone. No prediction: the trace sees only
boards where the net passes, and each knob also removes bids the net makes.
Pre-registered in the runner header, per arm: plain win 4/4 proposes the knob
default off; plain non-inferior 4/4 with PD win 4/4 also proposes it as a
recorded PD-led change; else it stays on and classes are read.

**Measured (2026-12-09): `no2nt` wins plain 4/4 (proposed as the default);
`no4m` stays on.** Run pueue 30 (`ladder-overbids`, snapshot `6b3bb10e`,
`scripts/ab-ladder-overbids.sh`, `SEED_BASE=1796747254046908266`) compared
`base`, `no4m`, and `no2nt` (each vs `base` alone) on the ladder arm
(`--our-floor american-instinct`) vs BBA over 819,200 boards/arm/cell (none,
ns, ew, both; we sit N/S). Plain DD is the verdict and PD (perfect defense) the
guard, delta = 0.002 IMPs/board. Arm minus `base` in IMPs/board (95% CI):

| Arm | Cell | Plain (95% CI) | PD (95% CI) | Fired | Plain / PD verdict |
| --- | --- | --- | --- | --- | --- |
| `no4m` | none | -0.0007 (0.0011) | -0.0014 (0.0015) | 8,561 | non-inferior / inconclusive |
| `no4m` | ns | +0.0025 (0.0012) | +0.0080 (0.0016) | 7,750 | win / win |
| `no4m` | ew | +0.0028 (0.0012) | +0.0028 (0.0016) | 8,453 | win / win |
| `no4m` | both | +0.0049 (0.0012) | +0.0102 (0.0016) | 7,665 | win / win |
| `no2nt` | none | +0.0013 (0.0004) | +0.0037 (0.0005) | 677 | win / win |
| `no2nt` | ns | +0.0026 (0.0004) | +0.0050 (0.0006) | 682 | win / win |
| `no2nt` | ew | +0.0016 (0.0004) | +0.0042 (0.0006) | 660 | win / win |
| `no2nt` | both | +0.0031 (0.0005) | +0.0056 (0.0007) | 707 | win / win |

Read-first check holds on every board: all 32,429 divergent `no4m` boards
(pooled) part at `base`'s `4♣` (16,061) or `4♦` (16,368); all 2,726 `no2nt`
boards part at `base`'s `2NT` (2,369) or `3NT` (357) over their notrump.

On `no4m` (pooled vs `base`, plain/PD IMPs/board), passing wins plain in every
cell (24,810, +0.94/+2.21; plain/dealt passes vs doubles, none/ns/ew/both:
+0.0035/+0.0087/+0.0062/+0.0100 vs -0.0041/-0.0062/-0.0033/-0.0052). Live bid:
partner's 19,232 (+0.99/+1.86; 593 doubled; arm passes all; `3♣` 10,202
+1.13/+2.08, `3♦` 9,030 +0.83/+1.61); ours doubled 325 (+4.70/+4.45; arm
passes); theirs 12,872 (-0.99/-1.63; `3♠` 5,216 -1.37/-2.81, `3♥` 4,782
-1.23/-1.85, `3♦` 1,765 -0.39/-1.19, `4♣` 1,026 +0.35/+3.63), where arm passes
5,253 (+0.51/+3.35), doubles 7,574 (-2.03/-5.08), other 45 (-1.47/-2.67; 16
`3NT`), never 5m. Doubles lose <15 HCP (4,344, -2.31/-5.10) and 15+ (3,230,
-1.66/-5.07); arm ends in `3NT` on 6,748 (-2.92/-6.99; pulled/converted).
Trumps: 3 (10,449, +1.11/+2.02), 4 (10,201, +0.12/+0.12), 5 (8,271,
-0.36/-0.36), 6+ (3,508, -0.60/-0.91). HCP: 9-11 (621, -0.57/+0.97), 12-14
(20,287, +0.35/+1.06), 15-17 (6,380, -0.15/-0.85), 18+ (5,141, +0.36/-0.11).
`base`: `4♣` +0.50/+0.77, `4♦` -0.01/+0.23. Mechanism: without the raise, hands
fall through to the ladder's generic takeout double of their 3-level bid with
3+ cards in partner's minor, gated by `three_level_double_floor` (pueue 28:
`Some(15)` won 4/4 on ladder; flip decided 2026-12-09, held on `american()`
pair pueue 34), a base that will not exist once that floor ships.

On `no2nt` (pooled vs `base`, plain/PD IMPs/board), no class is negative on
plain; gain/fired (none/ns/ew/both): +1.58/+3.15/+2.04/+3.60. Live bid: their
`1NT` 2,014 (+1.90/+5.43), `2NT` (`base` `3NT`) 272 (+7.11/+9.50), 2-level suit
after `1NT` 355 (+2.97/+3.14), 3-level suit 85 (+3.34/+5.66). Seat: direct
1,990 (+2.28/+4.28), pass-out 736 (+3.50/+8.96). Arm: pass 2,261 (+2.64/+6.00),
double 200 (+1.73/+1.33), suit 265 (+2.97/+4.80). HCP: 15 (1,176, +3.31/+6.36),
16 (743, +3.42/+6.80), 17 (498, +0.54/+3.19), 18 (309, +1.30/+3.20). Auctions:
`(1NT) - -` 712 (+3.37/+8.82), `(1♠) - (1NT)` 702 (+0.15/+1.78), `(1♥) - (1NT)`
280 (+0.98/+3.89), `(1♦) - (1NT)` 296 (+3.15/+7.28).

Status: `no2nt` wins plain 4/4 and PD 4/4 (first branch), so
`decision.instinct.notrump_overcall_over_notrump = false` is proposed to jdh8
as default; flip is his decision and owes `scripts/smoke-identity.sh`. On
2026-12-09 the premise that the net arm never runs these ladder rules failed on
a sibling flip (`three_level_fit` moved 7 of 400,000 `smoke-default`
auctions: the ladder floors `american()` in some seats), so identity
is a real gate; if it moves, the flip owes an `american()` pair. `no4m` clears
neither branch (plain 3 wins, 1 non-inferior; PD inconclusive at none), so
`decision.instinct.four_level_minor_raise` stays on. Queued:
`scripts/ab-four-level-minor-raise-d15.sh` (`four-level-minor-raise-d15`; `d15`
`--ns-three-level-double-floor 15` vs `no4m` adding
`--ns-no-four-level-minor-raise`, ladder vs BBA, 819,200/arm/cell, fresh seed,
same rule). Unqueued lead: 15+ HCP doubles lose (-1.66 plain/board); doubling
with 3-card support for partner's minor is not takeout-shaped.

**Flipped (2026-12-09, jdh8).** `decision.instinct.notrump_overcall_over_notrump`
is default off. The CLI flag is now `--ns-notrump-overcall-over-notrump`,
which turns the overcall back on (the runner's `base` arm passes it). The
gate passed: pueue 36 (`smoke-no2nt`, `scripts/smoke-identity.sh 3ef70370`,
400,000 boards, seed 1) is IDENTICAL, so the shipped `american()` does not
move.

**Measured (2026-12-09): `no4m` wins plain 4/4 and PD 4/4 on top of `d15`;
proposed as the default conditional on the double floor shipping at 15.** Run
pueue 37 (`four-level-minor-raise-d15`, snapshot `3f3ee67e`, script
`scripts/ab-four-level-minor-raise-d15.sh`, `SEED_BASE=1796788657062302298`)
repeated `no4m` (knob `decision.instinct.four_level_minor_raise` off via
`--ns-no-four-level-minor-raise`, keeping the 13-point four-level raise rung
with three-card support for majors only) on top of `d15`
(`--ns-three-level-double-floor 15`, the floor proposed by pueue 28 to remove
generic takeout doubles under 15 HCP). Pueue 30 read `no4m` against the
shipped base and missed a 4/4 plain win (-0.0007 / +0.0025 / +0.0028 /
+0.0049) because hands without the raise fell into that double (7,574
doubles, -2.03 plain a board). This run compared `d15` against `no4m` (`d15`
plus `--ns-no-four-level-minor-raise`) on the ladder arm
(`--our-floor american-instinct`) against BBA over 819,200 boards per arm
per vulnerability cell (none, ns, ew, both; we sit N/S). Plain DD is the
verdict scorer and PD (perfect defense) is the guard, with delta = 0.002
IMPs/board. `no4m` minus `d15` in IMPs/board (95% CI half-width):

| Arm | Cell | Plain (95% CI) | PD (95% CI) | Fired | Plain / PD verdict |
| --- | --- | --- | --- | --- | --- |
| `no4m` | none | +0.0015 (0.0010) | +0.0101 (0.0013) | 8,525 | win / win |
| `no4m` | ns | +0.0069 (0.0011) | +0.0194 (0.0014) | 7,580 | win / win |
| `no4m` | ew | +0.0056 (0.0011) | +0.0154 (0.0015) | 8,418 | win / win |
| `no4m` | both | +0.0094 (0.0011) | +0.0230 (0.0015) | 7,497 | win / win |

All eight read `win`. The read-first check passes on all 32,020 divergent
boards (four cells pooled): each parts at `d15`'s `4♣` or `4♦` raise. Pooled
gains are +19,158 plain / +55,650 PD IMPs (+0.60 / +1.74 a board).

Pooled `no4m` minus `d15` breakdowns across the 32,020 boards (count, plain /
PD IMPs per board): what `no4m` does instead is pass 28,670 (+0.87 / +2.53),
double 3,316 (-1.76 / -5.06), `3♠` 29 (-1.00 / -0.41), `3♥` 4, `4♦` 1, and
never `3NT`. Pass by cell: none 7,497 (+0.34 / +1.75), ns 6,897 (+1.05 /
+2.85), ew 7,443 (+0.81 / +2.33), both 6,833 (+1.34 / +3.26). Double by cell:
none 1,017 (-1.35 / -4.74), ns 675 (-2.36 / -5.59), ew 966 (-1.44 / -4.83),
both 658 (-2.26 / -5.34). Whose bid is live at the raise: partner's 19,524
(+1.19 / +2.34), theirs 12,252 (-0.43 / +0.71), our own earlier bid 244
(+5.20 / +5.32); the class where their bid is live is negative on plain
(-5,285 IMPs in all) and holds all 3,316 doubles (-5,847 IMPs), so its passes
are slightly positive. Raiser's HCP: 9-11 622 (-1.19 / +0.52), 12-14 19,851
(+0.95 / +3.05), 15-17 6,621 (-0.12 / -0.73), 18+ 4,926 (+0.39 / -0.08).
Raiser's trumps: three 10,616 (+1.18 / +2.59), four 10,191 (+0.57 / +1.69),
five 7,751 (+0.29 / +1.23), six or more 3,462 (-0.39 / +0.42). Our
vulnerability: not vulnerable 16,943 (+0.34 / +1.24), vulnerable 15,077
(+0.89 / +2.30).

The 3,316 remaining doubles (all on 15+ HCP, by the floor) by HCP: 15 599
(-2.38 / -5.41), 16 707 (-1.24 / -4.49), 17 720 (-2.30 / -6.30), 18-19 1,117
(-1.38 / -4.52), 20+ 173 (-1.94 / -4.51). By length in their suit: void 73
(-3.74 / -6.68), singleton 1,189 (-2.33 / -5.19), doubleton 1,129 (-1.42 /
-5.49), three 791 (-1.04 / -3.97), four or more 134 (-2.90 / -5.83). By their
bid: `3♠` 1,645 (-1.69 / -5.21), `3♥` 1,272 (-2.01 / -5.17), `3♦` 391 (-1.31
/ -4.15), `3♣` 8. Reading: the floor at 15 cut the fall-through doubles from
7,574 to 3,316 and that turned the none cell; the doubles that remain still
lose at every strength and every length in their suit, so neither a higher
floor nor a shortness gate rescues them: with support for partner's minor the
hand is not a takeout double. Lead, not queued: bar the generic takeout
double when the hand holds three or more of partner's bid minor.

Status: per the pre-registered rule (first branch),
`four_level_minor_raise = false` is proposed to jdh8 as the default,
conditional on the three-level double floor shipping at 15. That floor's flip
is itself held on its `smoke-default` identity (pueue 34 showed it does not
move `american()`), so this proposal waits behind it. The flip is jdh8's and owes `scripts/smoke-identity.sh`.

**Identity read (2026-12-10).** Pueue 42 `smoke-minor-raise`
(`scripts/smoke-identity.sh`, 400,000 boards, seed 1, control e9c57310,
`four_level_minor_raise: false`) MOVED 969 of 400,000 (0.24%; exit 1 is the
MOVED verdict, not a crash). The flip of
`decision.instinct.four_level_minor_raise` to off is held for an `american()`
pair. 954 of 969 are uncontested passes of partner's `3♣`/`3♦` where control
raised to four: preempt (`3♦ - 4♦` 209, `3♣ - 4♣` 168), `1m - 2m - 2NT - 3m`
(`4♦` 201, `4♣` 194), `2♦ - 2♠ - 3♦` (69), `1x - 3m` (`1♦ - 3♦` 60,
`1♥ - 3♣` 48), and 5 others; 15 are contested. Thus the constructive
four-level minor raise in `american()` is this ladder rung (constructive book
floored by the deterministic ladder), which pueue 37 (`no4m` wins plain and
PD 4/4 vs BBA) also measured. Queued `four-level-minor-raise-american`
(`scripts/ab-default-flip-american.sh`, `--ns-no-four-level-minor-raise`,
819,200/arm/cell); flips on plain 4/4, or plain non-inferior 4/4 with PD 4/4.

**The `american()` pair (2026-12-10).** Pueue 45
`four-level-minor-raise-american` (`scripts/ab-default-flip-american.sh`,
snapshot a4b32ce8 (content equals d6c65038), `SEED_BASE=1796888002591216836`,
819,200 boards per arm per cell) compares shipped `american()` (net floor) vs
BBA between `base` (as shipped, knob on) and `flip`
(`--ns-no-four-level-minor-raise`, i.e.
`decision.instinct.four_level_minor_raise = false`). Deltas are `flip` minus
`base`, IMPs/board (95% CI): none (1,047 fired) plain +0.0011 ±0.0002, PD
+0.0017 ±0.0003; ns (1,059) plain +0.0017 ±0.0003, PD +0.0026 ±0.0003; ew
(1,039) plain +0.0011 ±0.0002, PD +0.0017 ±0.0003; both (1,054) plain
+0.0015 ±0.0003, PD +0.0025 ±0.0004. Plain win 4/4 and PD win 4/4 (+0.84 to
+1.28 IMPs/fired board plain, +1.33 to +2.05 PD), meeting the pre-registered
rule in the runner header (`flip` wins plain 4/4, flip goes ahead); no cell
void. Every one of the 4,199 divergent boards parts at the knob's call, always
by NS: `base` bids `4♣` (1,845) or `4♦` (2,334) where `flip` passes on 4,179;
on 17 `flip` bids `3NT` instead; on 3 `flip` bids `4♦` instead of `4♣`.

The gain is the constructive re-raise of partner's minor rebid, not the
preempt raise; it agrees with the ladder pair (pueue 37, `no4m` won plain and
PD 4/4 vs BBA) and the identity census (pueue 42, 954 of 969 moved boards
uncontested). In the pooled class breakdown below (IMPs total and per fired;
4 calls = `1m - 2m - 2NT - 3m` then the re-raise, 2 calls = e.g. `1♦ - 3♦` or
`1♥ - 3♣`, 3 calls = e.g. `2♦ - 2♠ - 3♦`), raising partner's opening `3♣`/`3♦`
preempt is a plain wash (per-cell plain: none +31, ns +204, ew -23, both +27;
its ew cell is the only negative class-cell) and contested auctions (an
opponent has made a non-pass call) are too thin to read. By seat of the
parting bidder from dealer (boards; plain, PD per fired): 1st 1,318 (+1.36,
+2.15), 2nd 345 (+1.66, +2.49), 3rd 1,780 (+0.72, +1.32), 4th 756 (+0.94,
+1.35); positive in every seat in every cell, with 3rd seat lower because the
preempt raises sit there (responder to a first-seat preempt). The default is
unchanged in this commit; flipping `four_level_minor_raise = false` is jdh8's
go-ahead and owes the source default, tests, an inverted CLI flag, the runner
arms, the `docs/bidding-options.md` row, and `scripts/smoke-identity.sh`.

| Prior auction (pooled)        | Boards | Plain (per)    | PD (per)       |
| ----------------------------- | -----: | -------------: | -------------: |
| Uncontested, 4 NS calls       |  1,770 | +2,904 (+1.64) | +4,412 (+2.49) |
| Uncontested, `3♣`/`3♦` raise  |  1,428 |   +239 (+0.17) |   +656 (+0.46) |
| Uncontested, 2 NS calls       |    664 |   +930 (+1.40) | +1,521 (+2.29) |
| Uncontested, 3 NS calls       |    305 |   +318 (+1.04) |   +532 (+1.74) |
| Uncontested, 5 NS calls       |      6 |              0 |              0 |
| Contested (opp non-pass call) |     26 |            -29 |            -57 |

**Flipped (2026-12-10, jdh8).** `decision.instinct.four_level_minor_raise` now
defaults to `false`. The `bba-gen` flag is inverted:
`--ns-no-four-level-minor-raise` is gone, and `--ns-four-level-minor-raise`
re-enables the rung (no web toggle). `scripts/ab-ladder-overbids.sh` and
`scripts/ab-four-level-minor-raise-d15.sh` spell their arms out so reruns
measure the same pairs. Because the flip moves `american()` by design (pueue
42: 969 of 400,000 `smoke-default` auctions), byte identity cannot hold; the
`american()` pair (pueue 45, win 4/4 plain and PD) is the ship proof.

**Census read (2026-12-11).** `smoke-minor-reraise`
(`scripts/smoke-identity.sh`, 400,000 boards, seed 1, control 3ff669aa)
returned `MOVED: 969 lines`, the count pueue 42 predicted (pueue shows the
task Failed; that is the census, not a crash). All 969 auctions first diverge
at a control `4♣` or `4♦` that the candidate no longer bids: 954 raise
partner's `3m` over RHO's pass and now pass (541 `4♦`, 413 `4♣`), 9 raise
`3♦` over their `(4♣)` and now pass, and 6 answer partner's double with the
minor at four and now bid `3NT` (3) or the other minor (3). No auction moves
outside the rung.
