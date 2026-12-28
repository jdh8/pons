# Balancing takeout double

This file holds the trace, authoring, and queued A/B specification for
`balancing_double`, covering light takeout doubles in the pass-out seat `(1x)
- -` and advancer's adjusted jumps. It is part of [the deterministic
campaign](../ml-opt-out.md), and any "§N" reference inside it points to that
plan's sections.

## The balancing double: traced and authored (2026-12-12)

**Scope and method.** This trace used anchor snapshot `f5237c0c`
(`ab-results/anchor/2026-12-10-f5237c0c/`), 409,600 boards, vulnerabilities
none and both, reading `diff.floor.{none,both}.jsonl` (the net-minus-ladder
diff at one table) with an ad hoc script. It is a trace, not a measurement:
boards where both floors pass are not in the diff, and the continuations
after the double are the net's. The anchor predates the high-level double
flip, which does not touch this seat. This is the lead the section "The
ladder's high-level pass" named as the candidate next lead.

**The pair.** In the pass-out seat after their opening and two passes
(`(1x) - -` with any number of leading passes, and higher openings), the net
doubled where the ladder passed on 1,341 boards, +1,872 plain / +161 PD IMPs
for the net. Over a one-level suit opening: 962 boards, +869 plain / +235 PD.

| Their opening | Boards | Plain IMPs | PD IMPs |
| --- | ---: | ---: | ---: |
| `(1♥)` | 242 | +327 | +151 |
| `(1♣)` | 143 | +271 | +111 |
| `(1♦)` | 196 | +159 | -105 |
| `(1♠)` | 381 | +112 | +78 |

Higher openings were small and PD-flat or negative (`(2♠)` 89, +253 / -30;
`(1NT)` 45, +66 / -60) and were left alone. Shape decided: of the 962, the
643 with at most two cards in their suit and three or more in each other suit
carried +784 plain / +437 PD, while the other 319 carried +85 / -202 (207 of
them a 9 to 11 HCP hand with three cards in their suit: -29 / -142). On the
643, by the doubler's HCP:

| Doubler HCP | Boards | Plain IMPs | PD IMPs |
| --- | ---: | ---: | ---: |
| 11 | 176 | +305 | +212 |
| 10 | 143 | +245 | +168 |
| 9 | 164 | +99 | -39 |
| 8 | 114 | +126 | +136 |
| 7 | 35 | +2 | -53 |
| 6 or fewer | 11 | +7 | +13 |

By vulnerability the 9 to 11 band was even: none 270 boards, +327 / +151;
both 259, +331 / +150.

**Why the ladder passes.** Its shape takeout double asks 12 HCP in every
seat. The balancing seat after their one-level suit opening and two passes
(`(1x) - -`, with any number of leading passes) is unauthored book territory
by decision (`docs/defensive-overcalls.md`, "Out of scope": it stays with the
floor lever), and on the ladder arm the floor is the ladder. Standard theory:
the balancer bids partner's trapped values and doubles a king light; partner
gives the king back when he advances.

**Authored (default off).** One knob was added:
`decision.instinct.balancing_double: Option<u8>` on `InstinctProfile`,
default `None`, so the ladder and `american()` are byte-identical until it is
set. With `Some(n)`, over their one-level suit opening and two passes
(`(1x) - -`, with any number of leading passes), the ladder doubles on `n`
HCP with at most two cards in their suit and three or more in each other
suit. Rule weight is 90, the shape double's own weight; the existing 12-HCP
shape double is unchanged, so three-card holdings in their suit still double
at 12. Both sides are authored: under the knob the advancer of that double
(`(1x) - - X -`, with any number of leading passes, and also over their
redouble) gives the king back, jumping to four of a major on 14 points where
it asked 11 and bidding `3NT` on 16 HCP where it asked 13; cheapest-level
advances are unchanged. The reading follows the knob: our balancing double
reads as `n` points (capped at the direct seat's 11) where the natural walk
claimed 11, while the opponents' balancing doubles read as before. The double
names no suit and needs no alert. CLI: `bba-gen --ns-balancing-double HCP`;
no web toggle. It is a ladder rule the net arm never runs (section 4, first
row): they opened, so the node is defensive and the net answers under
`american()`. Tests: `balancing_double_doubles_light_in_the_pass_out_seat`
and `balancing_double_is_inert_under_the_net_floor`.

Examples: over `(1♥) - -`, `KJ84.93.AJ84.Q53` (11 HCP) doubles at `Some(11)`
and passes at `Some(12)` or `None`, while `KJ84.932.AJ8.Q53` (three hearts)
passes at `Some(9)`; over `(1♥) - - X -`, `AQ93.842.K93.A84` (13 HCP) bids
`1♠` under the knob where it jumped to `4♠`. Prior work, not the same thing:
the 2026-08-24 reading sweep (`docs/reading-drift-handoff.md`, parked as
`park/reading-takeout-double-seat`) lowered the reading of every balancing
double to 7 points under the net floor and lost plain at none. That changed
how a frozen net read a call it already made; this knob changes what the
ladder bids and lowers only the reading of our own double, only when the knob
is set.

**The A/B.** `scripts/ab-balancing-double.sh` was queued as pueue
`balancing-double`: ladder (`--our-floor american-instinct`) vs BBA, four
cells, 819,200 boards per arm per cell, one fresh seed, arms `base`, `b10`,
`b9`, `b8` (`--ns-balancing-double 10`, `9`, `8`). Each arm is read against
`base` and each step against the narrower arm. Plain DD is the verdict and PD
the guard, delta = 0.002 IMPs/board; the decision rule is pre-registered in
the runner's header (an arm that wins plain 4/4 is proposed as the default,
of several the widest whose step is no plain loss in any cell; the flip is
jdh8's and owes `scripts/smoke-identity.sh` with `default`). No prediction:
the trace sees only the boards the net chose, and its 643 boards are 0.16% of
the anchor, so the cells will be thin.

**Not authored.** The balancer's other actions were left alone. In the same
diff the net bid a suit at the two level in the pass-out seat or as a first
action over their one-level bid where the ladder passed on 849 boards, +1,497
plain / +1,007 PD (not cut further), and a balancing `1NT` was not traced.
Doubles of higher openings and three-card holdings in their suit below 12 HCP
stay passes.

**Measured (2026-12-12): all three arms win 4/4, `Some(8)` proposed.** Pueue 2
`balancing-double` (`scripts/ab-balancing-double.sh`, snapshot `572992ef`, the
tree of `68cb5824`, `SEED_BASE=1797077086689288514`) tested `base`, `b10`,
`b9`, and `b8` (`balancing_double = Some(10)`, `Some(9)`, `Some(8)`) on the
ladder arm (`--our-floor american-instinct`) against BBA at 819,200 boards per
arm per cell across four vulnerability cells (none / ns / ew / both; we sit
N/S, delta = 0.002 IMPs/board, plain DD the verdict, PD the guard). Under the
pre-registered rule, every arm wins plain in all four cells (and PD too), and
`b8` is the widest with no plain loss on its step over `b9`, so
`balancing_double = Some(8)` is proposed to jdh8 as the ladder default (arm
minus `base`, in IMPs/board with 95% half-width):

| arm | cell | plain | PD | fired | plain verdict / PD verdict |
| --- | --- | ---: | ---: | ---: | --- |
| `b10` | none | +0.0013 (0.0002) | +0.0014 (0.0003) | 708 | win / win |
| `b10` | ns | +0.0011 (0.0003) | +0.0011 (0.0004) | 712 | win / win |
| `b10` | ew | +0.0015 (0.0003) | +0.0017 (0.0004) | 708 | win / win |
| `b10` | both | +0.0013 (0.0003) | +0.0013 (0.0004) | 711 | win / win |
| `b9` | none | +0.0016 (0.0003) | +0.0018 (0.0004) | 1,039 | win / win |
| `b9` | ns | +0.0014 (0.0003) | +0.0014 (0.0004) | 1,063 | win / win |
| `b9` | ew | +0.0019 (0.0004) | +0.0021 (0.0005) | 1,039 | win / win |
| `b9` | both | +0.0016 (0.0004) | +0.0015 (0.0005) | 1,062 | win / win |
| `b8` | none | +0.0018 (0.0003) | +0.0021 (0.0004) | 1,317 | win / win |
| `b8` | ns | +0.0015 (0.0004) | +0.0015 (0.0005) | 1,344 | win / win |
| `b8` | ew | +0.0021 (0.0004) | +0.0024 (0.0005) | 1,316 | win / win |
| `b8` | both | +0.0017 (0.0005) | +0.0016 (0.0006) | 1,342 | win / win |

Steps (wider minus narrower, IMPs/board across none / ns / ew / both): `b9`
minus `b10` is plain +0.0003 / +0.0003 / +0.0003 / +0.0002 (half-width 0.0002
each; win 4/4) and PD +0.0004 / +0.0002 / +0.0004 / +0.0002 (win at none and
ew, non-inferior at ns and both) on 338 / 360 / 338 / 360 fired boards; `b8`
minus `b9` is plain +0.0002 / +0.0001 / +0.0002 / +0.0001 (half-width 0.0002
each; win at none and ew, non-inferior at ns and both) and PD +0.0003 /
+0.0001 / +0.0003 / +0.0002 (win at none and ew, non-inferior at ns and both)
on 290 / 293 / 289 / 292 fired boards.

Read-first check on `b8` minus `base` (four cells pooled, 5,319 divergent
boards, all after a balancing double):

- 4,915 part at the balancing double where `base` passes: +5,952 plain /
  +6,011 PD IMPs (+1.21 / +1.22 a board).
- 280 part at the advancer's call after a double both arms made (a doubler
  with 12 or more HCP), where the knob's advancer gives the king back: +37 /
  +219. Largest pairs: the arm passes where `base` jumps to `4♠` (38 boards,
  +139 / +215) or `4♥` (38, +38 / +81), and bids `1♠` where `base` jumps to
  `4♠` (52, +24 / +110).
- 124 part later in such an auction, on the lowered reading of the double:
  -226 / -42.

Breakdown of the 4,915 (boards, plain / PD IMPs):

- By cell: none 1,228, +1,467 / +1,625; ns 1,231, +1,328 / +1,209; ew 1,226,
  +1,670 / +1,846; both 1,230, +1,487 / +1,331.
- By their opening: `1♠` 1,811, +2,375 / +2,527; `1♥` 1,214, +1,588 / +1,793;
  `1♦` 1,160, +1,107 / +860; `1♣` 730, +882 / +831.
- By the doubler's HCP: 11: 1,346, +2,148 / +2,246 (+1.60 plain a board); 10:
  1,238, +2,121 / +1,929 (+1.71); 9: 1,266, +1,026 / +1,086 (+0.81); 8: 1,065,
  +657 / +750 (+0.62).
- By what followed: opener bid again 3,231, +3,463 / +5,298; they redoubled
  824, +97 / +278; partner passed the double for penalty 466, +1,270 / +80;
  the advance stood 204, +605 / -30; they bid over the advance 98, +211 /
  +228; we bid on 92, +306 / +157.

The trace's doubt about 9 HCP (PD-negative there) did not show up in the
measurement; every count from 8 to 11 gains on both scorers. The gain per
board falls with the count (+1.71 at 10, +0.62 at 8), and the run does not
bracket the edge: 7 was not an arm. A step below 8 would be worth at most
about 0.0001 IMPs/board at this rate, under what this run size resolves, so no
step run was queued. The penalty pass is a plain-only gain (+1,270 plain / +80
PD on 466 boards).

Status: nothing flips on this read; `balancing_double` stays `None`, `Some(8)`
is proposed, and the flip is jdh8's, owing `scripts/smoke-identity.sh` with
`default` (a ladder rule the net arm never runs, so `american()` is expected
identical).

**Flipped (2026-12-12, jdh8).** `decision.instinct.balancing_double` now
defaults to `Some(8)` on `InstinctProfile` (it was `None`), adopting the
proposal above. In pueue `balancing-double` (`scripts/ab-balancing-double.sh`,
ladder vs BBA, 819,200 boards/arm/cell, read 2026-12-12, commit `d92d5b9b`),
`b8` won plain DD and PD 4/4 against the old default (plain +0.0018 / +0.0015
/ +0.0021 / +0.0017 IMPs/board at none / ns / ew / both, PD +0.0021 / +0.0015
/ +0.0024 / +0.0016, over 5,319 divergent boards); `b10` and `b9` also won
4/4, and each wider step was no plain loss in any cell. In `bba-gen`,
`--ns-balancing-double HCP` now overrides only when given (`0` turns the light
double off), and `scripts/ab-balancing-double.sh` spells
`--ns-balancing-double 0` on its `base` arm so a rerun measures the same
pairs; `balancing_double_doubles_light_in_the_pass_out_seat` asserts the
default `Some(8)` and builds its off arm with `None`. `american_instinct()`
moves by design. Correction to the measured block's status line (which called
`american()` "expected identical"): the doubler's rule and the advancer's
jumps are ladder rules the net arm never runs
(`balancing_double_is_inert_under_the_net_floor`), but the reading is not
confined to the ladder; `Inferences` reads our own balancing double as 8
points under either floor, and a reading knob is a bidding knob under a neural
floor (`docs/reading-drift-handoff.md`), so `american()` can move wherever the
net itself doubles in that seat. Guard pueue `smoke-balancing-double`
(`scripts/smoke-identity.sh 5d45d52d ab-results/smoke-balancing-double 400000
default`) is queued, read owed; `MOVED` owes an `american()` pair
(`scripts/ab-default-flip-american.sh`). A re-anchor is queued behind it
(`scripts/anchor.sh`, its pueue label carrying this flip's sha): the fifth
worklist, the first since the high-level double and double-shape flips.

**Identity read (2026-12-13): `american()` moved.** The queued guard ran as
pueue 4 `smoke-balancing-double` (`scripts/smoke-identity.sh 5d45d52d
ab-results/smoke-balancing-double 400000 default`), candidate `a8225c79`
against `5d45d52d`, seed 1, `american()` in self-play, and returned MOVED
on 1,051 of 400,000 auctions (0.26%, exit 1; pueue shows Failed for the
verdict), the largest ladder-flip move so far (prior high: minor re-raise
969). All 1,051 followed `P* (1x) - - X`, where both builds made the net's
double; the lowered 8-point reading moved later calls. 757 parted at
advancer (512 at first call: 485 lower, 27 higher; 245 later) and 294 at
doubler (238 at second call: 170 higher, 68 lower; 56 later). Typical
shifts: `(1♠) - - X - 4♥` became `2♥` (31), `(1♦) - - X (1♠) X` became a
pass (24), and after `(1♠) - - X (2♠) - -` the doubler doubled again where
control passed (10). Final contracts changed on 914 (137 unchanged):
control reached a doubling-side game on 355 where candidate stopped in a
partscore (205) or defended theirs (150), versus 65 the reverse. Under the
project's rule, the owed plain-DD non-inferiority A/B is queued as pueue
`balancing-double-american` (`scripts/ab-default-flip-american.sh
ab-results/balancing-double-american --ns-balancing-double 0`), `american()`
against BBA, four cells, 819,200 boards per arm per cell, fresh seed (about
2,000 fired a cell); `flip` holds the old default, so `a8225c79` reads as
`base` minus `flip`. Default stays `Some(8)` meanwhile.

**Pair read (2026-12-13): non-inferior plain, a PD win 4/4 on `american()`;
`Some(8)` stands by the rule.** Pueue 0 `balancing-double-american`
(`scripts/ab-default-flip-american.sh ab-results/balancing-double-american
--ns-balancing-double 0`, `american()` shipped net-floor system vs BBA, four
vulnerability cells, 819,200 boards/arm/cell, `SEED_BASE=1797111972337374373`,
worktree snapshot `729b2339`: `8aa2dd6f` plus the then-uncommitted,
default-on, byte-identical `own_suit_preemptive_jump` knob) ran the old
default (off) as `flip` against `decision.instinct.balancing_double` flipped
to `Some(8)` on 2026-12-12 (`a8225c79`; smoke identity moved 1,051 of 400,000
`american()` auctions), so base minus `flip` is what the flip made. By cell
(none/ns/ew/both): 1,232/1,117/1,155/1,073 fired (4,577 of 3,276,800; 0.14%);
plain DD total IMPs (IMPs/board ± 95% half-width): +117 (+0.000143 ±0.000434),
+64 (+0.000078 ±0.000509), -61 (-0.000074 ±0.000495),
+5 (+0.000006 ±0.000551); PD: +792 (+0.000967 ±0.000523),
+897 (+0.001095 ±0.000629), +715 (+0.000873 ±0.000618),
+995 (+0.001215 ±0.000674); pooled +125 plain / +3,399 PD IMPs. Under the
pre-registered rule (delta 0.002 IMPs/board: plain win 4/4, or plain
non-inferior 4/4 with a PD win 4/4 -> the flip goes ahead), plain is a wash
and non-inferior 4/4 (worst lower bound -0.00057 at ew, well above -0.002),
PD wins 4/4 (every lower bound above 0), and no cell is void; the second
branch holds, so `Some(8)` stands on `american()`. Nothing is owed on this
flip; a revert would be jdh8's call and the data does not ask for one.
Read-first check: all 4,577 divergent boards follow our own balancing double
`P* (1x) - - X`, which both arms make (the net's double); the arms part later
on the 8-point reading, and none parts at an opponent's call. By who parts
first (boards, plain / PD IMPs, base minus `flip`): advancer 3,225
(-528 / +5,229), split into first call base lower 1,580 (+694 / +3,938; the
jump to game given back, e.g. `(1♠) - - X -` base `2♥` vs `flip` `4♥` 170
boards +237 / +678, `(1♥) - - X -` base `1♠` vs `4♠` 106 +140 / +421, base
pass, a penalty pass of the double, vs `4♥` over `(1♠)` 90 +422 / +600),
first call base passes where `flip` doubles or redoubles after opener rebids
379 (-483 / +776; e.g. `(1♣) - - X (1♥)` pass vs `X` 52 boards -195 / +124),
first call base higher 147 (+32 / -312), and advancer later 1,119
(-771 / +827); doubler 1,352 (+653 / -1,830), split into second call base
higher (acts again where `flip` passes or bids lower) 565 (+361 / -1,083),
second call different pass/double/redouble 316 (+297 / -664), second call
base lower 222 (-115 / +106), and doubler later 249 (+110 / -189). The two
halves pull opposite ways on each scorer: advancer's discount is
plain-flat-to-negative and strongly PD-positive (staying out of games that
perfect defence doubles), while doubler's extra second action gains plain
and loses PD. By final contract (base -> `flip`): `flip` reached our game
where base did not on 1,597 boards (+751 plain / +5,017 PD for base: the
games the old reading bid lose on balance); base reached our game where
`flip` did not on 305 (-20 / -878), matching the direction predicted by smoke
identity (355 of 1,051 games no longer reached, 65 newly reached). By their
opening: `1♠` 1,439 (+862 / +2,163), `1♦` 1,170 (-470 / +490), `1♥` 1,155
(-187 / +504), `1♣` 813 (-80 / +242); plain is positive only over `1♠`. By
doubler's seat from the dealer: fourth (dealer opened) 3,401 (-338 / +930),
first 592 (+204 / +1,243), second 491 (+107 / +909), third 93 (+152 / +317);
by diverging hand: South 2,435 (+169 / +1,660), North 2,142 (-44 / +1,739).
Unqueued lead (proposal only, not run): advancer's later calls (1,119 boards,
-771 plain) and pass-versus-double after opener's rebid (379, -483 plain) are
where the 8-point reading costs plain under the net floor; these are the
net's calls on a reading, so no ladder rule reaches them.

## The double after their raise is passed out: traced and authored (2026-12-22)

When they open one of a major, RHO raises to two, and it is passed round to
us with our side silent (`(1♥) - (2♥) - - ?`, any number of leading passes),
the ladder's shape double asks 12 HCP and at most three cards in their suit,
and bars a flat 4333 below 15 HCP. The existing `balancing_double` (default
`Some(8)`) covers only `(1x) - -`. Authored and queued at jdh8's request
(2026-12-22).

### Anchor trace (`f2627ded`)

Snapshot `ab-results/anchor/2026-12-21-e77719c3` (the sixteenth anchor,
`f2627ded`; the directory carries the unsigned twin `e77719c3`), 204,800
boards a cell in cells none and both (409,600 in all), is read in net minus
ladder IMPs (plain / PD) on contract-divergent boards charged to the first
divergent call. Where the net doubles in this seat and the ladder passes:

- All: 155 boards, +218 / +139 (none 115, +181 / +170; both 40, +37 / -31).
- By shape: 4333 95 boards, +172 / +118; 4432 44, +41 / +15; 4441 15,
  +1 / +3.
- By HCP: 10: 7 boards; 11: 41 (+60 / +42); 12: 23 (+20 / +16); 13: 39
  (+85 / +71); 14: 44 (+67 / +5); 15: 1.
- At none by cards in their major: three 58 boards, +109 / +107; two 24,
  +40 / +49; one 11, +11 / +14; four 21, +17 / -3 (the four-card holdings are
  not authored).

### Knob authored

Added to `InstinctProfile`:
`decision.instinct.balancing_double_over_raise: Option<u8>`, default `None`
and byte-identical while off. `Some(n)` doubles on `n` HCP with at most three
cards in their major and three or more in each other suit. Rule weight 90,
the shape double's. Both sides are authored: under the knob the advancer of
any double in that seat (`(1♥) - (2♥) - - X - ?`) gives a king back exactly
as it does facing `balancing_double`: four of a major on 14 points where it
asked 11, `3NT` on 16 HCP where it asked 13, cheapest-level advances
unchanged. The give-back also binds on the ladder's own 12-HCP doubles in the
seat. The queued floor is 11, the count the reader already gives a defensive
side's first double, so no reading changes; both rules are ladder rules, so
the net arm (`american()`) never runs them and cannot move. Minor-suit raises
(which may be forcing) and four cards in their major keep the old rules. Not
authored: a floor below 11 (it would need the reading lowered, and a reading
knob moves `american()` too, as `balancing_double` did). Example:
`KJ84.932.AJ8.K53` (12 HCP, 4=3=3=3) passes `(1♥) - (2♥) - -` on the ladder
and doubles under `Some(11)`; facing it `AQ93.842.K93.Q84` bids `2♠` where
the forced advance jumped to `4♠`.

- CLI: `bba-gen --ns-balancing-double-over-raise <HCP>`.
- Test: `balancing_double_over_raise_doubles_a_flat_hand`.

### A/B `balancing-double-over-raise` (queued 2026-12-22)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-balancing-double-over-raise.sh` (results in
`ab-results/balancing-double-over-raise`, about 3 hours); the verdict is owed
and is read with `/pueue`. Ladder vs BBA (`--our-floor american-instinct` on
both arms), one fresh seed, 1,638,400 boards per arm per cell, four cells
(none, ns, ew, both), arms `base` and `d11` (`Some(11)`). Plain DD is the
verdict and PD the guard, delta 0.002 IMPs/board, a scorer's verdict is its
worst cell; against BBA a PD loss is recorded and is no veto.

