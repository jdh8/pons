# High-level penalty doubles

This file holds the trace, census, replay, authoring, step sweep, and
`american()` pair read for `double_over_our_game` and `high_level_double` over
their four- or five-level suit bids. It is part of [the deterministic
campaign](../ml-opt-out.md), and any "§N" reference inside it points to that
plan's sections.

## The ladder's high-level pass: traced and authored (2026-12-11)

**Scope and method.** Anchor snapshot `f5237c0c`
(`ab-results/anchor/2026-12-10-f5237c0c/`), 409,600 boards, vulnerabilities
none and both. `diff.floor.{none,both}.jsonl` is the net-minus-ladder diff at
one table, read with an ad hoc script. This is a trace, not a measurement:
boards where both floors pass are not in the diff. At this anchor the net
floor's paired worth is +0.237 plain / +0.203 PD IMPs/board over 88,958
divergent boards (was +0.289 plain / +0.297 PD at `a8db8257`); the full
fourth worklist is in §5, "The fourth worklist".

**The pair.** "Net doubles, ladder passes" is 9,607 boards,
+17,283 plain / -305 PD for the net: the largest single pair, untouched for
three anchors (8,919 boards, +16,312 plain / +57 PD at `9285a501`; 9,113,
+16,267 plain / +176 PD at `a8db8257`). The 2026-12-08 trace above set it
aside as "not worth copying, with no PD worth". That reading is reversed
here: PD already doubles every contract that fails, so a real double of a
failing contract earns nothing under PD and all of it under plain, and
against BBA plain is the verdict (`docs/measurement.md`).

By level of the bid doubled:

| Level | Boards | Plain | PD |
| ---: | ---: | ---: | ---: |
| 1 | 2,139 | +2,145 | +495 |
| 2 | 2,069 | +1,400 | -108 |
| 3 | 1,082 | +1,994 | -1,375 |
| 4 | 2,851 | +6,109 | +455 |
| 5 | 1,449 | +5,620 | +228 |
| 6 | 17 | +15 | 0 |

Their four- or five-level suit bid is 4,160 boards, +11,206 plain / +218 PD
(65% of the pair's plain worth). The net's double ends the auction on 3,433
of them (+10,347 plain; net wins 2,651, loses 778); the ladder's pass ends
the auction on 3,582.

| Cut of the 4,160 | Boards | Plain | Plain/board |
| --- | ---: | ---: | ---: |
| Our side had bid a game | 1,309 | +5,198 | +3.97 |
| Our side had bid below game | 1,933 | +4,481 | +2.32 |
| Our side had only passed or doubled | 918 | +1,527 | +1.66 |
| We opened | 2,343 | +7,021 | +3.00 |
| They opened | 1,817 | +4,185 | +2.30 |

By their bid (boards, plain): `4♠` 1,361 (+3,031), `4♥` 842 (+1,683),
`5♣` 577 (+2,489), `5♦` 523 (+2,124), `5♥` 317 (+981), `4♦` 329 (+470),
`4♣` 164 (+410).

**Why the ladder passes.** No ladder rule doubles above the three level. Both
takeout doubles are bounded by `their_live_bid_at_most(3)`, and the only
penalty doubles are the chases after our doubled `1NT`, the
unusual-versus-unusual chase, and the penalty latch. The net arm prices this
node with the competitive accountant (`competitive_gate`), which the ladder
does not run.

**The census.** The diff holds only the boards where the net doubles. To see
the whole population, every ladder-arm auction in the snapshot was read at
both tables (819,200 table-boards): the ladder passes out their undoubled
four- or five-level suit contract on 141,891 of them. The anchor's DD cache
has a table for 126,325 (89%; it holds only deals where our table and BBA's
reached different contracts, so the sample leans to swing boards). Each was
scored as if doubled and left in, against the other table. Doubling all of
them loses 269,581 IMPs; 36% go down.

By what our side had bid:

| Our prior bidding | Table-boards | Down | IMPs | IMPs/board |
| --- | ---: | ---: | ---: | ---: |
| A game | 10,580 | 72% | +26,824 | +2.54 |
| Below game | 69,776 | 37% | -150,151 | -2.15 |
| Nothing, or doubles only | 45,969 | 27% | -146,254 | -3.18 |

By true combined HCP (IMPs/board):

| True combined HCP | Over our game | We had bid below game |
| --- | ---: | ---: |
| 16-17 | -1.12 | -2.56 |
| 18-19 | +1.14 | -1.37 |
| 20-21 | +2.84 | -0.20 |
| 22-23 | +4.27 | +1.32 |
| 24-25 | +5.11 | +2.72 |

So the double pays from 18 true combined HCP when they bid over our game and
from 22 where we had bid below game.

**Authored (default off).** Two `Option<u8>` knobs on `InstinctProfile`
(`decision.instinct`), both defaulting to `None`, so the ladder and
`american()` are byte-identical until one is set:

- `high_level_double = Some(n)`: double their live undoubled suit bid at the
  four or five level when our HCP plus the HCP floor partner has shown (from
  `Inferences`; the shown floor when no HCP floor was read) reach `n`.
- `double_over_our_game = Some(n)`: the same double with its own count when
  our side's last bid was a game (`3NT`, four of a major, five of a minor);
  the lower of the counts that apply decides.

Never over their notrump, never from the six level. Rule weight is 85, below
the raise ladder (120) and the known fit `game_level_fit` (125), which still
bid on. Partner leaves it in, because the advance of a double stops at the
three level. The count is HCP, not support points, since ruffs in our suit
are not defensive tricks. The rule is an opaque predicate, so the double
reads as nothing: it names no suit and needs no alert. CLI:
`bba-gen --ns-high-level-double HCP` and `--ns-double-over-our-game HCP`; no
web toggle. A ladder rule the net arm never runs (§4, first row). Tests:
`high_level_double_doubles_their_game_on_the_combined_count` and
`high_level_double_is_inert_under_the_net_floor`.

Examples: `1♠ (4♥)` with `Q3.K94.AJ84.KT53` (13 HCP facing an opening whose
shown floor is 9) doubles at `high_level_double = Some(22)` and passes at
`Some(23)`. `1NT - 3NT (4♠)` with `K3.AQ94.KJ84.Q53` (15 facing a shown 9)
doubles at `double_over_our_game = Some(24)` and passes at `Some(25)`.
`1♠ (3♥) 3♠ (4♥)` with `AQJT842.4.984.K9` still bids `4♠`.

**The replay.** All 126,325 census positions were replayed through the rule
in both seats (a throwaway example on a debug build) to find the count at
which each seat doubles; a board fires at `n` when either seat's count
reaches `n`. Fired boards are scored as in the census.

| Class | n | Fired table-boards | Share down | IMPs | IMPs per fired board |
| --- | ---: | ---: | ---: | ---: | ---: |
| over our game | 12 | 9,965 | 74% | +27,991 | +2.81 |
| over our game | 13 | 9,568 | 76% | +28,267 | +2.95 |
| over our game | 14 | 8,968 | 77% | +28,250 | +3.15 |
| over our game | 16 | 7,385 | 81% | +26,114 | +3.54 |
| over our game | 18 | 5,345 | 84% | +21,156 | +3.96 |
| otherwise | 17 | 15,626 | 59% | +6,887 | +0.44 |
| otherwise | 18 | 10,772 | 63% | +10,283 | +0.95 |
| otherwise | 19 | 7,113 | 68% | +11,163 | +1.57 |
| otherwise | 20 | 4,862 | 72% | +10,271 | +2.11 |
| otherwise | 22 | 2,259 | 78% | +6,487 | +2.87 |

At exactly one count, IMPs per board: over our game 12: -0.70, 13: +0.03,
14: +1.14, 15: +1.52; otherwise 17: -0.70, 18: -0.24, 19: +0.40, 20: +1.36.
The break-even counts are 14 and 19. The shown floor sits under the hand:
true combined HCP averages 18.5 at a count of 14 over our game and 21.4 at a
count of 19 otherwise (an opening shows a floor of 9), which is how these
counts meet the census's 18 and 22.

At 14 and 19 together: 16,081 table-boards of 819,200 (2.0%), +39,413 IMPs,
which would be +0.096 IMPs/board if every double stood. By their bid, IMPs
per fired board: `4♠` +1.97 (6,528), `4♥` +1.62 (2,527), `4♦` +1.23 (759),
`4♣` +0.70 (703), `5♣` +4.16 (1,788), `5♦` +4.09 (2,088), `5♥` +3.15 (1,507),
`5♠` +1.88 (181). By vulnerability: none +2.28 (8,918), both +2.66 (7,163).
Limits: the replay scores the double as final (they neither run nor
redouble); it is double dummy; it covers the 89% with a cached table; and
the counts were sized on the same boards they are scored on. It sizes the
arms. It is not a verdict.

**Runner.** `scripts/ab-high-level-double.sh`: ladder vs BBA
(`--our-floor american-instinct`), four cells, 819,200 boards per arm per
cell, one fresh seed, arms `base`, `g14` (`double_over_our_game = Some(14)`),
`h19` (`high_level_double = Some(19)`) and `g14h19` (both). Plain DD is the
verdict and PD the guard, delta = 0.002 IMPs/board; the decision rule is
pre-registered in the runner's header. A plain win with a PD wash is the
expected shape here and is not a doubling artifact.

**Not authored.** The low-level remainder of the pair: 5,067 boards at levels
one to three, +5,319 plain / -1,108 PD, diffuse. Its largest slice is the
balancing double after they opened and both of us passed (1,627 boards,
+2,046 plain / +614 PD), most of it a 9 to 11 HCP doubler at the one level
(1,047 boards, +1,130 plain); the ladder's shape takeout double asks 12 HCP.
That is a candidate next lead. Doubles of their notrump bids are 380
boards, +758 plain / +585 PD. A trump-stack double regardless of count was
not pursued (five or more trumps: 2,378 census table-boards, +1,858 IMPs).

**Measured (2026-12-12): all three arms win plain in all four cells, and
`g14h19` (`double_over_our_game = Some(14)`, `high_level_double = Some(19)`)
is the arm proposed as the ladder default. Both knobs stay `None` until jdh8
flips.**

Run `scripts/ab-high-level-double.sh` (pueue task `high-level-double`,
worktree snapshot `5dc792ab`, the tree of `ef04c37a`,
`SEED_BASE=1796971912920845886`, results `ab-results/high-level-double`):
ladder (`--our-floor american-instinct`) against BBA, 819,200 boards per arm
per cell, delta 0.002 IMPs/board. Per-cell results are IMPs/board (95% CI),
reader verdict in parentheses.

| Pair | Cell | Plain (95% CI) | PD (95% CI) | Fired |
| --- | --- | --- | --- | ---: |
| `g14 - base` | none | +0.0319 ±0.0014 (win) | -0.0003 ±0.0003 (loss) | 9,936 |
| `g14 - base` | ns | +0.0028 ±0.0008 (win) | -0.0003 ±0.0002 (loss) | 4,483 |
| `g14 - base` | ew | +0.1004 ±0.0024 (win) | +0.0002 ±0.0004 (non-inferior) | 15,265 |
| `g14 - base` | both | +0.0362 ±0.0016 (win) | -0.0005 ±0.0003 (loss) | 8,645 |
| `h19 - base` | none | +0.0349 ±0.0016 (win) | -0.0010 ±0.0003 (loss) | 13,099 |
| `h19 - base` | ns | +0.0040 ±0.0011 (win) | -0.0005 ±0.0003 (loss) | 6,889 |
| `h19 - base` | ew | +0.0990 ±0.0025 (win) | -0.0012 ±0.0005 (loss) | 17,848 |
| `h19 - base` | both | +0.0327 ±0.0017 (win) | -0.0009 ±0.0004 (loss) | 10,169 |
| `g14h19 - base` | none | +0.0446 ±0.0018 (win) | -0.0012 ±0.0004 (loss) | 18,241 |
| `g14h19 - base` | ns | +0.0037 ±0.0013 (win) | -0.0006 ±0.0003 (loss) | 9,826 |
| `g14h19 - base` | ew | +0.1284 ±0.0029 (win) | -0.0013 ±0.0005 (loss) | 24,588 |
| `g14h19 - base` | both | +0.0462 ±0.0021 (win) | -0.0010 ±0.0004 (loss) | 14,989 |
| `g14h19 - g14` | none | +0.0127 ±0.0012 (win) | -0.0008 ±0.0003 (loss) | 8,388 |
| `g14h19 - g14` | ns | +0.0010 ±0.0010 (non-inferior) | -0.0003 ±0.0002 (loss) | 5,366 |
| `g14h19 - g14` | ew | +0.0281 ±0.0017 (win) | -0.0015 ±0.0004 (loss) | 9,449 |
| `g14h19 - g14` | both | +0.0099 ±0.0013 (win) | -0.0006 ±0.0003 (loss) | 6,409 |

By the pre-registered rule, an arm that wins plain 4/4 is proposed as the
default, and of several the widest whose step over the narrower one is no
plain loss in any cell. `g14h19` is the widest, and its step over `g14` wins
three cells and is non-inferior at ns. The PD figures are the expected wash,
a loss of at most 0.0015 a board: PD already doubles every failing contract,
so the real double earns nothing there and pays only when they make or run.
Against BBA a PD loss is recorded and is no veto (`docs/measurement.md`). The
replay had sized `g14h19` at +0.096 IMPs/board over none and both if every
double stood; the measured figure there is +0.045 and +0.046, about half.
The worth follows their vulnerability: +0.128 when only they are vulnerable,
+0.004 when only we are.

Sanity, `g14h19 - base` pooled over the four cells: 67,644 divergent boards,
+182,667 plain / -3,328 PD IMPs. 67,640 part at the arm's double of their
live four- or five-level suit bid where `base` passes; the other 4 part where
the double replaces `base`'s `6♥` (+39 plain IMPs). The 67,640, as boards
(plain / PD IMPs a board), positive when the double gains:

- By cell: none 18,241 (+2.00 / -0.05); ns 9,825 (+0.31 / -0.05); ew 24,586
  (+4.28 / -0.04); both 14,988 (+2.52 / -0.06).
- By what our side had bid: a game 37,990 (+3.64 / -0.02); below game 25,412
  (+1.43 / -0.11); nothing, or doubles only, 4,238 (+1.89 / +0.01).

Over our game (37,990 boards, +138,281 plain IMPs; the `g14` count):

- By cell, plain: none 9,838 (+2.61); ns 4,458 (+0.50); ew 15,116 (+5.36);
  both 8,578 (+3.42).
- By their bid, plain: `4♠` 15,723 (+2.72), `4♥` 1,232 (+5.50), `4♦` 584
  (+5.41), `4♣` 376 (+5.39), `5♣` 6,016 (+4.53), `5♦` 7,100 (+4.61), `5♥`
  6,231 (+3.60), `5♠` 728 (+1.69).
- By seat: directly over their bid 28,050 (+3.91 / -0.02); in the pass-out
  seat 9,940 (+2.87 / -0.01).
- By what followed: the double stood on 37,559 (+3.69 / -0.01); they
  redoubled on 167 (-734 plain IMPs, -4.40 a board); they ran on 255
  (+2.05); partner pulled on 9.
- By true combined HCP (from the deal), plain: 14-15: 357 (-3.23); 16-17:
  2,093 (-1.63); 18-19: 6,067 (+0.73); 20-21: 10,807 (+2.84); 22-23: 10,312
  (+4.84); 24-25: 5,773 (+6.53); 26-27: 2,083 (+7.62); 28 or more: 498
  (+8.73). The census's break-even of 18 holds.
- By the doubler's own HCP, plain: positive at every count, from 4 or fewer
  (953 boards, +1.93) through 5 and 6 (+1.32 each), 7 (+2.59), 8 (+2.91) and
  9 (+3.82) to a plateau of +3.5 to +5.0 from 10 up.

Otherwise (29,650 boards, +44,347 plain / -2,702 PD IMPs; the `h19` count,
and the population of `g14h19 - g14`):

- By cell: none 8,403 (+1.29 / -0.08); ns 5,367 (+0.15 / -0.05); ew 9,470
  (+2.55 / -0.13); both 6,410 (+1.33 / -0.08).
- By their bid: `4♠` 10,433 (+0.85 / -0.05), `4♥` 9,771 (+1.37 / -0.08),
  `4♦` 2,930 (+1.36 / -0.22), `4♣` 3,006 (+0.97 / -0.16), `5♣` 1,466
  (+4.48 / -0.05), `5♦` 1,919 (+4.34 / -0.06), `5♥` 114 (+2.81 / -0.33),
  `5♠` 11.
- By seat: direct 21,431 (+1.64 / -0.13); pass-out 8,219 (+1.13 / -0.00).
- By what followed: the double stood on 28,701 (+1.50 / -0.05); they
  redoubled on 168 (-835 plain IMPs, -4.97 a board); they ran on 403
  (+2.35); partner pulled on 378 (+3.01 / -3.03). The spec above says
  partner leaves the double in, so those 378 are a leak to trace; it gains
  on plain.
- By true combined HCP, plain: 16-17: 94 (-4.34); 18-19: 2,516 (-1.98);
  20-21: 8,384 (-0.56); 22-23: 8,279 (+1.04); 24-25: 5,508 (+3.32); 26-27:
  3,134 (+5.00); 28 or more: 1,729 (+6.89). Break-even is 22, as in the
  census; the 11,000 boards below it lose 10,108 plain IMPs together, so a
  count of 19 on a shown floor may be a point loose.
- By the doubler's own HCP, plain: 7 or fewer is flat (3,074 boards, +127
  IMPs); 8 to 14 gains +0.71 to +1.66; 15 or more gains +2.82 to +4.08.

