# Worklist item 1: the ladder's doubles

This file holds the trace and A/B reads for worklist item 1, covering
`redoubled_takeout_runout` (Class A runouts after `X (XX)`) and
`second_double_floor` (Class B three-level second doubles). It is part of [the
deterministic campaign](../ml-opt-out.md), and any "§N" reference inside it
points to that plan's sections.

## Worklist item 1 traced: the ladder's doubles (2026-12-02)

**Scope and method.** The 11,010 boards of the `bc64fc7a` net-versus-ladder
diff (409,600 boards, vulnerabilities none and both) where the net passes and
the ladder doubles: +28,768 plain / +51,414 PD for the net. Read off
`diff.floor.{none,both}.jsonl` in the anchor snapshot with an ad hoc script,
classifying each board by doubler's earlier calls, partner's earlier calls,
doubler's HCP, level doubled, and how the ladder's auction ended. A trace, not
a measurement: boards where both floors double are not in the diff.

**The rule.** By their shape these are one ladder rule (inferred from the
hands, not probed rule by rule), the generic takeout double in
`src/bidding/instinct.rs` (weight 90): their live bid is
at most the three level, short in their suits, 12+ HCP, takeout shape, no
penalty latch. It does not check whether the doubler has already shown those
values, whether partner has shown anything, or how high partner must answer.
Doubler's HCP across the 11,010 boards: 12 to 14 on 6,884 (+19,096 plain),
15 to 17 on 3,367 (+8,232), and 18+ on 757 (+1,436).

**The double is not left in.** The ladder's double ends as the final contract
on only 1,009 boards, which are a wash (+244 plain, −65 PD). The other 10,001
boards are worth +28,524 plain. The loss is in what the double sets off, not
in the penalty.

**Class A: redoubled and left in.** On 737 boards (6.7%) BBA redoubles and all
three other seats pass, leaving them in a redoubled partscore: +8,147 plain
(+11.05/board, net wins 651), 28% of the lane's plain worth and +0.0199
IMPs/board across the whole cell set. PD is −1,073 only because PD drops a
real double from a making contract. Example: `1NT 2♣ X - 2♥ X XX - - -` (both
vulnerable, +18 plain), where we overcalled `2♣`, doubled `2♥`, and nobody ran
from `2♥` redoubled. Of the 8,147 IMPs, 5,857 are on doubles by a hand that
had already acted with partner silent. The ladder has a redouble runout in one
auction only, `(1NT) X (XX) - -` (`instinct.doubler_xx_runout`). This is a
missing rule, not a judgement call: after our takeout double is redoubled,
someone must bid.

**Classes B to D (redoubled boards excluded).**

| Class | Boards | Plain | PD | Plain per board fired |
| :--- | ---: | ---: | ---: | ---: |
| B. doubler already acted, partner silent, 12 to 14 HCP | 3,413 | +7,645 | +15,884 | +2.24 |
| B. same, 15 to 16 HCP | 1,641 | +3,091 | +8,254 | +1.88 |
| B. same, 17+ HCP | 1,395 | +2,641 | +8,809 | +1.89 |
| C. doubler already acted, partner acted too | 2,089 | +4,372 | +11,706 | +2.09 |
| D. doubler's first action | 1,735 | +2,872 | +7,834 | +1.66 |

Class B is the opener's reopening double and the overcaller's second double: a
minimum that has already bid its hand doubles again, and a partner who could
not act the first time must answer one level higher. Within B at 12 to 14 HCP,
the three-level doubles are 1,683 boards for +5,372 plain / +10,984 PD; the
two-level ones are 1,305 boards for +1,544 / +3,490, and the balancing
two-level double after we opened is the one cell where the ladder is right
(327 boards, −75 plain).

**After the double (all 11,010 boards).** Their side passes and partner bids
on 7,693 boards (+16,473 plain, +45,009 PD); their side acts and partner
passes on 2,159 (+11,884, +6,025; this holds the redoubles); everyone passes
on 1,118 (+449). In the net's auction they declare on 8,581 boards; in the
ladder's we declare instead on 5,863 (+12,397 plain, +45,976 PD) and are
doubled there on a further 856 (+8,339, +9.74 a board).

**Proposed order of work.**

1. **Authored and measured 2026-12-02, plain win 4/4, default on 2026-12-03**
   (`decision.instinct.redoubled_takeout_runout`,
   `scripts/ab-redoubled-takeout-runout.sh`).
   Class A: author the run from a redoubled takeout double (advancer bids as
   if the redouble were a pass; failing that, the doubler runs). A ladder rule
   the net arm never runs, so it follows the first row of the §4 ship table.
   Largest per-board swing, smallest rule.

   **Measured 2026-12-02: won 4/4 on plain, lost 4/4 on PD.** At `d7f3ec01`
   (819,200 boards/cell vs BBA, `--our-floor american-instinct`), plain gains
   +0.0227 to +0.0309 IMPs/board (+87,138 on 16,848/3,276,800 boards; 10,917
   wins, 5,141 losses); PD loses 4/4 (−0.0147 to −0.0240, −62,365), recorded,
   not a veto, because `ns_score_bid` scores making contracts undoubled while
   pricing failing escapes doubled. All 16,848 part directly over `X (XX)` (no
   opener gate): 16,837 runouts over base pass and 11 (three deals across
   cells) changing a base bid, notably `1♣ (X) 1♥ (1♠) X (XX)` passing instead
   of `2♣` (−18 to −19/cell). Both phases gain (competitive 4,885, +36,134;
   defensive 11,963, +51,004), and all redoubled levels (one 9,129, +39,947;
   two 5,059, +34,862; three 2,649, +12,369). Suit escapes gain +79,648 on
   13,699 (`1♦` wash: 310, −24); NT gains +7,530 plain / −24,182 PD on 3,138
   (`1NT` +2,472, `2NT` +700, `3NT` +4,358 / −14,552 PD, plain-positive at
   every strength band despite near-yarborough −19 to −21 outliers). By length
   in their redoubled suit: NT 0-4 +9,060 (2,532), 5 −1,075 (501), 6 −455
   (105); suit 0-2 +39,536 (4,673), 3 +30,401 (5,303), 4 +9,818 (3,089), 5 −162
   (605), 6 +55 (29). Running with 5+ of their trumps loses about 1,640 plain
   IMPs over 1,240 boards, an unauthored "sit with five" lead worth about
   +0.0005 IMPs/board. Inert under the shipped net floor; flipping the default
   is jdh8's call.

   **Default on since 2026-12-03 (jdh8's call), gated.** Holding five or more
   of their trumps, advancer passes at weight 135 (settle floor), whatever the
   honors; four still run; a trump stack still sits. Trace: running on five or
   more lost 1,637 plain IMPs over 1,240 boards (notrump 606, −1,530; suit 634,
   −107), projecting about +0.0005 IMPs/board (unmeasured). Ladder-only, inert
   under the shipped net floor (`american()` unaffected).

   **Confirmed 2026-12-03: the shipped default won 4/4 on plain.** Ran
   `scripts/ab-redoubled-takeout-runout.sh` (pueue 84, snapshot `7841b0af`,
   tree of commit `708b54d4`, output `ab-results/redoubled-takeout-runout-sit5`,
   fresh seed 1796282372375227025, 819,200 boards/cell vs BBA, both arms
   `--our-floor american-instinct`; arm `runout` is the shipped default,
   runout plus the five-trump sit, minus arm `base`
   `--no-ns-redoubled-takeout-runout`). Plain / PD IMPs per board (95% CI;
   fired count, plain IMPs/fired): none +0.0250 ±0.0015 / −0.0149 ±0.0012
   (4,005, +5.11), ns +0.0233 ±0.0016 / −0.0183 ±0.0013 (4,127, +4.62), ew
   +0.0324 ±0.0018 / −0.0183 ±0.0014 (3,928, +6.76), both +0.0305 ±0.0019 /
   −0.0230 ±0.0015 (4,039, +6.19); delta 0.002. PD lost 4/4, recorded and not a
   veto (same scorer artifact as the first run; against BBA the real doubles
   are already in plain). Pooled over 3,276,800 boards: 16,099 divergent,
   +91,077 plain / −61,099 PD IMPs, 10,838 wins and 4,542 losses on plain,
   +0.0278 plain/board; all 16,099 part at our call directly over `X (XX)`. By
   phase: competitive 4,697 boards (+37,059 plain), defensive 11,402 (+54,018).
   By redoubled level: one 8,650 boards (+40,962), two 4,901 (+37,413), three
   2,548 (+12,702). By escape kind: suit escapes 13,494 boards (+81,241 plain /
   −39,530 PD), notrump escapes 2,597 (+9,860 plain / −21,555 PD; 3NT 1,479
   boards, +5,252 / −13,900). By advancer's length in their redoubled suit:
   notrump escapes 0-4 only (2,597 boards); suit escapes 0-2 4,765 boards
   (+38,039), three 5,489 (+32,199), four 3,240 (+11,003). No divergent board
   has advancer act with five or more of their trumps: the sit holds. Side
   effect of the sit: on 8 boards (two deals repeated across the four cells)
   the default passes with five of their trumps where base already bid `1♠` on
   a five-card spade suit (`(1♦) X (XX)` and `(1♥) X (XX)`), net −24 plain /
   −14 PD; negligible, noted as an interaction, not acted on. Against the first
   run's pooled +0.0266/board (seed 1796214426642422299, before the sit
   existed), this run is +0.0278, but the seeds differ and the gate's projected
   +0.0005/board is below what the two runs can resolve between them; the
   gate's own gain stays unmeasured, and what is confirmed is the shipped
   default as a whole.
   The seeded `smoke-default` byte-identity across the flip passed on
   2026-12-03 (`scripts/smoke-identity.sh`, pueue 85, output
   `ab-results/smoke-identity-a6677991`): `IDENTICAL` over 400,000 boards (seed
   1), candidate snapshot `974f61bf` (tree of commit `708b54d4`) against
   control `a6677991`, so `american()` (the shipped default system) is
   byte-identical across the default flip (non-inferiority proof for the
   shipped system).