Upper-bound prediction from the trace (the net picks its hands and plays its
own continuations): fires on about 0.04% of boards (about 600 a cell);
+0.0009 / +0.0008 IMPs/board at none and ew, +0.0002 / -0.0002 at ns and
both; plain half-width about 0.0002.

Pre-registered decision rule (in the runner's header, agent's proposal; jdh8
may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- `d11` wins plain 4/4: `Some(11)` is proposed.
- `d11` wins plain at none and ew and is plain non-inferior at ns and both:
  `Some(11)` is still proposed, with the vulnerable cells recorded.
- `d11` wins plain at none and ew and loses at ns or both: a not-vulnerable
  form is offered as a follow-up, and the knob stays `None`.
- Otherwise: stays `None`, a recorded opt-in; a plain loss at none or ew owes
  a trace first.

### A/B `balancing-double-over-raise`: read 2026-12-23

**Setup.** Pueue 8 `balancing-double-over-raise`, queue snapshot `b641ef6a` (a
worktree snapshot of the authoring, not a main commit), runner
`scripts/ab-balancing-double-over-raise.sh`, `SEED_BASE=1797968517552374859`,
ladder (`american_instinct()`) vs BBA, 1,638,400 boards per arm per cell across
four cells in 3.2 hours. Arms: `base` (knob `None`: the shape double, 12 HCP
and no flat hand) and `d11` (`balancing_double_over_raise = Some(11)`).

**Read-first check.** Held. Of 4,048 divergent boards, 3,990 part at the double
in the pass-out seat after `P* (1M) - (2M) - -`, where `d11` doubles and `base`
passes. The other 58 (12 / 17 / 12 / 17 at none / ns / ew / both) part at
advancer's call over `base`'s own double (`(1♠) - (2♠) - - X - ?`), where the
give-back bids three (or two) of a suit for `base`'s four of a major; reported
apart, they score -25 / -11 at none, -22 / +15 at ns, -20 / +1 at ew, and
-32 / -10 at both (plain / PD), all inside their half-widths (+-43 to +-68
plain). Nothing else diverges. Among the doubles, the hands are 4333 on 11 to
14 HCP, 4432 with a doubleton in their major on exactly 11, and a singleton in
their major on exactly 11 (`base` already doubles the last two classes at 12).

**Results.** IMPs/board (+- is the 95% half-width; tool verdicts at delta
0.002). Positive IMPs favor `d11`; fired counts divergent boards.

Cell | Fired | Plain | PD | IMPs (plain / PD) | Verdicts
--- | ---: | ---: | ---: | ---: | ---
none | 1,000 | +0.0007 +-0.0001 | +0.0010 +-0.0002 | +1,204 / +1,652 | win / win
ns | 1,028 | +0.0001 +-0.0002 | -0.0005 +-0.0002 | +175 / -867 | non-inferior / loss
ew | 996 | +0.0008 +-0.0002 | +0.0013 +-0.0002 | +1,379 / +2,156 | win / win
both | 1,024 | -0.0000 +-0.0002 | -0.0005 +-0.0002 | -37 / -791 | non-inferior / loss

Total IMPs: +2,721 / +2,150 (plain / PD) on 4,048 divergent boards. The whole
plain gain is where we are not vulnerable; vulnerable, plain is flat and PD
loses.

**Breakdown.** The 3,990 doubles only. "nv" pools none and ew (1,972 boards);
"vul" pools ns and both (2,018 boards). IMPs are plain / PD, with the plain
half-width in parentheses where given.

By shape:

Shape | nv (boards; plain / PD) | vul (boards; plain / PD)
--- | ---: | ---:
4333 | 1,277; +1,877 (+-268) / +2,491 | 1,305; +146 (+-352) / -1,311
4432 | 617; +908 (+-183) / +1,233 | 629; +220 (+-230) / -404
Singleton in their major | 78; -157 (+-115) / +94 | 84; -174 (+-120) / +52

By cards in their major this is the same split: three cards is the 4333 class,
two the 4432 class, and one the singleton class. The singleton class loses
plain in both groups; it is mostly over hearts (singleton heart: 21 boards a
cell, -80 / -71 / -104 / -96 plain at none / ns / ew / both; singleton spade:
18 to 21 boards a cell, +5 / -8 / +22 / +1).

By their major, per cell:

Cell | Spades (boards; plain / PD) | Hearts (boards; plain / PD)
--- | ---: | ---:
none | 510; +547 (+-165) / +651 | 478; +682 (+-143) / +1,012
ns | 524; -156 (+-230) / -846 | 487; +353 (+-180) / -36
ew | 507; +630 (+-195) / +874 | 477; +769 (+-180) / +1,281
both | 522; -289 (+-253) / -817 | 485; +284 (+-206) / +36
vul pooled | 1,046; -445 (+-342) / -1,663 | 972; +637 (+-273) / +0

The vulnerable loss is the double of their spade raise, which commits us to the
three level; over hearts, where `2♠` is available, the double gains plain
vulnerable too and is PD flat.

By HCP:

HCP | nv (boards; plain / PD) | vul (boards; plain / PD)
--- | ---: | ---:
11 | 1,100; +1,149 / +1,970 | 1,121; -115 (+-327) / -925
12 | 322; +524 / +547 | 324; +105 / -269
13 | 306; +476 / +616 | 313; +82 / -327
14 | 244; +479 / +685 | 260; +120 / -142

By how `d11`'s auction ended:

`d11` auction ending | nv (boards; plain / PD) | vul (boards; plain / PD)
--- | ---: | ---:
Theirs at three | 1,487; +3,104 / +4,928 | 904; +1,634 / +2,474
Theirs at four | 28; +79 / +124 | 25; +64 / +108
Their two doubled | 38; -224 / 0 | 38; -224 / 0
Ours at two undoubled | 41; +62 / -45 | 179; +299 / -167
Ours at two doubled | 1; -12 / -12 | 1; -14 / -14
Ours at three undoubled | 124; +97 / -321 | 557; -41 / -2,022
Ours at three doubled | 253; -478 / -856 | 310; -1,501 / -2,010
Ours at four or higher | - | 4; -25 / -32

The double gains by pushing them to three (1,487 boards nv, 904 vul). Not
vulnerable, BBA bids on over our advance on three boards in four; when we are
vulnerable it lets us play far more often (557 undoubled three-level contracts
against 124) and doubles more (310 against 253), and our doubled three-level
contracts cost three times as much (-1,501 against -478 plain). The passed
double of their two (advancer passes the double, 38 boards in each group) loses
224 plain in each.

By advancer's call over the double (opener passed on all but 5 boards):

Call | nv (boards; plain / PD) | vul (boards; plain / PD)
--- | ---: | ---:
`2♠` | 401; +780 / +1,114 | 407; +670 / +421
`3♣` | 715; +1,122 / +1,450 | 735; +197 / -600
`3♦` | 408; +500 / +634 | 416; +7 / -475
`3♥` | 405; +433 / +591 | 422; -458 (+-222) / -1,009
pass | 38; -224 / 0 | 38; -224 / 0

**Against the prediction.** The anchor-trace upper bound predicted about 0.04%
fired (about 600 a cell), +0.0009 / +0.0008 IMPs/board (plain / PD) at none and
ew, and +0.0002 / -0.0002 at ns and both. Measured: 0.06% fired (about 1,000 a
cell), with none +0.0007 / +0.0010, ew +0.0008 / +0.0013, ns +0.0001 / -0.0005,
and both -0.0000 / -0.0005. The knob fires more often than the net did (it
doubles every qualifying hand; the net picked) and holds the not-vulnerable
bound; vulnerable, the sign pattern is as predicted and the PD loss is larger.

**Verdict.** `d11` wins plain at none and ew and is plain non-inferior at ns
and both (lower bounds -0.0001 and -0.0002, above -delta). That triggers the
pre-registered rule's second branch: `balancing_double_over_raise = Some(11)`
is still proposed to jdh8, with the vulnerable cells recorded. The PD loss at
ns and both is recorded; against BBA it is no veto. The knob stays `None` until
jdh8 decides.

**What is owed.** The flip is jdh8's and owes `scripts/smoke-identity.sh` with
`default`. Nothing is queued. Recorded, not authored (priced from the same
jsonl, post hoc, so each would owe a fresh-seed A/B before it ships):

- A form that keeps the double not vulnerable and, vulnerable, only over the
  heart raise: it would drop the vulnerable spade boards (-156 +-230 / -846 at
  ns, -289 +-253 / -817 at both) and leave ns +353 +-180 / -36 and both
  +284 +-206 / +36 from the doubles (plain / PD), turning the two vulnerable
  cells from flat into plain gains with PD flat.
- Dropping the 11-HCP singleton class (162 boards, -331 / +146 plain / PD over
  four cells) is a smaller repair; the loss is over hearts.
- Not-vulnerable only (the rule's third branch, not triggered): it would keep
  +2,628 / +3,818 (plain / PD) of the doubles and give up +192 / -1,663.

### The double after their raise is passed out, flipped 2026-12-23

Decided 2026-12-23 by jdh8 on the rule's second branch:
`balancing_double_over_raise = Some(11)` (was `None`) is the default. After
`P* (1M) - (2M) - -`, the pass-out seat doubles on 11 HCP with at most three
cards in their major and three or more in each other suit, and the advancer
of any double in that seat gives a king back (four of a major on 14 points,
`3NT` on 16 HCP); e.g., `KJ84.932.AJ8.K53` doubles `(1♥) - (2♥) - -`. A/B
`balancing-double-over-raise` (1,638,400 boards a cell, four cells, ladder vs
BBA) carried it: `d11` plain +0.0007 +-0.0001 / +0.0001 +-0.0002 /
+0.0008 +-0.0002 / -0.0000 +-0.0002 at none / ns / ew / both (win at none and
ew, non-inferior at ns and both), PD +0.0010 +-0.0002 / -0.0005 +-0.0002 /
+0.0013 +-0.0002 / -0.0005 +-0.0002 (win at none and ew, loss at ns and
both).

Recorded trade-off: the vulnerable PD loss is no veto against BBA; it is all
the double of their spade raise (1,046 boards, -445 plain / -1,663 PD), while
over their heart raise the double gains plain vulnerable (972 boards,
+637 / +0). jdh8 chose to flip as measured; a form that doubles vulnerable
only over the heart raise is a recorded follow-up, not authored, and would
owe its own fresh-seed A/B.

The ladder arms (`american_instinct()`, `strawberry_instinct()`) move by
design; `american()` was expected not to. Identity run `smoke-balancing-flips`
(pueue 15, `scripts/smoke-identity.sh f754bfe4 ab-results/smoke-balancing-flips
400000 default`, seed 1, this flip and
`balancing_overcall_over_notrump_vulnerable` on together), read 2026-12-23:
**MOVED on 23 of 400,000** `american()` auctions (0.006%). All 23 part at
the advancer's first call over the net's own double of `P* (1M) - (2M) - -`
(12 over the heart raise, 11 over the spade raise), none at the double and
none after `(1NT) - -`: the advancer's give-back
(`advancing_a_balancing_double`) binds whoever doubled. On all 23 the
control jumped to four of the other major; the candidate bids three of it
(7), a minor at the three level (11), `2♠` (3) or passes the double (2).
The four-level contract is gone on 22 of the 23: our game on 18 (now a
partscore of ours on 9, theirs at `3♥` on 8, their `2♥` doubled on 1),
their `4♠` over our `4♥` on 4; the other board reaches `4♥` a round later. This refutes the runner header's "no
reading moves and `american()` cannot": no reading moved, the advance did.
The `american()` pair it owed is read below
(`balancing-double-over-raise-american`: plain non-inferior 4/4, a small plain
loss at ns and ew); the default stays `Some(11)` until jdh8 decides. The next BBA anchor is queued behind it as
`anchor-balancing-flips`; it covers all five flips of 2026-12-23 (these two,
`opener_redouble`, `overcall_raise_over_raise`, `free_notrump_suit_rebid`). `None`
restores the old behavior.

### A/B `balancing-double-over-raise-american`: read 2026-12-23

**Setup.** pueue 20, runner `scripts/ab-default-flip-american.sh` with
`--ns-balancing-double-over-raise 0`, queue snapshot `5b365957` (a worktree
snapshot on `39231d9f`), `SEED_BASE=1798018026226655295`, `american()` (net
floor) vs BBA, 1,638,400 boards per arm per cell across four cells. `flip` is
the old default (`None`), `base` the shipped `Some(11)`; every number below is
`base - flip`, so positive favours the flip made on 2026-12-23.

**Read-first check.** All 148 divergent boards (70 deals; the cells share the
seed) part at advancer's first call over our double of `P* (1M) - (2M) - -`;
none elsewhere, none at the double. `flip` bids a game (four of the other
major 141, `3NT` 7), `base` bids something lower. 148 fired against about 90 a
cell predicted.

**Results.** IMPs/board +- 95% half-width, total IMPs plain/PD, and 95%
interval sign:

Cell | Fired | Plain | PD | IMPs (P/PD) | 95% CI
--- | ---: | ---: | ---: | ---: | ---
none | 57 | -0.000033 +-0.000056 | +0.000024 +-0.000069 | -54/+39 | flat/flat
ns | 45 | -0.000101 +-0.000074 | -0.000055 +-0.000081 | -165/-90 | loss/flat
ew | 32 | -0.000060 +-0.000046 | -0.000056 +-0.000059 | -99/-92 | loss/flat
both | 14 | -0.000041 +-0.000042 | -0.000037 +-0.000047 | -67/-61 | flat/flat

Total -385 / -204; clustered by deal, -385 +-282 plain and -204 +-321 PD.
Every plain lower bound is above -0.0002, far above -delta (0.002): plain
non-inferior 4/4, but below zero at `ns` and `ew`.

**Breakdown.** Counts are boards; totals are plain / PD.

Their major: `1♥` 88 (-161 / +15); `1♠` 60 (-224 / -219).

Over | `flip` -> `base` | Boards | Plain | PD
--- | --- | ---: | ---: | ---:
`1♠` | `4♥` -> `3♥` | 44 | -135 | -129
`1♠` | `4♥` -> `3♣` | 13 | -62 | -63
`1♠` | `4♥` -> `pass` | 3 | -27 | -27
`1♥` | `4♠` -> `2♠` | 32 | -2 | +68
`1♥` | `4♠` -> `3♣` | 26 | -60 | -15
`1♥` | `4♠` -> `3♦` | 19 | -46 | -1
`1♥` | `4♠` -> `pass` | 4 | -34 | -34
`1♥` | `3NT` -> `3♦` | 4 | -32 | -20
`1♥` | `3NT` -> `3♣` | 3 | +13 | +17

- Who bought it (`flip` -> `base`): us->them 75 (-267/-41); us->us 40
  (+68/+107); them->them 32 (-187/-258); them->us 1 (+1/-12).
- Advancer HCP: 9: 11 (-16/-17); 10: 63 (-269/-220); 11: 50 (-80/-34);
  12: 17 (-1/+70); 13: 7 (-19/-3).
- Doubler's cards in the other major (advancer's suit): 4: 105 (-400/-283);
  3: 40 (+1/+55); other: 3 (+14/+24).

**Trace.** On the jump to `4♠` that became a minor (the trace owed on the
smoke's 8 boards: 4 of `3♣` and 4 of `3♦`), the A/B has 45 boards on 24 deals
(-106 / -16). On all 45 advancer holds exactly four spades and a longer minor
(5 cards: 36; 6 cards: 7; 7 cards: 2). The game jump (weight 145) is denied
under 14 points, and the cheapest new suit scores a five-card minor at 110
against a four-card major at 105, so advancer bids three of the minor and the
spade suit is never named; they buy it on 33 of the 45, where `flip`'s `4♠`
was ours on 35. Same class over `1♠`: `4♥` -> `3♣`, 13 boards on 5 deals, all
four hearts and five clubs.

**Mechanism.** The give-back (`advancing_a_balancing_double`) raises
advancer's game jump from 11 to 14 points and `3NT` from 13 to 16 HCP. It was
built for the balancing double of `(1x) - -` on 8 HCP, which borrows a king.
This double starts at 11 HCP, one below the shape double's 12, so it borrows
about a point and the give-back returns a king. In `american()` the double is
the net's own, and the knob changes nothing but the give-back. The ladder A/B
already carried the same sign on an independent seed: its 58 give-back boards
over `base`'s own double score -99 +-112 plain / -5 +-128 PD, while its 3,990
doubles score +2,820 +-557 / +2,155 +-671. So the double is the gain and the
give-back is the leak.

**Verdict.** By the runner's pre-registered rule this is the "anything else"
branch (no plain win 4/4, no PD win 4/4). By that letter the default goes
back; keep-or-revert is jdh8's and the default stays `Some(11)` until then.
The cost of keeping it on `american()` is 0.00006 IMPs/board pooled.

**What is owed.** Price the give-back apart from the double on the ladder (arm
`Some(11)` with the give-back off for this seat). With it off, `american()`
returns to its pre-flip auctions, so the ladder's gain could be kept without
this loss.

### The give-back facing the double of their raise: knob authored (2026-12-23)

The `american()` read above traced its loss to the advancer's give-back, not
to the double. On the ladder the give-back is priced only over the old 12-HCP
shape doubles (58 boards, -99 +-112 / -5 +-128 plain / PD); facing the new
doubles (11 HCP, or 4333) it was never priced apart.

- **Knob**: `decision.instinct.balancing_double_over_raise_give_back: bool`,
  default `true` (byte-identical). `false` keeps the double of
  `P* (1M) - (2M) - -` on `balancing_double_over_raise` HCP and drops the
  give-back for that seat: advancer jumps to four of the other major on 11
  points instead of 14, `3NT` on 13 HCP instead of 16. Example:
  `AQ93.842.K93.Q84` answers `(1♥) - (2♥) - - X -` with `4♠`, not `2♠`. The
  give-back facing the 8-HCP balancing double of `(1x) - -` is untouched. No
  reading moves.

- **On `american()`**: `false` should restore the auctions from before the
  2026-12-23 flip, since the knob moves nothing else there.

- **CLI and test**: `bba-gen --ns-no-balancing-double-over-raise-give-back`;
  test `balancing_double_over_raise_doubles_a_flat_hand`.

- **A/B**: `balancing-double-give-back` queued 2026-12-23 through
  `scripts/queue-ab.sh`; runner `scripts/ab-balancing-double-give-back.sh`,
  results in `ab-results/balancing-double-give-back`; read 2026-12-24
  (below). Ladder vs BBA, arms `base` and `nogb`, 1,638,400 boards per arm
  per cell, four cells, one fresh seed.

- **Prediction**: `nogb` plain-positive over the old shape doubles, sign open
  over the new ones; 50 to 150 fired a cell, so the pooled sum decides.

- **Pre-registered rule** (agent's proposal; jdh8 may replace it before the
  read):
  1. `nogb` plain non-inferior 4/4, no cell's plain 95% interval wholly below
     0, and pooled plain sum above 0: `false` is proposed to jdh8.
  2. Otherwise the give-back stays on the ladder and jdh8 chooses between
     keeping `Some(11)` with the recorded `american()` loss and `None`.
  A flip is jdh8's and owes `scripts/smoke-identity.sh` with `default`.

- **Related**: `balancing_double_over_weak_two` (pueue 26, `w10`) carries the
  same give-back on a 10-HCP double, so read its give-back boards apart with
  this result in mind.

### A/B `balancing-double-give-back`: read 2026-12-24

**Setup.** pueue 27 `balancing-double-give-back`, runner
`scripts/ab-balancing-double-give-back.sh`, queue snapshot `229999f9` (the
unsigned twin of the authoring commit `233d0cf0`),
`SEED_BASE=1798083066368958790`. Ladder (`american_instinct()`) vs BBA,
1,638,400 boards per arm per cell, four cells, 3.5 hours. Arms: `base`
(default: the double on 11 HCP, give-back on) and `nogb`
(`--ns-no-balancing-double-over-raise-give-back`). Every number below is
`nogb - base`, plain DD / perfect defense (PD), so negative favours the
give-back.

**Read-first check.** Held. All 339 divergent boards (87 deals; the cells
share the seed) part at advancer's first call over our double of
`P* (1M) - (2M) - -`: `nogb` jumps to four of the other major on every one,
and `base` bids lower (two or three of the other major 206, three of a minor
133). No `3NT` board, none at the double, none elsewhere. 82 to 87 fired a
cell, inside the predicted 50 to 150.

**Results.** IMPs/board +- 95% half-width, total IMPs plain/PD, and tool
verdicts at delta 0.002 (plain/PD):

Cell | Fired | Plain | PD | IMPs (P/PD) | Verdict (P/PD)
--- | ---: | ---: | ---: | ---: | ---
none | 84 | -0.000044 +-0.000061 | -0.000161 +-0.000084 | -72/-264 | non-inferior/loss
ns | 87 | -0.000085 +-0.000087 | -0.000219 +-0.000109 | -140/-359 | non-inferior/loss
ew | 82 | -0.000048 +-0.000061 | -0.000184 +-0.000095 | -79/-302 | non-inferior/loss
both | 86 | -0.000065 +-0.000081 | -0.000178 +-0.000109 | -106/-292 | non-inferior/loss

Total -397 / -1,217; clustered by deal -397 +-446 plain, -1,217 +-598 PD. No
cell's plain interval lies wholly below 0 (ns is the closest, upper bound
+0.000002); the PD interval is below 0 in every cell.

**Breakdown.** Counts are boards; totals are plain / PD.

Over | `nogb` -> `base` | Boards | Plain | PD
--- | --- | ---: | ---: | ---:
1♠ | 4♥ -> 3♥ | 120 | -38 | -269
1♠ | 4♥ -> 3♦ | 32 | +22 | -72
1♠ | 4♥ -> 3♣ | 30 | +16 | -7
1♥ | 4♠ -> 2♠ | 86 | -181 | -457
1♥ | 4♠ -> 3♣ | 41 | -106 | -230
1♥ | 4♠ -> 3♦ | 30 | -110 | -182

- Their major: `1♥` 157 (-397/-869); `1♠` 182 (0/-348).
- Doubler's class: 11 HCP not 4333: 119 (-152/-434); 4333 under 15 HCP: 172
  (-239/-662); old 12-HCP shape double: 48 (-6/-121). Every class splits
  about evenly across the four cells (4333: 42, 45, 41, 44; 11 HCP: 30, 30,
  29, 30; old: 12 each) with the same sign in each.
- Class by major: 4333 over `1♥` 85 (-275/-505), over `1♠` 87 (+36/-157);
  11 HCP over `1♥` 60 (-129/-344), over `1♠` 59 (-23/-90); old over `1♥` 12
  (+7/-20), over `1♠` 36 (-13/-101).
- Doubler's HCP: 11: 211 (-479/-1,036); 12: 78 (-14/-168); 13: 33 (+34/+1);
  14: 17 (+62/-14).
- Doubler's cards in the other major (advancer's suit): 4: 151 (+105/-239);
  3: 176 (-422/-854); 2: 12 (-80/-124).
