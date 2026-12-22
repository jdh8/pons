# The double by an opener whose partner passed the opening

This file holds the trace, authoring and A/B read for
`passed_opening_double_floor`, part of
[the deterministic campaign](../ml-opt-out.md); "§N" refers to that plan's
sections.

## Opener's double facing a passed opening: traced and authored (2026-12-17)

### Scope and method

This lane is a slice of "the net passes, the ladder doubles" (5,113 boards,
+3,603 plain / +12,451 PD at the ninth anchor), the largest PD worth left on
the worklist.

An ad hoc script read `diff.floor.{none,both}.jsonl` of BBA anchor `b8a0adab`
(409,600 boards, none and both vulnerable), scoring net minus ladder in plain
double-dummy IMPs / perfect-defense IMPs. A board enters the slice when, in
the ladder's auction, we opened one of a suit, LHO and partner passed, and
the opener later doubles with partner still silent, at or after the board's
first divergent call.

Caveat: this is a trace, not a measurement. Boards where both floors double
are absent, and a board whose first divergence came earlier carries that
call's swing too.

### Trace findings

The lead started with the net's redouble: over `1x - - (X)` the net redoubles
on 18 HCP or more where the ladder passes (138 boards, +457 / +756). The
redouble itself earns nothing. The net then passes their advance and defends;
the ladder, having passed, doubles the advance on its 18 count and plays a
two- or three-level contract opposite a hand that could not respond
(`1♣ - - (X) - (2♣) - - X` and on to `3♠`).

The double is the losing call, and it loses wherever the opener makes it
(+0.0040 / +0.0060 IMPs/board over 409,600):

| Opener's HCP | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| 12-14 | 285 | +417 | +671 |
| 15-17 | 179 | +378 | +411 |
| 18-19 | 338 | +645 | +1,135 |
| 20+ | 70 | +200 | +225 |
| All | 872 | +1,640 | +2,442 |

By the level of their live bid (boards, plain / PD):

| Opener's HCP | One level | Two level |
| --- | ---: | ---: |
| 12-14 | 229 (+326 / +464) | 51 (+111 / +212) |
| 15-17 | 103 (+180 / +168) | 72 (+183 / +243) |
| 18-19 | 198 (+257 / +394) | 120 (+404 / +692) |
| 20+ | 33 (+116 / +135) | 35 (+73 / +76) |

By what opponents did after the opening was passed round:

| Opponents' action | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| Balancing `(1♠)` | 171 | +184 | +384 |
| Balancing `(1♥)` | 141 | +218 | +95 |
| Balancing `(1♦)` | 59 | +29 | +56 |
| Balancing `(2♣)` | 41 | +38 | +136 |
| Balancing double, advance `1♥` | 99 | +193 | +228 |
| Balancing double, advance `2♣` | 91 | +143 | +340 |
| Balancing double, advance `1♠` | 70 | +192 | +305 |
| Balancing double, advance `2♦` | 64 | +276 | +405 |
| Balancing double, advance `2♥` | 41 | +134 | +126 |

### Realistic target for a floor

Splitting the 872 boards by when the two floors first diverge:

- **Ladder's double is the first divergent call** (374 boards, +526 / +550):
  the net passes there on 125 (+158 / +324) and bids on the rest: `1♠` on 66
  (+81 / -35), `2♦` on 53 (+77 / +73), `1NT` on 39 (+21 / +40), `2♥` on 30
  (+63 / +50).
- **An earlier call already differed** (498 boards, +1,114 / +1,892): the
  redouble on 130 of them (+445 / +782). At the ladder's double, the net
  passes on 220 (+741 / +1,253) and its auction has ended on 106 (+42 /
  +208).

A floor makes the ladder pass where it has no other rule, so the boards where
the net passes are the honest target: 345 boards, +899 / +1,577 (+0.0022 /
+0.0039 IMPs/board).

### Why the ladder doubles

The generic takeout doubles ask for shortness and 12 HCP, or 17 points on
any shape, whoever has shown what. Existing floors do not reach this seat:
`wide_two_level_double_floor` (19) binds an opener only in the direct seat
at the two level, sparing the pass-out seat on purpose for a partner who is
trapping over an overcall. A partner who passed the opening over a pass is
not trapping.

### Authored rule (default `Some(18)` since 2026-12-17)

- **Knob and CLI:** `decision.instinct.passed_opening_double_floor`, an
  `Option<u8>` on `InstinctProfile`, `None` the opt-out. Exposed
  as `bba-gen --ns-passed-opening-double-floor HCP`, with no web toggle.
- **Behavior:** `Some(n)` demands `n` HCP of either generic takeout double
  when we opened one of a suit, LHO and partner passed it, and partner has
  only passed since. `Some(38)` never doubles there.
- **Interaction:** sits beside the other floors in `second_double_floor_ok`,
  and the highest applies; the three-level shape gates still bind.
- **Bound examples:**
  - `1♦ - - (1♠)` with `3.KJ54.AQ865.K72`: doubles off and at `Some(13)`,
    not at `Some(15)`.
  - `1♣ - - (X) - (1♥) - -` with `AQ76.7.AK5.KQ873`: doubles off and at
    `Some(18)`, not at `Some(20)`.
- **Not bound:** `1♦ (1♠) - -` (partner passed over an overcall), any auction
  where partner has acted, or a hand that did not open.
- **Scope:** nothing is authored for the redouble, and nothing replaces the
  double; the hand falls to the ladder's other rules, mostly a pass.
- **Test:** `passed_opening_double_floor_gates_the_openers_double`.

### A/B design and what is owed

Queued 2026-12-17 via `scripts/ab-passed-opening-double.sh` as
`passed-opening-double`, writing results to
`ab-results/passed-opening-double`:

- **Setup:** ladder (`--our-floor american-instinct`) vs BBA, 819,200
  boards/arm/cell, four vulnerability cells, one fresh seed.
- **Arms:** `base`, `d15`, `d18`, `d20`, `d38` (the floor at 15, 18, 20 and
  never).

Upper-bound predictions (at most, in IMPs/board; `d38` on 0.21% of boards;
expect `d38` near +0.0022 / +0.0039):

| Arm | Floor | Upper bound (plain / PD) |
| --- | --- | ---: |
| `d15` | 15 | +0.0010 / +0.0016 |
| `d18` | 18 | +0.0019 / +0.0026 |
| `d20` | 20 | +0.0035 / +0.0054 |
| `d38` | never | +0.0040 / +0.0060 |

