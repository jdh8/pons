# Opting out of ML: the deterministic campaign

**Decision (jdh8, 2026-12-02).** pons stops developing learned bidders. The
nets that ship today keep shipping while they earn IMPs; nothing new is
trained, and work moves to the authored book and the deterministic ladder (the
rule-based floor) until they match the nets. Then the default flips and the
nets are deleted.

This doc records the reasons, the freeze, the retarget, the flip gate, the
deletion list, and the decisions still owed. Ship rules stay in
[measurement.md](measurement.md); the anchor protocol stays in
[bba-gap-campaign.md](bba-gap-campaign.md).

## 1. Why

jdh8's reasons:

- **BBA is the existence proof.** It reaches its strength with no neural
  network, and we still trail it.
- **A bidding system is a deck, not a deck optimizer.** The process that finds
  a good system can be as sophisticated as we like (search, censuses, a net
  used as an oracle). The system it produces should be simple enough to have
  been coded last century.
- **A product is knobs times systems.** A bot people play with (FunBridge,
  IntoBridge) lets them change dozens of agreements across several systems and
  presets. A net fits one fixed, unintelligible system that nobody played
  before. That is not what pons is building.

The repo's own record agrees:

- A reading knob is a bidding knob under a neural floor
  ([reading-drift-handoff.md](reading-drift-handoff.md)): changing what a call
  *means* shifts what the net bids, so every knob is entangled with the
  weights.
- Work lanes kept ending in "needs a matched retrain", and retrains have been
  deferred since 2026-09-26 ([next-steps.md](next-steps.md), item 5).
- The learned chooser does not port across books. BBA's book under our net
  scores −0.634 / −0.729 plain IMPs/board against BBA (none / both), where
  our own book scores −0.267 / −0.270
  ([portable-judgement.md](portable-judgement.md) §2).

One fact cuts the other way, and it sets the shape of this plan. The ladder as
written is not more portable than the net, only weaker: it trails the net by
0.32–0.40 IMPs/board under our book and 0.44–0.60 under BBA's
([portable-judgement.md](portable-judgement.md) §2). Opting out is therefore an
authoring campaign with a measured gap to close, not just a deletion.

## 2. Where we stand

BBA anchor at `bc64fc7a` (2026-11-29), 204,800 boards per vulnerability per
arm, plain double-dummy / perfect-defense (PD) IMPs/board:

| arm | plain | PD |
| --- | --- | --- |
| `american()`: the books over the net floor | −0.110 | +0.023 |
| `american_instinct()`: the same books over the ladder | −0.869 | −0.892 |

The net floor's **paired worth** (`diff.floor.*`, a direct A/B at one table,
net minus ladder) is the number this campaign drives to zero:

| cell | boards fired | IMPs/board | IMPs/fired |
| --- | --- | --- | --- |
| none, plain | 26.06% | +0.3491 ±0.0129 | +1.340 |
| both, plain | 24.06% | +0.4298 ±0.0161 | +1.786 |
| none, PD | 26.06% | +0.3899 ±0.0146 | +1.496 |
| both, PD | 24.06% | +0.5413 ±0.0183 | +2.249 |

Pooled: **+0.389 plain / +0.466 PD.** The difference between the two headline
rows (0.76 plain) is a reference-relative gain across both tables, about twice
the paired figure; never sum the two figures
([measurement.md](measurement.md), "Direct A/B vs reference-relative gain").

**Where the worth sits.** The anchor attributes each board's swing to the first
call where we diverge from BBA. The same book bucket loses far more on the
ladder arm:

| bucket | ladder arm, plain (per divergent) | net arm, plain (per divergent) |
| --- | --- | --- |
| Defensive / book / round-1 | −62,891 (−1.29) | −5,133 (−0.11) |
| Constructive / book / opening | −55,350 (−1.05) | −11,903 (−0.23) |
| Competitive / book / round-1 | −33,126 (−2.23) | −7,337 (−0.53) |
| Defensive / `floor#3` / round-2 | −20,761 (−2.41) | `floor` round-2: −1,381 (−0.09) |

Both arms bid the same book node at the divergence, so the difference is what
each floor bids *afterwards*. This is an interpretation, not yet a measurement:
the net's worth comes from unauthored contested continuations. The lane ranking
in §4 turns that interpretation into a list.

**The ladder arm is not net-free.** There are two nets:

1. The **policy net** (`neural.rs`, wrapped by `neural_floor.rs`): the floor
   of the competitive and defensive books in `american()`. The paired-worth
   table above prices this one.
2. The **trick evaluator** (`evaluator.rs`, served through
   `Context::trick_estimates`). Because `InstinctProfile::accountant_floor` is
   on by default, it replaces the ladder's point arithmetic at the game and
   slam gates with the evaluator's make probability (ten `points_or_net` /
   `points_and_net` call sites in `instinct.rs` and the queen relay), so
   `american_instinct()` runs this net too. The competitive accountant, a stage
   of the policy net's wrapper, reads the same forward pass.

§8 covers the second net. Until the evaluator is removed, "the ladder arm"
means the ladder plus the evaluator.

## 3. The freeze, effective 2026-12-02

Frozen:

- No retrain, relabel, feature bump, new net or new architecture. The weight
  blobs in `src/bidding/weights/` stay byte-identical until they are deleted.
- The unstarted and parked milestones of
  [ai-bidder/plan.md](ai-bidder/plan.md) are closed, not owed: the LSTM floor
  (`park/lstm-floor`), the second-system corpus, live search
  (`park/m8-search`), the evaluator scale-up, and the remaining
  logit-calibration steps.
- The retrain batch ([next-steps.md](next-steps.md), item 5) is closed as a
  retrain. Its members (the B2.5 axis mask, the phantom-suit input fix, the
  `1♦` ♦3 atom, and the rail re-arbitration) re-enter only as ladder or book
  work, and only if the lane ranking calls for them.
- No new output-side rails on the policy net (`neural_floor.rs` stages), except
  to repair a shipping regression; any rail lives only until the flip.
  *Decided 2026-12-07; decision 2 in §9.*

Not frozen, because none of these are learned models: the constrained sampler,
`Inferences`, double-dummy rollouts and `ev.rs`, the BBA book probes, the
valuation censuses, and the fleet.

Unchanged until the flip: `american()` ships the net floor, and the iron rule
that learned floors wrap only the contested and defensive books stands.

## 4. The retarget

**Target arm.** `american_instinct()` (`--our-floor american-instinct`). The
anchor's bucket history has tracked this arm since the series began on
2026-07-06, so this campaign inherits that history directly.

**Progress metric.** The net floor's paired worth, read at every re-anchor
from `diff.floor.*`. Ledger in §10.

**The net is the oracle.** `ab-dump-diff --jsonl` writes one record per
divergent board of the net-versus-ladder A/B, and
`scripts/floor-divergence.py` buckets those records by first divergent call,
phase, and lane. Its output is the worklist: the lanes where the net beats the
ladder, ranked by IMPs. `scripts/floor-lanes.sh` runs both steps on an anchor
snapshot and writes the worklist to `lanes.floor.txt` in that snapshot.
`scripts/anchor.sh` calls `scripts/floor-lanes.sh`, so every re-anchor
refreshes the file. The first worklist, from the `bc64fc7a` dumps, was read on
2026-12-02 (§5).

**Ship rules by kind of change.** The default system is still `american()`,
so its ship rules remain in force. What changes is which arm a campaign change
is judged on.

| change | verdict | guard |
| --- | --- | --- |
| A ladder rule that the net arm never runs | A/B on the ladder arm, both arms `--our-floor american-instinct` | seeded `smoke-default` byte-identity of `american()` (`scripts/smoke-identity.sh` with fourth argument `default`) |
| A contested or defensive book node (both arms run it) | one experiment, four arms, one seed: the ladder pair is the campaign verdict | the `american()` pair, under the existing ship rules, decides the default |
| Anything else | as today, on `american()` | the next re-anchor's `diff.window.instinct.*` records what it did to the target arm |

A refactor (KR2 or KR3) is none of these rows: it proves both arms
byte-identical with `scripts/smoke-identity.sh`, because the ladder rules the
net arm never runs are invisible to an `american()`-only dump, and an arm that
moved owes its own plain-DD non-inferiority A/B (2026-12-11).

For the second row: a pass on both pairs ships default-on. A win on the ladder
pair with a loss on the `american()` pair ships as an opt-in knob, default off,
with a row in the flip ledger (§6); the flip turns it on. A non-win on the
ladder pair follows the ordinary rules.

## 5. Candidate lanes

### The first worklist (`bc64fc7a`, read 2026-12-02)

`scripts/floor-lanes.sh` bucketed the net-minus-ladder direct A/B of the BBA
anchor `bc64fc7a` by first divergent call into `lanes.floor.txt` in snapshot
`ab-results/anchor/2026-11-29-bc64fc7a/`: 102,650 divergent boards of 409,600
(vulnerabilities none and both pooled), +0.3894 plain / +0.4656 PD per board,
matching the ledger. ON is the net, so positive numbers are IMPs the ladder
gives up; our side made the first divergent call on every board, and all
figures below are IMPs/board over all 409,600.

The worth is shaped by the move, not by the lane. The lanes are diffuse: at
depth 2 the largest lane, `1♦ (1♥)` opened in first seat, is +0.0066, under 2%
of the total; no single auction prefix is worth a campaign.

| move | boards | plain | PD |
| --- | ---: | ---: | ---: |
| net acts, ladder passes | 41,632 | +0.2021 | +0.0885 |
| net passes, ladder acts | 38,948 | +0.1381 | +0.3213 |
| net bids, ladder doubles | 4,520 | +0.0226 | +0.0229 |
| net bids higher | 4,752 | +0.0134 | +0.0051 |
| net bids lower | 9,305 | +0.0068 | +0.0141 |
| net doubles, ladder bids | 3,493 | +0.0065 | +0.0137 |

Ranked worklist:

1. **The ladder's doubles.** Pair "net passes, ladder doubles": 11,010 boards,
   +0.0702 plain, +0.1255 PD (net wins 6,291, loses 3,485). The largest single
   pair: 18% of plain worth and 27% of PD worth. A discipline fix (remove or
   gate doubles), cheap to try.
2. **The ladder's three-level overbids.** Net passes where the ladder bids
   `3♠` (5,214 boards, +0.0196 plain, +0.0465 PD), `3♥` (2,914, +0.0114,
   +0.0232), or `3♦` (1,732, +0.0066, +0.0143).
3. **The ladder's passes.** Net bids where the ladder passes; largest pairs,
   plain: `4♠` +0.0199, `3♥` +0.0160, `2♠` +0.0147, `3♦` +0.0136, `3♣` +0.0116,
   `2♦` +0.0095, `2♥` +0.0091, `4♥` +0.0091, `3♠` +0.0086, `3NT` +0.0084,
   `5♥` +0.0083. This is the missing competitive raise and the missing
   advance. Caveat: the whole "net acts, ladder passes" move is +0.2021 plain
   but only +0.0885 PD, and its "net doubles, ladder passes" pair is +0.0387
   plain but +0.0008 PD (8,772 boards), so the net's own doubles are not worth
   copying.

Where to look, by phase and opening (depth-1 lanes): defensive +0.2162,
competitive +0.1733; nothing constructive, by construction (the net floors
only the contested and defensive books). They open one of a suit: +0.0888 in
first seat, +0.0408 in second, +0.0305 in third. We open and they interfere:
after our `1♣`/`1♦` +0.1003 across seats one to three, after our `1♥`/`1♠`
+0.0380; minor openings trail 2.6 times as much as majors. Their `1NT` +0.0138,
their weak twos (first seat) +0.0142.

The bottom of the lane table (where the ladder beats the net) is noise-sized:
the worst lane is `1NT (X)` opened in third seat at −0.0007, and our doubled
`1NT` in any of the first three seats sums to −0.0014.

The four candidate bullets that follow this subsection predate this worklist;
items 1 and 2 above cut across all of them and come first.

### Worklist item 1 traced: the ladder's doubles (2026-12-02)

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

### Worklist item 2 traced: the ladder's three-level overbids (2026-12-03)

**Scope and method.** Boards of the `bc64fc7a` net-versus-ladder diff
(409,600 boards, vulnerabilities none and both) whose first divergent call is
the net's pass against the ladder's `3♠`, `3♥`, or `3♦`: 9,860 boards,
+15,368 plain / +34,389 PD for the net. By call: `3♠` 5,214 (+8,019 /
+19,033), `3♥` 2,914 (+4,659 / +9,486), `3♦` 1,732 (+2,690 / +5,870).
Vulnerable 5,185 boards, +10,445 plain (+2.01/board); non-vulnerable 4,675,
+4,923 (+1.05). Read off `diff.floor.{none,both}.jsonl` with an ad hoc
script, classed by who had bid the suit before. A trace, not a measurement;
the firing rules are inferred from the shape, not probed.

| Class | Boards | Plain | PD | Plain/board |
| --- | ---: | ---: | ---: | ---: |
| Reraise: bidder named, partner raised | 4,755 | +7,704 | +17,291 | +1.62 |
| Rebid: bidder named, partner did not | 3,005 | +5,206 | +11,060 | +1.73 |
| Raise: partner named, bidder had not | 1,740 | +2,052 | +4,783 | +1.18 |
| New suit | 360 | +406 | +1,255 | +1.13 |

**Reraise.** The bidder holds exactly five on 3,717 boards (+6,092 plain):
five facing a single raise. By true combined fit: eight trumps 3,172, +6,442
(+2.03/board); nine 1,367, +1,293 (+0.95); ten 202, −88. Law of Total Tricks
reading: the three level on eight trumps loses, nine is marginal, ten is
right. RHO passed on 2,533 boards (+4,722; net wins 1,473, loses 475): nobody
pushed us, e.g. `(1♦) 1♠ - 2♠ - 3♠`, overcaller `QJ852.J2.KQJ.982`, partner
raises to `4♠`. Of these, 1,557 are passed out in three (+2,763) and on 673
our side bids on (+1,248). RHO bid on 1,619 (+1,854, +1.15/board); RHO
doubled on 603 (+1,128). Largest cells: RHO passed, they opened, bidder 10 to
11 HCP (overcaller reraising) 937 boards, +2,092; RHO passed, we opened, 12
to 14 HCP 518, +1,236; RHO bid, we opened, 12 to 14 HCP 453, +1,182.

**Rebid.** Partner was silent on 2,819 of the 3,005 boards (+5,081 plain).
The bidder holds six on 2,627 (+4,963), seven on 378 (+243). By true combined
fit: six trumps 51 boards, +385 (+7.55/board); seven 554, +2,300 (+4.15);
eight 1,494, +2,711 (+1.81); nine 843, −99; ten 63, −91. The bidder's first
call was at the two level (a weak two or two-level overcall, rebid at three)
on 1,960 boards, +4,504 plain; with RHO bidding in front of the rebid 1,289,
+3,391 (+2.63/board). First call at the one level: 1,044 boards, +693. When
RHO had bid and the opponents then double or bid on: 1,168 boards, +3,025.
Example: `2♥ (X) - (2♠) 3♥`, opener `8.AQT765.K92.842`. The ladder already
demands seven cards or a good six (two of the top three honors) for this
rebid (`instinct.competitive_rebid`); the trace says a good six facing a
silent partner is still not enough.

**Raise and new suits.** Raise with three-card support: 1,605 boards, +1,964;
with 10 to 12 HCP 1,178, +1,138 (+0.97/board). No sharp shape; leave until
the first two are read.

**Proposed order of work.** Each a knob with an A/B on the ladder arm; none
authored yet (items 1 and 2 authored 2026-12-05, below).

1. Rebid: a hand whose first call was at the two level does not rebid its
   suit at the three level facing a silent partner without a seventh card.
   Largest per-board loss, narrowest trigger.
2. Reraise: bidding three over partner's single raise needs a sixth trump
   (a nine-card fit in expectation); with five it passes, or doubles if it
   has the values. Split the uncontested step (RHO passed), where `3M` may be
   meant as a game try, from the contested one, and probe which ladder rule
   fires before authoring.
3. Raise and new suits only if 1 and 2 hold.

### Worklist item 2 authored and shipped: two gates (2026-12-05)

Probing (`probe-decision`, `PROBE_FLOOR=instinct`) found the rules in
`american_instinct()`: the rebid is `instinct.competitive_rebid` (3-level on 7
cards or a good 6 with two top-three honors), and the reraise is not a special
rule but the generic 3-level raise rung (partner's last suit, 3-card support,
10 points, weight 120), which reads partner's raise of our suit as a suit to
raise (5-trump minimums bid `3M` over a raise; 3-trump raisers bid again).

Trace re-read on the `9285a501` BBA anchor (409,600 boards, none/both; net
minus ladder, plain DD / PD; trace only) for net pass vs ladder `3♦`/`3♥`/`3♠`:

| Class | Boards | Plain DD | PD |
| --- | ---: | ---: | ---: |
| Reraise (bidder and partner bid suit) | 4,671 | +7,623 | +17,154 |
| Rebid (bidder bid it, partner did not) | 2,949 | +4,885 | +10,377 |
| Raise (partner bid it, bidder did not) | 1,961 | +2,245 | +5,301 |
| New suit | 346 | +290 | +1,028 |
| Total | 9,927 | +15,043 | +33,860 |

Rebid, silent partner, 2-level first call: 6 cards 1,863 (+4,291/+7,839, +2.30
plain/bd), 7: 145 (+186/+364), 8: 13 (-42/-7); 1-level: 6: 654 (+317/+1,452,
+0.48), 7: 76 (+70/+200), scoping the gate to 2-level calls. Reraise by own
length (plain): 5 cards 3,646 (+6,033: RHO pass 1,939/+3,722, bid 1,328/+1,383,
X 379/+928), 6: 245 (+68), 4: 474 (+940), 3 (raiser): 296 (+580), 7+: 10 (+2).

Both knobs (`Option<u8>`, defaults `Some(7)` / `Some(9)`, `0` restores no
demand, contested only, no web toggle) are on `InstinctProfile`
(`decision.instinct.*`); `src/bidding/instinct.rs` shares `seat_calls`
(second-double floor) and one rein/reraise 3+-level raise predicate.

- `silent_rebid_length` (`--ns-silent-rebid-length CARDS`): `Some(n)` demands
  `n` cards for `instinct.competitive_rebid` after a 2-level first non-pass bid
  of that suit (weak two/overcall) with partner silent (`Some(7)` = 7th card,
  `Some(14)` = never; 1-level/active partner unaffected). `2♥ (X) - (2♠)` at
  `Some(7)`: `8.AQT765.K92.842` passes (`3♥` off); `8.AQT7652.K92.84` bids `3♥`.
- `reraise_fit` (`--ns-reraise-fit TRUMPS`): `Some(n)` demands own length plus
  partner's shown minimum (`Inferences`) reach `n` on the 3-level raise rung
  when the bidder personally bid the suit and an opponent made a non-pass call;
  17 points still bid (same escape as `rein_advance_raise`). `Some(9)` = Law of
  Total Tricks, `Some(14)` = 17+ only; first raises, 2-/4-level rungs, and
  uncontested auctions unaffected (sandwich `1♠` reading 4+ counts as 4).
  `1♥ (2♣) 2♥ -` at `Some(9)`: `JT.AK843.T4.AT73` passes (`3♥` off),
  `K4.AKJ432.Q94.73` (6 trumps) and `A4.AKJ43.KQ4.T73` (17 HCP) bid `3♥`;
  `(1♥) 1♠ (X) 2♠ (3♥) - -` `A52.QT84.A9.8532` passes (`3♠` off),
  `A852.QT8.A9.8532` (4 spades) bids `3♠`.

Measured 2026-12-05 (`scripts/ab-three-level-overbid.sh`, pueue 1, `a50b65e2`,
`SEED_BASE=1796458569661253619`, `ab-results/three-level-overbid`), ladder
(`--our-floor american-instinct`) vs BBA, 819,200 boards/arm/cell vs `base`,
delta 0.002 IMPs/board (95% CI, plain/PD, fired in parens; ns = we vulnerable):

| Arm | none | ns | ew | both | Verdict |
| --- | --- | --- | --- | --- | --- |
| `r7` (`7`) | +0.0013 ±0.0010 / +0.0110 ±0.0013 (6,473) | +0.0073 ±0.0012 / +0.0209 ±0.0015 (6,190) | +0.0036 ±0.0012 / +0.0134 ±0.0015 (6,522) | +0.0102 ±0.0014 / +0.0238 ±0.0017 (6,191) | Won 4/4 plain & PD |
| `rnever` (`14`) | -0.0016 ±0.0012 / +0.0097 ±0.0014 (7,919) | +0.0042 ±0.0014 / +0.0199 ±0.0017 | +0.0009 ±0.0014 / +0.0125 ±0.0017 | +0.0075 ±0.0016 / +0.0236 ±0.0018 | None plain LOSS; ew non-inf |
| `law` (`9`) | +0.0106 ±0.0016 / +0.0509 ±0.0021 (20,463) | +0.0348 ±0.0019 / +0.0834 ±0.0025 (18,185) | +0.0182 ±0.0018 / +0.0586 ±0.0024 (20,392) | +0.0392 ±0.0020 / +0.0869 ±0.0026 (18,022) | Won 4/4 plain & PD |
| `fnever` (`14`) | +0.0054 ±0.0017 / +0.0490 ±0.0022 | +0.0320 ±0.0020 / +0.0851 ±0.0026 | +0.0141 ±0.0019 / +0.0579 ±0.0026 | +0.0376 ±0.0021 / +0.0899 ±0.0027 | Won 4/4, below `law` plain |

Each lighter arm beat its never arm on plain in every cell: the 7th card and
known 9th trump are worth bidding. Pooled first divergent call (plain IMPs):
`r7` passes vs `base` 3-bid on 21,579 boards (+25,573) and doubles vs 3♣/3♦/3♥
on 3,797 (-7,205); `law` passes 73,376 (+79,910) and doubles 3,452 (+4,285).
The `r7` double branch is a leak: blocked minor rebids after `2♦`/`2♣` fall to
the generic takeout double of their 2-level bid, outside `second_double_floor`
(3-level only). Defaults flipped 2026-12-05 (jdh8) to `Some(7)` / `Some(9)`
(updated `minimum_doubler_does_not_over_raise_a_forced_advance` and
`competitive_rebid_shows_the_long_suit`). `smoke-default` of `american()`
(both off) passed `IDENTICAL` over 400,000 boards (seed 1) vs `6df853a5`
(`ab-results/smoke-identity-6df853a5`); post-flip vs `8eba28b3`
(`ab-results/smoke-identity-8eba28b3`, read 2026-12-06) returned
`MOVED: 2 lines` of 400,000 in the redoubled `1♠ (X) XX (2♥) X - 2♠` lane:
board 25623 (`3♠` to `3NT`) and board 281874 (`3♠ - 3NT - 4♦` to `4♦`), both
still ending in `4♠` undoubled by the same declarer (0 results moved). Which
gate moved them is untraced (the pattern fits `reraise_fit`), so `american()`
has no seeded byte-identity proof across the flip. jdh8 accepted this on
2026-12-07: two auctions and no contract or result moved is taken as
sufficient, `american()` is not exempted in that lane, and the two flipped
defaults stand.

The `r7` leak is gated by the next subsection. Left out (as planned): first
raises with 3-card support (1,961 boards, +2,245 plain, no sharp shape) and
new suits.

### The two-level double leak: authored (2026-12-05)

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

### Worklist item 3 traced: bids over their game (2026-12-08)

**Scope and method.** Read `diff.floor.{none,both}.jsonl` from the BBA anchor
`9285a501` (409,600 boards, vulnerabilities none and both) with an ad hoc
script for the net-minus-ladder diff. This is a trace, not a measurement:
boards where both floors pass are not in the diff. The anchor predates the
three-level gates and the two double floors, which only add ladder passes
where the net also passes.

