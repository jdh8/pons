# The advancer's new suit

This file holds the trace, authoring and (later) A/B read for
`advance_new_suit`, part of [the deterministic campaign](../ml-opt-out.md);
"§N" refers to that plan's sections.

## The advancer's new suit: traced and authored (2026-12-14)

**Scope and method.** Sixth worklist's lead. An ad hoc script read
`diff.floor.{none,both}.jsonl` of BBA anchor `7b8296d9` (409,600 boards, none
and both vul), net minus ladder. A trace, not a measurement: boards where both
floors pass are absent. Net bids a 2- or 3-level suit where the ladder passes
on 21,868 boards, by who on our side had named the suit before:

| Level | Named by | Boards | Plain | PD |
|---|---|---:|---:|---:|
| Three | Partner only | 5,889 | +7,163 | +1,016 |
| Two | Nobody | 5,102 | +6,963 | +772 |
| Three | Nobody | 3,975 | +6,207 | +1,712 |
| Three | Both | 2,587 | +3,055 | -1,260 |
| Three | Bidder only | 1,934 | +2,017 | -331 |
| Two | Partner only | 1,025 | +1,608 | +1,222 |
| Two | Bidder only | 1,356 | +533 | -336 |

The three-level named rows are `three_level_fit` ([three-level-fit.md](three-level-fit.md)),
measured and on the flip ledger. Nobody rows (9,077, +13,170 / +2,728) are new
suits with no lane; partner had already bid on 4,550 (+7,623 / +1,850). Slice:
they opened, partner overcalled a suit, advancer has not bid, suit not theirs:
1,994 boards, +2,782 / +271 (+0.0068 / +0.0007/bd on 409,600). By holding:

| Holding | Boards | Plain | PD | Plain/bd |
|---|---:|---:|---:|---:|
| Six or more cards | 789 | +1,145 | +182 | +1.45 |
| Five, at most a singleton in partner's suit | 413 | +688 | +168 | +1.67 |
| Five, a doubleton in partner's suit | 530 | +587 | -127 | +1.11 |
| Five, three or more in partner's suit | 193 | +145 | -110 | +0.75 |
| Four or fewer | 69 | +217 | +158 | +3.14 |

Six cards, or five with at most a singleton, total 1,202 boards, +1,833 / +350
(+0.0045 / +0.0009/bd); four or fewer is non-natural (cue-like or artificial)
and left alone. Splits (plain / PD), six-card then five-short: RHO pass 499
(+807 / +259), bid 255 (+268 / -34), double 35 (+70 / -43); five-short pass
382 (+688 / +186), bid 24 (+9 / -8). Level: two 441 (+876 / +258), three 348
(+269 / -76); five-short two 302 (+503 / +15), three 111 (+185 / +153). Major
vs minor: major 410 (+688 / +156), minor 379 (+457 / +26); five-short major
373 (+738 / +283), minor 40 (-50 / -115). Vul: none 441 (+756 / +320), both
348 (+389 / -138); five-short none 239 (+344 / +58), both 174 (+344 / +110).
Partner's overcall level: one 281 (+498 / +195), two 1,429 (+1,775 / -349),
three 282 (+518 / +440). HCP does not separate classes: six-card 6-8 185
(+187 / -63), 9-11 420 (+631 / +162), 12+ 93 (+173 / +80). Largest shape:
`(1x) 2y -` then 2-level new suit, 813 (+1,115 / -324); 5-card suit facing a
true combined fit of 8 scored +2.26 plain/bd (231), combined 6 -0.95 (154).

**Why the ladder passes.** The overcall rule (5-card, 8 / 10 / 13 pts at 1 /
2 / 3 level) anchors on `we_have_not_bid`, false once partner overcalls.
Advancer has the raise ladder, Rubens transfers (1-level) and cue-raise
(2-level); a long suit with no support has no call. Natural 1-level new-suit
advances exist only as the Rubens A/B knob-off (`natural_new_suit_advance`).

**Authored (default off).** `decision.instinct.advance_new_suit: Option<u8>`
on `InstinctProfile`, default `None` (byte-identical), no web toggle, CLI
`bba-gen --ns-advance-new-suit CARDS`. Under `Some(n)`, after partner's simple
overcall of their 1-level suit opening (`overcall_shape`: non-jump, our first
action) and RHO pass or bid (not double), advancer at first turn bids an
unnamed suit at the cheapest level (two or three) with 6 HCP and six cards, or
five with at most `n` in partner's suit. Weight 110 (+ major bonus), free
advance weight: below raises (120), `three_level_fit` (118) and cue-raise,
above pass. Natural, non-forcing, no alert; natural reading applies. Never a
`rubens_advances` transfer (over a 1-level overcall, RHO pass: a 2-level suit
from theirs up to just below partner's). Examples at `Some(1)`: `(1♦) 2♣ -`
with `Q96.KQ8742.J3.J4` passes off, bids `2♥` on; `K984.KJ543.Q73.9` (5
hearts, singleton club) bids `2♥` at 1, passes at 0; `(1♦) 2♣ (2♠)` with
`Q73.KJ5432.K84.9` bids `3♥`; over `(1♦) 1♠ -` six clubs bid `2♣`, six
diamonds do not bid `2♦` (heart transfer). Fixed, not knobs: 6 HCP floor, no
upper limit (a strong advancer with a long suit and no raise may be passed in
a partscore; named as a ceiling). Out of scope: jump overcalls, partner's NT
overcall, RHO's double, overcaller's answer (existing raise ladder raises on
three cards). Caveats: trace counts net choices, not this rule's; 2-level
overcalls are PD-negative (-349 on 1,429); DD cannot price new-suit lead help.
Test: `advance_new_suit_bids_a_long_suit_over_partners_overcall`.

**The A/B.** `scripts/ab-advance-new-suit.sh` (queued 2026-12-14 as
`advance-new-suit`): ladder (`--our-floor american-instinct`) vs BBA, 819,200
boards/arm/cell, 4 vul cells, one fresh seed, arms `base`, `a0`, `a1`, `a2`
(`Some(0)`, `Some(1)`, `Some(2)`), results in `ab-results/advance-new-suit`.
Pre-registered in runner header: widest arm winning plain in all 4 cells whose
step from the next narrower arm is not a plain loss in any cell is proposed to
jdh8 as default (his flip, owing `scripts/smoke-identity.sh` with `default`);
else `None`, and any plain loss in any cell owes a trace of worst boards by
class. Upper-bound prediction for `a1`: +0.0045 plain / +0.0009 PD/bd. Node is
defensive (they opened), so shipped `american()` answers with the net and
should not consult the rule; flip smoke identity checks that. Read owed.