**Pre-registered decision rule** (in the runner header; the agent's proposal,
which jdh8 may replace before the read):

- Read each arm against `base`, and the steps `d18 - d15`, `d20 - d18`,
  `d38 - d20`, worst cell per scorer.
- Walking up from `d15`, the highest floor that wins plain in all four cells
  with no step up to it a plain loss in any cell is proposed as the default.
- No arm winning 4/4 leaves the knob `None`.
- A plain loss in any cell owes a trace of the worst boards first.

The flip is jdh8's and owes `scripts/smoke-identity.sh`
with `default`: the node is competitive (we opened), so shipped `american()`
answers with the net and should not consult the rule.

### The A/B, read 2026-12-17

**Setup.** Pueue 6 `passed-opening-double` ran
`scripts/ab-passed-opening-double.sh` on snapshot `e5b1058a` with
`SEED_BASE=1797464007981579860`, ladder (`american_instinct()`) vs BBA,
819,200 boards/arm/cell over four hours. The knob
`decision.instinct.passed_opening_double_floor` sets an HCP floor for
opener's takeout double when partner passed the opening and has only passed
since, e.g. `1♦ - - (1♠) X` and `1♣ - - (X) - (1♥) - - X`. Arms were `base`
(`None`), `d15`, `d18`, `d20`, and `d38` (never). Plain double-dummy IMPs
are the verdict; PD is the guard (a loss is recorded and is no veto against
BBA), NI is non-inferior, and delta is 0.002 IMPs/board.

**Read-first check.** Every divergent board (`d15` 2,293, `d18` 3,557, `d20`
7,019, `d38` 7,651) parts at opener's turn after `1x - -` with partner
silent, where `base` doubles and the arm passes. The arm never found another
call: the barred hand always passed. On 41 `d18` boards, opener had already
acted again before that turn.

| Pair | Cell | Fired | Plain | PD | Verdicts |
| --- | --- | ---: | --- | --- | --- |
| d15-base | none | 581 | +0.0007 +-0.0003 | +0.0005 +-0.0003 | win / win |
| d15-base | ns | 566 | +0.0011 +-0.0003 | +0.0011 +-0.0003 | win / win |
| d15-base | ew | 577 | +0.0011 +-0.0004 | +0.0006 +-0.0004 | win / win |
| d15-base | both | 569 | +0.0015 +-0.0004 | +0.0012 +-0.0004 | win / win |
| d18-base | none | 897 | +0.0010 +-0.0003 | +0.0010 +-0.0004 | win / win |
| d18-base | ns | 882 | +0.0016 +-0.0004 | +0.0020 +-0.0004 | win / win |
| d18-base | ew | 895 | +0.0014 +-0.0005 | +0.0012 +-0.0005 | win / win |
| d18-base | both | 883 | +0.0021 +-0.0005 | +0.0022 +-0.0005 | win / win |
| d20-base | none | 1794 | +0.0001 +-0.0005 | +0.0029 +-0.0006 | NI / win |
| d20-base | ns | 1715 | +0.0019 +-0.0005 | +0.0052 +-0.0007 | win / win |
| d20-base | ew | 1792 | +0.0010 +-0.0006 | +0.0038 +-0.0007 | win / win |
| d20-base | both | 1718 | +0.0029 +-0.0006 | +0.0061 +-0.0008 | win / win |
| d38-base | none | 1964 | -0.0004 +-0.0005 | +0.0029 +-0.0006 | NI / win |
| d38-base | ns | 1861 | +0.0015 +-0.0005 | +0.0052 +-0.0007 | win / win |
| d38-base | ew | 1964 | +0.0005 +-0.0006 | +0.0039 +-0.0007 | NI / win |
| d38-base | both | 1862 | +0.0026 +-0.0007 | +0.0062 +-0.0008 | win / win |
| d18-d15 | none | 316 | +0.0002 +-0.0002 | +0.0005 +-0.0002 | win / win |
| d18-d15 | ns | 316 | +0.0005 +-0.0002 | +0.0009 +-0.0003 | win / win |
| d18-d15 | ew | 318 | +0.0003 +-0.0003 | +0.0006 +-0.0003 | win / win |
| d18-d15 | both | 314 | +0.0006 +-0.0003 | +0.0009 +-0.0003 | win / win |
| d20-d18 | none | 897 | -0.0009 +-0.0003 | +0.0019 +-0.0004 | loss / win |
| d20-d18 | ns | 833 | +0.0003 +-0.0004 | +0.0032 +-0.0005 | NI / win |
| d20-d18 | ew | 897 | -0.0005 +-0.0004 | +0.0026 +-0.0005 | loss / win |
| d20-d18 | both | 835 | +0.0008 +-0.0004 | +0.0039 +-0.0006 | win / win |
| d38-d20 | none | 170 | -0.0005 +-0.0002 | -0.0000 +-0.0002 | loss / NI |
| d38-d20 | ns | 146 | -0.0004 +-0.0002 | +0.0000 +-0.0002 | loss / NI |
| d38-d20 | ew | 172 | -0.0005 +-0.0002 | +0.0002 +-0.0002 | loss / NI |
| d38-d20 | both | 144 | -0.0004 +-0.0002 | +0.0001 +-0.0002 | loss / NI |

**Breakdown.** Pairs below are plain / PD IMPs summed over all four cells.
Totals vs `base` and one-step HCP-band increments (barring the double on
each band):

| Arm | Boards | Total vs `base` | HCP band | Step boards | Step |
| --- | ---: | --- | --- | ---: | --- |
| `d15` | 2,293 | +3,619 / +2,772 | 12-14 | 2,293 | +3,619 / +2,772 |
| `d18` | 3,557 | +4,994 / +5,216 | 15-17 | 1,264 | +1,375 / +2,444 |
| `d20` | 7,019 | +4,839 / +14,752 | 18-19 | 3,462 | -155 / +9,536 |
| `d38` | 7,651 | +3,426 / +14,998 | 20+ | 632 | -1,413 / +246 |

Breakdown of `d18` vs `base` (3,557 boards, +4,994 / +5,216):

| Slice | Category | Boards | Plain / PD |
| --- | --- | ---: | --- |
| Sequence | Their balancing overcall | 1,924 | +2,916 / +1,653 |
| Sequence | Their double and advance | 1,633 | +2,078 / +3,563 |
| Their live bid | One | 2,647 | +3,607 / +2,346 |
| Their live bid | Two | 910 | +1,387 / +2,870 |
| `base`'s double led | Theirs doubled | 830 | +2,962 / +299 |
| `base`'s double led | Ours doubled | 143 | +1,357 / +1,453 |
| `base`'s double led | Theirs redoubled | 54 | +670 / +4 |
| `base`'s double led | Ours undoubled | 933 | +433 / +4,392 |
| `base`'s double led | Theirs undoubled | 1,597 | -428 / -932 |