Not done: the cut by the rule's own count (our HCP plus partner's shown
floor). The diff files do not carry the inferences and the replay tool was a
throwaway, so the doubler's HCP and the true combined HCP stand in for it.
The pre-registered re-sizing applies only to an arm short of 4/4.

**Status.** Read 2026-12-12: `g14h19` is proposed as the ladder default. Both
knobs stay `None`; the flip is jdh8's call and owes
`scripts/smoke-identity.sh` with `default` (the rule should be inert under
the net floor: `high_level_double_is_inert_under_the_net_floor`). Queued
behind it as `high-level-double-step` (`scripts/ab-high-level-double-step.sh`):
one count either side of each knob (`g13`, `g15`, `h18`, `h20`) against
`g14h19`, since the true-HCP cut has the `h19` double losing below 22 and
the `g14` double still winning at 18-19.

**Step sweep (2026-12-12): no neighbour wins, 14 and 19 stand.**
`scripts/ab-high-level-double-step.sh` (pueue `high-level-double-step`, commit
`2c757fe2`, `SEED_BASE=1797035599229508769`, results in
`ab-results/high-level-double-step`) tested four one-step neighbours of `ctl`
(`Some(14)` for `decision.instinct.double_over_our_game`, `Some(19)` for
`decision.instinct.high_level_double`) against BBA at 819,200 boards per arm
per cell: `g13`, `g15` (13, 15) and `h18`, `h20` (18, 20). Under the
pre-registered rule (delta 0.002 IMPs/board, plain DD verdict, PD guard), none
wins plain 4/4 and every arm loses plain in at least one cell (`g13` at none,
ns, both; `h18` beyond delta in all four; `g15`, `h20` at ew while winning at
ns), recording all four as the wrong side; 14 and 19 stand. PD is flat (widest
at ew: `h18` -0.0006 ±0.0003, `h20` +0.0004 ±0.0002; against BBA a PD loss is
recorded, not a veto). Plain DD IMPs/board, arm minus `ctl` (95% half-widths):

| Arm | none | ns | ew | both |
| --- | ---: | ---: | ---: | ---: |
| `g13` | -0.0009±0.0003 | -0.0013±0.0003 | -0.0000±0.0005 | -0.0006±0.0004 |
| `g15` | +0.0002±0.0004 | +0.0011±0.0003 | -0.0011±0.0005 | +0.0000±0.0004 |
| `h18` | -0.0046±0.0009 | -0.0054±0.0008 | -0.0028±0.0011 | -0.0045±0.0010 |
| `h20` | -0.0003±0.0007 | +0.0015±0.0005 | -0.0030±0.0009 | -0.0003±0.0007 |

Every divergent board parts at our side's double versus pass, none odd (`g13`
+2,416 doubles, `g15` -2,892, `h18` +15,043, `h20` -9,591). Because the rule
sums our HCP with partner's shown floor rather than true combined HCP, each
step trades losing light doubles for winning sound ones without sorting better
than 14 and 19: on true HCP (plain IMPs/board), `g13` loses at 17 or fewer
(-3.46) and wins through 22-23 (+6.23), while `g15` reverses it (+2.76 at 17
or fewer; -5.65 at 24+); `h18` loses at 18-19 (-2.04) and 20-21 (-1.15) and
gains at 24+ (+3.89), `h20` the mirror (+1.64 at 18-19; -3.80 at 24+). By bid,
`g13` loses on `4♠` (-3.36) and `5♠` (-4.45) and gains on `5♦` (+1.42); `g15`
gains on `4♠` (+1.87) and loses on `5♣` (-1.66) and `5♦` (-1.64). On
`high_level_double`, `h18` loses at four (-1.15) and gains at five (+1.41);
`h20` is flat at four (+0.15) and loses at five (-2.96).

Open leads (proposals only, nothing queued): a vulnerability-split count
(needs its own knob and a fresh-seed A/B, since stricter counts win at ns and
lose at ew) and a four-versus-five-level split on `high_level_double`. Both
knobs stay `None` on `american_instinct()`; flipping to 14 and 19 is jdh8's
decision and owes `scripts/smoke-identity.sh` with `default`.

**Flipped (2026-12-12, jdh8).** `decision.instinct.high_level_double` now
defaults to `Some(19)` and `decision.instinct.double_over_our_game` to
`Some(14)` on `InstinctProfile` (both were `None`). In pueue
`high-level-double` (`scripts/ab-high-level-double.sh`, ladder vs BBA, 819,200
boards/arm/cell, read 2026-12-12, commit `c573d660`), `g14h19` won plain DD
4/4 against the old default (+0.0446 / +0.0037 / +0.1284 / +0.0462 IMPs/board
at none / ns / ew / both over 67,644 divergent boards; PD -0.0006 to -0.0013,
a wash); each knob alone also won 4/4. In pueue `high-level-double-step`
(`scripts/ab-high-level-double-step.sh`, same size, read 2026-12-12, commit
`42545e30`), one count either side (13, 15; 18, 20) had no neighbour win plain
4/4 and every step lose plain in at least one cell, so 14 and 19 stood.
`american_instinct()` moves by design; shipped `american()` should not move
because their live bid makes the node contested and the net floor answers
there (`high_level_double_is_inert_under_the_net_floor`). Guard pueue
`smoke-high-level-double` (`scripts/smoke-identity.sh 42545e30
ab-results/smoke-high-level-double 400000 default`) is queued, read owed
(MOVED owes an `american()` pair). Unauthored leads: a vulnerability-split
count and a four- against five-level split of `high_level_double`.

