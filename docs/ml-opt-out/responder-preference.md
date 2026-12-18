# Responder's preference

This file holds the trace, authoring and A/B read for
`responder_preference`, part of
[the deterministic campaign](../ml-opt-out.md); "§N" refers to that plan's
sections.

## The preference to opener's first suit: traced and authored (2026-12-17)

### Scope and method

This trace examines a small class of "the net acts, the ladder passes" at
the ninth anchor, picked because the hole is plain: the ladder has no
preference in a contested auction.

An ad hoc script read `diff.floor.{none,both}.jsonl` of BBA anchor
`b8a0adab` (409,600 boards, none and both vulnerable), scoring net minus
ladder in plain double-dummy IMPs / perfect-defense IMPs. This is a trace,
not a measurement: boards where both floors pass are absent.

The slice covers auctions where:

- we opened one of a suit,
- responder has already acted,
- opener's bid in a second strain is the last bid, and
- the net bids two of opener's first suit.

### Trace findings

Over opener's two-level second suit, the ladder passes on 122 boards for
+336 / +442 (+0.0008 / +0.0011 IMPs/board over 409,600). By responder's
lengths in the first and second suit:

| Lengths | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| First suit longer | 49 | +233 | +306 |
| Equal (2-2, 3-3) | 35 | +44 | +66 |
| Second suit longer (2-3, 2-4) | 32 | +21 | +21 |

Six boards sit in smaller cells. Further splits within the 122 boards:

- **Longer first suit:** 3-2 on 20 boards (+103 / +125); 4-2 or 4-3 on 18
  boards (+78 / +111).
- **RHO over the second suit:** passed on 100 boards (+207 / +292); doubled
  on 22 boards (+129 / +150).
- **Responder's first call:** negative double on 70 boards (+145 / +235); a
  suit on 47 boards (+165 / +187); `1NT` on 5 boards.
- **By suits:** diamonds over `2♣` on 79 boards (+207 / +307); spades over
  `2♥` on 31 boards (+67 / +79); hearts over `2♦` on 9 boards (+65 / +59).
- **By HCP:** every HCP count from 6 to 11 is flat or gains.

One sequence loses: `1♠ (2♣) X - 2♥ - 2♠` (16 boards, -6 / -10). The
negative double asked for hearts, so opener's `2♥` is the fit and not a
second suit.

### Not authored

Two adjacent classes from the trace are left out of this rule:

- Over opener's `1NT` rebid, the net returns to two of opener's minor where
  the ladder passes on 38 boards (+103 / +149), 36 of them on four-card
  support. That is a retreat from notrump, not a preference, and is left for
  its own trace.
- On 22 more boards, the ladder jumps to `3NT` where the net gives the
  preference (+121 / +167): the ladder's game rule, not this one.

### Authored rule (default `Some(0)` since 2026-12-17)

- **Knob:** `decision.instinct.responder_preference`, an `Option<u8>` on
  `InstinctProfile`, `None` the opt-out. CLI:
  `bba-gen --ns-responder-preference CARDS`. No web toggle.
- **Trigger (`Some(n)`):** responder bids two of opener's first suit when:
  - partner opened it at the one level,
  - an opponent has bid or doubled,
  - we have already acted without bidding that suit,
  - partner's two-level bid of a lower new suit is the last bid,
  - RHO passed or doubled it, and
  - we hold two or more cards in the first suit and at least `n` more than
    in the second.
- **Exception:** not after our negative double when the second suit is a
  major.
- **Weight and alert:** weight 110 (below the raises at 120 and the game
  milestones at 140; above pass). Natural, no alert.
