# Fourth-seat overcalls over RHO's response

This file holds the trace, authoring and (later) A/B reads for
`three_level_overcall_six`, `three_level_jump_overcall` and
`strong_overcall_over_notrump`, part of
[the deterministic campaign](../ml-opt-out.md).

## Three-level overcalls over a two-level response: traced and authored (2026-12-18)

In the seat where they opened at the one level, RHO responded in a suit at
the two level and our side has only passed (`(1♠) - (2♠) ?`,
`(1♦) - (2♣) ?`, `(1NT) - (2♣) ?`), the ladder (`american_instinct()`) has
only its overcall rule: five cards and 13-16 points at the three level,
10-16 points at the two level, and no jump.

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
