# The double by an opener whose partner passed the opening

This file holds the trace, authoring and (later) A/B read for
`passed_opening_double_floor`, part of
[the deterministic campaign](../ml-opt-out.md); "§N" refers to that plan's
sections.

## Opener's double facing a passed opening: traced and authored (2026-12-17)

**Scope and method.** A slice of "the net passes, the ladder doubles"
(5,113 boards, +3,603 plain / +12,451 PD at the ninth anchor), the largest
PD worth left on the worklist. An ad hoc script read
`diff.floor.{none,both}.jsonl` of BBA anchor `b8a0adab` (409,600 boards,
none and both vulnerable), net minus ladder, plain double-dummy IMPs /
perfect-defense IMPs. The slice: in the ladder's auction we opened one of a
suit, LHO and partner passed, and the opener later doubles with partner
still silent, at or after the board's first divergent call. A trace, not a
measurement: boards where both floors double are absent, and a board whose
first divergence came earlier carries that call's swing too.

**The lead.** It began with the net's redouble: over `1x - - (X)` the net
redoubles on 18 HCP or more where the ladder passes, 138 boards, +457 /
+756. The redouble itself earns nothing. The net then passes their advance
and defends; the ladder, having passed, doubles the advance on its 18
count and plays a two- or three-level contract opposite a hand that could
not respond (`1♣ - - (X) - (2♣) - - X` and on to `3♠`). The double is the
losing call, and it loses wherever the opener makes it:

| Opener's HCP | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| 12-14 | 285 | +417 | +671 |
| 15-17 | 179 | +378 | +411 |
| 18-19 | 338 | +645 | +1,135 |
| 20+ | 70 | +200 | +225 |
| All | 872 | +1,640 | +2,442 |

That is +0.0040 / +0.0060 IMPs/board over 409,600. By the level of their
live bid: 12-14 at the one level 229 boards, +326 / +464, and at the two
level 51, +111 / +212; 15-17 103, +180 / +168, and 72, +183 / +243; 18-19
198, +257 / +394, and 120, +404 / +692; 20+ 33, +116 / +135, and 35, +73 /
+76. By what they did after the opening was passed round: a balancing
`(1♠)` 171 boards, +184 / +384; `(1♥)` 141, +218 / +95; `(1♦)` 59, +29 /
+56; `(2♣)` 41, +38 / +136; a balancing double and an advance of `1♥` 99,
+193 / +228, `2♣` 91, +143 / +340, `1♠` 70, +192 / +305, `2♦` 64, +276 /
+405, `2♥` 41, +134 / +126.

**How much of it a floor can take.** On 374 boards the ladder's double is
the first divergent call, +526 / +550. The net passes there on 125 (+158 /
+324) and bids on the rest: `1♠` 66 (+81 / -35), `2♦` 53 (+77 / +73), `1NT`
39 (+21 / +40), `2♥` 30 (+63 / +50). On the other 498 boards (+1,114 /
+1,892) an earlier call already differed, the redouble on 130 of them
(+445 / +782); at the ladder's double the net passes on 220 (+741 /
+1,253) and its auction has ended on 106 (+42 / +208). A floor makes the
ladder pass where it has no other rule, so the boards where the net passes
are the honest target: 345 boards, +899 / +1,577, +0.0022 / +0.0039
IMPs/board.

**Why the ladder doubles.** The generic takeout doubles ask shortness and
12 HCP, or 17 points on any shape, whoever has shown what. The existing
floors do not reach this seat: `wide_two_level_double_floor` (19) binds an
opener only in the direct seat at the two level, and it spares the
pass-out seat on purpose, for the partner who is trapping over an
overcall. A partner who passed the opening over a pass is not trapping.

**Authored, default off.** `decision.instinct.passed_opening_double_floor`,
an `Option<u8>` on `InstinctProfile`, default `None` (byte-identical), CLI
`bba-gen --ns-passed-opening-double-floor HCP`, no web toggle. `Some(n)`
demands `n` HCP of either generic takeout double when we opened one of a
suit, LHO and partner passed it, and partner has only passed since. It
sits beside the other floors in `second_double_floor_ok` and the highest
applies; the three-level shape gates still bind. `Some(38)` never doubles
there. Examples: `1♦ - - (1♠)` with `3.KJ54.AQ865.K72` doubles off and at
`Some(13)`, not at `Some(15)`; `1♣ - - (X) - (1♥) - -` with
`AQ76.7.AK5.KQ873` doubles off and at `Some(18)`, not at `Some(20)`. Not
bound: `1♦ (1♠) - -` (partner passed over an overcall), any auction where
partner has acted, a hand that did not open. Nothing is authored for the
redouble, and nothing replaces the double: the hand falls to the ladder's
other rules, mostly a pass. Test:
`passed_opening_double_floor_gates_the_openers_double`.

**The A/B.** `scripts/ab-passed-opening-double.sh`, queued 2026-12-17 as
`passed-opening-double`: ladder (`--our-floor american-instinct`) vs BBA,
819,200 boards/arm/cell, four vulnerability cells, one fresh seed, arms
`base`, `d15`, `d18`, `d20`, `d38` (the floor at 15, 18, 20 and never),
results in `ab-results/passed-opening-double`. Upper-bound prediction:
`d15` at most +0.0010 plain / +0.0016 PD a board, `d18` +0.0019 / +0.0026,
`d20` +0.0035 / +0.0054, `d38` +0.0040 / +0.0060 on 0.21% of boards; expect
`d38` near +0.0022 / +0.0039. Pre-registered in the runner header (the
agent's proposal; jdh8 may replace it before the read): each arm is read
against `base`, and the steps `d18 - d15`, `d20 - d18`, `d38 - d20`, worst
cell per scorer. Walking up from `d15`, the highest floor that wins plain
in all four cells with no step up to it a plain loss in any cell is
proposed as the default. No arm winning 4/4 leaves the knob `None`. A plain
loss in any cell owes a trace of the worst boards first. The flip is jdh8's
and owes `scripts/smoke-identity.sh` with `default`: the node is
competitive (we opened), so shipped `american()` answers with the net and
should not consult the rule. Read owed.