The "net acts, ladder passes" move is 41,045 boards, +77,715 plain / +31,666
PD, 57% of the plain worth. Its largest pairs by net call (`X` is not worth
copying, with no PD worth; reversed on 2026-12-11, see "The ladder's
high-level pass" below):

| Net call | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| `X` | 8,919 | +16,312 | +57 |
| `4♠` | 2,386 | +8,744 | +6,396 |
| `3♥` | 3,832 | +6,166 | +2,608 |
| `2♠` | 2,952 | +5,635 | +3,367 |
| `3♦` | 3,067 | +4,791 | +2,352 |
| `3♣` | 2,612 | +3,951 | +2,419 |
| `4♥` | 1,602 | +3,746 | +1,916 |
| `3♠` | 2,065 | +3,741 | +1,159 |
| `3NT` | 1,088 | +3,469 | +2,360 |
| `5♥` | 1,050 | +3,376 | +1,560 |

Cut by whose bid is live and at what level, the sharpest slice per board is
the net bidding four or five of a suit over their undoubled four- or
five-level suit bid: 3,469 boards, +13,904 plain / +8,274 PD (+0.034 / +0.020
IMPs/board over all 409,600), about +4.0 plain per board fired, and positive
on PD, unlike most of the move.

**The slice.** Breakdown of the 3,469 boards (true combined trumps counts
both hands, which the bidder cannot see):

| Cut | Boards | Plain | PD | Plain per board |
| --- | ---: | ---: | ---: | ---: |
| Our level: 4 | 1,642 | +7,170 | +4,644 | +4.37 |
| Our level: 5 | 1,827 | +6,734 | +3,630 | +3.69 |
| Their bid: `4♥` | 1,413 | +6,100 | +4,616 | +4.32 |
| Their bid: `4♠` | 1,282 | +4,662 | +2,609 | +3.64 |
| Their bid: `4♣` | 301 | +1,231 | +405 | +4.09 |
| Their bid: `4♦` | 244 | +1,268 | +651 | +5.20 |
| Their bid: `5♣` | 95 | +288 | +6 | +3.03 |
| Their bid: `5♦` | 88 | +314 | +57 | +3.57 |
| Their bid: `5♥` | 46 | +41 | −70 | +0.89 |
| Suit named: partner only | 1,014 | +4,502 | +3,004 | +4.44 |
| Suit named: both | 1,117 | +3,387 | +1,615 | +3.03 |
| Suit named: bidder only | 574 | +2,619 | +1,537 | +4.56 |
| Suit named: a new suit | 764 | +3,396 | +2,118 | +4.45 |
| True trumps: 7 or fewer | 89 | −71 | −388 | −0.80 |
| True trumps: 8 | 369 | +1,523 | +783 | +4.13 |
| True trumps: 9 | 985 | +4,360 | +2,503 | +4.43 |
| True trumps: 10 | 1,281 | +5,384 | +3,590 | +4.20 |
| True trumps: 11 or more | 745 | +2,708 | +1,786 | +3.63 |

The largest pairs are `4♠` over `4♥` (1,116 boards, +4,775 plain / +3,628 PD)
and `5♥` over `4♠` (914 boards, +3,034 / +1,607). At the five level, a true
eight-card fit is 70 boards, +147 plain / −18 PD; nine is 411, +1,438 / +549.
By vulnerability: none is 2,024 boards, +7,664 (+3.79 a board); both is 1,445
boards, +6,240 (+4.32). Example: `1♠ (3♥) - (4♥)`, opener `AQJT842..A984.K9`
passes on the ladder; the net bids `4♠` (+14).

**Why the ladder passes.** The raise ladder's top rung is the four-level
raise on three-card support and 13 points, the preemptive jump to game needs
five-card support and under 6 HCP, the competitive rebid stops at the three
level, and nothing bids at the five level. There is no rule that counts
trumps over their game.

**Authored (default off).** `decision.instinct.game_level_fit: Option<u8>` on
`InstinctProfile`, default `None` (byte-identical), CLI
`bba-gen --ns-game-level-fit TRUMPS`, no web toggle. Under `Some(n)`, when
their live undoubled bid is a suit bid at the four level or higher, the rule
bids the cheapest four-level bid of a suit they have not bid on `n` known
trumps (our length plus the minimum length partner has shown, from
`Inferences`), and the cheapest five-level bid on `n + 1`; never a slam,
never over their notrump, never over a doubled bid (that is partner's or our
penalty double). Weight is 125, above the raise ladder (120) and below the
preemptive game raise (130). `Some(10)` is the Law of Total Tricks.

Examples at `Some(10)`: `1♠ (3♥) 3♠ (4♥)` with `AQJT842.4.984.K9` bids `4♠`
(seven plus three shown); `AQJT8.42.984.K93` passes (eight known).
`1♥ (1♠) 2♥ (4♠)` with `4.AQJT842.984.K9` passes (ten known, the five level
asks eleven) and bids `5♥` at `Some(9)`. Test:
`game_level_fit_bids_the_known_fit_over_their_game`. Out of scope: the
new-suit class with partner silent (471 boards, +1,831 plain), where no fit
is known; first-action overcalls at the four level are a different rule. This
is a ladder rule the net arm never runs, so §4's first row applies: A/B on
the ladder arm, `smoke-default` identity of `american()` as the guard.

**The A/B.** `scripts/ab-game-level-fit.sh`, queued 2026-12-08 as
`game-level-fit`: ladder (`--our-floor american-instinct`) vs BBA, 819,200
boards per arm per cell, four vulnerability cells, one fresh seed, arms
`base`, `f10`, `f9`, `f8`, results in `ab-results/game-level-fit`. No
prediction: the trace sees only boards the net chose to bid, and the rule
also bids where the net passes. Pre-registered in the runner header: the
widest arm that wins plain in all four cells and is not beaten on plain by a
narrower arm beyond delta (0.002) is proposed as the default; a PD loss
against BBA is recorded, not a veto.

**Measured (2026-12-09): no arm wins, the knob stays `None`.** Pueue 23
`game-level-fit` (`scripts/ab-game-level-fit.sh`, snapshot `700da77f`,
`SEED_BASE=1796672608770864267`) tested `base`, `f10`, `f9`, and `f8` on the
ladder arm (`--our-floor american-instinct`) against BBA at 819,200 boards
per arm per cell across four vulnerability cells (none / ns / ew / both; we
sit N/S, delta = 0.002 IMPs/board, plain DD verdict scorer, PD guard). Under
the pre-registered rule (propose the widest arm winning plain 4/4, otherwise
leave off and trace before calling it dead), `f10` wins plain in three cells
and is non-inferior at ns while losing PD there (`f10` minus `base`, in
IMPs/board with 95% CI half-width):

| cell | plain | PD | fired | plain verdict / PD verdict |
| --- | ---: | ---: | ---: | --- |
| none | +0.0085 (0.0011) | +0.0031 (0.0011) | 4,183 | win / win |
| ns | +0.0005 (0.0011) | -0.0049 (0.0011) | 3,301 | non-inferior / loss |
| ew | +0.0121 (0.0012) | +0.0064 (0.0013) | 4,240 | win / win |
| both | +0.0037 (0.0012) | -0.0010 (0.0012) | 3,445 | win / inconclusive |

`f9` minus `base` scores +0.0004 / -0.0329 / +0.0218 / -0.0161 plain (none /
ns / ew / both) and loses PD in all four cells (-0.0275 / -0.0538 / -0.0118
/ -0.0375) across 13,543 to 18,141 fired boards per cell. `f8` minus `base`
loses everywhere: -0.0697 / -0.1387 / -0.0271 / -0.1073 plain and -0.1355 /
-0.1810 / -0.1151 / -0.1572 PD. On the marginal trump, `f9` minus `f10` is
-0.0076 / -0.0333 / +0.0099 / -0.0196 plain (PD loss 4/4) and `f8` minus `f9`
is -0.0687 / -0.1048 / -0.0478 / -0.0903 plain, so the ninth trump pays only
at favourable vulnerability (ew) and only on plain, and the eighth never
pays. The read-first check passed: all 15,169 divergent `f10` boards (four
cells pooled) part at our four- or five-level suit bid where `base` passes
over their live undoubled four-level or higher suit bid. Splitting `f10`
minus `base` by their bid (four cells pooled):

| their bid | boards | plain/bd | PD/bd | plain IMPs (none/ns/ew/both) |
| --- | ---: | ---: | ---: | --- |
| `4♥` or `4♠` (game) | 7,013 | +3.11 | +2.33 | +5,793 / +2,414 / +8,818 / +4,758 |
| `4♣` or `4♦` (not game) | 6,257 | -0.55 | -1.81 | +256 / -1,330 / -505 / -1,884 |
| five-level | 1,899 | +1.06 | -1.08 | +886 / -645 / +1,628 / +148 |

Over their `4♥` or `4♠`, PD IMPs by cell are +4,492 / +839 / +7,365 / +3,611,
so the rule pays in every cell on both scorers over their major game. The
loss is the bid over their four of a minor, which is not a game: they were
not committed to game, and our bid pushes them into one or goes down itself.
Because the major-game slice was chosen after reading the data, it is a lead,
not a verdict; confirmation requires a fresh-seed A/B of the rule restricted
to their game.

**Restricted and re-queued (2026-12-09).** `decision.instinct.game_level_fit`
(`Option<u8>`, default `None`, unchanged) previously fired on `Some(n)` over
their live undoubled suit bid at the four level or higher; it now fires only
over their suit game or higher (`4♥`, `4♠`, or any suit bid from the five
level), so their `4♣` / `4♦` no longer trigger it. In pueue 23
(`scripts/ab-game-level-fit.sh`), no arm won plain 4/4, and the trace put the
loss on the bid over their four of a minor (6,257 boards, -0.55 plain / -1.81
PD IMPs a board) while over their `4♥` / `4♠` the 10-trump arm was positive in
all four cells on both scorers (7,013 boards, +3.11 / +2.33). Because the
slice was chosen after the read, the restriction is a lead until confirmed.
Confirmation is queued as `scripts/ab-game-level-fit-game.sh` (pueue label
`game-level-fit-game`, arms `base` / `g10`, ladder
`--our-floor american-instinct` vs BBA, 1,638,400 boards per arm per cell
across four vulnerability cells, fresh seed); the runner header pre-registers
proposing `g10` as the default if it wins plain in all four cells, and
anything else stays off. Predicted plain IMPs/board from pueue 23's slices
(none / ns / ew / both) are +0.0082 / +0.0022 / +0.0128 / +0.0060.
`scripts/ab-game-level-fit.sh` no longer reproduces pueue 23's numbers (check
out `700da77f` for that), and default `None` is byte-identical.

**Measured (2026-12-09): `g10` wins plain 4/4; `Some(10)` proposed as the
default.** Run pueue 35 (`game-level-fit-game`, snapshot `5372b053`,
`scripts/ab-game-level-fit-game.sh`, `SEED_BASE=1796776834605868071`) is the
fresh-seed confirmation of the `ad1baa54` restriction chosen after pueue 23
(since `ad1baa54`, `Some(n)` bids our suit only over their live undoubled
suit game or higher, `4♥`, `4♠`, or any five-level suit bid: the cheapest
four-level bid on `n` known trumps, the cheapest five-level bid on `n + 1`).
It compared `base` and `g10` (`--ns-game-level-fit 10`) on the ladder arm
(`--our-floor american-instinct`) against BBA over 1,638,400 boards per arm
per vulnerability cell (none, ns, ew, both; we sit N/S, so ns and both are
vulnerable for us). Plain DD is the verdict scorer and PD (perfect defense)
is the guard, with delta = 0.002 IMPs/board. `g10` minus `base` in IMPs/board
(95% CI half-width):

| Arm | Cell | Plain (95% CI) | PD (95% CI) | Fired | Plain / PD verdict |
| --- | --- | --- | --- | --- | --- |
| `g10` | none | +0.0085 (0.0006) | +0.0053 (0.0006) | 5,118 | win / win |
| `g10` | ns | +0.0021 (0.0006) | -0.0007 (0.0006) | 4,121 | win / loss |
| `g10` | ew | +0.0136 (0.0007) | +0.0096 (0.0008) | 5,265 | win / win |
| `g10` | both | +0.0067 (0.0007) | +0.0038 (0.0007) | 4,452 | win / win |

`g10` wins plain in all four cells; PD wins three cells (none, ew, both) and
loses at ns (upper bound below 0, lower bound -0.0013 inside delta). The
prediction from pueue 23's slices was +0.0082 / +0.0022 / +0.0128 / +0.0060
plain (none / ns / ew / both); the fresh seed reads +0.0085 / +0.0021 /
+0.0136 / +0.0067.

Read-first check passes on all 18,956 divergent boards (four cells pooled):
each parts at our four- or five-level suit bid where `base` passes over their
live undoubled `4♥`, `4♠`, or five-level suit bid; none over `4♣` / `4♦`.
Pooled total is +50,562 plain / +29,675 PD IMPs (+2.67 / +1.57 per board).

Pooled breakdowns on those 18,956 boards (count, plain / PD IMPs per board):
their bid `4♥` 10,358 (+3.18 / +2.45), `4♠` 4,502 (+2.84 / +1.90), `5♣` 1,883
(+0.83 / -1.23), `5♦` 1,596 (+1.40 / -0.65), `5♥` 617 (+1.72 / -1.40); class
major game 14,860 (+3.08 / +2.28), five level 4,096 (+1.19 / -1.03); major
game by cell none 3,998 (+3.07 / +2.37), ns 3,366 (+1.26 / +0.28), ew 4,018
(+4.79 / +4.01), both 3,478 (+2.85 / +2.12); five level by cell none 1,120
(+1.49 / -0.67), ns 755 (-1.10 / -2.73), ew 1,247 (+2.40 / -0.28), both 974
(+1.05 / -1.11); level we bid four 8,131 (+3.30 / +2.56), five 10,825 (+2.19
/ +0.82), with five-level bid at ns 2,282 (+0.21 / -0.91); suit previously
named by partner only 8,721 (+2.43 / +1.59), both 9,372 (+2.66 / +1.35),
bidder only 497 (+5.21 / +3.11), nobody 366 (+4.91 / +4.61); our
vulnerability not vulnerable 10,383 (+3.49 / +2.36), vulnerable 8,573 (+1.67
/ +0.61); who bought (candidate arm) we 13,308 (+2.65 / +0.71), they 5,648
(+2.71 / +3.58), with we buy, vulnerable 6,110 (+1.33 / -0.46).

Pre-registered next cut: the five-level slice (bids over their five-level
suit bid) alone carries a loss at ns, 755 boards totaling -827 plain / -2,058
PD IMPs (-1.10 / -2.73 per board). It is recorded as the next cut and not
applied here; the ns cell wins plain with it included. Without it, the ns
cell would read about +0.0026 plain (4,246 IMPs over 1,638,400 boards).

Status: under the pre-registered rule's first branch, `g10` wins plain in all
four cells and is proposed to jdh8 as the default (`Some(10)`). A PD loss
against BBA is recorded, not a veto. Default remains `None`; the flip is
jdh8's and owes `scripts/smoke-identity.sh`, plus an `american()` pair if
that identity moves.

**Identity read (2026-12-10).** Pueue 44 `smoke-game-fit`
(`scripts/smoke-identity.sh`, 400,000 boards, seed 1, control e9c57310,
candidate `game_level_fit: Some(10)`) MOVED 2 of 400,000 (exit 1 verdict). On
`- 1NT (2♥) 3♣ (4♥)` opener bids `5♦` passed out (control: pass, then
`5♣ 5♥ X`); on `1NT - 4♣ (4♠)` opener bids `5♥` passed out (control: pass,
pass, double). Both are the knob working as stated: 1NT opener bidding the
known ten-card fit of responder's transfer suit over their game. Pueue 35
(`scripts/ab-game-level-fit-game.sh`, ladder vs BBA) had `g10` win plain 4/4
(+0.0085 / +0.0021 / +0.0136 / +0.0067). Gate rules hold
`decision.instinct.game_level_fit` = `Some(10)` for an `american()` pair, but
at one board in 200,000 a 1,638,400 boards/cell pair would fire on about four
boards per cell and cannot be read. Precedent: the three-level overbid flip
moved 2 of 400,000 and jdh8 accepted it on 2026-12-07. Put to jdh8 (accept
and flip, or leave `None`); no run queued.

**Flipped (2026-12-10, jdh8).** `decision.instinct.game_level_fit` defaults to
`Some(10)`, with jdh8 accepting the identity move. Over their live undoubled
suit game or higher (`4♥`, `4♠`, any suit bid from the five level), the ladder
bids our suit cheaply when combined length reaches 10 at level four or 11 at
level five, never slam. Pueue 35 (`scripts/ab-game-level-fit-game.sh`,
`5372b053`, ladder vs BBA, 1,638,400/arm/cell), `g10` minus `base` (none / ns
/ ew / both): plain +0.0085 / +0.0021 / +0.0136 / +0.0067 (4/4), PD +0.0053 /
-0.0007 / +0.0096 / +0.0038 (win none / ew / both; ns loss by rule, lower
bound -0.0013, inside delta; recorded, not a veto). Pueue 44 `smoke-game-fit`
MOVED 2/400,000 `smoke-default` `american()` auctions (1NT opener bidding
transfer fit: `- 1NT (2♥) 3♣ (4♥) 5♦`, `1NT - 4♣ (4♠) 5♥`); no byte identity
or `american()` pair (~4 boards/cell), recorded trade-off, not a proof (cf.
2026-12-07 three-level overbid). CLI: `--ns-game-level-fit TRUMPS` overrides
only when given; `14` never bids and spells the two runners' `base` arms.


### The doubled artificial bid: traced and authored (2026-12-08)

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
book's unauthored systems-on `(X)` tail. Under the pre-registered rule's first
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

### The ladder's three-level doubles: traced and authored (2026-12-08)

**Scope and method.** Read `diff.floor.{none,both}.jsonl` of BBA anchor
`a8db8257` (409,600 boards, vulnerabilities none and both) with an ad hoc
script, net minus ladder. A trace, not a measurement: boards where both floors
double or both pass are not in the diff. "Net passes, ladder doubles" is still
the largest PD pair of the third worklist: 5,982 boards (+9,885 plain /
+28,257 PD), all suit-bid doubles. Worklist item 1 gated `second_double_floor`
18, `two_level_double_floor` 15, `wide_two_level_double_floor` 19. By level
of their doubled bid: one 828 (+766 / +2,207, +0.93 plain/bd), two 2,553
(+2,251 / +8,433, +0.88), three 2,601 (+6,868 / +17,617, +2.64). Three level
is 43% of boards, 69% of plain, 62% of PD worth; net wins 1,658, loses 784.

**The slice.** Three-level only, by who on our side acted before the double
(`we bid, partner silent` is gated at 18 HCP by `second_double_floor`):

| Prior action on our side | Boards | Plain | PD | Plain/bd |
|---|---:|---:|---:|---:|
| We bid, partner bid | 1,219 | +3,603 | +8,913 | +2.96 |
| Nobody acted | 616 | +1,774 | +3,715 | +2.88 |
| Partner bid, we silent | 284 | +505 | +1,711 | +1.78 |
| We bid, partner doubled | 229 | +612 | +1,652 | +2.67 |
| We bid, partner silent | 157 | +108 | +977 | +0.69 |
| We doubled, partner bid | 55 | +98 | +269 | +1.78 |
| We doubled, partner silent | 41 | +168 | +380 | +4.10 |

By doubler HCP, top two classes (loss does not fall with strength in trace):

| HCP | Both bid (bds) | Plain/bd | Nobody acted (bds) | Plain/bd |
|---|---:|---:|---:|---:|
| 12-13 | 613 | +3.00 | 377 | +3.18 |
| 14-15 | 328 | +2.98 | 155 | +2.35 |
| 16-17 | 231 | +2.97 | 53 | +2.34 |
| 18-19 | 45 | +2.07 | 28 | +3.43 |

Other three-level cuts: direct seat 1,731 (+2.81/bd) vs pass-out 870 (+2.30).
Vulnerable (both) costs over twice none per board: with partner having bid,
716 at +3.85 vs 842 at +1.72. By length in their suit (partner having bid):
singleton 268 (+1.89), doubleton 649 (+2.74), three cards 551 (+3.05).

**Why the ladder doubles.** Generic takeout double is two rules: shortness in
their suits with 12 HCP (weight 90) and any 17 points (weight 80), both live
through their 3-level bid whoever acted. `second_double_floor` binds only when
we acted and partner only passed. Once both bid, a minimum with a doubleton in
their suit and no fit doubles; partner must answer at the three or four level.

**Authored (default off).** `decision.instinct.three_level_double_floor`
(`Option<u8>` on `InstinctProfile`), default `None` (byte-identical), CLI
`bba-gen --ns-three-level-double-floor HCP`, no web toggle. `Some(n)` demands
`n` raw HCP of either generic takeout double over their live three-level bid,
whoever has acted; it stacks with `second_double_floor` (higher applies where
it binds). `Some(38)` never makes the generic three-level double. Book doubles
(negative, responsive, authored takeout), penalty-latch doubles, and two-level
doubles are untouched. At `Some(15)`: `1♦ - 1♥ (3♠)` with `6.K8.AQ92.KJ7432`
(13 HCP) doubles off, passes on, while `6.A8.AQ92.KQ7432` (15 HCP) doubles;
first action over `(3♠)` with `6.KJ83.AQ92.K743` (13 HCP) doubles off, passes
on; `1♦ (1♠) - (3♠)` (15 HCP) passes either way (`second_double_floor`, 18).
Test: `three_level_double_floor_gates_every_three_level_takeout_double`. Ship
rule: ladder rule the net arm never runs, so §4 row 1 applies (A/B on ladder
arm; `smoke-default` identity of `american()` as guard).

**The A/B.** `scripts/ab-three-level-double-floor.sh`, queued 2026-12-08 as
`three-level-double-floor`: ladder (`--our-floor american-instinct`) vs BBA,
819,200 boards/arm/cell, four vul cells, one fresh seed, arms `base`, `d15`,
`d18`, `never` (38), results in `ab-results/three-level-double-floor`. No
prediction: trace sees only net-pass boards; floor also removes doubles the
net makes. Pre-registered in runner header: highest arm winning plain 4/4 not
beaten on plain by a lower arm beyond delta (0.002) is proposed as default; a
PD loss vs BBA is recorded, not a veto; if none wins 4/4 it stays off and the
classes are read separately (a winning class is the next knob).

**Measured (2026-12-09): `d15` wins plain 4/4 and PD 4/4; proposed as the
default.** Knob `decision.instinct.three_level_double_floor` (`Option<u8>`,
default `None`) with `Some(n)` demands `n` HCP of the deterministic ladder's
generic takeout doubles whenever their live bid is at the three level. Pueue
28 `three-level-double-floor` (`scripts/ab-three-level-double-floor.sh`,
snapshot `5d33cd58`, tree of commit `11ef7411`,
`SEED_BASE=1796717027273325159`) tested the ladder arm
(`--our-floor american-instinct`) against BBA over 819,200 boards per arm per
cell across four vulnerability cells (`none`, `ns`, `ew`, `both`; we sit N/S,
so `ns` and `both` are the cells where we are vulnerable). Arms were `base`,
`d15` (floor 15), `d18` (18), and `never` (38, never doubles). Plain DD is the
verdict scorer at delta = 0.002 IMPs/board and PD (perfect defense) is the
guard. Arm minus base in IMPs/board (95% CI half-width in parentheses):

| arm | cell | plain | PD | fired |
| --- | --- | --- | --- | --- |
| `d15` | none | +0.0021 (0.0011) | +0.0372 (0.0017) | 7,356 |
| `d15` | ns | +0.0135 (0.0012) | +0.0376 (0.0018) | 5,256 |
| `d15` | ew | +0.0060 (0.0012) | +0.0413 (0.0018) | 7,386 |
| `d15` | both | +0.0169 (0.0013) | +0.0431 (0.0019) | 5,444 |
| `d18` | none | -0.0006 (0.0014) [inconclusive] | +0.0588 (0.0021) | 11,751 |
| `d18` | ns | +0.0166 (0.0016) | +0.0549 (0.0022) | 8,085 |
| `d18` | ew | +0.0074 (0.0016) | +0.0662 (0.0024) | 11,776 |
| `d18` | both | +0.0217 (0.0017) | +0.0631 (0.0023) | 8,278 |
| `never` | none | -0.0052 (0.0017) [loss] | +0.0755 (0.0025) | 15,511 |
| `never` | ns | +0.0176 (0.0018) | +0.0695 (0.0025) | 10,574 |
| `never` | ew | +0.0054 (0.0018) | +0.0848 (0.0027) | 15,691 |
| `never` | both | +0.0244 (0.0020) | +0.0811 (0.0026) | 10,897 |