- Advancer's HCP: 9: 8 (+67/+30); 10: 128 (+101/-167); 11: 199 (-517/-1,052);
  12: 4 (-48/-28).
- Advancer's cards in the other major: four 271 (-575/-1,255); five 68
  (+178/+38).
- Who bought it (`nogb` -> `base`): us->us 155 (-364/-725); us->them 135
  (-185/-810); them->them 45 (+179/+338); them->us 4 (-27/-20).

**Mechanism.** The sign is the opposite of the `american()` pair's (pueue 20:
the give-back cost -385 / -204 on 148 boards there). There the double is the
net's own; here 291 of the 339 boards face a double the knob itself added (11
HCP or a flat 4333), and those are where the game jump fails: the loss sits
on the 11-HCP doubler (-479 of -397 plain) and where the doubler holds only
three cards in advancer's major (-422), i.e. a 4-3 fit at the four level.
Facing four-card support, or with five cards in advancer's hand, the jump is
plain-positive. Over the old 12-HCP shape doubles the give-back is flat plain
(-6 on 48 boards; the earlier ladder slice priced the give-back at
-99 +-112 on 58 boards, also flat). So on the ladder the
give-back pays for the doubles the knob adds, and the prediction
"plain-positive over the old shape doubles" did not hold: flat.

**Verdict.** Second branch of the pre-registered rule: the pooled plain sum
is not above 0 (-397 +-446), though `nogb` is plain non-inferior 4/4 and no
cell loses plain outright. The give-back stays on the ladder;
`balancing_double_over_raise_give_back` stays `true`. PD loss 4/4 is recorded
(against BBA, no veto) and points the same way. jdh8's choice remains between
keeping `balancing_double_over_raise = Some(11)` with the recorded
`american()` loss (0.00006 IMPs/board pooled) and `None`.

**What is owed.** jdh8's keep-or-revert. Post hoc, not authored: a give-back
that binds only when it can matter (a jump to four of the other major asks
five cards, or the give-back binds only on a four-card suit) might keep the
ladder's gain; on `american()` it would need its own pair, because there the
loss was concentrated where the doubler held four cards in advancer's suit
(105 boards, -400 / -283), the opposite slice. No run is queued for it.

**Decided 2026-12-25.** jdh8 keeps `balancing_double_over_raise = Some(11)`
and `balancing_double_over_raise_give_back = true` ("Decisions as
recommended"). Recorded trade-off: on `american()` the give-back over the
net's own double costs 0.00006 IMPs/board pooled (-385 plain / -204 PD IMPs
on 148 boards of 6,553,600, plain non-inferior 4/4, below zero at ns and ew),
accepted for the ladder's gain (the double won plain at none and ew, +0.0007
and +0.0008 IMPs/board, non-inferior at ns and both). The keep-or-revert
question is closed.

## The double after their preempt is passed out: traced and authored (2026-12-23)

When their weak two or three-level opening is passed round to us
(`(2♥) - - ?`, `(3♦) - - ?`), partner passed over the preempt and may hold
an opening bid with no call. The ladder's shape double asks 12 HCP over the
weak two, and `three_level_double_floor` (15 HCP, binding in every seat)
stops it over the three-level opening. Picked off the seventeenth worklist,
authored, and queued after jdh8 asked for more queued work (2026-12-23).

### Anchor trace (`1a11529b`)

Snapshot `ab-results/anchor/2026-12-23-d19fad2b` (the seventeenth anchor,
`1a11529b`; the directory carries the unsigned twin `d19fad2b`), 204,800
boards a cell in cells none and both (409,600 in all), is read in net minus
ladder IMPs (plain / PD) on contract-divergent boards charged to the first
divergent call.

Over a passed-out weak two, the net doubles where the ladder passes on 185
boards, +450 / -46 (none 120, +308 / -29; both 65, +142 / -17):

- Authored shape (at most two cards in their suit, three or more in each
  other suit) on 10 or 11 HCP: 134 boards, +330 / -86 (none 83, +241 / -52;
  both 51, +89 / -34). Of the 134: a singleton or void 99, +249 / -42; a
  doubleton 35, +81 / -44; 10 HCP 71, +129 / -20; 11 HCP 63, +201 / -66;
  over `2♠` 61, +209 / -27; over `2♥` 41, +109 / -23; over `2♦` 32,
  +12 / -36.
- On 9 HCP with the shape: 18 boards, +44 / +37 (not authored).
- Three cards in their suit: 18 boards, +51 / -10 (not authored).
- Reverse pair (ladder doubles, net passes): 88 boards, +63 / +441 for the
  net, so the ladder's own doubles in this seat already lose to perfect
  defense.

Over a passed-out three-level opening, the net doubles where the ladder
passes on 100 boards, +306 / +43:

- On 12 to 14 HCP, the band only the floor of 15 stops: 58 boards,
  +218 / +34 (none 35, +124 / +10; both 23, +94 / +24; over `3♦` 31,
  +162 / +94; over `3♣` 10, +8 / -44; over `3♥` 8, +27 / -13; over `3♠` 9,
  +21 / -3).
- Under 12 HCP: 38 boards, +46 / +1 (not authored).
- The direct seat is not touched: there the same pair (`(3x) X` against a
  pass) is 294 boards, +517 / -447.

Also recorded, not authored: `(4M) - - X` on 15 HCP or more, 27 boards,
+148 / +25.

### Knobs authored

Two knobs added to `InstinctProfile`, both `Option<u8>`, default `None`, and
byte-identical while off:

- `decision.instinct.balancing_double_over_weak_two`: `Some(n)` doubles on
  `n` HCP with at most two cards in their suit and three or more in each
  other suit after `P* (2♦) - -`, `(2♥) - -`, or `(2♠) - -` (their `2♣` is
  left alone), at the shape double's weight (90). The advancer of any double
  in that seat gives the king back as it does facing `balancing_double`:
  four of a major on 14 points instead of 11, `3NT` on 16 HCP instead of 13.
  Example: `KJ84.9.AT83.Q532` (10 HCP) passes `(2♥) - -` on the ladder and
  doubles under `Some(10)`; facing it, `AQ93.842.K93.Q84` bids `2♠`, not
  `4♠`. No reading moves: the reader gives every defensive double 11 points.
  The give-back keys on the auction, so it also binds on the net's own
  double in `american()`: as with `balancing_double_over_raise`, a flip owes
  the identity run and, if it reads MOVED, an A/B on the `american()` pair.
- `decision.instinct.balancing_double_over_three`: `Some(n)` puts `n` in the
  place of `three_level_double_floor` after `P* (3x) - -`; the shape
  double's own 12 HCP and shape still bind, and the two three-level shape
  gates stay. No give-back: it is the double the ladder made in every seat
  before the floor of 15. Example: `AQ84.AJ83.9.Q532` (13 HCP) passes
  `(3♦) - -` on the ladder and doubles under `Some(12)`. Ladder-only, no
  reading change; `american()` cannot move.
- CLI: `bba-gen --ns-balancing-double-over-weak-two <HCP>`,
  `--ns-balancing-double-over-three <HCP>`.
- Test: `balancing_double_over_a_preempt_borrows_from_partner`.

### A/B `balancing-double-over-preempt` (queued 2026-12-23)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-balancing-double-over-preempt.sh` (results in
`ab-results/balancing-double-over-preempt`); the verdict is owed and is read
with `/pueue`. Ladder vs BBA (`--our-floor american-instinct` on every arm),
one fresh seed, 1,638,400 boards per arm per cell, four cells (none, ns, ew,
both), arms `base`, `w10` (`balancing_double_over_weak_two` at 10), and
`t12` (`balancing_double_over_three` at 12), each read against `base`. Plain
DD is the verdict and PD the guard, delta 0.002 IMPs/board, a scorer's
verdict is its worst cell; against BBA a PD loss is recorded and is no veto.

Upper-bound prediction from the trace (the net picks its hands and plays its
own continuations; each knob acts on every hand of its class): `w10`
+0.0008 / -0.0002 IMPs/board, fired above the net's 0.03% of boards; `t12`
+0.0005 / +0.0001, fired above 0.014%; plain half-width about 0.0002.

Pre-registered decision rule, each arm judged alone (in the runner's header,
agent's proposal; jdh8 may replace it before the read; a flip is jdh8's and
owes `scripts/smoke-identity.sh` with `default`):

- Wins plain 4/4: its value is proposed.
- Wins plain at none and ew and is plain non-inferior at ns and both: still
  proposed, the vulnerable cells recorded.
- Wins plain at none and ew and loses at ns or both: a not-vulnerable form
  is offered as a follow-up and the knob stays `None`.
- Otherwise: stays `None`, a recorded opt-in; a plain loss at none or ew
  owes a trace of the worst boards by class first.

### A/B `balancing-double-over-preempt`: read 2026-12-24

**Setup.** Pueue 26 `balancing-double-over-preempt`, queue snapshot `14cd95d2`
(the unsigned twin of the authoring commit `cd442cda`), runner
`scripts/ab-balancing-double-over-preempt.sh`, `SEED_BASE=1798065978566990611`.
Ladder (`american_instinct()`) vs BBA, 1,638,400 boards per arm per cell, four
cells, 4.7 hours. Arms: `base` (both knobs `None`: 12 HCP over a weak two, 15
over a three-level opening), `w10`
(`balancing_double_over_weak_two = Some(10)`), `t12`
(`balancing_double_over_three = Some(12)`), each read against `base`. Numbers
"a / b" are plain DD / perfect-defense (PD).

**Read-first check.** Held. `t12`: all 1,698 divergent boards part at the
double in the pass-out seat after `P* (3x) - -`, where `base` passes. `w10`:
6,196 of 6,867 part at the double after `P* (2x) - -` where `base` passes; the
other 671 part at advancer's call over a double both arms make
(`P* (2x) - - X -`), the give-back binding on `base`'s own doubles, and are
reported apart. No other class.

**Results.** IMPs/board, 95% half-widths, tool verdicts at delta 0.002.

| Pair | Cell | Fired | Plain | PD | IMPs (plain / PD) | Verdicts (plain / PD) |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| w10 - base | none | 1,560 | +0.0016 +-0.0003 | -0.0001 +-0.0002 | +2,658 / -112 | win / non-inferior |
| w10 - base | ns | 1,805 | +0.0011 +-0.0003 | +0.0002 +-0.0003 | +1,804 / +267 | win / non-inferior |
| w10 - base | ew | 1,682 | +0.0015 +-0.0003 | -0.0006 +-0.0003 | +2,447 / -1,006 | win / loss |
| w10 - base | both | 1,820 | +0.0011 +-0.0003 | -0.0003 +-0.0003 | +1,776 / -490 | win / non-inferior |
| t12 - base | none | 459 | +0.0005 +-0.0002 | -0.0004 +-0.0002 | +831 / -628 | win / loss |
| t12 - base | ns | 410 | +0.0002 +-0.0002 | -0.0006 +-0.0002 | +319 / -917 | win / loss |
| t12 - base | ew | 450 | +0.0005 +-0.0002 | -0.0006 +-0.0002 | +787 / -936 | win / loss |
| t12 - base | both | 379 | +0.0001 +-0.0002 | -0.0008 +-0.0002 | +192 / -1,268 | non-inferior / loss |

