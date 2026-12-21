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

Corrected 2026-12-19: not whatever the hand. With a suit it can bid at the
two level the advancer already bids it (`(1♦) 1♥ - 2♣`), and the one-level
rule outranks that call; the read below counts those boards.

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

### Read (2026-12-19): all four arms win plain 4/4; the rule proposes `Some(4)`

All four arms win plain in all four cells against `base`, and no arm loses
plain in any cell (no loss trace is owed). Under the pre-registered rule
(agent's proposal of 2026-12-18, not replaced), `o4` is eligible and neither
step `o4 - o5` (win / non-inferior / non-inferior / non-inferior) nor
`o4 - o4s1` (win 4/4) is a plain loss in any cell, so the rule proposes
`advance_one_level = Some(4)` (support 2) to jdh8. PD is recorded: `o4` loses
PD at ew and both, and both `o4` steps lose PD 4/4, whereas `o5` wins both
scorers 4/4. Run: pueue 3 `advance-one-level`, runner
`scripts/ab-advance-one-level.sh`, `american_instinct()` (the ladder arm)
against BBA, cells none / ns / ew / both, 819,200 boards per arm per cell,
`SEED_BASE=1797594050069058414`, snapshot `d5ac9016` (unsigned at run time),
delta 0.002 IMPs/board. Arms: `base` (off), `o5s1` (five cards, at most a
singleton in partner's suit), `o5` (five cards, at most a doubleton), `o4s1`
(four cards, singleton), `o4` (four cards, doubleton).

| Arm | Cell | Fired | Plain | PD |
| --- | --- | --- | --- | --- |
| `o5s1` | none | 548 (0.07%) | +0.0012 +-0.0003 (win) +992 | +0.0007 +-0.0003 (win) +566 |
| `o5s1` | ns | 531 (0.06%) | +0.0014 +-0.0004 (win) +1129 | +0.0007 +-0.0004 (win) +611 |
| `o5s1` | ew | 570 (0.07%) | +0.0011 +-0.0003 (win) +888 | +0.0005 +-0.0004 (win) +382 |
| `o5s1` | both | 533 (0.07%) | +0.0013 +-0.0004 (win) +1050 | +0.0007 +-0.0005 (win) +534 |
| `o5s1` | pooled | 2,182 | +4,059 IMPs | +2,093 IMPs |
| `o5` | none | 1232 (0.15%) | +0.0023 +-0.0004 (win) +1881 | +0.0013 +-0.0005 (win) +1039 |
| `o5` | ns | 1242 (0.15%) | +0.0027 +-0.0005 (win) +2178 | +0.0011 +-0.0006 (win) +925 |
| `o5` | ew | 1252 (0.15%) | +0.0022 +-0.0005 (win) +1795 | +0.0008 +-0.0006 (win) +694 |
| `o5` | both | 1237 (0.15%) | +0.0025 +-0.0006 (win) +2042 | +0.0009 +-0.0007 (win) +769 |
| `o5` | pooled | 4,963 | +7,896 IMPs | +3,427 IMPs |
| `o4s1` | none | 905 (0.11%) | +0.0017 +-0.0003 (win) +1379 | +0.0007 +-0.0004 (win) +571 |
| `o4s1` | ns | 888 (0.11%) | +0.0020 +-0.0005 (win) +1652 | +0.0009 +-0.0005 (win) +713 |
| `o4s1` | ew | 936 (0.11%) | +0.0015 +-0.0004 (win) +1210 | +0.0003 +-0.0005 (non-inferior) +277 |
| `o4s1` | both | 891 (0.11%) | +0.0019 +-0.0005 (win) +1516 | +0.0007 +-0.0006 (win) +572 |
| `o4s1` | pooled | 3,620 | +5,757 IMPs | +2,133 IMPs |
| `o4` | none | 2343 (0.29%) | +0.0029 +-0.0005 (win) +2335 | +0.0000 +-0.0007 (non-inferior) +33 |
| `o4` | ns | 2373 (0.29%) | +0.0030 +-0.0007 (win) +2422 | -0.0007 +-0.0009 (non-inferior) -543 |
| `o4` | ew | 2382 (0.29%) | +0.0024 +-0.0006 (win) +2001 | -0.0009 +-0.0008 (loss) -772 |
| `o4` | both | 2374 (0.29%) | +0.0025 +-0.0007 (win) +2036 | -0.0013 +-0.0009 (loss) -1028 |
| `o4` | pooled | 9,472 | +8,794 IMPs | -2,310 IMPs |

| Step | Cell | Boards | Plain | PD |
| --- | --- | --- | --- | --- |
| `o5 - o5s1` (five cards, the doubleton) | none | 684 | +0.0011 +-0.0003 (win) | +0.0006 +-0.0004 (win) |
| `o5 - o5s1` | ns | 711 | +0.0013 +-0.0004 (win) | +0.0004 +-0.0004 (non-inferior) |
| `o5 - o5s1` | ew | 682 | +0.0011 +-0.0003 (win) | +0.0004 +-0.0004 (non-inferior) |
| `o5 - o5s1` | both | 704 | +0.0012 +-0.0004 (win) | +0.0003 +-0.0005 (non-inferior) |
| `o5 - o5s1` | pooled | 2,781 | +3,837 IMPs | +1,334 IMPs |
| `o4s1 - o5s1` (four cards, at most a singleton) | none | 357 | +0.0005 +-0.0002 (win) | +0.0000 +-0.0003 (non-inferior) |
| `o4s1 - o5s1` | ns | 357 | +0.0006 +-0.0003 (win) | +0.0001 +-0.0003 (non-inferior) |
| `o4s1 - o5s1` | ew | 366 | +0.0004 +-0.0002 (win) | -0.0001 +-0.0003 (non-inferior) |
| `o4s1 - o5s1` | both | 358 | +0.0006 +-0.0003 (win) | +0.0000 +-0.0004 (non-inferior) |
| `o4s1 - o5s1` | pooled | 1,438 | +1,698 IMPs | +40 IMPs |
| `o4 - o5` (the four-card suit) | none | 1111 | +0.0006 +-0.0003 (win) | -0.0012 +-0.0005 (loss) |
| `o4 - o5` | ns | 1131 | +0.0003 +-0.0004 (non-inferior) | -0.0018 +-0.0006 (loss) |
| `o4 - o5` | ew | 1130 | +0.0003 +-0.0004 (non-inferior) | -0.0018 +-0.0005 (loss) |
| `o4 - o5` | both | 1137 | -0.0000 +-0.0005 (non-inferior) | -0.0022 +-0.0006 (loss) |
| `o4 - o5` | pooled | 4,509 | +898 IMPs | -5,737 IMPs |
| `o4 - o4s1` (the doubleton, four cards or more) | none | 1438 | +0.0012 +-0.0004 (win) | -0.0007 +-0.0005 (loss) |
| `o4 - o4s1` | ns | 1485 | +0.0009 +-0.0005 (win) | -0.0015 +-0.0007 (loss) |
| `o4 - o4s1` | ew | 1446 | +0.0010 +-0.0005 (win) | -0.0013 +-0.0006 (loss) |
| `o4 - o4s1` | both | 1483 | +0.0006 +-0.0006 (win) | -0.0020 +-0.0007 (loss) |
| `o4 - o4s1` | pooled | 5,852 | +3,037 IMPs | -4,443 IMPs |

**Prediction vs measured.** Anchor-trace predictions were framed as upper
bounds. `o4` predicted 0.24% of boards, +0.0026 plain / +0.0005 PD; measured
0.29%, +0.0024 to +0.0030 plain, +0.0000 to -0.0013 PD. `o5` predicted 0.13%,
+0.0014 / +0.0002; measured 0.15%, +0.0022 to +0.0027 plain, +0.0008 to
+0.0013 PD (above the "upper bound" on both). `o4s1` predicted 0.10%, +0.0019
/ +0.0009; measured 0.11%, +0.0015 to +0.0020 plain, +0.0003 to +0.0009 PD.

**Read-first check.** Every divergent board parts at advancer's first turn
after their one-level opening, partner's one-level overcall, and RHO's pass,
with the arm bidding 1♥ or 1♠. Discrepancy: `base` does not always pass. On
262 of `o4`'s 9,472 divergent boards (81 of `o5`'s 4,963; 181 of `o4s1`'s; 75
of `o5s1`'s), `base` bids a two-level new suit (`advance_new_suit`, e.g.
`(1♦) 1♥ - 2♣`) and the arm's `1♠` outranks it, contradicting the lane note
and the runner header, which say the rule acts where the ladder passes. Those
boards (plain / PD): `o4` 262, +272 / +384; `o5` 81, +339 / +419. Inside
`o4`'s 262: a four-card spade suit ahead of a six-card or longer minor is 147
boards, -145 / -201; a five-card or longer major ahead of the minor is 81
boards, +339 / +419; a four-card spade ahead of a five-card minor is 34,
+78 / +166.

**Breakdown.** Pooled over the four cells against `base`: boards; plain / PD
total IMPs (mean plain IMPs per divergent board +-95% where reported).

| Class | `o4` vs `base` (9,472) | `o5` vs `base` (4,963) |
| --- | --- | --- |
| Suit: 1♠ | 7,551; +6,681 / -1,982 (+0.88 +-0.12) | 4,027; +6,475 / +3,085 (+1.61 +-0.18) |
| Suit: 1♥ | 1,921; +2,113 / -328 (+1.10 +-0.25) | 936; +1,421 / +342 (+1.52 +-0.36) |
| Suit length: 4 | 4,509; +898 / -5,737 (+0.20 +-0.15) | |
| Suit length: 5 | 3,924; +5,818 / +2,613 (+1.48 +-0.18) | |
| Suit length: 6+ | 1,039; +2,078 / +814 (+2.00 +-0.35) | |
| Partner's suit: doubleton | 5,852; +3,037 / -4,443 (+0.52 +-0.14) | |
| Partner's suit: singleton | 3,117; +4,625 / +1,508 (+1.48 +-0.20) | |
| Partner's suit: void | 503; +1,132 / +625 (+2.25 +-0.53) | |
| Length x support: 4, doubleton | 3,071; -800 / -5,777 (-0.26 +-0.18) | |
| Length x support: 4, singleton | 1,308; +1,473 / -160 (+1.13 +-0.28) | |
| Length x support: 4, void | 130; +225 / +200 | |
| Length x support: 5+, doubleton | 2,781; +3,837 / +1,334 (+1.38 +-0.21) | |
| Length x support: 5+, singleton | 1,809; +3,152 / +1,668 (+1.74 +-0.27) | |
| Length x support: 5+, void | 373; +907 / +425 | |
| HCP: 6-8 | 3,689; +3,325 / -1,230 (+0.90 +-0.19) | 2,007; +2,901 / +1,348 (+1.45 +-0.26) |
| HCP: 9-11 | 4,595; +4,530 / -448 (+0.99 +-0.15) | 2,396; +4,333 / +2,435 (+1.81 +-0.22) |
| HCP: 12+ | 1,188; +939 / -632 (+0.79 +-0.30) | 560; +662 / -356 (+1.18 +-0.50) |
| Answer (RHO silent): raise | 2,694; +4,039 / +1,207 (+1.50 +-0.20) | 937; +2,871 / +2,380 (+3.06 +-0.36) |
| Answer (RHO silent): pass | 2,646; -1,363 / -4,893 (-0.52 +-0.16) | 1,620; +253 / -1,173 (+0.16 +-0.21) |
| Answer (RHO silent): notrump | 270; -313 / -879 (-1.16 +-0.94) | 170; -275 / -666 (-1.62 +-1.23) |
| Answer (RHO silent): own suit | 158; +110 / +85 | 78; +96 / +9 |
| Answer (RHO acts): raise | 2,403; +4,501 / +1,665 (+1.87 +-0.24) | 1,244; +3,588 / +2,350 (+2.88 +-0.34) |
| Answer (RHO acts): pass | 866; +1,182 / +495 (+1.36 +-0.36) | 644; +975 / +434 (+1.51 +-0.42) |
| Answer (RHO acts): own suit | 340; +286 / -121 | 210; +178 / +1 |
| Answer (RHO acts): notrump | 54; +155 / +15 | |
| Answer (RHO acts): other | 41 | |
| Final contract: ours in new suit | 6,471; +4,454 / -7,758 (+0.69 +-0.13) | 3,182; +5,334 / +189 (+1.68 +-0.19) |
| Final contract: theirs | 2,129; +3,999 / +6,626 (+1.88 +-0.23) | 1,293; +2,560 / +4,118 (+1.98 +-0.30) |
| Final contract: ours in partner's suit | 482; +282 / -454 | 279; +105 / -333 |
| Final contract: ours elsewhere | 390; +59 / -724 | 209; -103 / -547 |

**What the split shows (reading).** The four-card step is two classes with
opposite signs. A four-card suit with a doubleton in partner's suit loses
plain by itself (3,071 boards, -800 / -5,777, -0.26 +-0.18 a board; a post-hoc
class, though nearly the whole PD loss of `o4`), and it is where the named
risk lands: the overcaller passes `1M` (a 4-3 or 4-2 fit at the one level
instead of his own five-card suit) or raises on three. A four-card suit with
at most a singleton wins plain and is flat on PD, and that class has a
pre-registered step of its own, `o4s1 - o5s1` (plain win 4/4, PD non-inferior
4/4). Adding that step to `o5` (disjoint hands on the same deals; an
arithmetic estimate, not an arm) gives plain +0.0028 / +0.0033 / +0.0026 /
+0.0031 and PD +0.0013 / +0.0012 / +0.0007 / +0.0009, pooled +9,594 / +3,467
against `o4`'s +8,794 / -2,310 and `o5`'s +7,896 / +3,427. The two knobs
cannot express it (the support cap would have to depend on length); offered,
not authored. The overcaller's `1NT` answer loses in both arms on few boards;
a lead, not a finding.

**Left to jdh8.** (1) The flip (owes `scripts/smoke-identity.sh ... default`):
`Some(4)` by the rule; `Some(5)` is the both-scorer-clean alternative and
gives up +0.0006 / +0.0003 / +0.0003 / -0.0000 plain; or wait for a
length-dependent support cap, which needs authoring and a fresh-seed A/B.
(2) The 262-board discrepancy with `advance_new_suit`: reversible default is
to leave precedence as authored (the five-card cases gain, and the four-card
spade ahead of a long minor is a small loss that the support-cap idea does not
address) and correct the note's and runner header's "where the ladder passes"
wording in this commit.

**Flipped (jdh8, 2026-12-19): the default is `Some(5)`, not the rule's
`Some(4)`.** Sets `decision.instinct.advance_one_level = Some(5)` with
`advance_one_level_support` left at 2 after same-day A/B `advance-one-level`
(`american_instinct()` vs BBA, one fresh seed, 819,200 boards/cell): `o5` won
all four cells on both scorers, plain +0.0023 / +0.0027 / +0.0022 / +0.0025
and PD +0.0013 / +0.0011 / +0.0008 / +0.0009 (none / ns / ew / both). The
pre-registered rule (the agent's proposal) picked `Some(4)` because no step
lost plain; jdh8 overrode it: five-to-four buys +0.0006 / +0.0003 / +0.0003 /
-0.0000 plain, loses PD every cell (-0.0012 / -0.0018 / -0.0018 / -0.0022),
and splits into opposite-sign classes: a four-card suit with a doubleton in
partner's suit (3,071 boards, -800 / -5,777) vs at most a singleton (1,438
boards, +1,698 / +40). The good half is authored separately as
`advance_one_level_four_support` and measured on top of this default (next
section). Precedence over the two-level new-suit advance stays (81 boards,
+339 / +419). `None` restores it; `bba-gen --ns-advance-one-level CARDS`
overrides only when given with no `None` flag, so the runner's `base` arm is
no longer off at HEAD (rerun from a pre-flip checkout); the unit test asserts
the new default and builds its off arm explicitly. `american_instinct()` and
`strawberry_instinct()` (same ladder) move by design; `american()` should not
(contested/defensive position, net floor answers without consulting the rule):
`smoke-four-flips` (`scripts/smoke-identity.sh`, `default`, 400,000 boards,
seed 1, control `6baeaae8`) read IDENTICAL on 2026-12-20, and the next BBA anchor ran
as `anchor-six-flips` (the fourteenth worklist, read 2026-12-21).

## The four-card advance with shortness: authored (2026-12-19)

### Why

A/B `advance-one-level` (read 2026-12-19, seed 1797594050069058414, 819,200
boards a cell) split the step from five cards to four (`o4 - o5`, 4,509
boards, +898 plain / -5,737 PD IMPs) into two classes of opposite sign:

| Four-card suit, partner's suit | Boards | Plain IMPs | PD IMPs |
| --- | ---: | ---: | ---: |
| Doubleton | 3,071 | -800 | -5,777 |
| At most a singleton | 1,438 | +1,698 | +40 |

The doubleton class was -0.26 +-0.18 plain IMPs a board; the shortness class
had its own pre-registered step, `o4s1 - o5s1` (none / ns / ew / both): plain
+0.0005 +-0.0002 / +0.0006 +-0.0003 / +0.0004 +-0.0002 / +0.0006 +-0.0003
(win 4/4), PD +0.0000 / +0.0001 / -0.0001 / +0.0000 (non-inferior 4/4). jdh8
flipped `advance_one_level = Some(5)` and asked for the good half as its own
knob (2026-12-19), because the two existing knobs cannot say "four cards only
with shortness": the support cap is one number for every length.

### Knob authored

`decision.instinct.advance_one_level_four_support: Option<u8>` (default
`None`, byte-identical while off, read only while `advance_one_level` is on).
`Some(n)` also bids a four-card major at the one level at advancer's first
turn after their one-level suit opening, partner's simple one-level overcall
and RHO's pass (`(1♦) 1♥ - 1♠`, `(1♣) 1♦ - 1♥`) on the same 6 HCP with at
most `n` cards in partner's suit. Weights 108 (four spades) and 109 (four
hearts) put hearts over spades; both sit below two-level `advance_new_suit`
(110): unlike `o4s1` (115/116), this rule bids only where the ladder passed
(jdh8's decision). In `o4s1`, four spades ahead of a six-card or longer minor
was 72 boards at -181 plain IMPs and ahead of a five-card minor 34 boards at
+78. The five-card rule keeps its weights (117/118) and precedence; the
existing `advance_one_level = Some(4)` (four cards under the general cap)
stays an unchanged opt-in. The reader claims four cards and no points for
the call, as before; the overcaller answers with the existing raise ladder.

- CLI: `bba-gen --ns-advance-one-level-four-support <CARDS>`.
- Test: `advance_one_level_bids_a_major_under_partners_overcall` (extended:
  the singleton bids, the doubleton and 5 HCP pass, hearts first, a six-card
  minor still bids `2♣`, and the knob is off without the advance).

### A/B `advance-one-level-four` (queued 2026-12-19)

Queued through `scripts/queue-ab.sh`, `scripts/ab-advance-one-level-four.sh`,
results `ab-results/advance-one-level-four`, pueue label
`advance-one-level-four`. Ladder vs BBA (`--our-floor american-instinct` on
both arms), one fresh seed, 819,200 boards/arm/cell, four cells: `base` (the
defaults after the 2026-12-19 flips) and `f1` (`Some(1)`). Prediction: about
0.04% of boards, about 330 a cell, +0.0005 plain / +0.0000 PD IMPs a board
(the step's read, plus about +100 IMPs in all from yielding to the two-level
advance), replicating a pre-registered step so little regression is expected.

Pre-registered rule (agreed with jdh8 2026-12-19): `f1` wins plain in all
four cells -> `Some(1)` is proposed, the flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`; anything else -> the knob stays
`None`; a plain loss in any cell owes a trace by class. Read first: that
`base` passes on every divergent board (the last read found the rule
outranking a call the note said it did not).

### A/B `advance-one-level-four`: read 2026-12-20

Pueue 11, snapshot `bcf35aa6` (unsigned twin of `eec6c676`), `SEED_BASE`
`1797698558683193080`, 819,200 boards/arm/cell across four cells, ladder vs
BBA. Arms: `base` (defaults after the 2026-12-19 flips) and `f1`
(`advance_one_level_four_support = Some(1)`: a four-card major at the one
level on 6+ HCP with at most a singleton in partner's suit, `(1♦) 1♥ - 1♠`).
Prediction was about 330 a cell, +0.0005 plain / +0.0000 PD.

| cell | fired | plain DD ±95% | PD ±95% | verdicts (plain / PD) |
| --- | --- | --- | --- | --- |
| none | 303 | +0.0004 ±0.0002 | −0.0002 ±0.0002 | win / non-inferior |
| ns | 303 | +0.0003 ±0.0002 | −0.0004 ±0.0003 | win / loss |
| ew | 312 | +0.0003 ±0.0002 | −0.0004 ±0.0003 | win / loss |
| both | 301 | +0.0001 ±0.0003 | −0.0006 ±0.0003 | non-inferior / loss |

Pre-registered rule: plain win in all four cells proposes `Some(1)`; anything
else keeps `None`; a plain loss would owe a trace. Verdict: plain wins 3 of 4
(`none` +0.0004 ±0.0002; `ns` and `ew` +0.0003 ±0.0002) and is non-inferior
at `both` (+0.0001 ±0.0003), so `advance_one_level_four_support` stays
`None`, a recorded opt-in; no plain loss, so no trace is owed. PD is
non-inferior at `none` (−0.0002 ±0.0002) and loses in the other three cells
(`ns` and `ew` −0.0004 ±0.0003; `both` −0.0006 ±0.0003); against BBA a PD
loss is recorded rather than a veto, but here it sits beside a plain result
short of the rule. Firing ran 303 / 303 / 312 / 301 (1,219 total, under the
~330/cell prediction); replication is weaker than `o4s1 - o5s1` in
`advance-one-level` (+0.0005 / +0.0006 / +0.0004 / +0.0006 plain, win 4/4).

Read-first check passed: on all 1,219 divergent boards `base` passes and `f1`
bids a one-level major on exactly four cards with at most a singleton in
partner's suit (no rule outranked another call this time).

Breakdowns across all four cells (boards, plain / PD IMPs):

- Suit: `1♠` 983 (+685 / −1,050); `1♥` 236 (+161 / −244).
- Length in partner's suit: void 78 (+84 / −44); singleton 1,141
  (+762 / −1,250).
- HCP: 6–8 575 (+270 / −785); 9–11 464 (+461 / −243); 12+ 180 (+115 / −266).
- Overcaller's answer: pass 331 (+24 / −684); raise 780 (+758 / −517); own
  suit or other 70 (+84 / −31); notrump 38 (−20 / −62).
- Final contract: 2M 541 (+88 / −1,065); 1M 256 (−146 / −876); 4M 136
  (+328 / +160); 3NT 73 (−3 / −164); 3m 66 (+116 / +211); 2NT 29
  (+169 / +189); the rest small.

Reading: the plain gain comes from games and higher contracts found after the
raise (4M +328, 2NT +169, 3m +116), while the PD cost sits in the one- and
two-level major partscores (1M and 2M together: 797 boards, −58 plain /
−1,941 PD), where the light four-card bid gets played or raised to a level
perfect defense punishes. The 6–8 HCP band carries most of the PD loss.

Possible follow-up (proposal only, not queued): a 9+ HCP floor for the
four-card bid. It would keep 644 boards worth +576 / −509 by the bands above,
but that is post-hoc and needs its own pre-registered A/B on a fresh seed.

## The four-card advance on 9+ HCP: authored (2026-12-20)

Added `decision.instinct.advance_one_level_four_hcp` (`u8`, default `6`,
byte-identical at `6`), CLI `bba-gen --ns-advance-one-level-four-hcp <HCP>`.
It sets the fewest HCP for the four-card one-level advance of
`advance_one_level_four_support` (`(1♦) 1♥ - 1♠` on four spades with at most
`n` cards in partner's suit), and is read only while that knob is on.

The HCP split of `advance-one-level-four` (read 2026-12-20) was: 6–8 HCP,
575 boards, +270 plain / −785 PD IMPs; 9–11, 464 boards, +461 / −243; 12+,
180 boards, +115 / −266. jdh8 asked (2026-12-20) for the 9+ floor as its own
A/B. Because the cut was chosen after reading those numbers, the run uses a
fresh seed and 3,276,800 boards a cell (four times the last run; the effect
is about +0.0002 a board and the last CI was ±0.0002).

Queued 2026-12-20: A/B `advance-one-level-four-hcp`, ladder vs BBA
(`--our-floor american-instinct`), four cells, arms `base` (shipped defaults,
four-card advance off) and `h9` (`Some(1)`, floor `9`), via
`scripts/ab-advance-one-level-four-hcp.sh` into
`ab-results/advance-one-level-four-hcp`. Prediction: about 640 divergent
boards a cell, +0.0002 plain / −0.0002 PD a board, regression toward zero
expected. Read first: `base` passes on every divergent board and `h9` bids a
four-card major with at most a singleton on 9+ HCP. Pre-registered: `h9` plain
win in all four cells proposes `Some(1)` with `9` as default (jdh8's flip,
owes `scripts/smoke-identity.sh` with `default`); anything else keeps both
defaults (`None`, `6`) and closes the lane; a plain loss owes a trace first.

### A/B `advance-one-level-four-hcp`: read 2026-12-21

Pueue 16, snapshot `24b6cc76` (unsigned twin of `fd4a95ea`), `SEED_BASE`
`1797742494075755706`, 3,276,800 boards/arm/cell across four cells, ladder vs
BBA. Arms: `base` (shipped defaults, the four-card advance off) and `h9`
(`advance_one_level_four_support = Some(1)` with
`advance_one_level_four_hcp = 9`: a four-card major at the one level on 9+
HCP with at most a singleton in partner's suit, `(1♦) 1♥ - 1♠`). Prediction:
about 640 a cell, +0.0002 plain / −0.0002 PD.

| cell | fired | plain DD ±95% | PD ±95% | verdicts (plain / PD) |
| --- | ---: | ---: | ---: | --- |
| none | 682 | +0.0002 ±0.0001 | −0.0000 ±0.0001 | win / non-inferior |
| ns | 668 | +0.0002 ±0.0001 | −0.0000 ±0.0001 | win / non-inferior |
| ew | 692 | +0.0001 ±0.0001 | −0.0002 ±0.0001 | win / loss |
| both | 665 | +0.0002 ±0.0001 | −0.0002 ±0.0001 | win / loss |

Pre-registered rule: `h9` wins plain in all four cells proposes `Some(1)` with
a floor of 9 as the default; anything else closes the lane. Verdict: plain
wins 4/4 (+704 / +760 / +461 / +500 IMPs at none / ns / ew / both), so
`Some(1)` with `advance_one_level_four_hcp = 9` is proposed; the flip is
jdh8's and owes `scripts/smoke-identity.sh` with `default`. PD is non-inferior
at none and ns (−102 / −159 IMPs) and a loss at ew and both (−502 / −524),
every lower bound far above −δ; against BBA a PD loss is recorded and is no
veto. The post hoc cut replicated on a fresh seed at four times the size:
+0.0002 plain as predicted, and the PD cost about half the prediction (pooled
−0.0001).

Read-first passed on all 2,707 divergent boards: `base` passes and `h9` bids a
one-level major on exactly four cards with at most a singleton in partner's
suit and 9+ HCP.

Breakdowns across all four cells (boards, plain / PD IMPs):

- Suit: `1♠` 2,067 (+1,908 / −788); `1♥` 640 (+517 / −499).
- Length in partner's suit: void 166 (+396 / +370); singleton 2,541
  (+2,029 / −1,657).
- HCP: 9–11 2,142 (+1,561 / −1,597); 12+ 565 (+864 / +310).
- Overcaller's answer: raise 1,689 (+2,579 / +399); pass 868 (−263 / −1,655);
  own suit 104 (+73 / −18); notrump 42 (+78 / +35); other 4 (−42 / −48).
- Final contract: 2M 1,228 (+590 / −1,777); 1M 698 (−796 / −2,354);
  theirs 361 (+1,128 / +1,834); 4M 260 (+1,233 / +1,044);
  3NT 99 (+358 / +178); 3M 32 (−29 / −64); the rest small.
- Our partscores against games: our partscore undoubled 1,923 (−294 / −4,096);
  our game 353 (+1,601 / +1,232); their partscore 334 (+975 / +1,645); our
  partscore doubled 60 (+48 / −199).

Reading (agent's): the same picture as the first run with the weak band
removed. The plain gain is the games reached (353 boards,
+1,601) and the boards where the bid pushes them into a contract of their own
(361, +1,128); the PD cost is the 1M and 2M partscores (1,926 boards, −206
plain / −4,131 PD), worst where the overcaller passes the advance and it plays
at the one level (1M: 698 boards, −796 / −2,354). The 12+
HCP band wins on both scorers; 9–11 carries all of the PD cost. No further cut
is proposed.

### The four-card advance, flipped 2026-12-21

Decided 2026-12-21 by jdh8 on the pre-registered rule's proposal:
`advance_one_level_four_support = Some(1)` (was `None`) with
`advance_one_level_four_hcp = 9` (was `6`) are the crate defaults, and `None`
(with `6` for the floor) restores the prior defaults. Over partner's simple
one-level overcall (`(1♦) 1♥ - 1♠`), advancer bids a four-card major at the
one level with at most a singleton in partner's suit and 9+ HCP. In A/B
`advance-one-level-four-hcp` (3,276,800 boards a cell, ladder vs BBA), plain
won 4/4 at +0.0002 / +0.0002 / +0.0001 / +0.0002 at none / ns / ew / both
(each ±0.0001), while PD was −0.0000 / −0.0000 / −0.0002 / −0.0002
(non-inferior at none and ns, a loss at ew and both). The PD loss is recorded
and is no veto against BBA; a recorded trade-off. jdh8's answer was "1-3 as
you recommend" where the agent's item 3 said only that the knob met its rule;
the agent read it as taking the rule's proposal.

The ladder arms (`american_instinct()`, `strawberry_instinct()`) move by
design; `american()` should not (contested and defensive positions where the
net floor answers without consulting the rule). Identity run
`smoke-three-flips` (`scripts/smoke-identity.sh`, arm `default`, 400,000
boards, seed 1, the three flips of this day on together, control `32dcfd9e`)
read IDENTICAL on 2026-12-21: `american()` does not move. The next BBA anchor
is queued behind it as `anchor-three-flips`.

The knob's unit test asserts the new defaults and sets the floor back to 6
for its eight-point case. Because `bba-gen` flags only override when given,
the A/B runner's `base` arm is no longer the off arm at HEAD; rerun from a
pre-flip checkout.