2. **Authored 2026-12-03, won 4/4, default `Some(18)` since 2026-12-04**: Class B at the three level.
   Added `decision.instinct.second_double_floor: Option<u8>` (default `None`,
   byte-identical; `bba-gen --ns-second-double-floor HCP`, no web toggle).
   `Some(n)` requires `n` HCP of both generic takeout-double rules when the
   doubler has made a non-pass call, partner has only passed, and their live
   bid is at the three level (`Some(38)` never doubles there); first-action,
   two-level, and active-partner doubles are unchanged. Queued
   `scripts/ab-second-double-floor.sh` (`--our-floor american-instinct` vs BBA,
   819,200 boards/cell, four vul cells, one seed): `base`, `f15`, `f16`, and
   `never` (38). Plain DD is the verdict, PD the guard; default stays off until
   read. `f16` minus `f15` isolates the 15 HCP band; `never` minus `f16`
   isolates 16+, bounding the lane (all-level +1.88, +1.89 vs +2.24/board).
   **Read 2026-12-04: all three arms won 4/4 on plain and PD; default flip owed
   to jdh8.** `scripts/ab-second-double-floor.sh` (pueue 87, snapshot
   `73b79994`, tree of commit `980097c8`, `SEED_BASE=1796303001198478868`,
   `ab-results/second-double-floor`) ran ladder
   (`--our-floor american-instinct`) against BBA over 819,200 boards/arm/cell
   (none, ns, ew, both; ns = we vulnerable), testing `f15`, `f16`, and `never`
   (38) against `base` at delta 0.002 IMPs/board. Plain/PD IMPs/board (95% CI,
   fired): `f15` none +0.0162±0.0012/+0.0429±0.0018 (7,035), ns
   +0.0279±0.0014/+0.0487±0.0020 (5,757), ew +0.0181±0.0014/+0.0417±0.0019
   (7,166), both +0.0318±0.0016/+0.0537±0.0021 (6,001); `f16` none
   +0.0181±0.0014/+0.0520±0.0020 (8,783), ns +0.0328±0.0016/+0.0598±0.0022
   (7,232), ew +0.0201±0.0016/+0.0500±0.0021 (8,909), both
   +0.0376±0.0017/+0.0657±0.0023 (7,491); `never` none
   +0.0169±0.0017/+0.0728±0.0024 (13,677), ns +0.0404±0.0020/+0.0863±0.0027
   (11,204), ew +0.0208±0.0019/+0.0708±0.0026 (14,091), both
   +0.0475±0.0021/+0.0962±0.0028 (11,684). Every divergent board parted at our
   pass where `base` doubled a three-level bid (0 exceptions of 109,030
   divergent rows), and the arms nested exactly (`f15` matched `never` on 12 to
   14 HCP doublers), so any floor could be read off `never` by doubler HCP.
   Pooled on `never` (50,656 boards, +102,823 plain, +267,156 PD), per-board
   plain/PD by HCP was 12-14 +2.97/+5.90 (25,959), 15 +1.85/+5.14 (6,456), 16
   +1.49/+4.69 (5,923), 17 +1.40/+4.90 (5,254), 18 -0.03/+4.06 (3,570), and 19+
   -0.63/+3.66 (3,494); by opener, neither side stood out (they opened 28,452
   at +2.18 plain/board; we opened 22,204 at +1.84). Per cell on plain, the 15,
   16, and 17 bands each gained in all four cells clear of zero; 18 lost not
   vulnerable (none -0.0012±0.0004, ew -0.0006±0.0005) and gained vulnerable
   (ns +0.0007±0.0005, both +0.0010±0.0005); 19+ lost not vulnerable (none
   -0.0019, ew -0.0012) and was flat vulnerable (ns -0.0001, both +0.0005, each
   ±0.0005). Strength was thus the fix through 17 HCP. Best single floor was 18
   (pass on 17 or fewer), not run directly, read off `never` as plain/PD: none
   +0.0200±0.0016/+0.0664±0.0023 (11,785), ns +0.0397±0.0018/+0.0779±0.0025
   (9,737), ew +0.0226±0.0018/+0.0630±0.0024 (11,996), both
   +0.0460±0.0020/+0.0855±0.0026 (10,074); a vulnerability-split floor (`never`
   when vulnerable) would add about +0.001/board in vulnerable cells and was
   not built.
   **Flipped 2026-12-04 (jdh8): default `Some(18)`.** The 17 band is what
   separates a floor of 18 from 17, and it gained in all four cells (none
   +0.0008±0.0005, ns +0.0034±0.0006, ew +0.0009±0.0006, both
   +0.0039±0.0007), on one seed and below δ when not vulnerable. `bba-gen
   --ns-second-double-floor 0` restores no floor.
   The seeded `smoke-default` byte-identity across the flip passed on
   2026-12-05 (`scripts/smoke-identity.sh`, pueue 89, output
   `ab-results/smoke-identity-039ca570`): `IDENTICAL` over 400,000 boards (seed
   1), candidate snapshot `e87af985` (tree of commit `9285a501`) against
   control `039ca570`, so `american()` (the shipped default system) is
   byte-identical across the default flip (non-inferiority proof for the
   shipped system). The re-anchor at `9285a501` is read below ("The second
   worklist") and in §10.
3. Classes C and D only if 1 and 2 hold: no single shape stands out there.

## Opener's reopening double at the three level: traced and authored (2026-12-18)

`second_double_floor` (default `Some(18)`) asks 18 HCP of any three-level
takeout double by a hand that has already acted while partner has only
passed. It was traced on doubles of a raised or rebid suit. Opener's
reopening seat over LHO's jump overcall, `1♦ (3♠) - - ?`, falls under it too,
though partner's pass there says less: a penalty pass, or values short of a
free bid at the three level. `.AT73.AKT54.KJ43` (15 HCP, a spade void)
passes.

### Anchor trace (`3b7459de`)

Snapshot `ab-results/anchor/2026-12-18-170bb741/` (409,600 boards, cells none
and both) lists boards where the learned floor ("net") parts from the ladder
(`american_instinct()`), in net minus ladder IMPs. A trace counts the net's
choices and its own continuations, so its totals are upper bounds for a rule,
not a measurement; boards where both floors pass are absent.

In opener's three-level reopening seat, the net doubles where the ladder
passes on 132 boards, +498 plain / +5 PD IMPs.

By opener's HCP:

| HCP | Boards | Plain IMPs | PD IMPs |
| --- | ---: | ---: | ---: |
| 12-14 | 20 | +55 | -10 |
| 15-17 | 96 | +417 | +89 |
| 18 or more | 16 | +26 | -74 |

By opener's length in their suit:

| Length in their suit | Boards | Plain IMPs | PD IMPs |
| --- | ---: | ---: | ---: |
| Void | 18 | +133 | +106 |
| Singleton | 94 | +338 | -16 |
| Doubleton | 4 | +1 | -11 |
| Three | 16 | +26 | -74 |

For comparison, the same reopening seat at lower levels (not authored): one
level 155 boards, +319 plain / +201 PD IMPs; two level 297 boards, +166
plain / +134 PD IMPs.

### Knob authored

Added to `InstinctProfile`:
`decision.instinct.reopening_double_floor: Option<u8>`, default `None` and
byte-identical while off. `Some(n)` replaces `second_double_floor` with `n`
when we opened one of a suit, LHO overcalled a suit at the three level and
partner and RHO passed. `three_level_double_floor` (`Some(15)`) and the two
shape gates (`three_level_double_minor_support`,
`three_level_double_shortness = Some(2)`) still bind, so any value under 15
acts as 15 and a hand with three cards in their suit still passes. RHO's
raise to three (`1♦ (1♠) - (3♠)`) is not this seat and is unchanged. Partner
answers with the forced-advance rules of any takeout double, or passes for
penalty on a trump stack.

- CLI: `bba-gen --ns-reopening-double-floor <HCP>`.
- Test: `reopening_double_floor_frees_openers_three_level_double`.

### A/B `reopening-double` (queued 2026-12-18)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-reopening-double.sh`; verdict is owed and is read with `/pueue`.
Ladder vs BBA (`--our-floor american-instinct` on both arms), one fresh seed,
819,200 boards per arm per cell, four cells, arms `base` and `r15`
(`Some(15)`). Plain DD is the verdict and PD is the guard, delta 0.002
IMPs/board, a scorer's verdict is its worst cell; against BBA a PD loss is
recorded and is no veto.

Upper-bound prediction from the trace: fires on about 0.03% of boards (about
250 a cell), +0.0010 plain / +0.0002 PD.

Pre-registered decision rule (agent's proposal; jdh8 may replace it before
the read; a flip is jdh8's and owes `scripts/smoke-identity.sh` with
`default`):

- The knob adds doubles, so plain DD arbitrates and PD is a double-blind
  column (`measurement.md`, domain addendum).
- `r15` wins plain in all four cells: `Some(15)` proposed.
- Plain non-inferior everywhere without winning every cell: stays `None`, a
  recorded opt-in.
- A plain loss in any cell: stays `None`, worst boards traced by class
  (partner's forced advance on a bust vs the doubles he leaves in).

### Read (2026-12-19): `r15` wins plain 4/4; `Some(15)` is proposed

`r15` (`reopening_double_floor = Some(15)`, 15-17 HCP) wins plain 4/4, so
under the 2026-12-18 pre-registered rule (agent's proposal, not replaced:
plain win 4/4 -> propose `Some(15)`; plain non-inferior without winning
every cell -> stays `None`; a plain loss in any cell -> stays `None` and
owes a trace) `Some(15)` is proposed. Run: pueue 6 `reopening-double`,
`scripts/ab-reopening-double.sh`, `american_instinct()` vs BBA, 819,200
boards/arm/cell, `SEED_BASE=1797637461575226309`, snapshot `d5ac9016`
(unsigned at run time), delta 0.002 IMPs/board. Because the knob adds
doubles, plain DD arbitrates and PD is a double-blind column (recorded, no
veto). Pooled: 1,167 boards, +3,373 plain / -1,325 PD IMPs.

| Cell | Fired | Plain | PD |
| --- | --- | --- | --- |
| none | 300 (0.04%) | +0.0013 +-0.0003 (win) +1105 | +0.0001 +-0.0003 (non-inferior) +75 |
| ns | 272 (0.03%) | +0.0007 +-0.0003 (win) +604 | -0.0006 +-0.0004 (loss) -485 |
| ew | 302 (0.04%) | +0.0014 +-0.0003 (win) +1151 | -0.0001 +-0.0003 (non-inferior) -98 |
| both | 293 (0.04%) | +0.0006 +-0.0004 (win) +513 | -0.0010 +-0.0004 (loss) -817 |

**Prediction vs measured.** Predicted (upper bound): about 0.03% of boards,
about 250 a cell, +0.0010 plain / +0.0002 PD. Measured: 0.03% to 0.04%, 272
to 302 a cell, +0.0006 to +0.0014 plain, +0.0001 to -0.0010 PD. Where not
vulnerable it beats the "upper bound"; where vulnerable, about 60% of it.

**Read-first check.** Passes: all 1,167 divergent boards part where `r15`
doubles and base passes after `1x (3y) - -`, opener's turn, 15 to 17 HCP.

**Breakdown** (pooled over the four cells: boards, plain / PD IMPs, mean
plain/board +-95%). Opener HCP: 15 (347, +1,072 / -166, +3.09 +-0.77), 16
(387, +656 / -810, +1.70 +-0.77), 17 (433, +1,645 / -349, +3.80 +-0.71).
Opener length in their suit: void (154, +672 / +96, +4.36 +-1.20), singleton
(841, +2,664 / -762, +3.17 +-0.50), doubleton (172, +37 / -659, +0.22 +-1.15).
Their suit: `3♣` (192, +776 / +119, +4.04 +-1.01), `3♦` (299, +1,485 /
+357, +4.97 +-0.75), `3♥` (313, +936 / -426, +2.99 +-0.78), `3♠` (363,
+176 / -1,375, +0.48 +-0.85). Partner's answer: pass, leaving the double
in (195, +1,043 / +0, +5.35 +-0.75; down or flat on 179 for +1,201, makes
on 16 for -158; four trumps on 175, five on 20), three-level suit (419,
+1,635 / +558, +3.90 +-0.65), suit game (125, +852 / +359, +6.82 +-1.26),
four-level suit below game (29, -88 / -295), `3NT` (399, -69 / -1,947,
-0.17 +-0.80). Final contract: theirs doubled (386, +2,077 / +921,
+5.38 +-0.70), ours undoubled (735, +1,329 / -2,267, +1.81 +-0.54), theirs
undoubled (33, +103 / +171), ours doubled (13, -136 / -150).

**Weak spot.** Partner's `3NT` answer, 399 boards (a third of the lane):
not vulnerable 205 (+567 / -144, +2.77 +-1.01 a board), vulnerable 194
(-636 / -1,803, -3.28 +-1.09); by cell +208 / -248 / +359 / -388 plain.
By advancer's HCP: 0-5 (72, -282 / -589, -3.92 +-1.67), 6-7 (142, -95 /
-696), 8-9 (126, +144 / -526), 10 or more (59, +164 / -136). It is the
floor's answer (a stopper and nowhere to go), not authored for this seat:
`Q9.AT92.854.9832` bids a vulnerable `3NT` over `1♦ (3♠) - - X` (-11 plain
/ -18 PD). This is all of the gap between vulnerable and non-vulnerable
cells: without the `3NT` answers the four cells read +897 / +852 / +792 /
+901 plain IMPs, and over `3♠` there is no three-level suit to retreat to,
which is why spades is the flat suit. Reading (agent's, post hoc): the
double is right; advancer's answer on a bust with a stopper is the loser
when vulnerable. A floor on the `3NT` answer to this double (or a pass
with length, or a four-level suit) is offered, not authored, and would be
measured on top of `Some(15)`.

**Left to jdh8.** Flip to `Some(15)` (plain win 4/4, PD loss at ns and both
recorded); owes `scripts/smoke-identity.sh ... default`. The `3NT` answer is
a follow-up, not a condition: the cells where it loses still win plain.

**Flipped (jdh8, 2026-12-19): the default is `Some(15)`.** On the same-day A/B
`reopening-double` (`american_instinct()` vs BBA, one fresh seed, 819,200
boards/cell), `reopening_double_floor = Some(15)` scored +0.0013 / +0.0007 /
+0.0014 / +0.0006 plain (win 4/4 at none / ns / ew / both), while PD was
+0.0001 / -0.0006 / -0.0001 / -0.0010, non-inferior at none and ew and a loss
at ns and both, a recorded trade-off (the knob adds doubles; no veto against
BBA). The advancer's `3NT` answer (vulnerable 194 boards, -636 / -1,803) stays
a recorded lead, not authored: jdh8 holds it until a trace prices what the
advancer should bid instead (a pass with the stopper, or a four-level suit).
`None` restores it; `bba-gen --ns-reopening-double-floor HCP` overrides only
when given with no `None` flag, so the runner's `base` arm is no longer off at
HEAD (rerun from a pre-flip checkout); the unit test asserts the new default
and builds its off arm explicitly. `american_instinct()` and
`strawberry_instinct()` (same ladder) move by design; `american()` should not
(contested/defensive position, net floor answers without consulting the rule):
`smoke-four-flips` (`scripts/smoke-identity.sh`, `default`, 400,000 boards,
seed 1, control `6baeaae8`) read IDENTICAL on 2026-12-20, and the next BBA anchor ran
as `anchor-six-flips` (the fourteenth worklist, read 2026-12-21).

## Opener's redouble of the reopening double: traced and authored (2026-12-22)

When we open one of a suit, two passes follow, and RHO doubles in the
pass-out seat (`1♦ - - (X) ?`, any number of leading passes), the ladder
passes; a six-card suit rebids. Authored and queued at jdh8's request
(2026-12-22).

### Anchor trace (`f2627ded`)

Snapshot `ab-results/anchor/2026-12-21-e77719c3` (the sixteenth anchor,
`f2627ded`; the directory carries the unsigned twin `e77719c3`), 204,800
boards a cell in cells none and both (409,600 in all), is read in net minus
ladder IMPs (plain / PD) on contract-divergent boards charged to the first
divergent call. Where the net redoubles in this seat and the ladder passes:

- On 18 HCP or more: 89 boards, +147 / +217 (both 46, +85 / +94; none 43,
  +62 / +123): 44 on 18 HCP (+101 / +141), 37 on
  19 (+56 / +94), 8 on 20 or 21.
- The net also redoubles on six boards on 17 HCP.
- After the redouble, the commonest continuation is LHO's one-level suit
  passed back to opener: `(1♥) - -` 32 boards, `(1♠) - -` 15, `(2♣) - -` 14.

### Knob authored

Added to `InstinctProfile`:
`decision.instinct.opener_redouble: Option<u8>`, default `None` and
byte-identical while off. `Some(n)` redoubles on `n` HCP when we opened one
of a suit, two passes follow, and RHO doubles in the pass-out seat. Rule
weight 105, above the six-card rebid (100). The redouble alone is authored:
it is natural (strength), names no suit and needs no alert, and it carries no
reading (the reader takes no count from a redouble). Opener's next call and
partner's answer are the ladder's as they stand, which is where a loss would
sit. Example: `AQ4.K3.AQJ84.Q52` (18 HCP) passes `1♦ - - (X)` on the ladder and
redoubles under `Some(18)`; `AQ4.K3.AQJ84.J52` (17) still passes. It is a ladder
rule with no reading change, so the net arm (`american()`) never runs it and
cannot move.

- CLI: `bba-gen --ns-opener-redouble <HCP>`.
- Test: `opener_redouble_shows_the_strong_opening`.

### A/B `opener-redouble` (queued 2026-12-22)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-opener-redouble.sh` (results in `ab-results/opener-redouble`,
about 3 hours); the verdict is owed and is read with `/pueue`. Ladder vs BBA
(`--our-floor american-instinct` on both arms), one fresh seed, 1,638,400
boards per arm per cell, four cells (none, ns, ew, both), arms `base` and
`x18` (`Some(18)`). Plain DD is the verdict and PD the guard, delta 0.002
IMPs/board, a scorer's verdict is its worst cell; against BBA a PD loss is
recorded and is no veto.

Upper-bound prediction from the trace (the net picks its hands and plays its
own continuations): fires on about 0.02% of boards (about 400 a cell),
+0.0004 / +0.0005 IMPs/board; plain half-width about 0.0002, so a win is not
assured even if the trace holds.

Pre-registered decision rule (in the runner's header, agent's proposal; jdh8
may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- `x18` wins plain 4/4, or is plain non-inferior 4/4 with a PD win 4/4:
  `Some(18)` is proposed.
- Plain non-inferior without either: stays `None`, a recorded opt-in; the
  continuations (opener's second call, partner's answer, a reading) are
  offered as the follow-up if the per-board gain is positive.
- A plain loss in any cell: stays `None`, worst boards traced by class first.

### Read (2026-12-23): plain non-inferior, a win in three cells; the knob stays `None`

**Setup.** Pueue 6 `opener-redouble`, queue snapshot `0e9c1545` (a worktree
snapshot of the authoring, not a main commit), runner
`scripts/ab-opener-redouble.sh`, `SEED_BASE=1797951452041709751`. Ladder
(`american_instinct()`) vs BBA, 1,638,400 boards per arm per cell across four
cells, 3.4 hours. Arms: `base` (knob `None`: opener passes the reopening
double) and `x18` (`opener_redouble = Some(18)`).

**Read-first check.** Held. All 833 divergent boards part where `x18`
redoubles and `base` passes after `1x - - (X)`, opener holding 18 HCP or
more; `base` makes no other call there (no six-card rebid outranks the pass
on these boards).

**Results.** IMPs/board (+- is the 95% half-width, five decimals because the
effect is small); tool verdicts at delta 0.002.

| Cell | Fired | Plain | PD | IMPs (plain / PD) | Verdicts (plain / PD) |
| --- | ---: | --- | --- | --- | --- |
| none | 215 | +0.00020 +-0.00012 | +0.00004 +-0.00011 | +324 / +61 | win / non-inferior |
| ns | 212 | +0.00014 +-0.00015 | +0.00006 +-0.00011 | +225 / +94 | non-inferior / non-inferior |
| ew | 199 | +0.00024 +-0.00013 | -0.00004 +-0.00012 | +388 / -58 | win / non-inferior |
| both | 207 | +0.00020 +-0.00015 | +0.00000 +-0.00012 | +329 / +4 | win / non-inferior |

Total across the four cells: +1,266 / +101 IMPs on 833 fired boards.

**Breakdown.** Four cells pooled (boards, plain / PD IMPs). The whole plain
gain is the redouble passed out. `1x - - (X) XX - - -` ends the auction on
216 boards (+1,402 / -117). On 160 of them `base` played the opening doubled
(BBA's advancer passed the double for penalty) and `x18` plays the same
contract redoubled (+814 / 0); on 30 `base` let them play at the one level,
and on 26 more it ended elsewhere. The other 617 boards, where someone bids
over the redouble, are -136 / +218.

By LHO (their advancer) over the redouble:

| LHO over `XX` | Boards | Plain / PD |
| --- | ---: | --- |
| Passed | 220 | +1,445 / -73 |
| Suit at the one level | 262 | -121 / -252 |
| `1NT` | 12 | +6 / +70 |
| Two level | 337 | -93 / +327 |
| Three level | 2 | +29 / +29 |

The next calls that lose: after LHO's one-level suit and partner's pass,
the doubler bids again at the two level on 38 boards (-158 / -175) and at
the three level on 7 (-37 / -50). After LHO's two-level bid and two passes
it is opener's turn again on 265 boards (-242 / +343; the redouble bought
nothing plain). Partner's `3NT` over LHO's bid, on a hand that passed the
opening, is 14 boards (-25 / -50).

By opener's HCP (19 and up is 475 boards, +1,073 / +224; 18 alone is +0.54
plain a board):

| Opener HCP | Boards | Plain / PD |
| --- | ---: | --- |
| 18 | 358 | +193 / -123 |
| 19 | 259 | +576 / -5 |
| 20 | 131 | +292 / +135 |
| 21 and up | 85 | +205 / +94 |

By the opening:

| Opening | Boards | Plain / PD |
| --- | ---: | --- |
| `1♠` | 334 | +834 / +261 |
| `1♥` | 261 | +485 / +128 |
| `1♦` | 138 | +77 / -75 |
| `1♣` | 100 | -130 / -213 |

By opener's length in the opened suit (three and four cards together, the
balanced 18-19 minor openings, are 70 boards, -105 / -196):

