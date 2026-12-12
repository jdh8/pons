# Two-level second doubles

This file holds the trace, authoring, and A/B reads for
`two_level_double_floor` (the leak from `silent_rebid_length`),
`wide_two_level_double_floor`, and `passout_overcaller_double_below`. It is
part of [the deterministic campaign](../ml-opt-out.md), and any "§N" reference
inside it points to that plan's sections.

## The two-level double leak: authored (2026-12-05)

`silent_rebid_length` (default `Some(7)`) blocks the six-card three-level
rebid, so those hands fall through to the takeout double of their two-level
bid instead of passing. Trace of the `r7` arm of
`scripts/ab-three-level-overbid.sh` (`ab-results/three-level-overbid`,
3,276,800 boards pooled over four cells): 3,797 boards, -7,205 plain / -6,283
PD vs the `3x` rebid it replaced. On all 3,797 boards they opened, we
overcalled at the two level (`2♣` 2,147 boards, -3,397 plain; `2♦` 1,528,
-3,597; `2♥` 122, -211), partner was silent, and the double was our second
call. After the double, LHO passes on 3,193 boards (-6,763 plain) and
redoubles on 237 (-576). Example: `(1NT) 2♦ (X) - (2♥) X` on
`T6.A87.KQ9832.A9` (base bid `3♦`; -14 IMPs).

| Doubler HCP | Boards | Plain IMPs | IMPs/board |
| --- | ---: | ---: | ---: |
| 12-14 | 2,219 | -4,654 | -2.10 |
| 15-16 | 1,135 | -2,061 | -1.82 |
| 17+ | 443 | -490 | -1.11 |

| Length in doubled suit | Boards | Plain IMPs |
| --- | ---: | ---: |
| 0-1 | 1,042 | -1,755 |
| 2 | 1,768 | -2,642 |
| 3-4 | 987 | -2,808 (-2.84/board) |

**Knob.** `decision.instinct.two_level_double_floor: Option<u8>` on
`InstinctProfile` (`american_instinct()`), authored default `None`
(byte-identical: no floor), `Some(15)` since 2026-12-06 (measured below), CLI
`bba-gen --ns-two-level-double-floor HCP` (`0` is no floor), no web toggle.
Implemented inside `second_double_floor_ok`. `Some(n)` demands `n` HCP of both
generic takeout-double rules (weights 90 and 80 in `src/bidding/instinct.rs`)
when (a) our first non-pass call was a two-level suit bid (two-level overcall
or weak two), (b) partner has only passed, and (c) their live bid is at the
two level. `Some(38)` never doubles there. One-level first calls, an active
partner, first-action doubles, and the three level (owned by
`second_double_floor`) are unaffected. Test:
`two_level_double_floor_gates_only_the_silent_partner_two_level_bidder`.

**Example (`Some(15)`).** After `(1♠) 2♦ (2♠) - -`: `6.K83.AQJ932.K74` (13
HCP) passes where no floor doubles; `6.KQ3.AQJ932.AJ4` (17 HCP) still doubles.

**The A/B.** `scripts/ab-two-level-double-floor.sh` (ladder
`--our-floor american-instinct` vs BBA, 819,200 boards/arm/cell, four
vulnerability cells, one fresh seed), arms `base` and `never` (38). Any floor
nests inside `never`, so candidate floors are read off `never` by doubler HCP.
Plain DD is the verdict, PD the guard, delta 0.002 IMPs/board; default stays
`None` until read. Pueue 6 (snapshot `c13267c7`, log
`ab-results/two-level-double-floor.log`).

**Measured (2026-12-06): `never` won 4/4; the floor reads as 15.**
`scripts/ab-two-level-double-floor.sh` (pueue 6, snapshot `c13267c7`,
`SEED_BASE=1796501989741103498`, `ab-results/two-level-double-floor`) ran
ladder (`--our-floor american-instinct`) vs BBA over 819,200 boards/arm/cell
with arms `base` and `never` (`38`), delta 0.002; both `never` and the derived
floor 15 win 4/4 on plain and on PD.