**Identity read (2026-12-12): `american()` moved.** The queued guard ran as
pueue `smoke-high-level-double` (`scripts/smoke-identity.sh 42545e30
ab-results/smoke-high-level-double 400000 default`) on snapshot `c1ebb12b`
(the flip on top of `42545e30`, taken before the unrelated `balancing_double`
edits), seed 1, and returned MOVED on 84 of 400,000 auctions (exit 1). All 84
parted at the same call: the opening side doubled their live four- or
five-level suit bid where the control passed. 77 followed our `1NT` opening
and their overcall (typical: `1NT (2♦) 3♥ (4♦)`, opener doubling) and 7
followed our strong `2♣` (5 after `2♣ - 2♦`, 2 after `2♣ (X)`).
By their bid: `4♠` 31, `4♦` 26, `4♥` 19, `4♣` 6, `5♦` 2. On 62 of the 84 the
final contract was unchanged, 58 of them because the control's partner
doubled the same bid two calls later (`... - - X` became `... X`) and 4
because the auction ran on to the same contract after the double. 22 final
contracts changed (1 auction in 18,000): 16 were a contract the control
passed out undoubled and the candidate doubled; in the other 6 the control's
side bid on (to `4♥`, `4♠`, a five-level bid, once a slam) and the candidate
doubled instead. So the unit test
`high_level_double_is_inert_under_the_net_floor` covers only the two auctions
it names; these are the lanes where the ladder, not the net, floors
`american()` (our `1NT` contested and our strong `2♣`), the same lanes
earlier flips moved (`game_level_fit` 2 of 400,000, the three-level double
shape 244). Under the project's rule, a moved arm owes its own plain-DD
non-inferiority A/B, queued as pueue `high-level-double-american`
(`scripts/ab-default-flip-american.sh ab-results/high-level-double-american
--ns-double-over-our-game 0 --ns-high-level-double 0`), `american()` vs BBA,
1,638,400 boards per arm per cell, four cells, fresh seed. The `flip` arm
there is the old default, so the flip jdh8 made reads as `base` minus `flip`
(the same convention as `three-level-double-shape-american`). Expect a thin
pair: 22 changed contracts in 400,000 is at most about 90 boards a cell (the
smoke is self-play, so both pairs fire there). The flip
stands in the tree meanwhile; whether it stays is jdh8's call on that read.

**Pair read (2026-12-12): non-inferior on `american()`, the flip stays
(jdh8).** Pueue `high-level-double-american`
(`scripts/ab-default-flip-american.sh`, `american()` vs BBA, 1,638,400
boards/arm/cell, `SEED_BASE=1797064054889678338`,
`ab-results/high-level-double-american`) ran
`--ns-double-over-our-game 0 --ns-high-level-double 0` (old default) as
`flip`; base minus `flip` is what the flip made. By cell (none/ns/ew/both):
64/38/86/44 fired (232 of 6.5 million); plain DD +95/-19/+330/+53 IMPs
(+0.000058 ±0.000069, -0.000012 ±0.000059, +0.000201 ±0.000104, +0.000032
±0.000070 IMPs/board); PD -56/-23/+44/-42 (-0.000034 ±0.000044, -0.000014
±0.000039, +0.000027 ±0.000073, -0.000026 ±0.000037). Plain is non-inferior
4/4 (lower bounds far above -0.002), winning only at ew, with PD a wash,
landing in "anything else" under the pre-registered rule (delta 0.002: plain
win 4/4, or plain non-inferior 4/4 plus PD win 4/4). jdh8 kept 14 and 19
(recorded trade-off): thin, flat pair vs +0.004 to +0.128 plain IMPs/board
ladder wins by cell; the rule targets new defaults, not reverting a ladder
flip. All 232 divergences double their live four- or five-level suit bid: 207
vs pass, 25 vs slam (`6♥` 17, `6♦` 5, `6♣` 3) after our `4NT` and their
five-level sacrifice (+44 plain, +105 PD). On the 207 (plain/PD per board):
strong `2♣` 131 (+4.76/-0.59), `1NT` 58 (-4.19/-1.50), `2NT` 17 (+2.71/-0.41),
`1♠` 1; by their bid (plain/board): `4♣` 62 (-0.76), `4♠` 50 (+1.60), `4♥` 47
(+3.81), `5♣` 19 (+3.89), `4♦` 18 (+0.39), `5♦` 7 (+8.29), `5♥` 4 (+16.00).
The contested `1NT` lane is no lead (traced 2026-12-12, refuted, not
queued). On `american()` its 58 boards are only 25 distinct deals (the four
cells reuse the deals), -243 plain IMPs or -0.00004 a board, below what the
pair resolves. The same call, the `1NT` opener's double of their four-level
bid after responder has acted, wins on the ladder arm: in
`high-level-double` (`g14h19` minus base) it fired on 649 boards (359
distinct deals) for +2,434 plain / -133 PD IMPs, +3.75 a board, and it wins
in every true combined HCP band (+0.31 a board at 18-19, +1.58 at 20-21,
+1.98 at 22-23, +5.36 at 24-25). Any narrower count or a notrump-opener
exemption would cut those winners with the losers, so no gate was authored.

## The double against the fit: traced and authored (2026-12-13)

**The pair.** Anchor snapshot `a8225c79`
(`ab-results/anchor/2026-12-12-a8225c79/`, `diff.floor.{none,both}.jsonl`,
net minus ladder at one table, 819,200 boards over the two cells), read with
an ad hoc script. This is a trace, not a measurement: it sees only boards
where the net chose differently, the continuations are the net's, and it
cannot count the ladder's known trumps. The fifth worklist named these as new
net-bid against ladder-double pairs.

Where the ladder makes the high-level penalty double
(`high_level_double = Some(19)`, `double_over_our_game = Some(14)`) of their
live four- or five-level suit bid and the net does something else, the net
bids a suit on 960 boards (+3,792 plain / +2,295 PD IMPs, +3.95 / +2.39 a
board) and passes on 1,201 (+523 / +203, flat, left alone). Of the 960, by
their bid: `4♥` or `4♠` 641 (+2,799 / +1,815), four of a minor 218 (+774 /
+370), five level 100 (+206 / +97). By our level: four over four 353 (+1,610
/ +1,104), five over four 489 (+1,931 / +1,072), five over five 97 (+179 /
+78), six 17.

By the bidder's cards in their suit:

| Cards in their suit | Boards | Plain | PD | Plain / PD per board |
| --- | ---: | ---: | ---: | ---: |
| Void | 188 | +971 | +774 | +5.16 / +4.12 |
| Singleton | 399 | +1,149 | +485 | +2.88 / +1.22 |
| Doubleton | 249 | +1,104 | +721 | +4.43 / +2.90 |
| Three | 105 | +458 | +273 | +4.36 / +2.60 |
| Four or more | 19 | +110 | +42 | - |

By who had named our suit:

| Who named our suit | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| Partner only | 180 | +1,022 | +721 |
| Bidder only | 286 | +986 | +611 |
| Both | 290 | +752 | +217 |
| Nobody | 204 | +1,032 | +746 |

Every row is positive on both scorers, so this is not the shortness the
`game_level_fit_shortness` flip already took (that A/B's 878 boards where
`base` doubled and `s1` bid: +3,222 / +1,789, on a singleton or void with nine
or ten known trumps).

**Why the ladder doubles.** The fit bid over their game
(`game_level_fit = Some(10)`, nine with shortness) outranks the double, but a
strong hand with an eight-card fit or a long suit of its own has neither the
ten trumps nor a raise rule, so the double (weight 85, HCP plus partner's
shown floor reaching 19, or 14 over our game) is all that is left. With the
values for game, the fit usually plays better than their doubled contract
defends.

**Authored (default off).** On `InstinctProfile`,
`decision.instinct.high_level_double_fit: Option<u8>` defaults to `None`, so
the ladder and `american()` are byte-identical until it is set. At `Some(n)`,
a hand that holds the high-level double's count bids our suit over their live
undoubled `4♥` or `4♠` on `n` known combined trumps (our length plus the
minimum partner has shown) at the four level and `n + 1` at the five; it
never asks more than the plain count. Scope matches `game_level_fit`: the
cheapest four- or five-level bid of a suit they have not bid; their
five-level bids and four of a minor keep the plain count. No weight changes:
the fit bid already outranks the double. The bid is natural, with no alert.
CLI: `bba-gen --ns-high-level-double-fit CARDS`; no web toggle. The double's
test was factored into a shared function (`high_level_double_count`), with no
behavior change. Test:
`high_level_double_fit_bids_the_fit_on_the_doubles_count`.

Examples: after `1♠ (4♥)`, `Q3.K94.AJ84.KT53` (13 HCP facing an opening, two
spades facing five: seven trumps) doubles at `None` or `Some(8)` and bids
`4♠` at `Some(7)`; `Q3.942.J842.T753` passes either way (no count). After
`1♥ (4♠)`, `K94.Q3.AJ84.KT53` bids `5♥` at `Some(6)` and doubles at `Some(7)`.

**The A/B.** `scripts/ab-high-level-double-fit.sh`, queued as pueue
`high-level-double-fit`: ladder (`--our-floor american-instinct`) vs BBA,
four cells, 819,200 boards per arm per cell, one fresh seed, arms `base`,
`h8`, `h7`, `h6` (`--ns-high-level-double-fit 8`, `7`, `6`). Each arm is read
against `base` and each step against the narrower arm. Plain DD is the
verdict, PD the guard, delta 0.002 IMPs/board; rule pre-registered in the
runner header: an arm that wins plain 4/4 is proposed as the default, of
several the widest whose step is no plain loss in any cell; the flip is
jdh8's and owes `scripts/smoke-identity.sh` with `default`. No prediction
(the trace cannot count trumps).

