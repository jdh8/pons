# The raise of partner's one-level overcall

This file holds the trace, authoring and A/B read for
`two_level_fit`, part of [the deterministic campaign](../ml-opt-out.md);
"§N" refers to that plan's sections.

## The two-level raise on known trumps: traced and authored (2026-12-17)

### Scope and method

This is the two-level twin of [three_level_fit](three-level-fit.md). That
trace left the whole two-level class alone as small and PD-negative (1,196
boards, +967 / -386).

An ad hoc script read `diff.floor.{none,both}.jsonl` from BBA anchor
`b8a0adab` (409,600 boards across none and both vulnerable), scoring net
minus ladder in plain double-dummy IMPs / perfect-defense IMPs. This is a
trace, not a measurement: boards where both floors pass are absent.

The slice covers one role: they opened at the one level, partner overcalled
in a suit at the one level, we have not acted, and the net raises partner's
suit where the ladder passes.

### Trace findings

The ladder passes a bust with four trumps. Its two-level raise asks for
three-card support and six points, while its preemptive raise jumps to game
on five trumps.

Every board in the table below has four-card support and under 6 HCP, with
two as the cheapest level of our suit, grouped by RHO's call:

| RHO | Net bids two | Plain | PD | Net jumps to three | Plain | PD |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bid at the two level | 149 | +424 | +326 | 93 | +311 | +228 |
| Doubled | 154 | +231 | +151 | 35 | +54 | +18 |
| Bid at the one level | 70 | -19 | -62 | 117 | +34 | -28 |
| Passed | 62 | -50 | -61 | 46 | -2 | -30 |

The raise earns once RHO has shown a fit or values at the two level, or
doubled. Over a pass or a one-level bid, it does not.

Key splits on the earning rows (four trumps, under 6 HCP):

- First two rows combined (bids of two and jumps to three): 431 boards,
  +1,020 / +723.
- The net's bids of two alone across those two rows: 303 boards, +655 /
  +477 (+0.0016 / +0.0012 IMPs/board over 409,600).
- Two-level raises over RHO's two-level bid gain alike at both
  vulnerabilities: none 77 boards, +215 / +175; both 72, +209 / +151.
- Two-level raises over RHO's double: none 82 boards, +151 / +108; both 72,
  +80 / +43.

Across all 163 two-level raises over RHO's two-level bid (any trump length,
149 of them on four cards):

- By RHO's call: raised opener on 65 boards, +148 / +115; bid a new suit on
  98, +288 / +224.
- By our suit: spades 136, +394 / +317; hearts 20, +10 / -15; diamonds 7,
  +32 / +37.

### Left to `three_level_fit`

Where RHO's two-level bid outranks our suit so three is the cheapest level,
the net bids three on four cards and the ladder passes on 136 boards,
+342 / +197 (under 6 HCP: 62, +122 / +93; 6 to 9 HCP: 74, +220 / +104).
That is `three_level_fit`'s bid on nine known trumps, on the flip ledger at
ten and at nine not vulnerable (§6). Nothing is authored for it here.

Over RHO's three-level bid, the same hand is 115 boards, +53 / -67.

### Authored rule (default off)

- **Knob and interface:** `decision.instinct.two_level_fit`, an `Option<u8>`
  on `InstinctProfile`, default `None` (byte-identical). CLI flag:
  `bba-gen --ns-two-level-fit TRUMPS`. No web toggle.
- **Trigger and action (`Some(n)`):** They opened at the one level,
  partner's one-level suit bid is our side's only action, RHO bid at the two
  level or doubled, and two is the cheapest level of partner's suit.
  Advancer bids two on `n` known trumps (our length plus the length partner
  has shown), whatever the points.