- **Out of scope:** an uncontested auction (the book's), a three-level
  second suit, and opener's jump.
- **Test:** `responder_preference_returns_to_openers_first_suit`.

Examples:

- `1♦ (1♠) X - 2♣ -` with `J73.QT84.Q764.A9`: passes when off; bids `2♦` at
  `Some(1)`.
- `1♦ (1♠) X - 2♣ -` with `J73.QT84.Q76.A93` (3-3): bids `2♦` at `Some(0)`
  only.
- `1♠ (1NT) 2♦ - 2♥ -` with `QJ3.AT7.J97532.K`: bids `2♠` at `Some(0)`.

### A/B run and decision rule

`scripts/ab-responder-preference.sh`, queued 2026-12-17 as
`responder-preference`, writes to `ab-results/responder-preference`:

- **Setup:** ladder (`--our-floor american-instinct`) vs BBA, 819,200
  boards/arm/cell, four vulnerability cells, one fresh seed.
- **Arms:** `base`, `p1` (`responder_preference` at 1), and `p0`
  (`responder_preference` at 0).
- **Upper-bound prediction:** `p1` at most +0.0006 plain / +0.0007 PD a
  board on 0.012% of boards; `p0` at most +0.0007 / +0.0009 on 0.02%. A cell
  holds about a hundred traced boards, so it will more likely read
  non-inferior than a win.

Pre-registered in the runner header (the agent's proposal; jdh8 may replace
it before the read):

- Each arm is read against `base`, and the step `p0 - p1`, worst cell per
  scorer.
- `p0` is proposed as the default if it is a plain win, or plain
  non-inferior with a PD win, and its step from `p1` is not a plain loss in
  any cell; else `p1` on the same test.
- Non-inferior everywhere without a win leaves the knob `None` and the
  naturalness tiebreak to jdh8.
- A plain loss in any cell owes a trace of the worst boards first.

### Owed

- The flip is jdh8's and owes `scripts/smoke-identity.sh` with `default`:
  the node is competitive (we opened), so shipped `american()` answers with
  the net and should not consult the rule.

### The A/B, read 2026-12-17

**Setup.** Pueue 7 (`responder-preference`), snapshot `01d8b804`,
`scripts/ab-responder-preference.sh`, `SEED_BASE=1797478711611869771`. The
run tested `decision.instinct.responder_preference` on the ladder
(`american_instinct()`) against BBA over 819,200 boards/arm/cell in 2.4
hours. The knob returns responder to opener's first suit over opener's
two-level second suit in a contested auction, e.g. `1♦ (1♠) X - 2♣ - 2♦`.
Arms: `base` (`None`), `p1` (`Some(1)`, first suit longer), and `p0`
(`Some(0)`, equal length goes back too). Plain double-dummy IMPs set the
verdict; PD (perfect-defense IMPs) is the guard, and a PD loss is recorded
without vetoing against BBA. NI is non-inferior at delta = 0.002 IMPs/board.

**Read-first check.** All 740 `p0` boards, 453 `p1` boards, and 287 `p0-p1`
boards part where the arm bids two of opener's first suit and `base` passes.

| Pair | Cell | Fired | Plain | PD | Verdicts |
| --- | --- | ---: | --- | --- | --- |
| p0-base | none | 179 | +0.0005 +-0.0002 | +0.0006 +-0.0002 | win / win |
| p0-base | ns | 196 | +0.0007 +-0.0002 | +0.0009 +-0.0003 | win / win |
| p0-base | ew | 176 | +0.0004 +-0.0002 | +0.0006 +-0.0002 | win / win |
| p0-base | both | 189 | +0.0007 +-0.0002 | +0.0008 +-0.0003 | win / win |
| p1-base | none | 108 | +0.0003 +-0.0001 | +0.0005 +-0.0002 | win / win |
| p1-base | ns | 123 | +0.0007 +-0.0002 | +0.0008 +-0.0002 | win / win |
| p1-base | ew | 107 | +0.0003 +-0.0001 | +0.0004 +-0.0002 | win / win |
| p1-base | both | 115 | +0.0006 +-0.0002 | +0.0008 +-0.0002 | win / win |
| p0-p1 | none | 71 | +0.0001 +-0.0001 | +0.0001 +-0.0001 | win / win |
| p0-p1 | ns | 73 | +0.0001 +-0.0001 | +0.0000 +-0.0001 | NI / NI |
| p0-p1 | ew | 69 | +0.0001 +-0.0001 | +0.0001 +-0.0001 | win / win |
| p0-p1 | both | 74 | +0.0001 +-0.0001 | +0.0000 +-0.0001 | NI / NI |

**Breakdown.** Pairs below are plain / PD IMPs summed over all four cells.
Totals are +1,895 / +2,348 for `p0`, +1,580 / +2,095 for `p1`, and
+315 / +253 for the `p0-p1` step.

For `p0` against `base`:

| Dimension | Bucket | Boards | Plain / PD |
| --- | --- | ---: | ---: |
| Extra cards in first suit | equal | 287 | +315 / +253 |
| | one more | 281 | +764 / +921 |
| | two | 126 | +524 / +746 |
| | three | 42 | +268 / +386 |
| | four | 4 | +24 / +42 |
| Opener's suits | diamonds then clubs | 656 | +1,572 / +2,038 |
| | hearts then diamonds | 48 | +135 / +112 |
| | spades then hearts | 28 | +120 / +142 |
| | others | 8 | +68 / +56 |
| Responder's first call | double | 523 | +1,210 / +1,640 |
| | suit | 217 | +685 / +708 |
| RHO | pass | 627 | +1,722 / +2,212 |
| | double | 113 | +173 / +136 |
| Opener's true lengths | equal | 374 | +677 / +897 |
| | first suit longer | 366 | +1,218 / +1,451 |
| Final contract | two of the first suit | 375 | +888 / +1,414 |
| | ours higher | 319 | +1,080 / +910 |
| | ours doubled (either level) | 16 | -60 / -12 |
| | theirs | 30 | -13 / +36 |

Opener's second suit is never longer than the first on these boards.

On the 287 equal-length boards (the `p0-p1` step):

- 2-2: 170 boards, +156 / +99.
- 3-3: 111 boards, +157 / +189.
- 4-4: 6 boards, +2 / -35.
- Opener's suits equal: 134 boards, flat (+0 / -60).
- Opener's first suit longer: 153 boards, +315 / +313 (all of the step's
  gain).