| Suit length | Boards | Plain / PD |
| --- | ---: | --- |
| 3 | 28 | -24 / -98 |
| 4 | 42 | -81 / -98 |
| 5 | 627 | +972 / +77 |
| 6 | 123 | +314 / +137 |
| 7 | 13 | +85 / +83 |

By `x18`'s final contract:

| Final contract (`x18`) | Boards | Plain / PD |
| --- | ---: | --- |
| Opening redoubled | 216 | +1,402 / -117 |
| Ours higher, partscore | 269 | +89 / -80 |
| Ours higher, game or slam | 144 | -86 / -239 |
| Theirs undoubled | 137 | -332 / +71 |
| Theirs doubled | 67 | +193 / +466 |

Worst boards (-13 or -14 plain) fall into three kinds: the redouble passed
out and going down (`A92.A8765.KQ7.KQ`, `1♥ - - (X) XX - - -`, -13);
partner's ladder answer to the redouble (opposite `AK.KQ62.KJ95.K98`,
`1♦ - - (X) XX (1♠) 3NT`, where `base` doubles `1♠` for penalty, -14); and
partner pulling opener's double of their runout (opposite
`AK864.K8.A762.AK`, `1♠ - - (X) XX (2♣) - - X - 2♥`, where `base` sat for
`1♠` doubled, -13).