- **Weight and disclosure:** Weight 118 (`three_level_fit`'s weight), below
  the point-count raises (120) so hands with the values still pick their own
  level, and above pass. Natural, no alert.
- **Examples at `Some(9)`:** With `T543.876.64.A852`, `(1♥) 1♠ (2♥)` passes
  when off and bids `2♠` when on; the same holds over `(1♣) 1♠ (2♦)` and
  `(1♥) 1♠ (X)`. Three spades pass.
- **Out of scope:**
  - RHO's pass and one-level bid (losing in the trace).
  - `2NT` and a two-level bid above our suit (three is then the cheapest
    level).
  - A jump to three (the net's choice on 128 of the 431 boards).
  - A two-level overcall (`overcall_raise_fit`).
- **Caveat:** The overcaller reads the raise as the ladder's six points and
  may bid on.
- **Test:** `two_level_fit_raises_partners_one_level_overcall`.

### A/B setup and open work

- **Run:** `scripts/ab-two-level-fit.sh`, queued 2026-12-17 as
  `two-level-fit`. Ladder (`--our-floor american-instinct`) vs BBA, 819,200
  boards/arm/cell, four vulnerability cells, one fresh seed. Arms: `base`
  and `t9` (`two_level_fit` at 9). Results in `ab-results/two-level-fit`.
- **Upper-bound prediction:** At most +0.0016 plain / +0.0012 PD per board
  on 0.07% of boards from hands the net raises to two, and up to +0.0025 /
  +0.0018 on 0.11% if two earns what the net's jump to three does. Expect
  about half.
- **Pre-registered decision rule:** Recorded in the runner header (the
  agent's proposal; jdh8 may replace it before the read):
  - `t9` a plain win in all four cells: proposed as the default.
  - Plain non-inferior without four wins: leave the knob `None`.
  - Plain loss in any cell: trace the worst boards first.
- **Owed:**
  - Any flip is jdh8's and owes `scripts/smoke-identity.sh` with `default`:
    the node is defensive (they opened), so shipped `american()` answers
    with the net and should not consult the rule.

### The A/B, read 2026-12-17

**Setup.** Pueue 5 (`two-level-fit`), snapshot `f55829b6`,
`scripts/ab-two-level-fit.sh`, `SEED_BASE=1797458206388398825`. The run
pitted the ladder (`american_instinct()`) against BBA over 819,200
boards/arm/cell (1.6 hours). Arms were `base` (`None`) and `t9`
(`Some(9)`). The knob `decision.instinct.two_level_fit` raises partner's
one-level overcall to two on nine known trumps (four cards) whatever the
points, once RHO bids at the two level or doubles, e.g. `(1♥) 1♠ (2♥) 2♠`.

**Read-first check.** All 2,864 divergent boards part where `t9` bids two
of partner's one-level overcall suit and `base` passes, after RHO's
two-level bid or double. Every divergent board holds exactly four cards
and 0-5 HCP.

**Results.** Total swing is +2,099 plain / +1,492 PD on 2,864 boards.
Plain is plain double-dummy IMPs (the verdict) and PD is perfect-defense
IMPs (the guard); NI is non-inferior at delta = 0.002 IMPs/board.

| Pair | Cell | Fired | Plain | PD | Verdicts |
| --- | --- | ---: | --- | --- | --- |
| t9-base | none | 714 | +0.0007 +-0.0004 | +0.0005 +-0.0004 | win / win |
| t9-base | ns | 717 | +0.0004 +-0.0005 | +0.0001 +-0.0005 | NI / NI |
| t9-base | ew | 719 | +0.0010 +-0.0005 | +0.0008 +-0.0005 | win / win |
| t9-base | both | 714 | +0.0006 +-0.0005 | +0.0003 +-0.0005 | win / NI |

**Breakdown.** Pairs below are plain / PD in IMPs summed over the four
cells, unless labeled per cell in IMPs/board (95% half-width).

By RHO's action (the split that matters):

- RHO bid at the two level: 1,462 boards, +1,763 / +1,474 (new suit: 980,
  +1,308 / +1,089; raise of opener: 482, +455 / +385).
- RHO doubled: 1,402 boards, +336 / +18. No win in any cell.

Per-cell IMPs/board (95% half-width) by RHO's action:

| RHO action | Cell | Plain | PD |
| --- | --- | --- | --- |
| Two-level bid | `none` | +0.0005 +-0.0003 | +0.0004 +-0.0003 |
| Two-level bid | `ns` | +0.0003 +-0.0003 | +0.0002 +-0.0003 |
| Two-level bid | `ew` | +0.0008 +-0.0004 | +0.0007 +-0.0004 |
| Two-level bid | `both` | +0.0005 +-0.0004 | +0.0004 +-0.0004 |
| Double | `none` | +0.0002 +-0.0003 | +0.0001 +-0.0003 |
| Double | `ns` | +0.0001 +-0.0003 | -0.0001 +-0.0003 |
| Double | `ew` | +0.0002 +-0.0003 | +0.0001 +-0.0004 |
| Double | `both` | +0.0000 +-0.0004 | -0.0001 +-0.0004 |

By our suit:

- Spades: 1,860 boards, +1,978 / +1,686.
- Hearts: 798 boards, +288 / -63.
- Diamonds: 206 boards, -167 / -131.

By HCP (every band gains over RHO's bid; over the double, only 4-5 HCP
gains):

| HCP | RHO bid (boards, plain / PD) | RHO double (boards, plain / PD) |
| --- | --- | --- |
| 0-1 | 191, +467 / +445 | 137, -264 / -279 |
| 2-3 | 483, +412 / +501 | 428, -44 / -68 |
| 4-5 | 788, +884 / +528 | 837, +644 / +365 |

By what the overcaller did next:

- Pass: 1,961 boards, +1,115 / +872.
- Three-level bid: 440 boards, +213 / -216.
- Game or higher: 451 boards, +827 / +823.
- Double: 12 boards, -56 / +13.

By final contract:

- Theirs undoubled: 1,764 boards, +1,424 / +1,618.
- Ours higher doubled: 474 boards, -857 / -1,211.
- Ours higher undoubled: 286 boards, +955 / +440.
- Two of the suit undoubled: 158 boards, +621 / +354.

**Against the prediction.** The prediction was at most +0.0016 / +0.0012
on 0.07% of boards, with about half expected. The run measured
+0.0006 / +0.0005 on 0.09% of boards.

**Verdict.** By the pre-registered rule, plain wins in three cells
(`none`, `ew`, `both`) and is NI at `ns`. That is not four wins, so
`two_level_fit` stays `None`.

**What is owed.** The gain belongs to one class: RHO's two-level bid
accounts for 84% of the plain IMPs on 51% of the boards. The follow-up
splits the rule and measures the raise over RHO's two-level bid alone on a
fresh seed. The raise over the double keeps its own opt-in knob.

### Split by RHO's action (2026-12-17)

`two_level_fit` now covers RHO's two-level bid alone. The raise over RHO's
double is `decision.instinct.two_level_fit_doubled` (CLI `bba-gen
--ns-two-level-fit-doubled TRUMPS`), default `None`, measured flat above and
not queued again. The arm `t9` above is both knobs at 9, and its runner
passes both.

The A/B of the bid half is queued 2026-12-17 as `two-level-fit-bid`
(`scripts/ab-two-level-fit-bid.sh`): ladder vs BBA, arms `base` and `b9`
(`two_level_fit` at 9), 1,638,400 boards/arm/cell, four cells, a fresh seed.
The boards are doubled because the bid half missed a plain win at ns by a
hair (+0.00032 +-0.00032). The decision rule is in the runner header.

### The A/B of the bid half, read 2026-12-18

**Setup.** Pueue 1 `two-level-fit-bid`, source commit `d3f84346`,
`scripts/ab-two-level-fit-bid.sh`, `SEED_BASE=1797494239395957274`,
1,638,400 boards/arm/cell, 4.2 hours, the ladder
(`american_instinct()`, sitting N/S) vs BBA. Arms: `base` (`two_level_fit = None`) and `b9` (`Some(9)`),
where advancer raises partner's one-level overcall to two on nine known
trumps (four cards), whatever the points, once RHO bids at the two level,
e.g. `(1♥) 1♠ (2♥) 2♠`. The deal-overlap tool finds 0 deals shared with the
first A/B's seed.

**Read-first check.** All 2,906 divergent boards part where `b9` bids two of
partner's suit and `base` passes after RHO's two-level bid. All hold exactly
four cards and 0-5 HCP.

**Results.** `b9` minus `base`, plain/PD per-board IMPs, total IMPs, and
verdicts (total +1,346 plain / +321 PD IMPs on 2,906 boards):

| Cell | Fired | Plain (IMPs/bd)  | PD (IMPs/bd)     | IMPs P/PD | Verdict   |
| ---- | ----: | ---------------- | ---------------- | --------: | --------- |
| none |   723 | +0.0003 +-0.0002 | +0.0001 +-0.0002 | +431/+222 | win / NI  |
| ns   |   724 | -0.0000 +-0.0002 | -0.0002 +-0.0002 |  -73/-388 | NI / NI   |
| ew   |   735 | +0.0005 +-0.0003 | +0.0003 +-0.0003 | +743/+504 | win / win |
| both |   724 | +0.0001 +-0.0003 | -0.0000 +-0.0003 |  +245/-17 | NI / NI   |

**Breakdown.** Divergent boards and plain/PD IMPs summed over all four cells:

| Slice             | Group                     | Boards |  Plain |     PD |
| ----------------- | ------------------------- | -----: | -----: | -----: |
| Our vulnerability | not vulnerable (none, ew) |  1,458 | +1,174 |   +726 |
| Our vulnerability | vulnerable (ns, both)     |  1,448 |   +172 |   -405 |
| RHO               | new suit                  |  1,908 |   +702 |    -63 |
| RHO               | raise of opener           |    998 |   +644 |   +384 |
| Our suit          | spades                    |  2,220 |   +868 |    +94 |
| Our suit          | hearts                    |    646 |   +452 |   +161 |
| Our suit          | diamonds                  |     40 |    +26 |    +66 |
| HCP               | 0-1                       |    329 |    +41 |   -193 |
| HCP               | 2-3                       |    961 |   +592 |   +272 |
| HCP               | 4-5                       |  1,616 |   +713 |   +242 |
| Overcaller's next | pass                      |  1,910 | +1,225 |   +669 |
| Overcaller's next | three-level bid           |    452 |   -225 |   -304 |
| Overcaller's next | game or higher            |    544 |   +346 |    -44 |
| Final contract    | theirs undoubled          |  1,819 | +1,731 | +1,608 |
| Final contract    | theirs doubled            |    154 |   +307 |   +498 |
| Final contract    | ours higher doubled       |    567 | -1,704 | -1,947 |
| Final contract    | ours higher undoubled     |    281 |   +615 |    -22 |
| Final contract    | two of the suit undoubled |     75 |   +394 |   +183 |
| Final contract    | two of the suit doubled   |     10 |     +3 |     +1 |

**Against the prediction.** From the first seed, predicted plain/PD IMPs/bd
were none +0.0005/+0.0004, ns +0.0003/+0.0002, ew +0.0008/+0.0007, and both
+0.0005/+0.0004. Gain per fired board was +1.21 plain on that seed (+1,763
on 1,462 boards) and is +0.46 here. The class was chosen after reading that
seed, so some shrinkage was expected; this seed is the test.

**Verdict.** The pre-registered rule wanted a plain win in all four cells, or
plain NI in all four with a win in at least three and no PD loss. There are
two plain wins (none, ew), so `two_level_fit` stays `None` and the lane
closes: no third seed. No plain loss in any cell, so no trace is owed.

**What is owed.** Nothing. The held A/B `two-level-fit-jump` (knob
`two_level_fit_jump_shortness`) was conditional on this knob becoming the
default, so it never runs and that knob stays an unmeasured opt-in. The
not-vulnerable half is the part that gained (both its cells win); it is
recorded as an observation read off this seed, not a queued follow-up,
because the rule closed the lane.

### Shortness jump to three after a one-level overcall (authored 2026-12-17)

**Auction and hole.** In auctions like `(1♥) 1♠ (2♥) 3♠`
(`T543.8.6432.A852`), the ladder lacks a preemptive jump to three of
partner's overcalled suit on a 9+ fit with shortness.

**Rule and overcaller's answer.** Advancer bids 3 of partner's suit at weight
119 (above `two_level_fit` 118; below point-count raises 120 and five-trump
jump to four 130), natural, no alert, all suits, both vulnerabilities.
Trigger (all): they opened at the 1-level; partner's 1-level overcall is our
only action and they have not bid the suit; RHO's last call is a 2-level suit
bid with 2 of our suit available; our length + partner's shown min >= 9
(constant, independent of `two_level_fit`); a side suit has <=`n` cards. With
`two_level_fit = Some(9)`, bids 3 on singleton/void, else 2; alone, 3 or
pass. Opposite this jump, overcaller's 4-level raise rung (120) asks 17
points instead of 13 regardless of LHO's call (`AQ875.K4.A93.J62` now passes
`(1♥) 1♠ (2♥) 3♠ -`; an opener raised via `1♠ (2♥) 3♠ -` still bids `4♠`).
No reading change (3+ trumps, 0..37 HCP).

**Floor.** Evaluator rung (150) and `game_level_fit` (125) are unchanged.
`american()` is expected identical (a unit test finds identical logits at one hand per node, not vulnerable).

**Evidence (trace, not a measurement).** Anchor `d7975402` (409,600 boards,
none + both, net minus ladder, 95% CIs clustered by deal): 75 boards / 39
deals, +202 ±181 plain / +140 ±171 PD IMPs. Limit: prices three against pass;
three is not shown to beat two.

**Knob, CLI, tests.** `decision.instinct.two_level_fit_jump_shortness:
Option<u8>` on `InstinctProfile` (default `None` in both constructors; tested
`Some(1)`). CLI: `bba-gen --ns-two-level-fit-jump-shortness LENGTH`. Tests:
`two_level_fit_jump_bids_three_on_shortness`,
`two_level_fit_jump_is_inert_under_the_net_floor`.

**A/B (`two-level-fit-jump`).** `scripts/ab-two-level-fit-jump.sh`, results
`ab-results/two-level-fit-jump`: ladder vs BBA, four cells, fresh seed,
1,638,400 boards/arm/cell; arms `b9` (`--ns-two-level-fit 9`) vs `j9` (`b9` +
`--ns-two-level-fit-jump-shortness 1`). Predicted: ~0.026% fire (~420/cell);
`j9 - b9` likely <+0.0001, <=+0.0002 plain IMPs/board vs pooled 95%
half-width ~±0.00013 (wash likeliest). Pre-registered rule (proposed; jdh8
may replace before read): pooled plain `j9 - b9` over four cells clustered by
deal (computed from `diff.j9.vs.b9.<vul>.jsonl`; diffpair reports are per
cell). Propose `Some(1)` only on pooled plain win, every cell plain
non-inferior (delta 0.002), and no pooled PD loss; else `None`, no second
seed. Flip is jdh8's and owes `scripts/smoke-identity.sh` with `default`.

**Closed unrun 2026-12-18.** The run was held on `two_level_fit` becoming the
default. `two-level-fit-bid` left it `None`, so the A/B never runs and the
knob stays an unmeasured opt-in.
