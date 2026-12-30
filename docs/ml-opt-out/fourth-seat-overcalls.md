# Fourth-seat overcalls over RHO's response

This file holds the trace, authoring and (later) A/B reads for
`three_level_overcall_six`, `three_level_jump_overcall`,
`strong_overcall_over_notrump`, `sandwich_overcall_five_vulnerable` and
`balancing_overcall_over_notrump_vulnerable`, part of
[the deterministic campaign](../ml-opt-out.md).

## Three-level overcalls over a two-level response: traced and authored (2026-12-18)

In the seat where they opened at the one level, RHO responded in a suit at
the two level and our side has only passed (`(1♠) - (2♠) ?`,
`(1♦) - (2♣) ?`, `(1NT) - (2♣) ?`), the ladder (`american_instinct()`) has
only its overcall rule: five cards and 13-16 points at the three level,
10-16 points at the two level, and no jump.

Corrected 2026-12-19: the ladder also doubles in this seat, and the simple
overcall outranks that double; the read below counts those boards.

### Anchor trace (`3b7459de`)

Snapshot `ab-results/anchor/2026-12-18-170bb741/` (409,600 boards, cells none
and both) lists boards where the learned floor ("net") parts from the ladder,
in net minus ladder IMPs. A trace counts the net's choices and its own
continuations, so its totals are upper bounds for a rule, not a measurement;
boards where both floors pass are absent.

With our side silent and RHO's two-level bid live, the net bids three of a
new suit where the ladder passes on 355 boards, +612 plain / +573 PD IMPs
(both scorers). Simple overcalls (three is the cheapest level) are 209
boards, +330 plain / +324 PD IMPs; jumps are 146 boards, +282 plain / +249 PD
IMPs. The 355 include their weak two in the direct seat (74 boards, +151
plain / +137 PD IMPs) and longer auctions (30 boards, +107 plain / +92 PD
IMPs), which neither rule touches.

Simple overcalls by length and HCP:

| Suit length | HCP | Boards | Plain IMPs | PD IMPs |
| --- | --- | ---: | ---: | ---: |
| Five cards | 9-12 | 55 | +85 | +89 |
| Six cards | 6-8 | 3 | -16 | -20 |
| Six cards | 9-12 | 96 | +154 | +139 |
| Seven or more | 0-8 | 21 | +37 | +44 |
| Seven or more | 9-12 | 34 | +70 | +72 |

Jumps by length and HCP:

| Suit length | HCP | Boards | Plain IMPs | PD IMPs |
| --- | --- | ---: | ---: | ---: |
| Five cards | all | 1 | -14 | -15 |
| Six cards | 0-5 | 38 | +121 | +112 |
| Six cards | 6-12 | 6 | +18 | +11 |
| Seven or more | 0-5 | 51 | +117 | +121 |
| Seven or more | 6-8 | 48 | +43 | +23 |
| Seven or more | 9-12 | 2 | -3 | -3 |

### Knobs authored

Added to `InstinctProfile`, both default `None` and byte-identical while off:

- `decision.instinct.three_level_overcall_six: Option<u8>`: `Some(n)` bids a
  six-card suit they have not bid on `n` HCP, up to 16 points, when three is
  the cheapest level.
- `decision.instinct.three_level_jump_overcall: Option<u8>`: `Some(n)` jumps
  to three of a suit of `n` cards they have not bid on fewer than 10 points,
  the hand short of the two-level overcall.

Both fire at the overcall rule's weight (100, majors 105). Reading is natural
with no alert; partner answers with the raise ladder. Not authored: five-card
simple overcalls on 9-12 HCP, their weak two in the direct seat, and longer
auctions.

Examples:

- `A752.QT.KQ8765.7` over `(1♠) - (2♠)` bids `3♦` at
  `three_level_overcall_six = Some(9)`.
- `842.AK98764.43.9` over `(1♦) - (2♣)` jumps to `3♥` at
  `three_level_jump_overcall = Some(7)`.
- `T.AJ76542.6.J964` over `(1NT) - (2♣)` jumps to `3♥`.

- CLI: `bba-gen --ns-three-level-overcall-six <HCP>` and
  `bba-gen --ns-three-level-jump-overcall <CARDS>`.
- Test: `three_level_overcalls_over_rhos_two_level_response`.

### A/B `three-level-overcall` (queued 2026-12-18)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-three-level-overcall.sh`; verdict is owed and is read with
`/pueue`. Ladder vs BBA (`--our-floor american-instinct` on both arms), one
fresh seed, 1,638,400 boards per arm per cell, four cells, arms `base`, `s9`
(`three_level_overcall_six = Some(9)`), `j7` and `j6`
(`three_level_jump_overcall = Some(7)` and `Some(6)`), with step `j6 - j7`
diffed. Plain DD is the verdict and PD is the guard, delta 0.002 IMPs/board,
a scorer's verdict is its worst cell; against BBA a PD loss is recorded and
is no veto.

Upper-bound predictions from the trace: `s9` about 0.03% of boards, +0.0005
plain / +0.0005 PD; `j7` about 0.025%, +0.0004 plain / +0.0003 PD; `j6` about
0.035%, +0.0007 plain / +0.0006 PD. Each is near the resolution of a cell at
819,200 boards, hence the larger run. Double dummy does not see what a jump
does to their auction beyond the contract they reach.

Pre-registered decision rule, the two knobs read separately against `base`
(agent's proposal; jdh8 may replace it before the read; a flip is jdh8's and
owes `scripts/smoke-identity.sh` with `default`):

- `s9` a plain win in all four cells, or plain non-inferior in all four with
  a PD win in all four: `Some(9)` proposed.
- The jump: `j6` on the same test if the step `j6 - j7` is not a plain loss
  in any cell, else `j7` on the same test.
- Plain non-inferior without meeting the test: knob stays `None`, a recorded
  opt-in.
- A plain loss in any cell: stays `None`, worst boards traced by class.

### Read (2026-12-19): `s9` and `j7` win plain 4/4; `Some(9)` and `Some(7)` are proposed

Under the pre-registered rule (agent's proposal of 2026-12-18, not replaced;
each knob read separately against `base` for a 4/4 plain win, with `j6` also
gated on no plain loss in `j6 - j7`, else `j7`), both `s9` and `j7` win plain
4/4 and `j6` is out because `j6 - j7` loses plain at ns. No arm loses plain
against `base` in any cell; `three_level_overcall_six = Some(9)` and
`three_level_jump_overcall = Some(7)` are proposed to jdh8. Each flip is
jdh8's and owes `scripts/smoke-identity.sh ... default`. Run: pueue 4
`three-level-overcall`, runner `scripts/ab-three-level-overcall.sh`,
`american_instinct()` against BBA, cells none / ns / ew / both, 1,638,400
boards per arm per cell, `SEED_BASE=1797608921453741970`, snapshot `d5ac9016`
(unsigned at run time), delta 0.002 IMPs/board. Arms: `base` (both off),
`s9` (`three_level_overcall_six = Some(9)`), `j7`
(`three_level_jump_overcall = Some(7)`), `j6` (`Some(6)`).

| Pair | Cell | Fired | Plain | PD |
| --- | --- | --- | --- | --- |
| `s9 - base` | none | 1098 (0.07%) | +0.0009 +-0.0002 (win) +1442 | +0.0006 +-0.0002 (win) +1021 |
| `s9 - base` | ns | 1141 (0.07%) | +0.0008 +-0.0002 (win) +1246 | +0.0000 +-0.0003 (non-inferior) +31 |
| `s9 - base` | ew | 1144 (0.07%) | +0.0012 +-0.0003 (win) +1889 | +0.0009 +-0.0003 (win) +1440 |
| `s9 - base` | both | 1159 (0.07%) | +0.0008 +-0.0003 (win) +1293 | +0.0000 +-0.0003 (non-inferior) +74 |
| `j7 - base` | none | 254 (0.02%) | +0.0002 +-0.0001 (win) +349 | +0.0002 +-0.0002 (win) +275 |
| `j7 - base` | ns | 255 (0.02%) | +0.0002 +-0.0002 (win) +256 | +0.0001 +-0.0002 (non-inferior) +135 |
| `j7 - base` | ew | 260 (0.02%) | +0.0003 +-0.0002 (win) +519 | +0.0003 +-0.0002 (win) +446 |
| `j7 - base` | both | 259 (0.02%) | +0.0002 +-0.0002 (win) +401 | +0.0002 +-0.0002 (non-inferior) +286 |
| `j6 - base` | none | 1795 (0.11%) | +0.0003 +-0.0004 (non-inferior) +474 | -0.0002 +-0.0004 (non-inferior) -326 |
| `j6 - base` | ns | 1790 (0.11%) | -0.0003 +-0.0004 (non-inferior) -557 | -0.0010 +-0.0004 (loss) -1613 |
| `j6 - base` | ew | 1824 (0.11%) | +0.0009 +-0.0005 (win) +1509 | +0.0004 +-0.0005 (non-inferior) +627 |
| `j6 - base` | both | 1805 (0.11%) | +0.0001 +-0.0005 (non-inferior) +200 | -0.0006 +-0.0005 (loss) -930 |
| `j6 - j7` | none | 1541 (0.09%) | +0.0001 +-0.0004 (non-inferior) +125 | -0.0004 +-0.0004 (non-inferior) -601 |
| `j6 - j7` | ns | 1535 (0.09%) | -0.0005 +-0.0004 (loss) -813 | -0.0011 +-0.0004 (loss) -1748 |
| `j6 - j7` | ew | 1564 (0.10%) | +0.0006 +-0.0004 (win) +990 | +0.0001 +-0.0004 (non-inferior) +181 |
| `j6 - j7` | both | 1546 (0.09%) | -0.0001 +-0.0004 (non-inferior) -201 | -0.0007 +-0.0005 (loss) -1216 |

Pooled totals (boards, plain / PD IMPs): `s9 - base` 4,542, +5,870 / +2,566;
`j7 - base` 1,028, +1,525 / +1,142; `j6 - base` 7,214, +1,626 / -2,242;
`j6 - j7` 6,186, +101 / -3,384.

**Prediction vs measured.** Pre-run predictions were called upper bounds. `s9`
was predicted at 0.03% of boards, +0.0005 plain / +0.0005 PD, and measured
0.07%, +0.0008 to +0.0012 plain, +0.0000 to +0.0009 PD. `j7` was predicted at
0.025%, +0.0004 / +0.0003, and measured 0.02%, +0.0002 to +0.0003 plain,
+0.0001 to +0.0003 PD. `j6` was predicted at 0.035%, +0.0007 / +0.0006, and
measured 0.11% (three times the reach), -0.0003 to +0.0009 plain. The anchor
trace counted the net's jumps, which are few; the six-card rule jumps on every
six-card suit under 10 points.

**Read-first check.** For `j7` and `j6`, every divergent board parts where the
arm jumps to three of a new suit and `base` passes, in fourth seat after
`(1x) - (2y)`. For `s9`, 4,406 of 4,542 do; on the other 136 (3.0%), `base`
doubles and `s9`'s three-level bid outranks the double (e.g. `(1♠) - (2♠) 3♦`
against `X`), +526 / +328 IMPs. The note and runner header say the rule acts
where the ladder passes; that is wrong for these.

**Breakdown of `s9` (4,406 in-lane boards; plain / PD IMPs).** By RHO's
response: a raise 2,851 (+4,712 / +3,545, +1.65 +-0.21 plain per divergent
board); a new suit 674 (+277 / +81, +0.41 +-0.67); over their `1NT` opening
(transfers `2♦`, `2♥`, `2♠`) 881 (+355 / -1,388). By their opening, per cell
(IMPs/board over all 1,638,400 boards, none / ns / ew / both): their suit
opening plain +0.0007 +-0.0002 / +0.0007 +-0.0002 / +0.0010 +-0.0003 /
+0.0007 +-0.0003, PD +0.0007 / +0.0003 / +0.0010 / +0.0003; their `1NT`
opening plain +0.0001 +-0.0001 / +0.0000 +-0.0001 / +0.0001 +-0.0001 /
+0.0000 +-0.0001, PD -0.0002 +-0.0001 / -0.0003 +-0.0001 / -0.0001 +-0.0001 /
-0.0003 +-0.0001 (a PD loss in all four). By suit length: six 4,007 (+4,696 /
+1,880, +1.17 +-0.20); seven 330 (+501 / +333); eight 69 (+147 / +25). By HCP:
9-10 3,359 (+4,192 / +1,780, +1.25 +-0.22); 11-12 1,047 (+1,152 / +458,
+1.10 +-0.38). Minors 3,752 (+4,307 / +1,745); majors 654 (+1,037 / +493). By
LHO's action and partner's answer: LHO bids, partner passes 2,177 (+3,818 /
+4,579); LHO passes, partner passes 1,498 (+1,072 / -1,460); LHO doubles,
partner passes 330 (-355 / -925); partner raises 332 (+883 / +377). By final
contract: theirs, higher than base's 1,891 (+1,920 / +3,430); theirs, lower
936 (+2,509 / +2,130); ours undoubled 858 (+1,450 / -1,755); ours doubled 526
(-519 / -1,560); theirs, the same contract 195 (-16 / -7).

**Breakdown of `j7` (1,028 boards, all in lane; plain / PD IMPs).** After a
new-suit response 609 (+930 / +837); after a raise 175 (+459 / +335); over
their `1NT` (Stayman `2♣` 198, +15 / -134; transfer `2♦` 46, +121 / +104). By
suit length: seven cards 908 (+1,146 / +738); eight 120 (+379 / +404). By HCP:
0-5 HCP 460 (+636 / +603); 6-8 HCP 536 (+767 / +447). Majors 827 (+1,202 /
+913); minors 201 (+323 / +229). By final contract: theirs lower 387 (+1,286 /
+1,157); theirs higher 373 (-145 / -73); ours doubled 124 (-52 / -145); ours
undoubled 78 (+332 / +93).

**Trace of the six-card jump (`j6 - j7`, 6,186 boards, all six-card suits).**
No arm loses plain against `base` in any cell; the step's plain loss at ns
was traced anyway. By RHO's response (plain / PD IMPs): a new suit over their
suit opening 3,272 (+2,662 / +1,884, +0.81 +-0.31 a board); a raise 1,149
(+78 / -1,078); over their `1NT` opening, Stayman `2♣` 1,456 (-2,599 / -3,468,
-1.79 +-0.40 a board) and transfer `2♦` 308 (-50 / -725). By their opening x
cell (IMPs/board over 1,638,400 boards, +-95%, total IMPs):

| Opening | Cell | Boards | Plain | PD |
| --- | --- | --- | --- | --- |
| their `1NT` | none | 439 | -0.0003 +-0.0002 (-466) | -0.0005 +-0.0002 (-828) |
| their `1NT` | ns | 440 | -0.0007 +-0.0002 (-1,147) | -0.0009 +-0.0002 (-1,528) |
| their `1NT` | ew | 445 | -0.0001 +-0.0002 (-153) | -0.0003 +-0.0002 (-556) |
| their `1NT` | both | 441 | -0.0005 +-0.0002 (-873) | -0.0008 +-0.0002 (-1,278) |
| their suit | none | 1,102 | +0.0004 +-0.0003 (+591) | +0.0001 +-0.0003 (+227) |
| their suit | ns | 1,095 | +0.0002 +-0.0003 (+334) | -0.0001 +-0.0003 (-220) |
| their suit | ew | 1,119 | +0.0007 +-0.0004 (+1,143) | +0.0004 +-0.0004 (+737) |
| their suit | both | 1,105 | +0.0004 +-0.0004 (+672) | +0.0000 +-0.0004 (+62) |

Within their suit opening (none / ns / ew / both): a new-suit response plain
+0.0003 +-0.0003 / +0.0003 +-0.0003 / +0.0006 +-0.0003 / +0.0004 +-0.0003, PD
+0.0002 / +0.0002 / +0.0005 / +0.0003; a raise plain +0.0001 / -0.0001 /
+0.0001 / -0.0000, PD -0.0001 / -0.0003 / -0.0000 / -0.0002. Over their `1NT`
by final contract: ours doubled 675 boards, -3,508 / -4,020 (-5.20 +-0.52 a
board); theirs 839, +689 / +798; ours undoubled 251, +180 / -968. Typical
board: `(1NT) - (2♣) 3♦ - - X` on `743.98.Q97542.T2`, -15. Overall by HCP the
six-card jump is flat: 0-5 HCP 3,191 (-98 / -1,709); 6-8 HCP 2,797 (+405 /
-1,243); 9-10 198 (-206 / -432). By LHO: LHO bids, partner passes 2,847
(+3,315 / +2,968); LHO passes, partner passes 2,654 (-3,152 / -5,392); LHO
doubles 197 (-374 / -478).

