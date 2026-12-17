# Runouts over a doubled artificial bid

This file holds the trace, authoring, and A/B read for
`doubled_artificial_runout`, which runs to partner's shown suit after RHO
doubles a non-natural bid. It is part of [the deterministic
campaign](../ml-opt-out.md), and any "§N" reference inside it points to that
plan's sections.

## The doubled artificial bid: traced and authored (2026-12-08)

**Scope and method.** Read `diff.floor.{none,both}.jsonl` of BBA anchor
`a8db8257` (409,600 boards, none/both vul) via ad hoc script, net minus
ladder; a trace, not a measurement (both-pass boards are absent). The third
worklist's largest untouched move is "net acts, ladder passes": two- and
three-level suit bids are 22,203 boards, +34,298 plain / +11,814 PD (2-level
7,789, +11,934 / +4,596; 3-level 14,414, +22,364 / +7,218), +1.5 plain/board,
diffuse. Cut by live bidder, one slice is sharp: RHO doubled partner's bid.

**The slice.** Net bids a 2- to 4-level suit over RHO's double of partner's
live bid where the ladder passes: 2,144 boards, +9,003 plain / +6,996 PD
(+0.022 / +0.017 IMPs/board over 409,600), +4.2 plain/board fired, positive
on PD. By doubled bid (bds, plain / PD): `2♣` 380 (+1,716 / +1,472), `2NT`
175 (+1,469 / +1,324), `2♦` 465 (+1,422 / +785), `2♥` 313 (+1,268 / +1,055),
`2♠` 249 (+1,158 / +766), `3♣` 65 (+717 / +666), `3♥` 35 (+306 / +280), `3♠`
23 (+244 / +211), `1♠` 139 (+239 / +260), `1NT` 142 (+20 / −202). Top calls:

| Auction | Net | Boards | Plain | Plain/bd |
| --- | --- | ---: | ---: | ---: |
| `(1♠) 2♠ (X)` | `3♥` | 54 | +634 | +11.7 |
| `(1♥) 2♥ (X)` | `2♠` | 47 | +592 | +12.6 |
| `(1NT) 2♦ (X)` | `3♦` | 128 | +443 | +3.5 |
| `(1♦) 2NT (X)` | `3♥` | 44 | +383 | +8.7 |
| `1♦ - 1♠ - 1NT - 2♣ (X)` | `2♦` | 50 | +375 | +7.5 |
| `(1♣) 2NT (X)` | `3♦` | 36 | +334 | +9.3 |
| `2♠ - 2NT - 3♣ (X)` | `3♠` | 15 | +207 | +13.8 |

`(1NT) 2♦ (X)` to `3♦` raises a natural overcall (not this rule); with `2♦`
and `2♥` openings, doubled Ogust is 32 boards (+464). On `(1♠) 2♠ (X)`,
`J73.A72.J64.8654` passes partner into `2♠` doubled (no spades); net `3♥`.

**Why the ladder passes.** The book authors each artificial call's clean
continuation (key ending `-`); over `(X)` it falls to the floor. Raises need
partner's suit to be the bid suit, and new-suit rules belong to double
advances and first overcalls, so default pass leaves partner without trumps.
This meets the iron rule "an artificial call is not finished until its
interfered tails are authored" from the floor: one keyless rule, not a node
per gadget. Readings probed on `american_instinct()` already flag artificial
bids: `(1♠) 2♠` reads 5+♥/0+♠; `(1♦) 2NT`, 5+♥/5+♣; `2♠ - 2NT - 3♣`, 6♠/0+♣;
`1♦ (1♥) 2♥`, 5+♦; `1♦ - 1♠ - 1NT - 2♣`, 4+♠/0+♣; natural bids read 4-5 cards.