Pooled over four cells (6,553,600 boards): `w10` +8,685 / -1,341 IMPs on 6,867
boards (+0.00133 +-0.00015 / -0.00020 +-0.00013); `t12` +2,129 / -3,749 IMPs
on 1,698 boards (+0.00032 +-0.00009 / -0.00057 +-0.00010). Against the
upper-bound prediction: `w10` (+0.0008 / -0.0002) came in above it on plain
and on it on PD, firing on 0.10% to 0.11% of boards against the net's 0.03%;
`t12` (+0.0005 / +0.0001) came in under it on plain and with the opposite sign
on PD, firing on 0.02% to 0.03% against 0.014%.

**Breakdown, `w10`.** Two classes, pooled:

- The double (`base` passes): 6,196 boards, +8,968 / -2,045
  (+0.00137 +-0.00014 / -0.00031 +-0.00011).
- The give-back on `base`'s own doubles: 671 boards, -283 / +704
  (-0.00004 +-0.00006 / +0.00011 +-0.00007).

The double by cell (IMPs/board over 1,638,400); the double alone is a plain
win in every cell:

| Cell | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| none | 1,451 | +0.00157 +-0.00024 | -0.00023 +-0.00018 |
| ns | 1,581 | +0.00135 +-0.00024 | +0.00022 +-0.00023 |
| ew | 1,574 | +0.00135 +-0.00031 | -0.00087 +-0.00023 |
| both | 1,590 | +0.00120 +-0.00029 | -0.00037 +-0.00026 |

The double, slices (pooled, 6,196 boards):

| Slice | Bucket | Boards | IMPs (plain / PD) |
| --- | --- | ---: | ---: |
| Their suit | `2♠` | 2,715 | +3,042 / -1,326 |
| Their suit | `2♥` | 2,135 | +3,352 / -454 |
| Their suit | `2♦` | 1,346 | +2,574 / -265 |
| HCP | 10 | 3,003 | +4,437 / -710 |
| HCP | 11 | 2,922 | +4,318 / -1,209 |
| HCP | 12 (`base` did not double) | 271 | +213 / -126 |
| Cards in their suit | void | 151 | +351 / +82 |
| Cards in their suit | singleton | 1,953 | +3,582 / +1,528 |
| Cards in their suit | doubleton | 4,092 | +5,035 / -3,655 |
| Ending | their weak two doubled and passed out | 2,245 | +3,605 / +0 |
| Ending | ours at the two level | 505 | +1,013 / -308 |
| Ending | ours at the three level | 1,522 | +1,542 / -3,248 |
| Ending | ours at the four level or higher | 485 | +995 / -1,422 |
| Ending | theirs higher | 1,439 | +1,813 / +2,933 |

The anchor trace had `2♦` flat; here it is the best per board. 40% of the
plain gain is partner passing the double for penalties, on which PD reads
+0. The PD loss is the doubleton hands and our three-level contracts. The
short hands (void or singleton, 2,104 boards, +3,933 / +1,610) gain on both
scorers.

The give-back (671 boards; `base` bid -> `w10` bid):

| Slice | Bucket | Boards | IMPs (plain / PD) |
| --- | --- | ---: | ---: |
| Our vulnerability | not vulnerable | 217 | +317 / +686 |
| Our vulnerability | vulnerable | 454 | -600 / +18 |
| Call (`base` -> `w10`) | game -> pass (the double left in) | 146 | +679 / +845 |
| Call (`base` -> `w10`) | game -> two of the same major | 208 | +136 / +647 |
| Call (`base` -> `w10`) | `4♥` -> `3♥` | 158 | -505 / -291 |
| Call (`base` -> `w10`) | `3NT` -> three of a minor | 86 | -503 / -500 |
| Call (`base` -> `w10`) | game -> another suit | 73 | -90 / +3 |
| Their suit | `2♠` | 275 | -516 / -132 |
| Their suit | `2♥` | 209 | +68 / +384 |
| Their suit | `2♦` | 187 | +165 / +452 |

The give-back costs plain where we are vulnerable (-0.00018 +-0.00011 over
3,276,800 boards), the same direction as on the raise double (pueue 27
`balancing-double-give-back` prices that one; no switch exists for this one).

**Breakdown, `t12`.** 1,698 boards, all the double:

| Slice | Bucket | Boards | IMPs (plain / PD) |
| --- | --- | ---: | ---: |
| Our vulnerability | not vulnerable | 909 | +1,618 / -1,564 |
| Our vulnerability | vulnerable | 789 | +511 / -2,185 |
| Their suit | `3♣` | 266 | +521 / -41 |
| Their suit | `3♦` | 436 | +195 / -828 |
| Their suit | `3♥` | 432 | +340 / -1,491 |
| Their suit | `3♠` | 564 | +1,073 / -1,389 |
| HCP | 12 | 623 | +181 / -1,863 |
| HCP | 13 | 521 | +1,014 / -668 |
| HCP | 14 | 554 | +934 / -1,218 |
| Cards in their suit | void | 77 | +114 / -28 |
| Cards in their suit | singleton | 514 | +1,550 / -166 |
| Cards in their suit | doubleton | 1,107 | +465 / -3,555 |
| Ending | their preempt doubled and passed out | 233 | +683 / +0 |
| Ending | ours at the three level | 583 | -156 / -3,049 |
| Ending | ours at the four level or higher | 494 | -55 / -2,381 |
| Ending | theirs higher undoubled | 152 | +243 / +375 |
| Ending | theirs higher doubled | 236 | +1,414 / +1,306 |

By our vulnerability (IMPs/board over 3,276,800): not vulnerable
+0.00049 +-0.00012 / -0.00048 +-0.00013; vulnerable +0.00016 +-0.00013 /
-0.00067 +-0.00015. By cell (IMPs/board over 1,638,400): doubleton plain is
none +0.00026 +-0.00012 (307), ns -0.00006 +-0.00014 (254),
ew +0.00022 +-0.00014 (301), both -0.00014 +-0.00015 (245); void or singleton
plain is none +0.00025 +-0.00009 (152), ns +0.00025 +-0.00012 (156),
ew +0.00026 +-0.00012 (149), both +0.00025 +-0.00012 (134), with PD -0.00001,
+0.00001, -0.00007, -0.00005 (all within +-0.00012). The plain gain is the
short hands (591 boards, +1,664 / -194), a plain win in every cell with PD
flat; the doubleton hands carry the whole PD loss and no plain gain where we
are vulnerable. This split is post hoc.