**Against the prediction.** `p1` was bounded at +0.0006 / +0.0007 on 0.012%
of boards and measured +0.0005 / +0.0006 on 0.014%. `p0` was bounded at
+0.0007 / +0.0009 on 0.02% of boards and measured +0.0006 / +0.0007 on
0.023%. The header expected cells to read non-inferior; every `p0-base` and
`p1-base` cell is a win instead.

**Verdict.** By the pre-registered rule, `p0` wins plain and PD in all four
cells. The `p0-p1` step is a plain win at `none` and `ew` (non-vulnerable
for us) and NI at `ns` and `both` (vulnerable for us, sitting N/S).
`responder_preference = Some(0)` is proposed to jdh8.

**What is owed.** The knob stays `None` until the flip. The flip is jdh8's
decision and owes `scripts/smoke-identity.sh` with `default`. User impact:
none (default off).

### Flipped 2026-12-17

jdh8 took the flip on the read above: `responder_preference = Some(0)` is the
crate default and `None` the opt-out. The ladder arm moves by design;
`american()` does not. Pueue `smoke-three-flips` (`scripts/smoke-identity.sh`,
arm `default`, 400,000 boards, seed 1, the three flips of the day on together
against `aff3d1e6`) reads IDENTICAL. The runner's `base` arm is no longer the
off arm at HEAD; rerun from a pre-flip checkout.

## Responder minor retreat over 1NT (authored 2026-12-17)

**Auction and hole.** In competitive auctions like `1♦ (1♥) X - 1NT - 2♦ - -`,
weak responders with 4+ minor support pass `1NT` on the ladder instead of
retreating to `2m`.

