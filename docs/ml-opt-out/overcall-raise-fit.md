# The raise of partner's two-level overcall

This file holds the trace, authoring and A/B read for
`overcall_raise_fit`, part of [the deterministic campaign](../ml-opt-out.md);
"§N" refers to that plan's sections.

## The raise on known trumps: traced and authored (2026-12-16)

**Scope and method.** The second class of the three-level lane
([three-level-new-suit.md](three-level-new-suit.md), "Raise of partner's
live two-level bid"), left unauthored there. An ad hoc script read
`diff.floor.{none,both}.jsonl` of BBA anchor `b8a0adab` (409,600 boards, none
and both vulnerable), net minus ladder. A trace, not a measurement: boards
where both floors pass are absent, and true trumps count both hands while
the bidder sees one. First divergence where the net bids three of the suit
partner bid at the two level, that bid is still live (RHO passed or
doubled), and the ladder passes: 1,819 boards, +2,080 plain / -232 PD (plain
double-dummy IMPs / perfect-defense IMPs).

**One role earns.** By who we are:

| Role | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| Advancer of partner's overcall, their one-level opening | 1,325 | +2,238 | +329 |
| Advancer of partner's overcall, their weak two | 67 | -28 | -132 |
| Partner opened and bid two of the suit later | 216 | -41 | -220 |
| Partner's weak two, doubled | 103 | -59 | -105 |
| We doubled, partner advanced at the two level | 55 | +3 | -20 |
| We opened, partner responded at the two level | 36 | -32 | -83 |

The remaining 17 boards are small cells. The lead is the first row, +0.0055
/ +0.0008 IMPs/board over 409,600.

**The lead by what the advancer knows.** Known trumps are our length plus
five for an overcall and six for a jump overcall, which is what the reading
shows (`(1♠) 2♣` reads five clubs, `(1♣) 2♠` six spades):

| Known trumps | Boards | Plain | PD | Plain/bd |
| --- | ---: | ---: | ---: | ---: |
| 8 | 6 | +17 | +10 | +2.83 |
| 9 | 922 | +1,413 | +3 | +1.53 |
| 10 or more | 397 | +808 | +316 | +2.04 |

By true combined trumps: nine 731 boards (+712 / -503), ten or more 591
(+1,527 / +840); the six-card simple overcall is what separates the two
counts. By the overcall: simple 646 (+938 / +211), jump 267 (+436 / +146),
over their `1NT` 412 (+864 / -28). By RHO: over a suit opening, pass 683
(+1,141 / +290) and double 230 (+233 / +67); over `1NT`, pass 73 (+121 /
+20) and double 339 (+743 / -48), since the book owns `(1NT) 2x -` and the
floor mostly sees the doubled twin. By the overcall's seat: direct 1,149
(+1,979 / +294), fourth 176 (+259 / +35). By cell and known trumps: none,
nine 468 (+890 / +318) and ten 195 (+372 / +197); both, nine 454 (+523 /
-315) and ten 202 (+436 / +119). By suit: a minor on nine 618 (+1,059 /
+246), a major on nine 304 (+354 / -243). By HCP on nine or more known:
0-3 79 boards (+92 / +17), 4-5 238 (+238 / -113), 6-7 492 (+951 / +227),
8-9 510 (+940 / +188); no board has ten, because the ladder's point raise
takes those.

**Why the ladder passes.** The raise ladder asks three-card support and ten
points for the three level, and the Rubens cue-raise takes the limit raise
or better. A weak hand with four trumps has no call.
`three_level_fit` ([three-level-fit.md](three-level-fit.md)) is the same bid
on the same count, but it reads their live undoubled bid; here partner's bid
is live.

**Authored; default `Some(10)` since 2026-12-17** (flip below).
`decision.instinct.overcall_raise_fit`, an
`Option<u8>` on `InstinctProfile`, `None` the opt-out, CLI
`bba-gen --ns-overcall-raise-fit TRUMPS`, no web toggle. Under `Some(n)`,
when they opened at the one level (a suit or `1NT`), partner's two-level suit
bid is our side's first action and the last bid, and RHO passed or doubled,
the advancer bids three of the suit when our length plus the length partner
has shown reaches `n`, whatever the points. Weight 118, the weight of
`three_level_fit`: below the point-count raises (120), so the hand with the
values keeps its own call. Natural and preemptive, no alert. The count uses
the reading, so an artificial two-level call that shows the named suit short
is never raised. Examples: `(1♠) 2♣ -` with `83.Q842.J93.K742` passes off,
bids `3♣` at `Some(9)`, passes at `Some(10)`; `(1♠) 2♣ (X)` the same;
`(1NT) 2♥ (X)` with four hearts bids `3♥`; `(1♣) 2♠ -` with `Q83.842.J932.K74`
bids `3♠` at `Some(9)`. Out of scope: RHO's bid (that is `three_level_fit`),
their weak two, partner's two-level bid after our side has acted, the
overcaller's answer (left to the existing ladder, which may read the raise
as ten points). Test:
`overcall_raise_fit_raises_partners_two_level_overcall`.

**The A/B.** `scripts/ab-overcall-raise-fit.sh`, queued 2026-12-16 as
`overcall-raise-fit`: ladder (`--our-floor american-instinct`) vs BBA,
819,200 boards/arm/cell, four vulnerability cells, one fresh seed, arms
`base`, `f10`, `f9` (`overcall_raise_fit` at 10 and 9), results in
`ab-results/overcall-raise-fit`. Upper-bound prediction (the trace counts
the net's raises where the ladder passes; the rule also raises where the net
passes, and the `ns` and `ew` cells were not traced): `f10` at most +0.0020
plain / +0.0008 PD a board on 0.10% of boards, `f9` at most +0.0054 /
+0.0008 on 0.32%. Pre-registered in the runner header (the agent's proposal;
jdh8 may replace it before the read): the widest arm that wins plain in all
four cells, and whose step from the narrower arm is not a plain loss in any
cell, is proposed as the default; a step `f9 - f10` that loses plain only
where we are vulnerable proposes `f10` with a not-vulnerable split of nine
as the follow-up; no arm winning plain 4/4 leaves the knob `None`, and a
plain loss in any cell owes a trace of the worst boards first. The flip is
jdh8's and owes `scripts/smoke-identity.sh` with `default`; if `american()`
moves there, the `american()` pair decides the default and a ladder-only win
goes on the flip ledger (§6).

## The A/B, read 2026-12-17

**Setup.** Knob `decision.instinct.overcall_raise_fit` raises partner's
two-level overcall to three on `n` known trumps whatever the points, e.g.
`(1♠) 2♣ - 3♣`. Pueue 2 `overcall-raise-fit`, snapshot `07b4b94f`,
`scripts/ab-overcall-raise-fit.sh`, `SEED_BASE=1797446117196957247`, ladder
(`american_instinct()`) vs BBA, 819,200 boards/arm/cell, two and a half
hours. Arms: `base` (`None`), `f10` (`Some(10)`), and `f9` (`Some(9)`). We
sit N/S, so we are vulnerable in `ns` and `both`. Verdicts use plain
double-dummy IMPs; PD is the guard (a PD loss is recorded and is no veto
against BBA); NI is non-inferior with delta 0.002 IMPs/board. Breakdown
pairs are plain / PD in IMPs summed over four cells.

**Read-first check.** All 3,813 `f10` boards part where the arm bids three
of the overcall suit and `base` passes. On `f9`, 21,019 of 21,041 boards do.
On the other 22 boards (-9 / +5 IMPs), `base` advances in a new suit
(`(1♦) 2♣ - 2♠`) and `f9` raises instead, because the raise (weight 118)
outranks that advance. That is a small overreach of the rule at nine trumps.

**Results.** Totals over four cells: `f10` +5,950 plain / +2,178 PD on 3,813
boards; `f9` +8,591 / -25,755 on 21,041; step `f9-f10` +2,641 / -27,933 on
17,228.

| Pair | Cell | Fired | Plain | PD | Verdicts |
| --- | --- | ---: | --- | --- | --- |
| f10-base | none | 938 | +0.0019 +-0.0004 | +0.0011 +-0.0004 | win / win |
| f10-base | ns | 975 | +0.0014 +-0.0005 | +0.0000 +-0.0005 | win / NI |
| f10-base | ew | 931 | +0.0022 +-0.0005 | +0.0013 +-0.0005 | win / win |
| f10-base | both | 969 | +0.0017 +-0.0006 | +0.0002 +-0.0006 | win / NI |
| f9-base | none | 5146 | +0.0051 +-0.0009 | -0.0032 +-0.0010 | win / loss |
| f9-base | ns | 5361 | +0.0001 +-0.0011 | -0.0121 +-0.0012 | NI / loss |
| f9-base | ew | 5177 | +0.0054 +-0.0011 | -0.0037 +-0.0012 | win / loss |
| f9-base | both | 5357 | -0.0000 +-0.0012 | -0.0125 +-0.0014 | NI / loss |
| f9-f10 | none | 4208 | +0.0032 +-0.0008 | -0.0042 +-0.0009 | win / loss |
| f9-f10 | ns | 4386 | -0.0014 +-0.0010 | -0.0121 +-0.0011 | loss / loss |
| f9-f10 | ew | 4246 | +0.0031 +-0.0010 | -0.0050 +-0.0011 | win / loss |
| f9-f10 | both | 4388 | -0.0017 +-0.0011 | -0.0127 +-0.0013 | loss / loss |

**Breakdown of `f10`.** Every overcall type, RHO action, and suit gains
plain, and 4-9 HCP all gain plain. Both 0-3 HCP and our higher doubled
contracts lose plain.

| Slice | Boards | Plain / PD |
| --- | ---: | ---: |
| Simple overcall | 1,372 | +2,815 / +1,552 |
| Jump overcall | 2,127 | +2,536 / +770 |
| Over their `1NT` | 314 | +599 / -144 |
| RHO passed | 2,477 | +4,702 / +2,191 |
| RHO doubled | 1,336 | +1,248 / -13 |
| Spades | 1,233 | +1,124 / -283 |
| Hearts | 1,118 | +1,558 / +362 |
| Diamonds | 774 | +2,045 / +1,323 |
| Clubs | 688 | +1,223 / +776 |
| HCP 0-3 | 96 | -294 / -324 |
| HCP 4-9 (all gain plain) | 3,717 | +6,244 / +2,502 |
| Final: three of the suit | 1,251 | +3,886 / +1,196 |
| Final: three of the suit doubled | 428 | +745 / -297 |
| Final: ours higher undoubled | 240 | +856 / +138 |
| Final: ours higher doubled | 198 | -562 / -637 |
| Final: theirs undoubled | 1,675 | +1,119 / +1,846 |

**Breakdown of `f9-f10`.** Where we are vulnerable (`ns` and `both`, 8,760
in-shape boards, -2,553 / -20,323), the plain loss comes from the doubled
raise and from the majors.

| Vulnerable (`ns`, `both`) | Boards | Plain / PD |
| --- | ---: | ---: |
| Three of the suit doubled | 1,236 | -3,396 / -6,520 |
| Our higher contract doubled | 241 | -1,156 / -1,356 |
| Undoubled three of the suit | 3,699 | +904 / -10,848 |
| Overcaller bids on over raise | 1,140 | -1,294 / -4,710 |
| Three cards facing jump, major | 2,125 | -2,413 / -5,981 |
| Three cards facing jump, minor | 397 | -162 / -588 |
| Four cards facing simple, major | 1,486 | -1,076 / -4,853 |
| Four cards facing simple, minor | 2,931 | +1,340 / -3,159 |
| Over `1NT`, major | 1,043 | -1,107 / -4,334 |
| Over `1NT`, minor | 778 | +865 / -1,408 |

Where we are not vulnerable (`none` and `ew`, 8,446 boards, +5,203 /
-7,615), simple overcalls and raises over `1NT` gain plain, while the
three-card raise of a jump loses plain at both vulnerabilities.

| Not vulnerable (`none`, `ew`) | Boards | Plain / PD |
| --- | ---: | ---: |
| Simple overcall | 4,220 | +3,657 / -2,209 |
| Over `1NT` | 1,791 | +2,072 / -2,525 |
| Three cards facing jump | 2,435 | -526 / -2,881 |

**Against the prediction.** `f10` was bounded at +0.0020 / +0.0008 per board
on 0.10% of boards and measured +0.0018 / +0.0007 on 0.12%, nearly the whole
bound. `f9` was bounded at +0.0054 / +0.0008 on 0.32% and measured +0.0026 /
-0.0079 on 0.64%, half the bound on twice the boards. The trace did not see
the raises where the net passes too, and those carry the PD loss.

**Verdict.** By the pre-registered rule, `f9` does not win plain 4/4 and its
step from `f10` loses plain only where we are vulnerable. The proposal to
jdh8 is `overcall_raise_fit = Some(10)`. A not-vulnerable split of nine is
the follow-up, as `three_level_fit_not_vulnerable` was. Dropping the
three-card raise of a jump from that split is a recorded proposal, not
authored.

**What is owed.** `decision.instinct.overcall_raise_fit` stays `None` until
jdh8 decides the default flip, which owes `scripts/smoke-identity.sh` with
`default`. The not-vulnerable split of nine is authored, default off:
`decision.instinct.overcall_raise_fit_not_vulnerable`, CLI `bba-gen
--ns-overcall-raise-fit-not-vulnerable TRUMPS`, test
`overcall_raise_fit_splits_by_our_vulnerability`. Its A/B is queued
2026-12-17 as `overcall-raise-fit-split`
(`scripts/ab-overcall-raise-fit-split.sh`, `Some(9)` on top of `Some(10)`
against `Some(10)` alone, cells none and ew, 819,200 boards/arm/cell, a fresh
seed; the decision rule is in the runner header).

## Flipped 2026-12-17

jdh8 took the flip on the read above: `overcall_raise_fit = Some(10)` is the
crate default and `None` the opt-out. The ladder arm moves by design;
`american()` does not. Pueue `smoke-three-flips` (`scripts/smoke-identity.sh`,
arm `default`, 400,000 boards, seed 1, the three flips of the day on together
against `aff3d1e6`) reads IDENTICAL. The runner's `base` arm is no longer the
off arm at HEAD; rerun from a pre-flip checkout.

## The not-vulnerable split, read 2026-12-18

**Setup.** Pueue 2 `overcall-raise-fit-split` (source commit `d3f84346`,
`scripts/ab-overcall-raise-fit-split.sh`, `SEED_BASE=1797509475089999738`),
ladder (`american_instinct()`) vs BBA, 819,200 boards/arm/cell, 51 minutes.
Control `f10` is `overcall_raise_fit = Some(10)` (the default since
2026-12-17). Arm `split` adds `overcall_raise_fit_not_vulnerable = Some(9)`:
while not vulnerable, advancer raises partner's two-level overcall to three on
nine known trumps instead of ten, whatever the points, e.g. `(1♠) 2♣ - 3♣` on
four clubs. Cells none and ew only: at ns and both we are vulnerable and
`split` is `f10` by construction. The deal-overlap tool finds 0 deals shared
with the first A/B's seed.

**Read-first check.** 8,545 of 8,557 divergent boards part where `split` bids
three of partner's suit on exactly nine known trumps and `f10` passes. On the
other 12 (+42 / +49 IMPs), `f10` advances in a new suit (`(1♦) 2♣ - 2♠`) and
`split` raises.

**Results.** `split` - `f10` verdicts are win / loss (plain / PD) in both
cells; total +5,743 plain / -7,418 PD on 8,557 boards.

| Cell | Fired | Plain (IMPs/bd) | PD (IMPs/bd) | IMPs (plain / PD) |
| --- | ---: | --- | --- | ---: |
| none | 4,240 | +0.0037 +-0.0008 | -0.0040 +-0.0009 | +3,012 / -3,317 |
| ew | 4,317 | +0.0033 +-0.0010 | -0.0050 +-0.0011 | +2,731 / -4,101 |

**Breakdown.** Plain / PD IMPs over both cells on the 8,545 in-shape boards:

| Overcall / suit | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| Four cards facing simple overcall | 4,506 | +4,555 | -2,216 |
| - simple minor | 2,916 | +3,979 | +639 |
| - simple major | 1,590 | +576 | -2,855 |
| Four cards over their `1NT` | 1,740 | +1,856 | -2,281 |
| - over `1NT` minor | 815 | +1,744 | -64 |
| - over `1NT` major | 925 | +112 | -2,217 |
| Three cards facing jump overcall | 2,299 | -710 | -2,970 |
| - jump minor | 382 | +134 | -156 |
| - jump major | 1,917 | -844 | -2,814 |