**Verdict.** `w10`: plain win 4/4, the rule's first branch:
`balancing_double_over_weak_two = Some(10)` is proposed to jdh8. PD is
non-inferior at none, ns and both and a loss at ew (-0.0006 +-0.0003); against
BBA a PD loss is recorded and is no veto. A flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default` and, if it reports MOVED, the
`american()` pair (the give-back binds on the net's own double).

`t12`: plain win at none, ns and ew, non-inferior at both; the rule's second
branch: `balancing_double_over_three = Some(12)` is proposed, the vulnerable
cells recorded. Flag for jdh8: PD is a loss in all four cells and exceeds the
plain gain (+2,129 / -3,749 pooled). Recorded, not authored: a form asking a
singleton or void in their suit (591 boards, +1,664 / -194), post hoc and owed
a fresh seed.

### The double after their weak two is passed out, flipped 2026-12-24

On 2026-12-24 jdh8 set `decision.instinct.balancing_double_over_weak_two` to
`Some(10)` (was `None`; `None` restores the old behavior, and in `bba-gen`,
`--ns-balancing-double-over-weak-two 0` turns it off). After
`P* (2♦ / 2♥ / 2♠) - -`, the pass-out seat doubles on 10 HCP with at most two
cards in their suit and three or more in each other suit, and the advancer of
any double in that seat gives a king back (four of a major on 14 points, `3NT`
on 16 HCP); `KJ84.9.AT83.Q532` doubles `(2♥) - -`.

Measured on `american_instinct()` against BBA (1,638,400 boards a cell, four
cells) in A/B `balancing-double-over-preempt`, `w10` passed under the
pre-registered rule's first branch: plain +0.0016 +-0.0003 / +0.0011 +-0.0003 /
+0.0015 +-0.0003 / +0.0011 +-0.0003 at none / ns / ew / both (win 4/4), PD
-0.0001 +-0.0002 / +0.0002 +-0.0003 / -0.0006 +-0.0003 / -0.0003 +-0.0003
(non-inferior at none, ns and both, loss at ew); +8,685 / -1,341 IMPs (plain /
PD) on 6,867 boards. Recorded trade-offs: the PD loss at ew, no veto against
BBA; the hands with a doubleton in their suit are +5,035 / -3,655 on 4,092
boards; the give-back on doubles the old default already made costs plain where
we are vulnerable (454 boards, -600 / +18).

`balancing_double_over_three` was not flipped and stays `None`. `t12` won plain
at none, ns and ew and was non-inferior at both, but lost PD in all four cells
by more than the plain gain (+2,129 / -3,749 on 1,698 boards); the plain gain
was the hands with a void or singleton in their suit (591 boards,
+1,664 / -194). jdh8 chose to hold it for a singleton-or-void form on a fresh
seed (A/B `balancing-double-over-three-short`).

The ladder arms (`american_instinct()`, `strawberry_instinct()`) move by
design. `american()` also moves: the advancer's give-back keys on the auction
and binds on the net's own double of `(2x) - -`, as it did for the raise
double on 2026-12-23. Identity run `smoke-preempt-flips`
(`scripts/smoke-identity.sh 1ab2ef51 ab-results/smoke-preempt-flips 400000
default`, seed 1, both 2026-12-24 flips on together; pueue 30, read
2026-12-24) reported **MOVED on 168 of 400,000** `american()` auctions
(0.042%). All 168 part at the advancer's first call over the net's own double
of `P* (2x) - -` (their `2♦` 62, `2♠` 57, `2♥` 49); none at the double (the
give-back only), and none in the auction of the other 2026-12-24 flip
(`overcall_raise_over_weak_two_raise`, the raise over their raised weak two),
which therefore did not move `american()`.

On 146 of the 168 the control jumped to four of a major and on 22 it bid
`3NT`; the candidate bids two of the major (57), passes the double (55), bids
three of the major (27), a three-level minor (28: 21 of them from `3NT`), or
`2NT` (1). The final contract is unchanged on 38 of the 168, and their weak two is
doubled and passed out on 50.
On the ladder the same give-back class (671 boards over doubles both arms
made) was -283 / +704 plain / PD, with the leave-in (game -> pass) its
gaining part (146 boards, +679 / +845). Owed: the `american()` pair vs BBA,
with `--ns-balancing-double-over-weak-two 0` as the old-default arm through
`scripts/ab-default-flip-american.sh` (the form of
`balancing-double-over-raise-american`); queued 2026-12-24 as
`balancing-double-over-weak-two-american` (1,638,400 boards a cell, four
cells, fresh seed), read 2026-12-26 in the next section. The default stays
`Some(10)` until jdh8 decides.

### A/B `balancing-double-over-weak-two-american`: read 2026-12-26

**Setup.** pueue 36, runner `scripts/ab-default-flip-american.sh` with
`--ns-balancing-double-over-weak-two 0`, queue snapshot `a3b75ffe`,
`SEED_BASE=1798182309945885194`, `american()` (net floor) vs BBA, 1,638,400
boards per arm per cell across four cells. `flip` is the old default (`None`),
`base` the shipped `Some(10)`; every number below is `base - flip`, so
positive favours the flip made on 2026-12-24.

**Read-first check.** All 1,430 divergent boards (703 deals; the cells share
the seed) part at advancer's first call over the net's own double of
`P* (2x) - -` (their `2♦` 510, `2♠` 467, `2♥` 453); none elsewhere, none at
the double. `flip` bids a game (`4♥` 643, `4♠` 580, `3NT` 207); `base` passes
the double (418), bids two of a major (441), `3♥` (233), a three-level minor
(336), or `2NT` (2). 245 to 489 fired a cell against about 650 predicted.
Final contract is unchanged on 58.

**Results.** IMPs/board +- 95% half-width, total IMPs plain/PD, and 95%
interval sign:

Cell | Fired | Plain | PD | IMPs (P/PD) | 95% CI
--- | ---: | ---: | ---: | ---: | ---
none | 314 | +0.000234 +-0.000134 | +0.000566 +-0.000153 | +384/+928 | win/win
ns | 489 | -0.000425 +-0.000223 | +0.000034 +-0.000248 | -697/+55 | loss/flat
ew | 245 | +0.000270 +-0.000147 | +0.000485 +-0.000157 | +442/+794 | win/win
both | 382 | -0.000195 +-0.000202 | +0.000067 +-0.000220 | -319/+110 | flat/flat

Total -190 / +1,887; clustered by deal, -190 +-910 plain and +1,887 +-1,004
PD. Every plain lower bound is above -0.00065, above -delta (0.002): at delta
0.002 the diff tool reads `flip - base` as plain `loss` at `none`, `win` at
`ns`, `loss` at `ew`, and `non-inferior` at `both`, so `base - flip` is a
plain win at `none` and `ew`, a loss at `ns` (interval wholly below 0), and
non-inferior at `both`. The sign follows our vulnerability: not vulnerable
(`none`, `ew`) 559 boards (+826 / +1,722); vulnerable (`ns`, `both`) 871
boards (-1,016 / +165).

**Breakdown.** Counts are boards; totals are plain / PD.

Their suit (not vulnerable, then vulnerable): `2♦` 210 (+418/+707), 300
(-307/+109); `2♥` 177 (+204/+563), 276 (-235/+142); `2♠` 172 (+204/+452),
295 (-474/-86).

`flip` -> `base` | Boards | Plain | PD
--- | ---: | ---: | ---:
`4♠` -> `pass` | 210 | +460 | +881
`4♥` -> `pass` | 208 | +329 | +666
`4♠` -> `2♠` | 297 | -34 | +580
`4♥` -> `3♥` | 233 | -2 | +331
`4♥` -> `2♥` | 136 | +49 | +266
`4♠` -> `3♣` | 49 | -13 | -15
`4♥` -> `3♣` | 29 | -6 | +27
`4♥` -> `3♦` | 29 | -45 | -41
`4♠` -> `3♦` | 24 | -179 | -174
`4♥` -> `2♠` | 8 | +20 | +24
`3NT` -> `3♣` | 119 | -474 | -396
`3NT` -> `3♦` | 86 | -291 | -252
`3NT` -> `2NT` | 2 | -4 | -10

- The leave-in (game -> `pass`, 418 boards, +789 / +1,547) is the gaining
  part, as on the ladder: not vulnerable 222 (+788 / +1,207), vulnerable 196
  (+1 / +340). Advancer holds four cards of their suit on 344 (+337 / +999)
  and five on 74 (+452 / +548).
- The major game given up for a bid (805 boards): -210 plain / +998 PD.
- `3NT` given up (207 boards, -769 / -658): advancer 13 HCP 92 (-266 / -207),
  14 HCP 113 (-499 / -441), 15 HCP 2 (-4 / -10); not vulnerable 72
  (-313 / -322), vulnerable 135 (-456 / -336). It loses in every slice, on
  both scorings.
- Without the `3NT` boards the knob is +579 plain / +2,545 PD on 1,223.
- Who bought it (`flip` -> `base`): us->us 878 (-750 / +99); us->them 529
  (+802 / +2,027); them->them 18 (-178 / -175); them->us 5 (-64 / -64).
- Major-game jumps by advancer HCP, not vulnerable: 10: 24 (+146/+180);
  11: 195 (+528/+942); 12: 149 (+319/+579); 13: 119 (+146/+343). Vulnerable:
  9: 23 (-74/-50); 10: 109 (-100/+8); 11: 311 (-62/+426); 12: 169 (+25/+264);
  13: 124 (-349/-147).

**Mechanism.** With `balancing_double_over_weak_two` on, advancer of any
double in the pass-out seat after their weak two gives a king back: four of a
major asks 14 points instead of 11, `3NT` 16 HCP instead of 13. In
`american()` the double is the net's own, so the knob changes only the
give-back. Two halves carry opposite signs. Over the major jump the give-back
is right when not vulnerable (the leave-in collects and a thin game gains
little) and about flat to negative when vulnerable, where the
game bonus pays for the thin game. Over `3NT` it is wrong everywhere: the
hand has 13 or 14 HCP and a stopper, no invitation exists (`2NT` 2 boards),
and the fallback is a three-level minor on what may be four cards. The ladder
A/B (`balancing-double-over-preempt`, independent seed) priced the same class
the same way: `3NT` -> three of a minor 86 boards, -503 / -500, inside a
give-back that was -283 / +704 on 671 boards, vulnerable 454 (-600 / +18).

**Verdict.** By the runner's pre-registered rule this is the "anything else"
branch (neither plain win 4/4, nor plain non-inferior 4/4 with PD win 4/4). By
that letter the default goes back; keep-or-revert is jdh8's and the default
stays `Some(10)` until then. The pooled cost of keeping it on `american()` is
0.00003 IMPs/board plain, inside its interval, against a PD gain of 0.00029.

**What is owed.** Price the notrump half apart: a knob for the `3NT`
threshold facing this double (16 HCP today; 13 is no give-back), measured on
both arms; both A/Bs agree it is the losing part. If it wins, the weak-two
give-back would keep only its major half, and the vulnerable major half could
then be re-read on the same runs.

### The notrump give-back facing the double of their weak two: knob authored and queued (2026-12-26)

The `american()` pair read 2026-12-26 (section above) split the weak-two
give-back in two. The major half pays: the leave-in is +789 / +1,547 plain /
PD on 418 boards. The notrump half loses: `3NT` given up for a three-level
minor is -769 / -658 on 207 boards (13 HCP 92 boards -266 plain, 14 HCP 113
boards -499; a loss at either vulnerability). The ladder A/B
`balancing-double-over-preempt` had the same class at -503 / -500 on 86
boards, on an independent seed. Under 16 HCP the advancer holds a stopper and
has no notrump invitation, so the hand falls to three of a minor. Neither run
priced this half apart.

Knob: `decision.instinct.balancing_double_over_weak_two_notrump_give_back`
(`bool`, default `true`), inert while `balancing_double_over_weak_two` is
`None`, so the default is byte-identical. With the parent on, `false` drops
the give-back on `3NT` only (13 HCP and a stopper, as facing any takeout
double) facing a double of `P* (2♦ / 2♥ / 2♠) - -`; four of a major still
asks 14 points, the give-backs facing the one-level balancing double and the
double of their raise are untouched, and there is no reading change. Example:
`K93.KJ4.AQ93.J42` (14 HCP, heart stopper) answers `(2♥) - - X -` with `3NT`
under `false`, a minor under the default; `AQ93.842.K93.Q84` still bids `2♠`.
CLI: `bba-gen --ns-no-balancing-double-over-weak-two-notrump-give-back`.
Test: `balancing_double_over_a_preempt_borrows_from_partner`.

A/B `weak-two-notrump-give-back` is queued through `scripts/queue-ab.sh`
(runner `scripts/ab-weak-two-notrump-give-back.sh`, results in
`ab-results/weak-two-notrump-give-back`): both arms vs BBA in one run on one
fresh seed, 819,200 boards per arm per cell, four cells; arms `abase` /
`anong` on `american()` and `lbase` / `lnong` on the ladder
(`--our-floor american-instinct`). Prediction: `nong` plain-positive on both
arms at every vulnerability; about 25 fired a cell on `american()` and about
10 on the ladder, so single cells will not resolve and the pooled sum decides.

Pre-registered rule (in the runner's header, agent's proposal; jdh8 may
replace it before the read; a flip is jdh8's; `american()` moves by design
under a flip and this run is its A/B, so the identity run would be a record
of how many boards move, not a gate). Per arm, `nong - base`, interval of the
pooled sum clustered by deal:

- Both arms plain non-inferior 4/4, no cell's plain interval wholly below 0,
  pooled plain interval above 0: `false` is proposed.
- One arm so, the other with a pooled plain interval that holds 0: `false` is
  proposed with that arm's wash recorded as a trade-off.
- Otherwise (either arm's pooled plain sum below 0 with its interval
  excluding 0, or a cell lost): the knob stays `true`, opt-in.

Read below.

### A/B `weak-two-notrump-give-back`: read 2026-12-26

**Setup.** Pueue 47, queue snapshot `4b21316e` (the authoring commit; the
queue froze its unsigned twin `d2bd5801`), runner `scripts/ab-weak-two-notrump-give-back.sh`,
`SEED_BASE=1798248395698436845`, vs BBA, 819,200 boards per arm per cell,
four cells, 3.3 hours. Knob
`decision.instinct.balancing_double_over_weak_two_notrump_give_back` (default
on): after `P* (2x) - - X -` the advancer bids `3NT` on 16 HCP instead of 13.
Arms: on `american()` (the net floor) `abase` (as shipped) and `anong` (knob
off); on the ladder (`american_instinct()`) `lbase` and `lnong`. Each pair is
`nong - base`: positive means turning the notrump give-back off gains.

**Read-first check.** Held on both arms. Every divergent board (128 on
`american()`, 197 on the ladder) parts at the advancer's first call over the
double of `P* (2x) - -`, where `nong` bids `3NT` and `base` bids lower. None
parts elsewhere.

**Results.** Per-cell deltas (`nong - base`):

| Arm | Cell | Fired | Plain IMPs | PD IMPs | Plain IMPs/board | Verdicts plain / PD |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| `american()` | none | 25 | +55 | +32 | +0.0001 +-0.0001 | non-inferior / non-inferior |
| `american()` | ns | 44 | -17 | -106 | -0.0000 +-0.0001 | non-inferior / non-inferior |
| `american()` | ew | 20 | +73 | +64 | +0.0001 +-0.0001 | win / non-inferior |
| `american()` | both | 39 | +25 | -41 | +0.0000 +-0.0001 | non-inferior / non-inferior |
| ladder | none | 38 | +91 | +58 | +0.0001 +-0.0001 | win / non-inferior |
| ladder | ns | 61 | +217 | +141 | +0.0003 +-0.0002 | win / non-inferior |
| ladder | ew | 35 | +117 | +96 | +0.0001 +-0.0001 | win / win |
| ladder | both | 63 | +283 | +233 | +0.0003 +-0.0002 | win / win |

Pooled by deal over four cells (3,276,800 boards an arm; half-widths from
per-deal sums):

| Arm | Rows (deals) | Plain IMPs | Plain IMPs/board | PD IMPs | PD IMPs/board |
| --- | ---: | ---: | ---: | ---: | ---: |
| `american()` | 128 (61) | +136 +-251 | +0.00004 +-0.00008 | -51 +-299 | -0.00002 +-0.00009 |
| ladder | 197 (87) | +708 +-343 | +0.00022 +-0.00010 | +528 +-380 | +0.00016 +-0.00012 |

Against the prediction (`nong` plain-positive on both arms at every
vulnerability; about 25 fired a cell on `american()` and 10 on the ladder),
the ladder is positive in every cell at four to six times the predicted count
(35 to 63 a cell), while `american()` is positive in three cells and -17 at
`ns`, with a pooled sum a third of what the earlier runs' `3NT`-given-up
slices implied (-769 on 207 boards at twice the boards).

**Breakdown.** On the ladder every slice with ten or more boards is positive
on plain. On `american()` the one losing class is the 13 HCP `3NT` when we
are vulnerable facing a 10 or 11 HCP double (the net's own light doubles):
13 HCP vulnerable 64 boards -63 / -202; doubler 10 or 11 HCP 68 boards
-108 / -274. With `nong`, 106 of `american()`'s 128 boards and 193 of the
ladder's 197 end in our `3NT`.

| Slice | Bucket | `american()` boards (plain / PD) | ladder boards (plain / PD) |
| --- | --- | ---: | ---: |
| Their suit | 2♦ | 24 (-31 / -119) | 24 (+43 / +13) |
| Their suit | 2♥ | 56 (+79 / +5) | 69 (+302 / +238) |
| Their suit | 2♠ | 48 (+88 / +63) | 104 (+363 / +277) |
| Base's call | 3♣ | 36 (+109 / +69) | 79 (+240 / +152) |
| Base's call | 3♦ | 34 (+50 / +16) | 64 (+319 / +275) |
| Base's call | 3♥ | 18 (-7 / -20) | 19 (+85 / +96) |
| Base's call | 2♥ | 11 (-18 / -61) | 10 (+13 / -7) |
| Base's call | 2♠ | 27 (+2 / -55) | 20 (+56 / +22) |
| Base's call | 2NT | 2 (+0 / +0) | 5 (-5 / -10) |
| Advancer's HCP | 13 | 96 (+21 / -156) | 131 (+344 / +206) |
| Advancer's HCP | 14 | 30 (+115 / +105) | 61 (+369 / +332) |
| Advancer's HCP | 15 | 2 (+0 / +0) | 5 (-5 / -10) |
| 13 HCP by our vulnerability | not vulnerable | 32 (+84 / +46) | 52 (+135 / +95) |
| 13 HCP by our vulnerability | vulnerable | 64 (-63 / -202) | 79 (+209 / +111) |
| Doubler's HCP | 10 or 11 | 68 (-108 / -274) | 141 (+349 / +194) |
| Doubler's HCP | 12 or more | 60 (+244 / +223) | 56 (+359 / +334) |
| Who bought it (nong / base) | ours / ours | 109 (+105 / -11) | 189 (+677 / +519) |
| Who bought it (nong / base) | ours / theirs | 12 (-21 / -95) | 4 (+7 / -15) |
| Who bought it (nong / base) | theirs / ours | 5 (+36 / +41) | 3 (+18 / +18) |
| Who bought it (nong / base) | theirs / theirs | 2 (+16 / +14) | 1 (+6 / +6) |

**Verdict.** Pre-registered rule, second branch. The ladder passes: plain
non-inferior 4/4 (a win in all four by the tool), no cell below 0, pooled
plain interval above 0 (+708 +-343). `american()`'s pooled plain interval
holds 0 (+136 +-251) with no cell lost. `false` is proposed to jdh8, with
`american()`'s wash recorded as the trade-off (its PD is -51 +-299, also a
wash). The flip is jdh8's; `american()` moves by design and this run is its
A/B, so the flip owes `scripts/smoke-identity.sh` only as a count of moved
boards.

This read is also the one jdh8 hung the keep-or-revert of
`balancing_double_over_weak_two = Some(10)` on (2026-12-26, "let's wait for
47"): on `american()` that flip's only footprint is this give-back, whose
pair read `base - flip` -190 +-910 / +1,887 +-1,004 (plain / PD); with the
notrump half off, `american()` recovers +136 +-251 plain of it in this run,
still inside the noise. The agent's recommendation: keep `Some(10)` and turn
the notrump half off.

### The notrump give-back facing the double of their weak two, turned off 2026-12-26

On 2026-12-26 jdh8 ("Both as recommended") set
`decision.instinct.balancing_double_over_weak_two_notrump_give_back` to
`false` (was `true`; `true` restores the old behavior). In `bba-gen`, the new
`--ns-balancing-double-over-weak-two-notrump-give-back` turns it back on,
while `--ns-no-balancing-double-over-weak-two-notrump-give-back` is now a
no-op kept for the A/B's runner. Facing the double of `P* (2♦ / 2♥ / 2♠) - -`,
the advancer bids `3NT` on 13 HCP and a stopper as facing any takeout double,
where it asked 16: `K93.KJ4.AQ93.J42` (14 HCP, heart stopper) answers
`(2♥) - - X -` with `3NT`, not a minor. Four of a major still gives the king
back (14 points): `AQ93.842.K93.Q84` still bids `2♠`.

A/B `weak-two-notrump-give-back` (read 2026-12-26, the block above; vs BBA,
819,200 boards a cell, four cells), `false` against `true`, pooled by deal:
ladder +708 +-343 / +528 +-380 IMPs (plain / PD) on 197 boards, plain positive
in every cell; `american()` +136 +-251 / -51 +-299 on 128 boards. Rule's
second branch; the recorded trade-off is `american()`'s wash. In the same
answer jdh8 kept `balancing_double_over_weak_two = Some(10)`, the decision he
had hung on this read: the ladder won its A/B (+0.0016 / +0.0011 plain at none
/ both), and on `american()` both its pair (`base - flip` -190 +-910 plain /
+1,887 +-1,004 PD) and this run are inside the noise. That lane is closed.

Both arms move by design: the ladder arms through the ladder's advance, and
`american()` because the knob is read by the advancer facing the net's own
double. This A/B is `american()`'s pair, so identity run
`smoke-weak-two-notrump-give-back-flip` (`scripts/smoke-identity.sh` against
the parent commit, 400,000 boards, seed 1, arm `default`) was run only as a
count of moved boards. Read 2026-12-27 (pueue 50): MOVED on 36 of 400,000,
every one the advancer's `3NT` over `(2x) - - X -` where the control bid a
suit (14 over `2♠`, 11 over `2♥`, 11 over `2♦`). The twentieth re-anchor
(`anchor-notrump-give-back`, read 2026-12-27,
[worklists.md](worklists.md#the-twentieth-worklist-01de4cb5-read-2026-12-27))
carries this flip and the four-level overcall raise flipped the same day: the
give-back `3NT` moved 14 / 18 ladder boards (+23 / +51 plain IMPs at none /
both) and 11 / 12 on `american()` (+25 / +1).

### The three-level double narrowed to a short hand: authored and queued (2026-12-24)

A/B `balancing-double-over-preempt` (`balancing_double_over_three = Some(12)`)
read as a plain win at none, ns, and ew, non-inferior at both, with a PD loss
in all four cells larger than the plain gain (+2,129 / -3,749 on 1,698 boards).
Split post hoc by cards in their suit: void or singleton was 591 boards at
+1,664 / -194 (plain per cell: +0.00025 +-0.00009 none, +0.00025 +-0.00012
ns, +0.00026 +-0.00012 ew, +0.00025 +-0.00012 both); doubleton was 1,107
boards at +465 / -3,555, with plain below zero at ns and both. jdh8 held the
flip for the short form on 2026-12-24.

Knob: `decision.instinct.balancing_double_over_three_shortness: u8` (default
`1`), inert while `balancing_double_over_three` is `None`, so the default is
byte-identical. With the parent on, the lighter floor applies after
`P* (3x) - -` only to a hand with at most that many cards in their suit; a
hand with more keeps `three_level_double_floor` (15). `2` restores the measured
form (the three-level shape gate already bars three cards). Ladder-only, no
reading change, no give-back. Under `Some(12)`, `AQ84.AJ83.9.Q532` (13 HCP,
singleton diamond) doubles `(3♦) - -` and `AQ84.AJ83.92.Q53` (13 HCP, doubleton)
passes. CLI: `bba-gen --ns-balancing-double-over-three-shortness <CARDS>`.
Test: `balancing_double_over_a_preempt_borrows_from_partner`.

A/B `balancing-double-over-three-short` is queued through `scripts/queue-ab.sh`
(runner `scripts/ab-balancing-double-over-three-short.sh`, results in
`ab-results/balancing-double-over-three-short`): ladder vs BBA, fresh seed,
1,638,400 boards per arm per cell, four cells, arms `base` and `t12s`
(`--ns-balancing-double-over-three 12`, shortness at its default). Because the
split was chosen after seeing the numbers, the prediction is regressed toward
zero: +0.0002 / -0.0000 IMPs/board, about 150 fired a cell, plain half-width
about 0.0001.

Pre-registered rule (in the runner's header, agent's proposal; jdh8 may replace
it before the read; a flip is jdh8's and owes `scripts/smoke-identity.sh` with
`default`):

- `t12s` wins plain 4/4: `Some(12)` (shortness 1) is proposed.
- Otherwise, `t12s` is plain non-inferior 4/4 and the plain interval of the two
  runs pooled by cell (this run plus the void-or-singleton boards of the first
  run's `diff.t12.vs.base.*.jsonl`) is above zero in every cell: still
  proposed, as a recorded trade-off with both runs side by side.
- Otherwise the knob stays `None` and the lane closes; a plain loss in any cell
  owes a trace of the worst boards by class first.

Read 2026-12-24 (below).

### A/B `balancing-double-over-three-short`: read 2026-12-24

**Setup.** pueue 31 `balancing-double-over-three-short`, runner
`scripts/ab-balancing-double-over-three-short.sh`, queue snapshot `93214370`
(the unsigned twin of the authoring commit `2e3b172b`),
`SEED_BASE=1798113852920842832`. Ladder (`american_instinct()`) vs BBA,
1,638,400 boards per arm per cell, four cells, 3.1 hours. Arms: `base`
(`balancing_double_over_three = None`: 15 HCP) and `t12s` (`Some(12)`,
`balancing_double_over_three_shortness` at its default 1). Numbers are
`t12s - base`, plain DD / perfect defense (PD).

**Read-first check.** Held. All 686 divergent boards (241 deals; the cells
share the seed) part at the double in the pass-out seat after `P* (3x) - -`,
where `base` passes; every doubler holds 12 to 14 HCP and a void or singleton
in their suit. No other class. 167 to 175 fired a cell against about 150
predicted.

**Results.** IMPs/board +- 95% half-width; tool verdicts at delta 0.002.

| Cell | Fired | Plain | PD | IMPs (plain / PD) | Verdicts (plain / PD) |
| --- | ---: | ---: | ---: | ---: | --- |
| none | 173 | +0.00033 +-0.00010 | +0.00001 +-0.00009 | +538 / +9 | win / non-inferior |
| ns | 175 | +0.00025 +-0.00011 | -0.00006 +-0.00012 | +404 / -101 | win / non-inferior |
| ew | 171 | +0.00034 +-0.00012 | +0.00001 +-0.00011 | +562 / +12 | win / non-inferior |
| both | 167 | +0.00030 +-0.00012 | -0.00006 +-0.00012 | +490 / -96 | win / non-inferior |

Total +1,994 / -176 IMPs on 686 boards; clustered by deal +1,994 +-622 plain,
-176 +-540 PD. The post hoc split of the first run replicated on a fresh
seed: it read +0.00025 / +0.00025 / +0.00026 / +0.00025 plain there (591
boards, +1,664 / -194), and the prediction (+0.0002 plain, -0.0000 PD) held.

**Breakdown.** Four cells pooled; boards and IMPs (plain / PD).

| Slice | Bucket | Boards | IMPs (plain / PD) |
| --- | --- | ---: | ---: |
| Cards in their suit | void | 69 | +408 / +49 |
| Cards in their suit | singleton | 617 | +1,586 / -225 |
| Their suit | 3♠ | 243 | +587 / -387 |
| Their suit | 3♥ | 172 | +659 / -191 |
| Their suit | 3♦ | 191 | +468 / +278 |
| Their suit | 3♣ | 80 | +280 / +124 |
| HCP | 12 | 271 | +695 / -33 |
| HCP | 13 | 223 | +622 / -36 |
| HCP | 14 | 192 | +677 / -107 |
| Ending | their preempt doubled and passed out | 205 | +793 / +0 |
| Ending | ours at the three level | 120 | -52 / -645 |
| Ending | ours at the four level | 178 | +545 / -235 |
| Ending | ours at the five level or higher | 8 | -16 / -43 |
| Ending | theirs higher | 175 | +724 / +747 |

Of ours at the three level, 3 are doubled; at the four level, 11
(-145 / -154); of theirs higher, 86 are doubled (+558 / +491). Singleton by
cell (boards, plain / PD): none 159 (+433 / -15), ns 156 (+299 / -118), ew
153 (+465 / +2), both 149 (+389 / -94). Void by cell: 14 / 19 / 18 / 18
boards, +105 / +105 / +97 / +101 plain.

40% of the plain gain (793 of 1,994) is partner passing the double for
penalties, where PD reads +0 by construction; the PD drag is our three-level
contracts; pushing them higher gains on both scorers. Every HCP band and every suit is plain-positive.

**Verdict.** First branch of the pre-registered rule: `t12s` wins plain 4/4,
so `balancing_double_over_three = Some(12)` (with the shortness at 1) is
proposed to jdh8. PD is non-inferior 4/4 (flat, -176 +-540 pooled), so unlike
the first run's any-shape form there is no PD loss to record. The flip is
jdh8's and owes `scripts/smoke-identity.sh` with `default`. The rule adds no
give-back and changes no reading, so `american()` is expected IDENTICAL, but
the same was expected of the 2026-12-23 and 2026-12-24 flips whose smoke then
moved, so the smoke decides.

**What is owed.** jdh8's decision; if flipped, the smoke, and the next BBA
anchor carries it.

### The double after their three-level opening is passed out, flipped 2026-12-25

On 2026-12-25 jdh8 ("Decisions as recommended") set
`decision.instinct.balancing_double_over_three` to `Some(12)` (was `None`;
`None` restores the old behavior, and in `bba-gen`,
`--ns-balancing-double-over-three 0` now turns it off).
`balancing_double_over_three_shortness` stays at its default 1. After
`P* (3x) - -`, the pass-out seat's takeout double asks 12 HCP instead of the
three-level floor of 15 when the hand has a void or singleton in their suit;
a hand with two or more cards in their suit and the direct seat keep 15.
Example: `AQ84.AJ83.9.Q532` (13 HCP, singleton diamond) doubles `(3♦) - -`;
`AQ84.AJ83.92.Q53` still passes.

Measured on `american_instinct()` against BBA (1,638,400 boards a cell, four
cells) in A/B `balancing-double-over-three-short`, passed under the
pre-registered rule's first branch: plain +0.00033 +-0.00010 /
+0.00025 +-0.00011 / +0.00034 +-0.00012 / +0.00030 +-0.00012 at none / ns /
ew / both (win 4/4), PD +0.00001 / -0.00006 / +0.00001 / -0.00006
(non-inferior 4/4); +1,994 / -176 IMPs (plain / PD) on 686 boards. No
trade-off is recorded.

The ladder arms (`american_instinct()`, `strawberry_instinct()`) move by
design. `american()` is expected not to move: the rule is a ladder rule,
changes no reading, and turns on no give-back. The same was expected of
earlier flips whose smoke then moved, so identity run
`smoke-three-level-balancing-double` (`scripts/smoke-identity.sh` with
`default`, 400,000 boards, seed 1, control the commit before the flip) was
read 2026-12-26: **IDENTICAL**, so `american()` does not move and no
`american()` pair is owed.
The next BBA anchor carries the flip.

## The double before the pass-out seat's 3NT: traced and authored (2026-12-26)

In `P* (1M) - - ?` and `P* (2M) - - ?`, they opened one of a major or a weak
two in a major and it was passed round to us. Partner's pass shows nothing,
so the ladder's `3NT` game rule runs on the trick evaluator alone and jumps
to `3NT` on 14 HCP and up. The net doubles: the double keeps the other
major, the leave-in, and `3NT` itself. Traced off the nineteenth worklist,
authored, and queued on 2026-12-26 after jdh8 asked to queue more work.

### Anchor trace (`4b21316e`)

Snapshot `ab-results/anchor/2026-12-25-d2bd5801` (the nineteenth anchor,
`4b21316e`; the directory carries the unsigned twin `d2bd5801`), 204,800
boards a cell in cells none and both (409,600 in all), is read in net minus
ladder IMPs (plain / PD) on contract-divergent boards charged to the first
divergent call. Every divergent board was classed by the roles in the
auction (who opened, what the actor and partner had done, the kind and level
of the call, RHO's last call), then by the auction with suits renamed. Where
the net doubles and the ladder bids `3NT`:

- Over their weak two in a major: 222 boards, +275 / +623 (none 93,
  +103 / +274; both 129, +172 / +349). By HCP: 14 to 16 is 61 boards
  (+70 / +254), 17 to 19 is 112 (+200 / +361), 20 or more is 49 (+5 / +8).
- Over their one of a major: 91 boards, +108 / +262 (none 37, +34 / +97;
  both 54, +74 / +165).
- Hands the knob would double (17 HCP, or the balancing double's shape): 199
  of the 222 (+188 / +495) and all 91.
- Over their minor the same pair loses or is flat, so the knob leaves a
  minor alone: `(2♦) - -` 89 boards, -28 / +32; `(1m) - -` 46 boards,
  -34 / +0.
- Not authored, left on the worklist: in the same seat over `(1M) - -` the
  net doubles where the ladder overcalls a five-card minor at the two level
  (312 boards, +193 / +374; 9 HCP is 32 boards, -84 / -90) or bids `1NT`
  (187 boards over any one-level suit, +193 / +238).

### Knob authored

Authored `decision.instinct.balancing_double_before_notrump: Option<u8>`,
default `None` and byte-identical
(identity run `smoke-four-opt-in-knobs`, read 2026-12-27: IDENTICAL on `american()` and on the ladder, 400,000 boards each, control `01de4cb5`).
`Some(1)` binds over `P* (1M) - -`,
`Some(2)` over `P* (2M) - -` as well. Where it binds, a hand that the `3NT`
game rule would bid doubles first if it holds 17 HCP, or at most two
cards in their suit with three or more in each other suit (the shape of
`balancing_double`). Rule weight 141, one step above the `3NT` rule (140)
and carrying that rule's own test, so nothing else moves. Other hands still
bid `3NT`, and a minor opening is left alone. The doubler bids `3NT` over
partner's advance (checked: `K82.A2.AKT5.KQ97` doubles `(2♠) - -` under
`Some(2)` and bids `3NT` over `(2♠) - - X - 3♥ -`). Example for the one
level: `AT43.AQ2.A6.AT87` over `(1♠) - -`. It is a ladder rule with no
reading change, so the net arm (`american()`) never runs it and cannot move.

- CLI: `bba-gen --ns-balancing-double-before-notrump <LEVEL>`.
- Test: `balancing_double_before_notrump_doubles_first`.

### A/B `balancing-double-before-notrump` (queued 2026-12-26, read below)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-balancing-double-before-notrump.sh` (results in
`ab-results/balancing-double-before-notrump`). Ladder vs BBA
(`--our-floor american-instinct` on every arm), one fresh seed, 1,638,400
boards per arm per cell, four cells (none, ns, ew, both), arms `base`, `l1`
(`Some(1)`), and `l2` (`Some(2)`), with the step `l2 - l1` read as the
weak-two doubles. Plain DD is the verdict and PD the guard, delta 0.002
IMPs/board, a scorer's verdict is its worst cell; against BBA a PD loss is
recorded and is no veto.