**Against the prediction.** The upper bound from the anchor trace was about
0.02% fired (about 400 a cell) and +0.0004 / +0.0005 IMPs/board. Measured
199 to 215 a cell (0.01%), +0.0001 to +0.0002 plain, and PD flat: half the
boards, half the plain rate, and none of the PD.

**Verdict.** `x18` wins plain in three cells and is non-inferior at ns
(+0.00014 +-0.00015); PD is non-inferior in all four cells and wins none.
That is neither route to a proposal (plain win 4/4, or plain non-inferior
4/4 with PD win 4/4), so under the pre-registered rule `opener_redouble`
stays `None`, a recorded opt-in. The per-board gain is positive (+1.52 plain
IMPs a fired board), so the rule's follow-up applies: the continuations are
offered, not queued.

**What is owed.** Nothing is queued. Offered to jdh8 as the follow-up, in
order of evidence: (1) a 19 HCP floor, or five cards in the opened suit,
removing the classes that are negative on this seed (read off this seed, so
it owes a fresh one); (2) partner's calls after the redouble (the `3NT`
jump on a hand that passed the opening, and the pull of opener's double of
their runout); (3) a reading for partner. Caveat for any re-measure: the
plain gain rests on BBA passing out the redouble on 216 boards, which PD
prices at -117.

