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
- **Players think in intentions; a book is written in rules** (added
  2026-12-13). `1♠` has the same intention in 2/1, Polish Club and
  Precision: a constructive opening on a five-card suit. Its range differs
  in each. Turning intentions into rules is authoring work for a human or a
  frontier LLM. That task is virtually impossible for a net small enough to
  run locally.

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
  (`park/lstm-floor`), the second-system corpus and the meaning encoder that
  waited on it (M5.3), live search (`park/m8-search`), the evaluator
  scale-up, and the remaining logit-calibration steps. M5.3 was permanently
  retired on 2026-12-13
  ([ai-bidder/03-description-lm.md](ai-bidder/03-description-lm.md)).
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

Worklists and per-lane lab notes live under `docs/ml-opt-out/` so this file
stays focused on the plan. To choose new bidding work, start from the latest
re-anchor in [worklists.md](ml-opt-out/worklists.md); to check a shipped
setting or past measurement, follow the lane row below. All listed knobs live
under `decision.instinct.*` on `InstinctProfile`.

| Section | Knob(s) | State |
| --- | --- | --- |
| [The first worklist (`bc64fc7a`, read 2026-12-02)](ml-opt-out/worklists.md#the-first-worklist-bc64fc7a-read-2026-12-02) | none | baseline (+0.3894 / +0.4656 plain / PD) |
| [Candidates from the anchor buckets](ml-opt-out/worklists.md#candidates-from-the-anchor-buckets) | none | pre-worklist backlog (four themes) |
| [The second worklist (`9285a501`, read 2026-12-05)](ml-opt-out/worklists.md#the-second-worklist-9285a501-read-2026-12-05) | none | superseded (+0.330 / +0.410 plain / PD) |
| [The third worklist (`a8db8257`, read 2026-12-08)](ml-opt-out/worklists.md#the-third-worklist-a8db8257-read-2026-12-08) | none | superseded (+0.289 / +0.297 plain / PD) |
| [The fourth worklist (`f5237c0c`, read 2026-12-11)](ml-opt-out/worklists.md#the-fourth-worklist-f5237c0c-read-2026-12-11) | none | superseded (+0.237 / +0.203 plain / PD) |
| [The fifth worklist (`a8225c79`, read 2026-12-13)](ml-opt-out/worklists.md#the-fifth-worklist-a8225c79-read-2026-12-13) | none | superseded (+0.188 / +0.176 plain / PD) |
| [The sixth worklist (`7b8296d9`, read 2026-12-14)](ml-opt-out/worklists.md#the-sixth-worklist-7b8296d9-read-2026-12-14) | none | superseded (+0.180 / +0.167 plain / PD) |
| [The seventh worklist (`cc2154cf`, read 2026-12-15)](ml-opt-out/worklists.md#the-seventh-worklist-cc2154cf-read-2026-12-15) | none | superseded (+0.175 / +0.169 plain / PD) |
| [The eighth worklist (`34a5d402`, read 2026-12-16)](ml-opt-out/worklists.md#the-eighth-worklist-34a5d402-read-2026-12-16) | none | superseded (+0.171 / +0.167 plain / PD) |
| [The ninth worklist (`b8a0adab`, read 2026-12-16)](ml-opt-out/worklists.md#the-ninth-worklist-b8a0adab-read-2026-12-16) | none | superseded (+0.168 / +0.164 plain / PD) |
| [The tenth worklist (`d7975402`, read 2026-12-17)](ml-opt-out/worklists.md#the-tenth-worklist-d7975402-read-2026-12-17) | none | superseded (+0.167 / +0.164 plain / PD) |
| [The eleventh worklist (`0a893d26`, read 2026-12-18)](ml-opt-out/worklists.md#the-eleventh-worklist-0a893d26-read-2026-12-18) | none | superseded (+0.163 / +0.161 plain / PD) |
| [The twelfth worklist (`3b7459de`, read 2026-12-18)](ml-opt-out/worklists.md#the-twelfth-worklist-3b7459de-read-2026-12-18) | none | superseded (+0.160 / +0.162 plain / PD) |
| [The thirteenth worklist (`3eea7fdd`, read 2026-12-19)](ml-opt-out/worklists.md#the-thirteenth-worklist-3eea7fdd-read-2026-12-19) | none | superseded (+0.159 / +0.161 plain / PD) |
| [The fourteenth worklist (`34b72969`, read 2026-12-21)](ml-opt-out/worklists.md#the-fourteenth-worklist-34b72969-read-2026-12-21) | none | superseded (+0.154 / +0.158 plain / PD) |
| [The fifteenth worklist (`a2ca0873`, read 2026-12-21)](ml-opt-out/worklists.md#the-fifteenth-worklist-a2ca0873-read-2026-12-21) | none | superseded (+0.153 / +0.158 plain / PD) |
| [The sixteenth worklist (`f2627ded`, read 2026-12-22)](ml-opt-out/worklists.md#the-sixteenth-worklist-f2627ded-read-2026-12-22) | none | superseded (+0.152 / +0.153 plain / PD) |
| [The seventeenth worklist (`1a11529b`, read 2026-12-23)](ml-opt-out/worklists.md#the-seventeenth-worklist-1a11529b-read-2026-12-23) | none | superseded (+0.145 / +0.143 plain / PD) |
| [The eighteenth worklist (`2e3b172b`, read 2026-12-25)](ml-opt-out/worklists.md#the-eighteenth-worklist-2e3b172b-read-2026-12-25) | none | superseded (+0.144 / +0.144 plain / PD) |
| [The nineteenth worklist (`4b21316e`, read 2026-12-26)](ml-opt-out/worklists.md#the-nineteenth-worklist-4b21316e-read-2026-12-26) | none | superseded (+0.142 / +0.144 plain / PD) |
| [The twentieth worklist (`01de4cb5`, read 2026-12-27)](ml-opt-out/worklists.md#the-twentieth-worklist-01de4cb5-read-2026-12-27) | none | current worklist (+0.141 / +0.143 plain / PD) |
| [First lane: the doubled minor rebid (traced 2026-12-02)](ml-opt-out/doubled-minor-rebid.md) | `doubled_rebid_runout` | default on |
| [Worklist item 1 traced: the ladder's doubles (2026-12-02)](ml-opt-out/ladder-doubles.md) | `redoubled_takeout_runout`, `second_double_floor` | default on (five-trump sit); default `Some(18)` |
| [Worklist item 2 traced: the ladder's three-level overbids (2026-12-03)](ml-opt-out/three-level-overbids.md#worklist-item-2-traced-the-ladders-three-level-overbids-2026-12-03) | none | trace only; authored 2026-12-05 |
| [Worklist item 2 authored and shipped: two gates (2026-12-05)](ml-opt-out/three-level-overbids.md#worklist-item-2-authored-and-shipped-two-gates-2026-12-05) | `silent_rebid_length`, `reraise_fit` | default `Some(7)`, `Some(9)` |
| [The two-level double leak: authored (2026-12-05)](ml-opt-out/two-level-doubles.md) | `two_level_double_floor`, `wide_two_level_double_floor`, `passout_overcaller_double_below` | default `Some(15)`, `Some(19)`; closed at `None` |
| [Worklist item 3 traced: bids over their game (2026-12-08)](ml-opt-out/bids-over-their-game.md) | `game_level_fit` | default `Some(10)` (over suit game+) |
| [The doubled artificial bid: traced and authored (2026-12-08)](ml-opt-out/doubled-artificial-bid.md) | `doubled_artificial_runout` | default on |
| [The ladder's three-level doubles: traced and authored (2026-12-08)](ml-opt-out/three-level-doubles.md) | `three_level_double_floor` | default `Some(15)` |
| [The three-level fit: traced and authored (2026-12-08)](ml-opt-out/three-level-fit.md) | `three_level_fit` | knob stays `None`; flip ledger (`Some(10)`) |
| [Two overbids: the minor re-raise and notrump over notrump (2026-12-08)](ml-opt-out/two-overbids.md) | `four_level_minor_raise`, `notrump_overcall_over_notrump` | both default off |
| [Partner's notrump stops their suit: traced and authored (2026-12-08)](ml-opt-out/partner-notrump-stops.md) | `partner_notrump_stops` | default on |
| [Five queued leads: authored (2026-12-11)](ml-opt-out/five-queued-leads.md) | `three_level_double_minor_support`, `three_level_double_shortness`, `game_level_fit_over_five`, `three_level_fit_not_vulnerable`, `trusted_one_notrump_count` | default `Some(3)`, `Some(2)`, on; flip ledger (`Some(9)`); stays `None` (refuted) |
| [The ladder's high-level pass: traced and authored (2026-12-11)](ml-opt-out/high-level-pass.md) | `double_over_our_game`, `high_level_double` | default `Some(14)`, `Some(19)` |
| [The balancing double: traced and authored (2026-12-12)](ml-opt-out/balancing-double.md) | `balancing_double` | default `Some(8)` (flipped 2026-12-12); `american()` moved 1,051 of 400,000, pair `balancing-double-american` read 2026-12-13: plain non-inferior 4/4, PD win 4/4, stands |
| [The free advance: traced and authored (2026-12-12)](ml-opt-out/free-advance.md) | `free_advance` | stays `None` (every arm loses plain, read 2026-12-13) |
| [Follow-up authored (2026-12-13): the jump in our own suit](ml-opt-out/free-advance.md) | `own_suit_preemptive_jump` | default off (flipped 2026-12-13; off won plain and PD 4/4); `american()` moved 136 of 400,000, pair `own-suit-jump-american` read 2026-12-13: plain and PD win 4/4, stands |
| [Shortness is worth a trump: traced and authored (2026-12-13)](ml-opt-out/bids-over-their-game.md#shortness-is-worth-a-trump-traced-and-authored-2026-12-13) | `game_level_fit_shortness` | default `Some(1)` (flipped 2026-12-13; `s1` won plain 4/4, PD 3/4); `american()` identical on 400,000 (`smoke-game-level-fit-shortness`) |
| [The double against the fit: traced and authored (2026-12-13)](ml-opt-out/high-level-pass.md#the-double-against-the-fit-traced-and-authored-2026-12-13) | `high_level_double_fit` | default `Some(8)` (flipped 2026-12-14; `h8` won plain 4/4, PD a loss at ew); `american()` moved 11 of 400,000, pair `high-level-double-fit-american` read 2026-12-14: plain and PD non-inferior 4/4 on 13 boards, no win; kept by jdh8 2026-12-14 as a recorded trade-off |
| [Follow-up authored (2026-12-14): the length gate](ml-opt-out/high-level-pass.md#the-double-against-the-fit-traced-and-authored-2026-12-13) | `high_level_double_fit_their_length` | stays `None` (read 2026-12-14): `t2` loses plain at none, ns and both; `t3` plain non-inferior 4/4, PD a win at ew and both and a loss nowhere; the `Some(3)` option declined by jdh8 2026-12-14, the knob stays opt-in |
| [The advancer's new suit: traced and authored (2026-12-14)](ml-opt-out/advance-new-suit.md) | `advance_new_suit` | default `Some(0)` (flipped 2026-12-14; `a0` won plain 4/4, PD a loss at ns and both); `a1`'s step and `a2` lose plain at ns and both; `american()` identical on 400,000 (`smoke-advance-new-suit`) |
| [The four-level overcall: traced and authored (2026-12-14)](ml-opt-out/four-level-overcall.md) | `four_level_overcall`, `four_level_overcall_five` | default `Some(10)` with `four_level_overcall_five = Some(1)` since 2026-12-15 (jdh8); A/B read 2026-12-15 (`f1` plain +0.0044 / +0.0021 / +0.0068 / +0.0042, PD +0.0027 / +0.0003 / +0.0041 / +0.0018 at none / ns / ew / both; five-card step ns PD -0.0007 ±0.0006); flip smoke identity IDENTICAL on `american()` (`smoke-four-level-overcall-flip`, 400,000 boards, control `f75b986c`); five-card floor A/B `four-level-overcall-five` read 2026-12-15: `q13` plain +0.0005 at ns (win), -0.0009 at ew (loss), -0.0001 at none and both (non-inferior), so `four_level_overcall_five_points` stays `None`. |
| [Three-level bids against a pass: traced and authored (2026-12-16)](ml-opt-out/three-level-new-suit.md) | `preempt_advance_new_suit`, `doubler_new_suit` | default `Some(9)`, `Some(15)` (flipped 2026-12-16, jdh8); A/B `three-level-new-suit` read 2026-12-16: `p9` plain +0.0012 / +0.0011 / +0.0014 / +0.0012 at none / ns / ew / both (win 4/4; PD win at ns, ew and both, non-inferior at none), the step `p6 - p9` a plain loss at none and ew; `d15` plain +0.0013 / +0.0018 / +0.0014 / +0.0018 (plain and PD win 4/4), the step `d15 - d17` a plain win 4/4; `american()` identical on the flip's smoke identity |
| [The overcaller's answer: traced and authored (2026-12-16)](ml-opt-out/three-level-new-suit.md#the-overcallers-answer-traced-and-authored-2026-12-16) | `preempt_advance_rebid` | default `Some(2)` (flipped 2026-12-17, jdh8); A/B `preempt-advance-rebid` read 2026-12-17: `r2` plain +0.0003 / +0.0001 / +0.0004 / +0.0001 at none / ns / ew / both (win 4/4; PD win at none, ns and ew, non-inferior at both), `r1` plain +0.0003 / +0.0001 / +0.0003 / +0.0001 (plain and PD win 4/4), the doubleton step `r2 - r1` non-inferior in every cell on +45 plain / -69 PD IMPs over 325 boards; `american()` identical on 400,000 boards (`smoke-preempt-advance-rebid`, control `09d26d1f`) |
| [The raise on known trumps: traced and authored (2026-12-16)](ml-opt-out/overcall-raise-fit.md) | `overcall_raise_fit`, `overcall_raise_fit_not_vulnerable` | default `Some(10)` (flipped 2026-12-17, jdh8; `american()` identical on 400,000 boards, `smoke-three-flips`); A/B `overcall-raise-fit` read 2026-12-17: `f10` plain +0.0019 / +0.0014 / +0.0022 / +0.0017 at none / ns / ew / both (win 4/4; PD win at none and ew, non-inferior at ns and both), the step `f9 - f10` plain +0.0032 / -0.0014 / +0.0031 / -0.0017 (win where we are not vulnerable, loss where we are; PD loss 4/4); the not-vulnerable split of nine (`overcall_raise_fit_not_vulnerable`) is default `Some(9)` (flipped 2026-12-18, jdh8; `american()` identical on 400,000 boards, `smoke-overcall-raise-nine`, read 2026-12-18); A/B `overcall-raise-fit-split` read 2026-12-18, cells none and ew: plain +0.0037 / +0.0033 (win both), PD -0.0040 / -0.0050 (loss both, recorded); the three-card raise of a jump overcall loses plain again (-710 IMPs on 2,299 boards), so a four-card condition is offered beside it |
| [The two-level raise on known trumps: traced and authored (2026-12-17)](ml-opt-out/two-level-fit.md) | `two_level_fit`, `two_level_fit_doubled` | default `None`; A/B `two-level-fit` read 2026-12-17: `t9` plain +0.0007 / +0.0004 / +0.0010 / +0.0006 at none / ns / ew / both (win at none, ew and both, non-inferior at ns), no flip; the gain is RHO's two-level bid (+1,763 plain IMPs on 1,462 boards) and not RHO's double (+336 on 1,402), so the double is split off as `two_level_fit_doubled` (default `None`); RHO's bid alone, A/B `two-level-fit-bid` read 2026-12-18 (1,638,400 boards/arm/cell): `b9` plain +0.0003 / -0.0000 / +0.0005 / +0.0001 (win at none and ew, non-inferior at ns and both), short of the rule's three wins, so the knob stays `None` and the lane is closed |
| [Opener's double facing a passed opening: traced and authored (2026-12-17)](ml-opt-out/passed-opening-double.md) | `passed_opening_double_floor` | default `Some(18)` (flipped 2026-12-17, jdh8; `american()` identical on 400,000 boards, `smoke-three-flips`); A/B `passed-opening-double` read 2026-12-17: `d18` plain +0.0010 / +0.0016 / +0.0014 / +0.0021 at none / ns / ew / both (plain and PD win 4/4, as does its step from `d15`), the step `d20 - d18` a plain loss at none and ew (-0.0009 / -0.0005; PD win 4/4), the step `d38 - d20` a plain loss 4/4 |
| [The passed-opening double from the two level up: authored (2026-12-17)](ml-opt-out/passed-opening-double.md) | `passed_opening_double_high_floor` | default `None`; A/B `passed-opening-double-high` read 2026-12-18: `h20` plain -0.0003 / +0.0003 / -0.0001 / +0.0007 at none / ns / ew / both (loss at none, win at ns and both, non-inferior at ew; PD win 4/4), so the knob stays `None`; the loss is the doubles partner leaves in where we are not vulnerable |
| [The preference to opener's first suit: traced and authored (2026-12-17)](ml-opt-out/responder-preference.md) | `responder_preference` | default `Some(0)` (flipped 2026-12-17, jdh8; `american()` identical on 400,000 boards, `smoke-three-flips`); A/B `responder-preference` read 2026-12-17: `p0` plain +0.0005 / +0.0007 / +0.0004 / +0.0007 at none / ns / ew / both, `p1` +0.0003 / +0.0007 / +0.0003 / +0.0006 (both plain and PD win 4/4), the step `p0 - p1` a plain win at none and ew and non-inferior at ns and both |
| [Responder's retreat to opener's minor: authored (2026-12-17)](ml-opt-out/responder-preference.md#responder-minor-retreat-over-1nt-authored-2026-12-17) | `responder_minor_retreat` | default `None`; A/B `responder-minor-retreat` read 2026-12-18: `r10` plain +0.0000 / +0.0001 / +0.0001 / +0.0001 and `r8` plain +0.0000 / +0.0001 / +0.0000 / +0.0001 at none / ns / ew / both (non-inferior 4/4 on both arms without a worst-cell win), so the knob stays `None`; the one clear loser is retreating to `2♣` into a three-card club suit (-147 plain / -235 PD on 71 boards for `r10`, -87 / -149 on 31 for `r8`). |
| [The bust jump to three on shortness: authored (2026-12-17)](ml-opt-out/two-level-fit.md#shortness-jump-to-three-after-a-one-level-overcall-authored-2026-12-17) | `two_level_fit_jump_shortness` | default `None`; unmeasured, and its A/B `two-level-fit-jump` never runs: it was held on `two_level_fit` becoming the default, which `two-level-fit-bid` refused 2026-12-18 |
| [The doubled Stayman after our `1NT` overcall: authored (2026-12-17)](ml-opt-out/doubled-artificial-bid.md#doubled-stayman-over-1nt-overcalls-authored-2026-12-17) | `defense.nt_overcall_stayman_doubled` (a book knob, so `american()` moves too) | default `true` (flipped 2026-12-18, jdh8); A/B `nt-overcall-stayman-doubled` read 2026-12-18 (819,200 boards a cell): ladder plain +0.0009 / +0.0012 / +0.0009 / +0.0011 at none / ns / ew / both (plain and PD win 4/4), `american()` plain +0.0001 / +0.0002 / +0.0001 / +0.0002 (win at ns and both, non-inferior at none and ew) |
| [The one-level advance: traced and authored (2026-12-18)](ml-opt-out/advance-new-suit.md#the-one-level-advance-traced-and-authored-2026-12-18) | `advance_one_level`, `advance_one_level_support` | default `Some(5)` / `2` (flipped 2026-12-19, jdh8, over the rule's `Some(4)`; identity run `smoke-four-flips`: `american()` IDENTICAL on 400,000 boards, read 2026-12-20); A/B `advance-one-level` read 2026-12-19 (819,200 boards a cell): all four arms win plain 4/4; `o4` plain +0.0029 / +0.0030 / +0.0024 / +0.0025 at none / ns / ew / both (PD loss at ew and both), `o5` +0.0023 / +0.0027 / +0.0022 / +0.0025 (PD win 4/4), the step `o4 - o5` plain +0.0006 / +0.0003 / +0.0003 / -0.0000 (win at none, non-inferior elsewhere; PD loss 4/4); the pre-registered rule proposed `Some(4)`; a four-card suit with a doubleton in partner's suit loses plain by itself (3,071 boards, -800 / -5,777) |
| [The four-card advance with shortness: authored (2026-12-19)](ml-opt-out/advance-new-suit.md#the-four-card-advance-with-shortness-authored-2026-12-19) | `advance_one_level_four_support` | default `Some(1)` on 9+ HCP (flipped 2026-12-21, jdh8, see the next row; `None` when this A/B was read); A/B `advance-one-level-four` read 2026-12-20 (819,200 boards a cell): `f1` plain +0.0004 / +0.0003 / +0.0003 / +0.0001 at none / ns / ew / both (win at none, ns, ew; non-inferior at both), PD −0.0002 / −0.0004 / −0.0004 / −0.0006 (loss at ns, ew, both), short of the 4/4 plain rule, so the knob stays `None`, a recorded opt-in; the gain is games after the raise (4M 136 boards, +328 / +160), the PD cost the 1M and 2M partscores (797 boards, −58 / −1,941) |
| [The four-card advance on 9+ HCP: authored (2026-12-20)](ml-opt-out/advance-new-suit.md#the-four-card-advance-on-9-hcp-authored-2026-12-20) | `advance_one_level_four_hcp` | default `9`, with `advance_one_level_four_support = Some(1)` (both flipped 2026-12-21, jdh8, the PD loss a recorded trade-off; identity run `smoke-three-flips`: `american()` IDENTICAL on 400,000 boards, read 2026-12-21); A/B `advance-one-level-four-hcp` read 2026-12-21 (`base` vs `h9`, 3,276,800 boards a cell): plain +0.0002 / +0.0002 / +0.0001 / +0.0002 at none / ns / ew / both (win 4/4), PD −0.0000 / −0.0000 / −0.0002 / −0.0002 (non-inferior at none and ns, loss at ew and both, recorded), so `advance_one_level_four_support = Some(1)` with a floor of `9` was proposed and flipped 2026-12-21; the gain is our games (353 boards, +1,601 / +1,232), the PD cost the 1M and 2M partscores (1,926 boards, −206 / −4,131) |
| [Three-level overcalls over a two-level response: traced and authored (2026-12-18)](ml-opt-out/fourth-seat-overcalls.md) | `three_level_overcall_six`, `three_level_jump_overcall` | default `Some(9)`, `Some(6)` (`Some(9)` and `Some(7)` flipped 2026-12-19, the jump to `Some(6)` 2026-12-21, jdh8; identity run `smoke-three-flips`: `american()` IDENTICAL on 400,000 boards, read 2026-12-21; identity run `smoke-four-flips`: `american()` IDENTICAL on 400,000 boards, read 2026-12-20); A/B `three-level-overcall` read 2026-12-19 (1,638,400 boards a cell): `s9` plain +0.0009 / +0.0008 / +0.0012 / +0.0008 at none / ns / ew / both (win 4/4; PD win at none and ew, non-inferior at ns and both), `j7` +0.0002 / +0.0002 / +0.0003 / +0.0002 (win 4/4; PD win or non-inferior), `j6` +0.0003 / -0.0003 / +0.0009 / +0.0001 with the step `j6 - j7` a plain loss at ns; `Some(9)` and `Some(7)` were proposed; the six-card jump loses over their `1NT` opening (1,765 boards, -2,639 / -4,190) and gains over a suit opening (4,421, +2,740 / +806); the jump now takes seven cards over their `1NT` whatever the knob says, and A/B `three-level-jump-six` read 2026-12-21 (3,276,800 boards a cell): `j6` plain +0.0005 / +0.0003 / +0.0008 / +0.0005 at none / ns / ew / both (win 4/4), PD +0.0003 / −0.0000 / +0.0006 / +0.0001 (win at none and ew, non-inferior at ns and both), so `Some(6)` was proposed and flipped 2026-12-21; the gain is their slams stopped in game (1,888 boards, +9,247 / +8,958), the cost our doubled contracts (828 boards, −3,353 / −3,764) |
| [The strong overcall over their 1NT response: traced and authored (2026-12-18)](ml-opt-out/fourth-seat-overcalls.md#the-strong-overcall-over-their-1nt-response-traced-and-authored-2026-12-18) | `strong_overcall_over_notrump` | default `false`; A/B `strong-overcall-over-notrump` read 2026-12-19 (819,200 boards a cell): `on` plain +0.0002 / +0.0002 / +0.0001 / +0.0000 at none / ns / ew / both (non-inferior 4/4 on both scorers, no win), so the knob stays `false`, a recorded opt-in; it gains where LHO passes the overcall (576 boards, +767 / -115) and gives it back to the overcaller's unauthored re-entry double (85 boards, -329 / -171); closed 2026-12-19 (jdh8), no follow-up |
| [The vulnerable five-card overcall over a one-level response: traced and authored (2026-12-21)](ml-opt-out/fourth-seat-overcalls.md#the-vulnerable-five-card-overcall-over-a-one-level-response-traced-and-authored-2026-12-21) | `sandwich_overcall_five_vulnerable` | default `Some(14)` (flipped 2026-12-21, jdh8; identity run `smoke-two-ladder-flips`: `american()` IDENTICAL on 400,000 boards, read 2026-12-22; `None` when this A/B was read); at the anchor `34b72969` the ladder's five-card two-level overcall after `(1x) - (1y)` loses to the net's pass when vulnerable (1,763 boards, +1,148 / +3,982 for the net) and gains plain when not (1,500, −482 / +1,617); A/B `sandwich-overcall` read 2026-12-21 (`base`, `v14`, `v12`, 819,200 boards a cell): `v14` plain +0.0029 / +0.0040 at ns / both (win 2/2), PD +0.0120 / +0.0137 (win 2/2); the step `v12` − `v14` (12 and 13 HCP bidding) plain −0.0003 / −0.0006 (non-inferior at ns, loss at both), PD −0.0013 / −0.0018 (loss 2/2), so `Some(14)` was proposed and flipped 2026-12-21; the gain is our own contracts avoided (5,428 boards, +9,460 / +29,036); every HCP class from 10 to 13 gains from the pass, A/B `sandwich-overcall-16` read 2026-12-22 (`base` at 14, `v16`, 3,276,800 boards a cell, cells ns, both): `v16` plain −0.0005 / −0.0006 (loss 2/2), PD −0.0006 / −0.0005 (loss 2/2) on 0.09% fired; both 14 and 15 HCP lose, so `Some(14)` stays and the lane closes |
| [Opener's reopening double at the three level: traced and authored (2026-12-18)](ml-opt-out/ladder-doubles.md#openers-reopening-double-at-the-three-level-traced-and-authored-2026-12-18) | `reopening_double_floor` | default `Some(15)` (flipped 2026-12-19, jdh8; identity run `smoke-four-flips`: `american()` IDENTICAL on 400,000 boards, read 2026-12-20); A/B `reopening-double` read 2026-12-19 (819,200 boards a cell): `r15` plain +0.0013 / +0.0007 / +0.0014 / +0.0006 at none / ns / ew / both (win 4/4; PD non-inferior at none and ew, loss at ns and both, recorded), so `Some(15)` was proposed; partner's floor `3NT` answer is the weak spot (vulnerable 194 boards, -636 / -1,803) |
| [Two follow-ups to the passed-opening double's high floor: authored (2026-12-18)](ml-opt-out/passed-opening-double.md#two-follow-ups-to-the-high-floor-authored-2026-12-18) | `passed_opening_double_high_length`, `passed_opening_double_high_floor_vulnerable` | default `Some(3)` / `Some(20)` (the length cap flipped 2026-12-19, jdh8; identity run `smoke-two-flips`: `american()` IDENTICAL on 400,000 boards, read 2026-12-21; the vulnerable floor flipped 2026-12-21, jdh8, after the joint A/B; identity run `smoke-three-flips`: `american()` IDENTICAL on 400,000 boards, read 2026-12-21); A/B `passed-opening-double-length` read 2026-12-19 (1,638,400 boards a cell): `l3` plain +0.0003 / +0.0005 / +0.0006 / +0.0008 at none / ns / ew / both (plain and PD win 4/4); `v20` plain +0.0005 / +0.0008 at ns / both (plain and PD win 2/2), so `Some(3)` and `Some(20)` are both proposed; 408 of `v20`'s 1,927 boards are `l3`'s and carry +1,729 of its +2,195 plain IMPs, and net of them `v20` is +0.0001 / +0.0002 (non-inferior, no win), so a joint A/B is owed before `v20` flips beside `l3`; 704 of `l3`'s 934 boards (+2,780 plain / +6,728 PD) are their bid in our opened suit, nearly all `1m - - (X) - (2m) - - X`, a takeout double of their natural `2m`; A/B `passed-opening-double-joint` read 2026-12-21 (`l3` against `l3v20`, 3,276,800 boards a cell): plain +0.0001 / +0.0002 at ns / both (win 2/2), PD +0.0015 / +0.0017 (win 2/2), so `Some(20)` was proposed beside `Some(3)` and flipped 2026-12-21; a void or singleton in their suit at the two level loses (530 boards, −1,157 / −385) |
| [The short holding at the two level: authored (2026-12-21)](ml-opt-out/passed-opening-double.md#the-short-holding-at-the-two-level-authored-2026-12-21) | `passed_opening_double_high_floor_short` | default `Some(1)` (flipped 2026-12-21, jdh8; identity run `smoke-two-ladder-flips`: `american()` IDENTICAL on 400,000 boards, read 2026-12-22; `None` when this A/B was read); void or singleton in their two-level suit lost under the floor (530 boards, −1,157 / −385); A/B `passed-opening-double-short` read 2026-12-21 (`base`, `s1`, 3,276,800 boards a cell, fresh seed): plain +0.00014 / +0.00018 at ns / both (win 2/2, +471 / +584 IMPs on 286 / 299 boards), PD +0.00002 / +0.00002 (non-inferior 2/2, flat), so `Some(1)` was proposed and flipped 2026-12-21 |
| [Four cards of our own for the overcall raise: authored (2026-12-18)](ml-opt-out/overcall-raise-fit.md#four-cards-of-our-own-authored-2026-12-18) | `overcall_raise_fit_support` | default `Some(4)` (flipped 2026-12-19, jdh8, on the PD guard, the plain gain not established; identity run `smoke-two-flips`: `american()` IDENTICAL on 400,000 boards, read 2026-12-21); A/B `overcall-raise-support` read 2026-12-19 (1,638,400 boards a cell, cells none and ew): `s4` plain +0.0001 / +0.0001 (non-inferior both), PD +0.0015 / +0.0016 (win both), the rule's second route, so `Some(4)` is proposed; the plain gain is a third of the prediction; by partner's jump: `2♠` +825 plain / +3,792 PD on 2,360 boards, `2♥` -238 / +990 on 1,787, `2♦` -187 / +360 on 762 |
| [The raise over RHO's raise: traced and authored (2026-12-22)](ml-opt-out/overcall-raise-fit.md#the-raise-over-rhos-raise-traced-and-authored-2026-12-22) | `overcall_raise_over_raise` | default `Some(3)` (flipped 2026-12-23, jdh8; identity run `smoke-raise-and-rebid-flips`: `american()` IDENTICAL on 400,000 boards, read 2026-12-23; `None` when this A/B was read); at the anchor `f2627ded` the net raises partner's two-level overcall over RHO's raise (`(1♠) 2♥ (2♠) 3♥`) where the ladder passes on four cards (302 boards, +825 / +841 plain / PD), three cards (286, +463 / +440) and five (51, +42 / -9), while RHO's new suit is negative (264, -69 / -196). A/B `overcall-raise-over-raise` read 2026-12-23 (`base`, `s4`, `s3`, 819,200 boards a cell, four cells): `s4` plain +0.0019 / +0.0020 / +0.0024 / +0.0021 at none / ns / ew / both (plain and PD win 4/4); the step `s3 - s4` plain +0.0015 / +0.0008 / +0.0019 / +0.0013 (win 4/4), PD +0.0009 / -0.0003 / +0.0013 / +0.0008 (win 3/4, non-inferior at ns), so `Some(3)` is proposed; the predicate also fires over opener's rebid of his suit (`(1x) - (1NT) 2z (2x) 3z`; 18% of `s4`'s boards, 21% of the step's, where the three-card raise is -45 / -1,195 on 1,205 boards), a doc/code discrepancy settled 2026-12-23 by jdh8: the predicate stays as measured and the wording now says RHO's two of the opening suit, responder's raise or opener's rebid; narrowed the same evening after the seventeenth anchor's worst boards: `overcall_raise_over_rebid`, default `Some(4)`, is the count over opener's rebid (priced off the same A/B against the shipped `Some(3)`: plain +0.00004 / -0.00005 / -0.00001 / -0.00010 at none / ns / ew / both, non-inferior 4/4, PD +0.00042 / +0.00016 / +0.00039 / +0.00014; `None`, the whole form dropped, is plain -0.00018 to -0.00031); identity run `smoke-raise-over-rebid`: `american()` IDENTICAL on 400,000 boards, read 2026-12-24 |
| [Opener's six-card rebid: traced and authored (2026-12-22)](ml-opt-out/free-notrump-rebid.md#openers-six-card-rebid-traced-and-authored-2026-12-22) | `free_notrump_suit_rebid` | default `Some(6)` (flipped 2026-12-23, jdh8; identity run `smoke-raise-and-rebid-flips`: `american()` IDENTICAL on 400,000 boards, read 2026-12-23; `None` when this A/B was read); at the anchor `f2627ded` opener rebids a six-card suit at the two level over responder's free `1NT` (`1♦ (1♠) 1NT - 2♦`) where the ladder passes on 195 boards, +205 / +418 plain / PD (both 106, +119 / +245; none 89, +86 / +173). A/B `free-notrump-rebid` read 2026-12-23 (`base`, `r6`, 1,638,400 boards a cell, four cells): `r6` plain +0.0004 / +0.0008 / +0.0003 / +0.0008 at none / ns / ew / both, PD +0.0006 / +0.0011 / +0.0006 / +0.0011 (plain and PD win 4/4; +3,798 / +5,550 IMPs on 3,361 boards), so `Some(6)` is proposed; 2,451 boards end in two of the suit against `base`'s `1NT` (+3,480 / +5,292); no suit, length, HCP band or overcall is negative plain |
| [The vulnerable balancing overcall over their 1NT: traced and authored (2026-12-22)](ml-opt-out/fourth-seat-overcalls.md#the-vulnerable-balancing-overcall-over-their-1nt-traced-and-authored-2026-12-22) | `balancing_overcall_over_notrump_vulnerable` | default `Some(6)` (flipped 2026-12-23, jdh8; identity run `smoke-balancing-flips` read 2026-12-23: `american()` MOVED on 23 of 400,000 boards, none of them after `(1NT) - -`, so this knob did not move it and the pair was `balancing_double_over_raise`'s; `None` when this A/B was read); at the anchor `f2627ded` the ladder's two-level balancing overcall over `(1NT) - -` loses to the net's pass when vulnerable (383 boards, +567 / +2,097 plain / PD: five cards 322, +470 / +1,766; six cards 59, +86 / +305) and gains plain when not (369, -155 / +1,016). A/B `balancing-over-notrump` read 2026-12-23 (`base`, `l6`, `l7`, 819,200 boards a cell, cells ns and both): `l6` plain +0.0003 / +0.0018 at ns / both, PD +0.0055 / +0.0072 (plain and PD win 2/2; +1,781 / +10,475 IMPs on 1,155 boards a cell); the step `l7 - l6` plain -0.0002 / +0.0002 (loss at ns, win at both), PD +0.0007 / +0.0012, so `Some(6)` is proposed; the ns plain gain is thin (+277 +-229 IMPs) and is all 5332 (+542 on 472 boards; other five-card shapes -260 on 679) |
| [The double after their raise is passed out: traced and authored (2026-12-22)](ml-opt-out/balancing-double.md#the-double-after-their-raise-is-passed-out-traced-and-authored-2026-12-22) | `balancing_double_over_raise` | default `Some(11)` (flipped 2026-12-23, jdh8; identity run `smoke-balancing-flips` read 2026-12-23: `american()` MOVED on 23 of 400,000 boards, all at the advancer's first call over the net's own double of `(1M) - (2M) - -`; the `american()` pair `balancing-double-over-raise-american` read 2026-12-23 (pueue 20, 148 boards in four cells, all at the advancer's give-back): the flip scores plain -54 / -165 / -99 / -67 IMPs at none / ns / ew / both (non-inferior 4/4, below zero at ns and ew), PD +39 / -90 / -92 / -61; keep-or-revert is jdh8's; `None` when this A/B was read); at the anchor `f2627ded` the net doubles `(1♥) - (2♥) - -` where the ladder passes on 155 boards, +218 / +139 plain / PD (none 115, +181 / +170; both 40, +37 / -31), led by 4333 hands (95, +172 / +118). A/B `balancing-double-over-raise` read 2026-12-23 (`base`, `d11`, 1,638,400 boards a cell, four cells): `d11` plain +0.0007 / +0.0001 / +0.0008 / -0.0000 at none / ns / ew / both (win at none and ew, non-inferior at ns and both), PD +0.0010 / -0.0005 / +0.0013 / -0.0005 (win at none and ew, loss at ns and both, recorded; +2,721 / +2,150 IMPs on 4,048 boards), the rule's second branch, so `Some(11)` is proposed; vulnerable, the double of their spade raise loses (1,046 boards, -445 / -1,663) and of their heart raise gains plain (972, +637 / +0); the 11-HCP singleton class loses plain (162, -331 / +146) |
| [The give-back facing the double of their raise: knob authored (2026-12-23)](ml-opt-out/balancing-double.md#the-give-back-facing-the-double-of-their-raise-knob-authored-2026-12-23) | `balancing_double_over_raise_give_back` | default `true` (byte-identical); `false` keeps the double and lets advancer jump to game on 11 points, not 14 (`AQ93.842.K93.Q84` bids `4♠` over `(1♥) - (2♥) - - X -`). The give-back alone cost `american()` -385 / -204 plain / PD IMPs on 148 boards of 6,553,600. A/B `balancing-double-give-back` read 2026-12-24 (`nogb - base`, ladder, 1,638,400 boards a cell, four cells): plain non-inferior 4/4 but -397 +-446 IMPs pooled by deal on 339 boards, PD -1,217 +-598 (loss 4/4); the opposite sign to `american()`, because 291 of the 339 face a double the knob added. Second branch: the give-back stays on. Decided 2026-12-25 (jdh8): `balancing_double_over_raise = Some(11)` is kept with the recorded `american()` loss (0.00006 IMPs/board pooled) |
| [Opener's redouble of the reopening double: traced and authored (2026-12-22)](ml-opt-out/ladder-doubles.md#openers-redouble-of-the-reopening-double-traced-and-authored-2026-12-22) | `opener_redouble` | default `Some(19)` (flipped 2026-12-23, jdh8; identity run `smoke-opener-redouble-flip`: `american()` IDENTICAL on 400,000 boards, read 2026-12-23; `None` when these A/Bs were read); at the anchor `f2627ded` opener redoubles `1♦ - - (X)` on 18 HCP or more where the ladder passes on 89 boards, +147 / +217 plain / PD (both 46, +85 / +94; none 43, +62 / +123). A/B `opener-redouble` read 2026-12-23 (`base`, `x18`, 1,638,400 boards a cell, four cells): `x18` plain +0.00020 / +0.00014 / +0.00024 / +0.00020 at none / ns / ew / both (win 3/4, non-inferior at ns), PD +0.00004 / +0.00006 / -0.00004 / +0.00000 (non-inferior 4/4, no win), so the knob stays `None`, a recorded opt-in; the whole plain gain is the redouble passed out (216 of 833 boards, +1,402 / -117; the rest -136 / +218); 18 HCP is +193 / -123 on 358 boards and three- or four-card openings -105 / -196 on 70; a 19-HCP or five-card form and partner's calls after the redouble were offered as the follow-up; A/B `opener-redouble-19` read 2026-12-23, at jdh8's request (`base`, `x19`, 3,276,800 boards a cell, four cells, fresh seed): `x19` plain +0.00012 / +0.00012 / +0.00013 / +0.00019 at none / ns / ew / both (win 4/4), PD -0.00001 / +0.00007 / -0.00003 / +0.00006 (win at ns and both, non-inferior at none and ew; +1,809 / +288 IMPs on 825 boards), so `Some(19)` was proposed and flipped 2026-12-23; the whole plain gain is again the redouble passed out (202 boards, +1,792 / -126; the rest +17 / +414); three- or four-card openings -118 / -185 on 70 |
| [The raise over RHO's cue-bid: traced and authored (2026-12-23)](ml-opt-out/overcall-raise-fit.md#the-raise-over-rhos-cue-bid-traced-and-authored-2026-12-23) | `overcall_raise_over_cue` | default `None`; at the anchor `1a11529b` the net makes the cheapest raise of partner's direct overcall over RHO's cue-bid of it (`(1♥) 1♠ (2♠) 3♠`, `(1♠) 2♥ (3♥) 4♥`) where the ladder passes on 196 boards, +588 / +403 plain / PD (four cards 128, +341 / +231; five or more 62, +179 / +109). A/B `overcall-raise-over-cue` (`base`, `c4`, 1,638,400 boards a cell, four cells) read 2026-12-24: `c4` loses plain at none, ns and both (-0.0006 / -0.0020 / -0.0000 / -0.0017 +-0.0004 at none / ns / ew / both; PD a loss 4/4), stays `None`. The loss is the four-card raise to the four level over a two-level overcall (4,439 boards, -8,949 / -11,524), doubled where `base` left them in a partscore or `3NT`; the three-level raise over a one-level overcall is +0.00020 +-0.00009 plain pooled (1,462 boards, +1,298 / +729) and the four-level raise on five or more +0.00006 +-0.00006, a post hoc split owed a fresh seed. Narrowed 2026-12-24: `overcall_raise_over_cue_four` (default `Some(5)`, inert while the parent is `None`) is the four-level count; A/B `overcall-raise-over-cue-three` (`base`, `c45`, 1,638,400 boards a cell, four cells) read 2026-12-24: plain win at none, ew and both (+0.00034 / +0.00055 / +0.00024), flat at ns (+0.00006 +-0.00020; pooled with the first run's same split +0.00005 +-0.00015), PD win at none and ew, non-inferior at ns and both; +1,939 +-1,323 / +934 +-1,338 pooled by deal. Third branch of the rule: stays `None`, the lane is closed (jdh8, 2026-12-25); the three-level raise carries the gain (1,333 boards, +1,753 / +1,221), the four-level raise is flat (670, +209 / -267) |
| [The raise over their raised weak two: traced and authored (2026-12-23)](ml-opt-out/overcall-raise-fit.md#the-raise-over-their-raised-weak-two-traced-and-authored-2026-12-23) | `overcall_raise_over_weak_two_raise` | default `Some(4)` (flipped 2026-12-24, jdh8; identity run `smoke-preempt-flips` read 2026-12-24: none of its 168 moved `american()` auctions is in this auction; `None` when this A/B was read); at the anchor `1a11529b` the net raises partner's two-level overcall of their weak two to three over RHO's raise (`(2♦) 2♠ (3♦) 3♠`) where the ladder passes on 119 boards, +381 / +207 plain / PD (three cards 67, +253 / +169; four 50, +126 / +44). A/B `overcall-raise-over-weak-two-raise` (`base`, `s4`, `s3`, 1,638,400 boards a cell, four cells) read 2026-12-24: `s4` wins plain 4/4 (+0.0005 / +0.0002 / +0.0004 / +0.0001 at none / ns / ew / both; PD +0.0002 / -0.0001 / +0.0001 / -0.0002, win at none, non-inferior at ns and ew, loss at both, recorded; +2,002 / +151 IMPs on 952 boards), `s3` wins plain only at none and ew (non-inferior at ns and both), so the rule's second branch proposes `Some(4)`; the flip is jdh8's and owes the identity run. The three-card step `s3 - s4` is +0.0003 / -0.0000 / +0.0003 / -0.0000 plain and a PD loss 4/4 (+796 / -2,847 on 1,511 boards); under 7 HCP it loses on both scorers (559, -623 / -2,103) |
| [The double after their preempt is passed out: traced and authored (2026-12-23)](ml-opt-out/balancing-double.md#the-double-after-their-preempt-is-passed-out-traced-and-authored-2026-12-23) | `balancing_double_over_weak_two`, `balancing_double_over_three` | `balancing_double_over_weak_two` default `Some(10)` (flipped 2026-12-24, jdh8; identity run `smoke-preempt-flips` read 2026-12-24: `american()` MOVED on 168 of 400,000 boards, all at the advancer's first call over the net's own double of `P* (2x) - -`, the give-back; the `american()` pair `balancing-double-over-weak-two-american` read 2026-12-26, `base - flip` on 1,430 boards: plain +0.00023 / -0.00043 / +0.00027 / -0.00020 at none / ns / ew / both, a win where we are not vulnerable and a loss at ns, PD +0.00057 / +0.00003 / +0.00049 / +0.00007, pooled by deal -190 +-910 / +1,887 +-1,004 IMPs, the rule's "anything else" branch, keep-or-revert is jdh8's; the whole plain loss is `3NT` given up for a three-level minor, 207 boards, -769 / -658, and the leave-in is the gain, 418 boards, +789 / +1,547), `balancing_double_over_three` default `Some(12)` (flipped 2026-12-25, jdh8, in the singleton-or-void form; identity run `smoke-three-level-balancing-double` read 2026-12-26: `american()` IDENTICAL on 400,000 boards; held 2026-12-24 for that form on a fresh seed: `balancing_double_over_three_shortness`, default `1`, inert while the parent is `None`; A/B `balancing-double-over-three-short`, `base`, `t12s`, 1,638,400 boards a cell, four cells, read 2026-12-24: `t12s` wins plain 4/4, +0.00033 / +0.00025 / +0.00034 / +0.00030 at none / ns / ew / both, PD non-inferior 4/4, +1,994 +-622 / -176 +-540 IMPs pooled by deal on 686 boards; first branch, `Some(12)` with the shortness at 1 proposed and flipped 2026-12-25); both `None` when this A/B was read; at the anchor `1a11529b` the net doubles `(2x) - -` on 10 or 11 HCP with the shape where the ladder passes on 134 boards, +330 / -86 plain / PD, and `(3x) - -` on 12 to 14 HCP on 58 boards, +218 / +34. A/B `balancing-double-over-preempt` (`base`, `w10`, `t12`, 1,638,400 boards a cell, four cells) read 2026-12-24: `w10` wins plain 4/4 (+0.0016 / +0.0011 / +0.0015 / +0.0011 at none / ns / ew / both; PD -0.0001 / +0.0002 / -0.0006 / -0.0003, a loss at ew, recorded; +8,685 / -1,341 IMPs on 6,867 boards), so `Some(10)` is proposed; the double itself is +8,968 / -2,045 on 6,196 boards (their weak two doubled and passed out 2,245, +3,605 / +0; a void or singleton 2,104, +3,933 / +1,610; a doubleton 4,092, +5,035 / -3,655) and the give-back on `base`'s own doubles -283 / +704 on 671 (vulnerable 454, -600 / +18). `t12` wins plain at none, ns and ew and is non-inferior at both (+0.0005 / +0.0002 / +0.0005 / +0.0001), PD a loss 4/4 (-0.0004 / -0.0006 / -0.0006 / -0.0008; +2,129 / -3,749 on 1,698 boards), the rule's second branch, so `Some(12)` is proposed with the PD loss flagged; its plain gain is the void or singleton hands (591, +1,664 / -194), the doubletons are +465 / -3,555 on 1,107. Both flips are jdh8's; a flip of the weak-two knob owes the identity run and, if MOVED, the `american()` pair (the advancer's give-back binds on the net's double) |
| [The notrump give-back facing the double of their weak two: knob authored and queued (2026-12-26)](ml-opt-out/balancing-double.md#the-notrump-give-back-facing-the-double-of-their-weak-two-knob-authored-and-queued-2026-12-26) | `balancing_double_over_weak_two_notrump_give_back` | default `false` (flipped 2026-12-26, jdh8; `true` and byte-identical when authored); `false` lets advancer bid `3NT` on 13 HCP, not 16, facing the double of `P* (2x) - -`, four of a major still asking 14 points (`K93.KJ4.AQ93.J42` bids `3NT` over `(2♥) - - X -`). `3NT` given up for a three-level minor was -769 / -658 plain / PD IMPs on 207 boards of 6,553,600 on `american()` and -503 / -500 on 86 on the ladder. A/B `weak-two-notrump-give-back` (both arms vs BBA, `abase` / `anong` and `lbase` / `lnong`, 819,200 boards a cell, four cells) read 2026-12-26, `nong - base` pooled by deal: ladder +708 +-343 / +528 +-380 plain / PD IMPs on 197 boards, plain positive in every cell (+91 / +217 / +117 / +283 at none / ns / ew / both); `american()` +136 +-251 / -51 +-299 on 128 boards (+55 / -17 / +73 / +25), a wash. Rule's second branch: `false` was proposed with `american()`'s wash the recorded trade-off, and jdh8 flipped it 2026-12-26 (default now `false`; he kept `balancing_double_over_weak_two = Some(10)` in the same answer); identity run `smoke-weak-two-notrump-give-back-flip` read 2026-12-27: `american()` MOVED on 36 of 400,000 boards, all the advancer's `3NT` over `(2x) - - X -` |
| [The raise to four over RHO's four-level bid: traced and authored (2026-12-24)](ml-opt-out/overcall-raise-fit.md#the-raise-to-four-over-rhos-four-level-bid-traced-and-authored-2026-12-24) | `overcall_raise_over_four`, `overcall_raise_over_four_hcp` | default `Some(4)` with the floor at `7` (flipped 2026-12-26, jdh8, the form `h7` at every vulnerability; identity run `smoke-overcall-raise-over-four-flip` read 2026-12-26: `american()` IDENTICAL on 400,000 boards; `None` and `0` when the A/Bs below were read); at the anchor `1a11529b` the net raises partner's major to four over RHO's four-level suit bid on 126 boards (+630 / +477 plain / PD); A/B `overcall-raise-over-four` (`base`, `s4`, `s3`, 1,638,400 boards a cell, four cells) read 2026-12-25: `s4` wins plain only where we are not vulnerable (+0.0008 / -0.0011 / +0.0018 / -0.0001 +-0.0004 at none / ns / ew / both; PD +0.0003 / -0.0018 / +0.0011 / -0.0008), `s3` loses plain at none, ns and both, and the step `s3 - s4` loses 4/4; third branch, stays `None`. The loss is the raise on 0 to 6 HCP that ends in four of the major doubled (1,422 boards, -6,371 / -7,042); 7 HCP or more is positive plain in every cell (2,610, +6,349 / +3,872, a post-hoc slice). Follow-up taken 2026-12-26 (jdh8): `overcall_raise_over_four_hcp` (default `0`, inert while the parent is `None`) authored; A/B `overcall-raise-over-four-hcp` (`base`, `s4`, `h7`) queued 2026-12-26 measured the 7 HCP floor and re-tested the not-vulnerable form as `s4` at none and ew; read 2026-12-26: `h7` plain +0.0011 / +0.0003 / +0.0017 / +0.0010 at none / ns / ew / both (+-0.0003; PD +0.0007 / -0.0002 / +0.0010 / +0.0004), a win at none, ew and both and non-inferior at ns, so not 4/4; `s4` replicated (+0.0007 / -0.0012 / +0.0019 / -0.0002); `h7 - s4` wins plain at none, ns and both, not at ew (-0.0002). Rule's second branch: the not-vulnerable form with the floor at 0 is proposed (this seed +4,156 / +1,987 plain / PD), its vulnerability gate unauthored; flagged beside it, `h7` at every vulnerability pools to +6,509 / +3,178 and is non-inferior 4/4. jdh8 picked `h7` at every vulnerability (2026-12-26, "the simplest"); ns short of a win is the recorded trade-off |
| [The double of their four-major opening: traced and authored (2026-12-24)](ml-opt-out/high-level-pass.md#the-double-of-their-four-major-opening-traced-and-authored-2026-12-24) | `four_major_opening_double` | default `Some(15)` (flipped 2026-12-26, jdh8; identity run `smoke-ladder-double-flips` read 2026-12-26: `american()` IDENTICAL on 400,000 boards; `None` when this A/B was read); at the anchor `1a11529b` the net doubles `P* (4♥)` or `P* (4♠)` in the direct seat on 76 boards (+370 / +57 plain / PD); A/B `four-major-opening-double` (`base`, `d15`, `d13`, 1,638,400 boards a cell, four cells) read 2026-12-25: `d15` wins plain 4/4 (+0.0008 / +0.0001 / +0.0013 / +0.0003 at none / ns / ew / both; pooled by deal +4,142 +-974 IMPs on 1,843 boards), PD flat (-0.00003 / -0.00006 / +0.00005 / -0.00005, a tool loss at ns and both, recorded); `d13` is non-inferior at ns, so the second branch: `Some(15)` is proposed, the flip is jdh8's. Every divergent board is the double where `base` passes, and it is passed out on all but 22; the gain grows with our length in their suit (three or more +3.87 IMPs a board, a singleton or void +1.33). The 13 and 14 HCP step is +1,132 +-929 pooled and loses on a singleton or void (-284 on 613) |
| [Opener's reopening double at the one level: traced and authored (2026-12-24)](ml-opt-out/ladder-doubles.md#openers-reopening-double-at-the-one-level-traced-and-authored-2026-12-24) | `opener_reopening_double` | default `Some(2)` (flipped 2026-12-26, jdh8; identity run `smoke-ladder-double-flips` read 2026-12-26: `american()` IDENTICAL on 400,000 boards; `None` when this A/B was read); at the anchor `1a11529b` the net reopens `1x (1y) - -` with a double on 155 boards (+319 / +201 plain / PD); A/B `opener-reopening-double` (`base`, `l1`, `l2`, 1,638,400 boards a cell, four cells) read 2026-12-25: `l2` wins plain 4/4 (+0.0004 / +0.0005 / +0.0003 / +0.0004 at none / ns / ew / both; PD +0.0003 / +0.0003 / +0.0001 / +0.0002, a win but at ew) and the step `l2 - l1` loses plain in no cell (+0.00015 / +0.00018 / +0.00007 / +0.00008), so the first branch: `Some(2)` is proposed, the flip is jdh8's. Pooled by deal `l2` is +2,520 +-990 / +1,498 +-874 IMPs on 2,010 boards (521 deals), `l1` +1,735 +-712 / +1,066 +-601 on 881, the step +785 +-688 / +432 +-635. Every divergent board is the double where `base` passes; the gain is mostly the 11 HCP hand short in their suit (582, +1,719 / +788); the doubleton boards are all 5-3-3-2 and lose plain only over `1♥ (1♠)` (196, -119 / +90). No 4-4-3-2 parted, untraced |
| [The raise over the double of partner's notrump overcall: traced and authored (2026-12-26)](ml-opt-out/overcall-raise-fit.md#the-raise-over-the-double-of-partners-notrump-overcall-traced-and-authored-2026-12-26) | `notrump_overcall_raise_doubled` | default `true` (byte-identical); at the anchor `4b21316e` the ladder raises partner's two-level overcall of their `1NT` to three over RHO's double (`(1NT) 2♥ (X) 3♥`) where the net passes on 126 boards, +252 / +760 plain / PD; `false` drops the point-count raise there. A/B `notrump-overcall-raise-doubled` (`base`, `pass`, 1,638,400 boards a cell, four cells) read 2026-12-27: `pass` loses plain at none and ns and is non-inferior at ew and both (-0.0002 / -0.0003 / -0.0000 / -0.0002 at none / ns / ew / both, +-0.0001 to 0.0002), a PD win 4/4 (+0.0005 / +0.0006 / +0.0007 / +0.0008), pooled by deal -1,195 +-1,058 / +4,263 +-1,081 on 1,843 boards; traced: four-card support is the plain loss (393 boards, -1,209 / -198), three-card support is flat on plain (1,450, +14 / +4,461), the PD gain is `base`'s three-level contract BBA left undoubled. Rule's third branch: the knob stays `true`, `false` a recorded opt-in, lane closed |
| [The double before the pass-out seat's 3NT: traced and authored (2026-12-26)](ml-opt-out/balancing-double.md#the-double-before-the-pass-out-seats-3nt-traced-and-authored-2026-12-26) | `balancing_double_before_notrump` | default `Some(2)` (flipped 2026-12-27, jdh8; `None` and byte-identical when authored; identity run `smoke-balancing-flips` read 2026-12-27: this flip moved no `american()` auction); at the anchor `4b21316e` the net doubles where the ladder jumps to `3NT` in the pass-out seat over their weak two in a major on 222 boards (+275 / +623 plain / PD) and over their one of a major on 91 (+108 / +262); over their minor it is 135 boards, -62 / +32, left alone. `Some(1)` doubles first over `P* (1M) - -`, `Some(2)` over `P* (2M) - -` as well, on 17 HCP or the balancing double's shape. A/B `balancing-double-before-notrump` (`base`, `l1`, `l2`, 1,638,400 boards a cell, four cells) read 2026-12-27: `l2` wins plain 4/4 and PD 4/4 (+0.0006 / +0.0005 / +0.0008 / +0.0009 plain at none / ns / ew / both, +-0.0002 to 0.0003; PD +0.0014 / +0.0013 / +0.0015 / +0.0018), pooled by deal +4,550 +-1,406 / +9,741 +-1,669 on 2,816 boards; the step `l2 - l1` (the weak-two doubles) wins 4/4, +3,991 +-1,229 / +8,188 +-1,467; `l1` alone is non-inferior, not a win (+559 +-683 / +1,553 +-795, -73 plain at ns), its 17 HCP hands without the shape losing plain (466 boards, -277 / +389). Rule's first branch: `Some(2)` was proposed and jdh8 flipped it 2026-12-27 |
| [The one-level double before 3NT capped by length: authored and queued (2026-12-27)](ml-opt-out/balancing-double.md#the-one-level-double-before-3nt-capped-by-length-authored-and-queued-2026-12-27) | `balancing_double_before_notrump_one_level_length` | default `None` (byte-identical; identity run `smoke-notrump-length-knob` read 2026-12-27: IDENTICAL on `american()` and on the ladder, 400,000 boards each, control `fdd918cb`); in A/B `balancing-double-before-notrump` the 17 HCP double of `P* (1M) - -` on four or more cards in their suit was 135 boards, -306 +-259 / -137 +-307 plain / PD (a post-hoc slice). `Some(n)` keeps `3NT` on more than `n` cards in their suit; the shape double and the weak-two seat are untouched. A/B `balancing-double-notrump-length` (`base`, `n3`, 3,276,800 boards a cell, four cells) read 2026-12-28: `n3 - base` 269 boards on 106 deals, -147 +-396 / -399 +-473 pooled by deal, no cell a plain loss; the slice did not replicate, the knob stays `None`, lane closed |
| [The double after their response is passed out: traced and authored (2026-12-26)](ml-opt-out/balancing-double.md#the-double-after-their-response-is-passed-out-traced-and-authored-2026-12-26) | `balancing_double_over_response` | default `Some(9)` (flipped 2026-12-27, jdh8, over `Some(11)`, the vulnerable 9 and 10 HCP step a recorded trade-off; `None` and byte-identical when authored; identity run `smoke-balancing-flips` read 2026-12-27: `american()` MOVED on 11 of 400,000, all advancer's call over the net's double of `P* (1m) - (1M) - -`, four of the other major becoming a pass of the double on 9; the `american()` pair `balancing-double-over-response-american` read 2026-12-28: base - flip plain +154 / +170 / +148 / +91 at none / ns / ew / both, a win in three cells and non-inferior at both, PD a win 4/4, pooled +563 +-373 / +725 +-394 on 126 boards, so the flip stands on `american()`; the 56 leave-ins are the defend pass on four cards in their major); at the anchor `4b21316e` the net doubles `P* (1x) - (1y) - -` where the ladder passes on 202 boards, +217 / +185 plain / PD, 196 of them `(1m) - (1M) - -`. `Some(n)` doubles on `n` HCP with at most three cards in the suit they play and three or more in each unbid suit; advancer's jumps give back a king. A/B `balancing-double-over-response` (`base`, `d11`, `d9`, 1,638,400 boards a cell, four cells) read 2026-12-27: `d9` wins plain 4/4 (+0.0007 / +0.0005 / +0.0007 / +0.0004 at none / ns / ew / both, +-0.0001 to 0.0002; PD +0.0004 / +0.0001 / +0.0004 / -0.0000, a win at none and ew, non-inferior at ns and both), pooled by deal +3,748 +-1,028 / +1,369 +-1,174 on 4,666 boards; `d11` wins plain 4/4 and PD in three cells (+3,078 +-800 / +1,509 +-889 on 2,612); the step `d9 - d11` loses plain in no cell (+670 +-645 / -140 +-766), its gain where we are not vulnerable (944 boards, +549 / +247; vulnerable 1,110, +121 / -387). Rule's first branch: `Some(9)` was proposed and jdh8 flipped it 2026-12-27 |
| [Advancer's one-level defend pass: authored and queued (2026-12-28)](ml-opt-out/balancing-double.md#advancers-one-level-defend-pass-authored-and-queued-2026-12-28) | `one_level_defend_pass` | default `Length` (byte-identical; identity run `smoke-one-level-defend-pass` queued, both arms). Facing partner's double of a one-level bid the settle floor passes on four cards in their suit, any quality: `AQJ9.6542.J9.KT9` defends `(1♦) - (1♥) - - X` (56 boards, +176 +-269 / +278 +-282 against the old game jump in A/B `balancing-double-over-response-american`, unpriced against a bid). Variants `Quality`, `Stack`, `Major`, `BetterMajor`, `Fit` (jdh8's sure eight-card fit) ask more of that pass at the one level. A/B `one-level-defend-pass` (`base` and the five arms, 1,638,400 boards a cell, four cells) queued 2026-12-28, read owed |
| [Opener's game facing the cue raise: traced and authored (2026-12-26)](ml-opt-out/high-level-pass.md#openers-game-facing-the-cue-raise-traced-and-authored-2026-12-26) | `cue_raise_game_over_four` | default `true` (flipped 2026-12-27, jdh8; `false` and byte-identical when authored; identity run `smoke-cue-raise-game-flip` read 2026-12-27: IDENTICAL on `american()`, 400,000 boards, control `12cd6faf`); at the anchor `4b21316e` the net bids four of the major we opened over RHO's four-level bid facing partner's cue raise (`1♠ (2♣) 3♣ (4♣) 4♠`) where the ladder doubles on 98 boards, +493 / +360 plain / PD. A/B `cue-raise-game-over-four` (`base`, `game`, 1,638,400 boards a cell, four cells) read 2026-12-27: `game` wins plain 4/4 and PD 4/4 (+0.0010 / +0.0010 / +0.0021 / +0.0015 plain at none / ns / ew / both, +-0.0002 to 0.0003; PD +0.0007 / +0.0006 / +0.0016 / +0.0010), pooled by deal +9,083 +-1,092 / +6,616 +-929 on 1,462 boards; on 1,026 of them BBA bids five and is doubled there (+6,677 / +4,910 with two `4♠` boards). Rule's first branch: `true` was proposed and jdh8 flipped it 2026-12-27 |
| [The raise to five over RHO's four-level bid: traced and authored (2026-12-26)](ml-opt-out/overcall-raise-fit.md#the-raise-to-five-over-rhos-four-level-bid-traced-and-authored-2026-12-26) | `overcall_raise_to_five` | default `None`; at the anchor `4b21316e` the net bids five of partner's suit over RHO's four-level bid on 66 boards (+189 / +153 plain / PD; a minor 38, +172 / +156). A/B `overcall-raise-to-five` (`base`, `s4`, `s5`, 1,638,400 boards a cell, four cells) authored 2026-12-26, queued by `scripts/away-queue-2027-01.sh` on 2026-12-30 or 31, read owed |
| [Opener's reopening double at the two level: traced and authored (2026-12-26)](ml-opt-out/ladder-doubles.md#openers-reopening-double-at-the-two-level-traced-and-authored-2026-12-26) | `opener_reopening_double_two` | default `None`; at the anchor `4b21316e` the net doubles `1x (2y) - -` where the ladder passes on 297 boards (+166 / +134 plain / PD; a void or singleton with three or more in each unbid suit 163, +141 / +141). A/B `opener-reopening-double-two` (`base`, `l1`, `l2`, 1,638,400 boards a cell, four cells) authored 2026-12-26, queued by `scripts/away-queue-2027-01.sh` on 2026-12-30 or 31, read owed |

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
| 2026-12-13 | `a8225c79` | +0.188 / +0.176 | after three ladder defaults (the three-level double's shape gates 3 and 2, the high-level double 14 and 19, the balancing double 8); instinct window +0.051 / +0.027 paired, shipping +0.0000 / +0.0017 |
| 2026-12-14 | `7b8296d9` | +0.180 / +0.167 | after two ladder defaults (the weak game jump in our own suit off, the fit bid's shortness discount 1); instinct window +0.008 / +0.011 paired, shipping +0.0002 / +0.0004 |
| 2026-12-15 | `cc2154cf` | +0.175 / +0.169 | after two ladder defaults (the fit bid on the high-level double's count 8, the advancer's new suit 0); instinct window +0.006 / -0.002 paired (PD loss in the both cell, recorded), shipping +0.0000 / +0.0000 |
| 2026-12-16 | `34a5d402` | +0.171 / +0.167 | after one ladder default (the four-level overcall, six cards on 10 or five with a singleton); instinct window +0.0045 / +0.0024 paired (win all four cells), shipping byte-identical |
| 2026-12-16 | `b8a0adab` | +0.168 / +0.164 | after two ladder defaults (the three-level new suit over partner's preempt overcall 9, the doubler's own suit 15); instinct window +0.0027 / +0.0024 paired (win all four cells), shipping byte-identical through the declared-book rewrite |
| 2026-12-17 | `d7975402` | +0.167 / +0.164 | no ladder default; the first row after series break 11 (the declared BBA book told our own 1NT defense and reading its answers as plain Lebensohl); instinct window +0.0001 / +0.0001 paired on 4 boards, shipping -0.0004 / -0.0003 on 150, the size of the break |
| 2026-12-18 | `0a893d26` | +0.163 / +0.161 | after four ladder defaults (the overcaller's rebid over the preempt advance 2, the overcall raise on ten trumps, the passed-opening double floor 18, responder's preference 0); instinct window +0.0042 / +0.0029 paired (win all four cells), shipping byte-identical |
| 2026-12-18 | `3b7459de` | +0.160 / +0.162 | after one ladder default (the two-level overcall raise on nine trumps when not vulnerable); instinct window at none plain +0.0057 (win) / PD -0.0017 (inconclusive), nothing at both; shipping byte-identical |
| 2026-12-19 | `3eea7fdd` | +0.159 / +0.161 | no ladder-only default; two defaults that move both arms (systems on after they double the Stayman of our `1NT` overcall, the XYZ `6m` placement); instinct window +0.0016 / +0.0021 plain, +0.0013 / +0.0018 PD paired (win all four cells), shipping +0.0007 / +0.0008 plain, +0.0006 / +0.0008 PD (win all four) |
| 2026-12-21 | `34b72969` | +0.154 / +0.158 | six ladder-only defaults (advancer's five-card one-level new suit, fourth-seat six-card nine-point and seven-card three-level overcalls over RHO's two-level response, opener's three-level reopening double floor at 15, no passed-opening takeout double with four cards in their suit, four-trump support to raise partner's two-level overcall); instinct window +0.0044 / +0.0055 plain (win both cells), +0.0034 / +0.0018 PD paired (win at none, non-inferior at both); shipping byte-identical |
| 2026-12-21 | `a2ca0873` | +0.153 / +0.158 | three ladder-only defaults (fourth-seat six-card three-level jump overcall over RHO's two-level response, vulnerable opener's passed-opening double floor at 20 HCP at the two level or higher, advancer's four-card one-level new suit on 9+ HCP); instinct window +0.0006 / +0.0006 plain (non-inferior both cells), −0.0000 / +0.0013 PD paired (non-inferior both cells); shipping byte-identical |
| 2026-12-22 | `f2627ded` | +0.152 / +0.153 | two ladder-only defaults, both binding only when vulnerable (opener's void or singleton in their two-level suit spared the passed-opening high floors, fourth-seat five-card two-level sandwich overcall floor at 14 HCP); instinct window nothing at none, +0.0030 plain / +0.0099 PD paired at both (win); shipping byte-identical |
| 2026-12-23 | `1a11529b` | +0.145 / +0.143 | five ladder-only defaults (advancer's three-card raise of partner's two-level overcall over RHO's two of the opening suit, opener's six-card rebid over responder's free `1NT`, vulnerable two-level balancing overcall over their `1NT` on six cards, balancing double of their passed-out raise on 11 HCP, opener's redouble of the reopening double on 19 HCP); instinct window +0.0061 / +0.0080 plain, +0.0056 / +0.0133 PD paired (win all four cells); shipping moved on 10 / 3 boards (the give-back over the net's own balancing double), non-inferior all four, its own A/B `balancing-double-over-raise-american` read 2026-12-23 (pueue 20, 148 boards in four cells, all at the advancer's give-back): the flip scores plain -54 / -165 / -99 / -67 IMPs at none / ns / ew / both (non-inferior 4/4, below zero at ns and ew), PD +39 / -90 / -92 / -61; keep-or-revert is jdh8's |
| 2026-12-25 | `2e3b172b` | +0.144 / +0.144 | three ladder-only defaults (the raise of partner's two-level overcall over opener's rebid narrowed to four cards, advancer's four-card raise over their raised weak two, balancing double of their passed-out weak two on 10 HCP); instinct window +0.0018 / +0.0011 plain (win at none, non-inferior at both), +0.0002 / -0.0003 PD paired (non-inferior); shipping moved on 45 / 44 boards (the give-back over the net's own double of `(2x) - -`; `smoke-preempt-flips` MOVED on 168 of 400,000), non-inferior all four (plain +0.0002 / +0.0003, PD +0.0004 / +0.0005); its own A/B `balancing-double-over-weak-two-american` is queued, read owed |
| 2026-12-26 | `4b21316e` | +0.142 / +0.144 | three ladder-only defaults (the pass-out double of their passed-out three-level opening on 12 HCP with a singleton or void, the direct double of their four-major opening on 15 HCP, opener's reopening double of `1x (1y) - -` on at most two cards in their suit); instinct window +0.0013 / +0.0010 plain (win at none and at both), +0.0002 / -0.0000 PD paired (non-inferior); every moved board (164 / 123) is one of the three flips; shipping moved on 0 boards (`smoke-three-level-balancing-double` and `smoke-ladder-double-flips` IDENTICAL) |
| 2026-12-27 | `01de4cb5` | +0.141 / +0.143 | two defaults (advancer's raise of partner's major overcall to four over RHO's four-level bid on four cards and 7 HCP, ladder only; the notrump give-back facing the double of `P* (2x) - -` turned off, both arms); instinct window +0.0017 / +0.0017 plain (win at none and at both), +0.0012 / +0.0010 PD paired (win at none and at both); every moved board (110 / 117) is one of the two flips (the raise 96 / 99, the give-back `3NT` 14 / 18); shipping moved on 11 / 12 boards, all the give-back `3NT` (`smoke-weak-two-notrump-give-back-flip` MOVED on 36 of 400,000; `smoke-overcall-raise-over-four-flip` IDENTICAL), non-inferior all four (plain +0.0001 / +0.0000, PD +0.0001 / -0.0000) |