**Authored (default off).** `decision.instinct.doubled_artificial_runout: bool`
on `InstinctProfile`, default `false` (byte-identical), CLI
`bba-gen --ns-doubled-artificial-runout`, no web toggle. Over RHO's double of
partner's non-natural bid (suit showing <3 in that suit, or 2NT+ beside a
shown 5-card suit), bids the cheapest level up to four of the longest known
fit (ours plus partner's shown min) among suits partner showed and they have
not bid: 5-card suit on any holding, 4-card suit on a known 7-card fit, ties
cheaper; 5+ cards in the doubled suit sit. Weight 126 (above raise ladder 120,
Law over their game 125; below preemptive game raise 130). With knob on:
`(1♠) 2♠ (X)` bids `3♥` on `J73.A72.J64.8654` and `J973.2.J64.86542`
(singleton heart), passes `J9732.2.J64.8654` (five spades); `(1♦) 2NT (X)`
bids `3♥` on `JT83.862.J854.J6`, `3♣` on `JT83.86.J8542.J6` (tie, cheaper);
`2♠ - 2NT - 3♣ (X)` bids `3♠` on `K6.AQJ984.J93.QJ`; `1♦ (1♥) 2♥ (X)` bids
`3♦` on `A5.82.AQJ943.K73`. Natural bids untouched: `(1NT) 2♦ (X)`,
`(1♥) 1♠ (X)`, `(1♥) 1♠ 2♣ (X)`, `(2♥) 2NT (X)`, our `1NT (X)`. Test:
`doubled_artificial_runout_runs_to_the_shown_suit`. Known gap: doubled relays
showing no suit (`(1♥) X (XX) 2♣ (X)` and overcaller's Stayman
`(1♣) 1NT - 2♣ (X)` read 0+ in every suit, like unread natural bids) run only
if an earlier suit makes a 7-card fit: `1♦ - 1♠ - 1NT - 2♣ (X)` bids `2♠` on
`J65.AKJ.KJT7.965`, passes on two spades where systems-on bids `2♦`; the book
systems-on `(X)` tail for XYZ is the proper fix (not authored). Ship rule:
ladder rule the net never runs; §4 row 1 applies (ladder A/B, `smoke-default`
identity of `american()` as guard).

**The A/B.** `scripts/ab-doubled-artificial-runout.sh`, queued 2026-12-08 as
`doubled-artificial-runout`: ladder (`--our-floor american-instinct`) vs BBA,
1,638,400 boards/arm/cell (2x usual; fires ~1 in 400), four vul cells, fresh
seed, arms `base`/`run`, results in `ab-results/doubled-artificial-runout`.
No prediction: trace sees only boards the net bid, and the slice includes
untouched natural bids. Pre-registered in runner header: `run` winning plain
4/4 is proposed as default; PD loss vs BBA is recorded, not a veto; plain
non-inferior without 4/4 stays off as a recorded wash; a plain loss in any
cell stays off and worst boards are traced.

**Measured (2026-12-09): plain win 4/4, PD win 4/4; proposed as the default.**
`scripts/ab-doubled-artificial-runout.sh` (pueue 27
`doubled-artificial-runout`, snapshot `72ad9733`,
`SEED_BASE=1796705556816458095`) compared `run`
(`decision.instinct.doubled_artificial_runout` on) against `base` (off) on the
ladder arm (`--our-floor american-instinct`) vs BBA across four vulnerability
cells at 1,638,400 boards per arm per cell (delta = 0.002 IMPs/board; plain DD
verdict scorer, PD perfect-defense guard). `run` minus `base` in IMPs/board
(95% CI half-width):

| cell | plain | PD | fired | plain per fired |
| --- | --- | --- | --- | --- |
| none | +0.0137 (0.0007) | +0.0131 (0.0007) | 2,630 | +8.51 |
| ns | +0.0180 (0.0008) | +0.0167 (0.0008) | 2,933 | +10.07 |
| ew | +0.0143 (0.0007) | +0.0138 (0.0007) | 2,695 | +8.72 |
| both | +0.0195 (0.0008) | +0.0183 (0.0008) | 3,026 | +10.55 |

The read-first check passed: all 11,284 divergent boards across the four cells
part at our bid where `base` passes with RHO's double of partner's bid live.
Pooled breakdowns (boards, plain / PD IMPs per board) show no negative class:
by partner's doubled bid, cue of their suit 6,587 (+9.71 / +9.41), notrump
2,675 (+8.02 / +6.73; `2NT` 2,444 at +7.68 plain, `3NT` 231 at +11.60), other
2,022 (+10.84 / +10.60); by runout level, two 5,286 (+8.90 / +8.60), three
5,133 (+9.50 / +8.75), four 865 (+13.31 / +12.80); by our own length in the
suit we run to, 0 or 1 cards 441 (+7.37 / +5.68), 2 cards 2,357 (+9.74 /
+8.71), 3 cards 4,770 (+9.60 / +9.26), 4 cards 2,761 (+9.72 / +9.35), 5 or
more 955 (+8.90 / +8.79); runout doubled 1,001 (+8.34 / +7.75) vs not doubled
10,283 (+9.63 / +9.11). By doubled bid, the only negative entry is `4♥` (4
boards, -30 plain / +2 PD). Known gap (unpriced because both arms pass): our
`2♣` relay over partner's `1NT`, doubled and passed out, occurs on 911 boards
across the four cells (220 to 236 per cell of 1,638,400): 586 after partner's
`1NT` overcall (overcaller's Stayman, e.g. `(1♣) 1NT - 2♣ (X)`) and 325 after
the `1NT` rebid (XYZ, e.g. `1♦ - 1♠ - 1NT - 2♣ (X)`); the fix remains the
book's unauthored systems-on `(X)` tail (authored off for the overcall
2026-12-17, last section; the `1NT` rebid half is still open). Under the pre-registered rule's first
branch, `run` winning plain in all four cells is proposed to jdh8 as the
default; the flip is his decision and owes `scripts/smoke-identity.sh`
(expected identical for `american()`, as this is a ladder rule the net arm
never runs).

**Flipped (2026-12-09, jdh8).** Defaulting
`decision.instinct.doubled_artificial_runout` from off to on rests on
pueue 27 (`scripts/ab-doubled-artificial-runout.sh`,
`SEED_BASE=1796705556816458095`, 1,638,400 boards/arm/cell of
`american_instinct()` vs BBA): plain +0.0137 / +0.0180 / +0.0143 /
+0.0195 and PD +0.0131 / +0.0167 / +0.0138 / +0.0183 IMPs/board (none /
ns / ew / both), win 4/4 on both. Because
`doubled_splinter_runs_systems_on` (`tests/american_competition.rs`,
`competition.splinter_doubled = false`) shifted from passing
`1♠ - 4♣ (X)` out to signing off in `4♠`, the flip was first read as
moving `american()` off-default. That test pins the ladder arm
(`tests/common/mod.rs` re-exports `american_instinct` as `american`), so
it shows nothing about the shipped system; the `smoke-default` identity
is the check. It passed: pueue
33 (`smoke-runout`, `scripts/smoke-identity.sh 48cd4ddb`, this flip
alone, 400,000 boards, seed 1) is IDENTICAL, so the shipped `american()`
does not move. Of the sibling flips decided the same day,
`three_level_fit` moves `american()` (7 of 400,000, pueue 32) and
`three_level_double_floor` does not (pueue 34); both are held on their
gates. The flips were measured one at a time against the same
base, never together, so their combined worth is read at the next BBA
re-anchor.

## Doubled Stayman over 1NT overcalls (authored 2026-12-17)

**Auction and hole.** RHO doubles Stayman after our `1NT` overcall:
`(1t) 1NT - 2♣ (X)` or `(1t) 1NT - 2♣ - 2♦/2♥/2♠ (X)` (0-3 leading passes,
`t` = any suit). The
defensive book grafted only the uncontested `1NT` structure under the
overcall, so the overcaller's answer was the floor's; `2♣` reads 0+ in every
suit, and the ladder passes `2♣` doubled. Balancing `(1t) - - 1NT - 2♣ (X)` is unkeyed here and in
the systems-on graft. Package `nt-overcall-stayman-doubled`
(`src/bidding/american/defense/nt_stayman_doubled.rs`) reuses
`stayman_doubled_entries(key, agreements)` from
`competition/over_our_stayman.rs`, shared with our `1NT` opening (rows added
there change both). Being a book node, it moves `american()`, the ladder,
and Strawberry (`house.defensive`), pinned off in
`common::mirror_agreements`.

**Rule and answers.** Gated on `defense.nt_overcall_stayman_doubled` and
`decision.reading.nt_overcall_systems_on`; skips `(1♥)`/`(1♠)` under
`decision.reading.nt_overcall_gladiator`; ignores
`competition.competition_over_stayman`. Off compiles no rows. Overcaller
over `(X)`: `XX` 100 (5+ clubs, 5+ club HCP); with a club stopper, `2♥` 100
(4+ hearts), `2♠` 100 (4+ spades, <=3 hearts), `2♦` 50 (no 4-card major);
without a club stopper, `-` 25. Over `(X) - -`, responder re-asks `XX` (100,
4-card major, alert `comp:stayman-redouble`) or passes (10); over `XX -`,
overcaller uses `stayman_answers` (no Pass). After a bid, doubles strip and
the uncontested table runs; rejected hands pass without consulting the floor.
No new alert slug. Readings (knob on, both arms): `2♦` <=3 per major (not 4+
diamonds), `2♥`/`2♠` 4+, `XX` 5+ clubs, `2♣` stays 0+.

**Floor.** Left to the floor: Stayman overcalls, doubled transfers, their
further bids, passing business `XX`, and responder over `(X) - - XX - 2M`
(gap in both auctions; on the opening twin the floor raises `2♠` to `4♠`,
bids `3NT` over `2♥`, and passes `2♦` on 9 HCP).

**Evidence (trace, not a measurement).** Anchor `d7975402` (409,600 boards):
78 boards (40 deals), net minus ladder +450 plain / +330 PD IMPs.

**Knob, CLI, tests.** `defense.nt_overcall_stayman_doubled: bool` on
`DefenseKnobs` (default `false`); `bba-gen --ns-nt-overcall-stayman-doubled`
(absent from `ben-gen`, `ab-dump-sd`, `render-book`). Tests
(`nt_stayman_doubled/tests.rs`): `overcaller_answers_the_doubled_stayman`,
`the_stopperless_pass_is_re_asked_and_answered`,
`stayman_bidder_is_systems_on_over_the_answer`,
`the_siblings_stay_with_the_floor`, `the_answers_read_as_stayman`,
`their_answer_to_our_double_keeps_the_floor_reading`,
`the_gate_follows_the_systems_on_graft`; (`src/bidding/rows/tests.rs`):
`guarded_seat_checks_a_defensive_key`,
`guarded_rejects_a_flipped_defensive_sample`.

**A/B (`nt-overcall-stayman-doubled`).** `BOARDS=819200 scripts/queue-ab.sh
nt-overcall-stayman-doubled scripts/ab-nt-overcall-stayman-doubled.sh
ab-results/nt-overcall-stayman-doubled`: 819,200 boards/arm/cell vs BBA,
none/ns/ew/both, one seed; arms `ladder-off`, `ladder-on`, `net-off`,
`net-on`, gated on-vs-off diff pairs. Predicted: ~155 fired/ladder cell,
ladder plain +0.0005 to +0.0011 IMPs/board, `american()` ~0. Rule (delta
0.002, plain verdict; PD loss vs BBA recorded, no veto): ladder plain win
4/4 and `american()` plain non-inferior 4/4 proposes default-on to jdh8
(flip owes re-blessing `tests/fixtures/alert-sites.txt`, deciding `basic()`
with its diff test and `docs/system-variants.md`, and checking
`european_minors_opponents` in `examples/common/mod.rs`); both non-inferior
without ladder 4/4 stays off (wash); any plain loss stays off, trace worst
boards; else inconclusive, stays off.

**Smoke identity, read 2026-12-18.** pueue 5 `smoke-four-lanes`
(`scripts/smoke-identity.sh`, control `60892045`, candidate `a17d3d3d`, 400,000
boards, seed 1, both arms) returned IDENTICAL on `american()` and IDENTICAL on
`american_instinct()`. It covers four lanes committed default-off on
2026-12-17: doubled Stayman over our `1NT` overcall
(`nt_overcall_stayman_doubled`, which refactored the opening `1NT` package both
share), `xyz_minor_slam`, `responder_minor_retreat`, and bust jump to three
(`two_level_fit_jump_shortness`). This proves the refactor and the four knobs
at their defaults move no call.

**A/B read 2026-12-18: the ladder wins plain 4/4, `american()` is non-inferior 4/4.**

`pueue 6` (`nt-overcall-stayman-doubled`), snapshot `1c6d0182`,
`SEED_BASE=1797527307263463439`, 819,200 boards per arm per cell vs BBA.
Values are `on` minus `off` in IMPs/board, 95% half-width.

| pair | cell | fired | plain | PD | verdict plain/PD | IMPs plain/PD |
| --- | --- | ---: | ---: | ---: | --- | ---: |
| ladder | none | 132 | +0.0009 +-0.0002 | +0.0008 +-0.0002 | win/win | +727/+629 |
| ladder | ns | 139 | +0.0012 +-0.0003 | +0.0011 +-0.0003 | win/win | +958/+898 |
| ladder | ew | 135 | +0.0009 +-0.0002 | +0.0007 +-0.0003 | win/win | +721/+611 |
| ladder | both | 137 | +0.0011 +-0.0003 | +0.0010 +-0.0003 | win/win | +894/+833 |
| `american()` | none | 62 | +0.0001 +-0.0001 | +0.0001 +-0.0001 | non-inferior/win | +83/+118 |
| `american()` | ns | 69 | +0.0002 +-0.0002 | +0.0002 +-0.0002 | win/win | +182/+174 |
| `american()` | ew | 60 | +0.0001 +-0.0001 | +0.0001 +-0.0002 | non-inferior/non-inferior | +68/+95 |
| `american()` | both | 65 | +0.0002 +-0.0002 | +0.0002 +-0.0002 | win/non-inferior | +152/+139 |

Read-first check: isolation gate passed 8/8; they opened every divergent board,
and we bid differently first on every one. The four cells deal the same boards:
the ladder's 543 fired boards are 150 distinct deals (118 gain, 27 lose plain
over the cells), and `american()`'s 256 are 79 (43 gain, 32 lose). Clustered by
deal, pooled ladder plain is +0.0010 +-0.0002 and `american()` is
+0.00015 +-0.00014. Against prediction (about 155 fired per ladder cell and
+0.0005 to +0.0011 plain; about 0 on `american()`), the ladder measured 132 to
139 fired and +0.0009 to +0.0012 plain, and `american()` was slightly positive.