| Cell | `never` plain / PD (fired) | Floor 15 plain / PD (fired) |
| --- | --- | --- |
| none | +0.0009 ±0.0008 / +0.0039 ±0.0009 (3,839) | +0.0015 ±0.0006 / +0.0021 ±0.0007 (2,496) |
| ns | +0.0042 ±0.0009 / +0.0095 ±0.0010 (3,841) | +0.0035 ±0.0007 / +0.0059 ±0.0008 (2,509) |
| ew | +0.0019 ±0.0009 / +0.0046 ±0.0010 (3,809) | +0.0022 ±0.0008 / +0.0024 ±0.0008 (2,474) |
| both | +0.0060 ±0.0010 / +0.0110 ±0.0011 (3,816) | +0.0046 ±0.0009 / +0.0066 ±0.0009 (2,494) |

All 15,305 divergent boards part at our pass where `base` doubles their
two-level bid, always on the doubler's second call after a two-level overcall
(`2♣` 9,316, `2♦` 5,568, `2♥` 421) with partner silent and the doubler holding
12 to 17 HCP (2 boards at 18); no weak-two opener and no strong `2♣` opener
appears, so those two owed breakdowns are empty.

| Doubler HCP (pooled) | Boards | Plain IMP total | Plain/board | PD/board |
| --- | ---: | ---: | ---: | ---: |
| 12 | 3,148 | +4,446 | +1.41 | +1.76 |
| 13 | 3,112 | +2,561 | +0.82 | +0.91 |
| 14 | 3,713 | +2,588 | +0.70 | +1.48 |
| 15 | 2,367 | +623 | +0.26 | +1.27 |
| 16 | 1,775 | +42 | +0.02 | +1.77 |
| 17 | 1,188 | +336 | +0.28 | +3.14 |

Doubler HCP 12, 13 and 14 each gain on plain in all four cells; the double
loses at every strength up to 14 HCP. The 15+ band (5,332 boards, +1,007 plain
/ +9,879 PD IMP totals) splits by our vulnerability on plain (none -0.0006
±0.0004, ew -0.0003 ±0.0005, ns +0.0007 ±0.0005, both +0.0014 ±0.0006) while PD
gains in every cell (none +0.0017 ±0.0005, ns +0.0037 ±0.0006, ew +0.0022
±0.0006, both +0.0045 ±0.0007): from 15 it is a plain wash that only PD
rewards, and by house rule a PD-only gain is a doubling artifact, not a reason
to gate. Floor 15 (pass below 15) beats `never` on plain when we are not
vulnerable and trails it when we are; floors were read off `never` by HCP with
no direct floor arm run in this A/B (exact nesting was verified in the
second-double A/B, not here). Recommended floor: `Some(15)`. Alternative:
`Some(38)`, which adds +1,007 plain / +9,879 PD IMP totals over 3,276,800
boards but gives back 0.0006 at none.

Pooled breakdowns (IMP totals except per-board and CI figures): by seat, direct
(6,896 boards) +7,105 plain (+1.03/board), +13,203 PD; pass-out (8,409) +3,497
(+0.42/board), +10,581 PD (pass-out at none is -0.0003 ±0.0005 plain). By
length in the doubled suit: 0-1 (3,184) +1,844 plain (+0.58/board), -741 PD; 2
(8,025) +2,563 (+0.32/board), +10,309 PD; 3+ (4,096) +6,195 (+1.51/board),
+14,216 PD. By first call: `2♣` (9,316) +3,858 plain (+0.41/board); `2♦`
(5,568) +6,061 (+1.09/board); `2♥` (421) +683 (+1.62/board).

Default flipped to `Some(15)` 2026-12-06 (jdh8); `None` restores no floor.
The seeded `smoke-default` byte-identity across the flip passed on 2026-12-06
(`scripts/smoke-identity.sh`, pueue 9, output
`ab-results/smoke-identity-c7b73135`): `IDENTICAL` over 400,000 boards (seed
1), candidate snapshot `29b1c9a9` (tree of commit `cd64bb4f`) against control
`c7b73135`, so `american()` (the shipped default system) is byte-identical
across the default flip.

