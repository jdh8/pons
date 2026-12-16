# The raise of partner's one-level overcall

This file holds the trace, authoring and (later) A/B read for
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
  - Read of the A/B results.
  - Any flip is jdh8's and owes `scripts/smoke-identity.sh` with `default`:
    the node is defensive (they opened), so shipped `american()` answers
    with the net and should not consult the rule.