All three arms win PD 4/4, while only `d15` wins plain 4/4. On the marginal
plain bands (none / ns / ew / both), `d18` minus `d15` is -0.0028 / +0.0031 /
+0.0014 / +0.0048 and `never` minus `d18` is -0.0046 / +0.0011 / -0.0019 /
+0.0027: when we are vulnerable (`ns`, `both`), every higher floor still
gains, while at `none` the 15 to 17 HCP doubles earn their keep. The
read-first check passed: all 25,442 `d15` and all 52,673 `never` divergent
boards across the four cells part at `base`'s double of their three-level bid
where the arm passes.

The pooled `never` minus `base` trace (52,673 boards) prices every double from
the side of the arm that drops it, so a positive value means the double loses.
Plain IMPs per board by the doubler's length in their suit crossed with HCP
band:

| length in their suit | 12-13 | 14-15 | 16-17 | 18-19 | 20+ |
| --- | --- | --- | --- | --- | --- |
| void | -0.37 | -1.62 | -2.19 | -2.24 | -4.26 |
| singleton | +0.34 | -0.71 | -1.24 | -1.08 | -2.76 |
| doubleton | +1.52 | +0.63 | +0.50 | +0.22 | -0.88 |
| three or more | +2.39 | +1.94 | +1.69 | +1.73 | +0.59 |

By who has acted (boards, plain / PD IMPs per board), doubles lose when both
partners have bid (23,667, +1.45 / +5.70), when we bid and partner doubled
(3,431, +1.24 / +5.76), or when only partner acted (4,597, +0.64 / +5.17),
whereas they win plain when only we acted and partner stayed silent (7,082,
-0.12 / +4.04) or when nobody on our side acted (13,896, -0.43 / +3.44). By
seat, direct (32,531, +0.70 / +4.79) and pass-out (20,142, +0.58 / +4.91)
behave similarly.

Length in their suit sorts these doubles better than strength: pooled `never`
minus `base` goes from void (2,388, -1.66 / +0.90) and singleton (12,806,
-0.68 / +2.85) to doubleton (22,817, +0.82 / +5.20) and three or more (14,662,
+1.94 / +6.64), while by HCP it runs 12-13 (19,176, +1.41 / +5.34), 14-15
(11,319, +0.61 / +4.63), 16-17 (9,395, +0.28 / +4.71), 18-19 (9,935, +0.15 /
+4.60), and 20+ (2,848, -1.25 / +3.47). With three or more cards in their suit
the double loses in every HCP band, and with a doubleton it loses in every
band under 20; with a void it wins in every band, and with a singleton from 14
HCP up. The floor at 15 cuts across length (`d15` minus `base`: void 918,
-0.58 / +0.88; singleton 5,709, +0.19 / +3.13; doubleton 12,212, +1.35 /
+5.63; three cards 6,603, +2.19 / +6.53), leaving 15,070 doubles on 16+ HCP
with a doubleton or longer in place for a loss of 11,670 plain IMPs over the
four cells.

Lead (read off this run, not a verdict): a shortness gate on the three-level
double (at most one card in their suit, perhaps two when both partners are
silent) is the candidate next knob; it needs authoring and a fresh-seed A/B
and is not queued. Status: under the pre-registered rule's first branch, `d15`
(the highest arm winning plain in all four cells) is proposed to jdh8 as the
default; the flip is his decision and owes `scripts/smoke-identity.sh`.

**The `american()` pair (2026-12-09): the flip does not move the shipped
system.** Pueue 34 (`three-level-double-floor-american`,
`scripts/ab-three-level-double-floor-american.sh`, snapshot `7514e275`,
`SEED_BASE=1796770135764637885`) compared `base` against `d15`
(`--ns-three-level-double-floor 15`) on `american()` vs BBA over 819,200
boards/arm/cell across none, ns, ew, and both. In every cell, 0 boards fired:
the two arms bid all 3,276,800 boards identically (plain and PD +0.0000,
`non-inferior` 4/4 on both). The net floor owns the takeout double of their
three-level bid in the shipped system; the ladder rule this knob gates is
not reached there.

The premise the pair was queued on was a misreading.
`test_takeout_double_of_preempt` (`tests/american_instinct.rs`) does fail
with the default at `Some(15)`, but `tests/common/mod.rs` re-exports
`pons::american_instinct` under the name `american`, so that test pins the
ladder arm, not the shipped system. Probed 2026-12-09 on `main`,
`pons::american()` doubles `KQ32.AJ53.2.A942` over `(3♦)` with the crate
default and the `Agreements` value each at `None` or `Some(15)`, all four
combinations, with identical logits; `american_instinct()` follows the
`Agreements` value. (An entry committed earlier the same day, `2828d372`,
called this run void and reported a knob discrepancy in `american()`; both
claims came from the same alias and are withdrawn. There is no discrepancy.)

Status: the pre-registered branches assumed the flip moves `american()`;
it does not, so the ladder-rule ship rule applies (ladder pair pueue 28, 4/4
plain and PD, plus a byte-identical `american()`). The flip to `Some(15)`
(jdh8, 2026-12-09) owes only the seeded `scripts/smoke-identity.sh`, queued
as `smoke-double-floor`; `ab-results/pending-flips/flip2.patch` stays
uncommitted until it reads IDENTICAL.

**Flipped (2026-12-10, jdh8).** Pueue 41 `smoke-double-floor`
(`scripts/smoke-identity.sh`, 400,000 boards, seed 1, control e9c57310) is
IDENTICAL on `american()`, clearing jdh8's 2026-12-09 gated approval.
`decision.instinct.three_level_double_floor` flips to `Some(15)`: the ladder
needs 15 HCP for any takeout double of their three-level bid (over `(3♦)`,
14-count `KQ32.AJ53.2.A942` passes and 15-count `KQ32.AJ53.2.AJ42` doubles).
Pueue 28 (`scripts/ab-three-level-double-floor.sh`, ladder vs BBA) won 4/4 on
plain DD (+0.0021 to +0.0169 plain IMPs/board) and 4/4 on perfect defense.
Shipped `american()` does not move across pueue 34 (CLI-arm pair, 3,276,800
boards, 0 fired) or this identity. CLI `--ns-three-level-double-floor HCP`
now overrides only when given (`0` is no floor, `38` never doubles), and the
runner's `base` arm is spelled `--ns-three-level-double-floor 0`.


### The three-level fit: traced and authored (2026-12-08)

**Scope and method.** Mirror of worklist item 2: after three-level gates
(`silent_rebid_length` 7, `reraise_fit` 9) cut ladder overbids, the third
worklist noted the other side growing: the net bids at three where the ladder
passes on 14,414 boards (+22,364 plain / +7,218 PD). An ad hoc script read
`diff.floor.{none,both}.jsonl` of BBA anchor `a8db8257` (409,600 boards,
vulnerabilities none and both), net minus ladder. A trace, not a measurement:
both-pass boards are absent; true trumps count both hands (bidder sees one).

**The slice.** The net bids three of a suit our side named (bidder, partner,
or both) over their live undoubled bid where the ladder passes: 7,418 boards,
+9,792 plain / +1,324 PD (+0.024 / +0.003 IMPs/board over 409,600), +1.32
plain a board fired. The two-level twin (1,196 boards, +967 / −386) is small,
PD-negative, left alone. Nine trumps turns PD positive: Law of Total Tricks.

| True trumps | Boards |  Plain |     PD | Plain/bd |
| ----------- | -----: | -----: | -----: | -------: |
| 7 or fewer  |    283 |    −55 |   −564 |    −0.19 |
| 8           |  2,854 | +2,851 | −1,416 |    +1.00 |
| 9           |  3,066 | +4,716 | +1,832 |    +1.54 |
| 10          |  1,074 | +1,789 | +1,064 |    +1.67 |
| 11 or more  |    141 |   +491 |   +408 |    +3.48 |

| Named by     | Boards |  Plain |     PD |
| ------------ | -----: | -----: | -----: |
| Partner only |  3,880 | +5,291 | +2,255 |
| Both         |  2,326 | +2,927 |   −743 |
| Bidder only  |  1,212 | +1,574 |   −188 |

By seat: direct 5,531 (+7,815 / +2,241); pass-out 1,887 (+1,977 / −917). By
vulnerability: none 4,696 (+6,889 / +1,844, +1.47/bd); both 2,722 (+2,903 /
−520, +1.07). By their live bid: `2♠` 2,436 (+3,090 / +959), `3♣` 1,510
(+1,344 / −827), `3♦` 1,169 (+1,492 / −108), `2♥` 955 (+1,544 / +1,016), `3♥`
626 (+1,456 / +49). Bidder HCP: under 12 on 5,631 of 7,418 (0-3: 270; 4-7:
2,090, +1.24/bd; 8-11: 3,271, +1.48); 12-15: 1,626 (+1.11, PD −1,074).

**Why the ladder passes.** The three-level raise asks three-card support, ten
points, and (on a minimum) nine known trumps via `reraise_fit`. The preemptive
raise jumps to game on five trumps and under 6 HCP. A weak hand with four
trumps for partner's overcall has no three-level bid: no rule bids to the fit.

**Authored (default off).** `decision.instinct.three_level_fit: Option<u8>` on
`InstinctProfile`, default `None` (byte-identical), no web toggle, CLI
`bba-gen --ns-three-level-fit TRUMPS`. Under `Some(n)`, over their live
undoubled suit bid when three is the cheapest level of a suit they have not
bid, it bids three on `n` known trumps (ours plus partner's shown minimum
from `Inferences`), regardless of points or who named it. Weight 118, below
the point-count raise ladder (120), so values for a higher raise still make
it. Never over notrump, a doubled bid, or a jump. `Some(9)` is the Law, sibling
of `game_level_fit` (four level on `n`, five on `n + 1`), A/B in flight. At
`Some(9)`: `(1♥) 1♠ (3♥)` with `Q743.62.K9872.83` (5 HCP, four spades) passes
off, bids `3♠` on; `Q74.62.K9872.853` (three spades, eight known) passes at 9,
bids `3♠` at `Some(8)`. Pass-out `1♠ (2♥) 2♠ (3♥) - -` with `J965.62.Q98.8532`
bids `3♠`; opener's `AQ743.62.K98.853` (5 facing 3-card raise, 8 known) passes.
`(1♥) 1♠ (2♥)` is unchanged (two level is the raise ladder). Caveats: rule
counts shown trumps, trace true ones, and partner's shown minimum understates
the fit, so `Some(9)` fires on fewer boards than nine-plus rows; raising on
trumps alone is partly obstruction (`docs/measurement.md`: double dummy cannot
price it), so a wash is not a refutation. Ship rule (ladder rule the net arm
never runs, §4 row 1): A/B on the ladder arm, `smoke-default` identity of
`american()` as guard. Test: `three_level_fit_bids_three_on_the_known_trumps`.

**The A/B.** `scripts/ab-three-level-fit.sh` (queued 2026-12-08,
`three-level-fit`): ladder (`--our-floor american-instinct`) vs BBA, 819,200
boards/arm/cell, 4 vul cells, one fresh seed, arms `base`, `t10`, `t9`, `t8`,
results in `ab-results/three-level-fit`. No prediction. Pre-registered in
runner header: widest arm winning plain 4/4 and not beaten on plain by a
narrower arm beyond delta (0.002) is proposed as default; PD loss vs BBA is
recorded, not a veto; else off, worst boards traced by class.

**Measured (2026-12-09): `t10` wins plain 4/4; proposed as the default.** Run
pueue 29 (`three-level-fit`, `scripts/ab-three-level-fit.sh`, snapshot
`af88d435`, `SEED_BASE=1796730112940744907`) compared `base`, `t10`, `t9`,
and `t8` on the ladder arm (`--our-floor american-instinct`) against BBA over
819,200 boards per arm per vulnerability cell (none, ns, ew, both; we sit
N/S, so ns and both are vulnerable for us). Plain DD is the verdict scorer
and PD (perfect defense) is the guard, with delta = 0.002 IMPs/board. Arm
minus `base` in IMPs/board (95% CI half-width):

| Arm | Cell | Plain (95% CI) | PD (95% CI) | Fired | Plain / PD verdict |
| --- | --- | --- | --- | --- | --- |
| `t10` | none | +0.0041 (0.0007) | +0.0024 (0.0007) | 2,568 | win / win |
| `t10` | ns | +0.0035 (0.0007) | +0.0001 (0.0008) | 2,406 | win / non-inferior |
| `t10` | ew | +0.0039 (0.0008) | +0.0024 (0.0009) | 2,563 | win / win |
| `t10` | both | +0.0031 (0.0008) | +0.0001 (0.0009) | 2,388 | win / non-inferior |
| `t9` | none | +0.0141 (0.0015) | -0.0031 (0.0017) | 13,687 | win / loss |
| `t9` | ns | +0.0028 (0.0016) | -0.0213 (0.0019) | 12,476 | win / loss |
| `t9` | ew | +0.0116 (0.0018) | -0.0052 (0.0021) | 13,664 | win / loss |
| `t9` | both | +0.0004 (0.0018) | -0.0231 (0.0022) | 12,383 | non-inferior / loss |

`t8` loses in every cell on both scorers: plain -0.0068 / -0.0641 / -0.0206 /
-0.0763 and PD -0.0855 / -0.1596 / -0.0982 / -0.1678 across none / ns / ew /
both. On the marginal ninth trump (`t9` minus `t10`, plain / PD), none is
+0.0100 / -0.0055, ns is -0.0007 / -0.0215 (plain inconclusive), ew is
+0.0077 / -0.0076, and both is -0.0027 / -0.0232 (plain loss): the ninth
trump wins plain when we are not vulnerable and loses PD everywhere. The
marginal eighth trump (`t8` minus `t9`) loses every cell on both scorers.

Read-first check passes with one exception: 9,883 of the 9,925 divergent
`t10` boards (four cells pooled) part at our three-level suit bid where
`base` passes over their live undoubled suit bid. On the other 42 boards,
`base` doubles instead of passing because the rule's weight 118 sits above
the generic takeout double; those 42 boards total -49 plain / -107 PD IMPs.
In `t9` minus `t10`, that double-displaced class is 956 boards totaling -364
plain / +326 PD IMPs.

Pooled `t10` minus `base` breakdowns on those 9,883 boards (count, plain / PD
IMPs per board; no class is negative on plain): suit previously named by
partner only 7,134 (+0.99 / +0.28), both 2,313 (+1.71 / +0.57), bidder only
161 (+1.78 / +1.17), nobody (fit known from the reading) 275 (+2.41 / +2.41);
seat direct 6,656 (+1.20 / +0.38), pass-out 3,227 (+1.24 / +0.49); their bid
`2♦` 290 (+1.13 / +0.76), `2♥` 1,462 (+1.14 / +0.28), `2♠` 2,372 (+1.37 /
+0.74), `3♣` 2,559 (+1.05 / +0.19), `3♦` 1,981 (+1.20 / +0.57), `3♥` 1,219
(+1.38 / +0.13); bidder's HCP 0-5 850 (+1.41 / +1.18), 6-8 7,009 (+1.03 /
+0.12; PD -0.26 at ns, -0.32 at both), 9-11 1,879 (+1.75 / +1.16), 12+ 145
(+2.01 / +0.92); outcome our three-level bid stands 2,122 (+2.83 / +0.30), we
buy higher 1,863 (+3.07 / +0.47), they buy the contract 5,898 (+0.04 /
+0.45). The plain win comes from the contracts we play; pushing them a level
higher is a plain wash (double dummy cannot see the obstruction) with a small
PD gain.

Double-dummy caveat (stated in the runner before the read): a three-level
raise on trumps alone is partly obstruction, which double dummy cannot see,
so `t9`'s result is not a refutation of nine trumps (the Law of Total
Tricks). Its not-vulnerable plain gain over `t10` (+0.0100 at none, +0.0077
at ew) is a lead for a vulnerability-split threshold, not queued.

Status: under the first branch of the pre-registered rule (widest arm winning
plain in all four cells and not beaten on plain by a narrower arm beyond
delta), `t10` is proposed to jdh8 as the default for
`decision.instinct.three_level_fit`. The flip is his decision and owes
`scripts/smoke-identity.sh`.

**Identity (2026-12-09): the flip to `Some(10)` moves `american()`; held.**
After pueue 29 won plain 4/4 on the ladder arm, jdh8 decided the flip to
`Some(10)` on 2026-12-09, conditional on `scripts/smoke-identity.sh`. Pueue
32 (`smoke-runout-fit`) tested `48cd4ddb` plus the two authored flips
`doubled_artificial_runout = true` and `three_level_fit = Some(10)`
(`ab-results/pending-flips/flip1.patch`, `flip3.patch`) on `smoke-default`
(the shipped `american()`, 400,000 boards, seed 1):
`scripts/smoke-identity.sh 48cd4ddb ab-results/smoke-runout-fit` returned
MOVED on 7 auctions (the script exits 1 on a move, so pueue lists the task as
Failed; that is the verdict, not a crash). Pueue 33 (`smoke-runout`, the
`doubled_artificial_runout` flip alone against the same control) was
IDENTICAL, so all seven belong to `three_level_fit`. On all seven (about one
board in 57,000), 1NT opener bids three of responder's transfer suit over
their overcall where the control passes: `1NT - 2♦ (2♠) 3♥` six times and
`1NT - 2♥ (3♥) 3♠` once. Control -> candidate by deal index: 78217
`1NT - 2♥ (3♥) - - -` -> `1NT - 2♥ (3♥) 3♠ - - -`; 91858
`1NT - 2♦ (2♠) - (3♠) - - -` -> `1NT - 2♦ (2♠) 3♥ (3♠) 4♥ - - -`; 146926
`1NT - 2♦ (2♠) - (3♥) - (4♠) - - -` -> `1NT - 2♦ (2♠) 3♥ (3♠) - - -`;
299048 and 343071 `1NT - 2♦ (2♠) - - -` -> `1NT - 2♦ (2♠) 3♥ - - -`; 342497
`1NT - 2♦ (2♠) - (4♠) - - -` -> `1NT - 2♦ (2♠) 3♥ (3♠) 4♥ (4♠) 5♥ - - -`;
370130 `1NT - 2♦ (2♠) - - 3♥ - 4♥ - - -` -> `1NT - 2♦ (2♠) 3♥ - 4♥ - - -`.