**Wider two-level second doubles (trace only).** Same anchor diff at
`9285a501` (net minus ladder, 409,600 boards, none + both; net passes while
ladder doubles a two-level suit bid, doubler already acted, partner silent),
before `silent_rebid_length` existed (plain / PD for the net):

| First call and seat | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| 2-level suit bid (this knob's scope, pre-leak) | 472 | +899 | +1,479 |
| We opened 1NT | 702 | +1,425 | +3,892 |
| They opened, we overcalled 1NT | 388 | +776 | +1,720 |
| We opened 1-suit, direct (e.g. double of raise) | 732 | +1,576 | +2,435 |
| We opened 1-suit, pass-out (reopening double) | 432 | +101 | +1,539 |
| Takeout double, direct seat | 210 | +346 | +646 |
| Takeout double, pass-out seat | 86 | -31 | +249 |

In the opened 1-suit split, the 12-14 HCP slice is 558 boards (+1,316 plain)
in direct seat vs 323 boards (-133 plain) in pass-out seat (the ladder is
right on the reopening double; keep). The remaining rows are candidates for a
wider two-level floor after this A/B is read; the opener's reopening double
must stay out of any gate.

**The wide floor (2026-12-07).** The new `Option<u8>` knob
`decision.instinct.wide_two_level_double_floor` on `InstinctProfile`
(`american_instinct()`, default `None` = no floor, byte-identical to before;
CLI `bba-gen --ns-wide-two-level-double-floor HCP`, no web toggle) gates both
generic takeout-double rules (weights 90 and 80 in `src/bidding/instinct.rs`)
inside `second_double_floor_ok`. `Some(n)` demands `n` HCP when we already
made a non-pass call other than a two-level suit bid, partner has only
passed, and their live bid is at the two level (`Some(38)` never doubles
there). That covers a one-level suit opener in the direct seat (e.g.
`1♦ (1♠) - (2♠)`), a `1NT` opener, a `1NT` overcaller, a one-level suit
overcaller, and a takeout doubler doubling again. The one exemption is a
one-of-a-suit opener in the pass-out seat (e.g. `1♦ (2♠) - -`): that
reopening double protects a partner who may hold a trap pass, and the trace
says the ladder is right there (12-14 HCP slice: 323 boards, -133 plain;
tested by `wide_two_level_double_floor_spares_the_opener_reopening_double`).
The trace table has no row for a one-level suit overcaller's second double;
the knob includes that class anyway and the A/B will read it as its own
class. Unaffected: two-level suit first calls (`two_level_double_floor`,
default `Some(15)`), the three level (`second_double_floor`, default
`Some(18)`), first-action doubles, any auction where partner has acted, and
penalty-latch doubles.

**Example (`Some(15)`).** After `1♦ (1♠) - (2♠)`, `6.KJ83.AQ92.K743` (13 HCP)
passes where no floor doubles; `6.KQ83.AQ92.AJ43` (16 HCP) still doubles.
After `1♦ (2♠) - -`, the 13-count still doubles (exempt seat).

**The A/B.** Queued through pueue as `wide-two-level-double-floor` via
`scripts/ab-wide-two-level-double-floor.sh` (pueue 11, read below): ladder
(`--our-floor american-instinct`) vs BBA, 819,200 boards per arm per cell,
four vulnerability cells, one fresh seed, arms `base` and `never` (`38`),
results in `ab-results/wide-two-level-double-floor`. Any floor nests inside
`never`, so candidate floors are read off `never` by doubler HCP. Results
will be read by class (first call: `1NT` opening, `1NT` overcall,
one-of-a-suit opening, one-level suit overcall, or double, crossed with
direct versus pass-out seat), then by doubler HCP and length in the doubled
suit within each class. A class that loses leaves the gate. A `1NT` opener
holds 15-17 HCP, so only floors of 16, 17, and `never` bind there; one HCP
floor may not fit every class, in which case the knob needs a scope (a code
change flagged for the maintainer, not guessed). Plain double-dummy is the
verdict, perfect defense (PD) the guard, delta 0.002 IMPs/board. Default
stays `None` until the A/B is read and the maintainer (jdh8) decides.

**Measured (2026-12-07): `never` won 4/4, but two of the five classes lose.**
Pueue 11 (`scripts/ab-wide-two-level-double-floor.sh`, snapshot `05a25d4f`,
`SEED_BASE=1796584208288915937`, `ab-results/wide-two-level-double-floor`),
ladder (`--our-floor american-instinct`) vs BBA, 819,200 boards/arm/cell, four
vulnerability cells (one deal set), delta 0.002 IMPs/board. Plain double dummy
(plain) is the verdict, perfect defense (PD) the guard (a PD-only gain is by
house rule a doubling artifact). `never` vs `base`, plain / PD IMPs/board
(95% CI, fired): none +0.0015 ±0.0013 / +0.0219 ±0.0016 (10,273); ns
+0.0128 ±0.0015 / +0.0354 ±0.0019 (9,778); ew +0.0059 ±0.0015 /
+0.0260 ±0.0018 (10,055); both +0.0175 ±0.0017 / +0.0390 ±0.0020 (9,705): win
4/4 plain, 4/4 PD. All 39,811 divergent boards part at our pass where `base`
doubles a two-level suit bid, partner silent; none is opener's pass-out
reopening double and none follows a two-level suit first call.

Classes pooled over four cells (+ = pass better; dir = direct, po = pass-out):

|Class|Boards|Plain (per bd)|PD|Plain none/ns/ew/both|
|---|---:|---:|---:|---|
|1-suit open, dir|11,699|+21,189 (+1.81)|+31,462|+3,335/+5,778/+4,743/+7,333|
|1NT open, dir|3,086|+5,915 (+1.92)|+16,261|+751/+1,978/+1,032/+2,154|
|1NT open, po|2,379|+4,527 (+1.90)|+11,497|+690/+1,391/+856/+1,590|
|1NT overcall, dir|1,874|+3,123 (+1.67)|+7,725|+400/+997/+606/+1,120|
|1NT overcall, po|5,205|+1,990 (+0.38)|+12,121|-416/+1,056/-181/+1,531|
|1-suit overcall, dir|1,664|-277 (-0.17)|+2,442|-265/+59/-198/+127|
|1-suit overcall, po|895|-890 (-0.99)|+699|-290/-95/-381/-124|
|Double, dir|6,722|+89 (+0.01)|+10,314|-900/+287/-252/+954|
|Double, po|6,287|-4,802 (-0.76)|+7,692|-2,113/-996/-1,361/-332|

By HCP: opener direct gains in all four cells at every HCP 12-18 (12: 1,962
boards +2.75/bd; 13: 2,010 +2.00; 14: 2,347 +2.13; 15: 676 +1.68; 16: 914
+2.42; 17: 996 +1.73; 18: 1,576 +1.14); 19+ is a plain wash (19: 913 boards
+62 total; 20: 209, -113; 21: 96, -23). 1NT opener gains at 15, 16, 17 in both
seats, all four cells. Pass-out 1NT overcaller (typically `(1♠) 1NT (2♠) - -`)
loses at 15-16 HCP (2,905 boards, -1,234 plain), gains at 17-18 (2,300,
+3,224). By doubled-suit length: opener direct 0-1 +1.54/bd, 2 +1.52, 3 +2.24,
4+ +3.42; pass-out doubler with 0-1 cards is where doubling again is most
right (1,892 boards, -3,636 plain, -2,581 PD). Out-of-gate (one-level suit
overcaller, doubler; 15,568 boards): `never` plain none -0.0044 ±0.0007, ns
-0.0009 ±0.0009, ew -0.0027 ±0.0009, both +0.0008 ±0.0010, pooled -5,880 plain
/ +21,147 PD; no floor 15-19 rescues them on plain (none and ew lose at each).

Candidate scope keeps one-of-a-suit openings (direct) and 1NT first calls
(opened or overcalled, either seat). Floors nest inside `never`, so plain
IMPs/board (95% CI) and totals are read off `never` (no direct/scoped arm):

|Cell|Floor 19|Floor 18|Never|No po 1NT (19)|
|---|---:|---:|---:|---:|
|none|+0.0061 ±0.0010|+0.0059 ±0.0009|+0.0058 ±0.0010|+0.0066 ±0.0009|
|ns|+0.0135 ±0.0012|+0.0119 ±0.0011|+0.0137 ±0.0012|+0.0123 ±0.0011|
|ew|+0.0087 ±0.0012|+0.0081 ±0.0011|+0.0086 ±0.0012|+0.0089 ±0.0011|
|both|+0.0166 ±0.0013|+0.0146 ±0.0012|+0.0168 ±0.0013|+0.0147 ±0.0012|
|Total|+36,818|+33,131|+36,744|+34,828|

Floor 19 PD (fired): none +0.0180 ±0.0013 (5,959); ns +0.0258 ±0.0015 (5,644);
ew +0.0197 ±0.0014 (5,827); both +0.0281 ±0.0016 (5,595); +75,053 PD over
23,025 boards. 1NT holds at most 17 (opener) or 18 (overcaller) HCP, so floor
19 never doubles after a 1NT first call and frees only opener's 19+: one HCP
floor fits every kept class. Leaving pass-out 1NT overcaller out too (last
column) is slightly better not vulnerable, worse vulnerable, and lower total.

Status: default stays `None` (no user impact). Recommended: narrow the gate
to that scope (done below) with floor 19. Because scope and
floor came from this run's boards, the narrowed gate owes a direct arm on a
fresh seed before flipping; narrowing and flipping are jdh8's decisions.

**Narrowed (2026-12-07, jdh8).** Dropped one-level suit overcaller and takeout
doubler doubling again (lost in first A/B). `wide_two_level_double_floor` now
binds only when partner has only passed, their live bid is at the two level,
and either (a) our first non-pass call was `1NT` (opened or overcalled, either
seat) or (b) we opened one of a suit in the direct seat (RHO has just acted);
`Some(38)` never doubles there. Still free: opener's pass-out reopening double
(`1♦ (2♠) - -`), two-level suit first calls (`two_level_double_floor`, default
`Some(15)`), the three level (`second_double_floor`, default `Some(18)`),
first-action doubles, partner-acted auctions. At `Some(19)`, `1NT (2♠) - -`
and `(1♠) 1NT (2♠) - -` with `K9.A93.K53.AQJ63` (17 HCP) pass where no floor
doubles. Test `wide_two_level_double_floor_spares_the_opener_reopening_double`
adds the overcaller, the doubler, and both `1NT` auctions. Queued confirmation
A/B via pueue as `wide-two-level-double-floor-19` (verdict owed; scope and
floor set on first run's boards): `scripts/ab-wide-two-level-double-floor.sh`,
arms `base` and `f19` (`--ns-wide-two-level-double-floor 19`), ladder vs BBA,
in `ab-results/wide-two-level-double-floor-19`, 819,200 boards/arm/cell, four
vulnerability cells, fresh seed. Predicted plain IMPs/board (first run): none
+0.0061, ns +0.0135, ew +0.0087, both +0.0166; read pass-out `1NT` overcaller
apart. Plain double dummy verdict, perfect defense guard, delta 0.002; default
stays `None` until jdh8 decides; a flip owes `scripts/smoke-identity.sh`.

**Confirmed (2026-12-07): `Some(19)` won 4/4 on plain and 4/4 on PD.** Pueue
15 (snapshot `978459ae`, `SEED_BASE=1796639108830033854`,
`ab-results/wide-two-level-double-floor-19`), `f19` vs `base`, IMPs/board,
plain / PD:

| Cell | Plain | PD | Fired | Predicted plain |
| --- | --- | --- | --- | --- |
| none | +0.0069 ±0.0010 | +0.0189 ±0.0013 | 6,051 | +0.0061 |
| ns | +0.0139 ±0.0012 | +0.0262 ±0.0015 | 5,717 | +0.0135 |
| ew | +0.0092 ±0.0012 | +0.0205 ±0.0014 | 5,897 | +0.0087 |
| both | +0.0168 ±0.0014 | +0.0283 ±0.0016 | 5,688 | +0.0166 |

All 23,353 divergent boards part at our pass where `base` doubles a two-level
suit bid with partner silent; the first call is `1NT` or a one-of-a-suit
opening in the direct seat, and the doubler holds at most 18 HCP (on 1,819 we
had acted again in between, most often an earlier double). Pooled over the
cells, plain / PD IMPs per board:

| Class | Seat | Boards | Plain | PD |
| --- | --- | --- | --- | --- |
| 1-suit opening | direct | 10,555 | +2.23 | +2.77 |
| `1NT` opening | direct | 3,034 | +1.74 | +5.08 |
| `1NT` opening | pass-out | 2,367 | +1.81 | +4.93 |
| `1NT` overcall | direct | 1,982 | +1.27 | +3.84 |
| `1NT` overcall | pass-out | 5,415 | +0.51 | +2.40 |

The opener gains at every HCP from 12 (+2.70) to 18 (+1.57). The pass-out
`1NT` overcaller splits as round 1 said: 15-16 HCP lose on plain (2,993
boards, −0.51 plain / +0.37 PD per board), 17-18 HCP gain (2,422 boards,
+1.77 / +4.91); by cell the class is −0.17 plain per board at none, +0.05 at
ew, +0.85 at ns, +1.31 at both. Every other class gains in every cell. A
pass-out overcaller exemption below 17 would be worth about +1,500 plain IMPs
on these boards and cost about 1,100 PD. It is built as
`decision.instinct.passout_overcaller_double_below` (default `None`;
`bba-gen --ns-passout-overcaller-double-below 17`) and queued as
`passout-overcaller-double` (`scripts/ab-passout-overcaller-double.sh`,
`base` vs `b17`, fresh seed, read below).

**Flipped (2026-12-07, jdh8): the default is `Some(19)`.** `bba-gen
--ns-wide-two-level-double-floor 0` is the off arm. The seeded
`smoke-default` identity of `american()` against the pre-flip commit
`8e7c5fde` is IDENTICAL (pueue 19 `wide-double-floor-flip-identity`, 400,000
boards, seed 1).

**Measured (2026-12-08): the pass-out overcaller exemption pays only when we
are not vulnerable; default stays `None`.** Pueue 20
`passout-overcaller-double` (`scripts/ab-passout-overcaller-double.sh`,
snapshot dd99a99d, SEED_BASE=1796657277179657172,
`ab-results/passout-overcaller-double`), ladder (`--our-floor
american-instinct`) vs BBA, 819,200 boards/arm/cell, delta 0.002. Arm `b17`
(`--ns-passout-overcaller-double-below 17`) minus `base`, IMPs/board (95% CI,
plain/PD, fired; ns = we are vulnerable): none +0.0008±0.0003/+0.0001±0.0003
(843), ns +0.0002±0.0003/−0.0013±0.0004 (800), ew
+0.0008±0.0003/+0.0002±0.0004 (768), both −0.0001±0.0004/−0.0015±0.0005 (790);
plain win/non-inferior/win/non-inferior, PD
non-inferior/loss/non-inferior/loss. Pooled: +1,347 plain/−2,047 PD IMPs over
3,201 boards (+0.0004/−0.0006 per board observed vs about +0.0005/−0.0003
predicted). Scope clean: all 3,201 divergent boards part at our double where
`base` passes after `(1x) 1NT (2x) - -`, partner silent, doubler 15 or 16 HCP.
By HCP (boards/plain/PD IMPs): 15 HCP none 498/+298/−44, ew 453/+327/+53, ns
475/−55/−733, both 469/−178/−812; 16 HCP none 345/+365/+126, ew 315/+290/+87,
ns 325/+180/−306, both 321/+120/−418. Doubling at 15-16 is right not
vulnerable and a plain wash with a PD loss vulnerable; a not-vulnerable-only
exemption, worth about +0.0008 IMPs/board in two cells (under delta), is not
built. The knob stays `None`.

**Owner ruling (2026-12-08, jdh8):
`decision.instinct.passout_overcaller_double_below` is closed at `None`, and
no not-vulnerable-only scope is built.** The best case for a
vulnerability-scoped build is about +0.0008 IMPs/board in two cells, under
half of delta = 0.002, and it would cost a scope dimension on the knob plus
another 819,200-board run. The knob stays as an opt-in.
