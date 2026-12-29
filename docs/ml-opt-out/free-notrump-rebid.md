# Opener's rebid over responder's free 1NT

This file holds the trace, authoring and (later) A/B read for
`free_notrump_suit_rebid`, part of [the deterministic campaign](../ml-opt-out.md).

## Opener's six-card rebid: traced and authored (2026-12-22)

When we open one of a suit, LHO overcalls a suit at the one level, responder
bids a free `1NT`, and RHO passes (`1♦ (1♠) 1NT - ?`), the ladder passes on
every unbalanced minimum (its only rule here is `3NT` on a balanced 18-19).
The competitive rebid rule does not reach the seat: it wants their bid live,
and here the live bid is our `1NT`. Authored and queued at jdh8's request
(2026-12-22).

### Anchor trace (`f2627ded`)

Snapshot `ab-results/anchor/2026-12-21-e77719c3` (the sixteenth anchor,
`f2627ded`; the directory carries the unsigned twin `e77719c3`), 204,800
boards a cell in cells none and both (409,600 in all), is read in net minus
ladder IMPs (plain / PD) on contract-divergent boards charged to the first
divergent call. Where the net rebids a six-card suit at the two level and the
ladder passes:

- All: 195 boards, +205 / +418 (both 106, +119 / +245; none 89, +86 / +173).
- By suit: clubs 100, +75 / +167; diamonds 70, +58 / +142; hearts 25,
  +72 / +109.
- The hands are 10 to 14 HCP.
- A second suit instead (`1♦ (1♠) 1NT - 2♣` on five clubs and five diamonds:
  28 boards, +77 / +112) is seen and not authored; four-card second suits are
  flat.

### Knob authored

Added to `InstinctProfile`:
`decision.instinct.free_notrump_suit_rebid: Option<u8>`, default `None` and
byte-identical while off. `Some(n)` rebids two of the opened suit on `n`
cards of it when we opened one of a suit, LHO overcalled a suit at the one
level, responder bid a free `1NT`, and RHO passed. Rule weight 100, the
competitive rebid's. Example: `84.K3.AQJ842.Q52` passes `1♦ (1♠) 1NT -` on
the ladder and bids `2♦` under `Some(6)`; `84.K93.AQJ84.Q52` (five) still
passes. It is a ladder rule with no reading change, so the net arm
(`american()`) never runs it and cannot move.

- CLI: `bba-gen --ns-free-notrump-suit-rebid <CARDS>`.
- Test: `free_notrump_suit_rebid_rebids_six_cards`.

### A/B `free-notrump-rebid` (queued 2026-12-22)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-free-notrump-rebid.sh` (results in
`ab-results/free-notrump-rebid`, about 3 hours); the verdict is owed and is
read with `/pueue`. Ladder vs BBA (`--our-floor american-instinct` on both
arms), one fresh seed, 1,638,400 boards per arm per cell, four cells (none,
ns, ew, both), arms `base` and `r6` (`Some(6)`). Plain DD is the verdict and
PD the guard, delta 0.002 IMPs/board, a scorer's verdict is its worst cell;
against BBA a PD loss is recorded and is no veto.

Upper-bound prediction from the trace (the net picks its hands and plays its
own continuations): fires on about 0.05% of boards (about 800 a cell),
+0.0005 / +0.0010 IMPs/board; plain half-width about 0.0002.