Without the jump class, the remaining 6,246 boards are +6,411 / -4,497 IMPs.
Jump class by cell (plain): none 1,127 boards, -253 (-0.0003 +-0.0005
IMPs/board); ew 1,172 boards, -457 (-0.0006 +-0.0006). By RHO: passed 5,116
(+3,432 / -4,558), doubled 3,429 (+2,269 / -2,909). By overcaller: passes the
raise 7,525 (+5,482 / -4,894), bids on 1,020 (+219 / -2,573).

| Slice | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| HCP 0-3 | 706 | +0 | -703 |
| HCP 4-5 | 1,656 | +583 | -2,106 |
| HCP 6-7 | 2,863 | +2,414 | -2,239 |
| HCP 8-9 | 3,320 | +2,704 | -2,419 |
| Final: three of the suit undoubled | 3,181 | +4,563 | -4,237 |
| Final: three of the suit doubled | 1,247 | -406 | -2,847 |
| Final: ours higher undoubled | 737 | +784 | -1,824 |
| Final: ours higher doubled | 229 | -497 | -745 |
| Final: theirs undoubled | 3,122 | +1,170 | +2,053 |
| Final: theirs doubled or redoubled | 29 | +87 | +133 |

**Against the prediction.** The first seed predicted about +0.003 plain and
-0.0045 PD; measured +0.0035 / -0.0045 averaged over the two cells.

**Verdict.** The pre-registered rule is met (`split` wins plain in both cells),
so `overcall_raise_fit_not_vulnerable = Some(9)` is proposed to jdh8 beside
`overcall_raise_fit = Some(10)`, with the PD loss stated: against BBA a PD loss
is recorded and is no veto. The knob stays `None` until jdh8 decides.

**What is owed.** The flip is jdh8's; it owes `scripts/smoke-identity.sh` with
`default` and a fresh anchor. The three-card raise of a jump overcall lost
plain summed over the two cells again (-526 on the first seed, -710 here), so
by the same rule a four-card condition is offered with the proposal; it is not
authored and would be measured on its own.

## Nine trumps not vulnerable, flipped 2026-12-18

On A/B `overcall-raise-fit-split`, jdh8 set crate default
`decision.instinct.overcall_raise_fit_not_vulnerable = Some(9)`
(`overcall_raise_fit = Some(10)` vulnerable). After their one-level opening,
partner's two-level overcall and RHO's pass/double, advancer raises to three
on nine known trumps not vulnerable, any points (`(1♠) 2♣ - 3♣`, four clubs);
vulnerable takes ten (five clubs). Against prior default (819,200 boards/cell,
ladder vs BBA): plain +0.0037/+0.0033 at none/ew (wins), PD -0.0040/-0.0050
(losses, recorded, no veto against BBA); ns/both vulnerable, unchanged.

`overcall_raise_fit_not_vulnerable = None` restores ten at both
vulnerabilities; `overcall_raise_fit = None` alone leaves not-vulnerable on;
both `None` disables the rule. `american_instinct()` moves by design;
`american()` is unchanged: pueue 10 `smoke-overcall-raise-nine`
(`scripts/smoke-identity.sh`, `default` arm, candidate `3b7459de`, control
`ec9b4684`, 400,000 boards, seed 1), read 2026-12-18, is IDENTICAL, so the
flip stands. The anchor at `3b7459de` (the twelfth worklist,
[worklists.md](worklists.md)) reads the flip at none as +0.0057 +-0.0017
plain (win) / -0.0017 +-0.0018 PD (inconclusive) on 1,050 boards. Rerun both A/B runners from a pre-flip
checkout (off arm no longer default).

## Four cards of our own: authored 2026-12-18

Nine known trumps at the three level occur in two shapes: four cards facing a
simple two-level overcall or three cards facing a weak jump overcall. The
three-card raise of the jump lost plain IMPs on both seeds that ran the
nine-trump threshold: -526 IMPs on the first (`overcall-raise-fit`), then
-710 plain / -2,970 PD IMPs on 2,299 boards of 1,638,400 in
`overcall-raise-fit-split` (-253 at none, -457 at ew). The earlier section
offered this condition with the flip.

Knob authored on `InstinctProfile`:
`decision.instinct.overcall_raise_fit_support: Option<u8>`, default `None`
and byte-identical while off. `Some(n)` makes the raise of partner's
two-level overcall to three on known trumps (`overcall_raise_fit`,
`overcall_raise_fit_not_vulnerable`) also ask `n` cards in partner's suit. At
`Some(4)`, `(1♦) 2♠ - 3♠` on three spades passes, while four cards facing a
simple overcall (`(1♠) 2♣ - 3♣`) still raise.

- CLI: `bba-gen --ns-overcall-raise-fit-support <CARDS>`.
- Test: `overcall_raise_fit_support_asks_cards_of_our_own`.

Vulnerable, the threshold is ten trumps, and ten trumps never met three cards
in A/B `overcall-raise-fit` (3,813 raises over 3,276,800 boards, four or more
cards on every one). Cells ns and both do not move, so the run covers none
and ew only.

### A/B `overcall-raise-support` (queued 2026-12-18)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-overcall-raise-support.sh`; read 2026-12-19, below. Ladder vs BBA (`--our-floor american-instinct` on both arms), one
fresh seed, 1,638,400 boards per arm per cell, cells none and ew, arms `base`
(default) and `s4` (`Some(4)`). Plain DD is the verdict and PD is the guard,
delta 0.002 IMPs/board, a scorer's verdict is its worst cell; against BBA a
PD loss is recorded and is no veto.

Prediction from the split run: `s4` fires on about 0.14% of boards (about
2,300 a cell), +0.0003 plain at none and +0.0006 plain at ew, +0.0018 PD.

Pre-registered decision rule (agent's proposal; jdh8 may replace it before
the read; a flip is jdh8's and owes `scripts/smoke-identity.sh` with
`default`):

- `s4` a plain win in both cells, or plain non-inferior in both with a PD win
  in both: `Some(4)` proposed as the default.
- Plain non-inferior without the PD win: stays `None`, a recorded opt-in.
- A plain loss in either cell: stays `None`, worst boards traced by class
  (major jump vs minor jump).

## Four cards of our own, read 2026-12-19

**Setup.** Pueue 8 `overcall-raise-support` (commit `d5ac9016`, whose
unsigned twin `89e43eb0` is the SHA in the logs;
`scripts/ab-overcall-raise-support.sh`; `SEED_BASE=1797657402234227560`),
ladder (`american_instinct()`) vs BBA, 1,638,400 boards/arm/cell, 1.9 hours.
`base` is the default (ten known trumps, nine when we are not vulnerable);
`s4` adds `overcall_raise_fit_support = Some(4)`, so `(1♦) 2♠ - 3♠` on three
spades passes. Cells none and ew only; vulnerable the arm cannot move. The
deal-overlap tool finds 0 deals shared with either earlier seed
(`overcall-raise-fit`, `overcall-raise-fit-split`).

**Read-first check.** All 4,909 divergent boards part where `base` bids three
of partner's suit on exactly three cards and `s4` passes, at advancer's first
turn after their one-level opening and partner's two-level jump overcall, RHO
passing (3,092 boards) or doubling (1,817). No board has `base` making any
other call there.

**Results.** `s4` - `base` verdicts are non-inferior / win (plain / PD) in
both cells; total +400 plain / +5,142 PD on 4,909 boards.

| Cell | Fired | Plain (IMPs/bd) | PD (IMPs/bd) | IMPs (plain / PD) |
| --- | ---: | --- | --- | ---: |
| none | 2,429 | +0.0001 +-0.0003 | +0.0015 +-0.0004 | +233 / +2,510 |
| ew | 2,480 | +0.0001 +-0.0004 | +0.0016 +-0.0005 | +167 / +2,632 |

**Breakdown.** Plain / PD IMPs for barring the raise, both cells pooled.

| Partner's jump | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| `2♠` | 2,360 | +825 | +3,792 |
| `2♥` | 1,787 | -238 | +990 |
| `2♦` | 762 | -187 | +360 |

Majors together are 4,147 boards (+587 / +4,782). Per cell, plain IMPs/board:
`2♠` +0.0002 +-0.0002 at none and +0.0003 +-0.0003 at ew; `2♥` -0.0000
+-0.0002 and -0.0001 +-0.0003; `2♦` -0.0000 +-0.0001 and -0.0001 +-0.0002.
The minor jump agrees in sign with the split run, where raising it gained +134
plain on 382 boards.

By RHO: passed 3,092 (-225 / +3,000); doubled 1,817 (+625 / +2,142). Per cell
plain: passed -0.0000 +-0.0003 at none, -0.0001 +-0.0003 at ew; doubled
+0.0002 +-0.0002 and +0.0002 +-0.0003. By advancer's HCP: 0-2 109 (-79 / -29);
3-5 885 (+636 / +1,019); 6-8 2,790 (-120 / +2,719); 9-11 1,125 (-37 / +1,433).

| `base`'s final contract | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| Three of the suit undoubled | 1,234 | -1,342 | +2,420 |
| Three of the suit doubled | 1,167 | +1,694 | +3,442 |
| Ours at the four level | 115 | -228 | +72 |
| Their game | 1,354 | +2,085 | +1,348 |
| Their partscore | 1,039 | -1,809 | -2,140 |

Under `s4` the same boards end: partner's two-level overcall plays on 589
(+1,527 / +1,679), their partscore on 2,792 (+1,052 / +4,034), their game on
1,517 (-2,189 / -551), ours at the four level on 11 (+10 / -20). The raise
moves their level both ways: on 632 boards `base` ends in their game and `s4`
in their partscore (+1,729 / +1,177 for barring), and on 295 boards the
reverse (-1,248 / -1,046). The plain total is the small difference of those
large classes.

**Against the prediction.** Predicted from the split run: about 0.14% fired
(about 2,300 a cell), +0.0003 plain at none and +0.0006 at ew, +0.0018 PD.
Measured 0.15% (2,429 and 2,480), +0.0001 plain in both cells, +0.0015 /
+0.0016 PD. The three-card raise of the jump has now lost plain on three seeds
(-526, -710, -400 IMPs for raising), but this run, the only one sized for it,
puts the plain effect at a third of the prediction and inside the interval.

**Verdict.** The pre-registered rule has two routes to a proposal: a plain win
in both cells, or plain non-inferior in both with a PD win in both. `s4` takes
the second: plain non-inferior (lower bounds -0.0002 and -0.0003, far above
-0.002), PD win in both cells. `overcall_raise_fit_support = Some(4)` is
proposed to jdh8 as the default. The plain gain is not established; the case
for the flip is the PD guard and the three same-sign seeds. The knob stays
`None` until jdh8 decides.

**What is owed.** The flip is jdh8's; it owes `scripts/smoke-identity.sh` with
`default`. Nothing is queued. Recorded, not authored, and read off this seed
so each would need a fresh one: the gain is the spade jump alone (+825 plain
of +400), so a major-only or spade-only condition is the sharper form; the
minor jump prefers the raise on both seeds that isolate it.

## Four cards of our own, flipped 2026-12-19

jdh8 took the rule's proposal on the read above:
`overcall_raise_fit_support = Some(4)` is the crate default and `None` the
opt-out. `(1♦) 2♠ - 3♠` on three spades now passes; four cards facing a simple
overcall (`(1♠) 2♣ - 3♣`) still raise.

The case (A/B `overcall-raise-support`, 1,638,400 boards a cell, ladder vs
BBA): plain non-inferior in both cells where we are not vulnerable
(+0.0001 +-0.0003 at none, +0.0001 +-0.0004 at ew), PD win in both
(+0.0015 / +0.0016), and the three-card raise losing plain on three seeds.
The plain gain is not established: a recorded trade-off, taken on the PD
guard. Vulnerable cells cannot move: ten trumps never met three cards.

The ladder arms move by design; `american()` should not. Identity run
`smoke-two-flips` (`scripts/smoke-identity.sh`, arm `default`, 400,000 boards,
seed 1, this flip and the passed-opening double's length cap on together,
control `3e957552`) read IDENTICAL on 2026-12-21: `american()` does not move.

The `overcall-raise-support` runner's `base` arm is no longer the off arm at
HEAD; rerun from a pre-flip checkout. The unit test
`overcall_raise_fit_raises_partners_two_level_overcall` now switches the floor
off to test the combined count alone. Still recorded, not authored: a
spade-only or major-only form (the gain was the spade jump).

## The raise over RHO's raise: traced and authored (2026-12-22)

When they open a suit at the one level, partner's two-level overcall is our
side's only action, and RHO raises the opening to two (`(1♠) 2♥ (2♠) ?`), the
ladder's point-count raise asks 10 points with three-card support and passes
the rest. The existing `overcall_raise_fit` binds only when RHO passed or
doubled, so weak hands with support pass here. Authored and queued at jdh8's
request (2026-12-22).

### Anchor trace (`f2627ded`)

Snapshot `ab-results/anchor/2026-12-21-e77719c3` (the sixteenth anchor,
`f2627ded`; the directory carries the unsigned twin `e77719c3`), 204,800
boards a cell in cells none and both (409,600 in all), is read in net minus
ladder IMPs (plain / PD) on contract-divergent boards charged to the first
divergent call. Where the net raises partner's two-level overcall to three
over RHO's raise and the ladder passes:

- Four cards of partner's suit: 302 boards, +825 / +841 (both 147,
  +456 / +487; none 155, +369 / +354). Of the 302, 284 are on 4 HCP or more;
  the 18 on 3 HCP or fewer are negative.
- Three cards: 286 boards, +463 / +440 (both 122, +188 / +188; none 164,
  +275 / +252).
- Five cards: 51 boards, +42 / -9.
- Over RHO's new suit instead (`(1♦) 2♣ (2♥) 3♣`), the four-card raise is
  flat or negative: 264 boards, -69 / -196. Only RHO's raise is authored.

### Knob authored

Added to `InstinctProfile`:
`decision.instinct.overcall_raise_over_raise: Option<u8>`, default `None` and
byte-identical while off. `Some(n)` bids three of partner's suit on `n` cards
of it, whatever the points, when they opened a suit at the one level,
partner's two-level overcall is our side's only action, and RHO raised the
opening to two. Rule weight 118, the same as the other known-fit raises,
below the point-count raise (120). Example: `842.K943.Q84.J52` passes
`(1♠) 2♥ (2♠)` on the ladder and bids `3♥` under `Some(4)`;
`842.K94.Q843.J52` needs `Some(3)`. RHO's new suit, pass and double keep
their rules. Not authored: a floor of HCP under the four-card raise (the 18
boards on 3 HCP or fewer). It is a ladder rule with no reading change, so the
net arm (`american()`) never runs it and cannot move.

- CLI: `bba-gen --ns-overcall-raise-over-raise <CARDS>`.
- Test: `overcall_raise_over_raise_bids_three_on_length`.

### A/B `overcall-raise-over-raise` (queued 2026-12-22)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-overcall-raise-over-raise.sh` (results in
`ab-results/overcall-raise-over-raise`, about 2.5 hours); the verdict is owed
and is read with `/pueue`. Ladder vs BBA (`--our-floor american-instinct` on
every arm), one fresh seed, 819,200 boards per arm per cell, four cells
(none, ns, ew, both), arms `base`, `s4` (`Some(4)`), and `s3` (`Some(3)`),
with the step `s3 - s4` read as the three-card raises. Plain DD is the
verdict and PD the guard, delta 0.002 IMPs/board, a scorer's verdict is its
worst cell; against BBA a PD loss is recorded and is no veto.

Upper-bound prediction from the trace (the net picks its hands and plays its
own continuations): `s4` +0.0021 / +0.0020 IMPs/board (four cards or
more, 353 boards), step `s3 - s4`
+0.0011 / +0.0011; each class fires above the net's 0.07% of boards.