Upper-bound prediction from the trace: `l1` +0.0003 / +0.0006 IMPs/board,
step `l2 - l1` +0.0005 / +0.0012; plain half-width about 0.0003.

Pre-registered decision rule (in the runner's header, the agent's proposal;
jdh8 may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- `l2` wins plain 4/4 and the step `l2 - l1` loses plain in no cell:
  `Some(2)` is proposed.
- Otherwise `l1` wins plain 4/4: `Some(1)` is proposed.
- Otherwise the step `l2 - l1` wins plain 4/4: a weak-two-only form is
  offered as a follow-up (unauthored) and the knob stays `None`.
- Otherwise the knob stays `None`, a recorded opt-in, and a plain loss in
  any cell owes a trace of the worst boards by class first.

### A/B `balancing-double-before-notrump`: read 2026-12-27

**Setup.** Pueue 54, queue snapshot `eb194086` (a freeze of authoring commit
`47209931`), runner `scripts/ab-balancing-double-before-notrump.sh`,
`SEED_BASE=1798293031614290804`. Ladder (`american_instinct()`) vs BBA,
1,638,400 boards per arm per cell across four cells, 5.2 hours. Knob
`decision.instinct.balancing_double_before_notrump` (default `None`); arms
`base`, `l1` (`Some(1)`, binds over `P* (1M) - -`), and `l2` (`Some(2)`,
also over `P* (2M) - -`). Pairs are arm minus `base`; `l2 - l1` isolates the
weak-two doubles.

**Read-first check.** Held. All 716 (`l1 - base`), 2,816 (`l2 - base`), and
2,100 (`l2 - l1`) divergent boards part in our pass-out seat over
`P* (1M) - -` or `P* (2M) - -`, with `base` bidding `3NT` and the arm
doubling. `l1` never parts over a weak two.

**Results.** Per-cell IMPs/board +- 95% (IMP sum in parentheses); tool
verdicts are plain / PD at delta 0.002.

| Pair | Cell | Fired | Plain DD | PD | Verdicts |
| --- | --- | ---: | --- | --- | --- |
| `l1 - base` | `none` | 135 | +0.0001 +-0.0001 (+106) | +0.0002 +-0.0001 (+309) | non-inferior / win |
| `l1 - base` | `ns` | 217 | -0.0000 +-0.0001 (-73) | +0.0001 +-0.0002 (+219) | non-inferior / non-inferior |
| `l1 - base` | `ew` | 147 | +0.0002 +-0.0001 (+350) | +0.0004 +-0.0001 (+583) | win / win |
| `l1 - base` | `both` | 217 | +0.0001 +-0.0002 (+176) | +0.0003 +-0.0002 (+442) | non-inferior / win |
| `l2 - base` | `none` | 611 | +0.0006 +-0.0002 (+1,014) | +0.0014 +-0.0002 (+2,267) | win / win |
| `l2 - base` | `ns` | 777 | +0.0005 +-0.0003 (+748) | +0.0013 +-0.0003 (+2,188) | win / win |
| `l2 - base` | `ew` | 634 | +0.0008 +-0.0002 (+1,314) | +0.0015 +-0.0003 (+2,383) | win / win |
| `l2 - base` | `both` | 794 | +0.0009 +-0.0003 (+1,474) | +0.0018 +-0.0003 (+2,903) | win / win |
| `l2 - l1` | `none` | 476 | +0.0006 +-0.0002 (+908) | +0.0012 +-0.0002 (+1,958) | win / win |
| `l2 - l1` | `ns` | 560 | +0.0005 +-0.0002 (+821) | +0.0012 +-0.0003 (+1,969) | win / win |
| `l2 - l1` | `ew` | 487 | +0.0006 +-0.0002 (+964) | +0.0011 +-0.0002 (+1,800) | win / win |
| `l2 - l1` | `both` | 577 | +0.0008 +-0.0003 (+1,298) | +0.0015 +-0.0003 (+2,461) | win / win |

Pooled by deal over four cells (6,553,600 boards an arm; half-widths from
per-deal sums):

- `l1 - base`: 716 boards on 275 deals, +559 +-683 plain
  (+0.00009 +-0.00010 /board), +1,553 +-795 PD (+0.00024 +-0.00012).
- `l2 - base`: 2,816 boards on 1,073 deals, +4,550 +-1,406 plain
  (+0.00069 +-0.00021), +9,741 +-1,669 PD (+0.00149 +-0.00025).
- `l2 - l1`: 2,100 boards on 798 deals, +3,991 +-1,229 plain
  (+0.00061 +-0.00019), +8,188 +-1,467 PD (+0.00125 +-0.00022).

Against the upper-bound prediction (`l1` +0.0003 / +0.0006, step
+0.0005 / +0.0012), `l2 - l1` reads on the prediction (+0.0006 / +0.0012),
while `l1` reads a third of it on plain (+0.0001 / +0.0002) with a pooled
plain interval holding 0.

**Breakdown.** Four cells summed; one level is `l1 - base` (716 boards) and
weak two is `l2 - l1` (2,100 boards).

| Slice | Bucket | One level: boards (plain / PD) | Weak two: boards (plain / PD) |
| --- | --- | --- | --- |
| Their opening | hearts | 409 (+288 / +981) | 1,085 (+2,507 / +4,678) |
| | spades | 307 (+271 / +572) | 1,015 (+1,484 / +3,510) |
| HCP | 16 or fewer | 13 (+5 / +32) | 531 (+781 / +2,462; 28 under 14 HCP: -71 / -17) |
| | 17 to 19 | 412 (+97 / +721) | 1,261 (+2,281 / +4,498) |
| | 20 or more | 291 (+457 / +800) | 308 (+929 / +1,228) |
| Our length in their suit | one | 94 (+308 / +375) | 369 (+895 / +1,999) |
| | two | 281 (+353 / +771) | 913 (+2,321 / +4,427) |
| | three | 206 (+204 / +544) | 592 (+726 / +1,359) |
| | four | 93 (-138 / -21) | 179 (-25 / +216) |
| | five or more | 42 (-168 / -116) | 47 (+74 / +187) |
| Doubler's test | shape and 17 HCP | 237 (+831 / +1,132) | 422 (+1,338 / +2,204) |
| | shape only (under 17 HCP) | 13 (+5 / +32) | 531 (+781 / +2,462) |
| | 17 HCP only (not the shape) | 466 (-277 / +389) | 1,147 (+1,872 / +3,522) |
| How the arm's auction ended | the double passed out | 168 (+774 / +932) | 613 (+2,970 / +4,612) |
| | our major game or higher | 83 (+254 / +269) | 587 (+1,328 / +1,695) |
| | our major partscore | 158 (-233 / -12) | 209 (-52 / +451) |
| | our minor partscore | 114 (-431 / -309) | 424 (-766 / -9) |
| | our minor game or higher | 18 (+12 / -2) | 5 (+13 / +17) |
| | our `3NT` | 25 (-31 / -36) | 82 (-82 / -50) |
| | our other notrump | 27 (+55 / +113) | 0 |
| | their contract, doubled | 53 (+91 / +202) | 39 (+273 / +416) |
| | their contract, undoubled | 70 (+68 / +396) | 141 (+307 / +1,056) |

The result is carried by leaving the double in (781 of 2,816 boards,
+3,744 / +5,544 of `l2 - base`'s +4,550 / +9,741) and finding a major game
(670 boards, +1,582 / +1,964). What loses is landing in a minor partscore
instead of `3NT` (538 boards, -1,197 / -318), with the arm reaching `3NT`
after the double on only 107 boards. At the one level, shape hands supply
the entire plain gain: 17 HCP without the shape loses plain (466 boards,
-277 / +389), and four or more cards in their suit lose plain at the one
level (135 boards, -306 / -137) while staying flat over a weak two (226
boards, +49 / +403).

**Verdict.** Pre-registered rule, first branch: `l2` wins plain 4/4 (and PD
4/4) and `l2 - l1` loses plain in no cell (wins 4/4), so `Some(2)` is
proposed to jdh8. The flip is his and owes `scripts/smoke-identity.sh` with
`default` (a ladder rule, IDENTICAL expected) and the next re-anchor; the
default stays `None` until then. Recorded beside it, not part of the rule:
`l1` alone is not a plain win (non-inferior in three cells, -73 at `ns`,
pooled +559 +-683), and the one-level 17 HCP test without the shape is the
losing slice; a narrower one-level test (the shape, or 17 HCP with at most
three cards in their suit) is a post-hoc idea, unauthored and unmeasured.

### The double before the pass-out seat's 3NT, flipped 2026-12-27

On 2026-12-27 jdh8 ("Both as recommended") set
`decision.instinct.balancing_double_before_notrump` to `Some(2)` (was
`None`). Setting it back to `None` restores the direct `3NT`; in `bba-gen`,
`--ns-balancing-double-before-notrump 0` now turns it off, and the A/B
runner's `base` arm passes that flag. After `P* (1M) - -` and `P* (2M) - -`,
a hand the `3NT` game rule would bid doubles first with 17 HCP, or with at
most two cards in their suit and three or more in each other suit; other
hands still bid `3NT`, and their minor is left alone. Example:
`K82.A2.AKT5.KQ97` doubles `(2♠) - -` and bids `3NT` over partner's advance.

This rests on A/B `balancing-double-before-notrump` (read above), ladder vs
BBA, 1,638,400 boards a cell across four cells, first branch of the
pre-registered rule: `l2 - base` is +0.0006 / +0.0005 / +0.0008 / +0.0009
IMPs/board plain at none / ns / ew / both and
+0.0014 / +0.0013 / +0.0015 / +0.0018 PD, a win 4/4 on both scorers. Pooled
by deal it is +4,550 +-1,406 / +9,741 +-1,669 IMPs on 2,816 boards. No
trade-off is recorded.

The ladder arms (`american_instinct()`, `strawberry_instinct()`) move by
design. `american()` is expected not to move: this is a ladder rule with no
reading change and no give-back. Identity run `smoke-balancing-flips`
(`scripts/smoke-identity.sh` with `default`, 400,000 boards, seed 1, control
the commit before the flip; covering this flip and the response double's
together; pueue 60, read 2026-12-27) reported MOVED on 11 of 400,000, none of
them here: all 11 part at advancer's call over the net's double of
`P* (1m) - (1M) - -`, the response double's give-back (its section below).
This flip left `american()` identical. The twenty-first re-anchor
(read 2026-12-28,
[worklists.md](worklists.md#the-twenty-first-worklist-4f8f485a-read-2026-12-28))
carries the flip: the double moved 86 / 114 ladder boards (+119 / +122 plain
and +308 / +331 PD IMPs at none / both). The
one-level 17 HCP test is narrowed by an opt-in knob in the next section.

### The one-level double before 3NT capped by length: authored and queued (2026-12-27)

**Trace.** Requested by jdh8 on 2026-12-27 ("author 54 post-hoc idea") after
the read of A/B `balancing-double-before-notrump`.
`balancing_double_before_notrump` doubles `P* (1M) - -` before `3NT` on 17
HCP or on the balancing double's shape (at most two cards in their suit,
three or more in each other suit); a hand with four or more cards in their
suit is never the shape, so it doubles on the 17 HCP test alone. In that
A/B's `l1 - base` pair (1,638,400 boards a cell, four cells; plain / PD IMPs
for the double against `3NT`), one-level doubles on four or more cards in
their suit were 135 boards on 58 deals, -306 +-259 / -137 +-307 pooled by
deal; the arm's auction ended in our partscore on 102 of the 135
(-352 / -246):

- Length: four cards 93 (-138 / -21); five or more 42 (-168 / -116).
- Suit: `1♥` 72 (-281 / -212); `1♠` 63 (-25 / +75).
- Cell: none 23 (-32 / +6), ns 44 (-135 / -90), ew 24 (-13 / +28), both 44
  (-126 / -81).
- HCP: 17 to 19, 86 (-316 / -213); 20 or more, 49 (+10 / +76).

With three cards or fewer, the 17 HCP hand without the shape was 331 boards,
+29 / +526. Over the weak two, four or more cards were 226 boards,
+49 / +403, so the weak-two seat is left alone. Caveat: the slice was chosen
after the run was read (post hoc) and its interval barely clears 0, so the
A/B is on a fresh seed and regression to the mean is expected.

**Knob.** `decision.instinct.balancing_double_before_notrump_one_level_length`
(`Option<u8>`), default `None` and byte-identical (identity run
`smoke-notrump-length-knob`, pueue 61, read 2026-12-27: IDENTICAL on
`american()` and on the ladder, 400,000 boards each, seed 1, control
`fdd918cb`).
Under `Some(n)`, over `P* (1M) - -` a 17 HCP hand with more than `n` cards in
their suit does not double and falls to the `3NT` rule below it; the shape
double and the `P* (2M) - -` seat are untouched. Example: `AT43.AQ2.A6.AT87`
doubles `(1♠) - -` by default and bids `3NT` under `Some(3)`. It is a ladder
rule with no reading change, so `american()` cannot move. CLI:
`bba-gen --ns-balancing-double-before-notrump-one-level-length <CARDS>`.
Test: `balancing_double_before_notrump_one_level_length_keeps_three_notrump`.

**A/B.** `balancing-double-notrump-length`, queued 2026-12-27 through
`scripts/queue-ab.sh`; runner `scripts/ab-balancing-double-notrump-length.sh`,
results `ab-results/balancing-double-notrump-length`. Ladder vs BBA, one
fresh seed, 3,276,800 boards per arm per cell (twice the usual, the footprint
being about 0.002% of boards), four cells, arms `base` (the default) and `n3`
(`Some(3)`). Plain DD is the verdict, PD is the guard, delta 0.002
IMPs/board; against BBA a PD loss is recorded and is no veto. Upper-bound
prediction: `n3` +0.00005 / +0.00002 IMPs/board, about 70 boards a cell.
Pre-registered rule (the agent's proposal; jdh8 may replace it before the
read; a flip is his and owes `scripts/smoke-identity.sh` with `default`):
if `n3` loses plain in no cell and its plain sum pooled by deal has a 95%
interval above 0, `Some(3)` is proposed; otherwise the knob stays `None`, a
recorded opt-in, and the lane is closed with no second slice.

### A/B `balancing-double-notrump-length`: read 2026-12-28

**Setup.** pueue 62, queue snapshot `aeb8c063` (a freeze of authoring commit
`3449bd41`), runner `scripts/ab-balancing-double-notrump-length.sh`,
`SEED_BASE=1798365517897649982`. Ladder (`american_instinct()`) vs BBA,
3,276,800 boards per arm per cell, four cells, 6.2 hours. Knob
`decision.instinct.balancing_double_before_notrump_one_level_length` (default
`None`); arms `base` (default) and `n3` (`Some(3)`). Pair is `n3 - base`:
positive means direct `3NT` beats the double.

**Read-first check.** Held. All 269 divergent boards (106 deals) part in our
pass-out seat over `P* (1M) - -`, `base` doubling and `n3` bidding `3NT`, on
17 HCP or more with four or more cards in their suit: 148 boards over `1♥`
and 121 over `1♠`.

**Results.** Per board every cell rounds to 0.0000 +-0.0000, so the table
gives IMP sums.

| Cell | Fired | Plain DD IMPs +- 95% | PD IMPs +- 95% | Verdicts (plain / PD at delta 0.002 IMPs/board) |
| --- | ---: | ---: | ---: | --- |
| none | 55 | -53 +-99 | -89 +-117 | non-inferior / non-inferior |
| ns | 79 | +24 +-136 | -62 +-160 | non-inferior / non-inferior |
| ew | 56 | -82 +-111 | -120 +-127 | non-inferior / non-inferior |
| both | 79 | -36 +-139 | -128 +-161 | non-inferior / non-inferior |

Pooled by deal over the four cells (106 deals, 269 boards): plain -147 +-396,
PD -399 +-473. Per board that is -0.00001 +-0.00003 plain against a predicted
upper bound of +0.00005.

**Breakdowns.** Boards, deals, and plain / PD IMP sums (intervals pooled by
deal):

- Their major: `1♥` 148 boards on 56 deals, -39 +-315 / -211 +-377; `1♠` 121
  on 50, -108 +-240 / -188 +-286.
- Our length in it: four cards 233 on 91, -209 +-361 / -454 +-439; five or
  more 36 on 15, +62 +-162 / +55 +-174.
- HCP: 17 to 19, 146 on 63, +11 +-258 / -158 +-312; 20 or more, 123 on 43,
  -158 +-300 / -241 +-355.
- How `base`'s auction ended: our partscore 120 on 52, +90 +-220 / -2 +-287;
  our game 68 on 21, -118 +-246 / -96 +-268; their contract doubled (after
  further bidding) 35 on 15, -61 +-165 / -83 +-175; their contract undoubled
  32 on 14, +2 +-110 / -148 +-154; the double of `1M` passed out 14 on 6,
  -60 +-63 / -70 +-76.

The post-hoc slice that motivated the knob (135 boards, -306 +-259 plain for
the double, in A/B `balancing-double-before-notrump`) did not replicate on a
fresh seed with twice the boards; the sign reversed, with the double now
ahead of `3NT` by 147 IMPs plain, inside the noise. This is the regression to
the mean the authoring note expected. The one piece that kept its sign is
that the double lands in our partscore on 120 boards and `3NT` is +90 better
there, but the double gains more when it reaches our game or is left in. No
bucket has an interval clear of 0 for `3NT`.

**Verdict.** By the pre-registered rule, `n3` loses plain in no cell (first
condition holds) but its pooled plain interval is not above 0 (second
condition fails). The knob stays `None`, a recorded opt-in, and the lane is
closed with no second slice. Nothing awaits jdh8.

## The double after their response is passed out: traced and authored (2026-12-26)

In `P* (1x) - (1y) - - ?`, they opened one of a suit, responder bid a suit
at the one level, opener passed it, and it is passed round to us. Both of
them are limited, so partner holds the balance. The ladder has no double
here short of the direct seat's takeout double. Traced off the nineteenth
worklist, authored, and queued on 2026-12-26 after jdh8 asked to queue more
work.

### Anchor trace (`4b21316e`)

Snapshot `ab-results/anchor/2026-12-25-d2bd5801` (the nineteenth anchor,
`4b21316e`; the directory carries the unsigned twin `d2bd5801`), 204,800
boards a cell in cells none and both (409,600 in all), is read in net minus
ladder IMPs (plain / PD) on contract-divergent boards charged to the first
divergent call. Every divergent board was classed by the roles in the
auction (who opened, what the actor and partner had done, the kind and level
of the call, RHO's last call), then by the auction with suits renamed. Where
the net doubles and the ladder passes: 202 boards, +217 / +185 (none 118,
+129 / +116; both 84, +88 / +69). Of these, 196 are `(1m) - (1M) - -`
(+210 / +185).

- By HCP on those 196 boards: 8 to 10 is 41 boards (+77 / +102), 11 is 69
  (+66 / +41), 12 and 13 are 50 (+87 / +77), 14 is 32 (-41 / -68), 15 or
  more is 4 (+21 / +33).
- With at most three cards in the suit they play and three or more in each
  unbid suit: 9 HCP or more is 177 boards (+201 / +187), 11 or more is 139
  (+155 / +102).

### Knob authored

Authored `decision.instinct.balancing_double_over_response: Option<u8>`,
default `None` and byte-identical
(identity run `smoke-four-opt-in-knobs`, read 2026-12-27: IDENTICAL on `american()` and on the ladder, 400,000 boards each, control `01de4cb5`).
`Some(n)` doubles `P* (1x) - (1y) - -` on
`n` HCP with at most three cards in the suit they play and three or more in
each unbid suit. Rule weight 90, the shape double's. Advancer's jumps give
back a king as they do facing `balancing_double`: four of a major asks 14
points, `3NT` 16 HCP. A `1NT` response and a two-level response are left
alone. Examples: `84.Q42.AT832.AJ3` (11 HCP) passes `(1♦) - (1♠) - -` on the
ladder and doubles under `Some(11)`. Facing the double of `(1♣) - (1♥) - -`,
`Q962.A72.A83.K53` bids `1♠`, not `4♠`. It is a ladder rule with no reading
change, so the net arm (`american()`) never runs it and cannot move.

- CLI: `bba-gen --ns-balancing-double-over-response <HCP>`.
- Test: `balancing_double_over_response_doubles_the_passed_response`.

### A/B `balancing-double-over-response` (queued 2026-12-26, read below)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-balancing-double-over-response.sh` (results in
`ab-results/balancing-double-over-response`). Ladder vs BBA
(`--our-floor american-instinct` on every arm), one fresh seed, 1,638,400
boards per arm per cell, four cells (none, ns, ew, both), arms `base`, `d11`
(`Some(11)`), and `d9` (`Some(9)`), with the step `d9 - d11` read as the 9
and 10 HCP doubles. Plain DD is the verdict and PD the guard, delta 0.002
IMPs/board, a scorer's verdict is its worst cell; against BBA a PD loss is
recorded and is no veto.

Upper-bound prediction from the trace (the net picks its hands; the knob
doubles every hand of the shape): `d11` +0.0004 / +0.0002 IMPs/board, step
`d9 - d11` +0.0001 / +0.0002; plain half-width about 0.0002.

Pre-registered decision rule (in the runner's header, the agent's proposal;
jdh8 may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- `d9` wins plain 4/4 and the step `d9 - d11` loses plain in no cell:
  `Some(9)` is proposed.
- Otherwise `d11` wins plain 4/4: `Some(11)` is proposed.
- A win only where we are vulnerable or only where we are not: a
  vulnerability split is offered as a follow-up and the knob stays `None`.
- Otherwise the knob stays `None`, a recorded opt-in, and a plain loss in
  any cell owes a trace of the worst boards by class first.

### A/B `balancing-double-over-response`: read 2026-12-27

**Setup.** Pueue 56, queue snapshot `ade46f6b` (freeze of authoring commit
`47209931`), runner `scripts/ab-balancing-double-over-response.sh`,
`SEED_BASE=1798324033278196872`, ladder (`american_instinct()`) vs BBA,
1,638,400 boards per arm per cell across four cells, 4.7 hours. Knob
`decision.instinct.balancing_double_over_response` (default `None`), arms
`base`, `d11` (`Some(11)`), and `d9` (`Some(9)`). Pairs are arm minus base;
the step `d9 - d11` isolates the 9 and 10 HCP doubles alone.

**Read-first check.** Held except for one deal. Of `d9 - base`'s 4,666
divergent boards, 4,662 part in the pass-out seat after `P* (1x) - (1y) - -`
with the arm doubling and base passing (`d11 - base`: 2,608 of 2,612;
`d9 - d11`: all 2,054). The other four boards are one deal across its four
cells (index 950649, -3 / -3 each): after `- - (1♦) - (1♥) - - X -`, base
already doubles through the direct seat's takeout double (`Q987.Q7.AJ4.KT95`,
12 HCP), and with the knob on the advancer's give-back binds facing that
double too: `AKJ3.KT93.T87.86` bids `4♠` in base and passes the double in
both arms. It is the give-back, not a shadowing bug; the pass instead of a
spade bid is flagged, untraced.

**Results.** Per-cell IMPs/board +- 95% (IMP sum in parentheses; verdicts
plain / PD):

| Pair | Cell | Fired | Plain DD | PD | Verdicts |
| --- | --- | ---: | ---: | ---: | --- |
| `d11 - base` | none | 627 | +0.0005 +-0.0001 (+857) | +0.0003 +-0.0001 (+562) | win / win |
| `d11 - base` | ns | 681 | +0.0004 +-0.0001 (+711) | +0.0002 +-0.0001 (+284) | win / win |
| `d11 - base` | ew | 627 | +0.0005 +-0.0001 (+851) | +0.0003 +-0.0001 (+492) | win / win |
| `d11 - base` | both | 677 | +0.0004 +-0.0001 (+659) | +0.0001 +-0.0002 (+171) | win / non-inferior |
| `d9 - base` | none | 1,099 | +0.0007 +-0.0001 (+1,152) | +0.0004 +-0.0001 (+692) | win / win |
| `d9 - base` | ns | 1,236 | +0.0005 +-0.0002 (+808) | +0.0001 +-0.0002 (+108) | win / non-inferior |
| `d9 - base` | ew | 1,099 | +0.0007 +-0.0002 (+1,105) | +0.0004 +-0.0002 (+609) | win / win |
| `d9 - base` | both | 1,232 | +0.0004 +-0.0002 (+683) | -0.0000 +-0.0002 (-40) | win / non-inferior |
| `d9 - d11` | none | 472 | +0.0002 +-0.0001 (+295) | +0.0001 +-0.0001 (+130) | win / non-inferior |
| `d9 - d11` | ns | 555 | +0.0001 +-0.0001 (+97) | -0.0001 +-0.0001 (-176) | non-inferior / non-inferior |
| `d9 - d11` | ew | 472 | +0.0002 +-0.0001 (+254) | +0.0001 +-0.0001 (+117) | win / non-inferior |
| `d9 - d11` | both | 555 | +0.0000 +-0.0001 (+24) | -0.0001 +-0.0002 (-211) | non-inferior / non-inferior |

Pooled by deal over four cells (6,553,600 boards an arm; half-widths from
per-deal sums; plain / PD IMPs):

- `d11 - base`: 2,612 boards on 681 deals, +3,078 +-800 / +1,509 +-889
  (+0.00047 +-0.00012 / +0.00023 +-0.00014 /board).
- `d9 - base`: 4,666 boards on 1,236 deals, +3,748 +-1,028 / +1,369 +-1,174
  (+0.00057 +-0.00016 / +0.00021 +-0.00018 /board).
- `d9 - d11`: 2,054 boards on 555 deals, +670 +-645 / -140 +-766
  (+0.00010 +-0.00010 / -0.00002 +-0.00012 /board).

Against the upper-bound prediction (`d11` +0.0004 / +0.0002; step +0.0001 /
+0.0002), `d11` reads on it (+0.0005 / +0.0002), while the step reads its
plain half (+0.0001) and nothing on PD.

**Breakdown.** Four cells summed (the `d11 - base` length rows omit the four
boards of the stray deal; no board ends in our game):

| Slice | Bucket | 11 HCP and up (`d11 - base`): boards (plain / PD) | 9 and 10 HCP (`d9 - d11`): boards (plain / PD) |
| --- | --- | ---: | ---: |
| HCP | 9 | - | 948 (+162 / +11) |
| | 10 | - | 1,106 (+508 / -151) |
| | 11 or 12 | 1,896 (+1,817 / +818) | - |
| | 13 or more | 716 (+1,261 / +691) | - |
| Our vulnerability | not vulnerable | 1,254 (+1,708 / +1,054) | 944 (+549 / +247) |
| | vulnerable | 1,358 (+1,370 / +455) | 1,110 (+121 / -387) |
| Our length in their live suit | none or one | 332 (-6 / +287) | 140 (-311 / +62) |
| | two | 901 (+1,545 / +1,459) | 826 (+218 / +429) |
| | three | 1,375 (+1,551 / -225) | 1,088 (+763 / -631) |
| Their suits | minor then major | 2,406 (+2,970 / +1,650) | 1,912 (+636 / -23) |
| | `1♥` then `1♠` | 206 (+108 / -141) | 142 (+34 / -117) |
| How the arm's auction ended | the double passed out | 592 (+199 / +0) | 338 (-494 / +0) |
| | our partscore, undoubled | 940 (+1,553 / -660) | 644 (+581 / -1,381) |
| | our partscore, doubled | 124 (-347 / -480) | 108 (-394 / -453) |
| | they bid on | 956 (+1,673 / +2,649) | 964 (+977 / +1,694) |

The result is carried by pushing them up (1,920 `d9 - base` boards where
they bid on, +2,650 / +4,343) and our undoubled partscore on plain DD (1,584
boards, +2,134 / -2,041; perfect defense doubles those, BBA did not). Losses
come from our doubled partscore (232 boards, -741 / -933) and, in the step
only, the double passed out (338 boards, -494 plain); a singleton or void in
their live suit does not gain at either floor. The step's plain gain is
where we are not vulnerable (944 boards, +549 / +247), while vulnerable it
is flat on plain and negative on PD (1,110 boards, +121 / -387).

**Verdict.** Pre-registered rule, first branch: `d9` wins plain 4/4 and the
step `d9 - d11` loses plain in no cell (a win at none and ew, non-inferior
and positive at ns and both). `Some(9)` is proposed to jdh8. The flip is his
and owes `scripts/smoke-identity.sh` with `default` (a ladder rule,
IDENTICAL expected) and the next re-anchor; the default stays `None` until
then. Recorded beside the rule: PD is non-inferior, not a win, for `d9` at
ns and both, and the step is PD-negative in those two cells (-176, -211,
both non-inferior); against BBA that is recorded and is no veto. `Some(11)`
is the narrower choice if jdh8 wants the PD guard clean where we are
vulnerable: it wins plain 4/4 and PD in three cells, and gives up the step's
+670 +-645 plain.

### The double after their response is passed out, flipped 2026-12-27

On 2026-12-27 jdh8 ("Both as recommended") set
`decision.instinct.balancing_double_over_response` to `Some(9)` (was `None`).
Setting it back to `None` restores the pass; in `bba-gen`,
`--ns-balancing-double-over-response 0` now turns it off, and the A/B
runner's `base` arm passes that flag. After `P* (1x) - (1y) - -`, the
pass-out seat doubles on 9 HCP with at most three cards in the suit they play
and three or more in each unbid suit; advancer's jumps give back a king (four
of a major asks 14 points, `3NT` 16 HCP). Example: `84.Q42.AT832.AJ3` doubles
`(1♦) - (1♠) - -`.

This rests on A/B `balancing-double-over-response` (read above), ladder vs
BBA, 1,638,400 boards a cell across four cells, first branch of the
pre-registered rule: `d9 - base` is +0.0007 / +0.0005 / +0.0007 / +0.0004
IMPs/board plain at none / ns / ew / both (a win 4/4), and PD
+0.0004 / +0.0001 / +0.0004 / -0.0000 (a win at none and ew, non-inferior at
ns and both). Pooled by deal it is +3,748 +-1,028 / +1,369 +-1,174 IMPs on
4,666 boards. Recorded trade-off: jdh8 took `Some(9)` over `Some(11)` knowing
the 9 and 10 HCP step is flat on plain and PD-negative where we are
vulnerable (1,110 boards, +121 / -387).

The ladder arms move by design. `american()` may move: the give-back binds
facing any double in that seat, the net's included, as the earlier give-back
flips did (the weak-two double's smoke moved on 168 of 400,000). The
twenty-first re-anchor
(read 2026-12-28,
[worklists.md](worklists.md#the-twenty-first-worklist-4f8f485a-read-2026-12-28))
carries the flip: the double moved 150 / 166 ladder boards (+175 / +138 plain
IMPs at none / both), and the give-back 4 / 1 on `american()` (+27 / +7).

Identity run `smoke-balancing-flips` (pueue 60, read 2026-12-27;
`scripts/smoke-identity.sh` with `default`, 400,000 boards, seed 1, control
`33710e6d`, both 2026-12-27 flips on together) reported **MOVED on 11 of
400,000** `american()` auctions (0.003%). All 11 part at advancer's first
call over the net's own double of `P* (1m) - (1M) - -` (their `1♣ - 1♠` 5,
`1♦ - 1♠` 3, `1♦ - 1♥` 2, `1♣ - 1♥` 1), every one after two or three initial
passes; none parts at a double, so it is the give-back only, and
`balancing_double_before_notrump` moved nothing. On all 11 the control
jumped to four of the other major (doubled by them on 3). The candidate
passes the double on 9, so their one of a major is doubled and passed out,
and bids the other major at the cheapest level on 2 (they compete to the two
level on both).

The 9 leave-ins are the call already flagged and still untraced (advancer's
pass of the direct-seat double of `(1♦) - (1♥) - -` on `AKJ3.KT93.T87.86`):
a hand that was jumping to game now defends their one-level contract
doubled. Owed: the `american()` pair vs BBA, with
`--ns-balancing-double-over-response 0` as the old-default arm through
`scripts/ab-default-flip-american.sh` (read as base - flip), the leave-in
broken out and its hands traced.

### A/B `balancing-double-over-response-american`: read 2026-12-28

**Setup.** Runner `scripts/ab-default-flip-american.sh` with
`--ns-balancing-double-over-response 0` (pueue 64), queue snapshot `f73f29bf`
(a freeze of `5572ec21`), `SEED_BASE=1798388174386420549`, `american()` (net
floor) vs BBA, 1,638,400 boards per arm per cell across four cells, 3.7 hours.
`flip` is the old default (`None`), `base` the shipped `Some(9)`; every number
below is `base - flip`, so positive favours the flip made on 2026-12-27.

**Read-first check.** Held. All 126 divergent boards (40 deals; the cells
share the seed) part at advancer's first call over the net's own double of
`P* (1m) - (1M) - -`; none elsewhere, none at the double. `flip` jumps to four
of the other major on every one (`4♥` 67, `4♠` 59). `base` passes the double
on 56, bids the other major at the cheapest level on 69 (`2♥` 41, `1♠` 28),
and bids `2♣` on 1; 23 to 39 fired per cell against about 45 predicted.

**Results.** Values are IMP sum (IMPs/board +- 95%). Pooled by deal (40 deals,
126 boards): +563 +-373 plain, +725 +-394 PD.

| Cell | Fired | Plain DD | PD | Verdicts (plain / PD) |
| --- | ---: | --- | --- | --- |
| none | 39 | +154 (+0.000094 +-0.000057) | +211 (+0.000129 +-0.000062) | win / win |
| ns | 31 | +170 (+0.000104 +-0.000067) | +209 (+0.000128 +-0.000071) | win / win |
| ew | 33 | +148 (+0.000090 +-0.000056) | +188 (+0.000115 +-0.000059) | win / win |
| both | 23 | +91 (+0.000056 +-0.000060) | +117 (+0.000071 +-0.000062) | non-inferior / win |

**Breakdowns.** Boards on deals; plain / PD IMP sums with intervals pooled by
deal. Every bucket is positive on both scorers.

- What `base` does instead of the jump: passes the double 56 on 15, +176 +-269
  / +278 +-282; two-level bid 42 on 16, +229 +-193 / +250 +-195; `1♠` 28 on 9,
  +158 +-172 / +197 +-194.
- Their suits: `1♦ - 1♥` 41 on 11, +214 +-248 / +279 +-273; `1♣ - 1♠` 38 on
  11, +122 +-195 / +157 +-187; `1♦ - 1♠` 29 on 12, +151 +-147 / +186 +-153;
  `1♣ - 1♥` 18 on 6, +76 +-135 / +103 +-148.
- Who bought it: `flip` plays the hand on all 126 (four of a major, doubled by
  them on 88). `base` buys it on 51 on 19 deals (a partscore; +258 +-225 /
  +279 +-227) and they buy it on 75 on 22 deals (+305 +-294 / +446 +-319):
  their one of a major doubled on all 56 leave-ins, and 19 where they compete
  over our cheapest bid.

**The leave-in, traced.** All 15 leave-in deals hold four or more cards in the
major they play and four in the other major, on 10 or 11 HCP. In the advance
of a double the ladder's rules run in weight order: the jump to four of an
unbid major (145, `len(major, 4..) & points(11..)`), the settle floor's defend
pass (135, `settle_floor() & double_passed_to_us() & doubled_suit_length()`,
which asks only four or more cards in the doubled suit), and the new-suit
advances (about 100). The give-back (`advancing_a_balancing_double`) raises
the jump to 14 points, so an 11 to 13 point hand with four cards in each major
falls to the defend pass rather than the cheapest bid in the other major. The
hand flagged on 2026-12-27, `AKJ3.KT93.T87.86` passing the double of
`(1♦) - (1♥) - -`, is this rule: four hearts. This run prices the pass only
against the old game jump (+176 +-269 plain on 56 boards; 10 of 15 deals
positive, 4 negative, 1 near zero) and cannot price it against the cheapest
bid in the other major. The worst deal is index 1103825: `AQJ9.6542.J9.KT9`
passes the double of `1♥` on four small trumps, -13 to -15 a cell. Open
question for jdh8 (bidding theory): whether the one-level defend pass should
ask more than four cards in their suit (trump quality, or a fifth card) when
the hand also holds four cards in an unbid major. Unauthored.

**Verdict.** By the runner's rule of 2026-12-09, plain non-inferior 4/4 (a win
at none, ns, and ew) with a PD win 4/4 and no cell void hits the first branch:
the flip to `Some(9)` made on 2026-12-27 stands on `american()`. Nothing
awaits jdh8 on the flip. The re-anchor it owed was read 2026-12-28 (the
twenty-first worklist).

## Advancer's one-level defend pass: authored and queued (2026-12-28)

**Trace.** From the read of A/B `balancing-double-over-response-american`
(section above). In the advance of a takeout double the ladder ranks: the
trump stack's pass (weight 150; four or more cards in their suit with two of
the top three honors), the jump to four of an unbid major (145), the settle
floor's defend pass (135; four or more cards in the doubled suit, any
quality), then the new-suit advances. The give-back takes the jump from 11
to 13 point hands, so a hand with four cards in each major defends:
`AQJ9.6542.J9.KT9` passes `(1♦) - (1♥) - - X` on four small trumps. That
pass was 56 boards on 15 deals, +176 +-269 / +278 +-282 plain / PD against
the old game jump, and unpriced against a bid. jdh8, 2026-12-28: bridge
theory usually fails to cover competition this deep, so author arms and let
them compete; suit quality may come into play; his own rule is to bid a sure
eight-card fit, if the level is acceptable, rather than defend.