**Read (2026-12-14): `h8` wins plain 4/4, `Some(8)` proposed; `h7` and `h6`
lose.** Pueue 4 `high-level-double-fit` (`scripts/ab-high-level-double-fit.sh
ab-results/high-level-double-fit`), ladder (`--our-floor american-instinct`)
vs BBA across four vulnerability cells (none / ns / ew / both), 819,200
boards/arm/cell, `SEED_BASE=1797164774302626475`, worktree snapshot `72ac17c2`
(unsigned twin of `35283efe`). Knob `decision.instinct.high_level_double_fit`
tested `h8` / `h7` / `h6` = `Some(8)` / `Some(7)` / `Some(6)` against `base`
(`None`). Per-cell figures are arm minus `base` in none / ns / ew / both order
as total IMPs (IMPs/board +- 95% half-width), with pooled plain / PD pairs in
IMPs. `h8` fired 1,873 / 1,164 / 2,260 / 1,658 (6,955): plain +3,386
(+0.004133 +-0.000882), +2,829 (+0.003453 +-0.000805), +1,249 (+0.001525
+-0.001133), +3,015 (+0.003680 +-0.001013), a win 4/4; PD +213 (+0.000260
+-0.000817), +59 (+0.000072 +-0.000760), -1,886 (-0.002302 +-0.001086), -235
(-0.000287 +-0.000945), non-inferior at none, ns, both and a loss at ew;
pooled +10,479 / -1,849. `h7` fired 4,294 / 2,591 / 5,382 / 3,843 (16,110):
plain +2,963 (+0.003617 +-0.001343), +2,118 (+0.002585 +-0.001208), -3,668
(-0.004478 +-0.001768), +669 (+0.000817 +-0.001558) (win, win, loss,
non-inferior); PD -3,996, -3,917, -10,883, -6,558 (-0.0049 / -0.0048 / -0.0133
/ -0.0080 per board), a loss 4/4; pooled +2,082 / -25,354. `h6` fired 5,857 /
3,559 / 7,403 / 5,100 (21,919): plain +1,519 (+0.001854 +-0.001585), +301
(+0.000367 +-0.001442), -7,847 (-0.009579 +-0.002087), -1,714 (-0.002092
+-0.001812) (win, non-inferior, loss, loss); PD -7,977, -7,816, -17,825,
-11,180, a loss 4/4; pooled -7,741 / -44,798. Step `h7 - h8` (9,220 boards):
plain -427 (-0.000521 +-0.001015), -725 (-0.000885 +-0.000904), -4,918
(-0.006003 +-0.001358), -2,369 (-0.002892 +-0.001186) (non-inferior,
non-inferior, loss, loss); PD a loss 4/4; pooled -8,439 / -23,558. For step
`h6 - h7` (6,347 boards): plain -1,492, -1,829, -4,308, -2,432 (loss 4/4); PD
a loss 4/4; pooled -10,061 / -19,780. Under the pre-registered rule (propose
an arm that wins plain in all four cells; among several, the widest whose step
over the narrower is not a plain loss in any cell; against BBA a PD loss is
recorded and is no veto), only `h8` wins plain 4/4 and `Some(8)` is proposed
to jdh8. The ew PD loss is recorded (not a veto). The flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`. `h7` and `h6` stay unshipped: the
eighth trump is the gate.

**Where `h8` wins and loses.** Read-first check (`h8 - base`): 6,954 of 6,955
divergent boards part at `h8`'s four- or five-level suit bid over their live
undoubled `4♥` or `4♠` where `base` doubles; the 1 other parts a round later.
Breakdowns (plain / PD in IMPs) by our level: four (`4♠` over `4♥`) 871 boards
+3,478 / +2,471 (+3.99 / +2.84 per board); five 6,083 +6,996 / -4,327 (+1.15 /
-0.71). By their suit: `4♥` 1,543 +5,789 / +3,703; `4♠` 5,411 +4,685 / -5,559.
By bidder's own length in our suit: 2 or fewer 114 -62 / -245; three 819
+1,082 / -183; four 3,425 +5,079 / -874; five 1,287 +1,946 / -575; six 1,076
+2,060 / +13; seven or more 233 +369 / +8 (positive on plain at every length
from three up). By bidder's length in their suit: void 421 +1,721 / +1,040;
singleton 1,822 +5,240 / +2,162; doubleton 2,749 +4,554 / -882; three 1,490
+423 / -2,108; four or more 472 -1,464 / -2,068; so with at most two of their
suit, 4,992 boards +11,515 / +2,320, vs 1,962 boards -1,041 / -4,176 with
three or more. By who named our suit: partner only 1,725 +5,329 / +2,632;
bidder only 1,091 +2,180 / +232; nobody 419 +1,585 / +1,107; both 3,719 +1,380
/ -5,827. By who bought the contract (`h8` arm): BBA bid on to five of their
major and was doubled on 1,494 boards (`5♠x` 890, `5♥x` 604) for +11,534 /
+10,307 (about +7.7 plain per board), which is the whole gain; we played
undoubled on 2,588 (+2,042 / -2,958) and doubled on 2,858 (-3,213 / -9,309;
five-level doubled 2,654, -3,049 / -8,793); other 14. The ew cell is thin
because they are vulnerable and we are not, so the double given up is worth
the most there. On the `h7 - h8` step, `h7` and `h6` lose because five-level
bids are 8,042 boards -10,869 / -24,455, and we buy five-level doubled on
3,377 for -13,848 / -19,717; four-level bids (`4♠` over `4♥`) still gain
(1,099 boards +2,575 / +1,018). Post hoc lead, unmeasured and not queued: a
proposed gate on length in their suit (at most a doubleton).

**Flipped (2026-12-14, jdh8).** Adopted the proposal of the read above:
`decision.instinct.high_level_double_fit` on `InstinctProfile` now defaults to
`Some(8)` (was `None`). A ladder hand holding the high-level double's count
now bids our suit over their live undoubled `4♥` or `4♠` on eight known
combined trumps at the four level (`4♠` over `4♥`) and nine at the five level,
where it doubled; with fewer it still doubles. Their five-level bids and four
of a minor are unchanged; natural, no alert, no weight change. On pueue
`high-level-double-fit` (`scripts/ab-high-level-double-fit.sh`, ladder vs BBA,
819,200 boards/arm/cell, read 2026-12-14, commit `eaad613e`), `h8` won plain
DD 4/4 (+0.0041 / +0.0035 / +0.0015 / +0.0037 IMPs/board at none / ns / ew /
both over 6,955 divergent boards; `h7` and `h6` lost), with PD +0.0003 /
+0.0001 / -0.0023 / -0.0003 (the ew loss is a recorded trade-off of this flip
and no veto against BBA). `bba-gen --ns-high-level-double-fit CARDS` now
overrides only when given; new `--ns-no-high-level-double-fit` sets `None` and
is spelled on the `base` arm of `scripts/ab-high-level-double-fit.sh` so a
rerun measures the same pairs; test
`high_level_double_fit_bids_the_fit_on_the_doubles_count` asserts the new
default and builds its off arm explicitly. `american_instinct()` moves by
design; `american()` may move where the ladder floors it. Guard queued as
pueue `smoke-high-level-double-fit` (`scripts/smoke-identity.sh eaad613e
ab-results/smoke-high-level-double-fit 400000 default`), read owed; `MOVED`
owes an `american()` pair (`scripts/ab-default-flip-american.sh ...
--ns-no-high-level-double-fit`).

**Identity read (2026-12-14): `american()` moved.** Guard pueue 0
`smoke-high-level-double-fit` (`scripts/smoke-identity.sh eaad613e
ab-results/smoke-high-level-double-fit 400000 default`) compared candidate
`39548874` (unsigned twin of `01ac423b`,
`decision.instinct.high_level_double_fit` default `Some(8)`) against control
`eaad613e` on seed 1 (`american()` in self-play) and returned `MOVED` on 11 of
400,000 auctions (0.003%; exit 1, so pueue shows `Failed` for the verdict, not
a crash). All 11 follow our `1NT` opening, their two-level overcall, and a
jump to their major game: the notrump opener, after responder's three-level
(or once two-level) call, bids a suit over their `4♥` or `4♠` where control
doubled. The suit bid reads as the one responder's transfer or cue showed (not
traced), the eight known trumps being opener's support for it; this is
the contested-1NT lane where the ladder floors `american()`, which the ladder
A/B (contested against BBA, ladder arm) did not isolate. By the new call: `5♥`
over `4♠` 6 (e.g. `1NT (2♠) 3♦ (4♠) 5♥`, control `X`; one raised to `6♥` by
responder; one where control's double was pulled to `5♥` by responder anyway,
`1NT (2♦) 3♦ (4♠) X - 5♥`, so the contract is the same from the other hand);
`5♣` over `4♥` 3 (`1NT (2♥) 3♠ (4♥) 5♣`); `4♠` over `4♥` 2
(`1NT (2♥) 3♥ (4♥) 4♠`). The final contract changes on 10 of the 11. Owed
under the project rule and queued: the plain-DD non-inferiority pair on
`american()` against BBA, pueue `high-level-double-fit-american`
(`scripts/ab-default-flip-american.sh
ab-results/high-level-double-fit-american --ns-no-high-level-double-fit`),
four cells, 1,638,400 boards per arm per cell, fresh seed; `flip` holds the
old default (`None`), so the flip reads as `base` minus `flip`. At 11 in
400,000 expect a few dozen fired boards a cell: the pair can show
non-inferiority (so few boards cannot move a cell by delta = 0.002 IMPs/board)
but is unlikely to show a win. The default stays `Some(8)` meanwhile.

**`american()` pair read (2026-12-14): non-inferior 4/4 on 13 boards, no
win.** Pueue 0 `high-level-double-fit-american`
(`scripts/ab-default-flip-american.sh
ab-results/high-level-double-fit-american --ns-no-high-level-double-fit`),
`american()` (the shipped system, net floor) against BBA, four vulnerability
cells, 1,638,400 boards per arm per cell, `SEED_BASE=1797182950875456448`,
snapshot `267d3b2b` (unsigned twin of `9e12a664`). The `flip` arm holds the
old default (`None`), so the flip
(`decision.instinct.high_level_double_fit = Some(8)`, `01ac423b`) reads as
base minus flip. Across none / ns / ew / both, fired boards are 5 / 2 / 4 / 2
(13 boards of 6,553,600; 5 deals, because the cells share the seed); base
minus flip total IMPs (IMPs/board ± 95%) are plain DD +0 (+0.000000 ±
0.000026) / +16 (+0.000010 ± 0.000014) / +7 (+0.000004 ± 0.000028) / +14
(+0.000009 ± 0.000013), pooled +37; PD (perfect defense) -9 (-0.000005 ±
0.000024) / +4 (+0.000002 ± 0.000008) / +0 (± 0.000025) / +4 (+0.000002 ±
0.000005), pooled -1. Against delta = 0.002 IMPs/board: plain non-inferior
4/4, PD non-inferior 4/4, no cell void; no plain win and no PD win in any
cell. By the letter of the runner's pre-registered rule this is the "anything
else" branch (the flip branches need a plain win 4/4, or plain
non-inferiority 4/4 with a PD win 4/4). The identity note predicted
non-inferiority at best and expected a few dozen fired boards a cell; there
were 2 to 5. Whether `Some(8)` stays or reverts to `None` was jdh8's decision:
he kept it on 2026-12-14 as a recorded trade-off. Precedent: the `high_level_double` pair
on 2026-12-12 landed in the same branch (thin flat `american()` pair, 4/4
plain win on the ladder arm) and jdh8 kept that flip as a recorded trade-off;
here the ladder arm's A/B was a plain win 4/4 with a PD loss at ew. Every one
of the 13 boards parts at the call the knob governs: the notrump opener bids
a suit over their `4♥` / `4♠` (base) where flip doubles, after responder's
two- or three-level call. By our opening: 11 after our `1NT` (4 deals; three
with their `2♣` overcall, one `1NT - 3♥ (4♥) 5♣` with none) and 2 (1 deal)
after `2NT - 3♥ (4♥) 4♠`, a position the smoke identity (all eleven after
`1NT` and an overcall) did not show. By their bid, plain / PD pooled: over
`4♠` 4 boards (one deal, `1NT (2♣) 2♦ (4♠) 5♦`, fired in all four cells)
+39 / +25; over `4♥` 9 boards -2 / -26. By our level: a five-level bid 11
boards (`5♦` 9, `5♣` 2) +66 / +30; `4♠` over `4♥` after `2NT` 2 boards
-29 / -31 (opener `AKQ.AJ983.KQ.Q98` bids responder's transfer suit holding
five of their hearts; the double takes `4♥` down more than `4♠` scores). By
who bought it: we played `5♦` doubled on 6 boards +60 / +33 (their game
makes, the save is cheap); we played undoubled on 6 boards -27 / -34; BBA bid
on to `5♠` doubled on 1 board +4 / +0. The 13 boards are too thin to read any
class; the `2NT` deal's loss is in line with the length-in-their-suit lead
already being measured by pueue `high-level-double-fit-length` (gate
`high_level_double_fit_their_length`) on the ladder arm.

**Follow-up authored (2026-12-14, default off): the length gate.**
`InstinctProfile`'s `decision.instinct.high_level_double_fit_their_length:
Option<u8>` defaults to `None` (no gate), leaving the ladder and `american()`
byte-identical until set. At `Some(n)`, `high_level_double_fit`'s lowered
trump count (fit bid over live undoubled `4♥`/`4♠` on the high-level double's
count) requires at most `n` cards in their major; longer holdings keep plain
`game_level_fit`, doubling as before the 2026-12-14 flip, because length in
their suit is defence wasted in our contract. This post hoc lead (`h8` minus
`base` above: <=2 cards 4,992 boards, +11,515 plain/+2,320 PD IMPs; 3: 1,490,
+423/-2,108; >=4: 472, -1,464/-2,068) needs a fresh seed since those boards
suggested it. CLI: `bba-gen --ns-high-level-double-fit-their-length CARDS` (no
web toggle); `high_level_double_fit_bids_the_fit_on_the_doubles_count` adds
gate cases (after `1♠ (4♥)`, `Q3.K94.AJ84.KT53` with `high_level_double_fit =
Some(7)` bids `4♠` at `Some(3)` and doubles at `Some(2)`).
`scripts/ab-high-level-double-fit-length.sh` (queued as pueue
`high-level-double-fit-length`) runs ladder (`--our-floor american-instinct`)
vs BBA: four cells, 819,200 boards/arm/cell, one fresh seed, arms
`base`/`t3`/`t2` (no gate/3/2), each vs `base` plus `t2 - t3`. Pre-registered
runner-header rules (delta 0.002 IMPs/board, plain DD verdict, PD guard)
propose a 4/4 plain winner as default (`t2` if both win unless `t2 - t3` loses
plain in a cell); otherwise any plain loss or 4/4 plain non-inferiority leaves
`None`, and a non-inferior arm winning ew PD and losing PD nowhere is reported
to jdh8 as an option (retiring the flip's recorded ew PD trade-off).
Optimistic same-board predictions: `t3` ~+0.0004 plain/+0.0006 PD IMPs/board,
`t2` ~+0.0003/+0.0013; a 4/4 plain win is unlikely at this size. Read below.

**Length gate read (2026-12-14): stays `None`; `t3` is
an option for jdh8.** Pueue 1 `high-level-double-fit-length`
(`scripts/ab-high-level-double-fit-length.sh`, snapshot `1d92163f`, knob
`2b24bb2f`, `SEED_BASE=1797196894454772878`) ran `american_instinct()`
against BBA across none/ns/ew/both at 819,200 boards/arm/cell
(delta 0.002 IMPs/board; plain DD verdict, PD guard), testing
`decision.instinct.high_level_double_fit_their_length` at `t3` (`Some(3)`)
and `t2` (`Some(2)`) vs `base` (`None`). Neither arm wins plain 4/4, so no
default is proposed. Against `base`, `t3` fires 443 times (115/81/145/102):
plain -3/-54/+319/+67 (pooled +329; ew +0.000389 ± 0.000288; non-inferior
4/4, ew win) and PD +177/+84/+492/+250 (pooled +1,003; ew +0.000601 ±
0.000289 and both +0.000305 ± 0.000249 wins, non-inferior elsewhere,
no loss); by rule an option for jdh8, though +0.0006 ew PD returns about a
quarter of `h8`'s -0.0023 trade-off, shrinking rather than retiring it. `t2`
fires 2,033 times (524/352/660/497): plain -637/-532/+450/-599 (pooled
-1,318; none/ns/both losses: -0.000778 ± 0.000487, -0.000649 ± 0.000446,
-0.000731 ± 0.000559) and PD +213/+171/+1,273/+275 (pooled +1,932; ew win
+0.001554 ± 0.000600, non-inferior elsewhere), staying `None`; `t2` minus
`t3` (1,590 three-card boards) scores -1,647 plain (-634/-478/+131/-666,
losing none/ns/both) and +929 PD (ew win). Read-first check is clean: all 443
`t3` and 2,033 `t2` divergences part at `base`'s four- or five-level suit
bid over live undoubled `4♥`/`4♠` where the arm calls `X` exceeding
its limit in their major. Pooled breakdowns (boards, plain/PD IMPs):
`t3` gains at the five-level (383, +315/+953 vs `4♠` over `4♥` 60,
+14/+50), over `4♠` (367, +231/+850 vs `4♥` 76, +98/+153), with 5+
of theirs (4: 395, -23/+613; 5: 44, +316/+354; 6: 4, +36/+36), and ≤3 of
ours (106, +465/+614; 4: 233, -89/+319; 5: 82, +38/+120; 6: 22, -85/-50);
`t2` loses at both levels (five-level 1,804, -468/+2,573; four-level 229,
-850/-641) and suits (`4♠` 1,650, -170/+2,662; `4♥` 383, -1,148/-730). By
`base` outcome, `t3` is +224/+775 doubled (228), +444/+594 undoubled (172),
-339/-366 when BBA bids on (43); `t2` is +1,039/+3,126 (981), +552/+1,494
(684), -2,909/-2,688 (368). As the runner header predicted, on three of
theirs `base`'s bid pushes BBA on, mostly to five of its major doubled,
a level higher on the same tricks than `t2`'s doubled four; that -2,909
plain loss outweighs +1,591 on the 1,665 boards we buy. On a fresh seed
the three-card post hoc lead (+423/-2,108) flipped sign on both scorers
(-1,647/+929), while 4+ matched direction at smaller size (-1,464/-2,068
predicted bidding vs +329/+1,003 `X`). Setting `Some(3)` is left to jdh8
(a default flip owing `scripts/smoke-identity.sh ... default`); until then
it stays `None`.

**Option declined (jdh8, 2026-12-14).** `Some(3)` is not set: it is no plain
win, and the gain is about 0.0001 IMPs/board for a second knob on one rule.
`high_level_double_fit_their_length` stays `None`, an opt-in knob.

**Not authored.** The bid over their four of a minor (218 boards, +774 /
+370; `game_level_fit` does not treat four of a minor as a game), over their
five-level bid (100, +206 / +97), and the net's pass where the ladder doubles
(1,201, +523 / +203).

## The double of their four-major opening: traced and authored (2026-12-24)

Over their four-major opening in the direct seat (`P* (4♥) ?` or
`P* (4♠) ?`), the ladder's takeout doubles stop at the three level, and
`high_level_double` (default 19) counts our HCP plus the HCP floor partner
has shown, which is nothing yet, so the ladder doubles only on 19 HCP of its
own. Picked off the seventeenth worklist's "left untraced" list, authored,
and queued after jdh8 asked on 2026-12-24 to queue new tasks.

### Anchor trace (`1a11529b`)

Snapshot `ab-results/anchor/2026-12-23-d19fad2b` (the seventeenth anchor,
`1a11529b`; the directory carries the unsigned twin `d19fad2b`), 204,800
boards a cell in cells none and both (409,600 in all), is read in net minus
ladder IMPs (plain / PD) on contract-divergent boards charged to the first
divergent call. Where the net doubles and the ladder passes: 76 boards,
+370 / +57 (none 48, +223 / +27; both 28, +147 / +30), all on 13 to 18 HCP.

- By opening: `(4♠)` 37 boards, +209 / +18; `(4♥)` 39, +161 / +39.
- By HCP: 13 or 14 HCP 17 boards, +94 / +17; 15 or more 59, +276 / +40.
- Length in their suit: at most two cards 58 boards, +272 / +92; three or
  more 18, +98 / -35.
- Partner's action: the net's partner passes the double out on 56 boards
  (+258 / +0) and bids on 20 (+112 / +57). A plain gain with PD flat is what
  a penalty double looks like; against BBA the plain figure is the verdict.
- Not authored (same worklist): the direct double of their three-level
  openings on 12 to 14 HCP, `(3♥) X` 85 boards (+187 / -123), `(3♠) X` 76
  (+125 / -271), `(3♦) X` 64 (+166 / +70), `(3♣) X` 69 (+39 / -123);
  `three_level_double_floor = Some(15)` was measured and shipped against
  exactly these, and the major-suit ones lose PD.

### Knob authored

Added to `InstinctProfile`:
`decision.instinct.four_major_opening_double: Option<u8>`, default `None` and
byte-identical while off. `Some(n)` doubles `P* (4♥)` or `P* (4♠)` in the
direct seat on `n` HCP, whatever the shape. Partner leaves it in: the
ladder's advance of a double stops at the three level. Rule weight 85, the
penalty double's. Their four of a minor, the pass-out seat, and a four-level
overcall of our opening are left alone. Example: `K4.J872.AK87.KQ3` (16 HCP)
passes `(4♠)` on the ladder and doubles under `Some(15)`. It is a ladder rule
with no reading change, so the net arm (`american()`) never runs it and
cannot move.

- CLI: `bba-gen --ns-four-major-opening-double <HCP>`.
- Test: `four_major_opening_double_doubles_on_points`.

### A/B `four-major-opening-double` (queued 2026-12-24)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-four-major-opening-double.sh` (results in
`ab-results/four-major-opening-double`); read 2026-12-25, in the next
section. Ladder vs BBA (`--our-floor american-instinct` on every arm), one
fresh seed, 1,638,400 boards per arm per cell, four cells (none, ns, ew,
both), arms `base`, `d15` (`Some(15)`), and `d13` (`Some(13)`), with the step
`d13 - d15` read as the 13 and 14 HCP doubles. Plain DD is the verdict and PD
the guard, delta 0.002 IMPs/board, a scorer's verdict is its worst cell;
against BBA a PD loss is recorded and is no veto.