Pre-registered decision rule (in the runner's header, agent's proposal; jdh8
may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- `s4` wins plain 4/4: `Some(4)` is proposed, unless the step `s3 - s4` also
  wins plain 4/4, then `Some(3)` is proposed.
- `s4` does not win 4/4 and `s3` does: `Some(3)` is proposed.
- A win only where we are vulnerable or only where we are not: a
  vulnerability split is offered as a follow-up and the knob stays `None`.
- Otherwise: stays `None`, a recorded opt-in; a plain loss in any cell owes a
  trace of the worst boards by class first.

## The raise over RHO's raise, read 2026-12-23

**Setup.** Pueue 4 `overcall-raise-over-raise`, queue snapshot `3c23f798`
(a worktree snapshot of the authoring, not a main commit), runner
`scripts/ab-overcall-raise-over-raise.sh`, `SEED_BASE=1797931467981456265`,
ladder (`american_instinct()`) vs BBA, 819,200 boards per arm per cell, four
cells, 2.4 hours. Arms: `base` (knob `None`: the point-count raise, 10
points), `s4` (`overcall_raise_over_raise = Some(4)`), `s3` (`Some(3)`). The
step `s3 - s4` is the three-card raises.

**Read-first check.** Did not fully hold. The runner's check was that every
divergent board parts where the arm bids three of partner's suit and `base`
passes at advancer's first turn after `(1x) 2y (2x)`, RHO having raised the
opening.

Every divergent board does part at the arm's three of partner's suit. `base`
passes there on all but 16 of 4,219 boards (`s4 - base`) and all but 212 of
5,678 (`s3 - s4`); on those the other arm bid a suit of its own (in
`s3 - s4`: three of another suit 156, two of a suit 56; small and positive
overall).

The predicate matches any two-level bid of the opening suit by RHO, and RHO
is the opener himself when partner's overcall came in fourth seat or in the
balancing seat. Besides the direct lane `(1♠) 2♥ (2♠) 3♥` (3,466 of 4,219
`s4 - base` boards; 4,473 of 5,678 `s3 - s4` boards), the rule also fires
over opener's rebid of his suit: `(1x) - (1y) 2z (2x) 3z` (268 boards in
`s4 - base`, 313 in `s3 - s4`), `(1x) - (1NT) 2z (2x) 3z` (163, 448), the
balancing overcall `(1x) - - 2z (2x) 3z` (169, 194), and longer forms. In
all: 753 boards (18%) of `s4 - base` and 1,205 (21%) of `s3 - s4`. The knob's
doc comment and this note say "RHO raised the opening"; the code is wider
than the doc. This is a doc/code discrepancy, flagged for jdh8.

**Results.** IMPs/board (`+-` is the 95% half-width; positive = the knob
gains; Fired = boards whose result differs).

| Pair        | Cell | Fired | Plain            | PD               |
| ----------- | ---- | ----: | ---------------: | ---------------: |
| `s4 - base` | none | 1,096 | +0.0019 +-0.0004 | +0.0018 +-0.0004 |
| `s4 - base` | ns   | 1,022 | +0.0020 +-0.0004 | +0.0016 +-0.0004 |
| `s4 - base` | ew   | 1,090 | +0.0024 +-0.0005 | +0.0024 +-0.0005 |
| `s4 - base` | both | 1,011 | +0.0021 +-0.0005 | +0.0021 +-0.0005 |
| `s3 - s4`   | none | 1,463 | +0.0015 +-0.0004 | +0.0009 +-0.0005 |
| `s3 - s4`   | ns   | 1,369 | +0.0008 +-0.0005 | -0.0003 +-0.0006 |
| `s3 - s4`   | ew   | 1,481 | +0.0019 +-0.0006 | +0.0013 +-0.0007 |
| `s3 - s4`   | both | 1,365 | +0.0013 +-0.0006 | +0.0008 +-0.0007 |
| `s3 - base` | none | 2,559 | +0.0033 +-0.0006 | +0.0027 +-0.0006 |
| `s3 - base` | ns   | 2,391 | +0.0028 +-0.0006 | +0.0013 +-0.0007 |
| `s3 - base` | ew   | 2,571 | +0.0043 +-0.0007 | +0.0037 +-0.0008 |
| `s3 - base` | both | 2,376 | +0.0035 +-0.0007 | +0.0029 +-0.0009 |

Tool verdicts at delta 0.002 (plain / PD): `win / win` in every cell except
`s3 - s4` at `ns` (`win / non-inferior`). IMP totals over four cells
(plain / PD): `s4 - base` +6,865 / +6,447 on 4,219 boards; `s3 - s4`
+4,519 / +2,277 on 5,678; `s3 - base` +11,384 / +8,724 on 9,897.

**Breakdown.** Direct lane vs opener's rebid, all four cells pooled, by
advancer's length in partner's suit (IMPs plain / PD):

| Lane           | Length        | Fired |      Plain / PD |
| -------------- | ------------- | ----: | --------------: |
| direct lane    | 4             | 2,826 | +5,377 / +5,501 |
| direct lane    | 5+            |   640 |     +877 / +628 |
| direct lane    | 3 (`s3 - s4`) | 4,473 | +4,564 / +3,472 |
| opener's rebid | 4             |   596 |     +515 / +248 |
| opener's rebid | 5+            |   157 |       +96 / +70 |
| opener's rebid | 3 (`s3 - s4`) | 1,205 |    -45 / -1,195 |

Per cell (plain / PD), the opener's-rebid boards of `s3 - s4` are `none`
-0.0001 / -0.0005, `ns` -0.0000 / -0.0003, `ew` -0.0000 / -0.0005, and `both`
+0.0000 / -0.0002 (each +-0.0002 to +-0.0004). Within them,
`(1x) - (1NT) 2z (2x) 3z` on three cards is the worst: 448 boards,
-132 / -742. Restricted to the direct lane (computed from the same boards,
since an arm narrowed to the direct lane would bid these boards identically
and the rest as `base`), per-cell IMPs/board are:

| Pair        | Cell | Plain            | PD               |
| ----------- | ---- | ---------------: | ---------------: |
| `s4 - base` | none | +0.0017 +-0.0003 | +0.0017 +-0.0003 |
| `s4 - base` | ns   | +0.0019 +-0.0004 | +0.0016 +-0.0004 |
| `s4 - base` | ew   | +0.0021 +-0.0004 | +0.0021 +-0.0004 |
| `s4 - base` | both | +0.0020 +-0.0004 | +0.0020 +-0.0005 |
| `s3 - s4`   | none | +0.0015 +-0.0004 | +0.0014 +-0.0004 |
| `s3 - s4`   | ns   | +0.0008 +-0.0004 | -0.0000 +-0.0005 |
| `s3 - s4`   | ew   | +0.0019 +-0.0005 | +0.0018 +-0.0005 |
| `s3 - s4`   | both | +0.0013 +-0.0005 | +0.0011 +-0.0006 |
| `s3 - base` | none | +0.0032 +-0.0005 | +0.0031 +-0.0005 |
| `s3 - base` | ns   | +0.0027 +-0.0006 | +0.0016 +-0.0007 |
| `s3 - base` | ew   | +0.0040 +-0.0006 | +0.0040 +-0.0007 |
| `s3 - base` | both | +0.0033 +-0.0007 | +0.0031 +-0.0008 |

Under `Some(3)` the opener's-rebid boards are worth +0.0001 to +0.0003 plain
and -0.0002 to -0.0004 PD a cell (`s3 - base`, 1,958 boards, +566 / -877):
narrowing gives up a plain gain inside its interval and lifts the PD in
every cell.

The remaining breakdowns are direct lane only, `base` passing, four cells
pooled (except the `ns` split at the end). By advancer's HCP (fired boards
and plain / PD IMPs; `4+` is `s4 - base`, `3` is `s3 - s4`):

| HCP |    4+ |   4+ plain / PD |     3 |    3 plain / PD |
| --- | ----: | --------------: | ----: | --------------: |
| 0-3 |   181 |     +399 / +444 |   319 |     +518 / +266 |
| 4-5 |   492 |     +754 / +815 |   853 |      +507 / +33 |
| 6-7 | 1,257 | +2,297 / +1,879 | 1,653 |     +954 / +448 |
| 8-9 | 1,536 | +2,804 / +2,991 | 1,648 | +2,585 / +2,725 |

On four or more cards, every band gains +1.5 to +2.2 IMPs a board; the 0-3
band the anchor trace called negative is positive here (+2.20 a board).

By partner's suit: on four or more cards (`s4 - base`), clubs 1,692
(+2,943 / +2,899), diamonds 1,162 (+2,288 / +2,662), hearts 612
(+1,023 / +568); on three cards (`s3 - s4`), clubs 1,935 (+1,976 / +1,874),
diamonds 1,466 (+2,238 / +2,456), hearts 1,072 (+350 / -858). The three-card
heart raise is the one class negative on PD.

By how the arm's auction ended ("Three" = three of partner's suit; fired
boards and plain / PD IMPs; `4+` is `s4 - base`, `3` is `s3 - s4`):

| Ending                 |    4+ |   4+ plain / PD |     3 |    3 plain / PD |
| ---------------------- | ----: | --------------: | ----: | --------------: |
| Three, undoubled       |   493 |   +1,681 / +912 |   657 |   +1,148 / -193 |
| Three, doubled         |    87 |      +352 / +70 |   272 |     -454 / -914 |
| Ours higher, undoubled |   186 |     +773 / +322 |   406 |   +273 / -1,113 |
| Ours higher, doubled   |   156 |      -85 / -154 |   279 |     -402 / -471 |
| Their partscore        | 2,265 | +3,882 / +5,090 | 2,396 | +4,261 / +5,980 |
| Their game undoubled   |   227 |     -502 / -316 |   320 |     -648 / -353 |
| Their game doubled     |    52 |     +153 / +205 |   143 |     +386 / +536 |

Most of the gain is pushing them a level higher in their partscore (BBA bids
three over three and goes down more or scores the same); when we are left to
play, the four-card raise gains and the three-card raise gains plain
undoubled but loses doubled and on PD.

In cell `ns` (we vulnerable, they not), three cards, direct lane: 1,124
boards, +676 / -35. By advancer's HCP:

| HCP | Fired |    Plain / PD |
| --- | ----: | ------------: |
| 0-3 |    76 |     +38 / -73 |
| 4-5 |   222 |     +54 / -96 |
| 6-7 |   410 |    +67 / -262 |
| 8-9 |   416 |   +517 / +396 |

By ending in `ns`:

| Ending                 | Fired |      Plain / PD |
| ---------------------- | ----: | --------------: |
| Three, undoubled       |   264 |     +364 / -232 |
| Three, doubled         |    52 |     -160 / -252 |
| Ours higher, undoubled |   128 |       +5 / -411 |
| Ours higher, doubled   |    65 |     -200 / -199 |
| Their partscore        |   518 |   +717 / +1,010 |

The vulnerable three-card raise on 7 HCP or fewer is flat plain (+159 on 708
boards) and negative PD (-431).

**Against the prediction.** Upper bound from the anchor trace: `s4`
+0.0021 / +0.0020 (plain / PD); measured +0.0019 to +0.0024 plain, +0.0016
to +0.0024 PD, at the bound although the knob raises on every hand of the
length and the net picks its hands. Step (`s3 - s4`) predicted
+0.0011 / +0.0011; measured +0.0008 to +0.0019 plain, -0.0003 to +0.0013 PD.
Fired: `s4` 0.12% to 0.13% of boards, the step 0.17% to 0.18%, both above the
0.07% predicted floor.