**Knob.** `decision.instinct.one_level_defend_pass` of type
`OneLevelDefendPass`, default `Length` and byte-identical (identity run
`smoke-one-level-defend-pass`, pueue 2, read 2026-12-28: IDENTICAL on
`american()` and on the ladder, 400,000 boards each, seed 1, control
`4f8f485a`). It binds only when the
doubled bid is at the one level and only on the weight-135 pass; the trump
stack sits under every variant and higher levels are untouched. It binds
facing any takeout double of a one-level bid, the direct seat's included, so
its footprint is wider than the trace.

| Variant | CLI value | The four-card pass at the one level needs |
| --- | --- | --- |
| `Length` | `length` | four cards in their suit, any quality (the default) |
| `Quality` | `quality` | two of the top five honors in their suit, or a fifth card |
| `Stack` | `stack` | nothing: only the trump stack sits |
| `Major` | `major` | no four-card major they have not bid |
| `BetterMajor` | `better-major` | no four-card major they have not bid with more HCP in it than in their suit |
| `Fit` | `fit` | no five-card suit they have not bid (jdh8's rule) |

Examples facing `(1♦) - (1♥) - - X`: `AQJ9.6542.J9.KT9` passes under `Length`
and `Fit` and bids `1♠` under the other four; `A432.KJ32.964.K6` passes under
`Length`, `Quality`, `BetterMajor` and `Fit` and bids `1♠` under `Stack` and
`Major`; `QT432.KJ32.96.K6` passes under `Length` and bids `1♠` under `Fit`.
CLI: `bba-gen --ns-one-level-defend-pass <VARIANT>`. Test:
`one_level_defend_pass_asks_more_of_four_small_trumps`.

**Flagged.** A sure fit cannot be read off partner's call. The ladder's
takeout double reads as no length at all: probed on 2026-12-28, partner's
shown length is 0 to 13 in every suit after `(1♥) X -`, after
`(1♦) - (1♥) - - X -` and after `(1♣) - (1♠) - - X -`, so `has_fit` never
fires in this seat. `Fit` therefore assumes the three cards in each unbid
suit that the shape double and `balancing_double_over_response` are authored
on, and a five-card unbid suit is the sure eight-card fit; the 17 HCP double
promises no shape, so the assumption is wrong for it. Under jdh8's rule the
traced hands with four cards in each major still defend (four plus three is
not a sure eight). Proposed default: leave the reading alone; giving the
double a reading moves every arm and is its own lane
(docs/reading-drift-handoff.md). jdh8's call.

**A/B.** `one-level-defend-pass`, queued 2026-12-28 through
`scripts/queue-ab.sh`; runner `scripts/ab-one-level-defend-pass.sh`, results
`ab-results/one-level-defend-pass`. Ladder (`american_instinct()`) vs BBA,
one fresh seed, 1,638,400 boards per arm per cell, four cells, arms `base`
(`Length`), `quality`, `stack`, `major`, `better` (`BetterMajor`), `fit`;
about 10 hours. Plain DD is the verdict, PD the guard, delta 0.002
IMPs/board; against BBA a PD loss is recorded and is no veto. No prediction:
the footprint is unmeasured.

Pre-registered rule (the agent's proposal; jdh8 may replace it before the
read; a flip is his and owes `scripts/smoke-identity.sh` with `default`):
an arm qualifies if it loses plain in no cell and its plain sum pooled by
deal over the four cells has a 95% interval above 0. If no arm qualifies the
knob stays `Length`, the variants are recorded opt-ins, and the lane is
closed. Otherwise the qualifying arm with the largest pooled plain sum is
proposed; each other qualifying arm is compared with it by deal (the arms
share `base`), and one whose pair interval reaches 0 is reported beside it
as not separated, the pick being jdh8's. Read first: fired per cell and arm,
and that every divergent board parts at advancer's call over partner's
double of a one-level bid with `base` passing. Breakdowns owed: by the
double (direct seat, pass-out seat of `P* (1x) - -`, of `P* (1x) - (1y) - -`),
by trump length and trump honors, by what the arm bids instead and at which
level, by who buys it, by cell.

### A/B `one-level-defend-pass`: read 2026-12-28

**Setup.** Pueue 3, queue snapshot `6c3186d6` (freeze of authoring commit
`2c6baa3a`), runner `scripts/ab-one-level-defend-pass.sh`,
`SEED_BASE=1798414806360187407`, ladder (`american_instinct()`) vs BBA,
1,638,400 boards per arm per cell across four cells, 9.7 hours. Knob
`decision.instinct.one_level_defend_pass`, arms `base` (`Length`),
`quality`, `stack`, `major`, `better` (`BetterMajor`), `fit`. Each pair is
arm minus base; a pair between two arms is the difference of their diffs by
deal index.

**Read-first check.** Held with no exception. In all five pairs every
divergent board (6,039 / 10,374 / 3,600 / 1,687 / 1,622 for `quality` /
`stack` / `major` / `better` / `fit`) parts at advancer's call facing
partner's double of a one-level bid with RHO passing, `base` passing the
double and the arm bidding. The footprint is wider than the trace, as
predicted. In `quality` the largest seat is responder facing opener's
reopening double (`1m (1M) - - X -`, 1,536 boards), then the pass-out double
`(1M) - - X -` (626), opener's double of the overcall of our response
`1m - 1M (1M) X -` (490), the traced seat `(1m) - (1M) - - X -` (448), and
the direct double `(1m) - (1M) X -` (274).

**Results.** Per-cell IMPs/board +- 95% (IMP sum in parentheses; verdicts
plain / PD):

| Pair | Cell | Fired | Plain DD | PD | Verdicts |
| --- | --- | ---: | ---: | ---: | --- |
| `quality - base` | none | 1449 | +0.0009 +-0.0002 (+1454) | -0.0009 +-0.0003 (-1551) | win / loss |
| `quality - base` | ns | 1574 | +0.0007 +-0.0003 (+1115) | -0.0017 +-0.0003 (-2792) | win / loss |
| `quality - base` | ew | 1450 | +0.0000 +-0.0003 (+49) | -0.0021 +-0.0003 (-3468) | non-inferior / loss |
| `quality - base` | both | 1566 | -0.0003 +-0.0003 (-453) | -0.0029 +-0.0004 (-4794) | non-inferior / loss |
| `stack - base` | none | 2497 | +0.0002 +-0.0003 (+256) | -0.0024 +-0.0004 (-3973) | non-inferior / loss |
| `stack - base` | ns | 2700 | +0.0001 +-0.0004 (+216) | -0.0032 +-0.0004 (-5317) | non-inferior / loss |
| `stack - base` | ew | 2493 | -0.0019 +-0.0004 (-3113) | -0.0049 +-0.0004 (-7947) | loss / loss |
| `stack - base` | both | 2684 | -0.0022 +-0.0004 (-3599) | -0.0059 +-0.0005 (-9627) | loss / loss |
| `major - base` | none | 865 | +0.0004 +-0.0002 (+658) | -0.0005 +-0.0002 (-873) | win / loss |
| `major - base` | ns | 939 | +0.0005 +-0.0002 (+757) | -0.0008 +-0.0003 (-1328) | win / loss |
| `major - base` | ew | 865 | -0.0002 +-0.0002 (-387) | -0.0013 +-0.0003 (-2199) | non-inferior / loss |
| `major - base` | both | 931 | -0.0003 +-0.0003 (-460) | -0.0017 +-0.0003 (-2794) | loss / loss |
| `better - base` | none | 403 | +0.0003 +-0.0001 (+432) | -0.0001 +-0.0001 (-231) | win / loss |
| `better - base` | ns | 443 | +0.0003 +-0.0002 (+434) | -0.0003 +-0.0002 (-535) | win / loss |
| `better - base` | ew | 401 | -0.0001 +-0.0002 (-83) | -0.0005 +-0.0002 (-828) | non-inferior / loss |
| `better - base` | both | 440 | -0.0001 +-0.0002 (-151) | -0.0007 +-0.0002 (-1193) | non-inferior / loss |
| `fit - base` | none | 381 | +0.0001 +-0.0001 (+239) | -0.0001 +-0.0001 (-100) | win / non-inferior |
| `fit - base` | ns | 434 | +0.0002 +-0.0002 (+402) | -0.0001 +-0.0002 (-190) | win / non-inferior |
| `fit - base` | ew | 380 | -0.0002 +-0.0002 (-258) | -0.0004 +-0.0002 (-676) | non-inferior / loss |
| `fit - base` | both | 427 | -0.0001 +-0.0002 (-244) | -0.0005 +-0.0002 (-889) | non-inferior / loss |

**Pooled by deal.** IMP sums +- 95% over the four cells:

| Pair | Boards | Deals | Plain DD | PD |
| --- | ---: | ---: | ---: | ---: |
| `quality - base` | 6,039 | 1,667 | +2,165 +-1,794 | -12,605 +-1,951 |
| `stack - base` | 10,374 | 2,866 | -6,240 +-2,412 | -26,864 +-2,633 |
| `major - base` | 3,600 | 998 | +568 +-1,422 | -7,194 +-1,506 |
| `better - base` | 1,687 | 471 | +632 +-965 | -2,787 +-1,008 |
| `fit - base` | 1,622 | 461 | +139 +-991 | -1,855 +-971 |

Between arms, plain / PD: `quality - major` +1,597 +-1,638 / -5,411
+-1,788; `quality - better` +1,533 +-1,643 / -9,818 +-1,802; `quality - fit`
+2,026 +-1,692 / -10,750 +-1,851; `quality - stack` +8,405 +-1,614 /
+14,259 +-1,770; `better - major` +64 +-1,044 / +4,407 +-1,119;
`better - fit` +493 +-1,161 / -932 +-1,170.

**Breakdowns.** Pooled by deal, plain / PD.

Their vulnerability decides the sign in every arm: the doubled one-level
contract pays more when they are vulnerable. Plain:

| Arm | They not vulnerable (none, ns) | They vulnerable (ew, both) |
| --- | ---: | ---: |
| `quality` | +2,569 +-808 | -404 +-1,018 |
| `stack` | +472 +-1,074 | -6,712 +-1,383 |
| `major` | +1,415 +-645 | -847 +-805 |
| `better` | +866 +-442 | -234 +-544 |
| `fit` | +641 +-453 | -502 +-556 |

Trump length and honors (the top five, as the arm counts them). `quality`
moves only four-card holdings with at most one honor: no honor 1,698 boards,
+1,790 +-965 / -2,541 +-1,020; one honor 4,341 boards, +375 +-1,512 /
-10,064 +-1,663. Crossed with their vulnerability, plain: no honor +1,116
+-434 (they not vulnerable, 850 boards) and +674 +-545 (vulnerable, 848);
one honor +1,453 +-681 (not vulnerable, 2,173) and -1,078 +-860 (vulnerable,
2,168). `stack` adds what `quality` leaves alone and loses on it: four cards
with two honors 2,102 boards, -2,115 +-1,077 plain; five or more cards 2,044
boards, -5,873 +-1,152.

What `quality` bids instead: two of a minor 2,305 boards, +1,130 +-1,107 /
-4,091 +-1,176; `1NT` 1,408, -104 +-823 / -3,713 +-956; two of a major
1,402, +683 +-893 / -3,191 +-979; one of a major 777, +824 +-654 / -1,108
+-661; `3NT` 137, -334 +-292 / -442 +-324.

Who buys it under `quality`: we play it undoubled 4,795 boards, -948
+-1,558 / -14,382 +-1,785; they bid on undoubled 844, +3,439 +-641 / +2,099
+-577; they bid on and are doubled 219, +211 +-364 / +733 +-286; we are
doubled 181, -537 +-422 / -1,055 +-420. The plain gain is all on the 1,063
boards where they bid again over our advance; where we play the hand the arm
is flat on plain and loses PD.

By the double, `quality`:

| Auction before advancer | Boards | Plain DD | PD |
| --- | ---: | ---: | ---: |
| `1m (1M) - - X -` | 1,536 | +1,358 +-911 | -2,224 +-954 |
| `(1M) - - X -` | 626 | -543 +-623 | -1,060 +-634 |
| `1m - 1M (1M) X -` | 490 | +657 +-485 | -658 +-492 |
| `(1m) - (1M) - - X -` | 448 | +1,093 +-413 | -378 +-388 |
| `(1m) - (1M) X -` | 274 | -285 +-323 | -1,042 +-461 |
| `1m - - (1M) X -` | 253 | -102 +-341 | -931 +-412 |
| `(1m) - - X -` | 196 | -188 +-302 | -752 +-411 |

The traced seat is the clearest win; the plain pass-out double of their
major is negative.

jdh8's rule (`fit`) fires on 1,622 boards and is flat (+139 +-991); its
slice with five or more trumps is 129 boards, -398 +-285 plain. `major` and
`better` are positive, but their pooled intervals include 0.

**Verdict.** By the pre-registered rule only `quality` qualifies: it loses
plain in no cell (a win at none and ns, non-inferior at ew and both) and its
pooled plain interval is above 0 (+2,165 +-1,794). `stack` loses plain at ew
and both, `major` loses at both, and the pooled intervals of `major`,
`better` and `fit` include 0. With one qualifier there is no arm to report
beside it; for the record, on plain `quality` is separated from `fit` only
(+2,026 +-1,692), and its intervals over `major` and `better` reach 0. So
the second branch: `Quality` is proposed to jdh8. The PD loss is 4/4 and
large (-12,605 +-1,951); against BBA a PD loss is recorded and is no veto
(docs/measurement.md). The margin is thin: the lower bound is +371 IMPs on
6.55 million boards, and where they are vulnerable the arm is flat to
negative. The flip is jdh8's and owes `scripts/smoke-identity.sh` with
`default`; the knob stays `Length` until he calls it.

**Post-hoc, unauthored.** Both slices were chosen after the read, so each
needs its own seed; the last such slice (`balancing-double-notrump-length`)
did not replicate. (1) A "four small" variant, bidding only with no top-five
honor in their suit, is the one slice positive in both vulnerability halves
(+1,790 +-965 on 1,698 boards). (2) A variant that keeps the pass when they
are vulnerable would keep `quality`'s +2,569 +-808 and drop the -404
+-1,018.

**Decision (jdh8, 2026-12-28).** Keep `Length`. The proposal is declined on
the thin plain margin, the flat-to-negative cells where they are vulnerable,
and the PD loss; `Quality` and the other variants stay opt-ins. The two
post-hoc variants stay unauthored.