Ladder breakdown pooled over cells:

| slice | category | boards | plain / PD IMPs |
| --- | --- | ---: | ---: |
| by trigger | `2♣ (X)` | 521 | +3,200 / +2,881 |
| by trigger | answer doubled | 22 | +100 / +90 |
| by first call | `2♥` by overcaller | 199 | +1,024 / +768 |
| by first call | `2♠` by overcaller | 169 | +1,427 / +1,490 |
| by first call | `2♦` by overcaller | 139 | +769 / +681 |
| by first call | `XX` by overcaller | 14 | -20 / -58 |
| by first call | responder's call over the doubled answer | 22 | +100 / +90 |
| by what `off` did | played `2♣` doubled | 311 | +2,877 / +2,909 |
| by what `off` did | anything else | 232 | +423 / +62 |

The feared losers did not lose: overcaller's partner with exactly 8 HCP is 116
boards (+370 / +225) on the ladder and 111 (+117 / +120) on `american()`, and
the 232 boards where `off` escaped `2♣` doubled are still positive. The small
negatives are overcaller's `XX` on five good clubs (14 ladder boards,
-20 / -58) and, in `american()`, responder's first differing call `3♠` (26
boards, -78 / -104).

Coverage: 521 of 543 ladder boards are over a `1♣` opening, where the
overcaller has a club stopper, so the stopperless pass and the `XX` re-ask
never came up as the first differing call in either pair; that tail is
unpriced.

Verdict: the rule's first branch. Default-on is proposed to jdh8. The flip is
his and owes re-blessing `tests/fixtures/alert-sites.txt`, the `basic()` value
with its diff test and `docs/system-variants.md`, and a check of
`european_minors_opponents` in `examples/common/mod.rs`. Until then the knob
stays off.

**Flipped (2026-12-18, jdh8).** `defense.nt_overcall_stayman_doubled` now
defaults to `true`. Because it is a book node, both the ladder and
`american()` move; the A/B above is the evidence for both, and no smoke
identity applies. `bba-gen` flips `--ns-nt-overcall-stayman-doubled` to
`--no-ns-nt-overcall-stayman-doubled`, and the runner's `off` arms now pass
it. `Agreements::basic()` pins it off, like
`competition.competition_over_stayman`, its twin over our own `1NT` opening
(agent's default, reversible: one line in `basic()`). `Agreements::bws()`
inherits the new default; `strawberry()` shares the defensive book and moves
too, unmeasured there. The undeclared mirror book already pinned it off, and
`european_minors_opponents` in `examples/common/mod.rs` now does too, so BBA's
calls keep the reading both A/B arms ran with. The queued BBA re-anchor
(pueue 11) is of a pre-flip snapshot, so it does not include this flip.