The ladder floors opener's seat over interference with our transfer in the
shipped system, so the earlier statement ("expected identical for
`american()`, a ladder rule the net arm never runs") is false for this knob.
Under `docs/measurement.md`'s ship rule, the flip owes an `american()` pair
before it ships default-on; the ladder pair (pueue 29) keeps the campaign
credit. Default stays `None` and `flip3.patch` stays uncommitted. The pair
is queued as `three-level-fit-american-flip`
(`scripts/ab-default-flip-american.sh`, control build against a build with
the default flipped); 0 boards fired in a cell is void there, since the
identity shows the flip does move `american()`.

**Pair inert (2026-12-10).** Pueue 40 `three-level-fit-american-flip`
(`scripts/ab-default-flip-american.sh`, 48df6a5a plus only
`decision.instinct.three_level_fit` = `Some(10)`, 1,638,400/arm/cell,
`SEED_BASE=1796846023783851018`, none/ns/ew/both vs BBA) fired 0 boards per
cell, with all 6,553,600 board records identical. Neither VOID nor identity:
the run measured nothing. In `examples/bba-gen/main.rs`, `arm_knobs` assigns
`three_level_fit` from `--ns-three-level-fit` unconditionally, so without a
flag both builds ran `None` and overwrote `Some(10)` (`smoke-default` reads
the crate default, so pueue 32 moved 7 of 400,000). The same overwrite covers
`game_level_fit`, `partner_notrump_stops`, and `three_level_double_floor`,
making the two-build runner inert for any knob `bba-gen` sets from a flag;
pueue 34 used a CLI arm and is unaffected. Flip stays held (`flip3.patch`
uncommitted, default `None`); runner converts to CLI arms and re-queues
`three-level-fit-american` with `--ns-three-level-fit 10`.

**The CLI pair (2026-12-10): non-inferior, not a win; default stays `None`.**
Pueue 46 (`three-level-fit-american`, `scripts/ab-default-flip-american.sh`,
snapshot `2ff841c6`, content equal to `d6c65038`,
`SEED_BASE=1796895226678138130`) re-ran the inert two-build pair (pueue 40)
with CLI arms at 1,638,400 boards/arm/cell of shipped `american()` (net
floor) vs BBA, `flip` (`--ns-three-level-fit 10`, `Some(10)`) minus `base`
(`decision.instinct.three_level_fit = None`): none (17 fired) plain +10 IMPs
(+0.000006 ±0.000029), PD -2 (-0.000001 ±0.000031); ns (12) plain -6
(-0.000004 ±0.000023), PD -20 (-0.000012 ±0.000029); ew (17) plain +14
(+0.000009 ±0.000033), PD -5 (-0.000003 ±0.000034); both (12) plain -5
(-0.000003 ±0.000025), PD -16 (-0.000010 ±0.000030) (95% CIs in IMPs/board).
Under the pre-registered runner rule (delta = 0.002 IMPs/board), the knob is
non-inferior 4/4 on plain DD and 4/4 on PD with no void cell, but wins plain
in 0/4 cells (two positive, two negative, every interval straddles 0) and PD
in 0/4 (negative 4/4). Neither flip branch ("plain win 4/4" or "plain
non-inferior 4/4 with PD win 4/4") is met, so the "anything else" branch
applies: default stays `None`, `ab-results/pending-flips/flip3.patch` stays
uncommitted, and the ladder win (pueue 29, `t10` won plain 4/4 on
`american_instinct()`) ships opt-in with a §6 flip-ledger row, to be turned
on at the flip. Under the net floor the knob is close to inert: 58 fired
cell-boards over 6,553,600 (17 distinct deals; the 12 NS-vulnerable are a
subset), about 1 in 96,000 to 137,000 per cell vs ~29 per cell expected from
the identity census (7 of 400,000, pueue 32). Every divergent board parts at
the knob's call, always first-seat 1NT opener's fifth call (dealer North or
South; no leading pass fired), bidding three of responder's transfer suit
over their overcall; seat/actor collapses to this single position, where the
ladder floors `american()` (matching the identity census). Pooled over the
four cells: 24 boards over a two-level overcall (-44 plain / -39 PD) and 34
over a three-level overcall (+57 / -4); by base action, base passes on 46
(+36 plain / -17 PD) and doubles on 12 (-23 / -26). The largest single swing
is one deal (`1NT - 2♦ (2♠) 3♥ (4♠) X` vs base
`1NT - 2♦ (2♠) - (4♠) 5♣ (5♠) X`), scoring -12 to -14 plain in all four cells
(-52 of the -44 on the `(2♠)` row). Too thin to read any class; no trace is
owed and none is queued.

| Opener's call (pooled) | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| `1NT - 2♦ (2♠) 3♥` | 24 | -44 | -39 |
| `1NT - 2♥ (3♣) 3♠` | 8 | +2 | -4 |
| `1NT - 2♥ (3♦) 3♠` | 10 | +4 | -14 |
| `1NT - 2♥ (3♥) 3♠` | 8 | +25 | -8 |
| `1NT - 2♦ (3♣) 3♥` | 4 | +22 | +28 |
| `1NT - 2♦ (3♦) 3♥` | 4 | +4 | -6 |
| Total | 58 | +13 | -43 |


### Two overbids: the minor re-raise and notrump over notrump (2026-12-08)

**Scope and method.** Read `diff.floor.{none,both}.jsonl` of BBA anchor
`a8db8257` (409,600 boards, vul none and both) with an ad hoc script, net minus
ladder (positive IMPs are what the ladder gives up). A trace, not a
measurement. Both lanes sit in "net passes, ladder acts" (26,993 boards,
+0.0509 plain / +0.1836 PD/board, third worklist), where the fix is a gate.

**The four-level minor raise.** The ladder bids `4♣` or `4♦` where the net
passes on 1,778 boards, +3,481 plain / +7,750 PD (`4♣` 862, +1,806 / +4,028;
`4♦` 916, +1,675 / +3,722), every one in a suit our side had already named.

| Live call | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| Partner's 3-level bid, undoubled | 977 | +1,770 | +3,863 |
| Partner's 3-level bid, doubled | 125 | +649 | +834 |
| Their bid | 674 | +1,062 | +3,053 |

Bidder holds 12 to 15 HCP on 1,233 of the 1,778. Largest auctions are opener
raising an uncontested jump raise: `1♣ (1♦) 3♣ -` then `4♣` (115, +277 plain
/ +611 PD), `1♣ (1♥) 3♣ -` (119, +221 / +586), `1♦ (1♠) 3♦ -` (116, +195 /
+433), `1♦ (1♥) 3♦ -` (104, +162 / +455), `1♣ (1♠) 3♣ -` (89, +159 / +399).
Raise ladder rungs are two level on 6 points, three level on 10, four level on
13, each with three-card support, in any suit. The top rung is the major game
raise; in a minor it is a level short of game and past `3NT`, and over
partner's own live `3m` raises a contract nobody was contesting.

**Notrump over their notrump.** The ladder bids `2NT` where the net passes on
337 boards, +1,114 plain / +2,642 PD (15 to 17 HCP on 318; nobody on our side
has acted on 334). Their live bid is `1NT` on 217 boards (+850 / +1,899, +3.9
plain a board): `(1NT) - -` (94, +339 / +838), `(1♠) - (1NT)` (48, +176 /
+370), `(1♥) - (1NT)` (33, +129 / +299), `(1♦) - (1NT)` (30, +123 / +273).
After their `1NT` and a two-level response: 40 more boards (+226 / +332). The
natural notrump overcall (15 to 18 HCP, balanced, their suits stopped, weight
105) bids notrump at the cheapest level, and the stopper test is vacuous when
they have bid no suit. Over their `1NT`, cheapest is `2NT`: a balanced 15
facing a passed or silent partner, a level higher than the contract they bid.

**Authored (defaults unchanged).** Two booleans on `InstinctProfile`, both
default `true` (today's behaviour, byte-identical), no web toggle:
`decision.instinct.four_level_minor_raise` (`false` keeps the 13-point
four-level rung for majors only; `bba-gen --ns-no-four-level-minor-raise`) and
`decision.instinct.notrump_overcall_over_notrump` (`false` gates the natural
notrump overcall on their not having bid notrump; CLI
`bba-gen --ns-no-notrump-overcall-over-notrump`). Neither adds a bid: the hand
falls to whatever else the ladder has (pass, `3NT` or `5m` off the game rules,
a double). Examples: `1♣ (1♦) 3♣ -` with `A93.K2.J98.KQ543` bids `4♣` by
default and passes with the rung off; `1♦ (1♠) 3♦ (3♠)` with `93.AK2.KQ543.J98`
bids `4♦` then passes; `1♥ (1♠) 3♥ -` with `93.KQ543.AK2.J98` bids `4♥`
either way; `(1NT) - -` and `(1♠) - (1NT)` with `A93.KQ2.KJ98.Q54` bid `2NT`
by default and pass with the knob off; over `(1NT) - (2♣)` it doubles instead.
Test: `overbid_gates_stop_the_minor_reraise_and_notrump_over_notrump`. Both are
ladder rules the net arm never runs, so §4's first row applies: A/B on the
ladder arm, `smoke-default` identity of `american()` as the guard.

**The A/B.** `scripts/ab-ladder-overbids.sh`, queued 2026-12-08 as
`ladder-overbids`: ladder (`--our-floor american-instinct`) vs BBA, 819,200
boards/arm/cell, four vulnerability cells, one fresh seed, arms `base`, `no4m`,
`no2nt`, results in `ab-results/ladder-overbids`. Lanes share no auction, so
each arm is read against `base` alone. No prediction: the trace sees only
boards where the net passes, and each knob also removes bids the net makes.
Pre-registered in the runner header, per arm: plain win 4/4 proposes the knob
default off; plain non-inferior 4/4 with PD win 4/4 also proposes it as a
recorded PD-led change; else it stays on and classes are read.

**Measured (2026-12-09): `no2nt` wins plain 4/4 (proposed as the default);
`no4m` stays on.** Run pueue 30 (`ladder-overbids`, snapshot `6b3bb10e`,
`scripts/ab-ladder-overbids.sh`, `SEED_BASE=1796747254046908266`) compared
`base`, `no4m`, and `no2nt` (each vs `base` alone) on the ladder arm
(`--our-floor american-instinct`) vs BBA over 819,200 boards/arm/cell (none,
ns, ew, both; we sit N/S). Plain DD is the verdict and PD (perfect defense) the
guard, delta = 0.002 IMPs/board. Arm minus `base` in IMPs/board (95% CI):

| Arm | Cell | Plain (95% CI) | PD (95% CI) | Fired | Plain / PD verdict |
| --- | --- | --- | --- | --- | --- |
| `no4m` | none | -0.0007 (0.0011) | -0.0014 (0.0015) | 8,561 | non-inferior / inconclusive |
| `no4m` | ns | +0.0025 (0.0012) | +0.0080 (0.0016) | 7,750 | win / win |
| `no4m` | ew | +0.0028 (0.0012) | +0.0028 (0.0016) | 8,453 | win / win |
| `no4m` | both | +0.0049 (0.0012) | +0.0102 (0.0016) | 7,665 | win / win |
| `no2nt` | none | +0.0013 (0.0004) | +0.0037 (0.0005) | 677 | win / win |
| `no2nt` | ns | +0.0026 (0.0004) | +0.0050 (0.0006) | 682 | win / win |
| `no2nt` | ew | +0.0016 (0.0004) | +0.0042 (0.0006) | 660 | win / win |
| `no2nt` | both | +0.0031 (0.0005) | +0.0056 (0.0007) | 707 | win / win |

Read-first check holds on every board: all 32,429 divergent `no4m` boards
(pooled) part at `base`'s `4♣` (16,061) or `4♦` (16,368); all 2,726 `no2nt`
boards part at `base`'s `2NT` (2,369) or `3NT` (357) over their notrump.

On `no4m` (pooled vs `base`, plain/PD IMPs/board), passing wins plain in every
cell (24,810, +0.94/+2.21; plain/dealt passes vs doubles, none/ns/ew/both:
+0.0035/+0.0087/+0.0062/+0.0100 vs -0.0041/-0.0062/-0.0033/-0.0052). Live bid:
partner's 19,232 (+0.99/+1.86; 593 doubled; arm passes all; `3♣` 10,202
+1.13/+2.08, `3♦` 9,030 +0.83/+1.61); ours doubled 325 (+4.70/+4.45; arm
passes); theirs 12,872 (-0.99/-1.63; `3♠` 5,216 -1.37/-2.81, `3♥` 4,782
-1.23/-1.85, `3♦` 1,765 -0.39/-1.19, `4♣` 1,026 +0.35/+3.63), where arm passes
5,253 (+0.51/+3.35), doubles 7,574 (-2.03/-5.08), other 45 (-1.47/-2.67; 16
`3NT`), never 5m. Doubles lose <15 HCP (4,344, -2.31/-5.10) and 15+ (3,230,
-1.66/-5.07); arm ends in `3NT` on 6,748 (-2.92/-6.99; pulled/converted).
Trumps: 3 (10,449, +1.11/+2.02), 4 (10,201, +0.12/+0.12), 5 (8,271,
-0.36/-0.36), 6+ (3,508, -0.60/-0.91). HCP: 9-11 (621, -0.57/+0.97), 12-14
(20,287, +0.35/+1.06), 15-17 (6,380, -0.15/-0.85), 18+ (5,141, +0.36/-0.11).
`base`: `4♣` +0.50/+0.77, `4♦` -0.01/+0.23. Mechanism: without the raise, hands
fall through to the ladder's generic takeout double of their 3-level bid with
3+ cards in partner's minor, gated by `three_level_double_floor` (pueue 28:
`Some(15)` won 4/4 on ladder; flip decided 2026-12-09, held on `american()`
pair pueue 34), a base that will not exist once that floor ships.

On `no2nt` (pooled vs `base`, plain/PD IMPs/board), no class is negative on
plain; gain/fired (none/ns/ew/both): +1.58/+3.15/+2.04/+3.60. Live bid: their
`1NT` 2,014 (+1.90/+5.43), `2NT` (`base` `3NT`) 272 (+7.11/+9.50), 2-level suit
after `1NT` 355 (+2.97/+3.14), 3-level suit 85 (+3.34/+5.66). Seat: direct
1,990 (+2.28/+4.28), pass-out 736 (+3.50/+8.96). Arm: pass 2,261 (+2.64/+6.00),
double 200 (+1.73/+1.33), suit 265 (+2.97/+4.80). HCP: 15 (1,176, +3.31/+6.36),
16 (743, +3.42/+6.80), 17 (498, +0.54/+3.19), 18 (309, +1.30/+3.20). Auctions:
`(1NT) - -` 712 (+3.37/+8.82), `(1♠) - (1NT)` 702 (+0.15/+1.78), `(1♥) - (1NT)`
280 (+0.98/+3.89), `(1♦) - (1NT)` 296 (+3.15/+7.28).

Status: `no2nt` wins plain 4/4 and PD 4/4 (first branch), so
`decision.instinct.notrump_overcall_over_notrump = false` is proposed to jdh8
as default; flip is his decision and owes `scripts/smoke-identity.sh`. On
2026-12-09 the premise that the net arm never runs these ladder rules failed on
a sibling flip (`three_level_fit` moved 7 of 400,000 `smoke-default`
auctions: the ladder floors `american()` in some seats), so identity
is a real gate; if it moves, the flip owes an `american()` pair. `no4m` clears
neither branch (plain 3 wins, 1 non-inferior; PD inconclusive at none), so
`decision.instinct.four_level_minor_raise` stays on. Queued:
`scripts/ab-four-level-minor-raise-d15.sh` (`four-level-minor-raise-d15`; `d15`
`--ns-three-level-double-floor 15` vs `no4m` adding
`--ns-no-four-level-minor-raise`, ladder vs BBA, 819,200/arm/cell, fresh seed,
same rule). Unqueued lead: 15+ HCP doubles lose (-1.66 plain/board); doubling
with 3-card support for partner's minor is not takeout-shaped.

**Flipped (2026-12-09, jdh8).** `decision.instinct.notrump_overcall_over_notrump`
is default off. The CLI flag is now `--ns-notrump-overcall-over-notrump`,
which turns the overcall back on (the runner's `base` arm passes it). The
gate passed: pueue 36 (`smoke-no2nt`, `scripts/smoke-identity.sh 3ef70370`,
400,000 boards, seed 1) is IDENTICAL, so the shipped `american()` does not
move.

**Measured (2026-12-09): `no4m` wins plain 4/4 and PD 4/4 on top of `d15`;
proposed as the default conditional on the double floor shipping at 15.** Run
pueue 37 (`four-level-minor-raise-d15`, snapshot `3f3ee67e`, script
`scripts/ab-four-level-minor-raise-d15.sh`, `SEED_BASE=1796788657062302298`)
repeated `no4m` (knob `decision.instinct.four_level_minor_raise` off via
`--ns-no-four-level-minor-raise`, keeping the 13-point four-level raise rung
with three-card support for majors only) on top of `d15`
(`--ns-three-level-double-floor 15`, the floor proposed by pueue 28 to remove
generic takeout doubles under 15 HCP). Pueue 30 read `no4m` against the
shipped base and missed a 4/4 plain win (-0.0007 / +0.0025 / +0.0028 /
+0.0049) because hands without the raise fell into that double (7,574
doubles, -2.03 plain a board). This run compared `d15` against `no4m` (`d15`
plus `--ns-no-four-level-minor-raise`) on the ladder arm
(`--our-floor american-instinct`) against BBA over 819,200 boards per arm
per vulnerability cell (none, ns, ew, both; we sit N/S). Plain DD is the
verdict scorer and PD (perfect defense) is the guard, with delta = 0.002
IMPs/board. `no4m` minus `d15` in IMPs/board (95% CI half-width):

| Arm | Cell | Plain (95% CI) | PD (95% CI) | Fired | Plain / PD verdict |
| --- | --- | --- | --- | --- | --- |
| `no4m` | none | +0.0015 (0.0010) | +0.0101 (0.0013) | 8,525 | win / win |
| `no4m` | ns | +0.0069 (0.0011) | +0.0194 (0.0014) | 7,580 | win / win |
| `no4m` | ew | +0.0056 (0.0011) | +0.0154 (0.0015) | 8,418 | win / win |
| `no4m` | both | +0.0094 (0.0011) | +0.0230 (0.0015) | 7,497 | win / win |

All eight read `win`. The read-first check passes on all 32,020 divergent
boards (four cells pooled): each parts at `d15`'s `4♣` or `4♦` raise. Pooled
gains are +19,158 plain / +55,650 PD IMPs (+0.60 / +1.74 a board).

Pooled `no4m` minus `d15` breakdowns across the 32,020 boards (count, plain /
PD IMPs per board): what `no4m` does instead is pass 28,670 (+0.87 / +2.53),
double 3,316 (-1.76 / -5.06), `3♠` 29 (-1.00 / -0.41), `3♥` 4, `4♦` 1, and
never `3NT`. Pass by cell: none 7,497 (+0.34 / +1.75), ns 6,897 (+1.05 /
+2.85), ew 7,443 (+0.81 / +2.33), both 6,833 (+1.34 / +3.26). Double by cell:
none 1,017 (-1.35 / -4.74), ns 675 (-2.36 / -5.59), ew 966 (-1.44 / -4.83),
both 658 (-2.26 / -5.34). Whose bid is live at the raise: partner's 19,524
(+1.19 / +2.34), theirs 12,252 (-0.43 / +0.71), our own earlier bid 244
(+5.20 / +5.32); the class where their bid is live is negative on plain
(-5,285 IMPs in all) and holds all 3,316 doubles (-5,847 IMPs), so its passes
are slightly positive. Raiser's HCP: 9-11 622 (-1.19 / +0.52), 12-14 19,851
(+0.95 / +3.05), 15-17 6,621 (-0.12 / -0.73), 18+ 4,926 (+0.39 / -0.08).
Raiser's trumps: three 10,616 (+1.18 / +2.59), four 10,191 (+0.57 / +1.69),
five 7,751 (+0.29 / +1.23), six or more 3,462 (-0.39 / +0.42). Our
vulnerability: not vulnerable 16,943 (+0.34 / +1.24), vulnerable 15,077
(+0.89 / +2.30).

The 3,316 remaining doubles (all on 15+ HCP, by the floor) by HCP: 15 599
(-2.38 / -5.41), 16 707 (-1.24 / -4.49), 17 720 (-2.30 / -6.30), 18-19 1,117
(-1.38 / -4.52), 20+ 173 (-1.94 / -4.51). By length in their suit: void 73
(-3.74 / -6.68), singleton 1,189 (-2.33 / -5.19), doubleton 1,129 (-1.42 /
-5.49), three 791 (-1.04 / -3.97), four or more 134 (-2.90 / -5.83). By their
bid: `3♠` 1,645 (-1.69 / -5.21), `3♥` 1,272 (-2.01 / -5.17), `3♦` 391 (-1.31
/ -4.15), `3♣` 8. Reading: the floor at 15 cut the fall-through doubles from
7,574 to 3,316 and that turned the none cell; the doubles that remain still
lose at every strength and every length in their suit, so neither a higher
floor nor a shortness gate rescues them: with support for partner's minor the
hand is not a takeout double. Lead, not queued: bar the generic takeout
double when the hand holds three or more of partner's bid minor.

Status: per the pre-registered rule (first branch),
`four_level_minor_raise = false` is proposed to jdh8 as the default,
conditional on the three-level double floor shipping at 15. That floor's flip
is itself held on its `smoke-default` identity (pueue 34 showed it does not
move `american()`), so this proposal waits behind it. The flip is jdh8's and owes `scripts/smoke-identity.sh`.

**Identity read (2026-12-10).** Pueue 42 `smoke-minor-raise`
(`scripts/smoke-identity.sh`, 400,000 boards, seed 1, control e9c57310,
`four_level_minor_raise: false`) MOVED 969 of 400,000 (0.24%; exit 1 is the
MOVED verdict, not a crash). The flip of
`decision.instinct.four_level_minor_raise` to off is held for an `american()`
pair. 954 of 969 are uncontested passes of partner's `3♣`/`3♦` where control
raised to four: preempt (`3♦ - 4♦` 209, `3♣ - 4♣` 168), `1m - 2m - 2NT - 3m`
(`4♦` 201, `4♣` 194), `2♦ - 2♠ - 3♦` (69), `1x - 3m` (`1♦ - 3♦` 60,
`1♥ - 3♣` 48), and 5 others; 15 are contested. Thus the constructive
four-level minor raise in `american()` is this ladder rung (constructive book
floored by the deterministic ladder), which pueue 37 (`no4m` wins plain and
PD 4/4 vs BBA) also measured. Queued `four-level-minor-raise-american`
(`scripts/ab-default-flip-american.sh`, `--ns-no-four-level-minor-raise`,
819,200/arm/cell); flips on plain 4/4, or plain non-inferior 4/4 with PD 4/4.

**The `american()` pair (2026-12-10).** Pueue 45
`four-level-minor-raise-american` (`scripts/ab-default-flip-american.sh`,
snapshot a4b32ce8 (content equals d6c65038), `SEED_BASE=1796888002591216836`,
819,200 boards per arm per cell) compares shipped `american()` (net floor) vs
BBA between `base` (as shipped, knob on) and `flip`
(`--ns-no-four-level-minor-raise`, i.e.
`decision.instinct.four_level_minor_raise = false`). Deltas are `flip` minus
`base`, IMPs/board (95% CI): none (1,047 fired) plain +0.0011 ±0.0002, PD
+0.0017 ±0.0003; ns (1,059) plain +0.0017 ±0.0003, PD +0.0026 ±0.0003; ew
(1,039) plain +0.0011 ±0.0002, PD +0.0017 ±0.0003; both (1,054) plain
+0.0015 ±0.0003, PD +0.0025 ±0.0004. Plain win 4/4 and PD win 4/4 (+0.84 to
+1.28 IMPs/fired board plain, +1.33 to +2.05 PD), meeting the pre-registered
rule in the runner header (`flip` wins plain 4/4, flip goes ahead); no cell
void. Every one of the 4,199 divergent boards parts at the knob's call, always
by NS: `base` bids `4♣` (1,845) or `4♦` (2,334) where `flip` passes on 4,179;
on 17 `flip` bids `3NT` instead; on 3 `flip` bids `4♦` instead of `4♣`.

The gain is the constructive re-raise of partner's minor rebid, not the
preempt raise; it agrees with the ladder pair (pueue 37, `no4m` won plain and
PD 4/4 vs BBA) and the identity census (pueue 42, 954 of 969 moved boards
uncontested). In the pooled class breakdown below (IMPs total and per fired;
4 calls = `1m - 2m - 2NT - 3m` then the re-raise, 2 calls = e.g. `1♦ - 3♦` or
`1♥ - 3♣`, 3 calls = e.g. `2♦ - 2♠ - 3♦`), raising partner's opening `3♣`/`3♦`
preempt is a plain wash (per-cell plain: none +31, ns +204, ew -23, both +27;
its ew cell is the only negative class-cell) and contested auctions (an
opponent has made a non-pass call) are too thin to read. By seat of the
parting bidder from dealer (boards; plain, PD per fired): 1st 1,318 (+1.36,
+2.15), 2nd 345 (+1.66, +2.49), 3rd 1,780 (+0.72, +1.32), 4th 756 (+0.94,
+1.35); positive in every seat in every cell, with 3rd seat lower because the
preempt raises sit there (responder to a first-seat preempt). The default is
unchanged in this commit; flipping `four_level_minor_raise = false` is jdh8's
go-ahead and owes the source default, tests, an inverted CLI flag, the runner
arms, the `docs/bidding-options.md` row, and `scripts/smoke-identity.sh`.

| Prior auction (pooled)        | Boards | Plain (per)    | PD (per)       |
| ----------------------------- | -----: | -------------: | -------------: |
| Uncontested, 4 NS calls       |  1,770 | +2,904 (+1.64) | +4,412 (+2.49) |
| Uncontested, `3♣`/`3♦` raise  |  1,428 |   +239 (+0.17) |   +656 (+0.46) |
| Uncontested, 2 NS calls       |    664 |   +930 (+1.40) | +1,521 (+2.29) |
| Uncontested, 3 NS calls       |    305 |   +318 (+1.04) |   +532 (+1.74) |
| Uncontested, 5 NS calls       |      6 |              0 |              0 |
| Contested (opp non-pass call) |     26 |            -29 |            -57 |

**Flipped (2026-12-10, jdh8).** `decision.instinct.four_level_minor_raise` now
defaults to `false`. The `bba-gen` flag is inverted:
`--ns-no-four-level-minor-raise` is gone, and `--ns-four-level-minor-raise`
re-enables the rung (no web toggle). `scripts/ab-ladder-overbids.sh` and
`scripts/ab-four-level-minor-raise-d15.sh` spell their arms out so reruns
measure the same pairs. Because the flip moves `american()` by design (pueue
42: 969 of 400,000 `smoke-default` auctions), byte identity cannot hold; the
`american()` pair (pueue 45, win 4/4 plain and PD) is the ship proof.

**Census read (2026-12-11).** `smoke-minor-reraise`
(`scripts/smoke-identity.sh`, 400,000 boards, seed 1, control 3ff669aa)
returned `MOVED: 969 lines`, the count pueue 42 predicted (pueue shows the
task Failed; that is the census, not a crash). All 969 auctions first diverge
at a control `4♣` or `4♦` that the candidate no longer bids: 954 raise
partner's `3m` over RHO's pass and now pass (541 `4♦`, 413 `4♣`), 9 raise
`3♦` over their `(4♣)` and now pass, and 6 answer partner's double with the
minor at four and now bid `3NT` (3) or the other minor (3). No auction moves
outside the rung.


### Partner's notrump stops their suit: traced and authored (2026-12-08)

**Scope and method.** Read `diff.floor.{none,both}.jsonl` of BBA anchor
`a8db8257` (409,600 boards, vulnerabilities none and both), ad hoc script, net
minus ladder. Trace, not measurement: boards where both floors pass are not in
the diff. Stopper: A, Kx, Qxx, or Jxxx. Third worklist "net bids `3NT`, ladder
passes": 1,093 boards, +3,479 plain / +2,340 PD.

**The slice.** Partner's `1NT` or `2NT` is live, undoubled, RHO passed, net
raises to `3NT`, ladder passes: 620 boards, +2,751 plain / +2,377 PD (+0.0067
/ +0.0058 IMPs/board over 409,600), +4.4 plain a board fired. Over `2NT`: 455
(+2,175 / +1,933; we opened 357, +4.56; they opened 98, +5.59). Over `1NT`:
165 (+576 / +444). No own stopper: 567 of 620 (+2,784 plain / +2,489 PD).

| Bid | No stopper (bds, plain/PD, /bd) | Holds stopper (bds, plain/PD, /bd) |
|---|---|---|
| `2NT` | 414, +2,189 / +2,002 (+5.29) | 41, −14 / −69 (−0.34) |
| `1NT` | 153, +595 / +487 (+3.89) | 12, −19 / −43 (−1.58) |

| Combined HCP (bds, plain/bd) | 22-23 or fewer | 24-25 | 26-27 | 28 or more |
|---|---|---|---|---|
| `2NT` | 22 (+1.55) | 186 (+3.39) | 172 (+5.64) | 75 (+7.20) |
| `1NT` | 14 (−3.57) | 57 (+0.05) | 72 (+6.33) | 22 (+7.59) |

Largest auctions (boards, plain / PD): `(2♥) 2NT -` 46 (+247 / +235),
`(2♠) 2NT -` 34 (+192 / +175), `1♣ (1♥) 2♦ - 2NT -` 24 (+180 / +178),
`1♣ (1♠) 1NT -` 27 (+133 / +95), `1♦ (1♠) 2♣ - 2NT -` 17 (+117 / +110),
`1♦ (2♥) 2NT -` 20 (+110 / +103), `(2♦) 2NT -` 18 (+109 / +103).

**Why the ladder passes.** Its `3NT` game bid (weight 140) asks our points
plus partner's shown floor to reach 25 and `stopper_in_their_suits()`, which
looks only at our own hand; partner's notrump over their suit is the stopper.
Probed on `american_instinct()`: after `(2♥) 2NT -` (reads 16+, balanced),
`A93.82.KJ98.Q754` (10 HCP, two small hearts) passes; with `K2` it bids `3NT`.

**Authored (default off).** `decision.instinct.partner_notrump_stops: bool` on
`InstinctProfile`, default `false` (byte-identical), no web toggle, CLI
`bba-gen --ns-partner-notrump-stops`. On, `3NT` treats their suits as stopped
when partner's `1NT` or `2NT` is live, RHO passed, they bid a suit, and partner
reads no five-card suit (excluding unusual NT). Count unchanged: our points
plus partner's shown floor >= 25, or the accountant's estimate where that knob
prices it; doubled NT, the NT overcall, and hands with a stopper are untouched.
On: `(2♥) 2NT -` bids `3NT` with `A93.82.KJ98.Q754`, passes
`A93.82.J987.Q754` (7 HCP); `(2♥) 2NT (X)` passes; `1♦ (2♥) 2NT -` bids `3NT`
with opener's `A93.82.AKJ98.Q75` (14 HCP facing shown 11; passed off). Test:
`partner_notrump_stops_their_suit_for_the_game_raise`. Caveat: count rests on
partner's shown floor; floor-made natural NT reads 11 or 12 (`1♦ (2♥) 2NT`: 11;
`1♣ (1♥) 2♦ - 2NT`: 12), responder's `1NT` over an overcall reads 6, so it
fires less often than the trace over `1NT` (if A/B loses, the shown floor of a
floor-made NT is first suspect). Ship rule (§4 row 1; net never runs ladder
rules): ladder-arm A/B, `smoke-default` identity of `american()` as guard.

**The A/B.** `scripts/ab-partner-notrump-stops.sh`, queued 2026-12-08 as
`partner-notrump-stops`: ladder (`--our-floor american-instinct`) vs BBA,
1,638,400 boards/arm/cell (twice usual: ~1 board in 700), four vul cells, one
fresh seed, arms `base`/`trust`, in `ab-results/partner-notrump-stops`. No
prediction: the trace sees only boards the net chose to raise. Pre-registered
in header: `trust` winning plain 4/4 is proposed as default; a PD loss vs BBA
is recorded, not a veto; plain non-inferior without 4/4 stays off (recorded
wash); a plain loss in any cell stays off, worst boards traced.

**Measured (2026-12-09): `trust` wins plain 4/4 and PD 4/4; proposed as the
default.** Run pueue 31 (`partner-notrump-stops`,
`scripts/ab-partner-notrump-stops.sh`, snapshot `a35c2ba5`,
`SEED_BASE=1796757990343650051`) compared `base` and `trust` on the ladder
arm (`--our-floor american-instinct`) against BBA over 1,638,400 boards per
arm per vulnerability cell (none, ns, ew, both; we sit N/S, so ns and both
are vulnerable for us). Plain DD is the verdict scorer and PD (perfect
defense) is the guard, with delta = 0.002 IMPs/board. `trust` minus `base` in
IMPs/board (95% CI half-width):

| Arm | Cell | Plain (95% CI) | PD (95% CI) | Fired | Plain / PD verdict |
| --- | --- | --- | --- | --- | --- |
| `trust` | none | +0.0060 (0.0004) | +0.0053 (0.0004) | 2,869 | win / win |
| `trust` | ns | +0.0111 (0.0006) | +0.0094 (0.0007) | 3,308 | win / win |
| `trust` | ew | +0.0058 (0.0004) | +0.0054 (0.0004) | 2,821 | win / win |
| `trust` | both | +0.0111 (0.0006) | +0.0094 (0.0007) | 3,340 | win / win |

All eight are `win` (lower bound above 0); plain IMPs per fired board are
+3.45 (none), +5.48 (ns), +3.39 (ew), and +5.45 (both). Read-first check
passes on all 12,338 divergent boards (four cells pooled): every one parts at
our `3NT` over partner's live `1NT` or `2NT` after RHO's pass, where `base`
passes. Pooled over the four cells: +55,785 plain / +48,271 PD IMPs (+4.52 /
+3.91 per board).

Pooled `trust` minus `base` breakdowns on the 12,338 boards (count, plain /
PD IMPs per board): partner's bid `2NT` 8,875 (+4.90 / +4.37), `1NT` 3,463
(+3.56 / +2.74); who opened: we 8,198 (+4.52 / +3.92), they 4,140 (+4.52 /
+3.89), split as `2NT` we opened 5,656 (+4.93 / +4.43), `2NT` they opened
3,219 (+4.83 / +4.26), `1NT` we opened 2,542 (+3.61 / +2.79), `1NT` they
opened 921 (+3.44 / +2.60); our vulnerability: not vulnerable (none + ew)
5,690 (+3.42 / +3.08), vulnerable (ns + both) 6,648 (+5.47 / +4.63); our HCP:
under 8 221 (+2.61 / +1.53), 8-9 1,912 (+4.09 / +3.31), 10-11 1,965 (+5.14 /
+4.49), 12-13 2,824 (+3.94 / +3.23), 14-15 2,491 (+5.11 / +4.68), 16-17 1,600
(+4.11 / +3.53), 18-19 1,124 (+4.97 / +4.56), 20+ 201 (+6.31 / +6.08); no
band is negative.

True combined HCP over partner's `2NT`: under 22 3 boards, 22-23 416 (+2.03 /
+0.71), 24-25 3,648 (+3.44 / +2.64), 26-27 3,487 (+5.86 / +5.55), 28+ 1,321
(+7.27 / +7.19). True combined HCP over partner's `1NT`: under 22 6 (-6.33 /
-10.33), 22-23 467 (-0.98 / -2.92), 24-25 1,317 (+2.35 / +1.33), 26-27 1,252
(+5.47 / +5.08), 28+ 421 (+6.88 / +6.66); the 473 `1NT` boards under 24
combined are the only negative class, totaling -496 plain / -1,424 PD IMPs.
Partner's true HCP when his bid was `1NT`: under 6 18 (-2.67 / -4.44), 6-7
841 (+1.61 / +0.55), 8-9 1,142 (+4.39 / +3.85), 10-11 269 (+5.83 / +5.68),
12-13 692 (+3.13 / +2.15), 14-15 327 (+4.49 / +3.51), 16-17 114 (+6.36 /
+4.92), 18+ 60 (+1.62 / -0.17). The shown floor (from the reading) was not
recomputed for this read; the true-HCP tables above stand in for it. The
pre-registered suspect (the shown floor of a floor-made notrump overstating
the hand) shows only in the `1NT` under-24 class, and it is too small to turn
any cell.