### A/B `opener-redouble-19` (queued 2026-12-23)

Asked for by jdh8 on 2026-12-23 as the follow-up to the read above. Runner
`scripts/ab-opener-redouble-19.sh` (results in
`ab-results/opener-redouble-19`), ladder vs BBA, one fresh seed, 3,276,800
boards per arm per cell, four cells, arms `base` and `x19`
(`opener_redouble = Some(19)`); no code changes, the knob is the HCP floor.
Predicted from the `x18` seed's boards on 19 HCP or more: about 240 fired a
cell, +0.00016 plain / +0.00003 PD IMPs/board, plain half-width about
0.00008. The pre-registered rule is the `x18` rule with `Some(19)` as the
proposal; without a 4/4 win the HCP floor closes and partner's calls after
the redouble are the remaining follow-up. The verdict is owed and is read
with `/pueue`.

### Read (2026-12-23): `x19` wins plain 4/4; `Some(19)` is proposed

**Setup.** Pueue 13 `opener-redouble-19`, worktree at `d4c43b7c` (main, no code
change: the knob is the HCP floor), runner `scripts/ab-opener-redouble-19.sh`,
`SEED_BASE=1797980845978641839` (fresh; not the `x18` seed), ladder
(`american_instinct()`) vs BBA, 3,276,800 boards per arm per cell across four
cells in 6.2 hours. Arms: `base` (knob `None`: opener passes the reopening
double) and `x19` (`opener_redouble = Some(19)`).

**Read-first check.** Held. All 825 divergent boards part where `x19` redoubles
and `base` passes, at opener's turn after `P* 1x - - (X)`, on 19 HCP or more;
`base` makes no other call there.

**Results.** IMPs/board (+- is the 95% half-width from the jsonl sum of
squares; tool verdicts at delta 0.002). Positive IMPs favor `x19`; fired counts
divergent boards.

Cell | Fired | Plain | PD | IMPs (plain / PD) | Verdicts
--- | ---: | ---: | ---: | ---: | ---
none | 222 | +0.00012 +-0.00006 | -0.00001 +-0.00005 | +377 / -30 | win / non-inferior
ns | 209 | +0.00012 +-0.00008 | +0.00007 +-0.00005 | +400 / +219 | win / win
ew | 194 | +0.00013 +-0.00006 | -0.00003 +-0.00006 | +425 / -112 | win / non-inferior
both | 200 | +0.00019 +-0.00008 | +0.00006 +-0.00006 | +607 / +211 | win / win

Total IMPs: +1,809 / +288 (plain / PD) on 825 boards.

**Breakdown.** Four cells pooled (boards, plain / PD IMPs; plain half-width in
parentheses where given). By opening: `1♠` 350, +848 / +183; `1♥` 226,
+744 / +132; `1♦` 125, +245 / +138; `1♣` 124, -28 (+-143) / -165. By opener's
length in the opened suit: five or more 755, +1,927 (+-455) / +473; three or
four 70, -118 (+-109) / -185.

By opener's HCP:

Opener's HCP | Boards | IMPs (plain / PD)
--- | ---: | ---:
19 | 529 | +1,164 (+-367) / +264
20 | 215 | +542 (+-249) / +115
21 | 81 | +103 (+-150) / -91

By whether the redouble was passed out: passed out on 202 boards, +1,792
(+-305) / -126; not passed out on 623, +17 (+-355) / +414. Per cell, the
passed-out redouble is 50 / 52 / 50 / 50 boards at none / ns / ew / both for
+400 / +547 / +330 / +515 plain; the rest per cell is -23 / -147 / +95 / +92
plain. As on the `x18` seed (216 boards, +1,402 / -117 there), the whole plain
gain is the redoubled contract played: making redoubled overtricks that plain
DD counts and PD's perfect defense does not concede.

By LHO's call over the redouble (doubler's partner, who ran or sat):