Trace of the `d20-d18` loss at `none` and `ew` (the 18-19 HCP step; N/S are
vulnerable in `ns` and `both`):

| Slice | Category | Boards | Plain / PD |
| --- | --- | ---: | --- |
| Vulnerability | Not vulnerable | 1,794 | -1,081 / +3,674 |
| Vulnerability | Vulnerable | 1,668 | +926 / +5,862 |
| Sequence | After their balancing overcall | 1,549 | -1,038 / +2,096 |
| Sequence | After their double and advance | 1,913 | +883 / +7,440 |
| Their level | One | 2,035 | -1,283 / +2,793 |
| Their level | Two | 1,235 | +985 / +5,712 |
| Their level | Three | 192 | +143 / +1,031 |
| `base`'s double led | Ours | 2,296 | +900 / +9,796 |
| `base`'s double led | Theirs doubled for penalty | 732 | -1,565 / -381 |
| `base`'s double led | Theirs undoubled | 296 | -551 / -950 |

At 18-19 HCP the double earns its keep over a one-level bid and not over a
two-level one. The one-level loss is mostly the boards where the double led
to our own undoubled contract (1,295 boards, -809 / +3,429) or pushed them
into another undoubled one (224, -457 / -747); their bid passed out doubled
is 318 (-210 / -2). The `d38-d20` step loses plain in
all four cells: at 20+ HCP, the double is right.

**Against the prediction.** Per-board plain / PD IMPs against the prior
bounds and expectation (`d15` measured slightly over the plain bound):

| Arm | Prior | Measured |
| --- | --- | --- |
| `d15` | bounded at +0.0010 / +0.0016 | +0.0011 / +0.0008 |
| `d18` | bounded at +0.0019 / +0.0026 | +0.0015 / +0.0016 |
| `d20` | bounded at +0.0035 / +0.0054 | +0.0015 / +0.0045 |
| `d38` | expected near +0.0022 / +0.0039 | +0.0010 / +0.0046 |

**Verdict.** By the pre-registered rule, `d18` wins plain and PD in all four
cells, and `d18-d15` wins all four cells too. `d20` does not win plain at
`none`, and `d20-d18` is a plain loss at `none` and `ew`.
`passed_opening_double_floor = Some(18)` is proposed to jdh8. The knob stays
`None` until the flip, which is jdh8's. User impact: none (default off).

**What is owed.** The flip to `Some(18)` is jdh8's and owes
`scripts/smoke-identity.sh` with `default`. Recorded proposal, not authored:
raising the floor to 20 only when their live bid is at the two level or
higher, about +0.0003 plain / +0.0021 PD a board on this seed, chosen after
the read.

### Flipped 2026-12-17

jdh8 took the flip on the read above: `passed_opening_double_floor = Some(18)`
is the crate default and `None` the opt-out. The ladder arm moves by design;
`american()` does not. Pueue `smoke-three-flips` (`scripts/smoke-identity.sh`,
arm `default`, 400,000 boards, seed 1, the three flips of the day on together
against `aff3d1e6`) reads IDENTICAL. The runner's `base` arm is no longer the
off arm at HEAD; rerun from a pre-flip checkout.

### The floor from the two level up: authored 2026-12-17

`decision.instinct.passed_opening_double_high_floor` (`Option<u8>`, default
`None`, byte-identical) is a companion to `passed_opening_double_floor`
(default `Some(18)`): the HCP floor for the ladder's takeout double by an
opener whose partner passed the one-level suit opening over LHO's pass and has
only passed since. `Some(n)` demands `n` HCP of that double only when their
live bid is at the two level or higher (`1♦ - - (2♣) X`,
`1♣ - - (X) - (2♥) - - X`). The higher of the two floors applies, so a value
below the base floor does nothing. Over a one-level bid nothing changes.

In the read of A/B `passed-opening-double`, the step `d20 - d18` (opener's
18-19 HCP, 3,462 boards of 3,276,800) lost plain at none and ew. By level of
their live bid, barring the double scored:

| Live bid level | Boards | Plain IMPs | PD IMPs |
| --- | ---: | ---: | ---: |
| One level | 2,035 | -1,283 | +2,793 |
| Two level | 1,235 | +985 | +5,712 |
| Three level | 192 | +143 | +1,031 |

At 18-19 HCP the double pays over a one-level bid and not from the two level
up. The split was chosen after that read, so the new run is its first honest
test; no measurement yet.

- Knob: `decision.instinct.passed_opening_double_high_floor: Option<u8>`,
  default `None`.
- CLI: `bba-gen --ns-passed-opening-double-high-floor <HCP>`.
- Test: `passed_opening_double_high_floor_binds_from_the_two_level`.

A/B `passed-opening-double-high` was queued 2026-12-17 using runner
`scripts/ab-passed-opening-double-high.sh` (pueue label
`passed-opening-double-high`): ladder (`american_instinct()`) vs BBA,
1,638,400 boards per arm per cell across four vulnerability cells, arms `base`
(the default, 18 at every level) and `h20` (the high floor at 20). Prediction:
`h20` fires on about 0.044% of boards, about +0.0003 plain / +0.0021 PD IMPs a
board; the plain effect is near the resolution of a cell.