Partner in fact stops every suit they bid (A, Kx, Qxx, or Jxxx) on 12,244
boards (+4.54 / +3.94) and does not on 94 (+2.15 / +0.89); our own hand holds
no such stopper on any of the 12,338 (by construction: with one, `base` bids
`3NT` too). Largest auctions (leading passes stripped): `(2♠) 2NT -` 949
(+4.94 / +4.51), `(2♥) 2NT -` 941 (+5.45 / +4.98), `(2♦) 2NT -` 822 (+5.07 /
+4.61), `1♣ (1♦) 2NT -` 618 (+4.28 / +3.54), `1♦ (1♠) 2NT -` 459 (+4.51 /
+3.96), and `(1♠) X - 1NT -` 265 (+1.66 / +0.98), the thinnest large auction.
Worst boards are the advance `1NT` of our takeout double raised to `3NT` when
the doubler had a suit contract (`(1♠) X - 1NT - 3NT` against a `base`
auction reaching `4♥` or `6♥`), 11 to 14 IMPs each; isolated, the class as a
whole is positive.

Status: default remains off. Under the pre-registered rule (first branch),
`trust` winning plain in all four cells proposes
`decision.instinct.partner_notrump_stops` (`--ns-partner-notrump-stops`) to
jdh8 as the default. The flip is jdh8's decision and owes
`scripts/smoke-identity.sh`, which is a real gate rather than a formality:
a sibling flip on 2026-12-09 (`three_level_fit`, pueue 32) showed the ladder
floors `american()` in some seats, so if the identity moves, the flip owes an `american()` A/B pair
first. Lead (authored 2026-12-11, "Five queued leads"): a true-count check
on the `1NT` raise (the under-24 combined class). Read 2026-12-11: refuted, a
shown count of 26 or 27 loses in every cell.

**Flipped (2026-12-10, jdh8).** Pueue 43 `smoke-partner-nt`
(`scripts/smoke-identity.sh`, 400,000 boards, seed 1, control e9c57310) is
IDENTICAL on `american()`, clearing jdh8's 2026-12-09 decision to flip
`decision.instinct.partner_notrump_stops` to on. The ladder's `3NT` game
raise now treats opponents' suits as stopped when partner's live natural
notrump bid was made over them. Ladder evidence is pueue 31
(`scripts/ab-partner-notrump-stops.sh`, a35c2ba5,
`SEED_BASE=1796757990343650051`, ladder vs BBA, 1,638,400 boards/arm/cell):
`trust` minus `base` won plain 4/4 (+0.0060 / +0.0111 / +0.0058 / +0.0111,
none / ns / ew / both) and PD 4/4 (+0.0053 / +0.0094 / +0.0054 / +0.0094)
across 12,338 boards. The CLI flag becomes `--ns-no-partner-notrump-stops`,
which turns it back off, and the runner's `base` arm is spelled with it.


### Five queued leads: authored (2026-12-11)

The five leads the sections above left unqueued are now knobs of
`InstinctProfile` (`decision.instinct`), all default-off or default-unchanged,
so the ladder and `american()` are byte-identical until one is flipped. Each
is a ladder rule (§4, first row). The runners are ladder vs BBA
(`--our-floor american-instinct`), plain DD the verdict and PD the guard,
δ = 0.002 IMPs/board, one fresh seed each, with the decision rule
pre-registered in the runner's header. No number is read yet.

| Knob | `bba-gen` flag | What it does | Evidence | Runner, arms |
| --- | --- | --- | --- | --- |
| `three_level_double_minor_support` (`None`) | `--ns-three-level-double-minor-support` | `Some(n)`: no generic takeout double of their three-level bid with `n` cards in a minor partner bid (reading: natural) | pueue 37: 3,316 such doubles of 3,276,800, all 15+ HCP, −5,847 plain IMPs (−1.76 / −5.06 a board) | `ab-three-level-double-shape.sh`: `m3` |
| `three_level_double_shortness` (`None`) | `--ns-three-level-double-shortness` | `Some(n)`: no generic takeout double of their three-level suit bid with more than `n` cards in it | pueue 28: 15,070 doubles on 16+ HCP with a doubleton or longer, −11,670 plain IMPs | same runner: `s2`, `s1` |
| `game_level_fit_over_five` (on) | `--ns-no-game-level-fit-over-five` | off: `game_level_fit` answers their `4♥` and `4♠` only | pueue 35: 755 boards at ns over their five-level bid, −827 plain / −2,058 PD IMPs | `ab-game-level-fit-five.sh`: `cut` |
| `three_level_fit_not_vulnerable` (`None`) | `--ns-three-level-fit-not-vulnerable` | `Some(n)`: the `three_level_fit` threshold while we are not vulnerable | pueue 29: the ninth trump on top of ten, +0.0100 (none) / +0.0077 (ew) plain, a loss at ns and both | `ab-three-level-fit-split.sh`: `t10`, `split` |
| `trusted_one_notrump_count` (`None`) | `--ns-trusted-one-notrump-count` | `Some(n)`: `partner_notrump_stops` trusts a live `1NT` only when our HCP plus partner's shown floor reach `n` | pueue 31: 473 trusted `1NT` raises under 24 true combined HCP of 6,553,600 boards, −496 plain / −1,424 PD IMPs | `ab-trusted-notrump-count.sh`: `c26`, `c27` |

Scope. The minor-support bar is scoped to their three-level bid, where the
evidence is, and it counts our own minor that partner raised
(`1♦ (1♠) 2♦ (3♠)`), since the trace's raises included those. The two double
gates overlap and share one `base` arm; each is read against `base` and they
are not summed. The shortness gate binds the 17-point double (the shape
double is already short) and is silent over their `3NT`. The fit split runs
the cells none and ew only: at ns and both `split` is `t10` by construction,
and pueue 29 stands there. `three_level_fit` itself is held at `None` by its
`american()` pair, so a ladder win for the split flips nothing alone and
owes the split on `american()`. The notrump count is worth about +0.0001
plain IMPs/board if only the negative class goes, and it counts the shown
floor where the trace counted true HCP; a recorded wash is the expected
read. The double-shape and fit-split runs are 819,200 boards per arm per
cell, the other two 1,638,400.

Status: queued 2026-12-11 behind `anchor-f5237c0c` as
`three-level-double-shape`, `game-level-fit-five`, `three-level-fit-split`,
and `trusted-notrump-count`. All four are read (below).

**Measured (2026-12-11), the two double-shape gates: `m3` and `s2` win 4/4 on
plain and PD; `s1` wins 3/4 on plain (`non-inferior` at none) and splits on
vulnerability.** `scripts/ab-three-level-double-shape.sh` (pueue task
`three-level-double-shape`, worktree snapshot `9d51c7a6`, later committed as
`6a2132b4`, `SEED_BASE=1796921681949242298`, results
`ab-results/three-level-double-shape`) ran ladder
(`--our-floor american-instinct`) vs BBA over 819,200 boards/arm/cell across
the four cells (delta 0.002) with arms `base` (HCP floor 15, no shape gate),
`m3` (`three_level_double_minor_support = Some(3)`: pass instead of the
generic takeout double of their three-level bid with three or more cards in a
minor partner bid), `s2` (`three_level_double_shortness = Some(2)`: pass with
three or more cards in their suit), and `s1` (`Some(1)`: pass with a
doubleton too). Every divergent board (4,565 for `m3`, 9,203 for `s2`, 21,786
for `s1`, pooled over the four cells) parts at `base`'s double of their live
three-level bid where the arm passes; none parts elsewhere.

Per-cell deltas vs `base` in IMPs/board (95% CI), plus `s1 - s2` (the
doubleton alone: 12,706 boards, all with exactly two cards in their suit):

| Arm | Cell | Plain (95% CI) | PD (95% CI) | Fired |
| --- | --- | --- | --- | ---: |
| `m3` | none | +0.0008 ±0.0005 | +0.0096 ±0.0008 | 1,370 |
| `m3` | ns | +0.0028 ±0.0006 | +0.0083 ±0.0008 | 956 |
| `m3` | ew | +0.0021 ±0.0005 | +0.0113 ±0.0009 | 1,316 |
| `m3` | both | +0.0032 ±0.0006 | +0.0089 ±0.0008 | 923 |
| `s2` | none | +0.0022 ±0.0007 | +0.0195 ±0.0012 | 2,814 |
| `s2` | ns | +0.0044 ±0.0008 | +0.0142 ±0.0011 | 1,743 |
| `s2` | ew | +0.0061 ±0.0008 | +0.0233 ±0.0013 | 2,844 |
| `s2` | both | +0.0065 ±0.0008 | +0.0170 ±0.0012 | 1,802 |
| `s1` | none | +0.0005 ±0.0011 | +0.0390 ±0.0017 | 6,594 |
| `s1` | ns | +0.0078 ±0.0012 | +0.0308 ±0.0017 | 4,186 |
| `s1` | ew | +0.0072 ±0.0012 | +0.0454 ±0.0019 | 6,665 |
| `s1` | both | +0.0120 ±0.0012 | +0.0369 ±0.0018 | 4,341 |
| `s1 - s2` | none | -0.0018 ±0.0008 | +0.0195 | 3,815 |
| `s1 - s2` | ns | +0.0035 ±0.0009 | +0.0166 | 2,466 |
| `s1 - s2` | ew | +0.0012 ±0.0009 | +0.0221 | 3,860 |
| `s1 - s2` | both | +0.0055 ±0.0010 | +0.0199 | 2,565 |

Verdicts: `m3` and `s2` win 4/4 on plain and 4/4 on PD; `s1` is
`non-inferior` on plain at none (not a win) and wins at ns, ew, and both,
with PD win 4/4; `s1 - s2` is a plain `loss` at none and wins 4/4 on PD. PD
wins everywhere, leaving no PD loss to record.

Pre-registered rule applied: `m3` wins plain in all four cells and beats its
prediction of about +0.0018 plain IMPs/board (pooled +0.0022), so `Some(3)`
is proposed to jdh8 as the default. For shortness, the rule proposes the
tighter arm that wins plain 4/4 and is not beaten on plain by the other in
any cell beyond delta: `s1` fails 4/4 (none is only `non-inferior`), so it
stays off; `s2` wins 4/4, but `s1` beats it beyond delta at ns (+0.0035) and
both (+0.0055), so by the letter of the rule neither arm is proposed
outright. Reading the numbers, `Some(2)` is safe in every cell and a strict
improvement on `base`, while the doubleton pass is a vulnerability question
(it wins when we are vulnerable, loses at none, and is small at ew). Agent
recommendation: flip `Some(2)` now and treat the doubleton as a separate
vulnerable-only lead, which needs a new knob and its own fresh-seed A/B
because the vulnerability split is post hoc on this seed.

Class breakdown, pooled over the four cells (positive = the pass gains;
per-board values are plain or plain / PD):

- `m3` (4,565 boards, +7,288 plain IMPs, +1.60 / +6.83 a board): by HCP, 15
  is the only losing strength (768 boards, -0.20 / +4.22), while 16 is +1.42,
  17 +2.27, 18 +2.19, 19 +2.16, and 20+ +1.09 plain. By length in partner's
  minor: three 1,599 boards (+2.00), four 1,599 (+1.85), five 1,002 (+0.98),
  six 327 (+0.68), and seven or more 38 boards, negative (-71 plain IMPs). By
  who has acted: the doubler's first action facing partner's minor bid loses
  on plain (404 boards, -2.04 / +2.77, -823 plain IMPs), while after the
  doubler has already acted it gains +1.95 / +7.23 over 4,161 boards;
  exempting the doubler's first action would return about 823 plain IMPs over
  3,276,800 boards (+0.00025 a board), a small lead not authored. By their
  bid: `3♠` 2,233 boards (+2.50), `3♥` 1,767 (+1.07), `3♦` 510 (-0.35), `3♣`
  55 (-0.20) plain. By whose minor: partner bid it first 3,158 boards (+1.94
  / +7.46); doubler bid it first and partner raised 1,407 boards (+0.83 /
  +5.43). By length in their suit: positive at every length from void to five
  (singleton +1.48, doubleton +1.64, three +1.48, four +3.02 plain). By
  vulnerability: none +0.48, ew +1.33, ns +2.37, both +2.85 plain a board.
- `s2` (9,203 boards, +15,704 plain IMPs, +1.71 / +6.59 a board): positive in
  every class, covering every HCP 15 to 20+ (+0.87 to +2.19 plain), every
  length (three 7,427 boards +1.37, four 1,350 +2.94, five 314 +4.29), all
  four opponent suits (`3♠` +2.38, `3♣` +1.65, `3♥` +1.62, `3♦` +1.04), every
  acted class (weakest: second action with partner silent, 1,699 boards
  +0.86), and every cell (none +0.65, ew +1.75, ns +2.05, both +2.96).
- Doubleton (`s1 - s2`, 12,706 boards, +6,861 plain IMPs, +0.54 / +5.04 a
  board): by cell, none -0.38, ew +0.25, ns +1.15, both +1.76 plain a board.
  Losing classes on plain: doubler's first action with partner silent (2,908
  boards, -0.93), 20+ HCP (1,206 boards, -0.97), their `3♣` (2,004 boards,
  -0.38), and their `3♦` (2,899 boards, -0.45). Winning classes on plain:
  after doubler has acted and partner has bid (6,306 boards, +1.41), their
  `3♠` (3,798 boards, +1.66), and their `3♥` (4,005 boards, +0.65).

Overlap and proposal: `m3` and `s2` share 1,174 divergent boards (363 / 228 /
361 / 222 by cell: none / ns / ew / both), with the same auction on all but
2. Counting the union of their divergent boards once gives 12,594 boards for
+0.0026 / +0.0065 / +0.0074 / +0.0089 plain and +0.0262 / +0.0205 / +0.0311 /
+0.0236 PD IMPs/board (none / ns / ew / both); this is arithmetic on the two
measured arms, not a measured combined arm. Proposed to jdh8: flip
`three_level_double_minor_support` to `Some(3)` (per rule) and
`three_level_double_shortness` to `Some(2)` (agent recommendation), leaving
`Some(1)` off and deferring the vulnerable-only doubleton to a new knob and
fresh-seed A/B. Nothing is flipped; both flips are jdh8's decision. Each flip
owes `scripts/smoke-identity.sh <control> <out> 400000 default` (the guard
that `american()` does not move); no follow-up A/B was queued.

**Flipped (2026-12-11, jdh8).**
`decision.instinct.three_level_double_minor_support` now defaults to `Some(3)`
and `decision.instinct.three_level_double_shortness` now defaults to `Some(2)`
(both were `None` on `InstinctProfile`). In `bba-gen`,
`--ns-three-level-double-minor-support CARDS` and
`--ns-three-level-double-shortness CARDS` now override only when given
(before, an absent flag wrote `None` over the crate default); `14` cards of
support and `13` of their suit never bar, and
`scripts/ab-three-level-double-shape.sh` now spells both flags out on its
arms (`base` is `14` and `13`) so reruns measure the same pairs. In pueue
`three-level-double-shape` (tree `9d51c7a6`, ladder vs BBA, 819,200
boards/arm/cell, read 2026-12-11, commit `0b881ae2`; arm minus base, none /
ns / ew / both), `m3` won 4/4 on plain (+0.0008 / +0.0028 / +0.0021 /
+0.0032, 4,565 fired) and PD (+0.0096 / +0.0083 / +0.0113 / +0.0089),
matching the pre-registered rule's proposal; `s2` won 4/4 on plain (+0.0022 /
+0.0044 / +0.0061 / +0.0065, 9,203 fired) and PD (+0.0195 / +0.0142 /
+0.0233 / +0.0170) and every class, flipped by jdh8's call because by the
rule's letter neither shortness arm was proposed (`s1`, `Some(1)`, beats `s2`
beyond delta at ns and both, yet is only non-inferior on plain at none at
+0.0005 ±0.0011 and stays off). The two gates were measured separately, never
as one arm: they share 1,174 divergent boards, and the arithmetic union is
+0.0026 / +0.0065 / +0.0074 / +0.0089 plain IMPs/board (a recorded gap, not a
measurement). Open lead, not authored: the doubleton pass (`Some(1)`) pays
only when we are vulnerable (`s1` minus `s2` plain -0.0018 / +0.0035 /
+0.0012 / +0.0055), which would need a vulnerability-split knob and a
fresh-seed A/B. Both are ladder rules with no web toggle:
`american_instinct()` moves by design. `american()` moves too:
`smoke-double-shape` (`scripts/smoke-identity.sh` with
`0b881ae2 ab-results/smoke-double-shape 400000 default`, candidate
`5b1c6f39`, read 2026-12-12) is `MOVED default`, 244 of 400,000 auctions.
All 244 are one call: the notrump opener's takeout double of their
three-level overcall after responder has acted, which becomes a pass (243
after our `1NT`, one after `2NT`). By their bid: `3♣` 172, `3♦` 44, `3♥` 19,
`3♠` 9; 150 are `1NT (2♣) 2♦ (3♣)` and `1NT (2♣) 2♥ (3♣)`, their raised
overcall. The smoke run cannot say which of the two gates bars it. So the
flip owes its pair on `american()`: queued as
`three-level-double-shape-american`
(`scripts/ab-default-flip-american.sh` with
`--ns-three-level-double-minor-support 14 --ns-three-level-double-shortness
13`, the old defaults as the `flip` arm, so the flip made here is read as
`base - flip`).