Upper-bound prediction from the trace (the net picks its hands and plays its
own continuations; the knob acts on every hand of the class): `d15`
+0.0007 / +0.0001 IMPs/board, step `d13 - d15` +0.0002 / +0.0000; plain
half-width about 0.0003.

Pre-registered decision rule (in the runner's header, the agent's proposal;
jdh8 may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- `d13` wins plain 4/4 and the step `d13 - d15` loses plain in no cell:
  `Some(13)` is proposed.
- Otherwise `d15` wins plain 4/4: `Some(15)` is proposed.
- A win only where we are vulnerable or only where we are not: a
  vulnerability split is offered as a follow-up and the knob stays `None`.
- Otherwise the knob stays `None`, a recorded opt-in, and a plain loss in
  any cell owes a trace of the worst boards by class first.

### Read (2026-12-25): `d15` wins plain 4/4; `Some(15)` is proposed

**Setup.** Pueue 34 `four-major-opening-double`, queue snapshot `d193998a`
(the unsigned twin of authoring commit `3f48f274`), runner
`scripts/ab-four-major-opening-double.sh`, `SEED_BASE=1798146941827930159`.
Ladder (`american_instinct()`) vs BBA; 1,638,400 boards per arm per cell
across four cells; 5.1 hours. Arms: `base` (knob `None`), `d15`
(`four_major_opening_double = Some(15)`), `d13` (`Some(13)`). The step
`d13 - d15` is the 13 and 14 HCP doubles.

**Read-first check.** Held with no exception. All 1,843 (`d15`) and 3,460
(`d13`) divergent rows part where the arm doubles and `base` passes, directly
over `P* (4♥)` or `P* (4♠)`. The arm fires about half as often in the two
cells where we are vulnerable (316 and 323 against 601 and 603) because BBA
opens four of a major less often there: of the 601 deals that part at none,
600 also part at ew, but only 287 at ns. On a deal checked, BBA opened `3♠`
at ns where it opened `4♠` at none.

**Results.** IMPs/board with half-widths. Pairs written `a / b` are
plain / PD.

| Pair | Cell | Fired | Plain | PD | IMPs (plain / PD) | Verdicts (plain / PD) |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| d15 - base | none | 601 | +0.0008 +-0.0002 | -0.0000 +-0.0000 | +1,319 / -54 | win / non-inferior |
| d15 - base | ns | 316 | +0.0001 +-0.0001 | -0.0001 +-0.0000 | +221 / -104 | win / loss |
| d15 - base | ew | 603 | +0.0013 +-0.0002 | +0.0000 +-0.0001 | +2,066 / +77 | win / non-inferior |
| d15 - base | both | 323 | +0.0003 +-0.0002 | -0.0000 +-0.0000 | +536 / -74 | win / loss |
| d13 - base | none | 1,138 | +0.0010 +-0.0002 | -0.0000 +-0.0001 | +1,613 / -79 | win / non-inferior |
| d13 - base | ns | 586 | +0.0001 +-0.0002 | -0.0001 +-0.0001 | +226 / -150 | non-inferior / loss |
| d13 - base | ew | 1,142 | +0.0017 +-0.0003 | +0.0001 +-0.0001 | +2,734 / +91 | win / non-inferior |
| d13 - base | both | 594 | +0.0004 +-0.0002 | -0.0001 +-0.0001 | +701 / -123 | win / loss |
| d13 - d15 | none | 537 | +0.0002 +-0.0002 | -0.0000 +-0.0000 | +294 / -25 | win / non-inferior |
| d13 - d15 | ns | 270 | +0.0000 +-0.0001 | -0.0000 +-0.0000 | +5 / -46 | non-inferior / non-inferior |
| d13 - d15 | ew | 539 | +0.0004 +-0.0002 | +0.0000 +-0.0001 | +668 / +14 | win / non-inferior |
| d13 - d15 | both | 271 | +0.0001 +-0.0001 | -0.0000 +-0.0000 | +165 / -49 | non-inferior / non-inferior |

Pooled by deal over four cells (6,553,600 boards; a deal index is shared
across cells, half-widths from per-deal sums):

| Pair | Fired (deals) | Plain | PD | IMPs (plain / PD) |
| --- | ---: | ---: | ---: | ---: |
| d15 - base | 1,843 (633) | +0.00063 +-0.00015 | -0.00002 +-0.00004 | +4,142 +-974 / -155 +-253 |
| d13 - base | 3,460 (1,187) | +0.00080 +-0.00021 | -0.00004 +-0.00005 | +5,274 +-1,346 / -261 +-341 |
| d13 - d15 | 1,617 (554) | +0.00017 +-0.00014 | -0.00002 +-0.00003 | +1,132 +-929 / -106 +-229 |

The run landed on the upper-bound prediction (`d15` +0.0007 / +0.0001, step
+0.0002 / +0.0000; observed pooled `d15` +0.0006 / -0.0000, step +0.0002 /
-0.0000). A plain gain with PD flat is what a penalty double looks like, as
the runner's header said beforehand. The PD loss verdicts for `d15` at ns and
both are intervals just below zero at -0.00006 and -0.00005 IMPs/board (-104
and -74 IMPs); against BBA a PD loss is recorded and is no veto.

**Breakdown, `d15 - base`.** Four cells pooled (1,843 boards); IMPs are plain
/ PD. "Their suit" and "Other major" are our lengths in those suits (5+ means
five or more). "Passes before" is the count before their opening (0 = they
dealt and we are in second seat). "Down" and "made" are double dummy.

| Slice | Bucket | Boards | IMPs (plain / PD) | Per board (plain / PD) |
| --- | --- | ---: | ---: | ---: |
| Suit | `4♠` | 968 | +2,629 / -6 | +2.72 / -0.01 |
| Suit | `4♥` | 875 | +1,513 / -149 | +1.73 / -0.17 |
| HCP | 15-16 | 1,165 | +2,095 / -217 | +1.80 / -0.19 |
| HCP | 17-18 | 678 | +2,047 / +62 | +3.02 / +0.09 |
| Their suit | 0-1 | 634 | +842 / -137 | +1.33 / -0.22 |
| Their suit | 2 | 765 | +1,582 / -114 | +2.07 / -0.15 |
| Their suit | 3+ | 444 | +1,718 / +96 | +3.87 / +0.22 |
| Other major | 0-1 | 121 | +370 / +34 | +3.06 / +0.28 |
| Other major | 2 | 291 | +552 / +4 | +1.90 / +0.01 |
| Other major | 3 | 521 | +1,104 / -118 | +2.12 / -0.23 |
| Other major | 4 | 545 | +1,433 / -25 | +2.63 / -0.05 |
| Other major | 5+ | 365 | +683 / -50 | +1.87 / -0.14 |
| Ending | Passed out, down | 1,292 | +7,469 / +252 | +5.78 / +0.20 |
| Ending | Passed out, made | 526 | -3,141 / -418 | -5.97 / -0.79 |
| Ending | Passed out, tie | 3 | +0 / +0 | +0.00 / +0.00 |
| Ending | More calls, still their four of the major | 22 | -186 / +11 | -8.45 / +0.50 |
| Passes before | 0 | 955 | +2,640 / -108 | +2.76 / -0.11 |
| Passes before | 1 | 569 | +860 / -53 | +1.51 / -0.09 |
| Passes before | 2 | 319 | +642 / +6 | +2.01 / +0.02 |

Every HCP band, every length bucket, and both suits are positive on plain in
the pooled table. The gain grows with our length in their suit (3+ cards
+3.87 IMPs/board against +1.33 with a singleton or void), as a penalty double
should. The double was passed out on all but 22 boards; they never ran to
another contract and we never ended as declarer. Per-cell plain exceptions
are both at ns: `(4♥)` is flat (+0 on 164 boards), and two cards in the other
major is negative (-13 on 49 boards).

**Breakdown, step `d13 - d15`.** Four cells pooled (13-14 HCP, 1,617 boards;
+1,132 / -106 IMPs, +0.70 / -0.07 per board).

| Slice | Bucket | Boards | IMPs (plain / PD) | Per board (plain / PD) |
| --- | --- | ---: | ---: | ---: |
| Suit | `4♠` | 925 | +997 / -34 | +1.08 / -0.04 |
| Suit | `4♥` | 692 | +135 / -72 | +0.20 / -0.10 |
| Their suit | 0-1 | 613 | -284 / -85 | -0.46 / -0.14 |
| Their suit | 2 | 635 | +239 / -1 | +0.38 / -0.00 |
| Their suit | 3+ | 369 | +1,177 / -20 | +3.19 / -0.05 |
| Other major | 0-1 | 90 | +157 / +62 | +1.74 / +0.69 |
| Other major | 2 | 250 | +277 / +24 | +1.11 / +0.10 |
| Other major | 3 | 449 | +148 / -170 | +0.33 / -0.38 |
| Other major | 4 | 470 | +290 / -34 | +0.62 / -0.07 |
| Other major | 5+ | 358 | +260 / +12 | +0.73 / +0.03 |
| Ending | Passed out, down | 976 | +5,335 / +174 | +5.47 / +0.18 |
| Ending | Passed out, made | 586 | -3,660 / -284 | -6.25 / -0.48 |
| Ending | More calls, still their four of the major | 55 | -543 / +4 | -9.87 / +0.07 |
| Passes before | 0 | 877 | +1,425 / +37 | +1.62 / +0.04 |
| Passes before | 1 | 570 | -458 / -108 | -0.80 / -0.19 |
| Passes before | 2 | 170 | +165 / -35 | +0.97 / -0.21 |

In the step, short hands lose (0-1 cards in their suit -284 on 613 boards,
negative at none -46, ns -162, and both -128, positive only at ew +52 on 195)
and the gain is all three-plus cards (+1,177 on 369 boards, positive in all
four cells). One pass before their opening loses in all four cells (-458 /
-108). Other per-cell plain sign flips are all at ns: `(4♥)` (-52 on 118),
0-1 cards in the other major (-10 on 13), 3 cards in the other major (-33 on
71), and 2 passes before their opening (-14 on 36).

**Verdict.** Pre-registered rule, second branch. `d13` does not win plain 4/4
(non-inferior at ns: +0.00014 +-0.0002), so the first branch fails; `d15`
wins plain 4/4, so `Some(15)` is proposed to jdh8. PD is non-inferior at none
and ew and a hair below zero at ns and both, recorded. The flip is jdh8's and
owes `scripts/smoke-identity.sh ... default`; the rule is a ladder rule with
no reading change, so `american()` is expected IDENTICAL. Not measured and
offered only as a note: a 13 HCP floor with three or more cards in their suit
(post-hoc slice of the step, +1,177 / -20 on 369 boards).

### The double of their four-major opening, flipped 2026-12-26

On 2026-12-26 jdh8 ("All decisions as suggested") set
`decision.instinct.four_major_opening_double` to `Some(15)` (was `None`;
`None` restores the old behavior, and in `bba-gen`,
`--ns-four-major-opening-double 0` now turns it off). In the direct seat over
`P* (4♥)` or `P* (4♠)` the ladder doubles on 15 HCP, whatever the shape;
before, only `high_level_double`'s 19 HCP doubled. Partner leaves it in. The
four-level overcall (`four_level_overcall`, default 10 points) keeps its
place: `AKJ6532.J.A7.Q42` still bids `4♠` over `(4♥)`. Example:
`K4.J872.AK87.KQ3` (16 HCP) doubles `(4♠)`; their four of a minor, the
pass-out seat and a four-level overcall of our opening are unchanged.

Measured on `american_instinct()` against BBA (1,638,400 boards a cell, four
cells) in A/B `four-major-opening-double`, passed under the pre-registered
rule's second branch (`Some(13)` was only non-inferior at ns): plain
+0.00081 / +0.00013 / +0.00126 / +0.00033 at none / ns / ew / both (win 4/4),
PD -0.00003 / -0.00006 / +0.00005 / -0.00005 (non-inferior at none and ew, a
tool loss at ns and both by that hair, recorded, no veto against BBA); pooled
by deal +4,142 +-974 / -155 +-253 IMPs (plain / PD) on 1,843 boards. No
trade-off is recorded beyond the PD note.

The ladder arms (`american_instinct()`, `strawberry_instinct()`) move by
design. `american()` is expected not to move: the rule is a ladder rule,
changes no reading, and turns on no give-back. Earlier flips with the same
expectation did move, so identity run `smoke-ladder-double-flips`
(`scripts/smoke-identity.sh` with `default`, 400,000 boards, seed 1, control
the commit before the flip, shared with the reopening-double flip made in the
same commit) was read 2026-12-26: `american()` IDENTICAL on 400,000 boards (pueue 43,
control `7ff2d32b`), so no `american()` pair is owed.
The next BBA anchor carries the flip.

## Opener's game facing the cue raise: traced and authored (2026-12-26)

In `1♠ (2♣) 3♣ (4♣) ?`, and the same over their Michaels cue-bid
(`1♠ (2♠) 3♥ (4♥) ?`) and their unusual notrump (`1♥ (2NT) 3♣ (4♣) ?`), we
opened one of a major, partner's cue showed the fit and invitational values,
and RHO bid at the four level. Partner's shown values are most of the
combined count that the penalty double of a four-level bid asks for
(`high_level_double`, 19 between our hand and what partner has shown), so
opener doubles a minimum opening on a nine-card fit where the net bids four
of the major. Traced off the nineteenth worklist, authored, and queued on
2026-12-26 after jdh8 asked to queue more work.

### Anchor trace (`4b21316e`)

Snapshot `ab-results/anchor/2026-12-25-d2bd5801` (the nineteenth anchor,
`4b21316e`; the directory carries the unsigned twin `d2bd5801`), 204,800
boards a cell in cells none and both (409,600 in all), is read in net minus
ladder IMPs (plain / PD) on contract-divergent boards charged to the first
divergent call. Every divergent board was classed by the roles in the
auction (who opened, what the actor and partner had done, the kind and level
of the call, RHO's last call), then by the auction with suits renamed. Where
the net bids four of the major and the ladder doubles: 98 boards,
+493 / +360 (none 44, +175 / +121; both 54, +318 / +239). Positive in every
HCP class:

- 10 HCP: 7 boards, +22 / +17.
- 11 HCP: 33 boards, +117 / +73.
- 12 HCP: 16 boards, +84 / +63.
- 13 HCP: 21 boards, +142 / +93.
- 14 HCP: 14 boards, +94 / +81.
- 15 to 17 HCP: 7 boards, +34 / +33.

### Knob authored

Authored `decision.instinct.cue_raise_game_over_four: bool`, default `false`
and byte-identical
(identity run `smoke-four-opt-in-knobs`, read 2026-12-27: IDENTICAL on `american()` and on the ladder, 400,000 boards each, control `01de4cb5`).
`true` bids four of the major we opened at the one level
over RHO's four-level suit bid when partner's only call is a bid in another
strain that shows three or more cards in the major (read off partner's
inferred length, so a natural new suit does not qualify). Rule weight 118,
the raise knobs', above the penalty double (85). A simple raise
(`1♠ (2♥) 2♠ (4♥)`), a natural new suit (`1♠ (2♥) 3♣ (4♥)`), and RHO's
three-level bid are left alone. Examples: `KQJ53.A8632.652.` over
`1♠ (2♣) 3♣ (4♣)`, `AK843.4.T752.AQJ` over `1♠ (2♠) 3♥ (4♥)`, and
`A975.KQ9752.97.K` over `1♥ (2NT) 3♣ (4♣)`. Each doubles on the ladder and
bids the game with the knob on. It is a ladder rule with no reading change,
so the net arm (`american()`) never runs it and cannot move.

- CLI: `bba-gen --ns-cue-raise-game-over-four`.
- Test: `cue_raise_game_over_four_bids_the_major`.

### A/B `cue-raise-game-over-four` (queued 2026-12-26, read below)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-cue-raise-game-over-four.sh` (results in
`ab-results/cue-raise-game-over-four`). Ladder vs BBA
(`--our-floor american-instinct` on every arm), one fresh seed, 1,638,400
boards per arm per cell, four cells (none, ns, ew, both), arms `base` and
`game` (the knob `true`). Plain DD is the verdict and PD the guard, delta
0.002 IMPs/board, a scorer's verdict is its worst cell; against BBA a PD
loss is recorded and is no veto.

Prediction from the trace (the knob bids on every hand in the auction, so
the trace is close to the arm): `game` +0.0012 / +0.0009 IMPs/board, more at
both than at none; plain half-width about 0.0003.

Pre-registered decision rule (in the runner's header, the agent's proposal;
jdh8 may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- `game` wins plain 4/4: `true` is proposed.
- A win only where we are vulnerable or only where we are not: a
  vulnerability split is offered as a follow-up and the knob stays `false`.
- Otherwise the knob stays `false`, a recorded opt-in, and a plain loss in
  any cell owes a trace of the worst boards by class first.

### A/B `cue-raise-game-over-four` read 2026-12-27: a plain win 4/4

pueue 53, ladder vs BBA, queue snapshot `01018e4c` (a freeze of the authoring
commit `47209931`), `SEED_BASE=1798281841307749574`, 1,638,400 boards per arm
per cell. Pair `game - base`, IMPs/board +- 95%.

| Cell | Fired | Plain DD | PD | Verdicts |
| --- | ---: | --- | --- | --- |
| none | 346 | +0.0010 +-0.0002 (+1,668 IMPs) | +0.0007 +-0.0002 (+1,202) | win / win |
| ns | 207 | +0.0010 +-0.0002 (+1,574) | +0.0006 +-0.0002 (+1,053) | win / win |
| ew | 515 | +0.0021 +-0.0003 (+3,381) | +0.0016 +-0.0002 (+2,676) | win / win |
| both | 394 | +0.0015 +-0.0002 (+2,460) | +0.0010 +-0.0002 (+1,685) | win / win |

Pooled by deal: 1,462 boards on 669 deals, +9,083 +-1,092 plain, +6,616 +-929
PD. The read-first check held: every divergent board parts at opener's second
call over RHO's four-level bid, with the arm bidding four of the major we
opened; base doubles on 1,410 (+8,799 / +6,439 plain / PD) and passes on 52
(+284 / +177).

Prediction was +0.0012 / +0.0009, more at both than at none. The run reads
+0.0010 / +0.0007 at none and +0.0015 / +0.0010 at both, and ew (we are not
vulnerable, they are) is the largest cell.

Four cells summed (boards, plain / PD IMPs), by their action: simple overcall
552 (+3,550 / +2,311), unusual `2NT` 567 (+3,437 / +2,538), Michaels 342
(+2,094 / +1,773), and one board after their double (+2 / -6); all three are
positive in every cell. By opener's HCP: 10-12, 824 (+4,367 / +2,903); 13-15,
560 (+4,208 / +3,243); 16+, 78 (+508 / +470). By opener's length in the major:
five, 876 (+5,167 / +3,762); six or more, 586 (+3,916 / +2,854). Spades 969
(+6,096 / +4,606); hearts 493 (+2,987 / +2,010).

Breakdown by how the arm's auction ended:

| Ending | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| They bid on, doubled (five level 1,026, `4♠` over `4♥` 2) | 1,028 | +6,677 | +4,910 |
| Four of the major, undoubled | 280 | +1,777 | +1,226 |
| We bid on, undoubled | 114 | +474 | +379 |
| We bid on, doubled | 18 | -23 | -36 |
| Four of the major, doubled | 11 | +111 | +32 |
| They bid six, undoubled | 11 | +67 | +105 |

On 70% of the boards BBA bids five over our four of the major and we double
there. On 825 of those 1,028 boards base's double ended the auction, so the
gain is their five-level contract doubled against their four-level contract
doubled; on 188 base's auction ended in our own four-level contract after the
double was pulled, and the arm's direct bid pushed them a level higher. By cell, "four of the major undoubled" is where the
vulnerable cells earn (ns 128 boards +1,169 / +844, both 80 boards
+442 / +296) and is flat at ew (28 boards, -4 / -44); "they bid five, doubled"
carries ew (437 boards, +3,262 / +2,606) and none (267, +1,346 / +964). The
only negative class is our own five-level bid doubled, 18 boards.

Verdict: the rule's first branch. `cue_raise_game_over_four = true` is
proposed to jdh8. The flip is his and owes `scripts/smoke-identity.sh` with
`default` (the rule is a ladder rule, so IDENTICAL is expected) and the next
re-anchor; the default stays `false` until then.

### Opener's game facing the cue raise, turned on 2026-12-27

On 2026-12-27 jdh8 ("Yes to both") set
`decision.instinct.cue_raise_game_over_four` to `true` (was `false`; `false`
restores the penalty double). In `bba-gen`, the new
`--ns-no-cue-raise-game-over-four` turns it back off, while
`--ns-cue-raise-game-over-four` is now a no-op kept for the A/B's runner,
whose `base` arm passes the new flag. The decision rests on the read above: a
plain and PD win in all four cells, pooled by deal +9,083 +-1,092 / +6,616
+-929 IMPs on 1,462 boards.

The rule is a ladder rule with no reading, so `american()` is expected
unchanged. Identity run `smoke-cue-raise-game-flip`
(`scripts/smoke-identity.sh` against the parent commit `12cd6faf`, 400,000
boards, seed 1, arm `default`; pueue 58) read 2026-12-27: IDENTICAL, so
`american()` does not move and owes no pair. The twenty-first re-anchor
(read 2026-12-28,
[worklists.md](worklists.md#the-twenty-first-worklist-4f8f485a-read-2026-12-28))
carries the flip: the game moved 44 / 54 ladder boards (+209 / +363 plain
IMPs at none / both).

## Game after our unusual 2NT: traced and authored (2026-12-28)

In `(1♦) 2NT - 3♥ - ?` holding `9.AQJT3.8.KQT985` (12 HCP, five hearts, six
clubs), our `2NT` overcall showed the two lowest unbid suits and partner took
a preference at the three level. The ladder passes the preference whatever
our strength; the net bids `4♥`. Traced on 2026-12-28 off the twenty-first
anchor while `one-level-defend-pass` (pueue 3) was running, because the
twenty-first worklist recorded "No new trace was made at this anchor"; jdh8
asked the session to work on the ML opt-out campaign, not for this lane
specifically. Authored as an opt-in knob and queued on 2026-12-28.

### Anchor trace (`4f8f485a`)

Snapshot `ab-results/anchor/2026-12-27-5e95bcf0/`, 204,800 boards a cell in
cells none and both (409,600 in all), is read in net minus ladder IMPs
(plain / PD) from `diff.floor.*.jsonl` on contract-divergent boards charged
to the first divergent call and classed by the roles in the auction (who
opened, what the actor and partner had done, the role of the suit bid, RHO's
last call). Where the net raises partner's three-level major to four and the
ladder passes: 49 boards, +211 / +217 (none 23, +74 / +80; both 26, +137 /
+137). Of the 49 boards, 48 hold exactly five cards in the major.

By HCP:

- 10 or 11 HCP: 1 board, +7 / +7.
- 12 or 13 HCP: 12 boards, +48 / +38.
- 14 or 15 HCP: 24 boards, +114 / +136.
- 16 or 17 HCP: 8 boards, +10 / +4.
- 18 or more HCP: 4 boards, +32 / +32.

By shape:

- 5-5 (patterns 5-5-3-0 and 5-5-2-1): 30 boards, +60 / +66.
- 6-5 and wilder: 19 boards, +151 / +151.

### Knob authored

Authored `decision.instinct.unusual_notrump_game_raise: Option<u8>`, default
`None` and byte-identical. `Some(n)` bids four of the major on `n` HCP when
they opened one of a suit, our `2NT` overcall is our only call, partner's
three of a major they have not bid is partner's only call, RHO passed, and
we hold five cards in that major and five in another suit (the two five-card
suits are what tell the unusual `2NT` from a natural one). Rule weight is
118, the raise knobs' weight. Partner's minor preference and any RHO bid
keep the old call. It is a ladder rule with no reading change; `american()`
runs the ladder only as the constructive floor, so it is expected not to
move, and identity run `smoke-ceiling-and-unusual-raise`
(`scripts/smoke-identity.sh`, both arms, 400,000 boards each, seed 1,
control `490f0d35`) read 2026-12-28 (pueue 4): IDENTICAL on both arms.

Not covered: the five-level raise of a minor preference, and any dependence
on how many cards partner's preference shows (it can be a doubleton).

- CLI: `bba-gen --ns-unusual-notrump-game-raise <HCP>` (`0` turns it off).
- Test: `unusual_notrump_game_raise_bids_four_of_the_major`.

### A/B `unusual-notrump-game-raise` (queued 2026-12-28)

Queued on 2026-12-28 through `scripts/queue-ab.sh` as pueue 6 with runner
`scripts/ab-unusual-notrump-game-raise.sh` (results in
`ab-results/unusual-notrump-game-raise`). Ladder vs BBA
(`--our-floor american-instinct` on every arm), one fresh seed, 1,638,400
boards per arm per cell, four cells (none, ns, ew, both), arms `base` (off),
`h14`, and `h12`, diffs `h14 - base`, `h12 - base`, and `h12 - h14`. Plain
DD is the verdict and PD the guard, delta 0.002 IMPs/board, a scorer's
verdict is its worst cell; against BBA a PD loss is recorded and is no veto.
Read 2026-12-29, below.

Prediction from the trace (upper bound): `h12` +0.0005 / +0.0005 IMPs/board,
the step `h12 - h14` +0.0001; plain half-width about 0.0001.

Pre-registered decision rule (in the runner's header, the agent's proposal;
jdh8 may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- `h12` wins plain 4/4 and the step `h12 - h14` loses plain in no cell:
  `Some(12)` is proposed.
- Otherwise, `h14` wins plain 4/4: `Some(14)` is proposed.
- Otherwise, the knob stays `None`, a recorded opt-in; a plain loss in any
  cell owes a trace of the worst boards by class first.

### A/B `unusual-notrump-game-raise`: read 2026-12-29

Pueue 6, snapshot `968a0989` (the queue's frozen checkout of authoring commit
`2da8a73e`), `SEED_BASE` `1798467701986276230`, 1,638,400 boards per arm per
cell across four cells, ladder vs BBA; arms `base` (off), `h14`, `h12`.
Upper-bound prediction: `h12` +0.0005 / +0.0005 IMPs/board, step `h12 − h14`
+0.0001. Number pairs below are plain / PD IMPs; the table gives IMPs/board
±95% (total IMPs).

| pair | cell | fired | plain IMPs/board ±95% (IMPs) | PD IMPs/board ±95% (IMPs) | verdicts (plain / PD) |
| --- | --- | ---: | ---: | ---: | --- |
| h14 − base | none | 142 | +0.0003 ±0.0001 (+455) | +0.0002 ±0.0001 (+384) | win / win |
| h14 − base | ns | 163 | +0.0006 ±0.0001 (+936) | +0.0005 ±0.0001 (+802) | win / win |
| h14 − base | ew | 143 | +0.0003 ±0.0001 (+471) | +0.0002 ±0.0001 (+405) | win / win |
| h14 − base | both | 164 | +0.0005 ±0.0001 (+901) | +0.0005 ±0.0001 (+767) | win / win |
| h12 − base | none | 265 | +0.0004 ±0.0001 (+697) | +0.0003 ±0.0001 (+543) | win / win |
| h12 − base | ns | 301 | +0.0009 ±0.0002 (+1,410) | +0.0007 ±0.0002 (+1,136) | win / win |
| h12 − base | ew | 269 | +0.0005 ±0.0001 (+798) | +0.0004 ±0.0001 (+646) | win / win |
| h12 − base | both | 305 | +0.0009 ±0.0002 (+1,399) | +0.0007 ±0.0002 (+1,118) | win / win |
| h12 − h14 | none | 123 | +0.0001 ±0.0001 (+242) | +0.0001 ±0.0001 (+159) | win / win |
| h12 − h14 | ns | 138 | +0.0003 ±0.0001 (+474) | +0.0002 ±0.0001 (+334) | win / win |
| h12 − h14 | ew | 126 | +0.0002 ±0.0001 (+327) | +0.0001 ±0.0001 (+241) | win / win |
| h12 − h14 | both | 141 | +0.0003 ±0.0001 (+498) | +0.0002 ±0.0001 (+351) | win / win |

Pre-registered rule verdict: first branch. `h12` wins plain 4/4 and the step
`h12 − h14` loses plain in no cell (it wins 4/4), so `Some(12)` is proposed
to jdh8. The flip is jdh8's and owes `scripts/smoke-identity.sh` with
`default`. PD wins 4/4 on all three pairs. Pooled over four cells
(board-cells; the same deals recur across cells): `h14 − base` 612, +2,763 /
+2,358 (167 distinct deals); `h12 − base` 1,140, +4,304 / +3,443 (308
distinct deals; +0.0007 / +0.0005 IMPs/board against the +0.0005 / +0.0005
upper bound); `h12 − h14` 528, +1,541 / +1,085 (141 distinct deals; +0.0002
plain against the +0.0001 prediction). The gain reaches the trace's "upper
bound" and is no smaller: in the trace's own cells, none and both pooled,
`h12 − base` is +0.0006 / +0.0005 against +0.0005 / +0.0005. The trace had
49 boards, and the knob fires on more hands than the net raised (0.017% of
boards in those cells against the net's 0.012%).

Read-first check: held. All 1,140 board-cells where `h12` and `base` diverge
part where the arm bids `4♥` and `base` passes after `(1m) 2NT - 3♥ -`;
`base`'s call is a pass on every one. The major is hearts on every board:
unusual `2NT` shows the two lowest unbid suits, so it holds a major only over
their minor opening, and that major is hearts. A `3♠` preference never arises.

Breakdowns of `h12 − base`, four cells pooled (board-cells, plain / PD IMPs):

- Cell: none 265 (+697 / +543), ns 301 (+1,410 / +1,136), ew 269
  (+798 / +646), both 305 (+1,399 / +1,118). Per fired board: about 2.6 to
  3.0 plain when we are not vulnerable and 4.6 to 4.7 when we are.
- HCP: 12 or 13 (step `h12 − h14`): 528 (+1,541 / +1,085); 14 or 15: 378
  (+1,507 / +1,215); 16+: 234 (+1,256 / +1,143). By count: 12: 314
  (+955 / +531); 13: 214 (+586 / +554); 14: 194 (+606 / +426); 15: 184
  (+901 / +789); 16: 98 (+476 / +404); 17: 65 (+322 / +293); 18+: 71
  (+458 / +446). Every band gains on both scorers; 12 HCP is the per-board
  minimum on PD (+1.7 a board).
- Shape: 5-5: 979 (+3,406 / +2,433); 6-5+: 161 (+898 / +1,010). Six hearts:
  6 board-cells (+22 / +20); the rest hold exactly five.
- HCP by shape: 12 or 13 HCP 5-5: 462 (+1,337 / +761); 12 or 13 HCP 6-5+:
  66 (+204 / +324); 14 or 15 5-5: 320 (+1,031 / +739); 14 or 15 6-5+: 58
  (+476 / +476); 16+ 5-5: 197 (+1,038 / +933); 16+ 6-5+: 37 (+218 / +210).
- Their opening: `1♣` 518 (+1,548 / +1,002); `1♦` 622 (+2,756 / +2,441). In
  the 12 or 13 HCP step: `1♣` 222 (+394 / +78), `1♦` 306 (+1,147 / +1,007).
  The step over `1♣` is the PD minimum among slices and remains above zero.
- Arm auction end: `4♥` passed out where `base` plays `3♥` passed out: 1,040
  (+4,282 / +3,532); `4♥` passed out where `base`'s auction continues after
  the pass (they reopen, mostly with a double): 74 (−138 / −225); they bid
  over `4♥`: 18 (+102 / +110); we bid on over `4♥` (partner bids again): 8
  (+58 / +26). BBA never doubles `4♥` in the run: no board ends in `4♥`
  doubled.
- Game made or down, on the 1,040 where both arms are passed out (read from
  the sign of the plain swing, which fixes make vs down there): made 710
  (+5,764 / +5,764), down 330 (−1,482 / −2,232). By cell, made : down is
  none 169 : 77, ns 189 : 90, ew 165 : 73, both 187 : 90; 68% make. In the
  12 or 13 HCP step, 464 such board-cells: made 287 (+2,322 / +2,322), down
  177 (−781 / −1,197), 62% made.

Bottom boards (plain): the arm's `4♥` goes down where they reopen `base`'s
`3♥` with a double that is left in, e.g. `1♣ 2NT - 3♥ - - X - - -` on
`KQ6.AK985.Q9852.` facing `J987.Q732.6.7653` (−11 none, −13 ns). These are 74
board-cells and −138 plain in all.

Not covered by this A/B, as in the authoring note: the five-level raise of a
minor preference, and how many cards partner's preference shows. `american()`
does not run this rule (identity run read `IDENTICAL`), so the flip owes only
the `default` smoke and the next re-anchor.

### Game after our unusual 2NT, flipped 2026-12-29

On 2026-12-29 jdh8 ("Flip as recommended") set
`decision.instinct.unusual_notrump_game_raise` to `Some(12)` (was `None`;
`None` restores the old behavior; in `bba-gen`,
`--ns-unusual-notrump-game-raise 0` turns it off, as before). When they opened
one of a suit, our `2NT` overcall is our only call, partner's three of a major
they have not bid is partner's only call and RHO passed, a hand with 12 HCP,
five cards in that major and five in another suit bids four of the major;
before, the ladder passed the preference whatever our strength. In practice
the major is always hearts and their opening a minor. Example:
`(1♦) 2NT - 3♥ - 4♥` on `9.AQJT3.8.KQT985`. Partner's minor preference and any
RHO bid keep the old call.

Measured on `american_instinct()` against BBA (1,638,400 boards a cell, four
cells) in A/B `unusual-notrump-game-raise`, read above, passed under the
pre-registered rule's first branch: `h12 - base` plain +0.0004 / +0.0009 /
+0.0005 / +0.0009 IMPs/board at none / ns / ew / both (win 4/4), PD +0.0003 /
+0.0007 / +0.0004 / +0.0007 (win 4/4); the step `h12 - h14` wins 4/4 on both
scorers; pooled 1,140 board-cells (308 deals), +4,304 / +3,443 IMPs plain /
PD. No trade-off is recorded.

The ladder arms (`american_instinct()`, `strawberry_instinct()`) move by
design. `american()` is expected not to move: the rule is a ladder rule,
changes no reading, turns on no give-back, and the position is a defensive one
that the policy net floors. Earlier flips with the same expectation did move,
so identity run `smoke-unusual-notrump-game-raise-flip`
(`scripts/smoke-identity.sh` with `default`, 400,000 boards, seed 1, control
`c858e7ac`, the commit before the flip) ran as pueue 13, read 2026-12-30:
IDENTICAL on `american()`. The next BBA anchor carries the flip.