LHO's call | Boards | IMPs (plain / PD)
--- | ---: | ---:
pass | 214 | +1,757 / -161
`1♦` | 21 | -83 / -113
`1♥` | 125 | +327 / +250
`1♠` | 114 | +74 / -143
`2♣` | 128 | -142 / +215
`2♦` | 102 | -22 / +193
`2♥` | 117 | -90 / +71
`3♦` | 4 | -12 / -24

Of the 214 passes, 202 are passed out. After LHO bid (611 boards), partner's
call was: pass 520, -403 (+-319) / +63; `4♠` 65, +317 (+-132) / +250; `4♥` 20,
+132 / +130; `3NT` 6, +6 / +6.

By how `x19`'s auction ended, apart from the 202 redoubled:

`x19` auction ending | Boards | IMPs (plain / PD)
--- | ---: | ---:
Ours undoubled | 411 | +92 / -283
Ours doubled | 26 | -53 / -35
Theirs undoubled | 110 | -159 / +285
Theirs doubled | 76 | +137 / +447

**Against the prediction.** From the `x18` seed's 19+ boards (not an upper
bound): about 240 fired a cell, +0.00016 plain / +0.00003 PD, and plain
half-width about 0.00008. Measured: 194 to 222 fired a cell, plain +0.00012 to
+0.00019, PD -0.00003 to +0.00007, and half-widths 0.00006 to 0.00008. The
19-HCP split read off the `x18` seed held on a fresh one.

**Verdict.** `x19` wins plain 4/4 (every cell's interval clear of zero); PD
wins at ns and both and is non-inferior at none and ew. Under the
pre-registered rule, `opener_redouble = Some(19)` is proposed to jdh8. The gain
is small in absolute terms (+0.00012 to +0.00019 IMPs/board) because the seat
is rare (about one board in 16,000). The knob stays `None` until jdh8 decides.

**What is owed.** The flip is jdh8's and owes `scripts/smoke-identity.sh` with
`default`. Nothing is queued. Recorded, not authored (post hoc on this seed,
each owing a fresh seed): a five-card form (the three- or four-card openings
are -118 / -185 on 70 boards here and were -105 / -196 on 70 on the `x18` seed,
the same sign twice); the `1♣` opening is flat to negative (124 boards,
-28 / -165). Partner's calls after the redouble remain unauthored: partner's
pass after LHO runs is the one negative plain class (520 boards, -403 +-319).

### Opener's redouble, flipped 2026-12-23

Decided 2026-12-23 by jdh8 on the pre-registered rule's proposal:
`opener_redouble = Some(19)` (was `None`) is the default. After
`P* 1x - - (X)` (a suit opening passed round to LHO's partner, who doubles),
opener redoubles on 19 HCP or more instead of passing; e.g.,
`AQ4.K3.AQJ84.K52` redoubles after `1♦ - - (X)`, while the 18-HCP
`AQ4.K3.AQJ84.Q52` still passes. A/B `opener-redouble-19` (3,276,800 boards
a cell, four cells, fresh seed, ladder vs BBA) carried it: `x19` plain
+0.00012 +-0.00006 / +0.00012 +-0.00008 / +0.00013 +-0.00006 /
+0.00019 +-0.00008 at none / ns / ew / both (win 4/4), PD -0.00001 +-0.00005 /
+0.00007 +-0.00005 / -0.00003 +-0.00006 / +0.00006 +-0.00006 (win at ns and
both, non-inferior at none and ew).

The earlier A/B `opener-redouble` at 18 HCP won plain in three cells and was
non-inferior at ns with PD flat, and stayed off; the 19-HCP split read off
that seed held on the fresh one. The whole plain gain is the redouble passed
out (202 of 825 boards, +1,792 plain / -126 PD). Not authored, recorded: a
five-card form (three- or four-card openings were negative on both seeds,
70 boards each) and partner's calls after the redouble.

The ladder arms (`american_instinct()`, `strawberry_instinct()`) move by
design; `american()` should not. Identity run `smoke-opener-redouble-flip`
(`scripts/smoke-identity.sh`, arm `default`, 400,000 boards, seed 1, this
flip alone, control `0d0ff24d`) read IDENTICAL on 2026-12-23: `american()`
does not move. The BBA anchor `anchor-balancing-flips`
was requeued behind it and now covers all five flips of 2026-12-23. `None` restores the old behavior.

## Opener's reopening double at the one level: traced and authored (2026-12-24)

In `1x (1y) - - ?`, we opened one of a suit, LHO overcalled a suit at the one
level, and partner and RHO passed. The ladder holds opener's double here to
the direct seat's takeout double: 12 HCP and the shape discipline that sends
a 5-3-3-2 or a 4-4-3-2 under 14 HCP (and a 4-3-3-3 under 15) to a pass,
though partner's pass over the overcall may be a trap pass. The three-level
form of this seat is `reopening_double_floor` (above, 2026-12-18), which
recorded this one-level class as "not authored". Picked off the seventeenth
worklist's "left untraced" list, authored, and queued after jdh8 asked on
2026-12-24 to queue new tasks.

### Anchor trace (`1a11529b`)

Snapshot `ab-results/anchor/2026-12-23-d19fad2b` (the seventeenth anchor,
`1a11529b`; the directory carries the unsigned twin `d19fad2b`), 204,800
boards a cell in cells none and both (409,600 in all), is read in net minus
ladder IMPs (plain / PD) on contract-divergent boards charged to the first
divergent call. Where the net doubles and the ladder passes: 155 boards,
+319 / +201; all but three hold three or more cards in each unbid suit.

- Void or singleton in LHO's suit (with the unbid suits): 52 boards,
  +173 / +60, of which 39 are on 11 HCP (+167 / +38).
- Doubleton in LHO's suit: 70 boards, +48 / +74.
- Three cards in LHO's suit: 30 boards, +78 / +38 (not authored: no
  shortness).
- With at most two cards in LHO's suit: none 60 boards, +124 / +84; both 64,
  +112 / +74.
- Not authored: the two-level form `1x (2y) - - X` (297 boards, +166 / +134).

### Knob authored

Added to `InstinctProfile`:
`decision.instinct.opener_reopening_double: Option<u8>`, default `None` and
byte-identical while off. `Some(n)` doubles `1x (1y) - -` on any hand we
opened with at most `n` cards in LHO's suit and three or more in each unbid
suit. Rule weight 90, the shape double's, under the same penalty latch. A
two-level overcall, RHO's raise, and the direct seat are left alone.
Examples: `A.Q9653.J92.AQ64` (11 HCP) and `97.AQT72.KT7.AQ6` (a 5-3-3-2 of
13) both pass `1♥ (1♠) - -` on the ladder; the first doubles under `Some(1)`,
both under `Some(2)`. It is a ladder rule with no reading change, so the net
arm (`american()`) never runs it and cannot move.

- CLI: `bba-gen --ns-opener-reopening-double <CARDS>`.
- Test: `opener_reopening_double_doubles_on_shortness`.

### A/B `opener-reopening-double` (queued 2026-12-24)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-opener-reopening-double.sh` (results in
`ab-results/opener-reopening-double`); read 2026-12-25, in the next
section. Ladder vs BBA (`--our-floor american-instinct` on every arm), one
fresh seed, 1,638,400 boards per arm per cell, four cells (none, ns, ew,
both), arms `base`, `l1` (`Some(1)`), and `l2` (`Some(2)`), with the step
`l2 - l1` read as the doubleton doubles. Plain DD is the verdict and PD the
guard, delta 0.002 IMPs/board, a scorer's verdict is its worst cell; against
BBA a PD loss is recorded and is no veto.

Upper-bound prediction from the trace (the net picks its hands and plays its
own continuations; the knob acts on every hand of the class): `l1`
+0.0004 / +0.0001 IMPs/board, step `l2 - l1` +0.0001 / +0.0002; plain
half-width about 0.0002. Extra read-first check: a divergent board where
`base` bids a suit or `1NT` would be a shadowing bug.

