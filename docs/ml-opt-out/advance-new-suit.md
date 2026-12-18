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
should not consult the rule; flip smoke identity checks that. Read below.

**Read (2026-12-14): `a0` wins plain 4/4; `Some(0)` is proposed to
jdh8.** Pueue 2 `advance-new-suit` (`scripts/ab-advance-new-suit.sh`)
ran `american_instinct()` against BBA over none/ns/ew/both (819,200
boards/arm/cell, `SEED_BASE=1797206431067380396`, `6443174b`, unsigned twin
of `11339769`), testing `base` (off), `a0` (`Some(0)`), `a1` (`Some(1)`),
`a2` (`Some(2)`), delta 0.002 IMPs/board, plain DD verdict, PD non-veto
guard. Against `base`, `a0` (fired 2,727/2,817/2,714/2,798; 11,056) won
plain 4/4 at +0.003995±0.000612, +0.003386±0.000763, +0.003368±0.000711,
+0.002578±0.000831 IMPs/board (pooled +10,918), with PD +0.000406±0.000805,
-0.001688±0.000987, -0.000491±0.000939, -0.002673±0.001069 (pooled
-3,642; non-inferior none/ew, loss ns/both); `a1` (4,551/4,706/4,543/4,677)
won plain 4/4 (+0.004915, +0.002739, +0.003672, +0.001434±0.001068), lost
PD 4/4 (-0.002468 to -0.008622); `a2` (8,397/8,747/8,395/8,692) won plain
none/ew (+0.005073/+0.002992), lost plain ns/both (-0.001454±0.001318,
-0.003335±0.001437), lost PD 4/4 (-0.011179 to -0.025276). Step `a1` minus
`a0` (five cards, singleton; 7,493 boards): plain +0.000914±0.000487,
-0.000652±0.000629, +0.000297±0.000558, -0.001154±0.000675 (pooled
-487; win none, non-inferior ew, loss ns/both), PD loss 4/4 (-14,750);
`a2` minus `a1` (doubleton; 15,796): plain loss ns (-0.004194±0.000876)
and both (-0.004764±0.000963; pooled -7,758), PD loss 4/4 (-42,017). By
the pre-registered rule, `a1` fails on ns/both plain step losses and `a2`
loses plain, leaving `a0` widest eligible; `Some(0)` is proposed (flipping
owes `scripts/smoke-identity.sh ... default`), ns/both PD losses recorded;
against `a1`'s +0.0045/+0.0009 plain/PD upper-bound prediction it measured
+0.0014 to +0.0049 plain and lost PD. Read-first checks (`a0` vs `base`) show
10,962 of 11,056 divergent boards parting where `base` passes at advancer's
first turn and `a0` bids an unnamed suit at level two or three (no jumps);
the other 94 (0.9%; -55 plain/-1 PD: 76 three-level -72/+21, 18 two-level
+17/-22) outrank `base`'s double after RHO bids or raises (e.g., `(1♠)
2♦ (2♠) 3♣` vs `X`), contradicting the lane note and runner header,
which state the rule acts only where the ladder passes. On those 10,962
boards (pooled plain/PD IMPs), every class gains on plain except our new
suit doubled (378, -816/-1,622) and partner's suit (615, -468/-2,003):
two- vs three-level (+9,754/+1,198 vs +1,219/-4,839), RHO pass vs bid
(+7,449/+1,275 vs +3,524/-4,916), two- vs one-level overcalls (+7,453/+1,373
vs +3,520/-5,014), majors vs minors (+6,885/+1,101 vs +4,088/-4,742),
five+void/six/seven+ suits (+637/-857, +6,913/-4,725, +3,423/+1,941),
6-7/8-9/10-11/12+ HCP (+1,580/-4,234, +4,402/-834, +3,824/+537, +1,167/+890),
undoubled/theirs/notrump (+8,642/-3,781, +3,524/+5,115, +60/-1,375),
all six-plus support counts, and `1♣`/`1♦`/`1♥`/`1♠` openings;
PD losses cluster in 6-7 HCP, level three, minors, and after RHO bids,
post hoc leads (e.g., 8 HCP at level three) needing a fresh seed. The
required plain-loss trace on clean boards shows `a1` minus `a0` (7,417)
losing in our new suit doubled (381, -2,346) and undoubled (5,152, -233;
theirs +2,412), level three (-1,930 vs +1,356), and after RHO bids (-1,585
vs +1,011), while `a2` minus `a1` (15,744) loses in our suit undoubled
(9,537, -9,595) and doubled (684, -4,940; theirs +6,260), minors (-7,896 vs
+137 majors), and every HCP band except 12+ (+93); because auctions mostly
end in that five-card suit with little opposite help, the loss lies in
the contract itself, not unauthored overcaller answers or passed strong
advancers. Left to jdh8: flipping `decision.instinct.advance_new_suit`
to `Some(0)`, and the 94-board double discrepancy (reversible default:
leave weights unchanged, as the class is flat).

**The double it outranks (jdh8, 2026-12-14): precedence kept.** The rule does
not act only where the ladder passes. After RHO bids or raises, the ladder
sometimes doubles (`(1♠) 2♦ (2♠) X`), and the new suit, at weight 110, is
chosen over that double: 94 of `a0`'s 11,056 divergent boards, -55 plain / -1
PD. The class is flat and too small to tune, so the weights stand; "where the
ladder passes" above and in the runner header means "passes or doubles".

**Flipped (jdh8, 2026-12-14): the default is `Some(0)`.**
`decision.instinct.advance_new_suit` on `InstinctProfile` moved from `None`
after the same-day A/B `advance-new-suit` read (`american_instinct()`
against BBA, 819,200 boards/arm/cell, about 0.34% of boards): plain
DD won all four cells (+0.0040/+0.0034/+0.0034/+0.0026 IMPs/board at
none/ns/ew/both), while PD was non-inferior at none and ew and lost at
ns (-0.0017) and both (-0.0027), a recorded trade-off, no veto against
BBA. `bba-gen --ns-advance-new-suit CARDS` overrides only when given;
`bba-gen --ns-no-advance-new-suit` sets `None` (spelled in the `base`
arm of `scripts/ab-advance-new-suit.sh` so reruns measure the same pairs);
`advance_new_suit_bids_a_long_suit_over_partners_overcall` asserts the default
and builds its off arm explicitly. `american_instinct()` moves by design;
`american()` is unchanged (defensive position, net floor answers
without consulting the rule): pueue `smoke-advance-new-suit`
(`scripts/smoke-identity.sh`, `default`) read `IDENTICAL` over 400,000
boards (seed 1) vs `9a266ca3` on 2026-12-14, so the flip owes no
`american()` pair.

## The one-level advance: traced and authored (2026-12-18)

`advance_new_suit` (default `Some(0)`) bids at the two and three levels only.
A major that still fits under partner's one-level overcall (`(1♣) 1♦ - 1♥`,
`(1♦) 1♥ - 1♠`) has no rule, and the advancer passes whatever the hand:
`KT754.T9.AQ8.T94` after `(1♦) 1♥ -`, and the 15-count `KT86.K.K976.AQ43` in
the same seat, both pass.

### Anchor trace (`3b7459de`)

Snapshot `ab-results/anchor/2026-12-18-170bb741/` (409,600 boards, cells none
and both) records boards where the learned floor ("net") parts from the
deterministic rule floor ("ladder", `american_instinct()`), reported as net
minus ladder IMPs. A trace counts the net's choices and its own
continuations, so its totals are upper bounds for a rule, not a measurement;
boards where both floors pass are absent.

In this seat (partner's one-level overcall, RHO's pass, advancer's first
turn), the net bids one of a major where the ladder passes on 963 boards,
+1,082 plain / +221 PD IMPs. By vulnerability: none 476 boards, +553 plain /
+175 PD IMPs; both 487 boards, +529 plain / +46 PD IMPs. Three or more cards
in partner's suit do not appear: both floors raise.

By length in the suit bid:

| Suit length | Boards | Plain IMPs | PD IMPs |
| --- | ---: | ---: | ---: |
| Four cards | 429 | +516 | +132 |
| Five cards | 443 | +398 | -22 |
| Six or more | 91 | +168 | +111 |

By length in partner's suit:

| Partner's suit | Boards | Plain IMPs | PD IMPs |
| --- | ---: | ---: | ---: |
| Void | 72 | +218 | +232 |
| Singleton | 355 | +542 | +145 |
| Doubleton | 536 | +322 | -156 |

### Knobs authored

Added to `InstinctProfile` (default off and byte-identical while off):

- `decision.instinct.advance_one_level: Option<u8>`, default `None`.
- `decision.instinct.advance_one_level_support: u8`, default `2`, read only
  while `advance_one_level` is on.

`Some(n)` bids a suit neither side has named at the one level on 6 HCP and
`n` cards, with at most `advance_one_level_support` cards in partner's suit,
when partner made a simple one-level overcall of their one-level suit opening
and RHO passed. Weights sit below every raise (120): four spades 115, four
hearts 116, five or more hearts 117, five or more spades 118, so four-card
suits go up the line, the longer major first, spades with five of each. The
call is natural, not forcing, with no alert. Fixed, not knobs: the 6 HCP
floor and no upper limit.

The reader already claims four cards and no points for the call, as for the
two-level advance, and the overcaller answers with the existing raise ladder
on his own points (raises on three cards, jumps to game on 13 points). That raise on three cards facing a four-card suit is the named risk
of the four-card arms. Out of scope: RHO's bid or double, jump overcalls, a
ceiling.

- CLI: `bba-gen --ns-advance-one-level <CARDS>` and
  `bba-gen --ns-advance-one-level-support <CARDS>`.
- Test: `advance_one_level_bids_a_major_under_partners_overcall`.

### A/B `advance-one-level` (queued 2026-12-18)

Queued through `scripts/queue-ab.sh` with runner
`scripts/ab-advance-one-level.sh`; verdict is owed and is read with `/pueue`.
Ladder vs BBA (`--our-floor american-instinct` on both arms), one fresh seed,
819,200 boards per arm per cell, four cells, five arms: `base`; `o5s1` (five
cards, at most a singleton in partner's suit); `o5` (five cards, at most a
doubleton); `o4s1` (four cards, singleton); `o4` (four cards, doubleton).
Steps diffed: `o5 - o5s1`, `o4s1 - o5s1`, `o4 - o5`, `o4 - o4s1`. Plain DD is
the verdict and PD is the guard, delta 0.002 IMPs/board, a scorer's verdict
is its worst cell; against BBA a PD loss is recorded and is no veto.

Upper-bound predictions from the trace: `o4` about 0.24% of boards, +0.0026
plain / +0.0005 PD; `o5` about 0.13%, +0.0014 plain / +0.0002 PD; `o4s1`
about 0.10%, +0.0019 plain / +0.0009 PD.

Pre-registered decision rule (agent's proposal; jdh8 may replace it before
the read; a flip is jdh8's and owes `scripts/smoke-identity.sh` with
`default`):

- An arm is eligible when it wins plain in all four cells against `base`.
- `o4` is proposed if eligible and neither step `o4 - o5` nor `o4 - o4s1` is
  a plain loss in any cell.
- Else `o5` or `o4s1`, whichever is eligible with its step from `o5s1` not a
  plain loss in any cell; if both, `o5` (the five-card advance is the natural
  treatment).
- Else `o5s1` if eligible.
- Else the knob stays `None`.
- A plain loss in any cell of any arm owes a trace of the worst boards by
  class.