Reading (agent's): the step's loss is one class, the six-card jump into their
strong `1NT` and its Stayman or transfer, where the opening side holds the
balance of strength and doubles; it loses plain in every cell and is a `loss`
by its own interval in three. Over a suit opening the six-card jump is
positive on plain in all four cells, and its new-suit-response half wins or
ties in each. This split is post hoc. A jump restricted to their suit opening
(and the same question for `s9`, whose `1NT` half is flat on plain and loses
PD 4/4) is offered, not authored; it would need a fresh seed.

**Left to jdh8.** (1) Flip `three_level_overcall_six = Some(9)` (plain win
4/4, PD win at none and ew, non-inferior at ns and both). (2) Flip
`three_level_jump_overcall = Some(7)` (plain win 4/4, PD win or non-inferior).
(3) Whether to gate both rules off their `1NT` opening before or after the
flips: as measured the flips include the `1NT` half (`s9`: flat plain, PD
-0.0001 to -0.0003; `j7`: flat on 244 boards), so flipping first loses nothing
on plain. (4) The 136-board double discrepancy for `s9`: reversible default,
leave the precedence (the class is positive, +526 / +328) and correct the
wording.

**Flipped (jdh8, 2026-12-19): the defaults are `Some(9)` and `Some(7)`.** Sets
`three_level_overcall_six = Some(9)` and `three_level_jump_overcall = Some(7)`
on the same-day A/B `three-level-overcall` (`american_instinct()` vs BBA, one
fresh seed, 1,638,400 boards/cell, plain DD the verdict, PD the guard): `s9`
scored +0.0009 / +0.0008 / +0.0012 / +0.0008 plain (win 4/4 at none / ns / ew
/ both; PD win at none and ew, non-inferior at ns and both), and `j7` scored
+0.0002 / +0.0002 / +0.0003 / +0.0002 plain (win 4/4; PD win at none and ew,
non-inferior at ns and both). Both ship as measured, `1NT` halves included
(flat on plain); `s9` keeps its precedence over the double (136 boards, +526 /
+328). The six-card jump, refused for its loss over their `1NT` opening, is
re-authored with that opening excluded and measured on top of these defaults
(jdh8, same day; recorded below). `None` restores each. The `bba-gen` flags
`--ns-three-level-overcall-six HCP` and `--ns-three-level-jump-overcall CARDS`
override only when given with no `None` flag, so the runner's `base` arm is no
longer off at HEAD (rerun from a pre-flip checkout); each knob's unit test
asserts its default and builds its off arm explicitly. `american_instinct()`
and `strawberry_instinct()` (same ladder) move by design; `american()` should
not (contested/defensive positions, net floor answers without consulting the
rule): `smoke-four-flips` (`scripts/smoke-identity.sh`, `default`, 400,000
boards, seed 1, control `6baeaae8`) read IDENTICAL on 2026-12-20, and the next BBA anchor ran
as `anchor-six-flips` (the fourteenth worklist, read 2026-12-21).

### The six-card jump, their `1NT` excepted: authored (2026-12-19)

**Why.** A/B `three-level-overcall` (read 2026-12-19, seed 1797608921453741970,
1,638,400 boards a cell) refused `Some(6)` because `j6 - j7` lost plain at ns
(-0.0005 +-0.0004). The trace put the loss in one class. Over their `1NT`
opening (RHO's Stayman or transfer, e.g. `(1NT) - (2♣) 3♠`), the six-card jump
was 1,765 boards at -2,639 plain / -4,190 PD IMPs, a plain loss in every cell
(-0.0003 / -0.0007 / -0.0001 / -0.0005), with 675 of the boards doubled for
-3,508: the opening side holds the balance of strength there. Over a suit
opening (e.g. `(1♦) - (2♣) 3♥`) it was 4,421 boards at +2,740 / +806, by cell
+0.0004 +-0.0003 / +0.0002 +-0.0003 / +0.0007 +-0.0004 / +0.0004 +-0.0004
plain. The split by their opening was chosen after the read (post hoc).

**The rule.** Built into the fourth-seat weak jump (under 10 points after
their one-level opening and RHO's two-level suit response, our side silent;
`decision.instinct.three_level_jump_overcall: Option<u8>`, default `Some(7)`
since 2026-12-19), no new knob (jdh8, 2026-12-19: a knob that only switches
off part of another knob is scaffolding). Over their `1NT` opening the jump
needs the larger of the knob's value and seven cards: `Some(6)` now means six
cards over a suit opening and seven over their `1NT`; `Some(7)` and above bid
as before, keeping the default byte-identical to the flip measured the same
day. The prior `Some(6)` meaning (six cards over `1NT` too) was measured and
refused, and is not kept. `three_level_overcall_six` is untouched: its `1NT`
half was flat on plain (881 boards, +355 / -1,388), so no plain gain to chase.
Not sliced further (jdh8): jumps after a raise (flat: +0.0001 / -0.0001 /
+0.0001 / -0.0000 plain) and after a new-suit response (+0.0003 / +0.0003 /
+0.0006 / +0.0004) stay together. The rule still reads as six cards at least,
so over their `1NT` the reader under-claims length by a card. Extended test:
`three_level_overcalls_over_rhos_two_level_response` (at `Some(6)` six hearts
jump over `(1♦) - (2♣)` and pass over `(1NT) - (2♣)`, where seven still jump).

**A/B `three-level-jump-six` (queued 2026-12-19).** Queued through
`scripts/queue-ab.sh` with runner `scripts/ab-three-level-jump-six.sh`, pueue
label `three-level-jump-six`, results `ab-results/three-level-jump-six`.
Ladder vs BBA (`--our-floor american-instinct` on both arms), one fresh seed,
3,276,800 boards per arm per cell (twice the last run, because the slice is
post hoc and its ns cell reads +0.0002), four cells; arms `base` (default
`Some(7)`) and `j6` (`--ns-three-level-jump-overcall 6`). Prediction: about
0.07% of boards, about 2,200 a cell, plain +0.0004 / +0.0002 / +0.0007 /
+0.0004, PD +0.0001 / -0.0001 / +0.0004 / +0.0000, less whatever regresses.
Pre-registered rule (agreed with jdh8 2026-12-19): `j6` wins plain in all four
cells -> `Some(6)` proposed (flip is jdh8's; owes `scripts/smoke-identity.sh`
with `default`); anything else -> stays `Some(7)`; a plain loss in any cell
owes a trace by class. Read first: `base` passes on every divergent board, and
no divergent board follows their `1NT` opening.

### A/B `three-level-jump-six`: read 2026-12-21

Pueue 12, snapshot `7437a396` (unsigned twin of `e98b4c0f`), `SEED_BASE`
`1797704277352999602`, 3,276,800 boards/arm/cell across four cells, ladder vs
BBA. Arms: `base` (default `three_level_jump_overcall = Some(7)`) and `j6`
(`Some(6)`: weak jump overcall to three on six cards over RHO's two-level
response to a suit opening, e.g. `(1♦) - (2♣) 3♥`; still seven over their
`1NT`). Prediction: about 2,200 a cell, plain +0.0004 / +0.0002 / +0.0007 /
+0.0004, PD +0.0001 / −0.0001 / +0.0004 / +0.0000.

| cell | fired | plain DD ±95% | PD ±95% | verdicts (plain / PD) |
| --- | ---: | ---: | ---: | --- |
| none | 2,224 | +0.0005 ±0.0002 | +0.0003 ±0.0002 | win / win |
| ns | 2,222 | +0.0003 ±0.0002 | −0.0000 ±0.0002 | win / non-inferior |
| ew | 2,248 | +0.0008 ±0.0003 | +0.0006 ±0.0003 | win / win |
| both | 2,236 | +0.0005 ±0.0003 | +0.0001 ±0.0003 | win / non-inferior |

Pre-registered rule: `j6` wins plain in all four cells proposes `Some(6)` to
jdh8; anything else keeps `Some(7)`. Verdict: plain wins 4/4, PD wins at none
and ew and is non-inferior at ns and both, so `Some(6)` is proposed; the flip
is jdh8's and owes `scripts/smoke-identity.sh` with `default`. The post hoc
slice replicated on a fresh seed at twice the size, every cell at or above
its prediction on plain (totals: 8,930 boards, +6,872 plain / +3,386 PD IMPs).

Read-first check passed on all 8,930 divergent boards: `j6` jumps to three in
a suit on exactly six cards where `base` passes, and every board follows a
one-level suit opening and RHO's two-level response (none follows their
`1NT`).

Breakdowns across all four cells (boards, plain / PD IMPs):

- **RHO's response:** a new suit 6,671 (+4,229 / +2,830); a raise 2,259
  (+2,643 / +556).
- **HCP:** 0–5 4,822 (+5,762 / +5,050); 6–8 3,746 (+1,529 / −803); 9 362
  (−419 / −861).
- **Our suit:** a major 7,394 (+5,643 / +2,300); a minor 1,536 (+1,229 /
  +1,086).
- **LHO's action:** bids 6,226 (+8,423 / +7,773); passes 2,383 (−772 /
  −3,507); doubles 321 (−779 / −880).
- **Partner's answer:** passes after LHO's bid 5,751 (+8,621 / +8,235);
  passes after LHO's pass 2,109 (−568 / −2,592); raises after LHO's bid 475
  (−198 / −462); passes the double 313 (−743 / −838); raises after LHO's pass
  274 (−204 / −915); raises over the double 8 (−36 / −42).
- **Final contract:** theirs, lower than `base`'s 3,469 (+11,234 / +10,683);
  theirs, higher 3,146 (−1,313 / −1,060); theirs, the same 977 (−270 / −300);
  ours doubled 828 (−3,353 / −3,764); ours undoubled 478 (+610 / −2,195);
  theirs doubled 32 (−36 / +22).