Pre-registered rule (agent's proposal; jdh8 may replace it before the read):
delta 0.002 IMPs/board, plain DD is the verdict, PD the guard, worst cell per
scorer.

- `h20` wins plain 4/4: `Some(20)` proposed to jdh8 as the default; the flip
  is his and owes `scripts/smoke-identity.sh` with `default`.
- Plain non-inferior 4/4 without winning 4/4: knob stays `None`, PD reported,
  lane closes as a recorded opt-in.
- A plain loss in any cell: knob stays `None` and the worst boards are traced
  by class.

### The floor from the two level up, read 2026-12-18

**Setup.** Pueue 4 `passed-opening-double-high` (commit `60892045`,
`scripts/ab-passed-opening-double-high.sh`, `SEED_BASE=1797514760510742158`),
ladder (`american_instinct()`, we sit N/S) vs BBA, 1,638,400 boards/arm/cell,
3.4 hours. `base` is the default (`passed_opening_double_floor = Some(18)` at
every level); `h20` adds `passed_opening_double_high_floor = Some(20)`, so an
opener whose partner passed the opening needs 20 HCP, not 18, to make a
takeout double when their live bid is at the two level or higher, e.g.
`1♦ - - (2♣) X`. The deal-overlap tool finds 0 deals shared with the first
A/B's seed.

**Read-first check.** All 3,784 divergent boards part where `base` doubles and
`h20` passes, opener on 18-19 HCP, partner silent, their live bid at the two
level (3,283 boards) or three level (501).

**Results.** `h20` minus `base` by cell (plain is the verdict, PD the guard):

| cell | fired | plain | PD | verdict | IMPs plain/PD |
| --- | ---: | ---: | ---: | --- | ---: |
| none | 980 | -0.0003 +-0.0002 | +0.0016 +-0.0003 | loss/win | -566/+2,559 |
| ns | 906 | +0.0003 +-0.0002 | +0.0023 +-0.0003 | win/win | +566/+3,842 |
| ew | 984 | -0.0001 +-0.0002 | +0.0019 +-0.0003 | NI/win | -204/+3,126 |
| both | 914 | +0.0007 +-0.0003 | +0.0028 +-0.0003 | win/win | +1,065/+4,510 |

Total: +861 plain / +14,037 PD on 3,784 boards. By our vulnerability:
vulnerable (ns, both) 1,820 boards, +1,631 / +8,352; not vulnerable (none,
ew) 1,964 boards, -770 / +5,685. By level: two 3,283 (+559 / +11,768); three
501 (+302 / +2,269). By sequence: their balancing double 2,356 (+1,133 /
+10,228); their balancing overcall 1,428 (-272 / +3,809).

**Trace of the loss.** Not-vulnerable boards (`h20` minus `base`) by how
`base`'s auction ended:

| `base` auction outcome (not vul) | boards | plain | PD |
| --- | ---: | ---: | ---: |
| their partscore doubled | 393 | -1,056 | -55 |
| their partscore undoubled | 140 | -358 | -558 |
| their game doubled | 91 | -441 | -433 |
| their game undoubled | 7 | -34 | -64 |
| our game undoubled | 269 | -143 | +1,322 |
| our game doubled | 36 | +54 | +87 |
| our partscore undoubled | 961 | +716 | +4,752 |
| our partscore doubled | 67 | +492 | +634 |

The runner header guessed the cause would be the strong hand passing out
their partscore with a game on for us; that class costs only -143 not
vulnerable. The larger loss is doubles partner leaves in: their partscore
doubled and beaten. Vulnerable, the same left-in class is 331 boards
(-1,006 / -12), but our undoubled partscores pay more for being kept out of
(983 boards, +2,156 / +6,467, against +716 / +4,752 not vulnerable).

By opener's length in their last suit across all cells (boards, plain / PD):
void 110 (-128 / +22), singleton 823 (-1,373 / +534), doubleton 1,259
(+21 / +4,193), three 895 (+136 / +3,501), four or more 697 (+2,205 /
+5,787). Barring the double loses on shortness and gains on length in their
suit.

On 1,176 boards (-246 / +3,084) the barred double was not opener's first
action since the opening, against 2,608 boards (+1,107 / +10,953) where it
was. Of the 1,176, opener had already doubled at a lower level on 901 (-249 /
+2,008), which the first trace did not contain, because its arm barred that
earlier double too; on the other 275 (+3 / +1,076) opener had rebid a suit.
Plain per cell on opener's first action is none -0.00018 +-0.00016, ns
+0.00025 +-0.00019, ew +0.00007 +-0.00019, and both +0.00053 +-0.00022, so
that class alone also loses at none.

**Against the prediction.** Predicted 0.044% of boards fired and +0.0003
plain / +0.0021 PD a board; measured 0.058% and +0.0001 / +0.0021 averaged
over the four cells. Without the 901 boards of an
earlier double the rate is 0.044%, as predicted.

**Verdict.** Under the pre-registered rule, a plain loss in any cell leaves
the knob `None`. Plain loses at none, so `passed_opening_double_high_floor`
stays `None`. The PD win in all four cells does not rescue it: PD credits
doubles of our failing contracts that BBA did not make.

**What is owed.** Nothing. Two ideas are recorded for jdh8, not authored:
the same floor only while we are vulnerable (ns and both win plain), and
barring the double on length in their suit (four or more cards) instead of
on strength. Both were read off this seed, so either needs a fresh seed.

### Two follow-ups to the high floor: authored 2026-12-18

The read of `passed-opening-double-high` above left two ideas, both read off
that seed and so owing a fresh one. Both are now knobs on `InstinctProfile`,
default `None` and byte-identical while off.

`decision.instinct.passed_opening_double_high_length: Option<u8>` sets the
most cards in the suit of their live bid for the passed-opening double when
that bid is at the two level or higher and partner has stayed silent.
`Some(3)` bars the double on four or more cards at any strength
(`1♦ - - (2♣) X` with four clubs passes). Evidence is the 3,784 boards the
high floor barred (opener's 18-19 HCP, four cells of 1,638,400), split by
opener's length in their last suit (IMPs for barring):

| Opener's length in their suit | Boards | Plain IMPs | PD IMPs |
| --- | ---: | ---: | ---: |
| Void | 110 | -128 | +22 |
| Singleton | 823 | -1,373 | +534 |
| Doubleton | 1,259 | +21 | +4,193 |
| Three | 895 | +136 | +3,501 |
| Four or more | 697 | +2,205 | +5,787 |

The knob also bars the 20+ HCP double on four cards, which that run never
moved.

`decision.instinct.passed_opening_double_high_floor_vulnerable: Option<u8>`
replaces `passed_opening_double_high_floor` while our side is vulnerable,
even when that knob is `None`. `Some(20)` is the earlier `h20` arm in the two
cells where it won plain (ns +0.0003 +-0.0002, both +0.0007 +-0.0003). In
that run, barring gained +1,631 plain / +8,352 PD IMPs on 1,820 vulnerable
boards and scored -770 plain / +5,685 PD IMPs on 1,964 not-vulnerable boards.

- CLI: `bba-gen --ns-passed-opening-double-high-length <CARDS>` and
  `bba-gen --ns-passed-opening-double-high-floor-vulnerable <HCP>`.
- Tests: `passed_opening_double_high_length_bars_length_in_their_suit` and
  `passed_opening_double_high_floor_splits_by_our_vulnerability`.

#### A/B `passed-opening-double-length` (queued 2026-12-18)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-passed-opening-double-length.sh`; read 2026-12-19, below.
Ladder vs BBA (`--our-floor american-instinct` on both arms),
one fresh seed, 1,638,400 boards per arm per cell. Arms: `base` and `l3`
(`passed_opening_double_high_length = Some(3)`) in all four cells; `v20`
(`passed_opening_double_high_floor_vulnerable = Some(20)`) in ns and both
only, since it cannot move the other two. The two are not nested; each is
read against `base`. Plain DD is the verdict and PD is the guard, delta 0.002
IMPs/board, a scorer's verdict is its worst cell; against BBA a PD loss is
recorded and is no veto.

Predictions from the prior seed: `l3` fires on about 0.011% of boards (about
175 a cell), +0.0003 plain / +0.0009 PD; `v20` fires on about 0.056% of
boards, +0.0003 plain / +0.0023 PD at ns and +0.0007 plain / +0.0028 PD at
both.

Pre-registered decision rule, per arm, the high floor's own (agent's
proposal; jdh8 may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- Wins plain in every cell it runs: its value is proposed as the default (if
  both win, both are proposed and their joint effect is not measured here).
- Plain non-inferior everywhere without winning every cell: stays `None`, PD
  reported, a recorded opt-in.
- A plain loss in any cell: stays `None`, worst boards traced by class.

### The two follow-ups, read 2026-12-19

**Setup.** Pueue 7 `passed-opening-double-length` (commit `d5ac9016`, whose
unsigned twin `89e43eb0` is the SHA in the logs; runner
`scripts/ab-passed-opening-double-length.sh`;
`SEED_BASE=1797643167933994463`), ladder (`american_instinct()`, we sit N/S)
vs BBA, 1,638,400 boards/arm/cell, 4.0 hours. `base` is the default; `l3`
sets `passed_opening_double_high_length = Some(3)` in all four cells; `v20`
sets `passed_opening_double_high_floor_vulnerable = Some(20)` at ns and both
only. Each arm is read against `base`. The deal-overlap tool finds 0 deals
shared with `passed-opening-double-high` (checked at ns and both), so this is
the fresh seed both ideas owed.

**Read-first check.** "Fired" counts boards whose result differs. For `l3`,
all 934 such boards part where `base` doubles and `l3` passes, at opener's
turn after `1x - -`, partner silent, their live bid at the two level, opener
holding four or more cards in that suit; no three-level board appears because
`three_level_double_shortness` already bars that double in `base`. For `v20`,
all 1,927 boards part where `base` doubles and `v20` passes, opener on 18-19
HCP, partner silent, their live bid at the two level (1,698 boards) or three
level (229); fired 959 / 968 at ns / both, against 906 / 914 for `h20` on the
earlier seed.

**Results.** `l3` minus `base` by cell:

| cell | fired | plain | PD | verdict | IMPs plain/PD |
| --- | ---: | ---: | ---: | --- | ---: |
| none | 228 | +0.0003 +-0.0001 | +0.0011 +-0.0002 | win/win | +495/+1,746 |
| ns | 237 | +0.0005 +-0.0001 | +0.0013 +-0.0002 | win/win | +793/+2,126 |
| ew | 228 | +0.0006 +-0.0001 | +0.0013 +-0.0002 | win/win | +917/+2,083 |
| both | 241 | +0.0008 +-0.0002 | +0.0015 +-0.0002 | win/win | +1,255/+2,480 |

Total +3,460 plain / +8,435 PD on 934 boards.

`v20` minus `base` by cell:

| cell | fired | plain | PD | verdict | IMPs plain/PD |
| --- | ---: | ---: | ---: | --- | ---: |
| ns | 959 | +0.0005 +-0.0002 | +0.0027 +-0.0003 | win/win | +836/+4,378 |
| both | 968 | +0.0008 +-0.0003 | +0.0031 +-0.0003 | win/win | +1,359/+5,043 |

Total +2,195 plain / +9,421 PD on 1,927 boards.

**Trace of `l3`.** All four cells pooled (boards, IMPs plain / PD):

- By opener's HCP: 18-19 on 788 (+2,891 / +6,996); 20+ on 146
  (+569 / +1,439). The 20+ class is the part the earlier run never moved,
  and it gains too.
- By length in their suit: four on 628 (+1,819 / +5,018); five on 252
  (+1,287 / +2,721); six or more on 54 (+354 / +696).
- By opener's earlier action: the barred double was opener's first action
  since the opening on 848 (+3,287 / +8,007); opener had doubled before on
  86 (+173 / +428).

By how `base`'s auction ended:

| `base` outcome | boards | IMPs plain/PD |
| --- | ---: | ---: |
| our partscore undoubled | 678 | +3,387/+7,301 |
| their partscore doubled | 118 | -322/+354 |
| our game undoubled | 40 | +104/+342 |
| our partscore doubled | 34 | +177/+300 |
| their partscore undoubled | 29 | -57/-108 |
| our game doubled | 28 | +158/+256 |
| their game undoubled | 6 | +4/+0 |
| their game doubled | 1 | +9/-10 |

Under `l3`, 928 of the 934 boards end in their undoubled partscore.

The finding the authoring note did not anticipate: on 704 of the 934 boards
(+2,780 / +6,728) their live bid is in the suit we opened (opening `1♣` 376
boards, `1♦` 325, a major 3). 696 of those (+2,782 / +6,715) are one shape,
their balancing double advanced in our minor and passed there:
`1♣ - - (X) - (2♣) - - X` and the same in diamonds. BBA's `2m` there is
natural, to play (the advancer holds four or more of the suit on all 696
boards, the doubler three or fewer), and `base` makes a takeout double of it
holding four or more of the suit; partner takes it out into our undoubled
partscore. The other 230 boards,
their suit not ours, also gain: +680 / +1,707, positive in every cell (plain
+101 / +135 / +204 / +240 at none / ns / ew / both).

The one losing class is the same as in the earlier read: doubles partner
leaves in (their partscore doubled, 118 boards, -322 plain).

**`v20` net of `l3`.** The two arms overlap: 408 of `v20`'s 1,927 boards are
also `l3`'s (opener has four or more of their suit), and they carry +1,729 of
its +2,195 plain IMPs. `v20` overall and on boards `l3` does not move (net):

| cell | `v20` plain | net plain | `v20` PD | net PD | net boards | net IMPs plain/PD |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ns | +0.0005 +-0.0002 | +0.0001 +-0.0002 | +0.0027 +-0.0003 | +0.0016 +-0.0003 | 757 | +161/+2,623 |
| both | +0.0008 +-0.0003 | +0.0002 +-0.0002 | +0.0031 +-0.0003 | +0.0018 +-0.0003 | 762 | +305/+2,961 |

On top of `l3`, `v20` is plain non-inferior without a win in either cell on
this seed; this split was chosen after the read and is not a verdict. `v20`
by opener's length in their suit (boards, IMPs plain / PD): void 50
(+3 / +2), singleton 328 (-421 / +337), doubleton 671 (+173 / +2,581), three
458 (+722 / +2,637), four or more 420 (+1,718 / +3,864). The singleton loses
plain again, as on the earlier seed (-1,373 on 823 boards there).

**Against the prediction.** `l3` predicted 0.011% fired (about 175 a cell),
+0.0003 plain / +0.0009 PD; measured 0.014% (about 234 a cell, of which 197
on 18-19 HCP and 37 on 20+), +0.0005 / +0.0013 averaged over the four cells.
`v20` predicted 0.056% fired, +0.0003 / +0.0023 at ns and +0.0007 / +0.0028
at both; measured 0.059%, +0.0005 / +0.0027 and +0.0008 / +0.0031.

**Verdict.** Under the pre-registered rule, each arm wins plain in every cell
it ran (`l3` four, `v20` two), with PD winning beside it, so
`passed_opening_double_high_length = Some(3)` and
`passed_opening_double_high_floor_vulnerable = Some(20)` are both proposed to
jdh8 as defaults. The flips are his and owe `scripts/smoke-identity.sh` with
`default`. The rule did not measure their joint effect, and the overlap says
most of `v20`'s plain win is `l3`'s; the agent's recommendation is to flip
`l3` and hold `v20` until a joint A/B reads.

**What is owed.** (1) jdh8's decision on the two flips. (2) A joint A/B, `l3`
as control against `l3` plus `v20`, at ns and both, on a fresh seed: the
confirmation `v20` needs beside `l3`. (3) Recorded for
jdh8, not authored: in `1m - - (X) - (2m) - - ?` their `2m` is natural, so
opener's double could be read as penalty and left in by partner instead of
barred; that needs the reading and partner's pass authored together, and a
trace first of how often their `2m` fails.

#### A/B `passed-opening-double-joint` (queued 2026-12-19)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-passed-opening-double-joint.sh`; verdict is owed and is read with
`/pueue`. Ladder vs BBA, one fresh seed, 3,276,800 boards per arm per cell,
cells ns and both only (the knob binds only while we are vulnerable). Arms:
`l3` (`passed_opening_double_high_length = Some(3)`), the control, and
`l3v20`, which adds `passed_opening_double_high_floor_vulnerable = Some(20)`.
It measures what `v20` adds once `l3` is the default, and is moot if jdh8
does not flip `l3`. Plain DD is the verdict and PD is the guard, delta 0.002
IMPs/board, a scorer's verdict is its worst cell; against BBA a PD loss is
recorded and is no veto.

Prediction from the net-of-`l3` split of the read above: fires on about
0.046% of boards (about 1,520 a cell), +0.0001 plain at ns and +0.0002 at
both, +0.0016 / +0.0018 PD. The plain half-width at this size is about
+-0.00014, so ns is expected near the edge of a win.

Pre-registered decision rule, the high floor's own (agent's proposal; jdh8
may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- Wins plain in both cells: `Some(20)` is proposed beside `Some(3)`.
- Plain non-inferior in both without winning both: stays `None`, PD reported,
  a recorded opt-in.
- A plain loss in either cell: stays `None`, worst boards traced by class.

Read first: every divergent board parts where `l3` doubles and `l3v20`
passes, opener on 18-19 HCP, partner silent, and at the two level opener on
three or fewer cards of their suit. Breakdowns owed: by cell, by opener's
length in their suit (the singleton lost plain on both earlier seeds), by
their level, by opener's earlier action, by how `l3`'s auction ended.

#### A/B `passed-opening-double-joint`: read 2026-12-21

Pueue 13, snapshot `8cd7a20c` (unsigned twin of `3e957552`), `SEED_BASE`
`1797728865604331322`, 3,276,800 boards/arm/cell, cells ns and both (the knob
binds only while we are vulnerable), ladder vs BBA. Arms: `l3` (control,
`passed_opening_double_high_length = Some(3)`, default since 2026-12-19) and
`l3v20` (adding `passed_opening_double_high_floor_vulnerable = Some(20)`:
after `1x - -` with partner silent and their live bid at the two level or
higher, a vulnerable opener needs 20 HCP for the takeout double). Prediction
was about 1,520 a cell, plain +0.0001 at ns and +0.0002 at both, PD
+0.0016 / +0.0018.

| cell | fired | plain DD ±95% | PD ±95% | verdicts (plain / PD) |
| --- | ---: | ---: | ---: | --- |
| ns | 1,402 | +0.0001 ±0.0001 | +0.0015 ±0.0002 | win / win |
| both | 1,422 | +0.0002 ±0.0001 | +0.0017 ±0.0002 | win / win |

Pre-registered rule: `l3v20` wins plain in both cells proposes `Some(20)`
beside `Some(3)`. Verdict: plain wins 2/2 (ns +491 IMPs on 1,402 boards, both
+799 on 1,422) and PD wins 2/2, so `Some(20)` is proposed; the flip is jdh8's
and owes `scripts/smoke-identity.sh` with `default`. The plain numbers land
on the prediction; the ns interval clears zero only narrowly, as predicted.
The plain gain is small and the PD gain large: the value is mostly contracts
of our own that perfect defense doubles.

Read-first check passed on all 2,824 divergent boards: `l3` doubles and
`l3v20` passes, at the opener's turn after `1x - -` with partner silent,
opener on 18 or 19 HCP, their live bid at the two level or higher, and at the
two level opener on three or fewer cards of their suit.

Breakdowns across both cells (boards, plain / PD IMPs):

- Opener's HCP: 18 1,392 (+1,483 / +6,298); 19 1,432 (−193 / +4,428).
- Opener's length in their suit: void 96 (−199 / −88);
  singleton 642 (−875 / +409); doubleton 1,314 (+707 / +5,637);
  three 772 (+1,657 / +4,768).
- Their level: two 2,367 (+291 / +8,013); three 457 (+999 / +2,713).
- Length by level: three cards at the two level 772 (+1,657 / +4,768);
  doubleton at two 1,065 (−209 / +3,630); singleton at two 463 (−990 / −270);
  void at two 67 (−167 / −115); doubleton at three 249 (+916 / +2,007);
  singleton at three 179 (+115 / +679); void at three 29 (−32 / +27).
- Opener's earlier action: first action 1,890 (+549 / +7,129);
  doubled before 730 (+203 / +2,248); bid before 204 (+538 / +1,349).
- How `l3`'s auction ended: our contract undoubled 1,965 (+2,246 / +10,607);
  their contract doubled 586 (−1,484 / −469);
  their contract undoubled 153 (−253 / −413);
  our contract doubled 120 (+781 / +1,001).

Reading (agent's): passing gains where the double would have put us in a
contract of our own (2,085 boards, +3,027 plain / +11,608 PD) and gives part
of it back where partner would have left the double in (586 boards, −1,484
plain). The short holdings lose plain for the third seed running: void and
singleton at the two level are 530 boards at −1,157 plain / −385 PD, the
classic takeout shape, where the double is right and the floor wrongly bars
it; three cards and the three level carry the gain. A floor that kept the
double on a singleton or void at the two level is a possible follow-up
(proposal only, not queued); the split is now seen on three seeds but would
still need its own pre-registered A/B. The 19-HCP half is flat on plain (−193
on 1,432 boards) and the 18-HCP half carries the plain gain.

### The length cap, flipped 2026-12-19

jdh8 took the agent's recommendation on the read above:
`passed_opening_double_high_length = Some(3)` is the crate default and `None`
the opt-out. After `1x - -`, with partner silent and their live bid at the two
level or higher, opener does not make the takeout double on four or more cards
of their suit, at any strength. It won plain and PD in all four cells: plain
+0.0003 / +0.0005 / +0.0006 / +0.0008 at none / ns / ew / both, PD
+0.0011 / +0.0013 / +0.0013 / +0.0015 (A/B `passed-opening-double-length`,
1,638,400 boards a cell, ladder vs BBA).

`passed_opening_double_high_floor_vulnerable` stays `None`: most of its plain
gain was the cap's, so it is held for A/B `passed-opening-double-joint`, whose
control (`l3`) is now the default. The ladder arms (`american_instinct()`,
`strawberry_instinct()`) move by design; `american()` should not. Identity run
`smoke-two-flips` (`scripts/smoke-identity.sh`, arm `default`, 400,000 boards,
seed 1, this flip and the overcall raise's four-card floor on together,
control `3e957552`) read IDENTICAL on 2026-12-21: `american()` does not
move. The next BBA anchor ran behind it (`anchor-six-flips`).

The `passed-opening-double-length` runner's `base` and `v20` arms carry the
cap at HEAD; rerun from a pre-flip checkout. The joint runner passes the cap
explicitly on both arms and is unaffected. Still recorded, not authored:
reading opener's double of their natural `2m` in our opened minor as penalty.

### The vulnerable floor, flipped 2026-12-21

Decided 2026-12-21 by jdh8 on the pre-registered rule's proposal:
`passed_opening_double_high_floor_vulnerable = Some(20)` is the crate default
(was `None`), beside `passed_opening_double_high_length = Some(3)`, and
`None` restores it. After `1x - -` with partner silent and their live bid at
the two level or higher, a vulnerable opener needs 20 HCP for the takeout
double. In A/B `passed-opening-double-joint` (3,276,800 boards a cell, cells
ns and both, the cap on both arms, ladder vs BBA), plain won 2/2 at
+0.0001 ±0.0001 / +0.0002 ±0.0001 and PD won 2/2 at +0.0015 / +0.0017.

The ladder arms (`american_instinct()`, `strawberry_instinct()`) move by
design; `american()` should not (contested and defensive positions where the
net floor answers without consulting the rule). Identity run
`smoke-three-flips` (`scripts/smoke-identity.sh`, arm `default`, 400,000
boards, seed 1, the three flips of this day on together, control `32dcfd9e`)
read IDENTICAL on 2026-12-21: `american()` does not move. The next BBA anchor
is queued behind it as `anchor-three-flips`.

The unit test `passed_opening_double_high_floor_splits_by_our_vulnerability`
asserts the new default and builds its off arm. Because `bba-gen` flags only
override when given, the A/B runner's control arm (`l3`, and `base` in
earlier runners) is no longer the off arm at HEAD; rerun from a pre-flip
checkout. The one class that lost plain under the floor on three seeds, a
void or singleton in their suit at the two level (530 boards, −1,157 plain /
−385 PD in the joint run), is authored as an exception and measured on top of
this default (jdh8, same day; recorded below).

### The short holding at the two level: authored (2026-12-21)

**Why.** In A/B `passed-opening-double-joint` (read 2026-12-21), the 20-HCP
vulnerable high floor at the two level and up
(`passed_opening_double_high_floor_vulnerable = Some(20)`, above the 18-HCP
base floor `passed_opening_double_floor`) won plain in both cells, but one
class of opener's takeout double after `1x - -` (partner silent since) lost
under it: a void or singleton in their live two-level suit (530 boards,
−1,157 plain / −385 PD IMPs; ns 260, −518 / −171; both 270, −639 / −214;
singleton 463, −990 / −270; void 67, −167 / −115). The singleton lost plain
on the two earlier seeds as well. This is the classic takeout shape (e.g.
`1♣ - - (X) - (2♥) - - X` on 18 HCP and a singleton heart,
`AQ76.7.AK5.KQ873`), where the double is right and the high floor wrongly
bars it. At the three level the same holdings gained under the floor (208
boards, +83 / +706), so the exception is for the two level only. A doubleton
at the two level was flat on plain and a large PD gain (1,065 boards,
−209 / +3,630) and stays under the floor. jdh8 asked for the exception
authored (2026-12-21); because the cut was chosen post hoc after reading the
numbers, it runs on a fresh seed.

**The rule.** `decision.instinct.passed_opening_double_high_floor_short`
(`Option<u8>`, default `None`, byte-identical). `Some(n)` lifts both high
floors (`passed_opening_double_high_floor` and
`passed_opening_double_high_floor_vulnerable`) from a hand with at most `n`
cards in their suit when their live bid is a suit at the two level; the base
floor of 18 (`passed_opening_double_floor`) and the length cap still bind.
It is a real parameter (the length), not a switch for another knob. CLI:
`bba-gen --ns-passed-opening-double-high-floor-short <CARDS>`. The unit
test `passed_opening_double_high_floor_splits_by_our_vulnerability` is
extended: at `Some(1)` the vulnerable singleton doubles again, while a
doubleton and the three level stay barred.

**A/B `passed-opening-double-short` (queued 2026-12-21).** Queued through
`scripts/queue-ab.sh` with runner `scripts/ab-passed-opening-double-short.sh`
and results in `ab-results/passed-opening-double-short`. Ladder vs BBA
(`--our-floor american-instinct` on both arms), one fresh seed, 3,276,800
boards per arm per cell, cells ns and both (at the defaults the high floor
exists only while we are vulnerable, so none and ew cannot move). Arms:
`base` (the defaults since 2026-12-21) and `s1`
(`--ns-passed-opening-double-high-floor-short 1`). Prediction: about 0.008%
of boards (about 265 a cell), plain +0.00016 at ns and +0.00020 at both, PD
+0.00005 / +0.00007, less whatever regresses; plain half-width about
±0.00005. Pre-registered rule (2026-12-21, the agent's proposal; jdh8 may
replace it before the read): `s1` wins plain in both cells -> `Some(1)` is
proposed (the flip is jdh8's and owes `scripts/smoke-identity.sh` with
`default`); anything else -> stays `None`, a recorded opt-in, and the lane
closes; a plain loss in either cell owes a trace by class first. Read first:
every divergent board parts where `s1` doubles and `base` does not, opener
vulnerable on 18-19 HCP, partner silent, their live bid a suit at the two
level, opener on a void or singleton in it. Breakdowns owed: by cell, void
against singleton, HCP 18 / 19, opener's earlier action, partner's answer to
the double, and how `s1`'s auction ended.

#### A/B `passed-opening-double-short`: read 2026-12-21

Pueue 23, snapshot `6b03dad5` (unsigned twin of `a2ca0873`), `SEED_BASE`
`1797835043505716567`, 3,276,800 boards/arm/cell, cells ns and both, ladder
vs BBA. Arms: `base` (defaults since 2026-12-21: length cap `Some(3)`,
vulnerable high floor `Some(20)`) and `s1`
(`passed_opening_double_high_floor_short = Some(1)`: a void or singleton in
their live two-level suit is spared the high floors). Prediction was about
265 boards a cell, plain +0.00016 at ns and +0.00020 at both, PD
+0.00005 / +0.00007.

| cell | fired | plain IMPs/board [95%] | PD IMPs/board [95%] | verdicts (plain / PD) |
| --- | ---: | ---: | ---: | --- |
| ns | 286 | +0.00014 [+0.00009, +0.00020] | +0.00002 [−0.00003, +0.00007] | win / non-inferior |
| both | 299 | +0.00018 [+0.00011, +0.00025] | +0.00002 [−0.00004, +0.00008] | win / non-inferior |

Pre-registered rule: `s1` wins plain in both cells proposes `Some(1)`.
Verdict: plain wins 2/2 (ns +471 IMPs on 286 boards, both +584 on 299) and PD
is non-inferior 2/2 (flat; ns +58 IMPs, both +62), so `Some(1)` is proposed;
the flip is jdh8's and owes `scripts/smoke-identity.sh` with `default`. Plain
lands on the prediction (fresh seed, so the post hoc cut replicated); PD came
in a little under the prediction and is not a win.

Read-first check passed on all 585 divergent boards: `s1` doubles and `base`
passes (`off_call` is `-` on every one, no other rule outranked), at opener's
turn after `1x - -` with partner silent, opener on 18 or 19 HCP, their live
bid a suit at the two level, opener on a void or singleton in it.

Breakdowns across both cells (boards, plain / PD IMPs):

- Cell: ns 286 (+471 / +58); both 299 (+584 / +62).
- Length in their suit: void 49 (+141 / +49); singleton 536 (+914 / +71).
- HCP: 18 250 (+453 / −53); 19 335 (+602 / +173).
- Opener's earlier action: first action 398 (+983 / +123);
  doubled before 170 (+41 / −15); bid before 17 (+31 / +12).
- Partner's answer to the double: pass 310 (+413 / +25);
  a suit 264 (+660 / +163); notrump 11 (−18 / −68).
- How `s1`'s auction ended: their contract doubled 284 (+455 / +65);
  our contract undoubled 209 (+458 / −115);
  their contract undoubled 77 (+105 / +152);
  our contract doubled 15 (+37 / +18).
- Opening: 1♠ 204 (+409 / +41); 1♥ 136 (+326 / +40); 1♦ 163 (+226 / +51);
  1♣ 82 (+94 / −12).

Reading (agent's): every class but partner's notrump answer (11 boards) gains
plain. The gain is where the double is opener's first action since the
opening (398 boards carry +983 of +1,055 plain), while a second double (170
boards) is flat. Perfect defense takes back the gain in our own undoubled
contracts (−115 PD on 209 boards), which is why PD is flat. The lane's rule
is met and nothing else is queued from this read.

### The short holding, flipped 2026-12-21

Decided 2026-12-21 by jdh8 on the pre-registered rule's proposal:
`passed_opening_double_high_floor_short = Some(1)` is the crate default (was
`None`); `None` restores it. After `1x - -` with partner silent and their
live bid a suit at the two level, opener on a void or singleton in it is
spared the high floors (`passed_opening_double_high_floor`,
`passed_opening_double_high_floor_vulnerable`); the 18-HCP base floor and the
length cap still bind (for example, `1♣ - - (X) - (2♥) - - X` on
`AQ76.7.AK5.KQ873`, vulnerable). In A/B `passed-opening-double-short` (fresh
seed, 3,276,800 boards a cell, cells ns and both, ladder vs BBA): plain
+0.00014 [+0.00009, +0.00020] / +0.00018 [+0.00011, +0.00025] at ns / both
(win 2/2), PD +0.00002 / +0.00002 (non-inferior 2/2).

The ladder arms (`american_instinct()`, `strawberry_instinct()`) move by
design; `american()` should not. Identity run `smoke-two-ladder-flips`
(`scripts/smoke-identity.sh`, arm `default`, 400,000 boards, seed 1, this
flip and the sandwich floor on together, control `b043809d`) read IDENTICAL on
2026-12-22: `american()` does not move. The next BBA anchor is queued behind
it as `anchor-two-ladder-flips`.

The unit test `passed_opening_double_high_floor_splits_by_our_vulnerability`
asserts the new default and builds its off arm, and
`passed_opening_double_high_floor_binds_from_the_two_level` switches the
exception off for its floor arm (its hand is a singleton). Because `bba-gen`
flags only override when given, the runner's `base` arm is no longer the off
arm at HEAD; rerun from a pre-flip checkout.