**Read on `american()` (2026-12-12): the flip holds.** Pueue task
`three-level-double-shape-american` (`scripts/ab-default-flip-american.sh`,
commit `2c757fe2`, `SEED_BASE=1797022623115334032`,
`ab-results/three-level-double-shape-american`) ran `american()` vs BBA over
1,638,400 boards per arm per vulnerability cell with
`--ns-three-level-double-minor-support 14
--ns-three-level-double-shortness 13` (old defaults) as `flip`; positive base
minus flip favors the new defaults. Across none/ns/ew/both, 494 boards fired
(148/95/153/98): +260/+454/+203/+478 plain DD IMPs (+0.000159 ±0.000092,
+0.000277 ±0.000089, +0.000124 ±0.000113, +0.000292 ±0.000101 IMPs/board,
95%; +1.76/+4.78/+1.33/+4.88 per fired board, larger when we are vulnerable)
and +863/+868/+796/+874 perfect-defense (PD) IMPs (+0.000527 ±0.000136,
+0.000530 ±0.000131, +0.000486 ±0.000154, +0.000533 ±0.000140). Under the
pre-registered rule (delta 0.002 IMPs/board, plain DD verdict, PD guard), all
four cells win plain and PD, none void; nothing to revert. All 494 part at
opener passing instead of a takeout double of a three-level overcall after
responder acted: 490 after `1NT`, 4 after `2♣` (`2♣ - 2♦ (3♣)`, -2 plain IMPs
each). Every doubler held 3+ cards in their suit (3/4/5 on 438/48/8 boards;
plain/PD +2.67/+6.69, +3.90/+8.40, +5.00/+8.25), so only the shortness gate
fired (transfers leave no natural minor). Gains hold across bids (`3♣` 216,
+1.61/+6.46; `3♦` 174, +3.63/+7.32; `3♥` 54, +3.57/+6.44; `3♠` 50,
+4.46/+7.68) and top prefixes (`1NT - 2♦ (3♣)` 115, +1.57; `1NT - 2♥ (3♦)`
100, +5.10; `1NT - 2♥ (3♣)` 84, +1.54; `1NT - 2♦ (3♦)` 57, +0.49 plain).

**Measured (2026-12-11), the five-level cut: `cut` loses plain in three of
four vulnerability cells, so `game_level_fit_over_five` stays on and no
default changes.**

Run via `scripts/ab-game-level-fit-five.sh` (pueue task
`game-level-fit-five`, worktree snapshot `69da3b7b`, the tree of `6a2132b4`,
`SEED_BASE=1796937954711853214`, results `ab-results/game-level-fit-five`).
Ladder (`--our-floor american-instinct`) vs BBA, 1,638,400 boards/arm/cell,
four vulnerability cells, delta 0.002 IMPs/board. Arm `base` is the default
(`game_level_fit` 10 answers their `4♥`, `4♠`, and any five-level suit bid);
arm `cut` uses `--ns-no-game-level-fit-over-five` (`game_level_fit_over_five`
off: their `4♥` and `4♠` only). Sanity: all 4,907 divergent boards (pooled
over four cells) part at `base`'s five-level suit bid over their live,
undoubled five-level suit bid where `cut` passes; none parts elsewhere.
Per-cell `cut - base` in IMPs/board (95% CI), reader verdicts, and fired
counts:

| Cell | Plain IMPs/board (95% CI) | PD IMPs/board (95% CI) | Fired |
| --- | --- | --- | ---: |
| none | -0.0010 ±0.0003 (loss) | +0.0004 ±0.0003 (win) | 1,317 |
| ns | +0.0008 ±0.0003 (win) | +0.0016 ±0.0003 (win) | 933 |
| ew | -0.0025 ±0.0004 (loss) | -0.0002 ±0.0004 (non-inferior) | 1,471 |
| both | -0.0006 ±0.0004 (loss) | +0.0007 ±0.0004 (win) | 1,186 |

By the pre-registered rule, `cut` loses plain in three cells (second branch),
so `game_level_fit_over_five` stays on; nothing is proposed and no default
changes. Only the ew loss exceeds delta at its lower bound (-0.0029). One
clause of the rule was wrong and is flagged: it stated that after a plain
loss, "the loss at ns in pueue 35 is then one seed's". It is not: the ns
result replicated on this fresh seed (in pueue 35, the five-level bids at ns
were 755 boards for -827 plain / -2,058 PD IMPs; here cutting them at ns
gains +1,288 plain / +2,615 PD IMPs over 933 boards, +1.38 / +2.80 a board).
The five-level bid therefore loses at unfavourable vulnerability only (we
vulnerable, they not) and gains in the other three cells; at both vulnerable
`cut` still loses (-0.77 plain a board), so it is not simply "when we are
vulnerable". Open lead, not authored: an unfavourable-only cut is worth
about +0.0008 plain IMPs/board in one cell of four (about +0.0002 averaged),
under delta, and would need a vulnerability-split knob and its own run;
recommendation: not worth a knob. PD favours `cut` in three cells, meaning
the five-level bid would lose to perfect doubling, but against BBA the real
doubles are already in plain, so PD is recorded and is not a veto
(`docs/measurement.md`). DD caveat: the bid is part push, which double dummy
cannot price. Pooled over four cells, the 4,907 divergent boards total
-5,366 plain / +4,113 PD IMPs (-1.09 / +0.84 a board; positive means the
pass in `cut` gains, per-board values are plain / PD):

- By cell: none -1.28 / +0.52; ns +1.38 / +2.80; ew -2.75 / -0.27; both
  -0.77 / +1.01.
- By their bid: `5♣` 1,791 boards (-1.08 / +0.87), `5♦` 1,768 (-1.01 / +0.87),
  `5♥` 1,348 (-1.22 / +0.76). No bid of theirs favours `cut` on plain.
- By our suit: a major 4,663 boards (-1.08 / +0.88), of which `5♠` 3,183
  (-0.96 / +1.01) and `5♥` 1,480 (-1.34 / +0.61); a minor (`5♦` over their
  `5♣`) 244 boards (-1.31 / +0.06).
- By true combined trumps (counted from the deal, not the shown count the rule
  uses): eleven 4,070 boards (-0.56 / +1.44), twelve 791 (-3.53 / -2.02),
  thirteen 39 (-7.33 / -4.62), ten or fewer 7 boards. The pass costs more with
  each extra trump.
- By seat: directly over their bid 2,022 boards (-1.14 / +0.52); in the
  pass-out seat 2,885 (-1.06 / +1.06).
- By who buys the contract in `base`: we play five doubled 3,112 boards
  (+0.42 / +1.87: the only large class where passing gains on plain); we play
  five undoubled 1,164 (-4.52 / +0.42: most of the loss, -5,267 plain IMPs);
  they bid on to six 549 (-2.08 / -3.85: pushing them a level gains for the
  bid even at PD); the remaining 82 boards are scattered (they play five 23,
  they play seven 12, we play six or seven 47).
- By vulnerability and buyer: at ns, where we buy in `base`, 865 boards are
  +1.44 / +3.04 for the pass; at ew, 1,256 boards are -2.79 / +0.47.
- By the bidder's HCP (post hoc on this seed): with 1 to 5 HCP the pass gains
  (804 boards, +1,067 plain IMPs, +1.33 a board); with 6 or more it loses
  (4,085 boards, -6,323 plain IMPs, -1.55 a board), worst at 14+.

Status: default unchanged (`game_level_fit_over_five` on); the knob stays as
the opt-in cut. No follow-up queued.

**Measured (2026-12-11), the not-vulnerable fit split: `split` wins plain
against `t10` in both not-vulnerable cells, replicating pueue 29 on a fresh
seed and recording `three_level_fit = Some(10)` with
`three_level_fit_not_vulnerable = Some(9)` as the better ladder setting;
nothing flips yet pending the `american()` pair.**

Run `scripts/ab-three-level-fit-split.sh` (pueue task `three-level-fit-split`,
worktree snapshot `1d26c87e`, the tree of `6a2132b4`,
`SEED_BASE=1796950056062201549`, results `ab-results/three-level-fit-split`)
compared ladder (`--our-floor american-instinct`) against BBA at 819,200
boards/arm/cell with delta 0.002 IMPs/board. Only the none and ew cells were
run: we sit N/S, so at ns and both `split` is `t10` by construction and pueue
29 stands there. Arms: `base` (default, `three_level_fit` `None`: the
three-level raise asks ten points), `t10` (`--ns-three-level-fit 10`), and
`split` (`--ns-three-level-fit 10 --ns-three-level-fit-not-vulnerable 9`:
the fit bid on nine shown trumps while we are not vulnerable). Sanity: of the
21,385 `split - t10` divergent boards pooled over the two cells, 21,381 part
at `split`'s three-level suit bid where `t10` passes (20,849) or doubles
(532); the other 4 (two deals, each in both cells) part where the fit bid
replaces another bid of ours (`2♠`, `3♠`), +8 plain IMPs together. True
combined length in the suit (from the deal; the rule counts shown trumps) is
nine on 18,919 boards, ten on 2,260, and eleven or twelve on 202. Per-cell
results below are in IMPs/board (95% CI), with reader verdict in parentheses.

| Pair | Cell | Plain (95% CI) | PD (95% CI) | Fired |
| --- | --- | --- | --- | ---: |
| `split - t10` | none | +0.0105 ±0.0013 (win) | -0.0037 ±0.0015 (loss) | 10,693 |
| `split - t10` | ew | +0.0090 ±0.0015 (win) | -0.0053 ±0.0018 (loss) | 10,692 |
| `split - base` | none | +0.0146 ±0.0014 (win) | -0.0012 ±0.0016 (inconclusive) | 13,344 |
| `split - base` | ew | +0.0130 ±0.0017 (win) | -0.0029 ±0.0020 (loss) | 13,325 |
| `t10 - base` | none | +0.0041 ±0.0007 (win) | +0.0025 ±0.0007 (win) | 2,653 |
| `t10 - base` | ew | +0.0040 ±0.0008 (win) | +0.0025 ±0.0009 (win) | 2,635 |

By the pre-registered rule (first branch), `split` wins plain against `t10`
in both cells, so `three_level_fit = Some(10)` with
`three_level_fit_not_vulnerable = Some(9)` is recorded as the better ladder
setting. The pre-registered prediction from pueue 29's seed was about +0.009
plain / -0.007 PD; the fresh seed gives +0.0105 / +0.0090 plain and -0.0037 /
-0.0053 PD, so pueue 29's gain replicated. Nothing flips on this run:
`three_level_fit` itself is held at `None` by its `american()` pair
(non-inferior, no win), so the pair owed next is `split` on `american()`. The
PD loss against BBA is recorded, not a veto (the real doubles are already in
plain; `docs/measurement.md`). DD caveat: a three-level raise on trumps alone
is part obstruction, which double dummy cannot see, so plain if anything
understates it.

- Pooled `split - t10` (both cells): 21,381 boards, +16,015 plain / -7,419 PD
  IMPs (+0.75 / -0.35 a board). Positive means the nine-trump bid gains;
  per-board values below are plain / PD.
- By cell: none 10,691 boards (+0.81 / -0.28); ew 10,690 (+0.69 / -0.41).
- By what `t10` did instead: pass 20,849 boards (+0.79 / -0.33); double 532
  (-0.66 / -1.14), the one losing class of size: the fit bid replaces a
  double there.
- By who named the suit: partner 19,030 boards (+0.75 / -0.33); the bidder,
  re-raising his own suit, 1,885 (+0.84 / -0.40); nobody (a new suit) 466
  (+0.48 / -0.78).
- By seat: directly over their bid 14,062 boards (+0.78 / -0.27); in the
  pass-out seat 7,319 (+0.69 / -0.50).
- By their bid: `2♥` 2,919 boards (+1.13 / +0.22), `2♠` 4,845
  (+0.95 / -0.09), `2♦` 921 (+0.95 / +0.40), `3♣` 5,613 (+0.61 / -0.44),
  `3♦` 4,265 (+0.61 / -0.48), `3♥` 2,818 (+0.43 / -1.23). Positive on plain
  over every bid of theirs; the jump over a two-level bid is worth more than
  the three-over-three.
- By our bid: `3♦` 4,367 boards (+1.21 / +0.40), `3♣` 3,199 (+0.97 / +0.10),
  `3♥` 6,469 (+0.67 / -0.47), `3♠` 7,346 (+0.45 / -0.88). The minors win on
  PD too; the PD loss is in the majors.
- By the bidder's HCP: 0 to 4 is flat on plain (2,697 boards, -123 plain
  IMPs, -0.05 a board; PD -1.19 a board), 5 to 7 gains (9,504 boards, +5,573,
  +0.59), 8 to 9 gains most (8,343 boards, +10,599, +1.27, and positive on
  PD); 15 or more loses (649 boards, -0.36 / -1.21).
- By the bidder's own trumps: three 4,007 boards (+0.40 / -0.39), four 15,788
  (+0.81 / -0.32), five 1,188 (+0.98 / -0.69).
- By who buys the contract under `split`: they do on 11,436 boards (+0.67 /
  +1.32); we do on 9,945 (+0.84 / -2.26). When we buy: three undoubled 4,663
  boards (+1.27 / -2.12), three doubled 1,708 (+0.10 / -2.04), four undoubled
  2,572 (+1.28 / -2.76), four doubled 933 (-1.57 / -2.44). When they buy: at
  the three level 3,973 boards (+1.72 / +2.05), at four 5,512 (+0.27 /
  +0.91), at five 1,558 (+0.41 / +1.86), in a slam 348 (-3.40 plain a board,
  -1,183 plain IMPs). The whole PD loss is the contracts we buy; BBA doubles
  2,641 of the 9,945.

Open leads from the breakdown (post hoc on this seed, not authored): the 532
boards where the fit bid replaces `t10`'s double, the bidder with 0 to 4 HCP
(flat on plain, the bulk of the PD loss per board), and the bidder with 15 or
more. Status: nothing flips; `three_level_fit` stays `None` and
`three_level_fit_not_vulnerable` stays `None`. Owed next is the `split` pair
on `american()`, queued 2026-12-11 as `three-level-fit-split-american`
(`scripts/ab-default-flip-american.sh` with both flags, 1,638,400
boards/arm/cell).

**Measured (2026-12-12), the not-vulnerable fit split on `american()`:
non-inferior on plain in all four cells with no win 4/4 and no PD win, so
both knobs stay `None` and the split joins the flip ledger (§6).**

Run `scripts/ab-default-flip-american.sh` (pueue task
`three-level-fit-split-american`, tree `6a9f49c1`,
`SEED_BASE=1797000515839628704`, results
`ab-results/three-level-fit-split-american`): `american()` against BBA,
`flip` = `--ns-three-level-fit 10 --ns-three-level-fit-not-vulnerable 9`,
1,638,400 boards/arm/cell, delta 0.002 IMPs/board. `flip - base`, total IMPs
(IMPs/board ± 95%):

| Cell | Fired | Plain | PD |
| --- | ---: | --- | --- |
| none | 119 | +79 (+0.000048 ±0.000077) | +79 (+0.000048 ±0.000083) |
| ns | 10 | +25 (+0.000015 ±0.000025) | −3 (−0.000002 ±0.000023) |
| ew | 110 | +2 (+0.000001 ±0.000089) | −4 (−0.000002 ±0.000099) |
| both | 10 | +63 (+0.000038 ±0.000028) | +37 (+0.000023 ±0.000026) |

No cell is void. The reader calls plain a win at both and non-inferior in
the other three, and PD non-inferior in all four: the pre-registered
"anything else" branch. The split is a ladder win (above) that ships opt-in.
Where we are vulnerable the arm is `t10` again and fires on 10 boards, as
pueue 46 did on 12; the ninth trump adds about 105 boards a cell where we
are not.

All 249 divergent boards part at the knob's call, and all are the `1NT`
opener bidding three of responder's transfer suit over their overcall
(first seat on 247, second on 2). Pooled over none and ew (229 boards):

- Over their three-level bid, where `base` passes: 84 boards, +81 plain /
  −50 PD IMPs.
- Over their three-level bid, where `base` doubles: 67 boards, −86 / −41.
- Over their two-level bid, where `base` doubles: 66 boards, +80 / +165.
- Over their two-level bid, where `base` passes: 12 boards, +6 / +1.

As on the ladder arm, the fit bid loses where it replaces a double of their
three-level bid and gains elsewhere. A fifth of an IMP a board on 249
boards is too thin to read further. So the ladder floors `american()` here
only at the notrump opener's rebid over an overcall of a transfer, which is
also where the double-shape flip moved it (above).

Status: `three_level_fit` and `three_level_fit_not_vulnerable` stay `None`;
turning them on waits for the flip, or for jdh8.

**Measured (2026-12-11), the trusted `1NT` count: both raised thresholds lose
plain and PD in all four cells, so `trusted_one_notrump_count` stays `None`
and the pueue 31 lead is refuted in this form.**

`scripts/ab-trusted-notrump-count.sh` (pueue task `trusted-notrump-count`,
worktree snapshot `61175245`, the tree of `6a2132b4`,
`SEED_BASE=1796954963639705355`, results `ab-results/trusted-notrump-count`)
ran Ladder (`--our-floor american-instinct`) vs BBA, 1,638,400
boards/arm/cell, four cells, delta 0.002 IMPs/board. Arms: `base` (default
`trusted_one_notrump_count` `None`: `partner_notrump_stops` trusts partner's
live `1NT` when our HCP plus his shown floor reach 25), `c26`
(`--ns-trusted-one-notrump-count 26`), and `c27`
(`--ns-trusted-one-notrump-count 27`). Sanity: every divergent board (2,751
for `c26 - base`, 386 for `c27 - c26`, pooled over four cells; 3,137 for
`c27 - base`) parts at `base`'s `3NT` over partner's live `1NT` after RHO's
pass, where the arm passes instead (always a pass, never an invitation). None
parts elsewhere, and all are contested auctions. Table values are IMPs/board;
the reader's verdict is `loss` on plain and on PD in every row.

| Pair         | Cell | Plain (95% CI)  | PD (95% CI)     | Fired |
| ------------ | ---- | --------------- | --------------- | ----: |
| `c26 - base` | none | -0.0007 ±0.0002 | -0.0004 ±0.0002 |   542 |
| `c26 - base` | ns   | -0.0019 ±0.0003 | -0.0014 ±0.0003 |   851 |
| `c26 - base` | ew   | -0.0005 ±0.0002 | -0.0003 ±0.0002 |   527 |
| `c26 - base` | both | -0.0018 ±0.0003 | -0.0012 ±0.0003 |   831 |
| `c27 - base` | none | -0.0009 ±0.0002 | -0.0006 ±0.0002 |   635 |
| `c27 - base` | ns   | -0.0024 ±0.0003 | -0.0018 ±0.0004 |   954 |
| `c27 - base` | ew   | -0.0008 ±0.0002 | -0.0005 ±0.0002 |   619 |
| `c27 - base` | both | -0.0022 ±0.0003 | -0.0016 ±0.0004 |   929 |
| `c27 - c26`  | none | -0.0002 ±0.0001 | -0.0002 ±0.0001 |    93 |
| `c27 - c26`  | ns   | -0.0005 ±0.0001 | -0.0004 ±0.0001 |   103 |
| `c27 - c26`  | ew   | -0.0002 ±0.0001 | -0.0002 ±0.0001 |    92 |
| `c27 - c26`  | both | -0.0004 ±0.0001 | -0.0004 ±0.0001 |    98 |

By the pre-registered rule (third branch), both arms lose plain in all four
cells, so `trusted_one_notrump_count` stays `None`. The header expected a
recorded wash; it is a loss instead, and on PD too. `c27` exceeds delta at ns
and both (-0.0024, -0.0022), which owes a trace; the breakdown below is that
trace, and it finds no unauthored continuation or over-broad trigger beyond
the gate itself: the raises the count removes are good raises. The lead from
pueue 31 is closed as refuted in this form. Why it failed: the knob counts
our HCP plus partner's shown floor, whereas the trace in pueue 31 counted
true combined HCP. The raises at a shown count of exactly 25 (the
`c26 - base` boards) are 2,751 boards worth +8,097 plain / +5,380 PD IMPs to
the raise (+2.94 / +1.96 a board); at a shown count of exactly 26 (the
`c27 - c26` boards), 386 boards worth +2,144 / +2,007 (+5.55 / +5.20 a
board). The shown floor understates partner far more often than it overstates
him. Class breakdown of `c26 - base` (pooled over four cells, 2,751 boards,
-8,097 plain / -5,380 PD IMPs, -2.94 / -1.96 a board; positive = the arm's
pass gains; per-board values are plain / PD):

- By true combined HCP: under 24, 456 boards, +655 plain / +1,683 PD IMPs
  (+1.44 / +3.69 a board): the negative class of pueue 31 replicates (there
  473 boards of 6,553,600, here 456), and passing it does gain. Exactly 24:
  644 boards (-0.84 / +0.36). 25: 679 (-3.48 / -2.66). 26: 528 (-5.20 /
  -4.75). 27 or more: 444 boards, -3,094 plain IMPs (-6.97 a board). Only 17%
  of the boards at a shown count of 25 are truly under 24, and 1,651 of 2,751
  (60%) are truly 25 or more.
- By who opened: the `3NT` bidder (partner's `1NT` is a response over their
  overcall) 1,463 boards (-3.25 / -2.35); partner (his `1NT` rebid) 589
  (-1.59 / -0.32); they opened and partner overcalled `1NT` 699 boards
  (-3.45 / -2.50; RHO opened 647, LHO 52).
- By our vulnerability: none -2.05 / -1.29 (542 boards); ew -1.68 / -0.85
  (527); ns -3.72 / -2.62 (851); both -3.53 / -2.42 (831). Worse when we are
  vulnerable, as a missed game is.
- By where the arm ends: we play `1NT` on 2,272 boards (-3.57 / -2.72, -8,104
  plain IMPs, the whole loss); they buy the contract on 263 boards (+370
  plain IMPs together); we play something else on 216.
- `c27 - c26` (shown count exactly 26; 386 boards, -5.55 / -5.20 a board):
  every true count is 26 or more and every class loses; by cell none -3.74,
  ew -3.76, ns -7.21, both -7.21 plain a board.

Open lead (not authored, post hoc): the arithmetic runs the other way. If a
shown count of 25 is worth +2.94 plain a board and 26 is +5.55, a shown count
of 24 may still pay, which is a question about the `3NT` raise's own gate and
not this knob. Status: default unchanged (`trusted_one_notrump_count`
`None`); the knob stays as an opt-in. No follow-up queued.

### The ladder's high-level pass: traced and authored (2026-12-11)

**Scope and method.** Anchor snapshot `f5237c0c`
(`ab-results/anchor/2026-12-10-f5237c0c/`), 409,600 boards, vulnerabilities
none and both. `diff.floor.{none,both}.jsonl` is the net-minus-ladder diff at
one table, read with an ad hoc script. This is a trace, not a measurement:
boards where both floors pass are not in the diff. At this anchor the net
floor's paired worth is +0.237 plain / +0.203 PD IMPs/board over 88,958
divergent boards (was +0.289 plain / +0.297 PD at `a8db8257`); the full
fourth worklist is in §5, "The fourth worklist".

**The pair.** "Net doubles, ladder passes" is 9,607 boards,
+17,283 plain / -305 PD for the net: the largest single pair, untouched for
three anchors (8,919 boards, +16,312 plain / +57 PD at `9285a501`; 9,113,
+16,267 plain / +176 PD at `a8db8257`). The 2026-12-08 trace above set it
aside as "not worth copying, with no PD worth". That reading is reversed
here: PD already doubles every contract that fails, so a real double of a
failing contract earns nothing under PD and all of it under plain, and
against BBA plain is the verdict (`docs/measurement.md`).

By level of the bid doubled:

| Level | Boards | Plain | PD |
| ---: | ---: | ---: | ---: |
| 1 | 2,139 | +2,145 | +495 |
| 2 | 2,069 | +1,400 | -108 |
| 3 | 1,082 | +1,994 | -1,375 |
| 4 | 2,851 | +6,109 | +455 |
| 5 | 1,449 | +5,620 | +228 |
| 6 | 17 | +15 | 0 |