Pre-registered decision rule (in the runner's header, agent's proposal; jdh8
may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- `r6` wins plain 4/4, or is plain non-inferior 4/4 with a PD win 4/4:
  `Some(6)` is proposed.
- Plain non-inferior without either: stays `None`, a recorded opt-in, and the
  lane closes.
- A plain loss in any cell: stays `None`, worst boards traced by class first.

## Opener's six-card rebid, read 2026-12-23

**Setup.** Pueue 5 `free-notrump-rebid`, queue snapshot `b8c11953` (a worktree
snapshot of the authoring, not a main commit), runner
`scripts/ab-free-notrump-rebid.sh`, `SEED_BASE=1797940151000687693`, ladder
(`american_instinct()`) vs BBA, 1,638,400 boards per arm per cell across four
cells in 3.1 hours. Arms: `base` (knob `None`: opener passes responder's free
`1NT`) and `r6` (`free_notrump_suit_rebid = Some(6)`).

**Read-first check.** Held. All 3,361 divergent boards part where `r6` bids
two of the opened suit and `base` passes, at opener's turn after
`1x (1y) 1NT -`; `base` makes no other call there. Opener holds six cards on
2,714 boards, seven on 593, and eight on 54.

**Results.** IMPs/board (+- is the 95% half-width; tool verdicts at delta
0.002). Positive IMPs favor `r6`; fired counts boards whose result differs.

Cell | Fired | Plain | PD | IMPs (plain / PD) | Verdicts
--- | ---: | ---: | ---: | ---: | ---
none | 798 | +0.0004 +-0.0001 | +0.0006 +-0.0002 | +598 / +997 | win / win
ns | 896 | +0.0008 +-0.0002 | +0.0011 +-0.0002 | +1,303 / +1,762 | win / win
ew | 793 | +0.0003 +-0.0001 | +0.0006 +-0.0002 | +573 / +976 | win / win
both | 874 | +0.0008 +-0.0002 | +0.0011 +-0.0002 | +1,324 / +1,815 | win / win

Total IMPs: +3,798 / +5,550 (plain / PD) on 3,361 fired boards. The gain where
we are vulnerable (ns, both) is twice the gain where we are not (none, ew), on
896 and 874 fired boards against 798 and 793: +1.45 and +1.51 plain IMPs a
fired board against +0.75 and +0.72.

**Breakdown.** Four cells pooled (boards, plain / PD IMPs). By opened suit:
clubs 1,704 (+1,677 / +2,371), diamonds 1,284 (+1,644 / +2,389), hearts 373
(+477 / +790); spades cannot occur because the overcall is at the one level,
and every suit is positive in every cell on both scorers. By length: six 2,714
(+2,840 / +4,144), seven 593 (+858 / +1,307), eight 54 (+100 / +99). By their
overcall: `1♠` 1,859 (+2,438 / +3,732), `1♥` 924 (+842 / +1,259), `1♦` 578
(+518 / +559).

By opener's HCP:

Opener's HCP | Boards | IMPs (plain / PD)
--- | ---: | ---:
9 | 6 | -1 / +25
10 | 123 | +202 / +234
11 | 397 | +470 / +887
12 | 751 | +967 / +1,555
13 | 713 | +944 / +1,220
14 | 777 | +663 / +982
15 and up | 594 | +553 / +647

To 14 HCP: 2,767 boards (+3,245 / +4,903); 15 and up is still positive (+0.93
plain IMPs a board).

By how `r6`'s auction ended:

`r6` auction ending | Boards | IMPs (plain / PD)
--- | ---: | ---:
Two of the suit undoubled | 2,451 | +3,480 / +5,292
Two of the suit doubled | 7 | -37 / -35
Ours higher in the suit (three, four or five) | 331 | +158 / -8
Ours in `3NT` | 253 | +273 / -186
Ours in another suit | 23 | -89 / -187
Theirs | 296 | +13 / +674

On these boards, `base` played `1NT` on 2,935 (+3,739 / +5,692 for the rebid),
so the result is two of the six-card suit against `1NT`: 2,451 boards end
there at +1.42 plain IMPs a board. Over the rebid with their side passing,
responder passed on 2,584 (+3,472 / +5,525), bid `3NT` on 235 (+223 / -200),
and raised a minor to three on 222 (+190 / +220); `3NT` over the rebid is the
one class with a PD loss, and it is plain positive.

**Against the prediction.** The anchor-trace upper bound predicted about 0.05%
fired (about 800 a cell) and +0.0005 / +0.0010 IMPs/board (plain / PD).
Measured: 793 to 896 fired a cell (0.05%), +0.0003 to +0.0008 plain, and
+0.0006 to +0.0011 PD. The knob matches the net's bound, exceeding it where we
are vulnerable.

**Verdict.** `r6` wins plain 4/4 and PD 4/4. Under the pre-registered rule,
`free_notrump_suit_rebid = Some(6)` is proposed to jdh8 as the default. The
absolute gain is small (+0.0003 to +0.0008 IMPs/board) because the seat is
rare. The knob stays `None` until jdh8 decides.

**What is owed.** The flip is jdh8's and owes `scripts/smoke-identity.sh` with
`default`. Nothing is queued. Recorded, not authored: nothing in the breakdown
asks for a narrower form (no suit, length, HCP band or overcall is negative
plain).

## Opener's six-card rebid, flipped 2026-12-23

Decided 2026-12-23 by jdh8 on the pre-registered rule's proposal:
`free_notrump_suit_rebid = Some(6)` is the default. After `1x (1y) 1NT -`,
opener rebids two of the opened suit on six cards or more instead of passing
responder's free `1NT`; e.g., `84.K3.AQJ842.Q52` bids `2♦` after
`1♦ (1♠) 1NT -`. A/B `free-notrump-rebid` (1,638,400 boards a cell, four
cells, ladder vs BBA) carried it: `r6` plain +0.0004 +-0.0001 /
+0.0008 +-0.0002 / +0.0003 +-0.0001 / +0.0008 +-0.0002
at none / ns / ew / both, PD +0.0006 +-0.0002 / +0.0011 +-0.0002 /
+0.0006 +-0.0002 / +0.0011 +-0.0002, winning 4/4 on both scorers.

The ladder arms move by design; `american()` should not. Identity run
`smoke-raise-and-rebid-flips` (`scripts/smoke-identity.sh`, arm `default`,
400,000 boards, seed 1, this flip and `overcall_raise_over_raise` on
together, control `d5250cbb`) read IDENTICAL on 2026-12-23: `american()`
does not move.

## Opener's double over the free 1NT: traced and authored (2026-12-30), A/B queued, read owed

At anchor `4f8f485a` (snapshot `ab-results/anchor/2026-12-27-5e95bcf0`, paired
run, net `american()` minus ladder `american_instinct()`, 409,600 boards:
204,800 in cell none and 204,800 in cell both), the ladder doubles on 12 to 14
HCP in opener's seat after `P* 1x (1y) 1NT (2z)` (we opened one of a suit, LHO
overcalled a suit at the one level, partner bid a free `1NT`, RHO bid a suit
at the two level) where the net passes on 150 boards, +132 / +386 for the net:
none 67 boards (+9 / +71), both 83 boards (+123 / +315); 12 HCP 58 boards
(+83 / +144), 13 HCP 57 boards (+34 / +130), 14 HCP 35 boards (+15 / +112). Of
the 150 boards, 144 are over their raise of the overcall. Where the net bids
three of a minor instead, there are 68 more boards (+129 / +11); the floor
turns those into a pass, not into that bid. On 15 HCP or more the two floors
part on 13 boards (-14 / -17).