Pre-registered decision rule (in the runner's header, the agent's proposal;
jdh8 may replace it before the read; a flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`):

- `l2` wins plain 4/4 and the step `l2 - l1` loses plain in no cell:
  `Some(2)` is proposed.
- Otherwise `l1` wins plain 4/4: `Some(1)` is proposed.
- A win only where we are vulnerable or only where we are not: a
  vulnerability split is offered as a follow-up and the knob stays `None`.
- Otherwise the knob stays `None`, a recorded opt-in, and a plain loss in
  any cell owes a trace of the worst boards by class first.

### Read (2026-12-25): `l2` wins plain 4/4 and the step loses nowhere; `Some(2)` is proposed

**Setup.** Pueue 35 `opener-reopening-double`, queue snapshot `d193998a` (the
unsigned twin of authoring commit `3f48f274`), runner
`scripts/ab-opener-reopening-double.sh`, `SEED_BASE=1798165173247007941`.
Ladder (`american_instinct()`) vs BBA; 1,638,400 boards per arm per cell,
four cells; 4.8 hours. Arms: `base` (knob `None`), `l1`
(`opener_reopening_double = Some(1)`, a void or singleton in LHO's suit),
`l2` (`Some(2)`). The step `l2 - l1` is the doubleton hands.

**Read-first check.** Held with no exception. All 881 (`l1`) and 2,010 (`l2`)
divergent rows part where the arm doubles and `base` passes, in opener's seat
after `P* 1x (1y) - -`. `base` never bid a suit or `1NT` on a divergent
board, so there is no shadowing. Every doubleton board is a 5-3-3-2 (1,129 of
1,129), and no 4-4-3-2 parted in any cell although the rule admits one
(opened suit four, their suit two, unbid suits 4-3); that absence is not
traced and is flagged for jdh8.

**Results.** IMPs/board with half-widths. Pairs `a / b` are plain / PD.

| Pair | Cell | Fired | Plain | PD | IMPs (plain / PD) | Verdicts (plain / PD) |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| l1 - base | none | 218 | +0.0003 +-0.0001 | +0.0002 +-0.0001 | +437 / +289 | win / win |
| l1 - base | ns | 228 | +0.0003 +-0.0001 | +0.0002 +-0.0001 | +464 / +321 | win / win |
| l1 - base | ew | 212 | +0.0002 +-0.0001 | +0.0001 +-0.0001 | +387 / +216 | win / win |
| l1 - base | both | 223 | +0.0003 +-0.0001 | +0.0001 +-0.0001 | +447 / +240 | win / win |
| l2 - base | none | 498 | +0.0004 +-0.0001 | +0.0003 +-0.0001 | +677 / +418 | win / win |
| l2 - base | ns | 518 | +0.0005 +-0.0001 | +0.0003 +-0.0001 | +754 / +527 | win / win |
| l2 - base | ew | 488 | +0.0003 +-0.0002 | +0.0001 +-0.0002 | +503 / +232 | win / non-inferior |
| l2 - base | both | 506 | +0.0004 +-0.0002 | +0.0002 +-0.0002 | +586 / +321 | win / win |
| l2 - l1 | none | 280 | +0.0001 +-0.0001 | +0.0001 +-0.0001 | +240 / +129 | win / non-inferior |
| l2 - l1 | ns | 290 | +0.0002 +-0.0001 | +0.0001 +-0.0001 | +290 / +206 | win / win |
| l2 - l1 | ew | 276 | +0.0001 +-0.0001 | +0.0000 +-0.0001 | +116 / +16 | non-inferior / non-inferior |
| l2 - l1 | both | 283 | +0.0001 +-0.0001 | +0.0000 +-0.0001 | +139 / +81 | non-inferior / non-inferior |

Pooled by deal over four cells (6,553,600 boards; a deal index is shared
across cells, half-widths from per-deal sums):

| Pair | Rows (deals) | Plain | PD | IMPs (plain / PD) |
| --- | ---: | ---: | ---: | ---: |
| l1 - base | 881 (229) | +0.00026 +-0.00011 | +0.00016 +-0.00009 | +1,735 +-712 / +1,066 +-601 |
| l2 - base | 2,010 (521) | +0.00038 +-0.00015 | +0.00023 +-0.00013 | +2,520 +-990 / +1,498 +-874 |
| l2 - l1 | 1,129 (292) | +0.00012 +-0.00011 | +0.00007 +-0.00010 | +785 +-688 / +432 +-635 |

Nearly the same deals part in every cell (a one-level auction hardly
depends on vulnerability), so the four cells are close to one sample of 521
deals scored four ways; the pooled-by-deal interval is the honest one. Unrounded per-cell plain
for `l2 - l1` is +0.00015 / +0.00018 / +0.00007 / +0.00008 at none / ns /
ew / both (win, win, non-inferior, non-inferior; none below zero). Against
the upper-bound prediction (`l1` +0.0004 / +0.0001; step +0.0001 / +0.0002),
observed pooled values are `l1` +0.0003 / +0.0002 and step +0.0001 / +0.0001.

**Breakdown of `l2 - base` by length and HCP.** Four cells pooled (2,010
boards, +2,520 / +1,498).

| Slice | Bucket | Boards | IMPs (plain / PD) | Per board (plain / PD) |
| --- | --- | ---: | ---: | ---: |
| Length in LHO's suit | 0-1 | 881 | +1,735 / +1,066 | +1.97 / +1.21 |
| Length in LHO's suit | 2 | 1,129 | +785 / +432 | +0.70 / +0.38 |
| Length 0-1 by HCP | 10 or fewer | 4 | +22 / +28 | |
| Length 0-1 by HCP | 11 | 582 | +1,719 / +788 | +2.95 / +1.35 |
| Length 0-1 by HCP | 12-13 | 138 | -22 / +106 | |
| Length 0-1 by HCP | 14+ | 157 | +16 / +144 | |
| Length 2 by HCP | 11 | 4 | +0 / +0 | |
| Length 2 by HCP | 12-13 | 1,029 | +743 / +234 | +0.72 / +0.23 |
| Length 2 by HCP | 14+ | 96 | +42 / +198 | |

Pattern aligns exactly with length: 5-3-3-2 is the doubleton row (1,129),
other is the 0-1 row (881), and 4-4-3-2 is absent. Per cell, both length rows
are positive on plain and PD in every cell (the `l1 - base` and `l2 - l1`
rows above). By HCP per cell on plain (none / ns / ew / both), 11 HCP is the
gain in every cell (+424, +445, +393, +457); 12-13 is +235, +280, +94, +112;
14+ is +13, +24, +10, +11.

**Breakdown of `l2 - base` by suits and ending.** Four cells pooled; suits
are our opening followed by their overcall.

| Slice | Bucket | Boards | IMPs (plain / PD) |
| --- | --- | ---: | ---: |
| Suits | `1♣ (1♦)` | 252 | +760 / +244 |
| Suits | `1♣ (1♥)` | 185 | +308 / +122 |
| Suits | `1♣ (1♠)` | 395 | +474 / +199 |
| Suits | `1♦ (1♥)` | 245 | +573 / +275 |
| Suits | `1♦ (1♠)` | 408 | +366 / +254 |
| Suits | `1♥ (1♠)` | 525 | +39 / +404 |
| Ending | Double passed out | 371 | +840 / +0 |
| Ending | Ours at the two level, undoubled | 111 | +265 / +17 |
| Ending | Ours at the two level, doubled | 20 | -128 / -146 |
| Ending | Ours at the three level or higher | 250 | +1,454 / +590 |
| Ending | They bid on, undoubled | 1,208 | +178 / +1,004 |
| Ending | They bid on, doubled | 50 | -89 / +33 |

`1♥ (1♠)` is the one flat pair on plain: short hands are +158 on 329 boards
over four cells, while doubletons are -119 on 196, negative in every cell
(-22, -16, -45, -36 at none / ns / ew / both) with PD positive in every cell
(+12, +33, +5, +40). No board ended in our one-level contract; all 20 boards
ending in our doubled two-level contract are doubleton hands.

**Verdict.** Pre-registered rule, first branch. `l2` wins plain 4/4 and the
step `l2 - l1` loses plain in no cell, so `Some(2)` is proposed to jdh8. PD
wins in three cells and is non-inferior at ew. Most of the gain is the 11 HCP
hand short in their suit, which is `l1`; the doubleton step is smaller (+785
+-688 pooled) and its one soft spot is `1♥ (1♠)`. The flip is jdh8's and owes
`scripts/smoke-identity.sh ... default`; it is a ladder rule with no reading
change, so `american()` is expected IDENTICAL. `Some(1)` is the conservative
alternative if jdh8 prefers it.

### Opener's reopening double at the one level, flipped 2026-12-26

On 2026-12-26 jdh8 ("All decisions as suggested") set
`decision.instinct.opener_reopening_double` to `Some(2)` (was `None`; `None`
restores the old behavior, and `bba-gen` gains
`--ns-no-opener-reopening-double` to turn it off;
`--ns-opener-reopening-double 1` is the singleton-or-void form). After
`P* 1x (1y) - -` opener doubles on any hand he opened with at most two cards
in LHO's suit and three or more in each unbid suit; before, the direct seat's
takeout rule applied (12 HCP, and a 5-3-3-2 or 4-4-3-2 under 14 HCP passed).
Examples: `A.Q9653.J92.AQ64` (11 HCP, 1=5=3=4) and `97.AQT72.KT7.AQ6`
(13 HCP, 5-3-3-2) both double `1♥ (1♠) - -`; `97.AQT72.KT.AQ62` (a doubleton
in an unbid suit) still passes; a two-level overcall, RHO's raise and the
direct seat are unchanged.

Measured on `american_instinct()` against BBA (1,638,400 boards a cell, four
cells) in A/B `opener-reopening-double`, passed under the pre-registered
rule's first branch: `l2` plain +0.00041 / +0.00046 / +0.00031 / +0.00036 at
none / ns / ew / both (win 4/4), PD +0.00026 / +0.00032 / +0.00014 / +0.00020
(win at none, ns, both; non-inferior at ew); the doubleton step over
`Some(1)` plain +0.00015 / +0.00018 / +0.00007 / +0.00008, below zero in no
cell; pooled by deal +2,520 +-990 / +1,498 +-874 IMPs (plain / PD) on 2,010
boards. Recorded soft spot, not a trade-off under the rule: the doubleton
hands over `1♥ (1♠)` are -119 / +90 on 196 boards. Open flag: no 4-4-3-2 hand
parted in the run though the rule admits one; untraced.

The ladder arms (`american_instinct()`, `strawberry_instinct()`) move by
design. `american()` is expected not to move: the rule is a ladder rule,
changes no reading, and turns on no give-back. Earlier flips with the same
expectation did move, so identity run `smoke-ladder-double-flips`
(`scripts/smoke-identity.sh` with `default`, 400,000 boards, seed 1, control
the commit before the flip, shared with the four-major double flip made in
the same commit) was read 2026-12-26: `american()` IDENTICAL on 400,000 boards (pueue 43,
control `7ff2d32b`), so no `american()` pair is owed.
The next BBA anchor carries the flip.

## Opener's reopening double at the two level: traced and authored (2026-12-26)

Seat: `1x (2y) - - ?`. We opened one of a suit, LHO overcalled another suit
at the two level (a jump overcall such as `1♦ (2♠)` included), and partner
and RHO passed. The ladder's double there is the generic takeout double: 12
HCP under the shape discipline, or 17 points. The one-level form (`opener_reopening_double`,
same file, 2026-12-24) won plain 4/4 and was flipped to `Some(2)` on
2026-12-26; its note recorded this two-level form as not authored (297
boards, +166 / +134). It is the last authorable item on the nineteenth
worklist.

### Anchor trace (`4b21316e`)

Nineteenth anchor, snapshot `ab-results/anchor/2026-12-25-d2bd5801` (the
directory carries the unsigned twin's name): 204,800 boards a cell in cells
none and both (409,600 in all), net minus ladder IMPs (`plain / PD`) on
contract-divergent boards charged to the first divergent call. Where the net
doubles and the ladder passes: 297 boards, +166 / +134 (none 155, +99 / +98;
both 142, +67 / +36).

- With three or more cards in each unbid suit: a void or singleton in LHO's
  suit 163 boards, +141 / +141; a doubleton 77, +18 / +53.
- A short unbid suit: 56 boards, +7 / -60 (not authored).
- By length in LHO's suit alone: void 20, -55 / -8; singleton 144, +199 /
  +149; doubleton 129, +17 / +1; three cards 4.
- HCP: 11 or fewer 68, +141 / +79; 12 to 13, 133, -50 / +24; 14 to 15, 75,
  +72 / +75; 16 or more 21, +3 / -44.
- Overcall: simple 247, +112 / +137; a jump 50, +54 / -3.
- Also seen, not authored: the net doubles where the ladder bids `3NT` (55
  boards, +118 / +212).

### Knob authored

Added to `InstinctProfile`:
`decision.instinct.opener_reopening_double_two: Option<u8>`, default `None`
and byte-identical while off. `Some(n)` doubles `1x (2y) - -` on any hand we
opened with at most `n` cards in LHO's suit and three or more in each unbid
suit; the same predicate as the one-level knob, which now reads the knob of
the overcall's level and requires LHO's suit to differ from ours (their
cue-bid `1♥ (2♥)` is left alone). Rule weight 90, under the same penalty
latch. A three-level overcall keeps `reopening_double_floor`; RHO's raise and
the direct seat are left alone. Examples: `AQ64.Q9653.J92.A` (11 HCP,
4=5=3=1) and `KT7.AQT72.AQ6.97` (a 5-3-3-2 of 13) both pass `1♥ (2♣) - -` on
the ladder; the first doubles under `Some(1)`, both under `Some(2)`. It is a
ladder rule with no reading change, so the net arm (`american()`) never runs
it and cannot move.

- CLI: `bba-gen --ns-opener-reopening-double-two <CARDS>`.
- Test: `opener_reopening_double_two_doubles_on_shortness`.

### A/B `opener-reopening-double-two`

Authored 2026-12-26, not yet queued; `scripts/away-queue-2027-01.sh` queues
it on 2026-12-30 or 31 ([away-queue-2027-01.md](../away-queue-2027-01.md)).
Runner `scripts/ab-opener-reopening-double-two.sh`, results
`ab-results/opener-reopening-double-two`. Ladder vs BBA
(`--our-floor american-instinct` on every arm), one fresh seed, 1,638,400
boards per arm per cell, four cells, arms `base`, `l1` (`Some(1)`), `l2`
(`Some(2)`), with the step `l2 - l1` read as the doubleton doubles. Plain DD
is the verdict, PD the guard, delta 0.002 IMPs/board, and a scorer's verdict
is its worst cell; against BBA a PD loss is recorded and is no veto.

Upper-bound prediction: `l1` +0.0003 / +0.0003 IMPs/board, step `l2 - l1`
+0.0000 / +0.0001; plain half-width about 0.0002. Read-first extra: a
divergent board where `base` bids a suit or notrump is a shadowing bug.

Pre-registered rule (the agent's proposal; jdh8 may replace it before the
read; a flip is jdh8's and owes `scripts/smoke-identity.sh` with `default`):

- `l2` wins plain 4/4 and the step `l2 - l1` loses plain in no cell:
  `Some(2)` is proposed.
- Otherwise `l1` wins plain 4/4: `Some(1)` is proposed.
- A win only where we are vulnerable or only where we are not: a
  vulnerability split is offered as a follow-up and the knob stays `None`.
- Otherwise the knob stays `None`, a recorded opt-in, and a plain loss in any
  cell owes a trace of the worst boards by class first.
