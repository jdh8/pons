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