Reading (agent's): the whole gain is obstruction visible to DD, opponents
ending in a lower contract than without the jump (3,469 boards, +11,234
plain), mostly slams they stop short of (slam to game: 1,888 boards, +9,247 /
+8,958); that pays for our doubled contracts
(828 boards, −3,353) and for the boards where they end higher. The gain
concentrates in the weakest hands (0–5 HCP). The 9-HCP hands lose on both
scorers but are only 362 boards; slicing them off would be post hoc and is
not proposed (the rule was pre-registered as not sliced further). When LHO
passes the jump, the result is negative on both scorers (2,383 boards, −772 /
−3,507).

### The six-card jump, flipped 2026-12-21

Decided 2026-12-21 by jdh8 on the pre-registered rule's proposal:
`three_level_jump_overcall = Some(6)` is the crate default (was `Some(7)`),
and `Some(7)` restores the prior default (`None` disables the jump). In
fourth seat with under 10 points, after their one-level suit opening and
RHO's two-level response with our side silent, the ladder now jumps to three
on six cards (`(1♦) - (2♣) 3♥`); over their `1NT` opening it still takes
seven. In A/B `three-level-jump-six` (3,276,800 boards a cell, ladder vs
BBA), plain won 4/4 at +0.0005 / +0.0003 / +0.0008 / +0.0005 at none / ns /
ew / both, and PD was +0.0003 / −0.0000 / +0.0006 / +0.0001 (win at none and
ew, non-inferior at ns and both).

The ladder arms (`american_instinct()`, `strawberry_instinct()`) move by
design; `american()` should not (contested and defensive positions where the
net floor answers without consulting the rule). Identity run
`smoke-three-flips` (`scripts/smoke-identity.sh`, arm `default`, 400,000
boards, seed 1, the three flips of this day on together, control `32dcfd9e`)
read IDENTICAL on 2026-12-21: `american()` does not move. The next BBA anchor
is queued behind it as `anchor-three-flips`.

The unit test `three_level_overcalls_over_rhos_two_level_response` asserts
the new default. Known and unchanged: the rule reads as six cards at least,
so over their `1NT` the reader under-claims by a card. Because `bba-gen`
flags only override when given, the A/B runner's `base` arm is no longer the
off arm at HEAD; rerun from a pre-flip checkout.

## The strong overcall over their 1NT response: traced and authored (2026-12-18)

In `(1x) - (1NT) ?` with our side silent, the overcall rule stops at 16
points because a stronger hand doubles first, and the ladder's takeout double
needs their live bid in a suit. Over the `1NT` response neither applies, so
the strong hand passes: `Q94.AKQJ.AJ974.8` (17 HCP) after `(1♠) - (1NT)`
passes.

### Anchor trace (`3b7459de`)

On the same anchor snapshot (upper bounds as above), in `(1x) - (1NT) ?` on
15 HCP or more, the two floors part on 187 boards, +588 plain / +624 PD IMPs:

- Net bids a suit at the two level where the ladder passes: 77 boards, +331
  plain / +291 PD IMPs.
- Net doubles where the ladder passes: 70 boards, +139 plain / +232 PD IMPs.
- Net cue-bids: 10 boards, +50 plain / +14 PD IMPs.

### Knob authored

Added to `InstinctProfile`:
`decision.instinct.strong_overcall_over_notrump: bool`, default `false` and
byte-identical while off. `true` overcalls a five-card suit they have not bid
at the two level on 17 points or more when they opened one of a suit, RHO
responded `1NT` and our side has only passed, at the overcall rule's weight.
Their `1NT` opening is not this seat. Not authored: the double of the `1NT`
response (it needs the advancer's answers) and the cue-bid.

- CLI: `bba-gen --ns-strong-overcall-over-notrump`.
- Test: `strong_overcall_over_notrump_bids_above_the_ceiling`.

### A/B `strong-overcall-over-notrump` (queued 2026-12-18)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-strong-overcall-over-notrump.sh`; verdict is owed and is read
with `/pueue`. Ladder vs BBA (`--our-floor american-instinct` on both arms),
one fresh seed, 819,200 boards per arm per cell, four cells, arms `base` and
`on` (`true`). Plain DD is the verdict and PD is the guard, delta 0.002
IMPs/board, a scorer's verdict is its worst cell; against BBA a PD loss is
recorded and is no veto.

Upper-bound prediction from the trace: about 0.02% of boards (about 150 a
cell), +0.0008 plain / +0.0007 PD.

Pre-registered decision rule (agent's proposal; jdh8 may replace it before
the read; a flip is jdh8's and owes `scripts/smoke-identity.sh` with
`default`):

- `on` a plain win in all four cells, or plain non-inferior in all four with
  a PD win in all four: `true` proposed.
- Plain non-inferior without that: stays `false`, a recorded opt-in.
- A plain loss in any cell: stays `false`, worst boards traced by class
  (partner's raise of a suit the reader takes for a minimum overcall).

### Read (2026-12-19): non-inferior 4/4 without a win; the knob stays `false`

`decision.instinct.strong_overcall_over_notrump` stays `false`, a recorded
opt-in: plain non-inferior 4/4 without a win, PD non-inferior 4/4 without a
win (pooled 845 boards, +469 plain / -379 PD IMPs; pre-registered 2026-12-18
rule, not replaced: plain win 4/4, or plain non-inferior 4/4 with PD win 4/4
-> `true` proposed; plain non-inferior without that -> `false` opt-in; plain
loss -> `false`, owes a trace). Run: pueue 5 `strong-overcall-over-notrump`,
runner `scripts/ab-strong-overcall-over-notrump.sh`, `american_instinct()` vs
BBA, 819,200 boards/arm/cell, `SEED_BASE=1797631734644282364`, snapshot
`d5ac9016` (unsigned at run time), delta 0.002 IMPs/board (`on - base` below).

| Cell | Fired | Plain | PD |
| --- | --- | --- | --- |
| none | 217 (0.03%) | +0.0002 +-0.0002 (non-inferior) +192 | -0.0001 +-0.0003 (non-inferior) -65 |
| ns | 205 (0.03%) | +0.0002 +-0.0002 (non-inferior) +139 | -0.0000 +-0.0003 (non-inferior) -6 |
| ew | 218 (0.03%) | +0.0001 +-0.0003 (non-inferior) +106 | -0.0002 +-0.0003 (non-inferior) -167 |
| both | 205 (0.03%) | +0.0000 +-0.0003 (non-inferior) +32 | -0.0002 +-0.0003 (non-inferior) -141 |

**Prediction vs measured.** Predicted (upper bound): about 0.02% of boards,
about 150 a cell, +0.0008 plain / +0.0007 PD. Measured: 0.03%, 205 to 218 a
cell, +0.0000 to +0.0002 plain, -0.0000 to -0.0002 PD.

**Read-first check.** Passes: all 845 divergent boards part where `on` bids
two of a suit and `base` passes, in fourth seat after `(1x) - (1NT)`.

**Breakdown** (pooled over the four cells; plain / PD IMPs, mean plain per
divergent board +-95% where given). Suit length: five cards 509 (+64 / -336,
+0.13 +-0.61); six or more 336 (+405 / -43, +1.21 +-0.90). HCP (the gate is
17 points, so shapely 15 and 16 counts qualify): under 17 HCP 250 (+155 /
+227); 17-18 HCP 459 (+477 / -424, +1.04 +-0.68); 19 or more 136 (-163 / -182,
-1.20 +-1.16). Majors 464 (+564 / +137, +1.22 +-0.69); minors 381 (-95 / -516,
-0.25 +-0.77). LHO and partner: LHO passes, partner passes 484 (+597 / -124,
+1.23 +-0.65); LHO passes, partner raises 92 (+170 / +9); LHO bids, partner
passes 243 (-341 / -191, -1.40 +-1.06); LHO bids, partner raises 22 (+75 /
-41); LHO doubles 4 (-32 / -32). Final contract in `on`: ours undoubled at the
two level 354 (+453 / -316), three level 62 (-60 / -337), four level 88 (+307
/ +36); ours doubled 56 (-107 / -324); theirs 285 (-124 / +562).

**The trace.** Not owed by rule; run because the point estimate fell short of
prediction. When LHO passes the overcall (576 boards), `on` is +767 / -115
(+1.33 +-0.58 a board). When LHO acts (269 boards), it is -298 / -264,
carried by one continuation: after `(1x) - (1NT) 2y (2x) - -`, the overcaller
doubles again (the ladder's ordinary re-entry double, which does not know he
has already shown a strong hand) on 85 boards, -329 / -171 (-3.87 +-1.81 a
board): they play doubled and make 30 (-201 / -24), partner pulls and is
doubled 12 (-106 / -130), partner pulls undoubled 17 (-41 / -95), they play
undoubled 26 (+19 / +78). Worst boards (-15 to -17 each, the same deals
across cells): `(1♠) - (1NT) 2♥ (2♠) - - X - 3♣ X` with partner on
`982.J6.962.J7632`; the same double after RHO reopens,
`(1♠) - (1NT) 2♦ - - (2♥) X - 3♣ X`, is counted in the LHO-passes class, so
the 85 understate it. Other classes
after LHO acts: RHO acts too 100 (-48 / +7); overcaller passes 48 (-58 / -40);
partner acts 22 (+75 / -41); overcaller bids again 14 (+62 / -19). Reading
(agent's, post hoc): the overcall is sound where the auction ends quietly; it
lacks its own second round. Barring that re-entry double (or reading the
overcall as strong so partner can judge) is an unauthored continuation, not measured.

**Left to jdh8.** Nothing to flip; the knob stays `false`, an opt-in. A
re-measure after authoring the second round is offered, not queued: the whole
lane is 0.03% of boards and the uncontested core is worth about +0.0002 IMPs
a board, so its ceiling is small.

## The vulnerable five-card overcall over a one-level response: traced and authored (2026-12-21)

In fourth seat (the "sandwich" seat) after `(1x) - (1y) ?` with our side
silent (LHO opened at the one level, partner passed, and RHO responded at the
one level in a suit or `1NT`), the ladder (the deterministic floor) applies
one overcall rule to every seat: any five-card suit on 10 points at the two
level (up to 16). So `K94.Q7.J82.AQ954` (11 HCP) bids `2♣` after
`(1♦) - (1♥)`, vulnerable, with both opponents bidding and partner having
passed.

### Anchor trace (`34b72969`)

Snapshot `ab-results/anchor/2026-12-20-c8cfeb83` (the fourteenth anchor,
204,800 boards a cell, cells none and both) is read in net minus ladder IMPs
(plain / PD) on contract-divergent boards where the first divergent call is
the ladder's two-level suit overcall in this seat and the net floor passes.

- All: 3,773 boards, +844 plain / +6,372 PD.
- By cell: both 2,080 boards, +1,370 / +4,590; none 1,693, -526 / +1,782. Not
  vulnerable, the ladder's overcall gains plain and the knob leaves it alone.
- At both by length of the suit bid: five cards 1,763 boards,
  +1,148 / +3,982; six cards 317, +222 / +608.
- At none by length: five cards 1,500 boards, -482 / +1,617; six cards 193,
  -44 / +165.
- At both, five cards, by RHO's response: a suit 1,113 boards, +781 / +2,207;
  `1NT` 650, +367 / +1,775.

At both, five cards, by HCP:

| HCP | boards | plain | PD |
| --- | ---: | ---: | ---: |
| 9 or fewer | 305 | -47 | +405 |
| 10 | 653 | +506 | +1,573 |
| 11 | 490 | +349 | +1,018 |
| 12 | 147 | +110 | +434 |
| 13 | 119 | +170 | +382 |
| 14 or more | 49 | +60 | +170 |

For the net's own policy, counted over both tables of the both cell on
auctions identical up to this call, of the ladder's five-card two-level
overcalls in this seat the net makes the same bid on 3 of 3,317 hands with 10
HCP or fewer, 188 of 2,690 with 11-13, and 463 of 693 with 14 or more. On six
cards in the same cell, it makes the same bid on 287 of 1,194, 658 of 916,
and 206 of 212 across the same HCP bands. In the none cell on five cards, the
counts are 21 of 3,290, 561 of 2,683, and 572 of 692.

Reading: the net treats this overcall as six cards or opening values, and the
ladder's five-card overcall on 10-13 HCP is the vulnerable loss. The six-card
overcall on 10 HCP or fewer also loses when vulnerable, but it is small and
is not authored.

### Knob authored

Added to `InstinctProfile`:
`decision.instinct.sandwich_overcall_five_vulnerable: Option<u8>`, default
`None` and byte-identical while off. `Some(n)` makes a two-level overcall on
exactly five cards need `n` HCP when we are vulnerable, they opened at the one
level, RHO responded at the one level, and our side has only passed. Six
cards, the one-level overcall (`(1♦) - (1♥) 1♠`), the direct seat, and every
not-vulnerable hand keep the rule. It is a clause on the ladder's overcall
rule, so the net arm (`american()`) never runs it.

- CLI: `bba-gen --ns-sandwich-overcall-five-vulnerable <HCP>`.
- Test: `sandwich_overcall_five_vulnerable_passes_a_light_five_card_suit`.

### A/B `sandwich-overcall` (queued 2026-12-21)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-sandwich-overcall.sh`; the verdict is owed and is read with
`/pueue`. Ladder vs BBA (`--our-floor american-instinct` on every arm), one
fresh seed, 819,200 boards per arm per cell, cells ns and both only (the floor
binds only while we are vulnerable, so none and ew do not move), arms `base`,
`v14` (`Some(14)`), and `v12` (`Some(12)`), with the step `v12 - v14` read as
the 12 and 13 HCP hands bidding. Plain DD is the verdict and PD the guard,
delta 0.002 IMPs/board, a scorer's verdict is its worst cell; against BBA a PD
loss is recorded and is no veto.

Upper-bound prediction from the trace (assuming the ladder's pass plays as the
net's does): `v14` fires on about 0.84% of boards, +0.0053 plain / +0.0186 PD
at both; `v12` fires on about 0.71%, +0.0039 / +0.0146.

Pre-registered decision rule (agent's proposal; jdh8 may replace it before the
read; a flip is jdh8's and owes `scripts/smoke-identity.sh` with `default`):

- `v14` wins plain in both cells: `Some(14)` is proposed, unless the step
  `v12 - v14` also wins plain in both cells, in which case `Some(12)` is
  proposed.
- `v14` does not win plain 2/2 and `v12` does: `Some(12)` is proposed.
- Neither wins plain 2/2: the knob stays `None`, a recorded opt-in; a plain
  loss in either cell owes a trace of the worst boards by class first.

### A/B `sandwich-overcall`: read 2026-12-21

Pueue 25, snapshot `9f216768` (the queue's frozen checkout, holding the
change committed as `3dc696fd`), `SEED_BASE` `1797848354241449354`, 819,200
boards/arm/cell, cells ns and both, ladder vs BBA. Arms: `base` (knob off),
`v14` (`sandwich_overcall_five_vulnerable = Some(14)`), and `v12`
(`Some(12)`): vulnerable, fourth seat after `(1x) - (1y)`, a two-level
overcall on exactly five cards needs that many HCP. Upper-bound prediction
was: `v14` fires on about 0.84%, +0.0053 plain / +0.0186 PD at both; `v12`
about 0.71%, +0.0039 / +0.0146.

| pair | cell | fired | plain IMPs/board ±95% (IMPs) | PD IMPs/board ±95% (IMPs) | verdicts (plain / PD) |
| --- | --- | ---: | ---: | ---: | --- |
| v14 − base | ns | 6,793 | +0.0029 ±0.0011 (+2,407) | +0.0120 ±0.0014 (+9,865) | win / win |
| v14 − base | both | 6,844 | +0.0040 ±0.0013 (+3,251) | +0.0137 ±0.0017 (+11,202) | win / win |
| v12 − base | ns | 5,404 | +0.0026 ±0.0010 (+2,138) | +0.0108 ±0.0013 (+8,836) | win / win |
| v12 − base | both | 5,442 | +0.0033 ±0.0012 (+2,734) | +0.0119 ±0.0015 (+9,756) | win / win |
| v12 − v14 | ns | 1,389 | −0.0003 ±0.0005 (−269) | −0.0013 ±0.0006 (−1,029) | non-inferior / loss |
| v12 − v14 | both | 1,402 | −0.0006 ±0.0006 (−517) | −0.0018 ±0.0008 (−1,446) | loss / loss |

Pre-registered rule: `v14` wins plain in both cells proposes `Some(14)`,
unless the step `v12 − v14` also wins plain in both cells. Verdict: `v14`
wins plain 2/2 and PD 2/2; the step does not win (it loses plain at both, by
a hair: interval −0.0012 to −0.0000), so `Some(14)` is proposed; the flip is
jdh8's and owes `scripts/smoke-identity.sh` with `default`. `v14` fired where
predicted (0.83% / 0.84%) and reached about three quarters of the upper-bound
prediction at both (+0.0040 against +0.0053 plain, +0.0137 against +0.0186
PD).

Read-first check on `v14 − base`, all 13,637 divergent boards: `base` bids
two of a five-card suit in fourth seat after `(1x) - (1y)` with our side
silent, vulnerable, on 13 HCP or fewer, and `v14` does not. `v14` passes on
13,294 (+6,031 / +21,506). The `on_call` check found two other calls: `v14`
doubles on 263 (−108 / −308; all on 12-13 HCP, the takeout double outranks
the pass once the overcall is barred) and bids a different two-level suit on
80 (−265 / −131). Neither was anticipated in the lane note; both are small.

Breakdowns, `v14 − base`, across both cells (boards, plain / PD IMPs):

- Cell: ns 6,793 (+2,407 / +9,865); both 6,844 (+3,251 / +11,202).
- RHO's response: a suit 8,325 (+2,037 / +6,949);
  `1NT` 5,312 (+3,621 / +14,118).
- HCP: 8 or fewer 299 (−123 / +197); 9: 2,220 (+75 / +2,819);
  10: 4,920 (+2,591 / +9,047); 11: 3,407 (+2,329 / +6,529);
  12: 1,463 (+524 / +1,887); 13: 1,328 (+262 / +588).
- Suit `base` bid: `2♣` 4,386 (+3,243 / +7,582); `2♦` 3,933 (+1,145 / +4,557);
  `2♥` 4,128 (+1,112 / +6,355); `2♠` 1,190 (+158 / +2,573).
- Partner over `base`'s overcall: pass 10,375 (+5,495 / +16,780);
  raise 3,246 (+179 / +4,273); other 16 (−16 / +14).
- How `base`'s auction ended: our contract undoubled 4,158 (+4,555 / +22,801);
  our contract doubled 1,270 (+4,905 / +6,235);
  their contract, lower than the arm's 2,987 (−1,172 / +1,051);
  their contract, the same as the arm's 342 (+150 / +195);
  their contract, higher than the arm's 3,882 (−431 / −3,417);
  their contract where the arm ends in ours 998 (−2,349 / −5,798).

The step `v12 − v14` is the 12 and 13 HCP hands bidding: 2,791 boards
(−786 / −2,475), the exact mirror of the 12 and 13 rows above (12: 1,463,
−524 / −1,887; 13: 1,328, −262 / −588). Where `v12` overcalls, `v14` passes
on 2,506 (−885 / −2,752 for the step), doubles on 263 (+108 / +308), and bids
a six-card or longer suit on 22 (−9 / −31).

Reading (agent's): the gain is `base`'s own contracts, which the pass avoids
(5,428 boards, +9,460 / +29,036), most of all the doubled ones (+3.9 plain
IMPs a board); the cost is where they declare under both arms (7,211 boards,
−1,453 / −2,171) and where the arm's later action lands us in a contract
anyway (998 boards, −2,349 / −5,798).
Every HCP class from 10 to 13 gains from the pass, and 13 still gains, so the
floor may belong above 14; the trace at the anchor had 14 or more at
+60 / +170 for the net's pass on 49 boards at both, too few to say. A `v16`
arm is a possible follow-up, proposal only, not queued. Over `1NT` the pass
gains more per board than over a suit response. Where partner raised the
overcall (3,246 boards) the pass is flat on plain.

### The vulnerable five-card floor, flipped 2026-12-21

Decided 2026-12-21 by jdh8 on the pre-registered rule's proposal:
`sandwich_overcall_five_vulnerable = Some(14)` is the crate default (was
`None`); `None` restores it. Vulnerable, fourth seat after `(1x) - (1y)` with
our side silent, a two-level overcall on exactly five cards needs 14 HCP; six
cards, one-level overcalls, the direct seat and not-vulnerable hands keep the
rule (for example, `K94.Q7.J82.AQ954` passes over `(1♦) - (1♥)`). In A/B
`sandwich-overcall` (819,200 boards a cell, cells ns and both, ladder vs
BBA), `v14` won plain 2/2 at +0.0029 ±0.0011 / +0.0040 ±0.0013 (ns / both)
and PD 2/2 at +0.0120 ±0.0014 / +0.0137 ±0.0017; the step `v12 − v14` did not
win (plain −0.0003 ±0.0005 / −0.0006 ±0.0006). With the overcall barred, the
hand's other calls come up: in the A/B `v14` doubled on 263 boards
(−108 / −308) and bid another two-level suit on 80 (−265 / −131); both are
inside the measured result.

The ladder arms (`american_instinct()`, `strawberry_instinct()`) move by
design; `american()` should not. Identity run `smoke-two-ladder-flips`
(`scripts/smoke-identity.sh`, arm `default`, 400,000 boards, seed 1, this
flip and `passed_opening_double_high_floor_short` on together, control
`b043809d`) read IDENTICAL on 2026-12-22: `american()` does not move. The
next BBA anchor is queued behind it as `anchor-two-ladder-flips`.

The unit test
`sandwich_overcall_five_vulnerable_passes_a_light_five_card_suit` asserts the
new default and builds its off arm. Because `bba-gen` flags only override
when given, the runner's `base` arm is no longer the off arm at HEAD; rerun
from a pre-flip checkout. Whether the floor belongs above 14 is measured next
(jdh8, same day; recorded below).

### A/B `sandwich-overcall-16` (queued 2026-12-21)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-sandwich-overcall-16.sh`, results
`ab-results/sandwich-overcall-16`; read 2026-12-22 (below). Ladder vs BBA (`--our-floor american-instinct` on both arms), one
fresh seed, 3,276,800 boards per arm per cell, cells ns and both only. Arms:
`base` (the default, `Some(14)`) and `v16`
(`--ns-sandwich-overcall-five-vulnerable 16`): the 14 and 15 HCP hands pass.
About 3.5 hours.

Motivation: in `sandwich-overcall`, the pass beat the overcall in every HCP
class it reached; plain gain per divergent board was +0.53 at 10 HCP, +0.68
at 11, +0.36 at 12, +0.20 at 13, falling but not at zero, and 14 was the
highest floor measured. At the anchor `34b72969`, the net passes 230 of the
ladder's 693 vulnerable five-card overcalls on 14 HCP or more in this seat.
jdh8 asked for the arm (2026-12-21).

Sizing and prediction: four times the boards of the first run because the
expected effect is small. `v16` is predicted to fire on about 0.2% of boards
(about 6,500 a cell), with plain between −0.0002 and +0.0002 IMPs/board
against a half-width of about 0.0003; the likely read is a wash.

Pre-registered decision rule (agent's proposal; jdh8 may replace it before
the read; the flip is jdh8's and owes `scripts/smoke-identity.sh` with
`default`):

- `v16` wins plain in both cells: `Some(16)` is proposed.
- Anything else: the default stays `Some(14)` and the lane closes.

Read first: every divergent board parts where `base` bids two of a five-card
suit and `v16` does not, fourth seat after `(1x) - (1y)`, our side silent,
vulnerable, 14 or 15 HCP; report what `v16` calls (a double or another suit
may outrank the pass). Breakdowns owed: by cell, HCP 14 / 15, RHO's response
(suit or `1NT`), `v16`'s call, and how `base`'s auction ended.

Read 2026-12-22 (pueue 30, seed 1797894778277824977, 3,276,800 boards a cell,
the queue snapshot `e77719c3`, unsigned twin of `f2627ded`).

`v16 - base`: ns fired 3,074 (0.09%), plain -0.0005 +-0.0002 (-1,761 IMPs,
`loss`), PD -0.0006 +-0.0002 (-1,804, `loss`); both fired 3,082 (0.09%),
plain -0.0006 +-0.0002 (-1,934, `loss`), PD -0.0005 +-0.0003 (-1,636,
`loss`), about -0.6 IMPs per fired board. Against the prediction (about 0.2%
fired and a wash between -0.0002 and +0.0002), fired came in at half the
predicted rate and the effect was a clear loss: the downward trend of the
pass's gain from 10 to 13 HCP crossed zero by 14.

Read first held: every divergent board parts where `base` overcalls two of a
suit (`2♣` 955 / 959, `2♦` 917 / 918, `2♥` 951 / 953, `2♠` 251 / 252 at ns /
both) on 14 or 15 HCP. `v16` passes on 2,306 / 2,305, doubles on 753 / 762,
and bids another two-level suit on 15 / 15.

Every class loses plain except `base`'s doubled contracts, which the pass
avoids; both HCP classes lose at about the same rate per board (-0.57 / -0.58
at ns). Most of the overcall's value is on boards they
declare (`base` ends theirs: -1,361 / -1,867 plain for the pass). Its own contracts are a plain loss for the pass but a PD gain, the usual
doubling picture. Breakdowns (boards, plain / PD IMPs for `v16`):

| Slice | ns boards | ns plain / PD | both boards | both plain / PD |
| --- | ---: | ---: | ---: | ---: |
| HCP 14 | 1,971 | -1,120 / -1,253 | 1,983 | -1,262 / -1,181 |
| HCP 15 | 1,103 | -641 / -551 | 1,099 | -672 / -455 |
| RHO `1♥` | 493 | -318 / -495 | 494 | -504 / -606 |
| RHO `1♠` | 1,306 | -357 / -853 | 1,311 | -552 / -984 |
| RHO `1NT` | 1,275 | -1,086 / -456 | 1,277 | -878 / -46 |
| `v16` passes | 2,306 | -1,122 / -892 | 2,305 | -1,120 / -575 |
| `v16` doubles | 753 | -625 / -913 | 762 | -791 / -1,053 |
| `base` ends theirs | 1,932 | -1,361 / -3,957 | 1,902 | -1,867 / -4,388 |
| `base` ends ours undoubled | 910 | -871 / +1,465 | 935 | -479 / +2,105 |
| `base` ends ours doubled | 232 | +471 / +688 | 245 | +412 / +647 |

Verdict under the pre-registered rule: `v16` does not win plain in either
cell (it loses in both), so the default stays `Some(14)` and the lane closes;
a plain loss owes no trace, and there is nothing for jdh8 to flip.

## The vulnerable balancing overcall over their 1NT: traced and authored (2026-12-22)

When they open `1NT` and it is passed round to us with our side silent
(`(1NT) - - ?`, any number of leading passes), the ladder's one overcall rule
bids any five-card suit on 10 to 16 points at the two level. Authored and
queued at jdh8's request (2026-12-22).

### Anchor trace (`f2627ded`)

Snapshot `ab-results/anchor/2026-12-21-e77719c3` (the sixteenth anchor,
`f2627ded`; the directory carries the unsigned twin `e77719c3`), 204,800
boards a cell in cells none and both (409,600 in all), is read in net minus
ladder IMPs (plain / PD) on contract-divergent boards charged to the first
divergent call where the ladder bids two of a suit in this seat and the net
passes:

- Both cell: 383 boards, +567 / +2,097 for the net: five cards 322,
  +470 / +1,766; six cards 59, +86 / +305; seven cards 2, +11 / +26.
- None cell: 369 boards, -155 / +1,016 (the ladder's bid gains plain when not
  vulnerable, so only vulnerable hands are gated).
- At both by suit: spades 92, +174 / +594; hearts 108, +87 / +507; diamonds
  84, +138 / +450; clubs 99, +168 / +546.
- At both, five cards: 5332 124 boards, +255 / +787; other shapes 198,
  +215 / +979.

At both by HCP:

| HCP | boards | plain | PD |
| --- | ---: | ---: | ---: |
| 8 or fewer | 4 | +7 | +29 |
| 9 | 40 | +27 | +202 |
| 10 | 130 | +172 | +681 |
| 11 | 98 | +162 | +523 |
| 12 | 31 | +64 | +179 |
| 13 | 30 | +31 | +150 |
| 14 or more | 50 | +104 | +333 |

None of the ladder's contracts on these boards ends doubled at the table; the
PD figure is the doubles BBA does not make.

### Knob authored

Added to `InstinctProfile`:
`decision.instinct.balancing_overcall_over_notrump_vulnerable: Option<u8>`,
default `None` and byte-identical while off. `Some(n)` makes the two-level
overcall need `n` cards when we are vulnerable in that seat. Not vulnerable,
the direct seat and every other auction keep the rule. Example:
`K94.AQ954.J82.Q7` bids `2♥` after `(1NT) - -` vulnerable on the ladder and
passes under `Some(6)`; `K9.AQ9542.J82.Q7` still bids. It is a clause on the
ladder's overcall rule with no reading change, so the net arm (`american()`)
never runs it and cannot move.

- CLI: `bba-gen --ns-balancing-overcall-over-notrump-vulnerable <CARDS>`.
- Test: `balancing_overcall_over_notrump_vulnerable_passes_five_cards`.

### A/B `balancing-over-notrump` (queued 2026-12-22)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-balancing-over-notrump.sh` (results in
`ab-results/balancing-over-notrump`, about 1.5 hours); the verdict is owed
and is read with `/pueue`. Ladder vs BBA (`--our-floor american-instinct` on
every arm), one fresh seed, 819,200 boards per arm per cell, cells ns and
both only (the clause binds only while we are vulnerable, so none and ew do
not move), arms `base`, `l6` (`Some(6)`), and `l7` (`Some(7)`), with the step
`l7 - l6` read as the six-card suits passing. Plain DD is the verdict and PD
the guard, delta 0.002 IMPs/board, a scorer's verdict is its worst cell;
against BBA a PD loss is recorded and is no veto.

Caveat: the plain gain is modest and the PD gain four times larger; against
BBA plain already holds BBA's real doubles, so the verdict is plain.

Upper-bound prediction from the trace (the net picks its hands and plays its
own continuations): `l6` fires on about 0.16% of boards, +0.0023 / +0.0086
IMPs/board; step `l7 - l6` about 0.03%, +0.0004 / +0.0015.

Pre-registered decision rule (in the runner's header, agent's proposal; jdh8
may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- `l6` wins plain in both cells: `Some(6)` is proposed, unless the step
  `l7 - l6` also wins plain in both, then `Some(7)` is proposed.
- `l6` does not win 2/2 and `l7` does: `Some(7)` is proposed.
- Neither: stays `None`, a recorded opt-in; a plain loss in either cell owes
  a trace first.

### A/B `balancing-over-notrump`: read 2026-12-23

**Setup.** Pueue 7 `balancing-over-notrump`, queue snapshot `a996748c` (a
worktree snapshot of the authoring, not a main commit), runner
`scripts/ab-balancing-over-notrump.sh`, `SEED_BASE=1797963734257459528`,
ladder (`american_instinct()`) vs BBA, 819,200 boards per arm per cell across
the ns and both cells (the two where we are vulnerable) in 1.3 hours. Arms:
`base` (knob `None`: any five-card suit on 10 points overcalls at the two
level in the pass-out seat over their `1NT`), `l6`
(`balancing_overcall_over_notrump_vulnerable = Some(6)`), and `l7`
(`Some(7)`). The same deals and the same divergent boards appear in both cells
(the knob does not depend on their vulnerability); only the scores differ.

**Read-first check.** Held. Every divergent board parts in the pass-out seat
after `P* (1NT) - -`, our side vulnerable, where `base` bids two of a suit.
`l6 - base`: 1,155 divergent boards; the arm passes on 1,151 (all five-card
suits), and on 4 boards with a six-card suit beside a five-card one it bids
the six-card suit instead of `base`'s five-card suit (`AJT85.Q.AQT962.2` bids
`2♦` for `base`'s `2♠`); those four total -5 / -4 at ns and -5 / -4 at both.
No double outranks the pass. `l7 - base`: 1,380 boards, the arm passes on
all. `l7 - l6`: 229 boards, all six-card suits, the arm passes on all. No
seven-card suit diverged.

**Results.** IMPs/board (+- is the 95% half-width; tool verdicts at delta
0.002). Positive favors the first-named arm; fired counts divergent boards.

Pair | Cell | Plain | PD | Verdicts
--- | --- | ---: | ---: | ---
`l6 - base` | ns | +0.0003 +-0.0003 | +0.0055 +-0.0005 | win / win
`l6 - base` | both | +0.0018 +-0.0003 | +0.0072 +-0.0006 | win / win
`l7 - base` | ns | +0.0002 +-0.0003 | +0.0063 +-0.0006 | non-inferior / win
`l7 - base` | both | +0.0021 +-0.0004 | +0.0084 +-0.0007 | win / win
`l7 - l6` | ns | -0.0002 +-0.0001 | +0.0007 +-0.0002 | loss / win
`l7 - l6` | both | +0.0002 +-0.0002 | +0.0012 +-0.0003 | win / win

Divergent boards per cell and raw IMPs (plain / PD):

Pair | Fired | ns IMPs (plain / PD) | both IMPs (plain / PD)
--- | ---: | ---: | ---:
`l6 - base` | 1,155 | +277 / +4,543 | +1,504 / +5,932
`l7 - base` | 1,380 | +123 / +5,143 | +1,702 / +6,920
`l7 - l6` | 229 | -153 / +601 | +198 / +988

The ns plain win of `l6` is thin: +277 IMPs with a half-width of 229 from the
jsonl sum of squares; the tool's interval just clears zero.

**Breakdown.** `l6 - base` (1,155 boards per cell; IMPs plain / PD, with the
plain 95% half-width in parentheses where given). By shape of the five-card
hands: 5332 on 472 boards gives ns +542 (+-135) / +2,458 and both
+1,020 (+-171) / +2,964; other five-card shapes on 679 boards give ns
-260 (+-185) / +2,089 and both +489 (+-208) / +2,972. At ns, the whole plain
gain is the 5332 hands, and the unbalanced five-card hands lose plain there.

By HCP:

HCP | Boards | ns (plain / PD) | both (plain / PD)
---: | ---: | ---: | ---:
8 | 12 | -34 / +28 | -15 / +46
9 | 123 | -105 / +327 | +58 / +513
10 | 393 | +252 / +1,754 | +685 / +2,239
11 | 253 | +18 / +935 | +267 / +1,211
12 | 103 | +78 / +427 | +171 / +541
13 | 103 | +46 / +436 | +132 / +526
14 | 80 | +6 / +284 | +85 / +388
15 | 66 | -15 / +232 | +73 / +337
16 | 22 | +31 / +120 | +48 / +131

The 9-HCP class at ns is the one negative plain class beyond its half-width
(-105 +-84).

By the suit `base` bids:

`base` bid | Boards | ns (plain / PD) | both (plain / PD)
--- | ---: | ---: | ---:
`2♣` | 244 | +107 / +952 | +371 / +1,286
`2♦` | 229 | +200 / +1,125 | +421 / +1,348
`2♥` | 359 | +18 / +1,390 | +381 / +1,758
`2♠` | 323 | -48 / +1,076 | +331 / +1,540

Minors gain plain in both cells; the majors are flat at ns.

By how `base`'s auction ended:

`base` ending | Boards (ns / both) | ns (plain / PD) | both (plain / PD)
--- | ---: | ---: | ---:
Ours undoubled | 980 / 968 | +344 / +4,607 | +1,603 / +6,064
Ours doubled | 6 / 7 | +16 / +47 | +18 / +56
Theirs | 169 / 180 | -83 / -111 | -117 / -188

BBA doubles `base`'s contract on 6 or 7 boards of 1,155: the PD figure is the
doubles BBA does not make. Where `base`'s overcall pushed them on, the
overcall gained (the pass loses 83 to 117 plain).

The step `l7 - l6` (229 six-card boards): ns -153 (+-100) / +601; both
+198 (+-126) / +988. By suit at ns plain: `2♠` 58 boards -100 (+-53), `2♦` 52
-39, `2♣` 54 -7, `2♥` 65 -7; at both plain: `2♥` +106, `2♣` +80, `2♦` +33,
`2♠` -21. Ours undoubled on 172 boards at ns: -187 / +569.

**Against the prediction.** The anchor-trace upper bound predicted `l6` to
fire on 0.16% of boards at +0.0023 / +0.0086 IMPs/board (plain / PD).
Measured: 0.14%, plain +0.0003 (ns) and +0.0018 (both), PD +0.0055 and
+0.0072. The anchor trace was in the both cell only; the both cell reaches
about four fifths of the bound, and ns, which the trace did not sample, a
seventh of it plain. For the step `l7 - l6`, the bound predicted 0.03% at
+0.0004 / +0.0015; measured 0.03%, plain -0.0002 (ns) and +0.0002 (both), PD
+0.0007 and +0.0012.

**Verdict.** `l6` wins plain 2/2 and PD 2/2. The step `l7 - l6` wins plain at
both and loses plain at ns, so it does not win 2/2. Under the pre-registered
rule, `balancing_overcall_over_notrump_vulnerable = Some(6)` is proposed to
jdh8. The knob stays `None` until jdh8 decides. Caveat: the ns plain gain is
+0.0003 with a lower bound at zero; the proposal rests on the both cell and on
PD.

**What is owed.** The flip is jdh8's and owes `scripts/smoke-identity.sh` with
`default`. Nothing is queued. Recorded, not authored: a form that passes only
the 5332 hands, priced from the same jsonl with no new run, gives ns
+542 +-135 plain (+0.0007 IMPs/board) and both +1,020 +-171 (+0.0012), against
`l6`'s +277 and +1,504; it is better at ns and worse at both, 1,562 against
1,781 IMPs over the two cells, so it is not proposed.

### The vulnerable balancing overcall over their 1NT, flipped 2026-12-23

Decided 2026-12-23 by jdh8 on the pre-registered rule's proposal:
`balancing_overcall_over_notrump_vulnerable = Some(6)` (was `None`) is the
default. Vulnerable, in the pass-out seat after `P* (1NT) - -`, the two-level
overcall needs six cards; five-card suits pass. Not vulnerable and the direct
seat keep the rule. For example, `K94.AQ954.J82.Q7` passes `(1NT) - -`
vulnerable; `K9.AQ9542.J82.Q7` still bids `2♥`. A/B `balancing-over-notrump`
(819,200 boards a cell, cells ns and both, ladder vs BBA) carried it: `l6`
plain +0.0003 +-0.0003 / +0.0018 +-0.0003 at ns / both (win 2/2), PD
+0.0055 +-0.0005 / +0.0072 +-0.0006 (win 2/2). The step to seven cards lost
plain at ns (-0.0002 +-0.0001), so six is the floor.

Recorded caveat: the ns plain gain is thin (+277 +-229 IMPs) and is all 5332
hands.

The ladder arms (`american_instinct()`, `strawberry_instinct()`) move by
design; `american()` should not. Identity run `smoke-balancing-flips`
(`scripts/smoke-identity.sh`, arm `default`, 400,000 boards, seed 1, this
flip and `balancing_double_over_raise` on together), read 2026-12-23: MOVED
on 23 of 400,000, none of them after `(1NT) - -`. All 23 follow the net's
double of `(1M) - (2M) - -`, so this knob did not move `american()`; the
pair owed belongs to `balancing_double_over_raise`
([balancing-double.md](balancing-double.md)).
The next BBA anchor is queued behind it as
`anchor-balancing-flips`; it covers all five flips of 2026-12-23 (these
two, `opener_redouble`, `overcall_raise_over_raise`,
`free_notrump_suit_rebid`). `None` restores
the old behavior.

## The overcall ceiling: traced and authored (2026-12-28)

On our side's first action after they opened, as in `(1♦) - (1♠) ?` holding
`K6.AKQJ65.9.Q854` (16 HCP, six hearts), the ladder doubles where the net
bids `2♥`. The ladder's overcall rule bids a five-card suit at the one, two,
or three level on a floor of 8, 10, or 13 points up to 16 points. Length
counts toward points, so 15 HCP with a six-card suit is already above the
ceiling. Above it, the hand falls to the strong takeout double (17 points,
any shape, rule weight 80), planning to bid again. Traced on 2026-12-28 off
the twenty-first anchor while `one-level-defend-pass` (pueue 3) was running,
because the twenty-first worklist recorded "No new trace was made at this
anchor"; jdh8 asked the session to work on the ML opt-out campaign, not for
this lane specifically. Authored as an opt-in knob and queued on 2026-12-28.

### Anchor trace (`4f8f485a`)

Snapshot `ab-results/anchor/2026-12-27-5e95bcf0/`, 204,800 boards a cell in
cells none and both (409,600 in all), is read in net minus ladder IMPs
(plain / PD) from `diff.floor.*.jsonl` on contract-divergent boards charged
to the first divergent call and classed by the roles in the auction (who
opened, what the actor and partner had done, the role of the suit bid, RHO's
last call). Where the net bids a new suit as our side's first action and the
ladder doubles: 688 boards (442 deals), +1,213 / +1,281 (none 388, +496 /
+529; both 300, +717 / +752). Of the 688 boards, 670 are at the cheapest
level and 18 are jumps. The rule's own range (cheapest level, levels one to
three) is 486 boards, +998 / +916; four-level and higher bids are outside
this rule.

By HCP:

- 15 HCP: 126 boards, +187 / +190.
- 16 HCP: 230 boards, +559 / +564.
- 17 HCP: 171 boards, +316 / +345.
- 18 HCP: 64 boards, +69 / +130.
- 19 HCP: 32 boards, +90 / +72.
- 8 to 14 HCP and 20 or more: 65 boards, about flat.

By length of the suit bid:

- Five cards: 342 boards, +680 / +758.
- Six cards: 276 boards, +367 / +433.
- Seven cards: 45 boards, +133 / +105.

By seat:

- Over RHO's one-level response `(1x) - (1y)`: 164 boards, +517 / +425.
- Directly over their three-level opening: 154 boards, +120 / +267.
- Over RHO's two-level response `(1x) - (2y)`: 73 boards, +205 / +165.
- Pass-out seat over one of a suit: 73 boards, +91 / +171.
- Pass-out seat over a two-level opening: 58 boards, +80 / +103.
- Directly over a four-level opening: 43 boards, +80 / +48.

By level in the rule's own range (cheapest level, levels one to three; 486
boards, +998 / +916):

- Level one: 107 boards, +344 / +273.
- Level two: 192 boards, +504 / +473.
- Level three: 187 boards, +150 / +170.

### Knob authored

Authored `decision.instinct.overcall_ceiling: u8`, default `16` and
byte-identical. A larger `n` lets the same overcall rule (same weight, 100,
plus 5 for a major; same five-card suit, same level floors, same seat gates)
bid up to `n` points; the knob is capped at 20. The strong double keeps the
hands above `n`. It is implemented as a second rule for the band 17 to 20
points gated by the knob, so the default table is unchanged. The overcall is
natural with no reading of its own: partner still advances as if facing at
most 16 points. The six-card three-level overcall over RHO's two-level
response (`three_level_overcall_six`) and the strong overcall over RHO's
`1NT` response (`strong_overcall_over_notrump`) keep their own bounds. It is
a ladder rule with no reading change; `american()` runs the ladder only as
the constructive floor, so it is expected not to move, and identity run
`smoke-ceiling-and-unusual-raise` (`scripts/smoke-identity.sh`, both arms,
400,000 boards each, seed 1, control `490f0d35`) read 2026-12-28 (pueue 4):
IDENTICAL on both arms.

Known gap: nothing was authored for partner's advance facing the stronger
overcall or for the overcaller's second call with 17 to 20 points. If the
arm loses, those unauthored continuations are the first suspects.

- CLI: `bba-gen --ns-overcall-ceiling <POINTS>`.
- Test: `overcall_ceiling_overcalls_above_sixteen_points`.

### A/B `overcall-ceiling` (queued 2026-12-28)

Queued on 2026-12-28 through `scripts/queue-ab.sh` as pueue 5 with runner
`scripts/ab-overcall-ceiling.sh` (results in `ab-results/overcall-ceiling`).
Ladder vs BBA (`--our-floor american-instinct` on every arm), one fresh seed,
1,638,400 boards per arm per cell, four cells (none, ns, ew, both), arms
`base` (16), `c18`, and `c20`, diffs `c18 - base`, `c20 - base`, and
`c20 - c18`. Plain DD is the verdict and PD the guard, delta 0.002
IMPs/board, a scorer's verdict is its worst cell; against BBA a PD loss is
recorded and is no veto. Read 2026-12-29, at the end of this note.

Prediction from the trace (upper bound, since the net picks its hands and
the knob bids on every hand in the band): `c20` +0.0024 / +0.0022
IMPs/board, most of it by `c18`; plain half-width about 0.0003.

Pre-registered decision rule (in the runner's header, the agent's proposal;
jdh8 may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- `c20` wins plain 4/4 and the step `c20 - c18` loses plain in no cell: `20`
  is proposed.
- Otherwise, `c18` wins plain 4/4: `18` is proposed.
- Otherwise, the knob stays `16`, a recorded opt-in; a plain loss in any cell
  owes a trace of the worst boards by class first (level of the overcall,
  seat, suit length).

### The notrump advance: authored (2026-12-28), read 2026-12-29

A/B `overcall-ceiling` (pueue 5) was inspected before completion; only cells
`none` and `ns` were done (1,638,400 boards each), so these are interim
numbers, not that run's read. `c18 - base` parted on 8,671 boards for +6,701
plain IMPs. Grouped by how the arm's auction continued after the overcall,
plus boards whose first divergence was not "arm bids a suit where base
doubles" (boards, plain IMPs):

| Class                                       |          none |          ns |
| ------------------------------------------- | ------------: | ----------: |
| Overcall passed out                         |   1,088, -877 | 1,105, -279 |
| Partner passed, they bid, overcaller passed |     797, +215 |   696, +692 |
| Partner passed, they bid, overcaller acted  |     600, +460 |   576, +220 |
| Partner advanced, overcaller passed         |     609, +846 | 564, +1,403 |
| Partner advanced, overcaller acted          |     418, +845 |   343, +985 |
| Not "arm bids a suit where base doubles"    | 1,067, +1,091 | 808, +1,100 |

The overcaller's second call is not a suspect (every class with a second turn
is positive); the only losing class is the passed-out overcall. Within the
passed-out boards, partner holds 8 HCP or more on 586 boards, -2,033 plain
over the two cells, losing at every level and support length; on 188 of them
(-978) `base`'s double was passed out for penalty, which is the price of
overcalling instead of doubling and which no advance recovers; that leaves
398 boards, -1,055. Example: `(1♥) - - 2♦ - -` passed out with
`AKJT.9842.63.Q82` facing `Q5.K7.AKQT52.K63`. Also seen and left unauthored:
some three-level losses are the overcall's own scope, e.g. `(3♣) 3♠` on
`J9763.AKQ4.K54.A` loses the heart fit the double finds.

The ladder had no notrump advance of an overcall at all (it advances by
raising, a new suit, or the cue). Authored
`decision.instinct.overcall_notrump_advance: Option<u8>`, default `None`,
byte-identical (every new rule is gated on the knob). Under `Some(n)`, when
they opened in a suit, partner's non-jump suit bid at the two or three level
is our side's only action, RHO passed, we hold a stopper in every suit they
bid, and we hold at most two cards in partner's major (any number in a
minor): over a two-level overcall, bid `2NT` on `n` to `n + 4` HCP and `3NT`
on `n + 5`; over a three-level overcall, bid `3NT` on `n + 2`. Rule weight is
115, below the point-count raises (120). The overcaller's answer to `2NT`
with RHO passing is `3NT` on 15 points (weight 120), three of a six-card suit
below 15 points (weight 110), otherwise pass. The call is natural, not
forcing, carries no alert, and has no reading of its own: the advance
projects nothing (checked: `(1♥) - - 2♦ - 2NT` reads partner as
unconstrained, so no reader takes it as unusual for the minors).

It is its own knob rather than a clause of `overcall_ceiling` so that it can
be priced at ceiling 16 too. Contested tails (they double or bid over `2NT`)
fall to the existing ladder; nothing there is forcing. CLI:
`bba-gen --ns-overcall-notrump-advance <HCP>`. Test:
`overcall_notrump_advance_bids_notrump_on_a_stopper`. No BBA card row: the
call is natural.

A/B `overcall-notrump-advance` was queued 2026-12-28 through
`scripts/queue-ab.sh` with runner `scripts/ab-overcall-notrump-advance.sh`
(results in `ab-results/overcall-notrump-advance`), pueue 8. Ladder
vs BBA (`--our-floor american-instinct` on every arm), one fresh seed,
1,638,400 boards per arm per cell, four cells. Six arms: `base` (ceiling 16),
`a8` (16 with the advance at 8), `c18`, `c18a8`, `c20`, `c20a8`. Diffs:
`a8 - base`, `c18a8 - c18`, `c20a8 - c20`, `c18a8 - base`, `c20a8 - base`,
`c20a8 - c18a8`. Plain DD is the verdict, PD the guard, delta 0.002
IMPs/board, a scorer's verdict is its worst cell; against BBA a PD loss is
recorded and is no veto. No prediction: the trace bounds the loss the advance
could recover (about +0.0003 IMPs/board at `c18`), not what bidding notrump
on every such hand costs. Pre-registered decision rule (in the runner's
header; the agent's proposal, jdh8 may replace it before the read; a flip is
jdh8's and owes `scripts/smoke-identity.sh` with `default`):

- The advance, per ceiling: it goes with that ceiling if its pair
  (`a8 - base`, `c18a8 - c18`, `c20a8 - c20`) wins plain 4/4; a pair that
  loses plain in any cell owes a trace by class first (`2NT` passed, `2NT`
  raised to `3NT`, the direct `3NT` over a two-level overcall, `3NT` over a
  three-level overcall; by HCP and suit rank); anything else, the advance
  stays off at that ceiling, a recorded opt-in.
- The ceiling: each ceiling enters with the advance if its pair won and
  without it otherwise, and the `overcall-ceiling` rule applies to those
  configurations: 20 is proposed if its configuration wins plain 4/4 against
  `base` and its step over 18's configuration loses plain in no cell;
  otherwise 18 if its configuration wins plain 4/4; otherwise 16.
- `a8 - base` winning plain 4/4 proposes `Some(8)` whatever the ceiling.

Identity run: `smoke-overcall-notrump-advance` (`scripts/smoke-identity.sh`,
both arms, 400,000 boards each, seed 1, control `7f824c69`), pueue 7, read
2026-12-29: IDENTICAL on `american()` and on the ladder. The A/B was read
2026-12-29 ("A/B `overcall-notrump-advance`: read 2026-12-29", at the end of
this note): the advance stays off. This run
supersedes `overcall-ceiling` for the ceiling proposal only if jdh8 says so;
`overcall-ceiling` is still read on its own rule.

### The doubler's suit in the contested tail: traced and authored (2026-12-28), read 2026-12-30

Defensive bidding is thinly charted, so experiments are expected to support
departures from mainstream theory; the worry (jdh8, 2026-12-28) is that such
a verdict prices our own bidding or BBA's instead of bridge. An overcall
ceiling above 16 is such a departure: the textbook line is to double first
and then bid the suit.

A/B `overcall-ceiling` (pueue 5) had finished across all four cells,
1,638,400 boards a cell. This is a trace, not that run's read, which is still
owed. `c18 - base` parts on 17,381 boards, +8,292 plain / +1,422 PD IMPs. On
the 13,586 boards whose first divergent call is `c18` bidding a suit where
`base` doubles (+5,448 plain / +4,948 PD), the split by what `base`'s doubler
did at its second turn is:

| class | boards | plain IMPs | PD IMPs |
| --- | ---: | ---: | ---: |
| Bids a suit | 4,074 | -4,217 | -1,131 |
| Doubles again | 3,640 | +5,598 | +6,726 |
| Passes | 3,705 | +6,945 | +5,335 |
| No second turn | 2,167 | -2,878 | -5,982 |

Where the ladder plays double-then-bid, the higher ceiling loses; its whole
gain sits where the doubler never names its suit.

In the code, `doubler_new_suit` fires only on `X - advance -`, with both
opponents silent. With partner silent, `we_have_not_bid` still holds (a
double is not a bid), so the overcall rule runs at the doubler's second turn
at weight 100, above the takeout double (90 on shape, 80 on 17 points), and
its 16-point ceiling bars the hand that doubled as too strong. Over
`(1♠) X (2♠) - -`, a 13-point doubler may bid a five-card suit and a 17-point
one may not: it doubles again, or passes when a second-double floor blocks
the double. Once partner has bid and an opponent bids again, the doubler has no rule for
its own suit at all.

The split is post hoc, conditioned on a later call of the control arm, and
confounded: the contested tail is also where naming the suit early should
pay. It localises the question; it does not settle it.

The split of all 17,381 boards of `c18 - base` by which side declares in each
arm is:

| `c18` / `base` declarer | boards | plain IMPs | PD IMPs |
| --- | ---: | ---: | ---: |
| We / we | 6,560 | +7,283 | +10,544 |
| We / they | 5,822 | -5,677 | -23,470 |
| They / they | 2,778 | +3,322 | +2,300 |
| They / we | 2,221 | +3,364 | +12,048 |

On the they / they boards, BBA declares in both arms and lands in a worse
contract after the overcall, accounting for 3,322 of the 8,292 plain IMPs. No
row for an overcall's strength range was found in `src/bidding/card.rs`, so
BBA probably reads a 17 or 18 point overcall on its own range; that share is
conditional on BBA. On the we / they boards, we buy 5,822 contracts BBA would
otherwise declare, and BBA doubles 588 of them. For `c20 - c18` (8,364
boards, +1,034 plain / -3,669 PD), the we / they class is 3,045 boards,
-3,678 / -12,915.

The authored knob is
`decision.instinct.doubler_new_suit_contested: Option<u8>`, default `None`,
byte-identical (the one new predicate is false while the knob is `None`).
Under `Some(n)`, the doubler bids a five-card or longer suit neither side has
named, at the cheapest level up to three, on `n` points, when our takeout
double of their suit bid was our side's first action, they had bid no notrump
before it, nobody has doubled or redoubled since, and either LHO bid and
partner passed (`(1♠) X (2♠) - - 3♦`) or partner bid another suit and an
opponent bid (`(1♠) X - 2♣ (2♠) 3♦`, `(1♠) X (2♠) 3♣ - 3♦`). Partner's pass
over LHO's pass (`(1♠) X - - (2♣)`) is a penalty pass and is excluded. The
floor is in points with length included, the overcall rule's own count, not
HCP as in `doubler_new_suit`: 17 is exactly the first hand the default
ceiling sends to the double, so at 17 the knob is the complement of the
overcall band. It joins the existing rule of `doubler_new_suit` at weight 110
(plus the major bonus), above the overcall rule (100) and the second double
(90 / 80); notrump with a stopper and game values (140) and the point-count
raises of partner's suit (120) still come first. The bid is natural, with no
alert, no reading of its own, and no BBA card row. The CLI flag is
`bba-gen --ns-doubler-new-suit-contested <POINTS>`, and the test is
`doubler_new_suit_contested_bids_the_suit_over_their_bid`.

The following were left unauthored, each a candidate if the read asks for it:
a floor that rises with the level; a gate that keeps the second double for a
hand with a four-card unbid major (the mainstream preference; the overcall
rule the 13 to 16 point doubler already uses at this turn has no such gate
either); the doubler's third turn; and the tails after a redouble or a double
of partner's advance.

The same change also corrected the comment above the rule, which called
`preempt_advance_new_suit` and `doubler_new_suit` "default off"; they have
been `Some(9)` and `Some(15)`.

A/B `doubler-new-suit-contested` was queued 2026-12-28 through
`scripts/queue-ab.sh` with runner `scripts/ab-doubler-new-suit-contested.sh`
(results in `ab-results/doubler-new-suit-contested`), pueue 10. It runs
ladder vs BBA (`--our-floor american-instinct` on every arm) on one fresh
seed, at 1,638,400 boards per arm per cell across four cells. The six arms
are `base` (ceiling 16), `t17` (16 with the knob at 17), `c18`, `c18t17`,
`c20`, and `c20t17`. The diffs are `t17 - base`, `c18t17 - t17`,
`c20t17 - t17`, `c20t17 - c18t17`, `c18t17 - c18`, and `c20t17 - c20`. Plain
DD is the verdict, PD is the guard, the delta is 0.002 IMPs/board, and a
scorer's verdict is its worst cell; against BBA a PD loss is recorded and is
no veto. There is no prediction. Under ceilings 18 and 20 the overcall rule
already covers 17 to 18 (to 20) points while partner is silent, so there the
knob adds only the hands above the ceiling and the tails where partner has
bid.

The pre-registered decision rule is in the runner's header (the agent's
proposal, which jdh8 may replace before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- The tail (`t17 - base`): `Some(17)` is proposed if it wins plain 4/4. A
  plain loss in any cell owes a trace by class first (partner silent against
  partner having bid; the level of our bid; five cards against six; a
  four-card unbid major held). In any other outcome, the knob stays off, a
  recorded opt-in.
- The ceiling against the completed control (`c18t17 - t17`, `c20t17 - t17`)
  is the question the run exists for. If the tail won, a ceiling is supported
  only if its diff here wins plain 4/4, and 20 only if `c20t17 - c18t17` also
  loses plain in no cell; a ceiling whose win over `base` does not survive
  this diff was pricing the ladder's missing rule, and stays at 16. If the
  tail did not win, the ceilings are read on `overcall-ceiling` and
  `overcall-notrump-advance` as registered there, and this run records only
  that the double-then-bid line is no better in the ladder.
- `c18t17 - c18` and `c20t17 - c20` are reported to record what the tail is
  worth under a ceiling that already overcalls most of its hands.

Identity run `smoke-doubler-new-suit-contested` (`scripts/smoke-identity.sh`,
both arms, 400,000 boards each, seed 1, control `7f5c7dd6`), pueue 9, read
2026-12-29: IDENTICAL on `american()` and on the ladder. The A/B was read
2026-12-30 (the knob stays `None`): see "A/B `doubler-new-suit-contested`:
read 2026-12-30" at the end of this note.

**Adopted by jdh8 2026-12-30** (now item 10 of the checklist in
[measurement.md](../measurement.md#the-checklist)). A win that contradicts mainstream
theory owes the trace a loss already owes, with the two splits above (by
declaring side in each arm; by what the control arm did on the mainstream
line), and flips only against a control whose mainstream line is complete,
interfered tails included. Until then its ledger row is marked conditional.
BEN cannot stand in for this per lane: at about 100,000 boards a cell its
interval is near ±0.004 IMPs/board, and these lanes move a cell by +0.0003 to
+0.0025.

### A/B `overcall-ceiling`: read 2026-12-29

Pueue 5, snapshot `c25e93d1` (queue's frozen checkout of authoring commit
`2da8a73e`), `SEED_BASE` `1798449768213836436`, 1,638,400 boards per arm per
cell, four cells, ladder vs BBA; arms `base` (ceiling `16`), `c18`, `c20`.
Upper-bound prediction: `c20` +0.0024 / +0.0022 IMPs/board, most by `c18`.
Number pairs are plain / PD IMPs; table is IMPs/board ±95% (total IMPs).

| pair | cell | fired | plain IMPs/board ±95% (IMPs) | PD IMPs/board ±95% (IMPs) | verdicts (plain / PD) |
| --- | --- | ---: | ---: | ---: | --- |
| c18 − base | none | 4,579 | +0.0016 ±0.0005 (+2,580) | +0.0006 ±0.0006 (+1,036) | win / win |
| c18 − base | ns | 4,092 | +0.0025 ±0.0006 (+4,121) | +0.0017 ±0.0006 (+2,757) | win / win |
| c18 − base | ew | 4,566 | −0.0003 ±0.0006 (−419) | −0.0015 ±0.0007 (−2,532) | non-inferior / loss |
| c18 − base | both | 4,144 | +0.0012 ±0.0006 (+2,010) | +0.0001 ±0.0007 (+161) | win / non-inferior |
| c20 − base | none | 6,767 | +0.0020 ±0.0006 (+3,270) | +0.0004 ±0.0007 (+582) | win / non-inferior |
| c20 − base | ns | 6,078 | +0.0033 ±0.0007 (+5,334) | +0.0017 ±0.0008 (+2,801) | win / win |
| c20 − base | ew | 6,757 | −0.0008 ±0.0007 (−1,277) | −0.0028 ±0.0008 (−4,553) | loss / loss |
| c20 − base | both | 6,143 | +0.0012 ±0.0008 (+1,999) | −0.0007 ±0.0008 (−1,077) | win / non-inferior |
| c20 − c18 | none | 2,188 | +0.0004 ±0.0003 (+690) | −0.0003 ±0.0004 (−454) | win / non-inferior |
| c20 − c18 | ns | 1,986 | +0.0007 ±0.0004 (+1,213) | +0.0000 ±0.0004 (+44) | win / non-inferior |
| c20 − c18 | ew | 2,191 | −0.0005 ±0.0004 (−858) | −0.0012 ±0.0005 (−2,021) | loss / loss |
| c20 − c18 | both | 1,999 | −0.0000 ±0.0004 (−11) | −0.0008 ±0.0005 (−1,238) | non-inferior / loss |

Pre-registered rule verdict: third branch. `c20` loses plain at ew (not 4/4);
`c18` wins plain at none, ns, and both but is non-inferior at ew (-0.0009 to
+0.0003, not 4/4). The knob stays `16`, a recorded opt-in. PD (recorded, no
veto against BBA): `c18` and `c20` lose at ew; `c20 - c18` loses at ew and
both. Pooled over four cells: `c18 - base` 17,381 boards, +8,292 / +1,422
(+0.0013 plain vs +0.0024 upper bound for `c20`); `c20 - base` 25,745, +9,326
/ -2,247 (+0.0014 plain); `c20 - c18` 8,364, +1,034 / -3,669.

The read-first check did not fully hold: not every divergent board parts where
the arm bids a suit and `base` doubles as our side's first action. Classes by
first divergent call (`c18 - base`, then `c20 - base`, boards and plain / PD):
suit where `base` doubles, first action (intended) 11,477, +3,485 / +4,249
(`c20` 15,636, +1,793 / +2,790); suit where `base` passes, first action (`base`
is above 16 points and double is barred, so it passes; not anticipated in the
lane note) 2,300, +1,929 / -1,820 (`c20` 2,886, +2,924 / -1,828); suit where
`base` bids notrump, first action (not anticipated: higher ceiling's overcall
outranks notrump) 758, +565 / +367 for both arms (same boards), with 432 (+719
/ +394) at one level (`base` overcalls `1NT`) and 283 (-223 / -121) at three
level (`base` bids `3NT`); later turn after our side has acted 2,846, +2,313 /
-1,374 (`c20` 6,465, +4,044 / -3,576). Intended boards carry under half of
`c18`'s plain gain (+3,485 of +8,292) and a fifth of `c20`'s (+1,793 of
+9,326). The trace in "The doubler's suit in the contested tail" counted
13,586 boards for `c18` bidding a suit where `base` doubles; this read counts
11,477 by requiring our side to be silent first (different definitions).

Intended-class breakdowns, four cells pooled (`c18 - base`, then `c20 - base`):

- Cell: `c18` none 3,012 (+981 / +1,528), ns 2,722 (+2,382 / +2,483), ew 3,002
  (-754 / -464), both 2,741 (+876 / +702); `c20` none 4,140 (+712 / +1,420),
  ns 3,668 (+2,617 / +2,573), ew 4,132 (-2,021 / -1,467), both 3,696 (+485 /
  +264).
- Level: `c18` one 2,501 (+3,565 / +3,125), two 4,500 (+2,801 / +2,727), three
  4,476 (-2,881 / -1,603); `c20` one 3,564 (+4,714 / +4,474), two 5,833 (+2,314
  / +2,076), three 6,239 (-5,235 / -3,760).
- Suit length: `c18` five 8,289 (+652 / +993), six or more 3,188 (+2,833 /
  +3,256); `c20` five 11,519 (-1,889 / -911), six or more 4,117 (+3,682 /
  +3,701).
- Points band: 17 to 18 is `c18 - base` (11,477, +3,485 / +4,249); 19 to 20 is
  `c20 - c18` intended class (4,159, -1,692 / -1,459; ew 1,130, -1,267 /
  -1,003; ns is the only positive cell, 946, +235 / +90).
- Overcaller HCP (`c20 - base`): 15: 1,334 (+2,323 / +2,233); 16: 3,829 (+1,646
  / +1,828); 17: 5,241 (+797 / +1,801); 18: 2,885 (-918 / -1,137); 19: 1,768
  (-1,416 / -1,318); 20: 579 (-639 / -617).
- Seat: `c18` over RHO's response 4,432 (+6,298 / +5,478), pass-out 4,910
  (-1,208 / -320), direct 1,585 (-1,963 / -1,116), other 550 (+358 / +207);
  `c20` over RHO's response 5,708 (+7,756 / +6,974), pass-out 6,910 (-3,069 /
  -2,411), direct 2,338 (-3,485 / -2,261), other 680 (+591 / +488). Direct is
  almost all three-level (1,533 of `c18`'s 1,585); no board of the class
  parts in the direct seat over their one-level opening.
- Auction ending: `c18` passed out 3,592 (-6,227 / -7,698), our partscore 1,768
  (-49 / -1,649), our game 2,758 (+5,005 / +3,244), they bid on 3,359 (+4,756 /
  +10,352); `c20` passed out 5,248 (-10,172 / -11,882), our partscore 2,315
  (+278 / -1,677), our game 3,959 (+6,154 / +3,260), they bid on 4,114 (+5,533
  / +13,089).

Trace for the plain loss (`c20` and `c20 - c18` at ew), intended class by
their opening level (`c20 - base`, ew noted): one-level 10,534, +11,095 /
+10,119 (none 2,661, +2,728 / +2,807; ns 2,603, +3,611 / +3,169; ew 2,652,
+2,099 / +1,998; both 2,618, +2,657 / +2,145) and `c18` 7,877, +8,991 / +8,039
(ew 1,962, +1,826 / +1,579), both positive in every cell; two-level 2,325,
-5,206 / -4,413 (ew 560, -1,660 / -1,499) and `c18` 1,748, -3,461 / -2,489,
both negative in every cell; three-level 2,777, -4,096 / -2,916 (ew 920,
-2,460 / -1,966; none 898, -986 / -671; both 491, -608 / -486; ns 468, -42 /
+207) and `c18` 1,852, -2,045 / -1,301. Largest losing classes of `c20 - base`
by seat and level: three-level pass-out over two-level, as in `(2♥) - - 3♣`
(1,371, -4,298 / -4,089); three-level direct over three-level, as in
`(3♣) 3♥` (2,286, -3,389 / -2,269; ew 796, -2,062 / -1,553); two-level
pass-out over two-level, as in `(2♥) - - 2♠` (646, -1,015 / -727). Over
one-level openings, only the two-level pass-out overcall is not clearly
positive (2,256, -102 / -244; `c18` 1,655, +266 / +213). At ew we are not
vulnerable and they are; ew has more three-level-opening boards (920 vs 468 at
ns) and passed-out overcalls cost most there (1,377, -3,923 / -4,447).

Reading (agent's): the upper bound came from the anchor trace, where one-level
openings carried the gain and three-level openings were a small plus; the run
agrees on sign over one-level openings and finds that over their preempts the
overcall on every hand of the band loses, where the double is the better call.
The losing ending in every cell is the overcall passed out, the gap
`overcall_notrump_advance` (A/B `overcall-notrump-advance`, pueue 8) was
authored for; the split in "The doubler's suit in the contested tail" (A/B
`doubler-new-suit-contested`, pueue 10) asks whether the gain over one-level
openings survives a completed control. Post-hoc idea, unauthored, proposal
only: confine the raised ceiling to their one-level openings; it is post hoc
and conditional on those two runs, so nothing is queued for it.

The decision stays as the rule gives it: `overcall_ceiling` remains `16`,
opt-in; no flip is proposed and no identity run is owed. The six-arm runs
(pueue 8 and 10) re-measure the ceiling under their own rules.

### The ceiling over their one-level openings only: authored (2026-12-29), read 2026-12-30

On 2026-12-29 jdh8 asked to author the post-hoc idea above: confine the raised
overcall ceiling to their one-level openings. An `Option` beside the ceiling,
not a switch, lets the cap take any value (17 is a possible later arm):
`decision.instinct.overcall_ceiling_over_preempt: Option<u8>`, default `None`,
byte-identical (`None` reads `overcall_ceiling` as before). Under `Some(n)`,
the ceiling is `n` whenever their opening is not one-level (`1NT` counts as
one-level): `overcall_ceiling = 18` with `Some(16)` bids `(1♦) - (1♠) 2♥` on 18
points, but doubles `(2♥) - -` with `AK.4.AJ954.AJ643` (18 points) where
ceiling 18 alone bids `3♦`. No alert, reading change, or BBA card row
(natural); `three_level_overcall_six` and `strong_overcall_over_notrump` keep
their bounds. CLI `bba-gen --ns-overcall-ceiling-over-preempt <POINTS>`;
test `overcall_ceiling_over_preempt_caps_only_their_higher_openings`.

In-sample (`overcall-ceiling`, all divergent boards, every class, not only
suit-against-double, split by their opening's level), one-level plain / PD
IMPs/board: `c18 - base` none +0.0021 / +0.0011, ns +0.0026 / +0.0017, ew
+0.0014 / +0.0002, both +0.0019 / +0.0008; `c20 - base` none +0.0029 / +0.0013,
ns +0.0036 / +0.0020, ew +0.0018 / -0.0001, both +0.0024 / +0.0005; step
`c20 - c18` none +0.0009 / +0.0002, ns +0.0010 / +0.0003, ew +0.0004 / -0.0002,
both +0.0005 / -0.0003. Over their higher openings every cell is negative for
all three pairs (`c18 - base` total IMPs: none -809 / -722, ns -162 / -12, ew
-2,705 / -2,785, both -1,141 / -1,184). Chosen after the read, the fresh seed
is expected to give less; it is the confirmation the post-hoc split owes.

A/B `overcall-ceiling-over-preempt` queued 2026-12-29 via `scripts/queue-ab.sh`
as pueue 12 (`scripts/ab-overcall-ceiling-over-preempt.sh`, results
`ab-results/overcall-ceiling-over-preempt`): ladder vs BBA, one fresh seed,
1,638,400 boards/arm/cell, four cells. Arms `base` (16), `c18p16` (18, cap 16),
`c20p16` (20, cap 16); diffs `c18p16 - base`, `c20p16 - base`,
`c20p16 - c18p16`. Plain DD verdict, PD guard, delta 0.002 IMPs/board, worst
cell per scorer; vs BBA a PD loss is recorded, no veto. Pre-registered rule
(runner header; agent proposal, jdh8 may replace before read; flip is jdh8's,
owes `scripts/smoke-identity.sh` with `default`):

- `c20p16` wins plain 4/4, step has no plain loss: propose ceiling 20, cap 16.
- Otherwise `c18p16` wins plain 4/4: propose ceiling 18, cap 16.
- Otherwise both stay recorded opt-ins; plain loss owes a trace by class first.
- Conditional on `overcall-notrump-advance` and `doubler-new-suit-contested`
  (pueue 8 and 10): if the doubler's tail wins there, the ceiling owes its diff
  against that completed control before a flip.

Identity run `smoke-overcall-ceiling-over-preempt` (`scripts/smoke-identity.sh`,
both arms, 400,000 boards each, seed 1, control `7307418f`), pueue 11, read
2026-12-30: IDENTICAL on `american()` and on the ladder. The A/B is read in
"A/B `overcall-ceiling-over-preempt`: read 2026-12-30" below.

### A/B `overcall-notrump-advance`: read 2026-12-29

Pueue 8, snapshot `a82eb59c` (the queue's frozen checkout of the
then-uncommitted knob, on main as `7f5c7dd6`), `SEED_BASE`
`1798486612570747152`, 1,638,400 boards per arm per cell, four cells, ladder
vs BBA. Arms: `base` (ceiling 16), `a8` (the advance at 8 HCP), `c18`,
`c18a8`, `c20`, `c20a8`. No prediction was registered. The table reports
IMPs/board with 95% half-width and total IMPs in parentheses.

| pair | cell | fired | plain IMPs/board ±95% (IMPs) | PD IMPs/board ±95% (IMPs) | verdicts (plain / PD) |
| --- | --- | ---: | ---: | ---: | --- |
| a8 − base | none | 8,666 | −0.0012 ±0.0005 (−1,889) | −0.0121 ±0.0008 (−19,813) | loss / loss |
| a8 − base | ns | 7,128 | −0.0025 ±0.0006 (−4,144) | −0.0127 ±0.0009 (−20,754) | loss / loss |
| a8 − base | ew | 8,841 | −0.0023 ±0.0005 (−3,839) | −0.0140 ±0.0008 (−23,013) | loss / loss |
| a8 − base | both | 7,181 | −0.0036 ±0.0006 (−5,925) | −0.0140 ±0.0009 (−22,951) | loss / loss |
| c18a8 − c18 | none | 8,778 | −0.0009 ±0.0005 (−1,481) | −0.0119 ±0.0008 (−19,492) | loss / loss |
| c18a8 − c18 | ns | 7,229 | −0.0022 ±0.0006 (−3,642) | −0.0124 ±0.0009 (−20,337) | loss / loss |
| c18a8 − c18 | ew | 8,950 | −0.0021 ±0.0005 (−3,438) | −0.0139 ±0.0008 (−22,708) | loss / loss |
| c18a8 − c18 | both | 7,284 | −0.0033 ±0.0006 (−5,393) | −0.0137 ±0.0009 (−22,507) | loss / loss |
| c20a8 − c20 | none | 8,803 | −0.0008 ±0.0005 (−1,328) | −0.0118 ±0.0008 (−19,353) | loss / loss |
| c20a8 − c20 | ns | 7,255 | −0.0021 ±0.0006 (−3,401) | −0.0123 ±0.0009 (−20,098) | loss / loss |
| c20a8 − c20 | ew | 8,977 | −0.0020 ±0.0006 (−3,285) | −0.0138 ±0.0008 (−22,567) | loss / loss |
| c20a8 − c20 | both | 7,310 | −0.0031 ±0.0006 (−5,145) | −0.0136 ±0.0009 (−22,261) | loss / loss |
| c18a8 − base | none | 13,171 | +0.0008 ±0.0007 (+1,272) | −0.0110 ±0.0009 (−18,037) | win / loss |
| c18a8 − base | ns | 11,092 | +0.0003 ±0.0008 (+445) | −0.0105 ±0.0011 (−17,175) | non-inferior / loss |
| c18a8 − base | ew | 13,364 | −0.0021 ±0.0008 (−3,404) | −0.0148 ±0.0011 (−24,267) | loss / loss |
| c18a8 − base | both | 11,205 | −0.0018 ±0.0009 (−3,018) | −0.0131 ±0.0011 (−21,445) | loss / loss |
| c20a8 − base | none | 15,291 | +0.0012 ±0.0008 (+1,983) | −0.0116 ±0.0010 (−19,059) | win / loss |
| c20a8 − base | ns | 13,066 | +0.0009 ±0.0009 (+1,531) | −0.0107 ±0.0011 (−17,563) | win / loss |
| c20a8 − base | ew | 15,475 | −0.0027 ±0.0009 (−4,359) | −0.0166 ±0.0011 (−27,120) | loss / loss |
| c20a8 − base | both | 13,199 | −0.0018 ±0.0010 (−2,955) | −0.0140 ±0.0012 (−22,962) | loss / loss |
| c20a8 − c18a8 | none | 2,120 | +0.0004 ±0.0003 (+711) | −0.0006 ±0.0004 (−1,022) | win / loss |
| c20a8 − c18a8 | ns | 1,974 | +0.0007 ±0.0004 (+1,086) | −0.0002 ±0.0004 (−388) | win / non-inferior |
| c20a8 − c18a8 | ew | 2,111 | −0.0006 ±0.0004 (−955) | −0.0017 ±0.0005 (−2,853) | loss / loss |
| c20a8 − c18a8 | both | 1,994 | +0.0000 ±0.0004 (+63) | −0.0009 ±0.0005 (−1,517) | non-inferior / loss |

Verdict. The advance lost plain in all four cells under every ceiling
(`a8 - base`, `c18a8 - c18`, `c20a8 - c20`), and lost PD in all four by about
-0.012 to -0.014 IMPs/board. By the pre-registered rule the advance stays off
at every ceiling: `overcall_notrump_advance` remains `None`, a recorded
opt-in; no flip is proposed and no identity run is owed. `a8 - base` did not
win, so `Some(8)` is not proposed.

Read-first check held. Every one of the 31,816 divergent board-cells of
`a8 - base` (10,194 deals) parted at our notrump advance itself; none parted
first at the overcaller's answer or at an opponent's call. `base` passed at
that turn on 30,038 of them and bid a suit on the rest.

Owed trace by class for `a8 - base`, four cells pooled (boards, plain / PD
IMPs):

| class | boards | plain IMPs | PD IMPs | plain by cell (none, ns, ew, both) |
| --- | ---: | ---: | ---: | --- |
| `2NT` passed out | 12,241 | -14,413 | -48,111 | -2,203, -3,994, -3,351, -4,865 |
| `2NT`, overcaller rebids three of the suit | 5,762 | -8,245 | -23,389 | -1,200, -2,367, -1,781, -2,897 |
| `2NT` raised to `3NT` | 5,467 | +4,226 | -6,904 | +1,113, +1,530, +556, +1,027 |
| `3NT` over a three-level overcall | 3,839 | +902 | -7,109 | +16, +303, +229, +354 |
| `2NT`, RHO bids | 2,215 | +3,189 | +4,286 | +702, +701, +883, +903 |
| direct `3NT` over a two-level overcall | 1,249 | +190 | -2,182 | +89, +68, +21, +12 |
| `2NT`, overcaller's other call | 916 | -646 | -2,075 | -102, -225, -59, -260 |
| `2NT` doubled by RHO | 127 | -1,000 | -1,047 | -304, -160, -337, -199 |

The two losing classes, where the auction stopped in `2NT` or in three of the
overcaller's suit, held 18,003 of the 31,816 boards and lost 22,658 plain,
losing in every cell; every class that reached `3NT` or met RHO's bid was
plain-positive in every cell.

By advancer's HCP, the `2NT` advance (all its classes; boards, plain / PD):
8 HCP 7,496, -8,157 / -30,463; 9 HCP 7,983, -4,777 / -23,960; 10 HCP 5,419,
-3,397 / -13,234; 11 HCP 4,202, -475 / -7,750; 12 HCP 1,628, -83 / -1,833. No
HCP step of the `2NT` range was plain-positive. The `3NT` advance: 10 HCP
1,924, -251 / -4,414; 11 HCP 1,460, +780 / -2,091; 12 HCP 318, +227 / -412;
13 HCP 924, -305 / -2,295; 14 HCP or more 462, +641 / -79.

By the overcall's suit, the `2NT` advance: `2♣` 12,010, -6,425 / -36,060;
`2♦` 6,744, -1,156 / -16,490; `2♥` 5,204, -5,202 / -15,469; `2♠` 2,770,
-4,106 / -9,221; negative for every suit. The `3NT` advance over a
three-level overcall: `3♣` 1,778, +90 / -3,942; `3♦` 1,357, -133 / -3,062;
`3♥` 495, +541 / -336; `3♠` 209, +404 / +231.

Inside "`2NT` passed out": `base`'s overcall was itself passed out on 6,632
boards (-6,465 / -13,496) and they bid on over `base`'s pass on 5,609
(-7,948 / -34,615), so the advance lost both against the two-level partscore
and against defending their contract. By the advancer's cards in the
overcaller's suit: none 186, +155 / +344; one 2,625, +735 / -2,653; two
7,395, -10,667 / -31,751; three 1,754, -4,009 / -12,217; four or more 281,
-627 / -1,834. The rule allows any length in partner's minor; the loss sat at
two or more cards.

Reading (agent's): the trace that motivated the knob bounded what a notrump
advance could recover at about +0.0003 IMPs/board; bidding `2NT` on every 8
to 12 HCP hand with stoppers cost several times that, because the overcaller
(at most 16 points under `base`) seldom has the 15 to accept and `2NT` or
three of the suit plays worse than the two-level overcall. The gap behind the
passed-out overcall under a raised ceiling was not closed by this advance:
`c18a8 - c18` and `c20a8 - c20` lost in every cell too. Post hoc, unauthored,
not proposed: a `3NT`-only advance is the plain-positive slice (the two
direct `3NT` classes, 5,088 boards, +1,092 plain, -9,291 PD); it is post hoc
and thin, so nothing is queued for it.

The ceiling: by the rule each ceiling enters without the advance, so the
configurations to judge are `c18` and `c20` against `base` and the step
`c20 - c18`, on this run's fresh seed. The runner computed no such diffs (it
diffed the `a8` configurations only: `c18a8 - base` lost plain at ew and
both, `c20a8 - base` at ew and both, as the table shows, but those carry the
advance's loss). The three missing diffs are added to the runner and queued
as a resume of this run (arms are reused, only the diffs are solved); until
they are read, the ceiling stays where `overcall-ceiling` left it, at 16.

### A/B `doubler-new-suit-contested`: read 2026-12-30

Pueue 10 ran on snapshot `dae2b870` (the queue's frozen checkout of the
then-uncommitted knob, on main as `ed6bcf4c`), `SEED_BASE`
`1798524842116710360`, 1,638,400 boards per arm per cell across four cells,
ladder vs BBA. Arms were `base` (ceiling 16), `t17` (the knob at 17), `c18`,
`c18t17`, `c20`, and `c20t17`. No prediction was registered. The table reports
IMPs/board with 95% half-width and total IMPs in parentheses.

| pair | cell | fired | plain IMPs/board ±95% (IMPs) | PD IMPs/board ±95% (IMPs) | verdicts (plain / PD) |
| --- | --- | ---: | ---: | ---: | --- |
| t17 − base | none | 3,486 | +0.0011 ±0.0004 (+1,826) | −0.0003 ±0.0005 (−431) | win / non-inferior |
| t17 − base | ns | 3,428 | +0.0013 ±0.0005 (+2,082) | −0.0002 ±0.0006 (−290) | win / non-inferior |
| t17 − base | ew | 3,458 | +0.0003 ±0.0005 (+548) | −0.0011 ±0.0006 (−1,778) | non-inferior / loss |
| t17 − base | both | 3,457 | +0.0003 ±0.0005 (+453) | −0.0014 ±0.0006 (−2,371) | non-inferior / loss |
| c18t17 − t17 | none | 3,923 | +0.0008 ±0.0005 (+1,303) | +0.0004 ±0.0005 (+589) | win / non-inferior |
| c18t17 − t17 | ns | 3,335 | +0.0011 ±0.0005 (+1,804) | +0.0006 ±0.0006 (+1,063) | win / win |
| c18t17 − t17 | ew | 3,931 | −0.0005 ±0.0005 (−886) | −0.0012 ±0.0006 (−1,888) | non-inferior / loss |
| c18t17 − t17 | both | 3,389 | +0.0004 ±0.0006 (+599) | −0.0003 ±0.0006 (−449) | non-inferior / non-inferior |
| c20t17 − t17 | none | 5,217 | +0.0006 ±0.0005 (+1,058) | −0.0001 ±0.0006 (−134) | win / non-inferior |
| c20t17 − t17 | ns | 4,394 | +0.0011 ±0.0006 (+1,732) | +0.0003 ±0.0006 (+556) | win / non-inferior |
| c20t17 − t17 | ew | 5,219 | −0.0013 ±0.0006 (−2,141) | −0.0023 ±0.0007 (−3,694) | loss / loss |
| c20t17 − t17 | both | 4,444 | −0.0001 ±0.0006 (−114) | −0.0009 ±0.0007 (−1,541) | non-inferior / loss |
| c20t17 − c18t17 | none | 1,294 | −0.0001 ±0.0003 (−245) | −0.0004 ±0.0003 (−723) | non-inferior / loss |
| c20t17 − c18t17 | ns | 1,059 | −0.0000 ±0.0003 (−72) | −0.0003 ±0.0003 (−507) | non-inferior / non-inferior |
| c20t17 − c18t17 | ew | 1,288 | −0.0008 ±0.0003 (−1,255) | −0.0011 ±0.0003 (−1,806) | loss / loss |
| c20t17 − c18t17 | both | 1,055 | −0.0004 ±0.0003 (−713) | −0.0007 ±0.0003 (−1,092) | loss / loss |
| c18t17 − c18 | none | 1,866 | +0.0003 ±0.0003 (+492) | −0.0008 ±0.0004 (−1,301) | non-inferior / loss |
| c18t17 − c18 | ns | 1,844 | +0.0002 ±0.0004 (+257) | −0.0008 ±0.0004 (−1,329) | non-inferior / loss |
| c18t17 − c18 | ew | 1,833 | −0.0002 ±0.0004 (−402) | −0.0013 ±0.0004 (−2,112) | non-inferior / loss |
| c18t17 − c18 | both | 1,853 | −0.0005 ±0.0004 (−768) | −0.0015 ±0.0005 (−2,503) | loss / loss |
| c20t17 − c20 | none | 659 | +0.0002 ±0.0002 (+287) | −0.0001 ±0.0002 (−199) | non-inferior / non-inferior |
| c20t17 − c20 | ns | 628 | +0.0001 ±0.0002 (+216) | −0.0001 ±0.0002 (−167) | non-inferior / non-inferior |
| c20t17 − c20 | ew | 638 | −0.0000 ±0.0002 (−30) | −0.0003 ±0.0002 (−464) | non-inferior / loss |
| c20t17 − c20 | both | 630 | −0.0001 ±0.0002 (−106) | −0.0003 ±0.0003 (−446) | non-inferior / loss |

**Verdict.** The tail `t17 - base` won plain at none and ns and was
non-inferior at ew and both (+0.0003 in each, the interval reaching below
zero); PD was non-inferior at none and ns and a loss at ew and both (recorded;
against BBA no veto). It did not win plain 4/4 and lost plain nowhere, so by
the pre-registered rule this is the "anything else" branch:
`doubler_new_suit_contested` stays `None`, a recorded opt-in; no flip is
proposed, no identity run is owed, and no trace was owed (the class split
below was done anyway).

**The ceiling.** Because the tail did not win, the rule reads the ceilings on
`overcall-ceiling` and `overcall-notrump-advance`, where they stay at 16 (the
latter's ceiling diffs are still queued). The diffs against the completed
control are reported: `c18t17 - t17` won plain at none and ns and was
non-inferior at ew (-0.0005 +-0.0005) and both; `c20t17 - t17` won at none and
ns and lost at ew (-0.0013 +-0.0006); the step `c20t17 - c18t17` lost plain at
ew and both and won nowhere. Neither ceiling won 4/4 against the completed
control. For comparison, on its own seed `overcall-ceiling` had `c18 - base`
at +0.0016, +0.0025, -0.0003, +0.0012 (none, ns, ew, both); against `t17` the
same ceiling measured +0.0008, +0.0011, -0.0005, +0.0004, about half where it
was positive. The comparison is across two seeds and is indicative only.

`c18t17 - c18` was non-inferior plain at none, ns, and ew and lost at both
(-0.0005 +-0.0004), with PD a loss 4/4; `c20t17 - c20` was non-inferior plain
4/4 (within +-0.0002). Under a ceiling that already overcalls most of its
hands, the tail is worth nothing measurable.

**Read-first check held.** Every one of the 13,829 divergent board-cells of
`t17 - base` (4,069 deals) parted at the doubler's suit bid at its second
turn, the doubler's only earlier action being the double. Fired per cell:
3,486, 3,428, 3,458, 3,457. Pooled by deal: +4,909 +-2,855 plain,
-4,870 +-3,249 PD.

The class split of `t17 - base`, four cells together (plain and PD IMPs with
95% half-widths pooled by deal):

| class | board-cells | deals | plain IMPs | PD IMPs | plain by cell (none, ns, ew, both) |
| --- | ---: | ---: | ---: | ---: | --- |
| partner silent | 12,213 | 3,552 | +3,796 ±2,698 | −5,455 ±3,056 | +1,491, +1,684, +363, +258 |
| partner bid | 1,616 | 524 | +1,113 ±932 | +585 ±1,095 | +335, +398, +185, +195 |
| our bid at the one level | 345 | 93 | +592 ±424 | +659 ±471 | +151, +177, +140, +124 |
| at the two level | 6,381 | 1,804 | +2,154 ±1,761 | −3,814 ±2,145 | +913, +1,151, +41, +49 |
| at the three level | 7,103 | 2,226 | +2,163 ±2,203 | −1,715 ±2,386 | +762, +754, +367, +280 |
| five cards | 9,836 | 2,908 | +453 ±2,358 | −7,552 ±2,698 | +698, +745, −517, −473 |
| six or more | 3,993 | 1,162 | +4,456 ±1,596 | +2,682 ±1,789 | +1,128, +1,337, +1,065, +926 |
| a four-card unbid major held | 2,537 | 760 | −3,155 ±1,276 | −5,451 ±1,342 | −595, −661, −904, −995 |
| none held | 11,292 | 3,310 | +8,064 ±2,534 | +581 ±2,937 | +2,421, +2,743, +1,452, +1,448 |
| `base` doubles again | 11,638 | 3,431 | +4,492 ±2,694 | +1,753 ±2,949 | +1,362, +1,753, +628, +749 |
| `base` passes | 2,146 | 636 | +374 ±936 | −6,670 ±1,263 | +460, +303, −52, −337 |
| `base` bids notrump | 45 | 21 | +43 ±102 | +47 ±105 | +4, +26, −28, +41 |

The gain was on six-card and longer suits (plain positive in every cell, PD
positive); five-card suits were flat plain and lost PD. A doubler holding a
four-card unbid major lost plain in every cell (-3,155 +-1,276 on 2,537
board-cells) by naming its long suit; without
one, the tail was plain positive in every cell (+8,064 +-2,534). Where `base`
passed (2,146 board-cells), plain was flat and PD lost 6,670. Partner having bid was small and positive.

**Reading (agent's):** The split by the unbid major is the mainstream
preference the authoring note left unauthored (keep the second double for a
hand with a four-card unbid major), and it is the one class that lost in every
cell. It is post hoc on this seed. Post-hoc idea, unauthored, proposal only:
gate the knob on no four-card unbid major (and possibly on a six-card suit);
it would owe a fresh seed, and with it the ceiling diffs against that control.
Nothing is queued for it.

The decision stays as the rule gives it: the knob remains `None` and
`overcall_ceiling` remains 16.

### The doubler's tail narrowed by the unbid major and by length: authored (2026-12-30), read 2026-12-30

On 2026-12-30 jdh8 asked to author the post-hoc idea from the read of A/B
`doubler-new-suit-contested` (previous section): keep the second double for a
hand with a four-card unbid major. In that run a doubler holding one lost
plain in every cell (2,537 board-cells, -3,155 +-1,276 IMPs pooled by deal)
and the rest gained in every cell (11,292, +8,064 +-2,534); six-card and
longer suits carried the gain (3,993, +4,456 +-1,596) and five-card suits
were flat (9,836, +453 +-2,358). Both splits were chosen after the read.

Two knobs were added beside `doubler_new_suit_contested`, both byte-identical
at their defaults and inert while that knob is `None`. First,
`decision.instinct.doubler_new_suit_contested_major_double: bool`, default
`false`: under `true` the rule does not bid a suit when the hand holds four
or more cards in another major neither side has bid. `AQ32.4.AKJ95.KQ9` over
`(1♥) X (2♥) - -` bids `3♦` with the gate off and doubles again with it on. A
major they have bid does not count: `K4.AQ32.AKJ95.K9` over `(1♥) X (1♠) - -`
still bids `2♦`. Five or more cards in the other major are also held back from
the minor; the rule for the major itself is not gated (it bids the major).

Second, `decision.instinct.doubler_new_suit_contested_length: u8`, default `5`:
the fewest cards in the suit bid. No alert, no reading change, and no BBA
card row (natural). CLI flags:
`bba-gen --ns-doubler-new-suit-contested-major-double` and
`--ns-doubler-new-suit-contested-length <CARDS>`. Test:
`doubler_new_suit_contested_narrows_by_major_and_length`.

A/B `doubler-new-suit-contested-major` was queued 2026-12-30 through
`scripts/queue-ab.sh`, runner `scripts/ab-doubler-new-suit-contested-major.sh`,
results `ab-results/doubler-new-suit-contested-major`, pueue 16. Ladder vs
BBA, one fresh seed, 1,638,400 boards per arm per cell, four cells. Five arms,
all at ceiling 16 unless named: `base`; `t17` (the knob at 17, ungated, the
first run's arm); `g17` (17 with the major gate); `g17l6` (the gate and six
cards); `c18g17` (the gate under ceiling 18). Diffs: `g17 - base`,
`g17l6 - base`, `g17 - g17l6`, `g17 - t17`, `t17 - base`, `c18g17 - g17`.
Plain DD is the verdict, PD is the guard, delta 0.002 IMPs/board, a scorer's
verdict is its worst cell; against BBA a PD loss is recorded and is no veto.
No prediction beyond the sign: a post-hoc split is expected to give less on a
fresh seed. Ceiling 20 has no arm: its step lost plain at ew and both in the
first run.

Pre-registered decision rule (in the runner's header; the agent's proposal,
jdh8 may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- `g17 - base` wins plain 4/4: propose `Some(17)` with the major gate on.
- Otherwise `g17l6 - base` wins plain 4/4: propose the same with length 6.
- If both win: five cards, unless `g17 - g17l6` loses plain in any cell, then
  six.
- Anything else: all three knobs stay as they are, recorded opt-ins; a plain
  loss in any cell of `g17 - base` owes a trace by class first.
- `g17 - t17` (the gate's own step) and `t17 - base` (the replication of the
  first run) are reported; the gate is supported only if `g17 - t17` loses
  plain in no cell.
- The ceiling: if the gated tail won, ceiling 18 is supported only if
  `c18g17 - g17` wins plain 4/4; otherwise it stays 16.

The A/B is read in "A/B `doubler-new-suit-contested-major`: read 2026-12-30"
below. Read-first checks: fired per cell; every board of `g17 - base` parts at
the doubler's suit bid at its second turn and none holds four cards in an
unbid major; every board of `g17 - t17` does hold one. Identity run
`smoke-doubler-new-suit-contested-major` (`scripts/smoke-identity.sh`, both
arms, 400,000 boards each, seed 1, control `425e71fe`), pueue 15, read
2026-12-30: IDENTICAL on `american()` and on the ladder.

### The vulnerable balancing overcall over their 1NT rebid: traced and authored (2026-12-30), A/B queued, read owed

At anchor `4f8f485a` (snapshot `ab-results/anchor/2026-12-27-5e95bcf0`, paired
run, net `american()` minus ladder `american_instinct()`, 409,600 boards:
204,800 in cell none and 204,800 in cell both), the ladder bids a five-card
suit at the two level in the pass-out seat after
`P* (1x) - (1y) - (1NT) - -` (their one-level opening, one-level response,
opener's `1NT` rebid, passed round to us) where the net passes on 210 boards,
all in cell both, +242 / +845 for the net. Minor suits account for 134 boards
(+168 / +516) and major suits for 76 boards (+74 / +329). By HCP: 8-9 HCP, 27
boards, -17 / +79; 10-11 HCP, 139 boards, +227 / +612; 12-13 HCP, 44 boards,
+32 / +154. Every board is exactly five cards. In cell none no board parts
there.

Authored `decision.instinct.balancing_overcall_over_notrump_rebid_vulnerable: Option<u8>`,
default `None` and byte-identical while off. At `Some(n)`, when we are
vulnerable, a two-level overcall in this seat requires `n` cards; not
vulnerable is unchanged. It is the sibling of
`balancing_overcall_over_notrump_vulnerable` (their `1NT` opening,
`P* (1NT) - -`, default `Some(6)` since 2026-12-23), one round later; both are
applied by `balancing_overcall_over_notrump_ok`. Example: `T52.A63.AQJ73.J9`,
vulnerable, bids `2♦` over `(1♣) - (1♥) - (1NT) - -` with the knob off and
passes at `Some(6)`. Natural, no alert, no reading change. CLI:
`bba-gen --ns-balancing-overcall-over-notrump-rebid-vulnerable <CARDS>`. Test:
`balancing_overcall_over_notrump_rebid_vulnerable_passes_five_cards`.

Nothing has been measured. A/B `balancing-over-notrump-rebid` (runner
`scripts/ab-balancing-over-notrump-rebid.sh`) is queued by
`scripts/away-queue-2027-01.sh` (launched by `at` on 2026-12-31 20:00 local;
read owed 2027-01-09): ladder arm, arms `base` and `l6`, vs BBA, one fresh
seed, 1,638,400 boards per arm per cell, cells ns and both only (none and ew
do not move), plain DD verdict, PD guard, delta 0.002 IMPs/board, worst cell
decides, PD loss vs BBA recorded and no veto. Prediction (upper bound): fires
on about 0.10% of boards, +0.0012 plain / +0.0041 PD IMPs/board. A flip is
jdh8's call. Pre-registered rule (in the runner header):

- `l6` wins plain 2/2: propose `Some(6)`.
- Otherwise, `l6` is plain non-inferior 2/2 and wins PD 2/2: propose `Some(6)`
  on the guard, the plain gain not established.
- Otherwise: the knob stays `None`, a recorded opt-in; a plain loss in either
  cell owes a trace of the worst boards by class first.

### The doubler's suit over the notrump advance: authored (2026-12-30), A/B queued, read owed

**Origin.** Table report by jdh8 on 2026-12-30: after `- (1♣) X - 1NT - 2♠ -`,
North passed with `653.J92.QJ85.A98` (8 HCP, three spades). `probe-decision`
(built 2026-12-05) reproduced it on `american()` (net floor: P 6.66, 2NT 4.93,
3♠ 4.41) and `american_instinct()` (catch-all pass). The natural walk read
`2♠` as 12+ points and four spades, the double's count with nothing for
double-then-bid. Two gaps: `doubler_new_suit` (default `Some(15)`) requires a
suit advance and `defense/doubler_rebid.rs` leaves notrump advances to the
floor, so over `X - 1NT -` the ladder's doubler passes `1NT` on
`QJT84.KQ6.AKT7.Q` (17 HCP, five spades); and neither `doubler_new_suit` nor
`doubler_new_suit_contested` carried a reading or advancer answer. Self-play
missed it because five-card suits up to 16 points overcall (`overcall_ceiling`
16) and the book's `1NT` advance is 8-10 with a stopper, leaving a thin lane.

**jdh8's rulings.** On 2026-12-30 jdh8 made four rulings, replacing the
agent's first draft (non-forcing suit, `2NT` omitted, reading our side only,
siblings unread): (a) the doubler's new suit is non-forcing only over a
negative advance (a bid that may be a bust, the cheapest suit advance); `1NT`
is not negative, so the doubler's suit over it forces to game; (b) `2NT` is
covered too; (c) the reading is every seat's, not our side's only; (d) the
siblings get a reading too. BWS 2017 (checked 2026-12-30 on `bridgeworld.com`,
section VI.B summary only, not verbatim, unverified) reports a
"strength-showing new-suit bid" and "negative bid" for the advance, with no
sentence on a notrump advance; `docs/bws-2017.md` marks doubler's rebids HOLE.

**The instinct knob.** `decision.instinct.doubler_new_suit_over_notrump`
(`Option<u8>`, default `None`, byte-identical off; CLI
`bba-gen --ns-doubler-new-suit-over-notrump <HCP>`). At `Some(n)`: (a)
Doubler's rule: a 5+ card unbid suit at the cheapest level (two over `1NT`,
three over `2NT`) on `n` HCP when our takeout double of their one-level suit
was our side's first action, they had bid no notrump before it, LHO passed,
partner advanced `1NT` or `2NT`, RHO passed; weight 110 (115 major, same as
siblings), natural, forcing to game, no alert. Over `2NT` the ladder already
names the suit when off (`(1♣) X - 2NT -` on `QJT84.KQ6.AKT7.Q` bids `3♠`
either way), adding only reading and answer; `2NT` over a double of a
two-level bid is Lebensohl or a scramble and is excluded. (b) Reading
(`doubler_suit_floor` in `src/bidding/inference/read.rs`): a doubler's
non-jump suit in that shape reads as 5+ cards and `n`+ points in every seat,
gated by the decider's knob (so opponents' same sequence uses our count). (c)
Advancer's answer, no pass: `4M` on three-card support (weight 140), else
`3NT` (weight 130), over a minor too since the notrump advance showed the
stopper. At `Some(17)` the reported board goes `- (1♣) X - 1NT - 2♠ - 4♠`.

**The reading knob.** `decision.reading.doubler_suit: bool` (default `false`,
byte-identical off; CLI `bba-gen --ns-doubler-suit-reading`; `web/` toggle
`doubler_suit_reading`). Separate because `doubler_new_suit` is default-on,
so tying a reading to it would move the default. Adds no rule and no answer:
the walk reads a takeout doubler's non-jump new suit as 5+ cards in every
seat on our own rule's count for each sibling shape: over partner's suit
advance (`P* (1♠) X - 2♥ - 3♦`), `doubler_new_suit` (15); once opponents bid
over the double (`P* (1♠) X (2♠) - - 3♦`), `doubler_new_suit_contested`, or
17 where that rule is `None` (first hand above the 16-point overcall ceiling).
Off, the walk reads four cards and the double's own count. Refactor (identical
behaviour): `doubled_then_notrump_advance`, `doubled_then_suit_advance`, and
`doubled_then_contested` in `src/bidding/instinct.rs` serve rules and walk.
Test `doubler_new_suit_over_notrump_bids_and_is_answered` in
`src/bidding/instinct/tests.rs` (`1NT`, `2NT`, five negative cases with
Lebensohl `2NT`, `4♠`/`3NT` over both, 3 readings on/off, partner/opponent).

**Scope.** The rules are ladder rules acting on `american_instinct()`; under
`american()` the defensive book is net-floored and the rules never run. Both
readings are in the shared walk, so enabling either changes what the net floor
is told, which this A/B does not measure. Any flip owes a smoke identity on
`american()` and, if it moves, its own A/B.

**Queued.** On 2026-12-30 (an earlier pair queued the first draft and was
removed unrun; pueue reused its ids): identity `smoke-doubler-new-suit-over-notrump`
(`scripts/smoke-identity.sh`, both arms, 400,000 boards each, seed 1, control
`26c5c2f0`), pueue 17, read 2026-12-30: IDENTICAL on `american()` and on the
ladder; A/B `doubler-new-suit-over-notrump`
(`scripts/ab-doubler-new-suit-over-notrump.sh`, results
`ab-results/doubler-new-suit-over-notrump`), pueue 18, read owed. Ladder vs
BBA, one fresh seed, 1,638,400 boards/arm/cell, four cells (none, ns, ew,
both); arms `base`, `t17` (instinct 17), `r` (reading), `t17r` (both); diffs
`t17 - base`, `r - base`, `t17r - t17`, `t17r - base`. Plain DD is the
verdict, PD the guard, delta 0.002 IMPs/board, worst cell governs; against BBA
a PD loss is recorded and is no veto. No prediction: the notrump lane is thin,
no trace priced either knob, and `r` reads BBA's doubler on our rule's count.

**Pre-registered decision rule.** In the runner header; the agent's proposal
(jdh8 may replace it before the read; a flip is jdh8's). Knobs are read apart:
- `t17 - base` wins plain 4/4: propose `Some(17)`.
- `r - base` wins plain 4/4: propose `doubler_suit = true`, supported only if
  its replication `t17r - t17` loses plain in no cell.
- Non-inferior without a win: that knob stays off, a recorded opt-in.
- Plain loss in any cell owes a trace by class first: for `t17 - base`,
  doubler's bid vs base's `1NT` pass, `4M` vs `3NT`, major vs minor, `2NT`;
  for `r - base`, our doubler vs theirs, suit advance vs contested tail.

**Read-first checks.** Owed before verdict: fired per cell; every board of
`t17 - base` parts at or after a doubler's suit over `X - NT -`; every board
of `r - base` parts after a doubler's suit in one of the two sibling shapes.

**Open choices.** Reversible agent choices for jdh8: advancer's answer is only
`4M` or `3NT` (no `3M` slam try, no minor raise); sibling `doubler_new_suit`
after a jump or cue advance (not negative, so forcing by ruling (a)) has no
forcing answer authored; opponents' doubler is read on our own knob's count.

### A/B `overcall-ceiling-over-preempt`: read 2026-12-30

Pueue 12, snapshot `334382e4` (queue's frozen checkout of commit `db8e1a53`),
`SEED_BASE` `1798560159957352908`, 1,638,400 boards/arm/cell, 4 cells, ladder
(`american_instinct()`) vs BBA; arms `base` (`16`), `c18p16` (`18`, cap `16`
over their >1-level openings), `c20p16` (`20`, cap `16`). In-sample plain
(none/ns/ew/both): `c18p16` +0.0021/+0.0026/+0.0014/+0.0019 (near-exact),
`c20p16` +0.0029/+0.0036/+0.0018/+0.0024 (slightly under), step +0.0009/
+0.0010/+0.0004/+0.0005 (~half). Pairs: plain / PD; table: IMPs/board ±95%.

| pair | cell | fired | plain IMPs/board ±95% (IMPs) | PD IMPs/board ±95% (IMPs) | verdicts (plain / PD) |
| --- | --- | ---: | ---: | ---: | --- |
| c18p16 − base | none | 3,155 | +0.0021 ±0.0004 (+3,421) | +0.0012 ±0.0005 (+1,890) | win / win |
| c18p16 − base | ns | 3,114 | +0.0025 ±0.0005 (+4,143) | +0.0017 ±0.0005 (+2,797) | win / win |
| c18p16 − base | ew | 3,166 | +0.0016 ±0.0005 (+2,564) | +0.0004 ±0.0005 (+646) | win / non-inferior |
| c18p16 − base | both | 3,105 | +0.0020 ±0.0005 (+3,358) | +0.0010 ±0.0006 (+1,693) | win / win |
| c20p16 − base | none | 4,744 | +0.0027 ±0.0005 (+4,389) | +0.0006 ±0.0006 (+960) | win / win |
| c20p16 − base | ns | 4,711 | +0.0032 ±0.0006 (+5,293) | +0.0015 ±0.0007 (+2,435) | win / win |
| c20p16 − base | ew | 4,747 | +0.0017 ±0.0006 (+2,717) | −0.0008 ±0.0007 (−1,260) | win / loss |
| c20p16 − base | both | 4,687 | +0.0022 ±0.0007 (+3,675) | +0.0002 ±0.0007 (+312) | win / non-inferior |
| c20p16 − c18p16 | none | 1,589 | +0.0006 ±0.0003 (+968) | −0.0006 ±0.0003 (−930) | win / loss |
| c20p16 − c18p16 | ns | 1,597 | +0.0007 ±0.0003 (+1,150) | −0.0002 ±0.0004 (−362) | win / non-inferior |
| c20p16 − c18p16 | ew | 1,581 | +0.0001 ±0.0003 (+153) | −0.0012 ±0.0004 (−1,906) | non-inferior / loss |
| c20p16 − c18p16 | both | 1,582 | +0.0002 ±0.0004 (+317) | −0.0008 ±0.0004 (−1,381) | non-inferior / loss |

Pre-registered rule verdict: first branch. `c20p16` wins plain 4/4 (ew +0.0017
±0.0006), step `c20p16 - c18p16` loses plain nowhere (win none/ns, non-inferior
ew/both), proposing `20`, cap `16` to jdh8. `c18p16` wins plain 4/4 (ew +0.0016
±0.0005). PD (no veto vs BBA): `c20p16` loses ew, non-inferior both; `c18p16`
wins none/ns/both, non-inferior ew; step loses none/ew/both, non-inferior ns.
Pooled: `c18p16` 12,540 board-cells (3,465 deals), +13,486 / +7,026; `c20p16`
18,889 (5,266), +16,074 / +2,447; step 6,349 (1,801), +2,588 / -4,579.

Read-first holds: all divergent boards (12,540 / 18,889 / 6,349) have their
opening at the 1-level; higher openings match `base`. First divergent call
(`c18p16`, then `c20p16` vs `base`): suit where `base` doubles, first action
(intended) 7,757, +9,076 / +9,079 (10,410, +10,544 / +10,121); where `base`
passes 1,952, +2,137 / -493 (2,365, +2,265 / -1,276); bids NT 383, +967 / +447
(same both); later turn after we acted 2,448, +1,306 / -2,007 (5,731, +2,298 /
-6,845). Step: intended 2,653, +1,468 / +1,042; `c18p16` passes 413, +128 /
-783; later turn 3,283, +992 / -4,838 (all step PD loss is later-turn/pass).

Intended breakdowns, pooled (`c20p16 - base` unless noted). Cell: positive 4/4,
both scorers (`c18p16` ew +1,915 / +1,934 to ns +2,785 / +2,740; `c20p16` ew
+2,103 / +1,976 to ns +3,396 / +3,290). Level: 1-level 3,468 (+4,961 / +5,301),
2-level 5,028 (+2,315 / +1,375), 3-level 1,914 (+3,268 / +3,445); step 940
(+1,505 / +1,797), 1,336 (-179 / -758), 377 (+142 / +3). Length: five 7,198
(+5,421 / +4,742), six+ 3,212 (+5,123 / +5,379). HCP: 15: 915 (+1,954 /
+1,472), 16: 2,650 (+2,500 / +2,444), 17: 3,402 (+4,550 / +5,535), 18: 1,891
(+1,061 / +706), 19: 1,150 (+419 / +87), 20: 402 (+60 / -123). Seat (none
direct): RHO response 5,464 (+6,583 / +6,399), pass-out 4,280 (+2,500 /
+2,243), other 666 (+1,461 / +1,479). Ending: passed out 3,009 (-348 / -2,393;
`c18p16` +460 / -1,263), partscore 1,777 (-321 / -1,763), game 2,240 (+5,053 /
+2,411), they bid on 3,384 (+6,160 / +11,866).

Trace (`docs/measurement.md` item 10, win vs mainstream double-then-suit;
`c20p16 - base`). Declaring side: both us 4,141 (+5,507 / +7,324), both them
1,833 (+2,713 / +2,768), arm them, `base` us 1,551 (+3,447 / +9,098), arm us,
`base` them 2,885 (-1,123 / -9,069); `c18p16` matches sign on all 4. `base`
after double: they bid/XX, advancer passes: doubles again 4,134, +5,668 /
+5,939 (`c18p16` 2,905, +4,431 / +4,767; plain +1,288/+1,794/+1,096/+1,490),
passes 1,240, +1,657 / -556, suit 191, -32 / +178; they and advancer act:
passes 760, +1,744 / +1,581, doubles 422, +1,431 / +2,016, suit 975, -467 /
+159; they silent, advancer bids: passes 371, +1,214 / +1,838, suit 1,164, +19
/ +630; passed out: 1,079, -642 / -1,732 (`c18p16` 760, -479 / -1,355).
Mainstream completed (names suit: 191+975+1,164 = 2,330, -480 / +967; `c18p16`
141+730+844 = 1,715, -122 / +1,212): no plain gain. Over half of intended plain
gain (5,668 of 10,544; `c18p16` 4,431 of 9,076) sits in the double-again tail
(`doubler_new_suit_contested`, `None` in `base`); conditional under item 10.

Decision: `20`, cap `16` is conditional, not proposed to flip yet. Owed diff
runs in `doubler-new-suit-contested-major` (pueue 16), `c18g17` vs `g17`
(ceiling `18` vs gated doubler's tail; "The doubler's tail narrowed by the
unbid major and by length"). Pueue 16 has no preempt cap, so a capped run vs
completed control is owed either way. Knobs stay `overcall_ceiling` `16`,
`overcall_ceiling_over_preempt` `None` (recorded opt-ins); no identity run.

Agent's reading: the cap worked (ew flipped to a plain win; 3-level overcalls
are positive with only 1-level openings left); 19-20 HCP adds little (+479
plain, 1,552 boards) and costs PD later, so `18` is safer if the win survives.

### A/B `doubler-new-suit-contested-major`: read 2026-12-30

Pueue 16, snapshot `9329a039` (the queue's frozen checkout of authoring commit
`294f68cf`), SEED_BASE `1798579876682350335`, 1,638,400 boards per arm per
cell, four cells, ladder (`american_instinct()`) vs BBA. Arms (all at ceiling
16 unless named): `base`; `t17` (`doubler_new_suit_contested = Some(17)`,
ungated); `g17` (17 with the major gate
`doubler_new_suit_contested_major_double`); `g17l6` (gate and
`doubler_new_suit_contested_length = 6`); `c18g17` (the gate under
`overcall_ceiling = 18`, no preempt cap). No prediction beyond the sign was
registered.

| pair | cell | fired | plain IMPs/board ±95% (IMPs) | PD IMPs/board ±95% (IMPs) | verdicts (plain / PD) |
| --- | --- | ---: | ---: | ---: | --- |
| `g17 − base` | none | 2,848 | +0.0015 ±0.0004 (+2,470) | +0.0005 ±0.0004 (+747) | win / win |
| `g17 − base` | ns | 2,790 | +0.0016 ±0.0004 (+2,617) | +0.0004 ±0.0005 (+613) | win / non-inferior |
| `g17 − base` | ew | 2,825 | +0.0009 ±0.0004 (+1,452) | −0.0003 ±0.0005 (−462) | win / non-inferior |
| `g17 − base` | both | 2,794 | +0.0009 ±0.0005 (+1,535) | −0.0004 ±0.0005 (−703) | win / non-inferior |
| `g17l6 − base` | none | 932 | +0.0008 ±0.0002 (+1,331) | +0.0006 ±0.0003 (+947) | win / win |
| `g17l6 − base` | ns | 891 | +0.0009 ±0.0003 (+1,447) | +0.0005 ±0.0003 (+842) | win / win |
| `g17l6 − base` | ew | 905 | +0.0006 ±0.0003 (+1,011) | +0.0004 ±0.0003 (+656) | win / win |
| `g17l6 − base` | both | 881 | +0.0007 ±0.0003 (+1,110) | +0.0002 ±0.0003 (+390) | win / non-inferior |
| `g17 − g17l6` | none | 1,917 | +0.0007 ±0.0003 (+1,140) | −0.0001 ±0.0003 (−199) | win / non-inferior |
| `g17 − g17l6` | ns | 1,901 | +0.0007 ±0.0003 (+1,169) | −0.0001 ±0.0004 (−230) | win / non-inferior |
| `g17 − g17l6` | ew | 1,921 | +0.0003 ±0.0004 (+442) | −0.0007 ±0.0004 (−1,117) | non-inferior / loss |
| `g17 − g17l6` | both | 1,915 | +0.0003 ±0.0004 (+424) | −0.0007 ±0.0004 (−1,094) | non-inferior / loss |
| `g17 − t17` | none | 576 | −0.0000 ±0.0002 (−41) | +0.0003 ±0.0002 (+527) | non-inferior / win |
| `g17 − t17` | ns | 630 | +0.0000 ±0.0002 (+28) | +0.0004 ±0.0002 (+645) | non-inferior / win |
| `g17 − t17` | ew | 576 | +0.0000 ±0.0002 (+81) | +0.0004 ±0.0002 (+685) | non-inferior / win |
| `g17 − t17` | both | 639 | +0.0001 ±0.0002 (+168) | +0.0006 ±0.0003 (+926) | non-inferior / win |
| `t17 − base` | none | 3,424 | +0.0015 ±0.0004 (+2,511) | +0.0001 ±0.0005 (+220) | win / non-inferior |
| `t17 − base` | ns | 3,420 | +0.0016 ±0.0005 (+2,589) | −0.0000 ±0.0006 (−32) | win / non-inferior |
| `t17 − base` | ew | 3,401 | +0.0008 ±0.0005 (+1,371) | −0.0007 ±0.0006 (−1,147) | win / loss |
| `t17 − base` | both | 3,433 | +0.0008 ±0.0005 (+1,367) | −0.0010 ±0.0006 (−1,629) | win / loss |
| `c18g17 − g17` | none | 4,109 | +0.0011 ±0.0005 (+1,810) | +0.0004 ±0.0005 (+578) | win / non-inferior |
| `c18g17 − g17` | ns | 3,552 | +0.0021 ±0.0005 (+3,394) | +0.0015 ±0.0006 (+2,539) | win / win |
| `c18g17 − g17` | ew | 4,123 | −0.0004 ±0.0006 (−685) | −0.0014 ±0.0006 (−2,375) | non-inferior / loss |
| `c18g17 − g17` | both | 3,583 | +0.0010 ±0.0006 (+1,578) | +0.0003 ±0.0006 (+481) | win / non-inferior |

**Pre-registered rule verdict** (clause by clause):

- `g17 - base` wins plain 4/4 (worst cells ew +0.0009 ±0.0004 and both
  +0.0009 ±0.0005): `Some(17)` with the major gate on is proposed to jdh8.
- `g17l6 - base` also wins plain 4/4 (worst cell ew +0.0006 ±0.0003). Both
  win, and `g17 - g17l6` loses plain in no cell (win none, ns; non-inferior
  ew, both): five cards, so `doubler_new_suit_contested_length` stays 5.
- Gate step `g17 - t17` loses plain in no cell (non-inferior 4/4, flat:
  -0.0000, +0.0000, +0.0000, +0.0001) and wins PD 4/4 (+0.0003 to +0.0006):
  the gate is supported as a PD guard, not as a plain gain.
- Replication `t17 - base` wins plain 4/4 on this seed (first run: win at
  none, ns; non-inferior at ew, both); PD loses at ew and both.
- Ceiling `c18g17 - g17` wins plain at none, ns, both and is non-inferior
  at ew (-0.0004 ±0.0006); not 4/4, so uncapped ceiling 18 is not supported
  and `overcall_ceiling` stays 16. PD loses at ew (-0.0014 ±0.0006).
- PD (recorded, no veto against BBA): `g17 - base` wins at none, non-inferior
  at ns, ew, both; `g17l6 - base` wins at none, ns, ew, non-inferior at both;
  `g17 - g17l6` loses at ew and both.

**Pooled** (four cells; board-cells, deals, plain / PD): `g17 - base` 11,257
(3,344 deals), +8,074 / +195; `g17l6 - base` 3,609 (1,059), +4,899 / +2,835;
`g17 - g17l6` 7,654 (2,288), +3,175 / -2,640; `g17 - t17` 2,421 (728), +236 /
+2,783; `t17 - base` 13,678 (4,067), +7,838 / -2,588; `c18g17 - g17` 15,367
(4,683), +6,097 / +1,223.

**Read-first checks** HOLD. All 11,257 boards of `g17 - base` part at the
doubler's suit bid on its second turn (right after the double); none holds
four or more cards in another unbid major. All 2,421 boards of `g17 - t17`
hold one (`t17` bids its suit; `g17` doubles again on 2,148, passes on 273).

**Breakdowns** (pooled, plain / PD unless noted):

- Four-card-unbid-major class in `t17 - base` (removed by gate): 2,421
  board-cells, -236 / -2,783; plain by cell none +41, ns -28, ew -81, both
  -168; PD none -527, ns -645, ew -685, both -926. First run's plain loss in
  every cell (2,537, -3,155) did not replicate on plain (flat here); PD loss
  replicated. Rest of `t17 - base` is `g17 - base` (11,257, +8,074 / +195).
- `g17 - base` suit length: five 7,660 (+3,147 / -2,630); six or more 3,597
  (+4,927 / +2,825). First run had five-card suits flat (9,836, +453); here
  they gain on plain and lose PD. Suit-bid level: one 322 (+642 / +783), two
  5,481 (+2,399 / -2,624), three 5,454 (+5,033 / +2,036).
- `g17 - base` partner: silent 9,864 (+7,286 / -411), had bid 1,393 (+788 /
  +606). `base`'s action: doubled again 9,326 (+8,224 / +6,295), passed 1,883
  (-89 / -6,035), bid 48 (-61 / -65). Declarer (arm, `base`): us both 4,726
  (+5,886 / +9,015); them both 1,314 (+2,803 / +2,321); arm them, `base` us
  1,175 (+2,156 / +7,176); arm us, `base` them 4,042 (-2,771 / -18,317). PD
  cost is declaring what `base` would defend, concentrated where `base` passed.
- `c18g17 - g17` by first divergent call: our side's first action 14,730
  (+5,687 / +2,245); doubler's second turn 633 (+384 / -1,048), 593 with a
  four-card unbid major (partner silent on all 633); later turn 4. The 633
  are hands the raised ceiling lets bid a suit where `g17` doubles again or
  passes; the gate does not hold them back (agent's inference: the overcall
  rule itself fires at the doubler's second turn under the raised ceiling,
  the "later turn" class of the `overcall-ceiling` read; not traced in code).
- `c18g17 - g17` (all divergent boards) by opening level (plain / PD by
  cell): one-level none 2,753 (+2,369 / +1,013), ns 2,627 (+2,938 / +1,850),
  ew 2,771 (+1,880 / +321), both 2,620 (+2,266 / +985), all cells positive on
  both scorers (IMPs/board: none +0.0014 / +0.0006, ns +0.0018 / +0.0011, ew
  +0.0011 / +0.0002, both +0.0014 / +0.0006); higher none 1,356 (-559 / -435),
  ns 925 (+456 / +689), ew 1,352 (-2,565 / -2,696), both 963 (-688 / -504).

Connects to A/B `overcall-ceiling-over-preempt` (previous section), whose
capped-ceiling win was conditional on a control with the doubler's contested
tail. Against `base`, capped ceiling 18 measured +0.0021, +0.0025, +0.0016,
+0.0020 plain (none, ns, ew, both); against completed control `g17`, these
one-level openings give +0.0014, +0.0018, +0.0011, +0.0014 in-sample. About
two thirds of the gain survives, in sample and split after the read; it owes
its own run on a fresh seed.

**Decisions for jdh8** (agent flips nothing), by the rule: (1) proposed:
`doubler_new_suit_contested = Some(17)` with
`doubler_new_suit_contested_major_double = true`, length 5 (a flip owes
`scripts/smoke-identity.sh` with `default`); (2) `overcall_ceiling` stays 16.

**Agent's reading**: the doubler naming its suit once they bid again is the
mainstream line, so no item-10 trace is owed for the tail. It replicated on a
second fresh seed and wins plain 4/4 with or without the gate. The gate costs
nothing on plain and recovers PD in every cell. Six cards is the PD-clean
half; five-card suits add plain and cost PD, and the rule keeps them.

### The capped ceiling against the completed control: A/B queued (2026-12-30), read owed

`overcall-ceiling-over-preempt` (read 2026-12-30, above) found capped ceilings
18 and 20 (`overcall_ceiling`, `overcall_ceiling_over_preempt = Some(16)`) win
plain 4/4 against the default ladder, conditional under `docs/measurement.md`
item 10: over half the gain sat where the control's doubler could only double
a second time. `doubler-new-suit-contested-major` (read 2026-12-30, above)
completed that mainstream line (`g17 - base` wins plain 4/4) but measured only
uncapped ceiling 18 against it (non-inferior at ew, not 4/4). This run tests
the capped ceiling against that control; no code change (every knob exists).

Queued via `scripts/queue-ab.sh` as pueue 19: runner
`scripts/ab-overcall-ceiling-capped-contested.sh`, results
`ab-results/overcall-ceiling-capped-contested`; `american_instinct()` ladder vs
BBA, one fresh seed, 1,638,400 boards/arm/cell, four cells. Control `g17` sets
`doubler_new_suit_contested = Some(17)`, ceiling 16,
`doubler_new_suit_contested_major_double`; `c18p16g17` / `c20p16g17` raise
ceiling to 18 / 20, cap 16. Diffs: `c18p16g17 - g17`, `c20p16g17 - g17`,
`c20p16g17 - c18p16g17`.

Prediction (in-sample, post-read split of `c18g17 - g17` divergent boards in
`doubler-new-suit-contested-major` where they opened at the one level; expect
less), IMPs/board plain / PD at none, ns, ew, both: `c18p16g17 - g17`
+0.0014 / +0.0006, +0.0018 / +0.0011, +0.0011 / +0.0002, +0.0014 / +0.0006
(plain half-width about 0.0005; no ceiling-20 prediction beyond sign).

Pre-registered rule (runner header; agent proposal, jdh8 may replace before
read; plain DD verdict, PD guard, delta 0.002 IMPs/board, worst-cell verdict;
against BBA a PD loss is recorded, not a veto): if `c20p16g17` wins plain 4/4
and `c20p16g17 - c18p16g17` loses plain in no cell, propose ceiling 20, cap
16; else if `c18p16g17` wins plain 4/4, propose ceiling 18, cap 16; else both
ceiling knobs stay recorded opt-ins and the lane closes (a plain loss in any
cell owes a trace by class first). Proposals presume doubler's tail (`Some(17)`
with major gate): ceiling flips with or after it, never before; a flip is
jdh8's and owes `scripts/smoke-identity.sh` with `default`.

Read-first checks owed: fired/cell; no divergent board has their opening above
the one level; class first divergent call (arm suit vs control double, pass,
notrump, later turn); item-10 trace of intended class by declaring side/arm and
control doubler's next turn (named suit, doubled again, passed, double passed
out); split by cell, overcall level, suit length (5/6+), seat, overcaller HCP.

### The doubler's suit in the contested tail, flipped 2026-12-30

Decided 2026-12-30 by jdh8 ("Flip the doubler's tail as recommended"), under
`decision.instinct`: `doubler_new_suit_contested = Some(17)` (was `None`),
`doubler_new_suit_contested_major_double = true` (was `false`). After our
first-action takeout double and their bid, 17 points (with length) and a 5+
unbid suit (`doubler_new_suit_contested_length` stays 5) bid cheapest to 3:
`(1♠) X (2♠) - - 3♦` on `A2.K4.AKJ954.KQ9`; 4+ in another unbid major doubles
again (`AQ32.4.AKJ95.KQ9` over `(1♥) X (2♥) - -`). Natural, no alert, no
reading (`reading.doubler_suit` `false`; `doubler-new-suit-over-notrump`, pueue
18 in flight). A/B `doubler-new-suit-contested-major` (pueue 16, ladder vs BBA,
1,638,400/cell, 4 cells, SEED_BASE 1798579876682350335), pre-registered clause
1: `g17 - base` plain +0.0015, +0.0016, +0.0009, +0.0009 IMPs/board (win 4/4,
none/ns/ew/both); PD +0.0005, +0.0004, -0.0003, -0.0004 (win none, non-inferior
ns/ew/both); pooled 11,257 board-cells (3,344 deals), +8,074/+195 plain/PD.
Second fresh seed: `doubler-new-suit-contested` ungated won plain none/ns,
non-inferior ew/both, 4/4 here (`t17 - base`); gate flat on plain, wins PD 4/4.

No trade-off recorded: PD is not a win at ns/ew/both (5-card suits gain plain,
cost PD: 7,660 board-cells, +3,147/-2,630); vs BBA PD is recorded, no veto.

Ladder arms (`american_instinct()`, `strawberry_instinct()`) move by design;
`american()` should not (defensive rule the net floors, no reading). Identity
`smoke-doubler-new-suit-contested-flip` (`scripts/smoke-identity.sh`,
`default`, 400,000 boards, seed 1, pre-flip control), pueue 20, read owed; next
BBA anchor carries it. `bba-gen` off: `--ns-doubler-new-suit-contested 0`
(rule), `--ns-doubler-new-suit-contested-major-double false` (gate; bare flag
on, runners unchanged). `overcall-ceiling-capped-contested` (pueue 19;
`overcall_ceiling` stays 16 pending it) sets tail flags on all arms, so control
`g17` is default; away queue (2026-12-31 20:00 freeze, ladder arms) carries it.