Their four- or five-level suit bid is 4,160 boards, +11,206 plain / +218 PD
(65% of the pair's plain worth). The net's double ends the auction on 3,433
of them (+10,347 plain; net wins 2,651, loses 778); the ladder's pass ends
the auction on 3,582.

| Cut of the 4,160 | Boards | Plain | Plain/board |
| --- | ---: | ---: | ---: |
| Our side had bid a game | 1,309 | +5,198 | +3.97 |
| Our side had bid below game | 1,933 | +4,481 | +2.32 |
| Our side had only passed or doubled | 918 | +1,527 | +1.66 |
| We opened | 2,343 | +7,021 | +3.00 |
| They opened | 1,817 | +4,185 | +2.30 |

By their bid (boards, plain): `4♠` 1,361 (+3,031), `4♥` 842 (+1,683),
`5♣` 577 (+2,489), `5♦` 523 (+2,124), `5♥` 317 (+981), `4♦` 329 (+470),
`4♣` 164 (+410).

**Why the ladder passes.** No ladder rule doubles above the three level. Both
takeout doubles are bounded by `their_live_bid_at_most(3)`, and the only
penalty doubles are the chases after our doubled `1NT`, the
unusual-versus-unusual chase, and the penalty latch. The net arm prices this
node with the competitive accountant (`competitive_gate`), which the ladder
does not run.

**The census.** The diff holds only the boards where the net doubles. To see
the whole population, every ladder-arm auction in the snapshot was read at
both tables (819,200 table-boards): the ladder passes out their undoubled
four- or five-level suit contract on 141,891 of them. The anchor's DD cache
has a table for 126,325 (89%; it holds only deals where our table and BBA's
reached different contracts, so the sample leans to swing boards). Each was
scored as if doubled and left in, against the other table. Doubling all of
them loses 269,581 IMPs; 36% go down.

By what our side had bid:

| Our prior bidding | Table-boards | Down | IMPs | IMPs/board |
| --- | ---: | ---: | ---: | ---: |
| A game | 10,580 | 72% | +26,824 | +2.54 |
| Below game | 69,776 | 37% | -150,151 | -2.15 |
| Nothing, or doubles only | 45,969 | 27% | -146,254 | -3.18 |

By true combined HCP (IMPs/board):

| True combined HCP | Over our game | We had bid below game |
| --- | ---: | ---: |
| 16-17 | -1.12 | -2.56 |
| 18-19 | +1.14 | -1.37 |
| 20-21 | +2.84 | -0.20 |
| 22-23 | +4.27 | +1.32 |
| 24-25 | +5.11 | +2.72 |

So the double pays from 18 true combined HCP when they bid over our game and
from 22 where we had bid below game.

**Authored (default off).** Two `Option<u8>` knobs on `InstinctProfile`
(`decision.instinct`), both defaulting to `None`, so the ladder and
`american()` are byte-identical until one is set:

- `high_level_double = Some(n)`: double their live undoubled suit bid at the
  four or five level when our HCP plus the HCP floor partner has shown (from
  `Inferences`; the shown floor when no HCP floor was read) reach `n`.
- `double_over_our_game = Some(n)`: the same double with its own count when
  our side's last bid was a game (`3NT`, four of a major, five of a minor);
  the lower of the counts that apply decides.

Never over their notrump, never from the six level. Rule weight is 85, below
the raise ladder (120) and the known fit `game_level_fit` (125), which still
bid on. Partner leaves it in, because the advance of a double stops at the
three level. The count is HCP, not support points, since ruffs in our suit
are not defensive tricks. The rule is an opaque predicate, so the double
reads as nothing: it names no suit and needs no alert. CLI:
`bba-gen --ns-high-level-double HCP` and `--ns-double-over-our-game HCP`; no
web toggle. A ladder rule the net arm never runs (§4, first row). Tests:
`high_level_double_doubles_their_game_on_the_combined_count` and
`high_level_double_is_inert_under_the_net_floor`.

Examples: `1♠ (4♥)` with `Q3.K94.AJ84.KT53` (13 HCP facing an opening whose
shown floor is 9) doubles at `high_level_double = Some(22)` and passes at
`Some(23)`. `1NT - 3NT (4♠)` with `K3.AQ94.KJ84.Q53` (15 facing a shown 9)
doubles at `double_over_our_game = Some(24)` and passes at `Some(25)`.
`1♠ (3♥) 3♠ (4♥)` with `AQJT842.4.984.K9` still bids `4♠`.

**The replay.** All 126,325 census positions were replayed through the rule
in both seats (a throwaway example on a debug build) to find the count at
which each seat doubles; a board fires at `n` when either seat's count
reaches `n`. Fired boards are scored as in the census.

| Class | n | Fired table-boards | Share down | IMPs | IMPs per fired board |
| --- | ---: | ---: | ---: | ---: | ---: |
| over our game | 12 | 9,965 | 74% | +27,991 | +2.81 |
| over our game | 13 | 9,568 | 76% | +28,267 | +2.95 |
| over our game | 14 | 8,968 | 77% | +28,250 | +3.15 |
| over our game | 16 | 7,385 | 81% | +26,114 | +3.54 |
| over our game | 18 | 5,345 | 84% | +21,156 | +3.96 |
| otherwise | 17 | 15,626 | 59% | +6,887 | +0.44 |
| otherwise | 18 | 10,772 | 63% | +10,283 | +0.95 |
| otherwise | 19 | 7,113 | 68% | +11,163 | +1.57 |
| otherwise | 20 | 4,862 | 72% | +10,271 | +2.11 |
| otherwise | 22 | 2,259 | 78% | +6,487 | +2.87 |

At exactly one count, IMPs per board: over our game 12: -0.70, 13: +0.03,
14: +1.14, 15: +1.52; otherwise 17: -0.70, 18: -0.24, 19: +0.40, 20: +1.36.
The break-even counts are 14 and 19. The shown floor sits under the hand:
true combined HCP averages 18.5 at a count of 14 over our game and 21.4 at a
count of 19 otherwise (an opening shows a floor of 9), which is how these
counts meet the census's 18 and 22.

At 14 and 19 together: 16,081 table-boards of 819,200 (2.0%), +39,413 IMPs,
which would be +0.096 IMPs/board if every double stood. By their bid, IMPs
per fired board: `4♠` +1.97 (6,528), `4♥` +1.62 (2,527), `4♦` +1.23 (759),
`4♣` +0.70 (703), `5♣` +4.16 (1,788), `5♦` +4.09 (2,088), `5♥` +3.15 (1,507),
`5♠` +1.88 (181). By vulnerability: none +2.28 (8,918), both +2.66 (7,163).
Limits: the replay scores the double as final (they neither run nor
redouble); it is double dummy; it covers the 89% with a cached table; and
the counts were sized on the same boards they are scored on. It sizes the
arms. It is not a verdict.

**Runner.** `scripts/ab-high-level-double.sh`: ladder vs BBA
(`--our-floor american-instinct`), four cells, 819,200 boards per arm per
cell, one fresh seed, arms `base`, `g14` (`double_over_our_game = Some(14)`),
`h19` (`high_level_double = Some(19)`) and `g14h19` (both). Plain DD is the
verdict and PD the guard, delta = 0.002 IMPs/board; the decision rule is
pre-registered in the runner's header. A plain win with a PD wash is the
expected shape here and is not a doubling artifact.

**Not authored.** The low-level remainder of the pair: 5,067 boards at levels
one to three, +5,319 plain / -1,108 PD, diffuse. Its largest slice is the
balancing double after they opened and both of us passed (1,627 boards,
+2,046 plain / +614 PD), most of it a 9 to 11 HCP doubler at the one level
(1,047 boards, +1,130 plain); the ladder's shape takeout double asks 12 HCP.
That is a candidate next lead. Doubles of their notrump bids are 380
boards, +758 plain / +585 PD. A trump-stack double regardless of count was
not pursued (five or more trumps: 2,378 census table-boards, +1,858 IMPs).

**Measured (2026-12-12): all three arms win plain in all four cells, and
`g14h19` (`double_over_our_game = Some(14)`, `high_level_double = Some(19)`)
is the arm proposed as the ladder default. Both knobs stay `None` until jdh8
flips.**

Run `scripts/ab-high-level-double.sh` (pueue task `high-level-double`,
worktree snapshot `5dc792ab`, the tree of `ef04c37a`,
`SEED_BASE=1796971912920845886`, results `ab-results/high-level-double`):
ladder (`--our-floor american-instinct`) against BBA, 819,200 boards per arm
per cell, delta 0.002 IMPs/board. Per-cell results are IMPs/board (95% CI),
reader verdict in parentheses.

| Pair | Cell | Plain (95% CI) | PD (95% CI) | Fired |
| --- | --- | --- | --- | ---: |
| `g14 - base` | none | +0.0319 ±0.0014 (win) | -0.0003 ±0.0003 (loss) | 9,936 |
| `g14 - base` | ns | +0.0028 ±0.0008 (win) | -0.0003 ±0.0002 (loss) | 4,483 |
| `g14 - base` | ew | +0.1004 ±0.0024 (win) | +0.0002 ±0.0004 (non-inferior) | 15,265 |
| `g14 - base` | both | +0.0362 ±0.0016 (win) | -0.0005 ±0.0003 (loss) | 8,645 |
| `h19 - base` | none | +0.0349 ±0.0016 (win) | -0.0010 ±0.0003 (loss) | 13,099 |
| `h19 - base` | ns | +0.0040 ±0.0011 (win) | -0.0005 ±0.0003 (loss) | 6,889 |
| `h19 - base` | ew | +0.0990 ±0.0025 (win) | -0.0012 ±0.0005 (loss) | 17,848 |
| `h19 - base` | both | +0.0327 ±0.0017 (win) | -0.0009 ±0.0004 (loss) | 10,169 |
| `g14h19 - base` | none | +0.0446 ±0.0018 (win) | -0.0012 ±0.0004 (loss) | 18,241 |
| `g14h19 - base` | ns | +0.0037 ±0.0013 (win) | -0.0006 ±0.0003 (loss) | 9,826 |
| `g14h19 - base` | ew | +0.1284 ±0.0029 (win) | -0.0013 ±0.0005 (loss) | 24,588 |
| `g14h19 - base` | both | +0.0462 ±0.0021 (win) | -0.0010 ±0.0004 (loss) | 14,989 |
| `g14h19 - g14` | none | +0.0127 ±0.0012 (win) | -0.0008 ±0.0003 (loss) | 8,388 |
| `g14h19 - g14` | ns | +0.0010 ±0.0010 (non-inferior) | -0.0003 ±0.0002 (loss) | 5,366 |
| `g14h19 - g14` | ew | +0.0281 ±0.0017 (win) | -0.0015 ±0.0004 (loss) | 9,449 |
| `g14h19 - g14` | both | +0.0099 ±0.0013 (win) | -0.0006 ±0.0003 (loss) | 6,409 |

By the pre-registered rule, an arm that wins plain 4/4 is proposed as the
default, and of several the widest whose step over the narrower one is no
plain loss in any cell. `g14h19` is the widest, and its step over `g14` wins
three cells and is non-inferior at ns. The PD figures are the expected wash,
a loss of at most 0.0015 a board: PD already doubles every failing contract,
so the real double earns nothing there and pays only when they make or run.
Against BBA a PD loss is recorded and is no veto (`docs/measurement.md`). The
replay had sized `g14h19` at +0.096 IMPs/board over none and both if every
double stood; the measured figure there is +0.045 and +0.046, about half.
The worth follows their vulnerability: +0.128 when only they are vulnerable,
+0.004 when only we are.

Sanity, `g14h19 - base` pooled over the four cells: 67,644 divergent boards,
+182,667 plain / -3,328 PD IMPs. 67,640 part at the arm's double of their
live four- or five-level suit bid where `base` passes; the other 4 part where
the double replaces `base`'s `6♥` (+39 plain IMPs). The 67,640, as boards
(plain / PD IMPs a board), positive when the double gains:

- By cell: none 18,241 (+2.00 / -0.05); ns 9,825 (+0.31 / -0.05); ew 24,586
  (+4.28 / -0.04); both 14,988 (+2.52 / -0.06).
- By what our side had bid: a game 37,990 (+3.64 / -0.02); below game 25,412
  (+1.43 / -0.11); nothing, or doubles only, 4,238 (+1.89 / +0.01).

Over our game (37,990 boards, +138,281 plain IMPs; the `g14` count):

- By cell, plain: none 9,838 (+2.61); ns 4,458 (+0.50); ew 15,116 (+5.36);
  both 8,578 (+3.42).
- By their bid, plain: `4♠` 15,723 (+2.72), `4♥` 1,232 (+5.50), `4♦` 584
  (+5.41), `4♣` 376 (+5.39), `5♣` 6,016 (+4.53), `5♦` 7,100 (+4.61), `5♥`
  6,231 (+3.60), `5♠` 728 (+1.69).
- By seat: directly over their bid 28,050 (+3.91 / -0.02); in the pass-out
  seat 9,940 (+2.87 / -0.01).
- By what followed: the double stood on 37,559 (+3.69 / -0.01); they
  redoubled on 167 (-734 plain IMPs, -4.40 a board); they ran on 255
  (+2.05); partner pulled on 9.
- By true combined HCP (from the deal), plain: 14-15: 357 (-3.23); 16-17:
  2,093 (-1.63); 18-19: 6,067 (+0.73); 20-21: 10,807 (+2.84); 22-23: 10,312
  (+4.84); 24-25: 5,773 (+6.53); 26-27: 2,083 (+7.62); 28 or more: 498
  (+8.73). The census's break-even of 18 holds.
- By the doubler's own HCP, plain: positive at every count, from 4 or fewer
  (953 boards, +1.93) through 5 and 6 (+1.32 each), 7 (+2.59), 8 (+2.91) and
  9 (+3.82) to a plateau of +3.5 to +5.0 from 10 up.

Otherwise (29,650 boards, +44,347 plain / -2,702 PD IMPs; the `h19` count,
and the population of `g14h19 - g14`):

- By cell: none 8,403 (+1.29 / -0.08); ns 5,367 (+0.15 / -0.05); ew 9,470
  (+2.55 / -0.13); both 6,410 (+1.33 / -0.08).
- By their bid: `4♠` 10,433 (+0.85 / -0.05), `4♥` 9,771 (+1.37 / -0.08),
  `4♦` 2,930 (+1.36 / -0.22), `4♣` 3,006 (+0.97 / -0.16), `5♣` 1,466
  (+4.48 / -0.05), `5♦` 1,919 (+4.34 / -0.06), `5♥` 114 (+2.81 / -0.33),
  `5♠` 11.
- By seat: direct 21,431 (+1.64 / -0.13); pass-out 8,219 (+1.13 / -0.00).
- By what followed: the double stood on 28,701 (+1.50 / -0.05); they
  redoubled on 168 (-835 plain IMPs, -4.97 a board); they ran on 403
  (+2.35); partner pulled on 378 (+3.01 / -3.03). The spec above says
  partner leaves the double in, so those 378 are a leak to trace; it gains
  on plain.
- By true combined HCP, plain: 16-17: 94 (-4.34); 18-19: 2,516 (-1.98);
  20-21: 8,384 (-0.56); 22-23: 8,279 (+1.04); 24-25: 5,508 (+3.32); 26-27:
  3,134 (+5.00); 28 or more: 1,729 (+6.89). Break-even is 22, as in the
  census; the 11,000 boards below it lose 10,108 plain IMPs together, so a
  count of 19 on a shown floor may be a point loose.
- By the doubler's own HCP, plain: 7 or fewer is flat (3,074 boards, +127
  IMPs); 8 to 14 gains +0.71 to +1.66; 15 or more gains +2.82 to +4.08.

Not done: the cut by the rule's own count (our HCP plus partner's shown
floor). The diff files do not carry the inferences and the replay tool was a
throwaway, so the doubler's HCP and the true combined HCP stand in for it.
The pre-registered re-sizing applies only to an arm short of 4/4.

**Status.** Read 2026-12-12: `g14h19` is proposed as the ladder default. Both
knobs stay `None`; the flip is jdh8's call and owes
`scripts/smoke-identity.sh` with `default` (the rule should be inert under
the net floor: `high_level_double_is_inert_under_the_net_floor`). Queued
behind it as `high-level-double-step` (`scripts/ab-high-level-double-step.sh`):
one count either side of each knob (`g13`, `g15`, `h18`, `h20`) against
`g14h19`, since the true-HCP cut has the `h19` double losing below 22 and
the `g14` double still winning at 18-19.

**Step sweep (2026-12-12): no neighbour wins, 14 and 19 stand.**
`scripts/ab-high-level-double-step.sh` (pueue `high-level-double-step`, commit
`2c757fe2`, `SEED_BASE=1797035599229508769`, results in
`ab-results/high-level-double-step`) tested four one-step neighbours of `ctl`
(`Some(14)` for `decision.instinct.double_over_our_game`, `Some(19)` for
`decision.instinct.high_level_double`) against BBA at 819,200 boards per arm
per cell: `g13`, `g15` (13, 15) and `h18`, `h20` (18, 20). Under the
pre-registered rule (delta 0.002 IMPs/board, plain DD verdict, PD guard), none
wins plain 4/4 and every arm loses plain in at least one cell (`g13` at none,
ns, both; `h18` beyond delta in all four; `g15`, `h20` at ew while winning at
ns), recording all four as the wrong side; 14 and 19 stand. PD is flat (widest
at ew: `h18` -0.0006 ±0.0003, `h20` +0.0004 ±0.0002; against BBA a PD loss is
recorded, not a veto). Plain DD IMPs/board, arm minus `ctl` (95% half-widths):

| Arm | none | ns | ew | both |
| --- | ---: | ---: | ---: | ---: |
| `g13` | -0.0009±0.0003 | -0.0013±0.0003 | -0.0000±0.0005 | -0.0006±0.0004 |
| `g15` | +0.0002±0.0004 | +0.0011±0.0003 | -0.0011±0.0005 | +0.0000±0.0004 |
| `h18` | -0.0046±0.0009 | -0.0054±0.0008 | -0.0028±0.0011 | -0.0045±0.0010 |
| `h20` | -0.0003±0.0007 | +0.0015±0.0005 | -0.0030±0.0009 | -0.0003±0.0007 |

Every divergent board parts at our side's double versus pass, none odd (`g13`
+2,416 doubles, `g15` -2,892, `h18` +15,043, `h20` -9,591). Because the rule
sums our HCP with partner's shown floor rather than true combined HCP, each
step trades losing light doubles for winning sound ones without sorting better
than 14 and 19: on true HCP (plain IMPs/board), `g13` loses at 17 or fewer
(-3.46) and wins through 22-23 (+6.23), while `g15` reverses it (+2.76 at 17
or fewer; -5.65 at 24+); `h18` loses at 18-19 (-2.04) and 20-21 (-1.15) and
gains at 24+ (+3.89), `h20` the mirror (+1.64 at 18-19; -3.80 at 24+). By bid,
`g13` loses on `4♠` (-3.36) and `5♠` (-4.45) and gains on `5♦` (+1.42); `g15`
gains on `4♠` (+1.87) and loses on `5♣` (-1.66) and `5♦` (-1.64). On
`high_level_double`, `h18` loses at four (-1.15) and gains at five (+1.41);
`h20` is flat at four (+0.15) and loses at five (-2.96).

Open leads (proposals only, nothing queued): a vulnerability-split count
(needs its own knob and a fresh-seed A/B, since stricter counts win at ns and
lose at ew) and a four-versus-five-level split on `high_level_double`. Both
knobs stay `None` on `american_instinct()`; flipping to 14 and 19 is jdh8's
decision and owes `scripts/smoke-identity.sh` with `default`.

**Flipped (2026-12-12, jdh8).** `decision.instinct.high_level_double` now
defaults to `Some(19)` and `decision.instinct.double_over_our_game` to
`Some(14)` on `InstinctProfile` (both were `None`). In pueue
`high-level-double` (`scripts/ab-high-level-double.sh`, ladder vs BBA, 819,200
boards/arm/cell, read 2026-12-12, commit `c573d660`), `g14h19` won plain DD
4/4 against the old default (+0.0446 / +0.0037 / +0.1284 / +0.0462 IMPs/board
at none / ns / ew / both over 67,644 divergent boards; PD -0.0006 to -0.0013,
a wash); each knob alone also won 4/4. In pueue `high-level-double-step`
(`scripts/ab-high-level-double-step.sh`, same size, read 2026-12-12, commit
`42545e30`), one count either side (13, 15; 18, 20) had no neighbour win plain
4/4 and every step lose plain in at least one cell, so 14 and 19 stood.
`american_instinct()` moves by design; shipped `american()` should not move
because their live bid makes the node contested and the net floor answers
there (`high_level_double_is_inert_under_the_net_floor`). Guard pueue
`smoke-high-level-double` (`scripts/smoke-identity.sh 42545e30
ab-results/smoke-high-level-double 400000 default`) is queued, read owed
(MOVED owes an `american()` pair). Unauthored leads: a vulnerability-split
count and a four- against five-level split of `high_level_double`.

**Identity read (2026-12-12): `american()` moved.** The queued guard ran as
pueue `smoke-high-level-double` (`scripts/smoke-identity.sh 42545e30
ab-results/smoke-high-level-double 400000 default`) on snapshot `c1ebb12b`
(the flip on top of `42545e30`, taken before the unrelated `balancing_double`
edits), seed 1, and returned MOVED on 84 of 400,000 auctions (exit 1). All 84
parted at the same call: the opening side doubled their live four- or
five-level suit bid where the control passed. 77 followed our `1NT` opening
and their overcall (typical: `1NT (2♦) 3♥ (4♦)`, opener doubling) and 7
followed our strong `2♣` (5 after `2♣ - 2♦`, 2 after `2♣ (X)`).
By their bid: `4♠` 31, `4♦` 26, `4♥` 19, `4♣` 6, `5♦` 2. On 62 of the 84 the
final contract was unchanged, 58 of them because the control's partner
doubled the same bid two calls later (`... - - X` became `... X`) and 4
because the auction ran on to the same contract after the double. 22 final
contracts changed (1 auction in 18,000): 16 were a contract the control
passed out undoubled and the candidate doubled; in the other 6 the control's
side bid on (to `4♥`, `4♠`, a five-level bid, once a slam) and the candidate
doubled instead. So the unit test
`high_level_double_is_inert_under_the_net_floor` covers only the two auctions
it names; these are the lanes where the ladder, not the net, floors
`american()` (our `1NT` contested and our strong `2♣`), the same lanes
earlier flips moved (`game_level_fit` 2 of 400,000, the three-level double
shape 244). Under the project's rule, a moved arm owes its own plain-DD
non-inferiority A/B, queued as pueue `high-level-double-american`
(`scripts/ab-default-flip-american.sh ab-results/high-level-double-american
--ns-double-over-our-game 0 --ns-high-level-double 0`), `american()` vs BBA,
1,638,400 boards per arm per cell, four cells, fresh seed. The `flip` arm
there is the old default, so the flip jdh8 made reads as `base` minus `flip`
(the same convention as `three-level-double-shape-american`). Expect a thin
pair: 22 changed contracts in 400,000 is at most about 90 boards a cell (the
smoke is self-play, so both pairs fire there). The flip
stands in the tree meanwhile; whether it stays is jdh8's call on that read.

**Pair read (2026-12-12): non-inferior on `american()`, the flip stays
(jdh8).** Pueue `high-level-double-american`
(`scripts/ab-default-flip-american.sh`, `american()` vs BBA, 1,638,400
boards/arm/cell, `SEED_BASE=1797064054889678338`,
`ab-results/high-level-double-american`) ran
`--ns-double-over-our-game 0 --ns-high-level-double 0` (old default) as
`flip`; base minus `flip` is what the flip made. By cell (none/ns/ew/both):
64/38/86/44 fired (232 of 6.5 million); plain DD +95/-19/+330/+53 IMPs
(+0.000058 ±0.000069, -0.000012 ±0.000059, +0.000201 ±0.000104, +0.000032
±0.000070 IMPs/board); PD -56/-23/+44/-42 (-0.000034 ±0.000044, -0.000014
±0.000039, +0.000027 ±0.000073, -0.000026 ±0.000037). Plain is non-inferior
4/4 (lower bounds far above -0.002), winning only at ew, with PD a wash,
landing in "anything else" under the pre-registered rule (delta 0.002: plain
win 4/4, or plain non-inferior 4/4 plus PD win 4/4). jdh8 kept 14 and 19
(recorded trade-off): thin, flat pair vs +0.004 to +0.128 plain IMPs/board
ladder wins by cell; the rule targets new defaults, not reverting a ladder
flip. All 232 divergences double their live four- or five-level suit bid: 207
vs pass, 25 vs slam (`6♥` 17, `6♦` 5, `6♣` 3) after our `4NT` and their
five-level sacrifice (+44 plain, +105 PD). On the 207 (plain/PD per board):
strong `2♣` 131 (+4.76/-0.59), `1NT` 58 (-4.19/-1.50), `2NT` 17 (+2.71/-0.41),
`1♠` 1; by their bid (plain/board): `4♣` 62 (-0.76), `4♠` 50 (+1.60), `4♥` 47
(+3.81), `5♣` 19 (+3.89), `4♦` 18 (+0.39), `5♦` 7 (+8.29), `5♥` 4 (+16.00).
The contested `1NT` lane is no lead (traced 2026-12-12, refuted, not
queued). On `american()` its 58 boards are only 25 distinct deals (the four
cells reuse the deals), -243 plain IMPs or -0.00004 a board, below what the
pair resolves. The same call, the `1NT` opener's double of their four-level
bid after responder has acted, wins on the ladder arm: in
`high-level-double` (`g14h19` minus base) it fired on 649 boards (359
distinct deals) for +2,434 plain / -133 PD IMPs, +3.75 a board, and it wins
in every true combined HCP band (+0.31 a board at 18-19, +1.58 at 20-21,
+1.98 at 22-23, +5.36 at 24-25). Any narrower count or a notrump-opener
exemption would cut those winners with the losers, so no gate was authored.