Today the generic takeout double fires in this seat: 12 HCP with at most three
cards in their suits. The existing double floors (`two_level_double_floor`,
`wide_two_level_double_floor`) stand aside because partner has bid, even
though partner has limited the hand to 6-10 with their suit stopped so a
minimum opening has nothing to ask. Authored
`decision.instinct.free_notrump_double_floor: Option<u8>`, default `None` and
byte-identical while off. `Some(n)` demands `n` HCP of the takeout double in
this seat, applied in `second_double_floor_ok` outside the clause that waives
the other floors when partner has acted. Example: `A65.J6.AQ872.KT2` doubles
`1♦ (1♥) 1NT (2♥)` with the knob off and passes at `Some(15)`. Natural, no
alert, no reading change. CLI:
`bba-gen --ns-free-notrump-double-floor <HCP>`. Test:
`free_notrump_double_floor_passes_a_minimum`.

Nothing has been measured. A/B `free-notrump-double` (runner
`scripts/ab-free-notrump-double.sh`) is queued by
`scripts/away-queue-2027-01.sh` (launched by `at` on 2026-12-31 20:00 local;
read owed 2027-01-09): ladder arm, arms `base` and `d15`, vs BBA, one fresh
seed, 1,638,400 boards per arm per cell, four cells, plain DD verdict, PD
guard, delta 0.002 IMPs/board, worst cell decides, PD loss vs BBA recorded and
no veto. Prediction (upper bound): about 0.06% of boards, +0.0003 plain /
+0.0009 PD IMPs/board, most of it where we are vulnerable. A flip is jdh8's
call. Pre-registered rule (in the runner header):

- `d15` wins plain 4/4: propose `Some(15)`.
- Otherwise, `d15` wins plain at ns and both and is plain non-inferior at none
  and ew: propose `Some(15)` with the flat cells recorded.
- Otherwise: the knob stays `None`; a plain loss in any cell owes a trace
  first, the first suspect a six-card minor that wanted the three-level rebid.