**Verdict.** `s4` wins plain 4/4 (and PD 4/4). The step `s3 - s4` wins plain
4/4 (PD wins 3/4, non-inferior at `ns`). Under the pre-registered rule,
`overcall_raise_over_raise = Some(3)` is proposed to jdh8 as the default.
Against BBA a PD loss would be recorded and is no veto; there is none (the
`ns` step's PD lower bound is -0.0009, above -0.002). The knob stays `None`
until jdh8 decides.

**What is owed.** The flip is jdh8's and owes `scripts/smoke-identity.sh`
with `default`. One decision goes with it, the doc/code discrepancy above.
Proposed default: keep the predicate as measured and correct the wording
(the knob's doc comment and this note) to "RHO bid two of the opening suit,
as responder's raise or as opener's rebid", since plain is the verdict and
those boards are not negative plain. The alternative is to narrow the
predicate to responder's raise (require that RHO is not the opener); the
table above prices it from this seed with no new run. Recorded, not
authored, read off this seed: vulnerable against not, the three-card raise
on 7 HCP or fewer is flat plain; the three-card heart raise is negative on
PD. Nothing is queued.

## The raise over RHO's raise, flipped 2026-12-23

Decided 2026-12-23 by jdh8 on the pre-registered rule's proposal:
`overcall_raise_over_raise = Some(3)` is the default. When they opened a suit
at the one level, partner's two-level overcall is our side's only action, and
RHO bid two of the opening suit, advancer bids three of partner's suit on
three cards or more whatever the points; e.g., `842.K94.Q843.J52` bids `3♥`
after `(1♠) 2♥ (2♠)`, where the ladder passed before. A/B
`overcall-raise-over-raise` (819,200 boards a cell, four cells, ladder vs BBA)
carried it: `s3 - base` plain +0.0033 +-0.0006 / +0.0028 +-0.0006 /
+0.0043 +-0.0007 / +0.0035 +-0.0007 at none / ns / ew / both, PD
+0.0027 +-0.0006 / +0.0013 +-0.0007 / +0.0037 +-0.0008 / +0.0029 +-0.0009,
winning 4/4 on both scorers; both `s4` and the step `s3 - s4` won plain 4/4.

The doc/code discrepancy flagged in the read is settled the same day by jdh8:
the predicate stays as measured, and the wording is corrected. "RHO's raise"
in the knob's doc comment now reads "RHO bid two of the opening suit, as
responder's raise (`(1♠) 2♥ (2♠) 3♥`) or as opener's rebid
(`(1♠) - (1NT) 2♥ (2♠) 3♥`)". The sections above this one keep "RHO's raise"
as written; read it in that wider sense. A test pins the opener's-rebid form.
Narrowing to responder's raise was the alternative, priced in the read (it
gives up +0.0001 to +0.0003 plain a cell and gains 0.0002 to 0.0004 PD); it
was not taken because plain is the verdict.

The ladder arms (`american_instinct()`, `strawberry_instinct()`) move by
design; `american()` should not. Identity run `smoke-raise-and-rebid-flips`
(`scripts/smoke-identity.sh`, arm `default`, 400,000 boards, seed 1, this
flip and `free_notrump_suit_rebid` on together, control `d5250cbb`) read
IDENTICAL on 2026-12-23: `american()` does not move.

## The raise over opener's rebid, narrowed 2026-12-23

`overcall_raise_over_raise = Some(3)` (flipped earlier on 2026-12-23) has
advancer bid three of partner's two-level overcall suit on three cards over
RHO's two of the opening suit. Its predicate covered responder's raise,
`(1♠) 2♥ (2♠) 3♥`, and opener's rebid of his suit when partner overcalled in
fourth or balancing seat, `(1♠) - (1NT) 2♥ (2♠) 3♥`. New knob
`decision.instinct.overcall_raise_over_rebid: Option<u8>` (default `Some(4)`)
sets the cards advancer needs when RHO is the opener; it is inert while
`overcall_raise_over_raise` is `None`. `None` never raises over opener's rebid,
`Some(3)` restores the form shipped that morning, and responder's raise is
untouched and still takes three cards. Example: `842.K94.Q843.J52` (three
hearts) now passes `(1♠) - (1NT) 2♥ (2♠)` and still bids `3♥` over
`(1♠) 2♥ (2♠)`; `842.K943.Q84.J52` (four hearts) bids `3♥` in both. CLI:
`bba-gen --ns-overcall-raise-over-rebid <CARDS>` (`0` = never); test:
`overcall_raise_over_raise_bids_three_on_length`.

The opener's-rebid form was kept that morning because it was not negative on
plain DD. At the seventeenth anchor (`1a11529b`), all sixteen listed worst
boards in the paired window for the change were this raise, and six of them
(two at both, four at none) were the opener's-rebid form, ending in a doubled
`4♥` or a doubled three-level minor; the maintainer approved narrowing that
form the same day. Pricing needed no new run and was read off A/B
`overcall-raise-over-raise` (pair `s3 - base`, ladder vs BBA, 819,200 boards a
cell, four cells, seed 1797931467981456265): a narrowed arm bids the removed
boards as `base` and every other board as `s3`, so its delta against the
shipped `Some(3)` is minus the removed boards' sum, with half-widths from the
sum of squares over all boards. This split classifies the `s3 - base` divergent
boards at the first divergent call by whether RHO is the opener and by
advancer's length, so its counts differ a little from the read's table (which
split `s4 - base` and `s3 - s4`). Opener's-rebid boards of `s3 - base`
(IMPs/board for the raise, i.e. what dropping them gives up):

| Length | Cell | Boards | Plain | PD |
| --- | --- | ---: | ---: | ---: |
| 3 cards | none | 326 | -0.00004 +-0.00023 | -0.00042 +-0.00028 |
| 3 cards | ns | 221 | +0.00005 +-0.00021 | -0.00016 +-0.00025 |
| 3 cards | ew | 334 | +0.00001 +-0.00030 | -0.00039 +-0.00036 |
| 3 cards | both | 224 | +0.00010 +-0.00026 | -0.00014 +-0.00030 |
| 4+ cards | none | 209 | +0.00022 +-0.00018 | +0.00014 +-0.00019 |
| 4+ cards | ns | 125 | +0.00012 +-0.00014 | +0.00004 +-0.00017 |
| 4+ cards | ew | 210 | +0.00029 +-0.00022 | +0.00021 +-0.00025 |
| 4+ cards | both | 125 | +0.00014 +-0.00018 | +0.00006 +-0.00020 |

Pooled over cells, the opener's-rebid raise is +101 / -903 IMPs (plain / PD)
over 1,105 three-card boards and +631 / +371 over 669 four-or-more-card boards.
For scale, responder's raise on the same split is +4,418 / +3,180 over 4,573
three-card boards and +6,234 / +6,076 over 3,550 four-or-more-card boards.
Candidate narrowings against the shipped `Some(3)` (IMPs/board; `Some(4)` drops
the three-card raise only, `None` drops the whole form):

| Arm | Cell | Plain | PD |
| --- | --- | ---: | ---: |
| `Some(4)` | none | +0.00004 +-0.00023 | +0.00042 +-0.00028 |
| `Some(4)` | ns | -0.00005 +-0.00021 | +0.00016 +-0.00025 |
| `Some(4)` | ew | -0.00001 +-0.00030 | +0.00039 +-0.00036 |
| `Some(4)` | both | -0.00010 +-0.00026 | +0.00014 +-0.00030 |
| `None` | none | -0.00018 +-0.00029 | +0.00028 +-0.00034 |
| `None` | ns | -0.00017 +-0.00026 | +0.00012 +-0.00031 |
| `None` | ew | -0.00031 +-0.00038 | +0.00018 +-0.00044 |
| `None` | both | -0.00024 +-0.00031 | +0.00007 +-0.00037 |

Verdict: `Some(4)` is non-inferior on plain DD in all four cells (worst lower
bound -0.0004, well above -delta = -0.002) and no win; PD gains in every cell
(a win at none and ew by its interval, non-inferior at ns and both). It ships
as a non-inferior change with the PD guard improved, plain gain not
established, a recorded trade-off. The approval was worded as dropping the
whole form; `None` is also non-inferior but gives up the four-card raise, which
is positive on plain in every cell, so `Some(4)` was authored as the default,
and jdh8 confirmed it the same evening; `None` stays one setting away.

The ladder arms (`american_instinct()`, `strawberry_instinct()`) move by
design; `american()` should not. Identity run `smoke-raise-over-rebid`
(`scripts/smoke-identity.sh`, arm `default`, 400,000 boards, seed 1, control
`8f401f23`) read IDENTICAL on 2026-12-24: `american()` does not move. The next
anchor carries the change.

## The raise over RHO's cue-bid: traced and authored (2026-12-23)

When they open, partner overcalls a suit directly at the one or two level,
and RHO bids the same suit one level higher (a cue-bid, their raise of
opener, e.g. `(1♥) 1♠ (2♠) ?`, `(1♠) 2♥ (3♥) ?`), every raise rule of the
ladder asks that they have not bid the suit, so the ladder passes whatever
it holds. Picked off the seventeenth worklist, authored, and queued after
jdh8 asked for more queued work (2026-12-23).

### Anchor trace (`1a11529b`)

Snapshot `ab-results/anchor/2026-12-23-d19fad2b` (the seventeenth anchor,
`1a11529b`; the directory carries the unsigned twin `d19fad2b`), 204,800
boards a cell in cells none and both (409,600 in all), is read in net minus
ladder IMPs (plain / PD) on contract-divergent boards charged to the first
divergent call. Where the net makes the cheapest raise (three over a
one-level overcall, four over a two-level one) and the ladder passes: 196
boards, +588 / +403.

- Four cards: 128 boards, +341 / +231.
- Five or more cards: 62 boards, +179 / +109.
- Three cards: 6 boards, +68 / +63.
- By overcall level: over a one-level overcall 118 boards, +325 / +217; over
  a two-level one 78 boards, +263 / +186.
- Not authored: partner's fourth-seat overcall cue-bid by opener
  (`(1♥) - (1NT) 2♠ (3♠)`), 10 boards, -6 / -5.
- Not authored: the jump to `4♠` over the two-level cue, 34 boards,
  +132 / +129 (priced against passing, not against `3♠`).
- Also seen, not authored: the net doubles the cue where the ladder passes
  on 31 boards, +107 / +104.

### Knob authored

Added to `InstinctProfile`:
`decision.instinct.overcall_raise_over_cue: Option<u8>`, default `None` and
byte-identical while off. `Some(n)` bids the suit at the cheapest level on
`n` cards of it, whatever the points, when the auction is
`P* (opening) overcall (cue)`: any opening of theirs, partner's direct one-
or two-level suit overcall, and RHO's bid of the same suit one level higher.
Two rules (three and four of the suit), weight 118, the same as the other
known-fit raises. Example: `K943.842.Q84.852` passes `(1♥) 1♠ (2♠)` on the
ladder and bids `3♠` under `Some(4)`; `842.K943.Q84.852` bids `4♥` over
`(1♠) 2♥ (3♥)`. It is a ladder rule with no reading change, so the net arm
(`american()`) never runs it and cannot move.

- CLI: `bba-gen --ns-overcall-raise-over-cue <CARDS>`.
- Test: `overcall_raise_over_cue_bids_the_cheapest_raise`.

### A/B `overcall-raise-over-cue` (queued 2026-12-23)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-overcall-raise-over-cue.sh` (results in
`ab-results/overcall-raise-over-cue`); the read is the next subsection. Ladder vs BBA (`--our-floor american-instinct` on every arm), one
fresh seed, 1,638,400 boards per arm per cell, four cells (none, ns, ew,
both), arms `base` and `c4` (`Some(4)`). Plain DD is the verdict and PD the
guard, delta 0.002 IMPs/board, a scorer's verdict is its worst cell; against
BBA a PD loss is recorded and is no veto.

Upper-bound prediction from the trace (the net picks its hands and plays its
own continuations; the knob acts on every hand of the class): `c4`
+0.0014 / +0.0010 IMPs/board, fired above the net's 0.05% of boards; plain
half-width about 0.0003.