### The balancing double: traced and authored (2026-12-12)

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

### Candidates from the anchor buckets

- **Continuations after our defensive round-1 action**: advances and the
  overcaller's or doubler's rebid. The ladder arm's #1 bucket in every anchor.
  [next-steps.md](next-steps.md) parks "improve the defensive bidding system"
  because the net floor is at par with BBA there; that finding applies only to
  the net arm, while on the ladder arm the lane remains open. Start from
  [defensive-overcalls.md](defensive-overcalls.md) and
  [takeout-double-layers.md](takeout-double-layers.md).
- **`floor#3`, the opaque pass**, rounds 1 and 2 (−20,761 and −14,277 plain).
  Closed on 2026-09-26 as a series of rails on the net
  ([floor-rail-campaign.md](floor-rail-campaign.md)), with the residue left to
  a retrain. On the ladder, it has never been addressed with authored rules.
- **A bilans-style arithmetic floor.** BBA's off-book engine uses analytic
  winner-and-loser arithmetic on reconstructed hands
  ([ai-bidder/bba-floor.md](ai-bidder/bba-floor.md) §5–§6). Ours is a learned
  net asked the same question. The one-way form,
  `max(level, winning_tricks − 6)`, was never built. The same doc's §4 lists
  three more techniques to adopt: suit-variable rule templates, parametric
  decisions in place of enumerated ones, and letting the floor fire keycard and
  control bids.
- **Competitive / book / round-1** (−33,126 plain on the ladder arm versus
  −7,337 on the net arm). Start from
  [one-notrump-competitive.md](one-notrump-competitive.md) and
  [competitive-book.md](competitive-book.md).

### First lane: the doubled minor rebid (traced 2026-12-02)

Since `b7aec33a` disclosed a semiforcing `1NT`, BBA doubles the minor rebid in
`1M - 1NT - 2m (X)` for penalty. With no preference rule, `american_instinct()`
passed every hand, including voids; at `bc64fc7a` (2026-11-29, 204,800 boards
per vulnerability) it was passed out in the doubled rebid on 65 non-vulnerable
and 66 vulnerable table-boards (10 / 5 at `4592d0a3`; net arm 14 / 12, +40 /
+38 plain), losing −444 / −594 plain IMPs (−469 / −587 perfect-defense). The
doubler held 5–6 in the minor on 118 of the 131 boards and opener three on 45,
explaining the untraced −163 / −212 plain IMP ladder-arm paired-window loss.

On the 120 minor-rebid pass-outs, `2m` doubled took 5.99 double-dummy tricks
versus 7.62 in `2M`: `2M` on 2+ cards beat pass by about 8 IMPs a board, and
responder's own 6-card suit with a major singleton or void gained about as
much. Selected on ladder pass-outs, this is a design input, not a verdict.

`instinct.doubled_rebid_runout` in `src/bidding/instinct.rs`
(`set_doubled_rebid_runout`, `bba-gen --no-ns-doubled-rebid-runout`) adds natural
runouts (`2M` preference, `3M` limit raise, own 5–7-card suits; opener passes
or bids `4M` over `3M` on 14+ points; `2NT`, redouble, and strong-opener moves
omitted). Under §4 this is the first kind of change—a ladder rule the net arm
never runs (`doubled_rebid_runout_is_inert_under_the_net_floor`). The queued
runner `scripts/ab-doubled-rebid-runout.sh` runs four 819,200-board cells
against BBA (both arms `--our-floor american-instinct`, plain double-dummy
verdict, perfect-defense guard; queued 2026-12-02).

**Measured 2026-12-02: won 4/4.** At `6f19265c` (819,200/cell vs BBA, seed
1796174861692141965, `--our-floor american-instinct`), plain/PD IMPs/board (95%
CI): none/ew +0.0008 ±0.0002 / +0.0009 ±0.0002 (118 each; +5.65, +5.75
plain/fired); ns/both +0.0010 ±0.0003 / +0.0011 ±0.0003 (116 +7.39, 115 +7.37);
isolation 4/4. Pooled: 467/3,276,800 fired, +3,050 plain / +3,252 PD
(367W/72L). First call vs pass (plain): `2♠` 182/+1,204, `2♥` 96/+635, `2♦`
42/+363, `3♣` 30/+244, `3♠` 16/+144, `3♥` 11/+120 (limit raises never lost); 72
lower runouts +298. Only negative lane: third-seat `1♠` (28, −28 plain / −54
PD, noise). ~1/3 of `bc64fc7a` pass-out loss (−0.0022 none / −0.0029 both,
other seed); rest is omitted lines (`2NT`, redouble, strong opener moving) plus
unavoidable losses. Default on since 2026-12-02 (jdh8's call); ladder-only, so
`american()` is untouched: the seeded `smoke-default` byte-identity passed
(`scripts/smoke-identity.sh`, control `c7774e35`, 400,000 boards, seed 1:
identical; the candidate tree also carries the class A knob, default off).

### The second worklist (`9285a501`, read 2026-12-05)

The three ladder defaults (`decision.instinct.doubled_rebid_runout`
`b4d0ed2f`, `decision.instinct.redoubled_takeout_runout` with the five-trump
sit `708b54d4`, and `decision.instinct.second_double_floor = Some(18)`
`9285a501`) cut the net floor's paired worth (`diff.floor.*`) from +0.389 /
+0.466 at the 2026-12-02 baseline to +0.330 plain / +0.410 PD, closing 0.059
plain / 0.056 PD (15% / 12% of baseline). Cells are +0.3038 ±0.0124 (none,
25.06% fired) and +0.3572 ±0.0154 (both, 23.07% fired) plain, +0.3390
±0.0141 / +0.4801 ±0.0177 PD, across 98,579 divergent boards of 409,600 (was
102,650). On the paired `9285a501` − `bc64fc7a` window, `american_instinct()`
gained +0.0575 ±0.0054 / +0.0856 ±0.0069 plain (+0.072 pooled; 6,720 / 6,271
fired) and +0.0486 ±0.0062 / +0.0498 ±0.0076 PD (+0.049 pooled), `win` both;
instinct minus shipping is +0.063 plain / +0.057 PD, matching the floor
drop.

In `lanes.floor.txt` (net minus ladder over all 409,600 boards, plain / PD),
the "net passes, ladder doubles" pair fell from 11,010 boards (+0.0702 /
+0.1255) to 7,922 (+0.0338 / +0.0878): halved on plain, still the largest
single pair. Move totals are "net acts, ladder passes" at 41,045 boards,
+0.1897 / +0.0773 (was +0.2021 / +0.0885, now 57% of plain worth), and "net
passes, ladder acts" at 36,074 boards, +0.0989 / +0.2813 (was +0.1381 /
+0.3213); by phase, defensive is +0.1827 and competitive +0.1478 plain.
Worklist item 2 (three-level overbids where net passes) is untouched and
next: ladder `3♠` is 5,216 boards, +0.0195 / +0.0465 (was 5,214, +0.0196 /
+0.0465), `3♥` 2,957 (+0.0115 / +0.0234), and `3♦` 1,754 (+0.0057 /
+0.0127). Lanes remain diffuse, with net bids where ladder passes
essentially unchanged (`4♠` +0.0213, `3♥` +0.0151, `2♠` +0.0138, `3♦`
+0.0117, `3♣` +0.0096 plain).

### The third worklist (`a8db8257`, read 2026-12-08)

The four ladder defaults (`decision.instinct.silent_rebid_length = Some(7)`
and `decision.instinct.reraise_fit = Some(9)` in `ee69c1f6`;
`decision.instinct.two_level_double_floor = Some(15)` in `cd64bb4f`;
`decision.instinct.wide_two_level_double_floor = Some(19)` scoped to openers
and 1NT in `978459ae`, `67048e0f`) cut the net floor's paired worth
(`diff.floor.*`, direct A/B net minus ladder at one table in
`ab-results/anchor/2026-12-07-a8db8257/`) from +0.330 plain / +0.410 PD at
`9285a501` to +0.289 plain / +0.297 PD (cells none / both: plain +0.2896
±0.0121 at 23.87% fired and +0.2891 ±0.0148 at 21.32% fired; PD +0.2601
±0.0136 / +0.3339 ±0.0169; 92,546 divergent boards of 409,600, down from
98,579). This window closed 0.041 plain / 0.113 PD, bringing the total closed
since the `bc64fc7a` baseline (+0.389 / +0.466) to 0.100 plain / 0.169 PD (26%
/ 36% of baseline worth). PD worth is now level with plain (it was 0.08
above), because the window's defaults are pass-instead-of-double and
pass-instead-of-overbid gates, which PD prices most. Over the paired window
(`a8db8257` − `9285a501`, same deals, 95% CI, none / both), the instinct arm
gained +0.0150 ±0.0043 / +0.0690 ±0.0056 plain (8,721 / 7,939 boards fired,
`win` both, pooled +0.042) and +0.0798 ±0.0055 / +0.1487 ±0.0071 PD (`win`
both, pooled +0.114); the shipping arm moved +0.0002 ±0.0003 / +0.0003 ±0.0004
plain (+39 / +60 IMPs) and +0.0001 ±0.0004 / +0.0003 ±0.0005 PD (+30 / +52
IMPs) on 41 boards fired per cell (`non-inferior` in all four, from the
Stayman double `0d61b0d0` plus two auctions the overbid gates moved). Instinct
minus shipping over the window is +0.042 plain / +0.114 PD, matching the 0.041
/ 0.113 drop in the floor's paired worth.

In `lanes.floor.txt` (net minus ladder over all 409,600 boards, plain / PD),
"net passes, ladder acts" fell from 36,074 boards (+0.0989 / +0.2813) to
26,993 (+0.0509 / +0.1836), while "net acts, ladder passes" rose from 41,045
(+0.1897 / +0.0773) to 44,414 (+0.1986 / +0.0710), now 69% of the plain worth;
by phase on plain, defensive fell from +0.1827 to +0.1602 and competitive from
+0.1478 to +0.1291. The "net passes, ladder doubles" pair fell from 7,922
boards (+0.0338 / +0.0878; baseline 11,010, +0.0702 / +0.1255) to 5,982
(+0.0241 / +0.0690). Worklist item 2, the ladder's three-level overbids where
the net passes, collapsed: `3♠` fell to 1,714 boards, +0.0031 / +0.0103 (was
5,216, +0.0195 / +0.0465); `3♥` to 1,130, +0.0029 / +0.0069 (was 2,957,
+0.0115 / +0.0234); `3♦` to 859, +0.0018 / +0.0054 (was 1,754, +0.0057 /
+0.0127). The mirror grew where the net bids and the ladder now passes: `3♥`
reached 4,926 boards, +0.0182 plain (was 3,832, +0.0151); `3♠` 2,960, +0.0131
(was 2,065, +0.0091); `3♦` 3,606, +0.0131 (was 3,067, +0.0117); `3♣` 2,922,
+0.0101 (was 2,612, +0.0096); the gates pass some hands the net bids on,
shifting about 0.009 plain IMPs/board across the four strains to the other
side of the ledger. The largest single pair on plain is now "net doubles,
ladder passes" at 9,113 boards, +0.0397 / +0.0004 (was 8,919, +0.0398 /
+0.0001), untouched by this window and a plain-only worth. Next largest
untouched is the net's `4♠` where the ladder passes at 2,432 boards, +0.0214 /
+0.0154 (worklist item 3, bids over their game, traced 2026-12-08; its A/B
`game-level-fit`, pueue 23, read 2026-12-09: no arm wins plain 4/4, the
knob stays `None`, a re-measure restricted to their game is owed). The only lanes where the ladder
beats the net remain our doubled 1NT: `1NT (X)` in seats one to three sums to
−719 plain IMPs (−0.0018 IMPs/board) and +182 PD, the lead behind
`decision.instinct.one_nt_runout_rails`.

### The fourth worklist (`f5237c0c`, read 2026-12-11)

The seven ladder defaults (all `decision.instinct.*`:
`doubled_artificial_runout` on in `ef2e3555`; `notrump_overcall_over_notrump`
off in `2139eb3d`; `three_level_double_floor = Some(15)` in `d14794cf`;
`partner_notrump_stops` on in `eb0a5e57`; `one_nt_runout_rails` on in
`08260888`; `game_level_fit = Some(10)` in `ba1c487e`; and
`four_level_minor_raise` off in `f5237c0c`) cut the net floor's paired worth
(`diff.floor.*`, direct A/B net minus ladder at one table in
`ab-results/anchor/2026-12-10-f5237c0c/`) from +0.289 plain / +0.297 PD at
`a8db8257` to +0.237 plain / +0.203 PD (cells none / both: plain +0.2552
±0.0117 at 23.05% fired and +0.2188 ±0.0143 at 20.38% fired; PD +0.1811
±0.0132 / +0.2241 ±0.0163; 88,958 divergent boards of 409,600, down from
92,546). This window closed 0.052 plain / 0.094 PD, bringing the total closed
since the `bc64fc7a` baseline (+0.389 / +0.466) to 0.152 plain / 0.263 PD
(39% / 56% of baseline worth). PD worth is now below plain (it was level at
`a8db8257`, 0.08 above before that). Over the paired window (`f5237c0c` −
`a8db8257`, same deals, 95% CI, none / both), the instinct arm gained +0.0382
±0.0042 / +0.0749 ±0.0052 plain (5,937 / 5,208 boards fired, `win` both,
pooled +0.057) and +0.0811 ±0.0053 / +0.1119 ±0.0063 PD (`win` both, pooled
+0.097); the shipping arm gained +0.0024 ±0.0008 / +0.0028 ±0.0010 plain
(+491 / +579 IMPs, pooled +0.0026) and +0.0013 ±0.0009 / +0.0023 ±0.0011 PD
(+271 / +464 IMPs, pooled +0.0018) on 381 / 389 boards fired (`win` in
all four cells, on the three ladder flips that reach
`american()`: the runout rail, the game-level fit, and the minor re-raise
off). Instinct
minus shipping over the window is +0.054 plain / +0.095 PD, matching the
0.052 / 0.094 drop in the floor's paired worth.

In `lanes.floor.txt` (net minus ladder over all 409,600 boards, plain / PD
IMPs/board unless IMPs are stated), "net acts, ladder passes" moved from
44,414 boards (+0.1986 / +0.0710) to 44,101 (+0.1723 / +0.0336), now 73% of
the plain worth, while "net passes, ladder acts" fell from 26,993 (+0.0509 /
+0.1836) to 23,908 (+0.0289 / +0.1324); by phase on plain, defensive fell
from +0.1602 to +0.1333 and competitive from +0.1291 to +0.1037. The "net
passes, ladder doubles" pair fell from 5,982 boards (+0.0241 / +0.0690) to
4,470 (+0.0131 / +0.0436) on the three-level double floor of 15. The largest
single pair on plain remains "net doubles, ladder passes" at 9,607 boards,
+0.0422 plain / −305 IMPs PD (was 9,113, +0.0397 / +0.0004 per board),
untouched for three anchors and a plain-only worth; traced on 2026-12-11
(section "The ladder's high-level pass"), its default-off knobs
`high_level_double` and `double_over_our_game` win plain 4/4 at 14 and 19
(read 2026-12-12; the flip is jdh8's). Net's `4♠` where the ladder passes
fell to 2,110 boards, +0.0176 / +0.0122 (was 2,432, +0.0214 / +0.0154) after
`game_level_fit = Some(10)`. Where the net bids at three and the ladder
passes (plain), `3♥` is 4,892 boards, +0.0146 (was 4,926, +0.0182); `3♠`
3,090, +0.0122 (was 2,960, +0.0131); `3♦` 3,514, +0.0102 (was 3,606,
+0.0131); `3♣` 2,726, +0.0079 (was 2,922, +0.0101), with `three_level_fit`
as the lead (held at `None` by its `american()` pair; `three-level-fit-split`
queued). Net's `3NT` where the ladder passes collapsed to 652 boards, +597
plain / −486 PD IMPs (was 1,093, +3,479 / +2,340) after
`partner_notrump_stops`; the mirror, ladder bids `3NT` where the net passes,
is now the largest pair where the ladder beats the net at 1,129 boards, −896
plain / +2,493 PD IMPs (was 1,109, −400 / +3,091). Ladder's `4♣` where the
net passes fell to 181 boards, +793 plain IMPs (was 862, +1,806) after the
minor re-raise off, while the mirror grew: net bids `4♣` where the ladder
passes reached 1,304 boards, +1,133 plain / −503 PD IMPs (was 998, +714 /
−173), and `4♦` 1,233, +1,358 / −1,125 (was 851, +988 / −118), plain-only
worth with PD negative. Our doubled `1NT` (`1NT (X)`) shrank to 55 boards in
seats two and three, −228 plain IMPs (was −719 over three seats; the
first-seat lane is no longer among the forty worst), the runout rail's effect. Read
2026-12-12: `high-level-double` (both counts win plain 4/4). Read (§5, "Five queued
leads"): `three-level-double-shape`, `game-level-fit-five` (the five-level
bid stays), `three-level-fit-split` (the ninth trump wins plain when we are
not vulnerable; its `american()` pair is owed) and `trusted-notrump-count`
(a higher count loses; the knob stays `None`). Read 2026-12-12:
`three-level-fit-split-american` (non-inferior on `american()`, 249 boards;
the split goes to the flip ledger).

## 6. The flip

**Gate.** A fresh-seed A/B against BBA: `american_instinct()` with the flip
ledger's knobs enabled, against `american()`. The ladder side must be
non-inferior on plain DD (every vulnerability cell's 95% lower bound above −δ,
where δ = 0.002 IMPs/board), with PD reported alongside. The anchor tracks
progress toward the gate; it never ships the flip.

jdh8 may flip earlier as a recorded trade-off. That is their call, and the
ledger in §10 prices that trade-off.

**BEN.** BEN is the north star, and as far as
[ben-gap-campaign.md](ben-gap-campaign.md) records, its series has only ever
run the shipping arm. Whether the gate also requires a BEN measurement is
decision 1 in §9 (decided 2026-12-07: one paired Tier-F measurement, recorded
beside the BBA verdict, not a veto).

**What flips.** `american()` and `strawberry()` use the ladder as their floor
in every phase (matching today's `american_instinct()` and
`strawberry_instinct()`). The `bba` chooser falls back to its ladder form.

**Flip ledger.** Knobs that won on the ladder arm and lost on the net arm, to
be turned on at the flip.

| knob | ladder pair | `american()` pair | commit |
| --- | --- | --- | --- |
| `decision.instinct.three_level_fit` = `Some(10)` | pueue 29: plain win 4/4, PD win none / ew, non-inferior ns / both | pueue 46: 12 to 17 fired per cell, plain and PD non-inferior 4/4, no win (not a loss) | af88d435 |
| `decision.instinct.three_level_fit_not_vulnerable` = `Some(9)`, on top of the row above | `three-level-fit-split`: plain win against `t10` at none and ew (+0.0105 / +0.0090), PD loss (−0.0037 / −0.0053) | `three-level-fit-split-american`: 119 / 10 / 110 / 10 fired, plain and PD non-inferior 4/4, a plain win only at both (not a loss) | d62531e3 |

## 7. Deletion, after the flip

Deletion is a KR2 change, so it ships on the usual proof: seeded byte-identity
of the flipped default.

- `src/bidding/neural.rs`, and `neural_floor.rs` after an inventory of its
  stages. Each stage either becomes a ladder rule with its own A/B or is
  deleted with the net.
- The policy weight blobs in `src/bidding/weights/` (eight v6 relabel seeds,
  `v6_their`, and `v8`), along with their fixtures and manifests.
- The policy feature extractors in `features.rs` (the trick evaluator's
  extractors stay until §8).
- The factories that exist to select a net (`american_v6`, `american_v6_their`,
  `american_v8`, `american_mean`, `american_floor`), their `--our-floor`
  names, `PONS_FLOOR_WEIGHTS`, and the retrain scripts.
- The `InstinctProfile` knobs that only gate a `neural_floor.rs` stage.
- **The proposal hook** ([ai-bidder/logit-calibration.md](ai-bidder/logit-calibration.md) §4, 2026-09-03):
  v6 softmax at fitted temperature on admissible calls (weight is precedence,
  not odds); only `probe-book-vs-net`, `probe-rollout-label`, `dump-teacher`
  relabel read it and go too. Our bidder needs none (deterministic 0/1, `full`
  replay, §4e). Others (BBA, BEN, human): opponent side-table census P(actual |
  predicted, node), not a second `Rule::weight` column; deferred (no consumer).
- Docs and repo instructions: archive `docs/ai-bidder/`, except the BBA
  reverse-engineering notes (`bba-*.md`), which remain reference material and
  move up a level; remove the `ai-bidder` skill, the learned-floor iron rule in
  `CLAUDE.md`, and §3 of this doc.
- `web/` is a separate workspace that consumes knobs as setter and getter
  pairs; run `cd web && cargo test` after each removal.

## 8. The second net: the trick evaluator

The trick evaluator sits in the constructive gates and in the ladder, so both
arms run it and the flip does not remove it.

- Measured worth of `accountant_floor` (default minus off) against BBA
  (2026-10-18, 1,228,800 boards per arm per cell,
  [ai-bidder/evaluator-net.md](ai-bidder/evaluator-net.md)): +0.0546 ±0.0024
  plain / +0.0462 ±0.0026 PD at `ns`, and +0.0347 ±0.0018 / +0.0315 ±0.0019 at
  `ew`. The competitive accountant added +0.0088 ±0.0023 / +0.0140 ±0.0029
  plain (none / both) when it shipped.
- The off state already exists: turning `accountant_floor` off recovers the
  authored point arithmetic exactly.
- The replacement is the arithmetic the censuses already price
  ([binky-points.md](binky-points.md), the game and slam threshold docs), or
  the bilans floor of §5. Each gate (or the batch as a whole) needs its own
  non-inferiority A/B.

When to remove the evaluator relative to the flip is decision 3 in §9 (decided
2026-12-07: after the flip). Its gap
is an order of magnitude smaller than the policy net's, and it does not block
the flip.

## 9. Decisions owed to jdh8

All five were decided by jdh8 on 2026-12-07; none is owed any more.

1. BEN in the flip gate: as proposed. One paired Tier-F measurement,
   recorded beside the BBA verdict, not a veto.
2. No new net-only rails: as proposed (yes, as stated in §3).
3. Order of evaluator removal: as proposed, after the flip.
4. `CLAUDE.md`'s "I am learning ML: teach ML concepts": deleted on
   2026-12-07 (the proposal had been to leave it until deletion of the nets;
   jdh8 chose to delete it now).
5. The `ai-bidder` skill: as proposed, kept as a frozen reference with a
   notice until deletion.

## 10. Ledger

| date | sha | paired worth, plain / PD | note |
| --- | --- | --- | --- |
| 2026-11-29 | `bc64fc7a` | +0.389 / +0.466 | baseline at the decision |
| 2026-12-05 | `9285a501` | +0.330 / +0.410 | after the doubled-rebid runout, the redoubled-takeout runout and the second-double floor; instinct window +0.072 / +0.049 paired |
| 2026-12-08 | `a8db8257` | +0.289 / +0.297 | after the three-level overbid gates and the two two-level double floors (15, wide 19); instinct window +0.042 / +0.114 paired |
| 2026-12-11 | `f5237c0c` | +0.237 / +0.203 | after seven ladder defaults (doubled artificial runout, no notrump over notrump, three-level double floor 15, partner's notrump stops, the runout rail, game-level fit 10, minor re-raise off); instinct window +0.057 / +0.097 paired, shipping +0.0026 / +0.0018 |