**Rule and opener's answer.** Helper `minor_retreat` (responder's seat)
triggers when: partner's only non-pass calls are `1♣`/`1♦` and `1NT`; RHO
passed or doubled `1NT`; an opponent acted (RHO's double counts); we acted
without bidding `m` (passing the overcall does not retreat); and their sole
action is not a double directly over `1m` (`1m (X) 1M - 1NT -` is the XYZ
book). Silent in practice at `1♣ (1♦) X - 1NT -` (both-majors double table),
unless RHO doubles `1NT`. Rule 1: responder bids `2m` (weight 110, 4+ cards
in `m`, raw HCP <= cap; natural, no alert, no reading change). Rule 2 (same
knob): opener passes `2m` (weight 155) over LHO pass or double.

**Floor.** If LHO bids over `2m`, the existing floor decides.

**Evidence (static pricing, not a measurement).** Assumes both contracts pass
out. Anchor `d7975402`: 214 ladder passes (4+ support, <=10 HCP) give +211
±114 plain / +306 PD IMPs (+180 on 64 where net retreats; +27 ±76 on 145
where net also passes, unproven); 38 where net bids `2m` and ladder passes
give +103 / +149. Three other seeds (cached only): 382 boards, +428 ±157 /
+670. 11 HCP washes; 12+ loses.

**Knob, CLI, test.** `decision.instinct.responder_minor_retreat: Option<u8>`
on `InstinctProfile` (max raw HCP; default `None` in both constructors). Off
is bit-identical to `60892045` on 14,446 ladder and 4,995 `american()`
not-vulnerable self-play decisions. CLI: `bba-gen
--ns-responder-minor-retreat <HCP>`. Test:
`responder_minor_retreat_returns_to_openers_minor`
(`src/bidding/instinct/tests.rs`).

**A/B (`responder-minor-retreat`).** `BOARDS=819200 scripts/queue-ab.sh
responder-minor-retreat scripts/ab-responder-minor-retreat.sh
ab-results/responder-minor-retreat`: ladder vs BBA, 819,200 boards/arm/cell,
none/ns/ew/both; arms `base` (off), `r10` (10), `r8` (8); diffpairs
`r10-base`, `r8-base`, `r10-r8`. Predicted: `r10` ~0.05% (~430/cell), +0.0005
plain / +0.0007 PD IMPs/board; `r8` ~0.03%, +0.0004 / +0.0006; step ~+0.00015
(may read non-inferior only). Rule (proposed; jdh8 confirms/replaces before
read): delta 0.002, plain verdict, PD guard, worst cell/scorer. Propose `r10`
on plain win (or plain non-inferior + PD win) with no `r10 - r8` plain loss;
else test `r8` vs `base`. Non-inferior without a win keeps `None`; any plain
loss traces worst boards first. Flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`. Read first: divergent boards part
where arm bids `2m` vs `base` pass — split by cell, minor by responder's
first call (`1♣` after X is weak), opener's minor length, LHO's call over
`2m`.

### The A/B, read 2026-12-18

**Setup.** Pueue 7 (`responder-minor-retreat`), snapshot `0872a9f3`,
`scripts/ab-responder-minor-retreat.sh`, `SEED_BASE=1797541658218710879`,
ladder (`american_instinct()`) vs BBA, 819,200 boards/arm/cell across four
cells (2.6 hours). Knob `decision.instinct.responder_minor_retreat`, arms
`base` (`None`), `r10` (`Some(10)`), and `r8` (`Some(8)`). Plain DD is the
verdict and PD (perfect defense) is the guard; a scorer's verdict is its worst
cell (NI = non-inferior at delta = 0.002 IMPs/board). Table entries below are
IMPs/board +- 95%.

**Read-first check.** Every divergent board (641 for `r10`, 261 for `r8`,
summed over the four cells) parts at responder's turn over opener's `1NT`
rebid, where the arm bids two of opener's minor and `base` passes. Responder
holds exactly four cards in the minor on every one of them.

| Pair | Cell | Fired | Plain | PD | Verdicts |
| --- | --- | ---: | ---: | ---: | --- |
| `r10-base` | none | 140 | +0.0000 +-0.0001 | +0.0001 +-0.0002 | NI / NI |
| `r10-base` | ns | 190 | +0.0001 +-0.0001 | +0.0003 +-0.0002 | NI / win |
| `r10-base` | ew | 136 | +0.0001 +-0.0001 | +0.0002 +-0.0002 | NI / NI |
| `r10-base` | both | 175 | +0.0001 +-0.0001 | +0.0003 +-0.0002 | NI / win |
| `r8-base` | none | 57 | +0.0000 +-0.0001 | +0.0001 +-0.0001 | NI / NI |
| `r8-base` | ns | 79 | +0.0001 +-0.0001 | +0.0003 +-0.0002 | win / win |
| `r8-base` | ew | 56 | +0.0000 +-0.0001 | +0.0001 +-0.0001 | NI / NI |
| `r8-base` | both | 69 | +0.0001 +-0.0001 | +0.0002 +-0.0002 | win / win |
| `r10-r8` | none | 83 | -0.0000 +-0.0001 | +0.0000 +-0.0001 | NI / NI |
| `r10-r8` | ns | 111 | -0.0000 +-0.0001 | +0.0001 +-0.0001 | NI / NI |
| `r10-r8` | ew | 80 | +0.0000 +-0.0001 | +0.0000 +-0.0001 | NI / NI |
| `r10-r8` | both | 106 | +0.0000 +-0.0001 | +0.0001 +-0.0001 | NI / NI |

**Breakdown.** Plain / PD IMPs summed over all four cells (the four cells are
the same deals, so this is one deal set read four ways). Totals: `r10` +243 /
+811 on 641 boards; `r8` +244 / +605 on 261 boards. The 9-10 HCP step adds
nothing on plain. All tables below are `r10` against `base`.

| Opener's minor and true length | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| clubs 3 | 71 | -147 | -235 |
| clubs 4 | 102 | +7 | +77 |
| clubs 5 | 100 | +107 | +316 |
| clubs 6+ | 26 | +73 | +103 |
| diamonds 4 | 209 | +251 | +482 |
| diamonds 5 | 103 | -62 | +50 |
| diamonds 6 | 30 | +14 | +18 |
| All clubs | 299 | +40 | +261 |
| All diamonds | 342 | +203 | +550 |

On the same split for `r8` against `base`: clubs 3 is 31 boards at -87 / -149,
diamonds 4 is 98 boards at +216 / +384, and diamonds 5 is 46 boards at -55 /
-8.

| Start of the auction | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| `1♣ (1♠) X` | 149 | -95 | -118 |
| `1♣ (1♥) X` | 112 | +78 | +250 |
| `1♦ (1♠) X` | 143 | +51 | +176 |
| `1♦ (1♥) X` | 137 | +94 | +241 |
| `1♦ (1♥) 1♠` | 48 | +58 | +119 |
| `1♣ (1♥) 1♠` | 18 | +6 | +40 |
| Others | 34 | +51 | +103 |

| RHO over `1NT` | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| Pass | 590 | +162 | +695 |
| Double | 51 | +81 | +116 |

| After the retreat | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| Passed out | 372 | +206 | +264 |
| LHO passes and it is reopened | 209 | +23 | +551 |
| LHO bids or doubles at once | 60 | +14 | -4 |

The one clear loser is the retreat to `2♣` facing a three-card club suit (a 4-3
fit one level higher), which is most of `1♣ (1♠) X`; the four-card diamond suit
carries the gain. Responder cannot see opener's length, but a `1♦` opener never
has three there on these boards.

**Against the prediction.** Static pricing predicted `r10` on about 0.05% of
boards (about 430 a cell) at +0.0005 plain / +0.0007 PD, and `r8` on 0.03% at
+0.0004 / +0.0006. Measured: `r10` on 0.02% (136 to 190 a cell) at +0.0000 to
+0.0001 plain / +0.0001 to +0.0003 PD, and `r8` on 0.01% (56 to 79 a cell) at
+0.0000 to +0.0001 plain / +0.0001 to +0.0003 PD. That is a third of the
predicted reach and under a fifth of the predicted plain gain. The static table
assumed both contracts pass out; 42% of the retreats do not.

**Verdict.** The pre-registered rule's third branch. Both arms are plain
non-inferior in every cell and never negative, but neither has a worst-cell win
on either scorer (`r8` wins plain only at ns and both; `r10` wins PD only at ns
and both). The knob stays `None`. There is no plain loss, so no trace is owed.

**What is owed.** Nothing. An idea, not authored and not queued, for jdh8 to
pick: a diamonds-only retreat (or one that needs a known four-card minor),
measured on a fresh seed; it is a post-hoc slice of this run, so this run is
not evidence for it.