Pre-registered decision rule (in the runner's header, agent's proposal; jdh8
may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- `c4` wins plain 4/4: `Some(4)` is proposed.
- `c4` wins plain in some cells and is plain non-inferior in the rest: stays
  `None`, and the split the cells suggest (vulnerability, overcall level,
  five cards) is offered as a follow-up on a fresh seed.
- Otherwise: stays `None`, a recorded opt-in; a plain loss in any cell owes
  a trace of the worst boards by class first.

### Read (2026-12-24): a plain loss in three cells; the knob stays `None`

**Setup.** Pueue 24 `overcall-raise-over-cue`, queue snapshot `14cd95d2` (the
unsigned twin of the authoring commit `cd442cda`), runner
`scripts/ab-overcall-raise-over-cue.sh`, `SEED_BASE=1798036812396188605`.
Ladder (`american_instinct()`) vs BBA, 1,638,400 boards per arm per cell, four
cells, 3.1 hours. Arms: `base` (knob `None`: advancer passes over the cue-bid)
and `c4` (`overcall_raise_over_cue = Some(4)`).

**Read-first check.** Did not fully hold. Of 6,627 divergent boards, 6,533 part
where `c4` makes the cheapest raise and `base` passes at advancer's first turn
after `P* (opening) overcall (cue)`. On the other 94, `base` was not passing:
it bid a new suit (or, rarely, another call) and the raise rule outranked it,
e.g. `3♣` became `3♠` (21 boards), `3♦` became `4♣` (20), `3♦` became `3♠`
(14), `3♥` became `3♠` (12), `3♠` became `4♦` (12). Those 94 are +146 / +138
IMPs (plain / PD) and are excluded from the breakdowns.

**Results.** IMPs/board with 95% half-widths (`+-`); tool verdicts at delta 0.002.

| Cell | Fired | Plain | PD | IMPs (plain / PD) | Verdicts (plain / PD) |
| --- | ---: | ---: | ---: | ---: | --- |
| none | 1,667 | -0.0006 +-0.0004 | -0.0011 +-0.0004 | -1,057 / -1,779 | loss / loss |
| ns | 1,655 | -0.0020 +-0.0004 | -0.0027 +-0.0004 | -3,331 / -4,391 | loss / loss |
| ew | 1,673 | -0.0000 +-0.0004 | -0.0005 +-0.0004 | -6 / -768 | non-inferior / loss |
| both | 1,632 | -0.0017 +-0.0004 | -0.0022 +-0.0005 | -2,731 / -3,684 | loss / loss |

Total: -7,125 / -10,622 IMPs on 6,627 fired boards. The prediction (upper bound
+0.0014 / +0.0010) was wrong in sign; fired was 0.10% of boards, twice the
net's 0.05%.

**Breakdown.** Four cells pooled on the 6,533 boards. By level of the raise and
advancer's length (IMPs/board over the pooled 6,553,600 boards):

| Raise level and length | Boards | IMPs (plain / PD) | Plain | PD |
| --- | ---: | ---: | ---: | ---: |
| Three level (over one-level overcall), 4 cards | 1,282 | +997 / +416 | +0.00015 +-0.00009 | +0.00006 +-0.00009 |
| Three level, 5+ cards | 180 | +301 / +313 | +0.00005 +-0.00003 | +0.00005 +-0.00003 |
| Four level (over two-level overcall), 4 cards | 4,439 | -8,949 / -11,524 | -0.00137 +-0.00017 | -0.00176 +-0.00017 |
| Four level, 5+ cards | 632 | +380 / +35 | +0.00006 +-0.00006 | +0.00001 +-0.00006 |

Three-level raise by cell (all lengths; IMPs/board over 1,638,400):

| Cell | Fired | Plain | PD |
| --- | ---: | ---: | ---: |
| none | 357 | +0.00019 +-0.00016 | +0.00015 +-0.00017 |
| ns | 367 | +0.00001 +-0.00018 | -0.00015 +-0.00019 |
| ew | 370 | +0.00041 +-0.00020 | +0.00036 +-0.00021 |
| both | 368 | +0.00019 +-0.00021 | +0.00008 +-0.00021 |

Four-level raise on four cards by cell (IMPs/board over 1,638,400):

| Cell | Fired | Plain | PD |
| --- | ---: | ---: | ---: |
| none | 1,122 | -0.00095 +-0.00030 | -0.00129 +-0.00030 |
| ns | 1,110 | -0.00209 +-0.00035 | -0.00250 +-0.00035 |
| ew | 1,117 | -0.00054 +-0.00034 | -0.00094 +-0.00035 |
| both | 1,090 | -0.00188 +-0.00037 | -0.00230 +-0.00038 |

Four-level raise on five or more cards by cell (plain): none +0.00008 +-0.00011
(165 boards), ns +0.00003 +-0.00012 (154), ew +0.00011 +-0.00013 (162), both
+0.00001 +-0.00013 (151).

By advancer's HCP (6,533 boards):

| Advancer HCP | Boards | IMPs (plain / PD) |
| --- | ---: | ---: |
| 0-3 | 1,304 | -2,218 / -1,941 |
| 4-5 | 1,508 | -2,162 / -3,155 |
| 6-7 | 2,089 | -3,221 / -4,529 |
| 8-9 | 1,228 | +13 / -1,162 |
| 10+ | 404 | +317 / +27 |

By strain and level (6,533 boards):

| Strain and level | Boards | IMPs (plain / PD) |
| --- | ---: | ---: |
| Four of a major | 3,022 | -6,910 / -6,918 |
| Four of a minor | 2,049 | -1,659 / -4,571 |
| Three of a major | 1,382 | +1,098 / +543 |
| Three of a minor | 80 | +200 / +186 |

By how the `c4` auction ended (6,533 boards):

| `c4` auction ending | Boards | IMPs (plain / PD) |
| --- | ---: | ---: |
| Our raise doubled | 2,868 | -7,485 / -11,247 |
| Their game undoubled | 1,700 | +1,202 / +1,567 |
| Their game doubled by us | 718 | -1,240 / +887 |
| Their slam | 318 | -154 / +9 |
| Our raise undoubled | 289 | +76 / -1,320 |
| We bid higher and were doubled | 265 | -252 / -466 |
| Their partscore | 213 | +265 / +168 |
| We bid higher undoubled | 158 | +357 / -358 |
| Their partscore doubled | 4 | -40 / 0 |

**Mechanism.** On the four-card four-level raise (4,439 boards), the loss is
the raise played doubled where `base` left them in a contract below game or in
`3NT`:

| `c4` outcome vs `base` contract (4-card 4-level) | Boards | IMPs (plain / PD) |
| --- | ---: | ---: |
| Raise doubled, `base` in their partscore (three-level or four of a minor) | 996 | -4,795 / -6,003 |
| Raise doubled, `base` in their `3NT` | 469 | -3,261 / -3,513 |
| Raise doubled, `base` in suit game or higher | 1,048 | -99 / -1,737 |
| We go on to double their game after raising | 469 | -1,427 / +124 |

Where `base` let them play a suit game or higher, the doubled raise is a plain
wash (the sacrifice breaks even). The trace's net raised on hands it picked and
its 78 two-level boards were +263 / +186 IMPs; the knob raises every four-card
hand and BBA doubles. The cue-bid over a two-level overcall is at the three
level, so BBA has often not committed to game; the four-level raise then goes
for a penalty against a partscore.

**Verdict.** By the pre-registered rule (third branch), the knob stays `None`,
a recorded opt-in; the owed trace of the loss by class is the breakdown above.
`Some(4)` as authored is a plain loss at none, ns and both. No decision for
jdh8.

**Follow-up.** Post hoc, so it needs a fresh seed: the split by level. The
three-level raise over a one-level overcall on four or more cards is plain
positive pooled (+0.00020 +-0.00009, PD +0.00011 +-0.00010), a win by its
interval at none and ew, and inside its interval at ns and both. The four-level
raise on five or more cards is flat to positive (+0.00006 +-0.00006). The knob
takes one count for both levels, so the narrowed form needs a second knob for
the four-level raise.

### The raise narrowed by level: authored and queued (2026-12-24)

The read above split the loss by level after seeing the numbers. The four-card
raise to four over a two-level overcall lost (4,439 boards, -8,949 / -11,524
plain / PD IMPs); the three-level raise over a one-level overcall gained (1,462
boards, +1,298 / +729); the four-level raise on five or more was 632 boards,
+380 / +35. A post hoc split needs a fresh seed.

New knob `decision.instinct.overcall_raise_over_cue_four: Option<u8>`, default
`Some(5)`, is inert while `overcall_raise_over_cue` is `None` (default ladder
byte-identical). It is the count for four of the suit over a two-level
overcall; `overcall_raise_over_cue` keeps three of the suit over a one-level
overcall. `None` never raises to four on this rule; `Some(4)` with the parent
at `Some(4)` restores the first A/B's form. `overcall_raise_over_cue = Some(4)`
alone now means four cards at the three level and five at the four (was four at
both). CLI: `bba-gen --ns-overcall-raise-over-cue-four <CARDS>` (`0` = never).
Test: `overcall_raise_over_cue_bids_the_cheapest_raise` (extended).

Discrepancy found while writing the test (flagged for jdh8): the sentence above
that the ladder "passes whatever it holds" over the cue-bid is too strong. On
the default ladder a weak hand with five cards already bids game over the
two-level cue via an older rule: `84.K9432.Q84.852` (5 HCP) and
`84.98432.984.852` (0 HCP) both bid `4♥` over `(1♠) 2♥ (3♥)` with every knob
default, while `K4.Q9432.Q84.K52` (10 HCP) passes. So the read's five-or-more
boards are the stronger five-card hands only, and `Some(5)` adds those. The
earlier wording is left as written; this paragraph is the correction.

A/B `overcall-raise-over-cue-three` is queued through `scripts/queue-ab.sh`,
runner `scripts/ab-overcall-raise-over-cue-three.sh`, results in
`ab-results/overcall-raise-over-cue-three`, read 2026-12-24 (below). Ladder vs
BBA (`--our-floor american-instinct` on both arms), one fresh seed, 1,638,400
boards per arm per cell, four cells, arms `base` and `c45`
(`--ns-overcall-raise-over-cue 4`, four-level count at its default five). No
third arm: the four-level diff boards price `Some(5)` against `None` directly.

Prediction, regressed toward zero because the split was post hoc: `c45` about
+0.0002 plain / +0.0001 PD IMPs/board, about 500 fired boards a cell, plain
half-width about +-0.0002. A win in every cell is not expected at this size.

Pre-registered decision rule (runner's header; agent's proposal, jdh8 may
replace it before the read; delta 0.002, plain DD verdict, PD guard, worst cell
decides; a flip is jdh8's and owes `scripts/smoke-identity.sh` with `default`):

- `c45` wins plain 4/4: `Some(4)` is proposed.
- `c45` is plain non-inferior 4/4 and, pooled by cell with the first run's same
  split (two seeds, 3,276,800 boards a cell), wins plain in every cell:
  `Some(4)` is offered as a recorded trade-off with both runs side by side.
- Otherwise the knob stays `None` and the lane closes; a plain loss in any cell
  owes a trace of the worst boards by class first.

### Read (2026-12-24): `c45` wins plain in three cells, flat at ns; the knob stays `None`

**Setup.** pueue 28 `overcall-raise-over-cue-three`, runner
`scripts/ab-overcall-raise-over-cue-three.sh`, queue snapshot `718d9ea1`
(the unsigned twin of the authoring commit `d790c6ef`),
`SEED_BASE=1798095704710122724`. Ladder (`american_instinct()`) vs BBA,
1,638,400 boards per arm per cell, four cells, 3.2 hours. Arms: `base`
(`overcall_raise_over_cue = None`) and `c45` (`Some(4)`, with
`overcall_raise_over_cue_four` at its default `Some(5)`). Numbers are
`c45 - base`, plain DD / perfect defense (PD).

**Read-first check.** Held but for 26 boards. Of 2,029 divergent boards,
2,003 part where `c45` makes the cheapest raise and `base` passes at
advancer's first turn after `P* (opening) overcall (cue)`. On the other 26,
`base` bid a new suit and the raise outranked it (`3♣` became `3♠` 18,
`3♦` became `3♠` 4, `3♣` became `3♥` 4); they sum to -23 / -20 IMPs and are
left out of the breakdowns. 503 to 514 fired a cell against about 500
predicted.

**Results.** IMPs/board +- 95% half-width; tool verdicts at delta 0.002.

| Cell | Fired | Plain | PD | IMPs (plain / PD) | Verdicts (plain / PD) |
| --- | ---: | ---: | ---: | ---: | --- |
| none | 503 | +0.00034 +-0.00019 | +0.00025 +-0.00019 | +554 / +402 | win / win |
| ns | 506 | +0.00006 +-0.00020 | -0.00017 +-0.00020 | +101 / -277 | non-inferior / non-inferior |
| ew | 514 | +0.00055 +-0.00023 | +0.00045 +-0.00024 | +899 / +737 | win / win |
| both | 506 | +0.00024 +-0.00023 | +0.00004 +-0.00024 | +385 / +72 | win / non-inferior |

Total +1,939 / +934 IMPs on 2,029 boards; clustered by deal (548 deals; the
cells share the seed): +1,939 +-1,323 plain, +934 +-1,338 PD. The prediction
(+0.0002 / +0.0001, no 4/4 win expected) held.

**Pooled with the first run.** The rule's second branch. The first run's same
split is its three-level raises plus its four-level raises on five or more
cards, from `ab-results/overcall-raise-over-cue/diff.c4.vs.base.*.jsonl`,
seed `1798036812396188605`. Pooled IMPs/board over 3,276,800 boards a cell.

| Cell | First run boards | First run IMPs (plain / PD) | Pooled plain | Pooled PD |
| --- | ---: | ---: | ---: | ---: |
| none | 522 | +442 / +295 | +0.00030 +-0.00014 | +0.00021 +-0.00014 |
| ns | 521 | +65 / -311 | +0.00005 +-0.00015 | -0.00018 +-0.00015 |
| ew | 532 | +853 / +735 | +0.00054 +-0.00017 | +0.00045 +-0.00017 |
| both | 519 | +318 / +45 | +0.00022 +-0.00017 | +0.00004 +-0.00017 |

The two seeds agree cell by cell: ew is the largest, ns is flat on both, and
the pooled ns PD interval lies below 0.

**Breakdown.** Four cells pooled, the 2,003 boards; IMPs plain / PD; plain
95% half-width by board in IMPs.

| Raise | Boards | IMPs (plain / PD) | Plain +- |
| --- | ---: | ---: | ---: |
| Three level (over a one-level overcall), all | 1,333 | +1,753 / +1,221 | 581 |
| Three level, 4 cards | 1,179 | +1,455 / +961 | 548 |
| Three level, 5 cards | 150 | +292 / +280 | 192 |
| Three level, 6+ cards | 4 | +6 / -20 | 8 |
| Four level (over a two-level overcall), all | 670 | +209 / -267 | 388 |
| Four level, 5 cards | 631 | +162 / -321 | 373 |
| Four level, 6+ cards | 39 | +47 / +54 | 107 |

The four-level boards price `overcall_raise_over_cue_four = Some(5)` against
`None`: flat plain, PD negative but inside its noise.

- Level by cell (boards, plain / PD): three level: none 325 (+426 / +349),
  ns 336 (+125 / -103), ew 333 (+768 / +699), both 339 (+434 / +276). Four
  level: none 172 (+126 / +52), ns 164 (-23 / -173), ew 174 (+138 / +40),
  both 160 (-32 / -186).
- By advancer's HCP: three level 0-5: 720 (+421 / +260); 6-9: 613
  (+1,332 / +961). Four level 6-9: 601 (-25 / -491); 10-12: 69 (+234 / +224).
  (No three-level board above 9 HCP, no four-level board under 6: the weaker
  five-card hands already bid game on an older rule.)
- By suit: three level major 1,281 (+1,637 / +1,093), minor 52 (+116 / +128);
  four level major 405 (+66 / +201), minor 265 (+143 / -468).
- How `c45`'s auction ended, three level: they play a game or higher 830
  (+1,162 / +1,553), of which doubled 115; we play our suit at the three
  level 131 (+230 / -81), of which doubled 100; we play it at the four level
  372 (+361 / -251), of which doubled 271. Four level: they play a game or
  higher 330 (-102 / +316), of which doubled 143 (-294 / +106); we play four
  of our suit 340 (+311 / -583), of which doubled 289.

**Verdict.** Third branch of the pre-registered rule. `c45` is plain
non-inferior 4/4 and wins plain at none, ew, and both, but not 4/4 (ns
+0.00006 +-0.00020), and pooled with the first run ns still does not win
(+0.00005 +-0.00015). The knob stays `None` and by the rule the lane closes.
No cell loses plain, so no trace is owed. This is the rule as the agent
pre-registered it; jdh8 may overrule it, since the sum over the four cells
is plain-positive on both seeds.

**What is owed.** Nothing by the rule. Post hoc and not authored, for jdh8
if the lane is reopened: (a) the three-level raise alone
(`overcall_raise_over_cue = Some(4)` with
`overcall_raise_over_cue_four = None`, already expressible, CLI
`--ns-overcall-raise-over-cue-four 0`) carries the whole gain,
+1,753 / +1,221 on 1,333 boards, and the four-level raise adds nothing
measurable; (b) ns (we are vulnerable, they are not) is flat on both seeds
at both levels, so a form that stands down at that vulnerability would be
the next cut. Either needs a fresh seed.

**Decided 2026-12-25.** jdh8 let the pre-registered rule stand ("Decisions as
recommended"): `overcall_raise_over_cue` stays `None` and the lane is closed.
The knob and `overcall_raise_over_cue_four` remain as opt-in knobs. The two
post hoc cuts (the three-level raise alone; standing down when only we are
vulnerable) are recorded, not authored and not queued; reopening either needs
a fresh seed.

## The raise over their raised weak two: traced and authored (2026-12-23)

When they open a weak two, partner overcalls at the two level, and RHO
raises the opening to three (`(2♦) 2♠ (3♦) ?`), the ladder still asks 10
points. `overcall_raise_over_raise` (default 3) makes this raise a level
lower, over a one-level opening. Picked off the seventeenth worklist,
authored, and queued after jdh8 asked for more queued work (2026-12-23).

### Anchor trace (`1a11529b`)

Snapshot `ab-results/anchor/2026-12-23-d19fad2b` (the seventeenth anchor,
`1a11529b`; the directory carries the unsigned twin `d19fad2b`), 204,800
boards a cell in cells none and both (409,600 in all), is read in net minus
ladder IMPs (plain / PD) on contract-divergent boards charged to the first
divergent call. Where the net bids three of partner's suit and the ladder
passes: 119 boards, +381 / +207 (none 89, +247 / +138; both 30, +134 / +69).
All are on under 10 HCP.

- Three cards: 67 boards, +253 / +169.
- Four cards: 50 boards, +126 / +44.
- Five cards: 2 boards.
- By auction: `(2♦) 2♠ (3♦)` 48 boards, +146 / +88; `(2♥) 2♠ (3♥)` 35,
  +149 / +89; `(2♦) 2♥ (3♦)` 35, +85 / +29.
- Not authored: the same raise a level higher over a three-level overcall,
  `(2♥) 3♣ (3♥) 4♣` (138 boards, +193 / -155, a PD loss).

### Knob authored

Added to `InstinctProfile`:
`decision.instinct.overcall_raise_over_weak_two_raise: Option<u8>`, default
`None` and byte-identical while off. `Some(n)` bids three of partner's suit
on `n` cards, whatever the points, when the auction is
`P* (2♦ / 2♥ / 2♠) 2y (three of their suit)`. Their `2♣` is not a weak two
and is left alone. Rule weight 118. Example: `K94.Q843.84.J852` passes
`(2♦) 2♠ (3♦)` on the ladder and bids `3♠` under `Some(3)`. It is a ladder
rule with no reading change, so the net arm (`american()`) never runs it and
cannot move.

- CLI: `bba-gen --ns-overcall-raise-over-weak-two-raise <CARDS>`.
- Test: `overcall_raise_over_weak_two_raise_bids_three_on_length`.

### A/B `overcall-raise-over-weak-two-raise` (queued 2026-12-23)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-overcall-raise-over-weak-two-raise.sh` (results in
`ab-results/overcall-raise-over-weak-two-raise`); the verdict is owed and is
read with `/pueue`. Ladder vs BBA (`--our-floor american-instinct` on every
arm), one fresh seed, 1,638,400 boards per arm per cell, four cells (none,
ns, ew, both), arms `base`, `s4` (`Some(4)`), and `s3` (`Some(3)`), with the
step `s3 - s4` read as the three-card raises. Plain DD is the verdict and PD
the guard, delta 0.002 IMPs/board, a scorer's verdict is its worst cell;
against BBA a PD loss is recorded and is no veto.

Upper-bound prediction from the trace (the net picks its hands and plays its
own continuations; the knob acts on every hand of the class): `s4`
+0.0003 / +0.0001 IMPs/board, step `s3 - s4` +0.0006 / +0.0004; `s3` fires
above the net's 0.03% of boards; plain half-width about 0.0002.

Pre-registered decision rule (in the runner's header, agent's proposal; jdh8
may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- `s3` wins plain 4/4 and the step `s3 - s4` loses plain in no cell:
  `Some(3)` is proposed.
- Otherwise, `s4` wins plain 4/4: `Some(4)` is proposed.
- A win only where we are vulnerable or only where we are not: a
  vulnerability split is offered as a follow-up and the knob stays `None`.
- Otherwise: stays `None`, a recorded opt-in; a plain loss in any cell owes
  a trace of the worst boards by class first.

### Read (2026-12-24): `s4` wins plain 4/4; `Some(4)` is proposed

**Setup.** Pueue 25 `overcall-raise-over-weak-two-raise`, queue snapshot
`14cd95d2` (the unsigned twin of authoring commit `cd442cda`), runner
`scripts/ab-overcall-raise-over-weak-two-raise.sh`,
`SEED_BASE=1798048216001026349`. Ladder (`american_instinct()`) vs BBA;
1,638,400 boards per arm per cell across four cells; 4.9 hours. Arms: `base`
(knob `None`), `s4` (`overcall_raise_over_weak_two_raise = Some(4)`), `s3`
(`Some(3)`). The step `s3 - s4` is the three-card raises.

**Read-first check.** Held. All 952 (`s4`) and 2,463 (`s3`) divergent boards
part where the arm bids three of partner's suit and `base` passes, at
advancer's first turn after `P* (2x) 2y (3x)`; `base` never made another call
there.

**Results.** IMPs/board with 95% half-widths; tool verdicts at delta 0.002.
Pairs written `a / b` are plain DD / perfect-defense (PD).

| Pair | Cell | Fired | Plain | PD | IMPs (plain / PD) | Verdicts (plain / PD) |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| s4 - base | none | 336 | +0.0005 +-0.0001 | +0.0002 +-0.0001 | +823 / +304 | win / win |
| s4 - base | ns | 141 | +0.0002 +-0.0001 | -0.0001 +-0.0001 | +314 / -84 | win / non-inferior |
| s4 - base | ew | 320 | +0.0004 +-0.0001 | +0.0001 +-0.0002 | +659 / +217 | win / non-inferior |
| s4 - base | both | 155 | +0.0001 +-0.0001 | -0.0002 +-0.0001 | +206 / -286 | win / loss |
| s3 - base | none | 832 | +0.0008 +-0.0002 | -0.0002 +-0.0002 | +1,253 / -303 | win / non-inferior |
| s3 - base | ns | 401 | +0.0002 +-0.0002 | -0.0006 +-0.0002 | +257 / -1,044 | non-inferior / loss |
| s3 - base | ew | 820 | +0.0007 +-0.0002 | -0.0001 +-0.0003 | +1,098 / -224 | win / non-inferior |
| s3 - base | both | 410 | +0.0001 +-0.0002 | -0.0007 +-0.0002 | +190 / -1,125 | non-inferior / loss |
| s3 - s4 | none | 496 | +0.0003 +-0.0002 | -0.0004 +-0.0002 | +430 / -607 | win / loss |
| s3 - s4 | ns | 260 | -0.0000 +-0.0001 | -0.0006 +-0.0002 | -57 / -960 | non-inferior / loss |
| s3 - s4 | ew | 500 | +0.0003 +-0.0002 | -0.0003 +-0.0002 | +439 / -441 | win / loss |
| s3 - s4 | both | 255 | -0.0000 +-0.0001 | -0.0005 +-0.0002 | -16 / -839 | non-inferior / loss |

Pooled over four cells (6,553,600 boards):

| Pair | Fired | Plain | PD | IMPs (plain / PD) |
| --- | ---: | ---: | ---: | ---: |
| s4 - base | 952 | +0.00031 +-0.00006 | +0.00002 +-0.00007 | +2,002 / +151 |
| s3 - base | 2,463 | +0.00043 +-0.00010 | -0.00041 +-0.00012 | +2,798 / -2,696 |
| s3 - s4 | 1,511 | +0.00012 +-0.00008 | -0.00043 +-0.00009 | +796 / -2,847 |

Against the upper-bound prediction (`s4` +0.0003 / +0.0001; step +0.0006 /
+0.0004), `s4` met it on plain; the step came in at a fifth of it on plain and
with the opposite sign on PD. `s3` fired on 0.02% to 0.05% of boards a cell,
against the net's 0.03%.

**Breakdown.** Four cells pooled; IMPs are plain / PD.

`s4 - base` (952 boards):

- Not vulnerable (none, ew): 656 boards, +1,482 / +521 (+0.00045 +-0.00010 /
  +0.00016 +-0.00010 over 3,276,800).
- Vulnerable (ns, both): 296 boards, +520 / -370 (+0.00016 +-0.00008 /
  -0.00011 +-0.00009).

| Slice | Bucket | Boards | IMPs (plain / PD) |
| --- | --- | ---: | ---: |
| Length | Four cards | 852 | +1,780 / +89 |
| Length | Five cards | 100 | +222 / +62 |
| HCP | 0-4 | 125 | -77 / -419 |
| HCP | 5-6 | 269 | +328 / -194 |
| HCP | 7-8 | 406 | +1,336 / +567 |
| HCP | 9+ | 152 | +415 / +197 |
| Auction | `(2♥) 2♠ (3♥)` | 407 | +1,084 / +96 |
| Auction | `(2♦) 2♠ (3♦)` | 308 | +402 / -131 |
| Auction | `(2♦) 2♥ (3♦)` | 237 | +516 / +186 |
| Ending | Three of suit undoubled | 80 | +221 / +35 |
| Ending | Three of suit doubled | 3 | -10 / -19 |
| Ending | Ours higher undoubled | 472 | +1,217 / -555 |
| Ending | Ours higher doubled | 100 | -16 / -148 |
| Ending | Their partscore | 131 | +216 / +302 |
| Ending | Their game undoubled | 59 | +33 / +118 |
| Ending | Their game doubled | 107 | +341 / +418 |

The raise is rarely the final contract (83 of 952). On 572 boards we play
higher, mostly partner's game, which is the plain gain and the PD cost; when
they bid on, both scorers gain.

Step `s3 - s4` (three-card raises, 1,511 boards):

- Not vulnerable: 996 boards, +869 / -1,048 (+0.00027 +-0.00012 /
  -0.00032 +-0.00014).
- Vulnerable: 515 boards, -73 / -1,799 (-0.00002 +-0.00010 /
  -0.00055 +-0.00013).

| Slice | Bucket | Boards | IMPs (plain / PD) |
| --- | --- | ---: | ---: |
| HCP | 0-4 | 160 | -401 / -812 |
| HCP | 5-6 | 399 | -222 / -1,291 |
| HCP | 7-8 | 679 | +756 / -970 |
| HCP | 9+ | 273 | +663 / +226 |
| Auction | `(2♥) 2♠ (3♥)` | 678 | +387 / -1,425 |
| Auction | `(2♦) 2♠ (3♦)` | 417 | +93 / -840 |
| Auction | `(2♦) 2♥ (3♦)` | 416 | +316 / -582 |
| Ending | Three of suit undoubled | 210 | +151 / -654 |
| Ending | Three of suit doubled | 4 | -29 / -29 |
| Ending | Ours higher undoubled | 674 | +615 / -2,402 |
| Ending | Ours higher doubled | 197 | -908 / -1,059 |
| Ending | Their partscore | 170 | +294 / +469 |
| Ending | Their game undoubled | 109 | -240 / -148 |
| Ending | Their game doubled | 147 | +913 / +976 |

The three-card raise's plain gain is all at 7 HCP or more (952 boards, +1,419 /
-744); under 7 HCP it loses on both scorers (559 boards, -623 / -2,103). This
HCP split is post hoc.

**Verdict.** Pre-registered rule, second branch. `s3` does not win plain 4/4
(non-inferior at ns and both), so the first branch fails; `s4` wins plain 4/4,
so `Some(4)` is proposed to jdh8. PD for `s4`: win at none, non-inferior at ns
and ew, loss at both (-0.0002 +-0.0001); against BBA a PD loss is recorded and
is no veto. The flip is jdh8's and owes `scripts/smoke-identity.sh` with
`default` (a ladder rule with no reading change, so `american()` should not
move). Recorded, not authored: a three-card raise limited to 7 HCP or more and
to not vulnerable is a post hoc form (not vulnerable at 7+ HCP: 644 boards,
+1,067 / -106), owed a fresh seed if wanted.

## The raise over their raised weak two, flipped 2026-12-24

On 2026-12-24 jdh8 set `decision.instinct.overcall_raise_over_weak_two_raise`
to `Some(4)` (was `None`; `None` restores the old behavior, and in `bba-gen`,
`--ns-overcall-raise-over-weak-two-raise 0` turns it off). After
`P* (2♦ / 2♥ / 2♠) 2y (three of their suit)`, advancer bids three of partner's
suit on four cards of it whatever the points: `K943.Q84.84.J852` bids `3♠`
after `(2♦) 2♠ (3♦)`, while with three spades (`K94.Q843.84.J852`) it still
passes.

Measured on `american_instinct()` against BBA (1,638,400 boards a cell, four
cells) in A/B `overcall-raise-over-weak-two-raise`, `s4` passed under the
pre-registered rule's second branch: plain +0.0005 +-0.0001 / +0.0002 +-0.0001
/ +0.0004 +-0.0001 / +0.0001 +-0.0001 at none / ns / ew / both (win 4/4), PD
+0.0002 +-0.0001 / -0.0001 +-0.0001 / +0.0001 +-0.0002 / -0.0002 +-0.0001 (win
at none, non-inferior at ns and ew, loss at both); +2,002 / +151 IMPs (plain /
PD) on 952 boards. Recorded trade-off: the PD loss at both, no veto against
BBA. Three cards (`Some(3)`) won plain only where we are not vulnerable and
lost PD where we are; a three-card raise on 7 HCP or more is a recorded post
hoc follow-up, not authored.

The ladder arms (`american_instinct()`, `strawberry_instinct()`) move by
design; `american()` is expected not to move (a ladder rule with no reading
change). Identity run `smoke-preempt-flips` (`scripts/smoke-identity.sh
1ab2ef51 ab-results/smoke-preempt-flips 400000 default`, seed 1, both
2026-12-24 flips on together; pueue 30, read 2026-12-24) reported MOVED on
168 of 400,000 auctions, none of them in this auction: all 168 part at the
advancer's first call over the net's own double of `P* (2x) - -`, the
give-back of the other flip (`balancing_double_over_weak_two`; see
[balancing-double.md](balancing-double.md)). This flip did not move
`american()` and owes no pair.

## The raise to four over RHO's four-level bid: traced and authored (2026-12-24)

When they open, partner bids a major below the four level as our side's only
action, RHO bids a suit at the four level, and four of partner's major is
still open (`(1♥) 1♠ (4♥) ?`, `(1♦) 2♥ (4♦) ?`), the ladder's raise to four
asks 13 points; `game_level_fit` (default 10) asks ten known trumps and bids
only over their game. Picked off the seventeenth worklist's "left untraced"
list, authored, and queued after jdh8 asked on 2026-12-24 to queue new tasks.

### Anchor trace (`1a11529b`)

Snapshot `ab-results/anchor/2026-12-23-d19fad2b` (the seventeenth anchor,
`1a11529b`; the directory carries the unsigned twin `d19fad2b`), 204,800
boards a cell in cells none and both (409,600 in all), is read in net minus
ladder IMPs (plain / PD) on contract-divergent boards charged to the first
divergent call. Where the net bids four of partner's major and the ladder
passes: 126 boards, +630 / +477 (none 75, +357 / +273; both 51, +273 / +204).

- Trump length: three cards 35 boards, +253 / +220; four 66, +293 / +219;
  five or more 23, +94 / +59; two cards 2 boards.
- RHO's bid: `4♥` 65 boards, +348 / +295; four of a minor 61, +282 / +182.
- Partner's bid: one level 35 boards, +152 / +114; two level 49, +320 / +298;
  three level 42, +158 / +65.
- HCP: 0 to 6, 20 boards, +130 / +131; 7 to 9, 63, +295 / +217; 10 or more,
  43, +205 / +129.
- Caveat: `game_level_fit`'s own A/B (2026-12-09,
  [bids-over-their-game.md](bids-over-their-game.md)) lost the ninth known
  trump and lost the bid over their four of a minor on the Law alone; this
  rule is narrower (a major, partner's single bid, our first turn), so it is
  not that verdict re-run, but the four-of-a-minor slice is the one to read
  first.
- Not authored: the five-level raise over RHO's four-level bid,
  `(1♠) 2♥ (4♠) 5♥` (67 boards with partner's single bid and a silent hand,
  +178 / +142), which `game_level_fit`'s A/B priced as a loss below eleven
  known trumps.

### Knob authored

Added to `InstinctProfile`:
`decision.instinct.overcall_raise_over_four: Option<u8>`, default `None` and
byte-identical while off. `Some(n)` bids four of partner's major on `n` cards
of it, whatever the points, when they opened, partner's bid of the major
below the four level is our side's only action, RHO's last call is a
four-level suit bid, and four of the major is still a legal bid. A minor of
ours, RHO's notrump, and a major they have bid are left alone. Rule weight
118. Example: `QT4.732.83.AQ942` passes `(1♥) 1♠ (4♥)` on the ladder and bids
`4♠` under `Some(3)`. It is a ladder rule with no reading change, so the net
arm (`american()`) never runs it and cannot move.

- CLI: `bba-gen --ns-overcall-raise-over-four <CARDS>`.
- Test: `overcall_raise_over_four_bids_game_on_length`.

### A/B `overcall-raise-over-four` (queued 2026-12-24)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-overcall-raise-over-four.sh` (results in
`ab-results/overcall-raise-over-four`); read 2026-12-25, in the next
section. Ladder vs BBA (`--our-floor american-instinct` on every arm), one
fresh seed, 1,638,400 boards per arm per cell, four cells (none, ns, ew,
both), arms `base`, `s4` (`Some(4)`), and `s3` (`Some(3)`), with the step
`s3 - s4` read as the three-card raises. Plain DD is the verdict and PD the
guard, delta 0.002 IMPs/board, a scorer's verdict is its worst cell; against
BBA a PD loss is recorded and is no veto.

Upper-bound prediction from the trace (the net picks its hands and plays its
own continuations; the knob acts on every hand of the class): `s4`
+0.0009 / +0.0007 IMPs/board, step `s3 - s4` +0.0006 / +0.0005; plain
half-width about 0.0003.

Pre-registered decision rule (in the runner's header, the agent's proposal;
jdh8 may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- `s3` wins plain 4/4 and the step `s3 - s4` loses plain in no cell:
  `Some(3)` is proposed.
- Otherwise `s4` wins plain 4/4: `Some(4)` is proposed.
- A win only where we are vulnerable or only where we are not: a
  vulnerability split is offered as a follow-up and the knob stays `None`.
- Otherwise the knob stays `None`, a recorded opt-in, and a plain loss in
  any cell owes a trace of the worst boards by class first.

### Read (2026-12-25): `s4` wins plain only where we are not vulnerable; stays `None`

**Setup.** Pueue 33 `overcall-raise-over-four`, queue snapshot `d193998a`
(the unsigned twin of authoring commit `3f48f274`), runner
`scripts/ab-overcall-raise-over-four.sh`, `SEED_BASE=1798127309243419677`.
Ladder (`american_instinct()`) vs BBA; 1,638,400 boards per arm per cell
across four cells; 5.4 hours. Arms: `base` (knob `None`), `s4`
(`overcall_raise_over_four = Some(4)`), `s3` (`Some(3)`). The step `s3 - s4`
is the three-card raises.

**Read-first check.** Held with one exception. Of the 5,489 `s4 - base`
divergent rows across four cells, 5,394 part where the arm bids four of
partner's major and `base` passes, at advancer's first turn (our side's only
earlier action is partner's one bid) over RHO's four-level suit bid. The
other 95 part at the same turn where `base` doubled and the arm bids four
(the rule outranks the ladder's double there): +511 / +220 plain / PD. In
`s3 - s4`, 10,272 of 10,338 are the pass class (all three-card raises) and
66 are the double class (+373 / +224). RHO's bid is `4♥` or four of a minor
only (over `4♠`, four of a major is not legal).

**Results.** IMPs/board with half-widths; pairs written `a / b` are plain /
PD.

| Pair | Cell | Fired | Plain | PD | IMPs (plain / PD) | Verdicts (plain / PD) |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| s4 - base | none | 1,347 | +0.0008 +-0.0003 | +0.0003 +-0.0003 | +1,313 / +543 | win / win |
| s4 - base | ns | 1,334 | -0.0011 +-0.0004 | -0.0018 +-0.0004 | -1,815 / -2,871 | loss / loss |
| s4 - base | ew | 1,381 | +0.0018 +-0.0004 | +0.0011 +-0.0004 | +2,933 / +1,724 | win / win |
| s4 - base | both | 1,427 | -0.0001 +-0.0004 | -0.0008 +-0.0004 | -186 / -1,372 | non-inferior / loss |
| s3 - base | none | 4,014 | -0.0025 +-0.0006 | -0.0039 +-0.0006 | -4,026 / -6,391 | loss / loss |
| s3 - base | ns | 3,739 | -0.0069 +-0.0007 | -0.0086 +-0.0007 | -11,262 / -14,038 | loss / loss |
| s3 - base | ew | 4,176 | +0.0004 +-0.0007 | -0.0016 +-0.0007 | +591 / -2,694 | non-inferior / loss |
| s3 - base | both | 3,898 | -0.0050 +-0.0007 | -0.0067 +-0.0007 | -8,239 / -11,005 | loss / loss |
| s3 - s4 | none | 2,667 | -0.0033 +-0.0005 | -0.0042 +-0.0005 | -5,339 / -6,934 | loss / loss |
| s3 - s4 | ns | 2,405 | -0.0058 +-0.0006 | -0.0068 +-0.0006 | -9,447 / -11,167 | loss / loss |
| s3 - s4 | ew | 2,795 | -0.0014 +-0.0006 | -0.0027 +-0.0006 | -2,342 / -4,418 | loss / loss |
| s3 - s4 | both | 2,471 | -0.0049 +-0.0006 | -0.0059 +-0.0006 | -8,053 / -9,633 | loss / loss |

Pooled by deal over four cells (6,553,600 boards; a deal index is shared
across cells, half-widths from per-deal sums):

| Pair | Rows (deals) | Plain | PD | IMPs (plain / PD) |
| --- | ---: | ---: | ---: | ---: |
| s4 - base | 5,489 (1,901) | +0.00034 +-0.00033 | -0.00030 +-0.00032 | +2,245 +-2,172 / -1,976 +-2,121 |
| s3 - base | 15,827 (5,058) | -0.00350 +-0.00062 | -0.00521 +-0.00062 | -22,936 +-4,032 / -34,128 +-4,074 |
| s3 - s4 | 10,338 (3,157) | -0.00384 +-0.00052 | -0.00491 +-0.00053 | -25,181 +-3,396 / -32,152 +-3,479 |

Against the upper-bound prediction (`s4` +0.0009 / +0.0007; step +0.0006 /
+0.0005), `s4` came in at +0.0003 / -0.0003 pooled and the step is a loss in
every cell. `s4` fires on 0.08% of boards against the net's 0.03%.

**Breakdown (`s4 - base`, pass class).** 5,394 boards, +1,734 / -2,196 IMPs
(plain / PD). By cell and HCP band (boards, plain / PD IMPs; 7+ HCP is a
post-hoc slice, not a measured arm):

| Cell | 0-6 HCP | 7-9 HCP | 10+ HCP | 7+ HCP (post-hoc) |
| --- | ---: | ---: | ---: | ---: |
| none | 675 (-572 / -871) | 510 (+1,272 / +979) | 136 (+498 / +383) | 646 (+1,770 / +1,362) |
| ns | 696 (-2,503 / -2,940) | 501 (+70 / -387) | 122 (+528 / +424) | 623 (+598 / +37) |
| ew | 687 (+297 / -118) | 523 (+1,854 / +1,360) | 141 (+643 / +433) | 664 (+2,497 / +1,793) |
| both | 726 (-1,837 / -2,139) | 532 (+846 / +240) | 145 (+638 / +440) | 677 (+1,484 / +680) |
| all | 2,784 (-4,615 / -6,068) | 2,066 (+4,042 / +2,192) | 544 (+2,307 / +1,680) | 2,610 (+6,349 / +3,872) |

Four cells pooled by length, RHO's bid, partner's bid level, and ending:

| Slice | Bucket | Boards | IMPs (plain / PD) |
| --- | --- | ---: | ---: |
| Length | Four cards | 4,906 | -316 / -3,476 |
| Length | Five or more | 488 | +2,050 / +1,280 |
| RHO's bid | Their `4♥` game | 2,425 | +846 / +296 |
| RHO's bid | Four of a minor | 2,969 | +888 / -2,492 |
| Partner's bid | One level | 2,034 | +219 / -559 |
| Partner's bid | Two level | 2,011 | -1,747 / -3,039 |
| Partner's bid | Three level | 1,349 | +3,262 / +1,402 |
| Ending | Four of major undoubled | 647 | +2,721 / -109 |
| Ending | Four of major doubled | 2,317 | -6,534 / -8,037 |
| Ending | Ours higher undoubled | 54 | +170 / +4 |
| Ending | Ours higher doubled | 99 | -376 / -499 |
| Ending | Theirs at five level undoubled | 983 | +859 / +1,381 |
| Ending | Theirs at five level doubled | 1,230 | +4,730 / +4,913 |
| Ending | Theirs lower | 64 | +164 / +151 |

Per-cell detail for the pooled slices:

- Length: four cards gives none 1,190 (+700 / +145), ns 1,219
  (-2,226 / -3,094), ew 1,212 (+2,133 / +1,246), and both 1,285
  (-923 / -1,773). Five or more is positive in every cell (none +498 / +346,
  ns +321 / +191, ew +661 / +429, both +570 / +314).
- RHO's bid: their `4♥` game gives none 591 (+480 / +404), ns 613
  (-1,081 / -1,289), ew 596 (+1,496 / +1,354), and both 625 (-49 / -173).
  Four of a minor gives none 730 (+718 / +87), ns 706 (-824 / -1,614),
  ew 755 (+1,298 / +321), and both 778 (-304 / -1,286). The minor slice
  (flagged to read first, where `game_level_fit`'s A/B lost) is not worse
  than the game slice on plain; it is worse on PD.
- Partner's bid level: the three level (partner's weak jump) is positive in
  every cell (none +886 / +403, ns +516 / +128, ew +1,138 / +541, both
  +722 / +330). The two level loses at ns (526, -1,603 / -2,014) and both
  (582, -1,026 / -1,541).
- Four of the major doubled: none 501 (-802 / -1,138), ns 620
  (-3,241 / -3,580), ew 574 (-43 / -520), and both 622 (-2,448 / -2,799).

**Loss trace.** Tracing the losing cells in the `s4 - base` pass class,
0-6 HCP ending in four of the major doubled gives none 305 (-1,030 / -1,188),
ns 366 (-2,631 / -2,783), ew 366 (-497 / -716), and both 385
(-2,213 / -2,355). Everything else in the pass class is positive on plain in
every cell except 7+ HCP ending in four of the major doubled at ns (254,
-610 / -797) and both (237, -235 / -444). Among the worst boards,
`J64.Q63.Q42.9842` bids `4♠` over `(1♦) - (1♥) 1♠ (4♥)` and goes for -18 or
-19 in every cell.

**Step `s3 - s4` (pass class).** 10,272 three-card raises, -25,554 / -32,376
IMPs; loses plain in all four cells. By HCP: 0-6 HCP 5,784 (-23,295 /
-25,400), 7-9 HCP 3,509 (-4,079 / -7,565), and 10+ HCP 979 (+1,820 / +589).
Ending in four of the major doubled: 5,635 boards, -37,058 / -39,989. `s3`'s
worst boards are three-card raises on a near-yarborough doubled.

**Verdict.** Pre-registered rule, third branch. `s3` does not win and `s4`
does not win 4/4: `s4` wins plain where we are not vulnerable (none and ew;
PD wins too), loses at ns, and is non-inferior below zero at both (PD is a
loss at both vulnerable cells). The knob stays `None`; the split by
vulnerability is offered as a follow-up. The trace of the losing cells shows
the cost is the sacrifice on a hand with no defence or offence: 0-6 HCP
going down doubled, expensive when vulnerable. Two candidate forms for the
follow-up, jdh8's pick, neither measured: (a) the rule only when not
vulnerable (this run's none + ew: +4,246 / +2,267 on 2,728 boards); (b) a 7
HCP floor at any vulnerability (post-hoc slice: +6,349 / +3,872 on 2,610
boards, positive plain in every cell, PD flat at ns). A post-hoc slice owes
a fresh seed. `Some(3)` is closed.

## The raise to four over RHO's four-level bid, with an HCP floor: authored (2026-12-26)

### Why

A/B `overcall-raise-over-four` (read 2026-12-25, the section above) took its
rule's third branch. `s4` won plain only where we are not vulnerable, and the
vulnerability split was offered as the follow-up. The trace put the loss in
one class: the raise on 0 to 6 HCP that ends in four of the major doubled
(1,422 boards, -6,371 / -7,042 plain / PD). The four-card-or-longer raise on
7 HCP or more was 2,610 boards, +6,349 / +3,872, positive on plain in every
cell (none +1,770, ns +598, ew +2,497, both +1,484). That slice is post hoc
and owes a fresh seed. The report offered jdh8 two forms without recommending
one: the rule only when not vulnerable, or a 7 HCP floor at any vulnerability.
On 2026-12-26 he answered "All decisions as suggested". The agent read that as
taking the follow-up and measures both forms in one run. This reading is the
agent's, flagged.

### Knob authored

The knob is `decision.instinct.overcall_raise_over_four_hcp: u8`, default `0`
(no floor). It is inert while `overcall_raise_over_four` is `None`, so it is
byte-identical at the defaults. With the parent on, a hand with fewer HCP than
the floor keeps the old call. Under `Some(3)`, `QT4.732.83.AQ942` (8 HCP) bids
`4♠` over `(1♥) 1♠ (4♥)` with the floor at 8 and passes with it at 9. The CLI
flag is `bba-gen --ns-overcall-raise-over-four-hcp <HCP>`. The test is
`overcall_raise_over_four_bids_game_on_length` (extended). No vulnerability
gate is authored yet: off it would be `base` and on it would be `s4`'s none
and ew cells, so it needs no arm of its own.

### A/B `overcall-raise-over-four-hcp` (queued 2026-12-26)

The run is queued through `scripts/queue-ab.sh` with runner
`scripts/ab-overcall-raise-over-four-hcp.sh` (results in
`ab-results/overcall-raise-over-four-hcp`). The verdict is owed, read with
`/pueue`. It runs Ladder vs BBA (`--our-floor american-instinct` on every
arm), one fresh seed, 1,638,400 boards per arm per cell, four cells. The arms
are `base`, `s4` (`Some(4)`, floor 0; its none and ew cells replicate the
not-vulnerable form), and `h7` (`Some(4)`, floor 7). Plain DD is the verdict,
PD is the guard, delta is 0.002 IMPs/board, and a scorer's verdict is its
worst cell. Against BBA a PD loss is recorded and is no veto.

Prediction from the post-hoc slice: `h7` plain +0.0011 / +0.0004 / +0.0015 /
+0.0009 at none / ns / ew / both, pooled +0.0010 / +0.0006 plain / PD. Plain
half-width is about +-0.0003, so ns is the cell in doubt.

The pre-registered rule is in the runner's header as the agent's proposal
(jdh8 may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- `h7` wins plain 4/4: `Some(4)` with the floor at 7 is proposed.
- Otherwise `s4` wins plain at none and at ew again: the not-vulnerable form
  is proposed. A vulnerability gate is then owed authoring, with the floor at
  7 under it if `h7 - s4` wins plain at none and ew, and at 0 otherwise.
- Otherwise both knobs stay off, recorded opt-ins, and the lane closes.

### Read (2026-12-26): `h7` wins plain at none, ew and both, not at ns; the not-vulnerable form is proposed

**Setup.** Pueue 44 `overcall-raise-over-four-hcp`, queue snapshot
`894ffe92` (the authoring commit; the queue froze its unsigned twin `ea88462c`), runner
`scripts/ab-overcall-raise-over-four-hcp.sh`, `SEED_BASE=1798225309424811168`.
Ladder (`american_instinct()`) vs BBA; 1,638,400 boards per arm per cell,
four cells; 4.8 hours. Arms: `base` (knob `None`), `s4`
(`overcall_raise_over_four = Some(4)`, floor 0), `h7` (`Some(4)`,
`overcall_raise_over_four_hcp = 7`). The step `h7 - s4` is the raises on
0 to 6 HCP, removed.

**Read-first check.** Held. `h7 - base`: 2,888 divergent rows, 2,795 part
where the arm bids four of partner's major and `base` passes, at advancer's
first turn over RHO's four-level suit bid with partner's one bid our side's
only earlier action; 93 part at the same turn where `base` doubled
(+619 / +418). `s4 - base`: 5,938 rows, 5,845 pass class, the same 93 double
class. `h7 - s4`: 3,050 rows, every one `s4`'s raise on 0 to 6 HCP where
`h7` passes (`h7` never doubles there).

**Results.**

| Pair | Cell | Fired | Plain | PD | IMPs (plain / PD) | Verdicts (plain / PD) |
| --- | --- | --- | --- | --- | --- | --- |
| `h7 - base` | none | 724 | +0.0011 +-0.0002 | +0.0007 +-0.0002 | +1,810 / +1,178 | win / win |
| `h7 - base` | ns | 682 | +0.0003 +-0.0003 | -0.0002 +-0.0003 | +423 / -300 | non-inferior / non-inferior |
| `h7 - base` | ew | 756 | +0.0017 +-0.0003 | +0.0010 +-0.0003 | +2,705 / +1,685 | win / win |
| `h7 - base` | both | 726 | +0.0010 +-0.0003 | +0.0004 +-0.0003 | +1,571 / +615 | win / win |
| `s4 - base` | none | 1,461 | +0.0007 +-0.0003 | +0.0001 +-0.0003 | +1,076 / +232 | win / non-inferior |
| `s4 - base` | ns | 1,444 | -0.0012 +-0.0004 | -0.0019 +-0.0004 | -1,917 / -3,056 | loss / loss |
| `s4 - base` | ew | 1,531 | +0.0019 +-0.0004 | +0.0011 +-0.0004 | +3,080 / +1,755 | win / win |
| `s4 - base` | both | 1,502 | -0.0002 +-0.0004 | -0.0009 +-0.0004 | -291 / -1,517 | non-inferior / loss |
| `h7 - s4` | none | 737 | +0.0004 +-0.0002 | +0.0006 +-0.0002 | +734 / +946 | win / win |
| `h7 - s4` | ns | 762 | +0.0014 +-0.0003 | +0.0017 +-0.0003 | +2,340 / +2,756 | win / win |
| `h7 - s4` | ew | 775 | -0.0002 +-0.0003 | -0.0000 +-0.0003 | -375 / -70 | non-inferior / non-inferior |
| `h7 - s4` | both | 776 | +0.0011 +-0.0003 | +0.0013 +-0.0003 | +1,862 / +2,132 | win / win |

Pooled by deal over four cells (6,553,600 boards; half-widths from per-deal
sums):

| Pair | Rows (deals) | Plain | PD | IMPs |
| --- | --- | --- | --- | --- |
| `h7 - base` | 2,888 (1,116) | +0.00099 +-0.00024 | +0.00048 +-0.00023 | +6,509 +-1,568 / +3,178 +-1,505 |
| `s4 - base` | 5,938 (2,086) | +0.00030 +-0.00034 | -0.00039 +-0.00034 | +1,948 +-2,242 / -2,586 +-2,210 |
| `h7 - s4` | 3,050 (970) | +0.00070 +-0.00024 | +0.00088 +-0.00025 | +4,561 +-1,602 / +5,764 +-1,618 |

Against the prediction (`h7` plain +0.0011 / +0.0004 / +0.0015 / +0.0009 at
none / ns / ew / both; pooled +0.0010 / +0.0006 plain / PD), `h7` came in at
+0.0011 / +0.0003 / +0.0017 / +0.0010 and +0.0010 / +0.0005 pooled, so the
post-hoc slice replicated on a fresh seed; `s4` replicated too (first run
+0.0008 / -0.0011 / +0.0018 / -0.0001, this run
+0.0007 / -0.0012 / +0.0019 / -0.0002).

**Breakdown (`h7 - base` pass class, 2,795 boards, +5,890 / +2,760).** By
cell and HCP band (boards, plain / PD IMPs):

| Cell | 7-9 HCP | 10+ HCP |
| --- | --- | --- |
| none | 505 (+995 / +635) | 192 (+645 / +432) |
| ns | 501 (-137 / -607) | 167 (+449 / +210) |
| ew | 520 (+1,511 / +934) | 200 (+945 / +600) |
| both | 525 (+648 / +66) | 185 (+834 / +490) |
| all | 2,051 (+3,017 / +1,028) | 744 (+2,873 / +1,732) |

Four cells pooled:

| Slice | Bucket | Boards | IMPs plain / PD |
| --- | --- | --- | --- |
| Length | Four cards | 2,374 | +3,956 / +1,325 |
| Length | Five or more | 421 | +1,934 / +1,435 |
| RHO's bid | Their `4♥` game | 1,054 | +2,872 / +2,276 |
| RHO's bid | Four of a minor | 1,741 | +3,018 / +484 |
| Partner's bid | One level | 877 | +2,258 / +1,441 |
| Partner's bid | Two level | 1,215 | +1,693 / +514 |
| Partner's bid | Three level | 703 | +1,939 / +805 |
| Ending | Four of major undoubled | 467 | +2,266 / +407 |
| Ending | Four of major doubled | 993 | -1,755 / -2,746 |
| Ending | Ours higher undoubled | 22 | +36 / -69 |
| Ending | Ours higher doubled | 65 | +0 / -88 |
| Ending | Theirs at five level or higher undoubled | 373 | +872 / +1,242 |
| Ending | Theirs at five level or higher doubled | 871 | +4,423 / +3,966 |
| Ending | Theirs lower | 4 | +48 / +48 |

Per-cell detail:

- Length: four cards none 581 (+1,190 / +703), ns 580 (-58 / -731), ew 607
  (+1,939 / +1,193), both 606 (+885 / +160). Five or more positive in every
  cell (none +450 / +364, ns +370 / +334, ew +517 / +341, both +597 / +396).
- RHO's bid: their `4♥` game none 265 (+799 / +698), ns 261 (+213 / +20), ew
  270 (+1,194 / +1,029), both 258 (+666 / +529). Four of a minor none 432
  (+841 / +369), ns 407 (+99 / -417), ew 450 (+1,262 / +505), both 452
  (+816 / +27).
- Partner's bid level: one level and three level positive on plain in every
  cell (one level none +513, ns +271, ew +892, both +582; three level none
  +539, ns +305, ew +527, both +568). Two level loses at ns only: 296 boards,
  -264 / -521 (none 274, +588 / +423; ew 315, +1,037 / +687; both 330,
  +332 / -75).
- Four of the major doubled: none 222 (-141 / -380), ns 280 (-994 / -1,193),
  ew 232 (+126 / -207), both 259 (-746 / -966).

**Loss trace.** In the ns cell (the one that fails to win), 7-9 HCP ending in
four of the major doubled is 229 boards, -935 / -1,092 (both 213,
-699 / -866; none 173, -132 / -312; ew 184, +55 / -204). At ns they bid on to
the five level doubled only 109 times (+195 / +296) against 254 at none, 297
at ew, and 211 at both: vulnerable against not, BBA doubles rather than bids
on. 10+ HCP is positive on plain at ns (+449). The ns residue is the 7-9 HCP
four-card raise doubled in four of the major at unfavourable vulnerability.

The step `h7 - s4` removes 3,050 raises on 0 to 6 HCP, gaining
+4,561 / +5,764. Of them, 1,681 ended in four of the major doubled, costing
`s4` -6,601 / -7,273 (none 388, -1,260 / -1,431; ns 415, -2,671 / -2,816;
ew 440, -346 / -568; both 438, -2,324 / -2,458). At ew the 0 to 6 HCP raise
is a small plus for `s4` (775 boards, +375 / +70), which is why the floor
does not win there. Five-card or longer raises on 0 to 6 HCP were 142 boards,
+288 / +235 for `s4`.

**Verdict.** Pre-registered rule, second branch. `h7` wins plain at none, ew
and both and is non-inferior at ns (+0.0003 +-0.0003, lower bound touches
zero), so not 4/4. `s4` wins plain at none and ew again, so the not-vulnerable
form is proposed. `h7 - s4` wins plain at none but not at ew
(-0.0002 +-0.0003), so by the rule the floor under the gate is 0. On this seed
that form is `s4`'s none + ew: +4,156 / +1,987 on 2,992 fired boards (first
run: +4,246 / +2,267). The vulnerability gate is owed authoring and is not
authored yet; the flip is jdh8's and owes `scripts/smoke-identity.sh` with
`default`.

Flagged for jdh8, outside the rule (which scores a form by its worst cell):
`h7` at every vulnerability is non-inferior in all four cells on both scorers,
wins three, and pools to more than the rule's pick (+6,509 / +3,178 against
+4,156 / +1,987); it matched its prediction cell by cell, with ns at
+423 / -300. A third form, post hoc on two seeds and not measured as an arm,
uses floor 0 only at ew (favourable) and floor 7 elsewhere: +6,884 plain on
this seed (ew `s4` +3,080, none `h7` +1,810, both `h7` +1,571, ns `h7` +423).
The gate is left unauthored until jdh8 picks a form, since `h7` everywhere
needs no gate.

## The raise to four over RHO's four-level bid, flipped 2026-12-26

On 2026-12-26 jdh8 set `decision.instinct.overcall_raise_over_four` to
`Some(4)` (was `None`) and `decision.instinct.overcall_raise_over_four_hcp`
to `7` (was `0`). He picked this form, the floor at every vulnerability, as
"the simplest" of three offered, over the pre-registered rule's pick (not
vulnerable only, floor 0, which needs a vulnerability gate that was never
authored). `None` restores the old behavior; in `bba-gen`,
`--ns-overcall-raise-over-four 0` turns it off and
`--ns-overcall-raise-over-four-hcp 0` removes the floor. When they opened,
partner's bid of a major below the four level is our side's only action, and
RHO bid a suit at the four level, advancer bids four of the major on four
cards of it and 7 HCP: `QT42.732.3.AJ942` bids `4♠` after `(1♥) 1♠ (4♥)`;
with 6 HCP (`QT42.732.3.A9842`) or three spades (`QT4.732.83.AQ942`) it
still passes.

On `american_instinct()` against BBA (1,638,400 boards a cell, four cells),
A/B `overcall-raise-over-four-hcp`, arm `h7`, scored plain +0.0011 +-0.0002 /
+0.0003 +-0.0003 / +0.0017 +-0.0003 / +0.0010 +-0.0003 at none / ns / ew /
both (win at none, ew, and both; non-inferior at ns) and PD +0.0007 / -0.0002
/ +0.0010 / +0.0004 (win at none, ew, and both; non-inferior at ns); pooled
by deal, +6,509 +-1,568 / +3,178 +-1,505 IMPs (plain / PD) on 2,888 boards.
Recorded trade-off: the rule asked a plain win in all four cells and ns is
not one (lower bound at zero); this form was taken on the pooled win and
non-inferiority in every cell. The ns residue is the 7 to 9 HCP four-card
raise doubled in four of the major (229 boards, -935 / -1,092). Not taken:
floor 0 where only they are vulnerable (the floor cost -375 plain there,
inside the noise).

The ladder arms (`american_instinct()`, `strawberry_instinct()`) move by
design; `american()` is expected not to move (a ladder rule with no reading
change). Identity run `smoke-overcall-raise-over-four-flip`
(`scripts/smoke-identity.sh` against the parent commit, 400,000 boards, seed
1, arm `default`) was read 2026-12-26 (pueue 48, control `42b96417`):
**IDENTICAL**, so `american()` does not move and no `american()` pair is
owed. The next re-anchor carries the flip.

## The raise over the double of partner's notrump overcall: traced and authored (2026-12-26)

In `(1NT) 2x (X) ?`, they opened 1NT, partner overcalled a suit at the two
level, and RHO doubled. The ladder's point-count raise ladder (three-card
support, 10 points for the three level) treats RHO's double as one more live
bid, so the hand that would have passed `(1NT) 2♥ -` bids `3♥` into the
doubler. Traced off the nineteenth worklist, authored, and queued on
2026-12-26 after jdh8 asked to queue more work.

### Anchor trace (`4b21316e`)

Snapshot `ab-results/anchor/2026-12-25-d2bd5801` (the nineteenth anchor,
`4b21316e`; the directory carries the unsigned twin `d2bd5801`), 204,800
boards a cell in cells none and both (409,600 in all), is read in net minus
ladder IMPs (plain / PD) on contract-divergent boards charged to the first
divergent call. Every divergent board was classed by the roles in the
auction (who opened, what the actor and partner had done, the kind and level
of the call, RHO's last call), then by the auction with suits renamed.
Across all of `(1NT) 2x (X)` where the two floors part: 337 boards,
+467 / +489. Where the ladder raises to three and the net passes: 126
boards, +252 / +760 (none 62, +48 / +279; both 64, +204 / +481).

- 9 HCP: 18 boards, -18 / +83.
- 10 HCP: 72 boards, +220 / +506.
- 11 HCP: 30 boards, +37 / +133.
- 12 HCP: 5 boards, +27 / +45.

### Knob authored

Authored `decision.instinct.notrump_overcall_raise_doubled: bool`, default
`true` and byte-identical
(identity run `smoke-four-opt-in-knobs`, read 2026-12-27: IDENTICAL on `american()` and on the ladder, 400,000 boards each, control `01de4cb5`).
`false` drops the point-count raise to three
after `P* (1NT) 2x (X)` when partner's overcall is our side's only action.
The raise on the known fit (`overcall_raise_fit`) and the 17-point raise
stay. RHO's pass, RHO's bid, and a suit opening are left alone. Example:
`K542.865.A43.K92` bids `3♥` over `(1NT) 2♥ (X)` by default and passes when
the knob is `false`. It is a ladder rule with no reading change, so the net
arm (`american()`) never runs it and cannot move.

- CLI: `bba-gen --ns-no-notrump-overcall-raise-doubled`.
- Test: `notrump_overcall_raise_doubled_off_passes_the_double`.

### A/B `notrump-overcall-raise-doubled` (queued 2026-12-26, read below)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-notrump-overcall-raise-doubled.sh` (results in
`ab-results/notrump-overcall-raise-doubled`). Ladder vs BBA
(`--our-floor american-instinct` on every arm), one fresh seed, 1,638,400
boards per arm per cell, four cells (none, ns, ew, both), arms `base` and
`pass` (the knob `false`). Plain DD is the verdict and PD the guard, delta
0.002 IMPs/board, a scorer's verdict is its worst cell; against BBA a PD
loss is recorded and is no veto.

Upper-bound prediction from the trace (the net passes and then sometimes
bids on; the arm only passes): `pass` +0.0006 / +0.0019 IMPs/board, more at
both than at none; plain half-width about 0.0003.

Pre-registered decision rule (in the runner's header, the agent's proposal;
jdh8 may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- `pass` wins plain 4/4: `false` is proposed.
- Otherwise `pass` plain non-inferior 4/4 and a PD win 4/4: `false` is
  proposed on the guard, the plain gain not established.
- Otherwise the knob stays `true`, and a plain loss in any cell owes a trace
  of the worst boards by class first.

### A/B `notrump-overcall-raise-doubled`: read 2026-12-27

**Setup.** Pueue 55, queue snapshot `bc4a442d` (freeze of authoring commit
`47209931`), runner `scripts/ab-notrump-overcall-raise-doubled.sh`,
`SEED_BASE=1798311735250199495`, ladder (`american_instinct()`) vs BBA,
1,638,400 boards per arm per cell across four cells (3.4 hours). Knob
`decision.instinct.notrump_overcall_raise_doubled` (default `true`). Arms
`base` (as shipped) and `pass` (knob `false`: advancer passes
`P* (1NT) 2x (X)` where the point-count raise bid three). Pair `pass - base`:
positive means dropping the raise gains.

**Read-first check.** Held. All 1,843 divergent boards (605 deals) part at
advancer's call over `P* (1NT) 2x (X)`, `base` bidding three of partner's
suit and `pass` passing.

**Results.** Per-cell `pass - base` (IMPs/board +- 95%, IMP sum in
parentheses):

| Cell | Fired | Plain DD | PD | Verdicts |
| --- | ---: | --- | --- | --- |
| none | 372 | -0.0002 +-0.0001 (-248) | +0.0005 +-0.0001 (+801) | loss / win |
| ns | 571 | -0.0003 +-0.0002 (-561) | +0.0006 +-0.0002 (+946) | loss / win |
| ew | 355 | -0.0000 +-0.0001 (-35) | +0.0007 +-0.0002 (+1,127) | non-inferior / win |
| both | 545 | -0.0002 +-0.0002 (-351) | +0.0008 +-0.0002 (+1,389) | non-inferior / win |

Pooled by deal over four cells (6,553,600 boards an arm; 1,843 boards on 605
deals): -1,195 +-1,058 plain (-0.00018 +-0.00016 /board), +4,263 +-1,081 PD
(+0.00065 +-0.00016 /board).

Against the upper-bound prediction (+0.0006 / +0.0019, more at both than at
none), PD reads a third of it with the predicted sign; plain reads the
opposite sign in every cell.

**Breakdown.** Four cells summed:

| Slice | Bucket | Boards | Plain | PD |
| --- | --- | ---: | ---: | ---: |
| Our HCP | 9 or fewer | 225 | -411 | +323 |
| | 10 | 1,023 | -493 | +2,529 |
| | 11 | 506 | -356 | +1,125 |
| | 12 or more | 89 | +65 | +286 |
| Partner's suit | 2♣ | 87 | -145 | -24 |
| | 2♦ | 964 | -325 | +3,203 |
| | 2♥ | 453 | -81 | +942 |
| | 2♠ | 339 | -644 | +142 |
| Our length in it | three | 1,450 | +14 | +4,461 |
| | four or more | 393 | -1,209 | -198 |
| How base's auction ended | three of the suit, undoubled | 1,161 | -957 | +2,456 |
| | three of the suit, doubled | 572 | +74 | +2,135 |
| | we bid higher | 16 | -77 | -18 |
| | their contract | 94 | -235 | -310 |
| How the arm's auction ended | their partscore | 972 | +655 | +4,762 |
| | their game | 307 | -798 | +156 |
| | we bid again, three level | 462 | -443 | -157 |
| | we bid again, four level or higher | 102 | -609 | -498 |

Four-card support carries the plain loss (-1,209 +-402 / -198 +-343 pooled)
and occurs only where we are vulnerable (ns 200 boards, -629 / -168; both
193, -580 / -30); where we are not vulnerable every raise dropped is a
three-card one. Three-card support is flat on plain and carries the PD gain
(+14 +-978 / +4,461 +-1,025 pooled: none 372, -248 / +801; ns 371, +68 /
+1,114; ew 355, -35 / +1,127; both 352, +229 / +1,419). The PD gain sits
where `base`'s three-level contract went undoubled at the table (1,161
boards, -957 / +2,456): perfect defense doubles it, BBA did not.

**Trace.** Losses by class (`plain / PD` IMPs): (a) four-card support (393
boards, -1,209 / -198), a nine-card fit or better where the raise was right
and passing loses on both scorers; (b) after our pass they reach a game they
did not bid over the raise (`pass` their game against `base`'s three of our
suit undoubled, 160 boards, -834 / -289), because the raise takes away the
room and BBA's double is for takeout (opener answers `2♥`, `2♠`, `3♦`, `3♥`
over our pass), not penalty; (c) we pass and then bid anyway (564 boards
where `pass`'s auction still ends in our contract, -1,052 / -655: three
level 462, -443 / -157; four level or higher 102, -609 / -498), one round
later and after they have described their hands; (d) the gain is where the
pass ends it: we stay out and they play a partscore (690 boards, +751 /
+3,820). Net of these, the three-card raise is flat on plain DD (+14 +-978)
and the loss is the four-card raise. A `false` narrowed to three-card
support would still be plain-negative at none (-248, a tool loss there,
every board a three-card raise), so no narrower form is queued.

**Verdict.** Pre-registered rule, third branch: `pass` loses plain at none
and ns (non-inferior at ew and both), so the first two branches fail; the
PD win 4/4 does not carry it (a PD-only gain with plain negative is the
doubling artifact `docs/measurement.md` names). The knob stays `true`;
`false` remains a recorded opt-in. The trace the rule owes is above. Lane
closed; the anchor's +252 / +760 for the net on 126 boards was the net
choosing which hands pass, which a blanket pass does not reproduce.

## The raise to five over RHO's four-level bid: traced and authored (2026-12-26)

Seat: they opened, partner's bid of a suit below the four level is our side's
only action, RHO bid a suit at the four level, and four of partner's suit is
no longer available, so the raise is at the five level: `(1♠) 2♥ (4♠) 5♥`,
`(2♠) 3♣ (4♠) 5♣`. This is the item the four-level lane (2026-12-24, same
file) recorded as not authored, and the last-but-one authorable item on the
nineteenth worklist.

Today the ladder bids five only through `game_level_fit` (default 10): eleven
known trumps (our length plus partner's shown minimum), ten with a singleton
or void in their major game's suit (`game_level_fit_shortness`), or nine when
our HCP plus partner's shown floor reach the high-level double's count
(`high_level_double_fit`, default 8, counting 19).

### Anchor trace (`4b21316e`)

Nineteenth anchor, snapshot `ab-results/anchor/2026-12-25-d2bd5801` (the
directory carries the unsigned twin's name): 204,800 boards a cell in cells
none and both (409,600 in all), net minus ladder IMPs (`plain / PD`) on
contract-divergent boards charged to the first divergent call. Where the net
bids five of partner's suit and the ladder passes: 66 boards, +189 / +153
(none 45, +102 / +88; both 21, +87 / +65).

- Suit: a minor 38 boards, +172 / +156; a major 28, +17 / -3.
- Length: four cards 44, +128 / +79; five or more 20, +61 / +75; three 2
  boards.
- HCP: 0 to 6, 8 boards, -27 / -16; 7 to 9, 41, +175 / +156; 10 or more, 17,
  +41 / +13.
- Partner's bid: one level 3 boards, -24 / -30; two level 39, +177 / +141;
  three level 24, +36 / +42.
- RHO's bid: `4♠` 51, +149 / +111; `4♥` 14, +55 / +57; four of a minor 1.
- Four or more cards with a singleton or void somewhere: 38, +109 / +82.

Caveat: `game_level_fit`'s A/B (2026-12-09, `bids-over-their-game.md`) priced
the five level below eleven known trumps as a loss; this rule is narrower
(partner's single bid, our first turn, a 7 HCP floor). The majors are flat in
the trace; the minor slice is the one to read first.

### Knob authored

Added to `InstinctProfile`:
`decision.instinct.overcall_raise_to_five: Option<u8>`, default `None` and
byte-identical while off. `Some(n)` bids five of partner's suit, major or
minor, on `n` cards of it and `overcall_raise_over_four_hcp` HCP (default 7,
shared with the four-level raise), in the four-level raise's seat when the
cheapest bid of the suit is at the five level. Rule weight 118, the
four-level raise's, above the penalty double (85). The seat test was factored
out of `overcall_raise_over_four_now` into `overcall_raise_over_four_seat`;
the four-level rule is unchanged (smoke identity queued, both arms).
Examples: `93.J62.QT65.KJ83` (7 HCP) passes `(1♠) 2♣ (4♠)` on the ladder and
bids `5♣` under `Some(4)`; `93.J62.T765.KQ83` (6 HCP) passes under both. It
is a ladder rule with no reading change, so the net arm (`american()`) never
runs it and cannot move.

- CLI: `bba-gen --ns-overcall-raise-to-five <CARDS>`.
- Test: `overcall_raise_to_five_bids_five_on_length`.

### A/B `overcall-raise-to-five`

Authored 2026-12-26, not yet queued; `scripts/away-queue-2027-01.sh` queues
it on 2026-12-30 or 31 for the unattended week
([away-queue-2027-01.md](../away-queue-2027-01.md)). Runner
`scripts/ab-overcall-raise-to-five.sh`, results
`ab-results/overcall-raise-to-five`. Ladder vs BBA
(`--our-floor american-instinct` on every arm), one fresh seed, 1,638,400
boards per arm per cell, four cells, arms `base`, `s4` (`Some(4)`), `s5`
(`Some(5)`), with `s4 - s5` read as the four-card raises. Plain DD is the
verdict, PD the guard, delta 0.002 IMPs/board, and a scorer's verdict is its
worst cell; against BBA a PD loss is recorded and is no veto.

Upper-bound prediction: `s4` +0.0004 / +0.0003 IMPs/board, `s5` +0.0001 /
+0.0002; plain half-width about 0.0002. Read-first extra: a divergent board
where `base` doubles or bids is a shadowing bug.

Pre-registered rule (the agent's proposal; jdh8 may replace it before the
read; a flip is jdh8's and owes `scripts/smoke-identity.sh` with `default`):

- `s4` wins plain 4/4 and the step `s4 - s5` loses plain in no cell:
  `Some(4)` is proposed.
- Otherwise `s5` wins plain 4/4: `Some(5)` is proposed.
- A win in the minors with a loss in the majors (a post-hoc slice of the
  jsonl): a minor-only form is offered as a follow-up on a fresh seed, and
  the knob stays `None`.
- Otherwise the knob stays `None`, a recorded opt-in; a plain loss in any
  cell owes a trace of the worst boards by class first.
