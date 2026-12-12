# Free advance of a takeout double

This file holds the trace, authoring, and queued A/B specification for
`free_advance`, covering five-card suit advances over RHO's one-level bid
after partner's takeout double. It is part of [the deterministic
campaign](../ml-opt-out.md), and any "§N" reference inside it points to that
plan's sections.

## The free advance: traced and authored (2026-12-12)

**Scope and method.** This trace used anchor snapshot `f5237c0c`
(`ab-results/anchor/2026-12-10-f5237c0c/`), 409,600 boards, vulnerabilities
none and both, reading `diff.floor.{none,both}.jsonl` (the net-minus-ladder
diff at one table) with an ad hoc script. It is a trace, not a measurement:
boards where both floors pass are not in the diff, and the continuations
after the bid are the net's. The fourth worklist's largest move is still
"net acts, ladder passes" (44,101 boards, 73% of the plain worth). Inside
it, where the net bids and the ladder passes (34,234 boards, +52,637 plain /
+12,987 PD), most slices lose their worth under perfect defense. The
advancer's first action after partner's takeout double and RHO's bid keeps
it: 910 boards, +1,780 / +1,300.

**The pair.** The seat is `P* (1x) X (1y)` or `P* (1x) X (1NT)`: partner
doubled their one-level suit opening and RHO bid at the one level; the same
after a balancing double, `(1x) - - X (1y)`. In that seat the net bid a suit
where the ladder passed on 683 boards, +1,123 plain / +924 PD; at the
cheapest level 584 boards, +884 / +810. By the bidder's length in the suit
(cheapest level): five cards 398 boards, +583 / +587; six or more 84, +136 /
+150; four 101, +164 / +77. Five or more is 482 boards, +719 / +737. On the
482, by the bidder's HCP:

| Bidder HCP | Boards | Plain IMPs | PD IMPs |
| --- | ---: | ---: | ---: |
| 8 or more | 78 | +140 | +181 |
| 6 to 7 | 113 | +206 | +203 |
| 4 to 5 | 171 | +188 | +129 |
| 0 to 3 | 120 | +185 | +224 |

By vulnerability: none 244 boards, +450 plain / +454 PD; both 238, +269 /
+283. By RHO's bid: a suit 347, +474 / +470; `1NT` 135, +245 / +267. By our
level: the two level 382, +569 / +598; the one level 100, +150 / +139. After
a direct double 461, +686 / +699; after a balancing double 21, +33 / +38.
The mirror (ladder bids, net passes) is 6 boards.

**Why the ladder passes.** Its advance rules ask for RHO's pass
(`… (bid) X -`): they are the forced advance. Once RHO bids, the only rule
left is the overcall rule, anchored on "we have not bid": a five-card suit
on 8 points at the one level, 10 at the two level. Standard theory: RHO's
bid lifts the obligation to bid, not partner's request for our suit; a free
bid on a five-card suit is routine on modest values.

**Authored (default off).** One knob was added:
`decision.instinct.free_advance: Option<u8>` on `InstinctProfile`, default
`None`, so the ladder and `american()` are byte-identical until it is set.
With `Some(n)`, when partner doubled their one-level suit opening and RHO
bid at the one level (a new suit or `1NT`; any number of leading passes;
also after a balancing double), the ladder bids a five-card or longer suit
they have not bid, at the cheapest level (so the one or two level), on `n`
HCP. Rule weight is 110, plus 5 for a major: the forced advance's own
five-card weight, above the overcall rule's 100. There is no upper limit; a
hand with overcall values makes the same bid it made before. It does not
fire over RHO's two-level bid (a raise included), on a four-card suit, or in
a suit they bid. The doubler's side needed nothing new: `rein_advance_raise`
(default on) already treats any suit partner names after our double as a
possibly bust advance, so a minimum doubler (under 17 points) does not raise
it to the three level or higher, and the two-level raise asks three-card
support and 6 points. The reading needed nothing either: the natural walk
reads a suit bid after partner's double as four or more cards and claims no
points (it is not read as an overcall because our side has already acted),
which is sound under the knob. The bid is natural and needs no alert. CLI:
`bba-gen --ns-free-advance HCP`; no web toggle. It is a ladder rule the net
arm never runs (§4, first row): they opened, so the node is defensive and
the net answers under `american()`. Tests:
`free_advance_bids_a_five_card_suit_over_rhos_bid` and
`free_advance_is_inert_under_the_net_floor`.

Examples: over `(1♥) X (1♠)`, `Q3.T963.A6542.96` (6 HCP) bids `2♦` at
`Some(6)` and passes at `Some(7)` or `None`; over `(1♣) - - X (1♥)`,
`QJ432.JT.KT8.543` bids `1♠` at `Some(6)`; over `(1♥) X (2♥)` the first hand
passes.

**The A/B.** `scripts/ab-free-advance.sh` was queued as pueue `free-advance`
(id 3, snapshot `8b43231f`): ladder (`--our-floor american-instinct`) vs
BBA, four cells, 819,200 boards per arm per cell, one fresh seed, arms
`base`, `f6`, `f4`, `f0` (`--ns-free-advance 6`, `4`, `0`). Each arm is read
against `base` and each step against the narrower arm (`f4` minus `f6`, `f0`
minus `f4`). Plain DD is the verdict and PD the guard, delta = 0.002
IMPs/board; the decision rule is pre-registered in the runner's header (an
arm that wins plain 4/4 is proposed as the default, of several the widest
whose step is no plain loss in any cell; the flip is jdh8's and owes
`scripts/smoke-identity.sh` with `default`). No prediction: the trace sees
only the boards the net chose, the rule also bids where the net passes, and
its 482 boards are 0.12% of the anchor. The sibling `balancing-double` run
resolved cells of 708 to 1,344 fired boards to a 95% half-width of 0.0002 to
0.0005 IMPs/board at this size, so the size was kept.

**Not authored.** In the same seat: four-card suits (101 boards, +164 plain
/ +77 PD); the net's jumps (to the two level 35 boards, +136 / +88; to the
three level 43, +76 / -54); the net's double where the ladder passes (193
boards, +123 / -70); and RHO's two-level bids (about 70 boards in all).

Other slices of the same trace that were looked at and not cut to a rule:
the residue over their undoubled four-level or higher suit bid, after
`game_level_fit = Some(10)`, is still 3,017 boards, +12,270 plain / +6,940
PD (+4.07 a board), positive in every class (whoever named the suit, every
true fit from eight to eleven), and the `game-level-fit` A/B already showed
nine known trumps losing, so the net selects on something the known-trump
count does not see; a first-action four-level overcall over their four-level
bid is 235 boards, +1,002 / +669; a three-level first action over their
two-level bid is 759 boards, +1,096 / +966, but it is a mix (214 over their
`(1♥) - (2NT)`, 107 over a strong `(2♣)`) with no single rule.

## The free advance: read (2026-12-13)

**Verdict.** Pueue 3 `free-advance` (`scripts/ab-free-advance.sh`, snapshot
`8b43231f`, parent `91b383ca`, docs-only diff from `5d45d52d`,
`SEED_BASE=1797089441133787425`) ran `--our-floor american-instinct` against
BBA across four vulnerability cells, 819,200 boards/arm/cell (plain DD
verdict, PD guard, one solve, delta = 0.002 IMPs/board; arms `base`, `f6`,
`f4`, `f0` for `--ns-free-advance 6`, `4`, `0`). Every arm lost plain in at
least two cells, so by the pre-registered rule (any plain loss traces worst
boards first) `decision.instinct.free_advance` stays `None` with nothing
proposed. `loss` marks a 95% interval below zero on the Verdict line; on plain no
cell's lower bound reached -delta (worst: `f0 - base` at both, -0.0012
±0.0006).

**Per cell.** IMPs/board (95% half-width) below; PD lost in every cell of
`f4 - base`, `f0 - base`, `f4 - f6` and `f0 - f4`, plus `ew` and `both` of
`f6 - base` (no veto vs BBA; plain lost too). Every divergent board (2,101,
3,377 and 4,927 across four cells of the same deals for `f6`, `f4` and `f0`
vs `base`) parted at the free-advance bid where the other passed: totals
-713 / -1,358, -1,824 / -4,162 and -2,542 / -6,961 plain / PD IMPs. In
`f6 - base`: one-level 237 (-28 / -372), two-level 1,864 (-685 / -986);
direct 1,910 (-641 / -1,173), balancing 191 (-72 / -185). Next: LHO bid 949
(-748 / -625), doubled 388 (-11 / +103), RHO bid 387 (-210 / -333), doubler
raised 118 (+83 / -194), stood 221 (+72 / -391).

| Pair | Cell | Fired | Plain | PD | Plain verdict |
| --- | --- | ---: | ---: | ---: | --- |
| `f6 - base` | none | 516 | -0.0000 ±0.0003 | -0.0003 ±0.0003 | non-inferior |
| `f6 - base` | ns | 537 | -0.0001 ±0.0003 | -0.0002 ±0.0004 | non-inferior |
| `f6 - base` | ew | 515 | -0.0003 ±0.0003 | -0.0006 ±0.0004 | loss |
| `f6 - base` | both | 533 | -0.0004 ±0.0003 | -0.0006 ±0.0004 | loss |
| `f4 - base` | none | 839 | -0.0002 ±0.0004 | -0.0010 ±0.0004 | non-inferior |
| `f4 - base` | ns | 848 | -0.0004 ±0.0004 | -0.0010 ±0.0005 | non-inferior |
| `f4 - base` | ew | 839 | -0.0008 ±0.0004 | -0.0016 ±0.0005 | loss |
| `f4 - base` | both | 851 | -0.0008 ±0.0005 | -0.0015 ±0.0006 | loss |
| `f0 - base` | none | 1,234 | -0.0002 ±0.0005 | -0.0015 ±0.0005 | non-inferior |
| `f0 - base` | ns | 1,222 | -0.0006 ±0.0005 | -0.0019 ±0.0006 | loss |
| `f0 - base` | ew | 1,237 | -0.0010 ±0.0006 | -0.0024 ±0.0007 | loss |
| `f0 - base` | both | 1,234 | -0.0012 ±0.0006 | -0.0026 ±0.0007 | loss |
| `f4 - f6` | none | 323 | -0.0002 ±0.0002 | -0.0007 ±0.0003 | non-inferior |
| `f4 - f6` | ns | 311 | -0.0003 ±0.0003 | -0.0008 ±0.0003 | loss |
| `f4 - f6` | ew | 324 | -0.0004 ±0.0003 | -0.0010 ±0.0003 | loss |
| `f4 - f6` | both | 318 | -0.0004 ±0.0003 | -0.0010 ±0.0004 | loss |
| `f0 - f4` | none | 395 | +0.0000 ±0.0003 | -0.0005 ±0.0003 | non-inferior |
| `f0 - f4` | ns | 374 | -0.0002 ±0.0003 | -0.0009 ±0.0004 | non-inferior |
| `f0 - f4` | ew | 398 | -0.0002 ±0.0004 | -0.0008 ±0.0004 | non-inferior |
| `f0 - f4` | both | 383 | -0.0004 ±0.0004 | -0.0011 ±0.0004 | loss |

**The `(1NT)` lane.** `(1NT)` lost on its own as a bridge effect, not a
missing continuation: in `f6 - base`, RHO `1NT` was 785 boards (-813 / -834,
-1.04 plain/board) vs suit 1,316 (+100 / -524). Where `base` passed `1NT`
out (116 boards), bidding cost -395 / -686, releasing them from a beaten
`1NT` into two of a major with half the deck or more ours; on 260 boards
`base`'s doubler doubled again, reaching three and pushing them to three
while the arm sold out at two (-451 / -708). Steps: `f4 - f6` 300
(-37 / -455), `f0 - f4` 329 (+93 / -129).

**The bidder's leap.** Over partner's raise of our free bid, two rules
written for partner's suit jumped to four of ours: weight-130 preemptive
jump (under 6 HCP, five-card support, 3+ shown) mistook our suit and five
cards for partner's; weight-150 point-count game fired on 6+ HCP on fewer
boards. Under `probe-decision` (`PROBE_FLOOR=instinct`), on
`(1♣) X (1♦) 1♥ (1♠) 2♥ -` both `A5.T9862.764.652` (130) and
`Q3.JT763.8764.KJ` (150) bid `4♥`; on `(1♥) X (1♠) 2♣ (2♥) 3♣ -`,
`QT763.65.6.T7632` bid `4♣` (130). Four-cell leaps vs the rest follow; steps
were `f4 - f6` 493 (-974 / -2,180 of -1,111 / -2,804) and `f0 - f4` 732
(-1,084 / -2,605 of -718 / -2,799), worst over two-level raises (`f0 - base`
573, -1,688 / -2,741, -2.95 plain/board, vs 743, -458 / -2,391 over three).
Scanning `base-none` (819,200 boards, both tables) for 5 HCP or fewer
jumping to four of its own 5+ suit over partner's bid found about
1,775/table for us (1,799, 1,751) vs 390 for BBA (417, 367): of the 1,799,
1,060 after a double by our side (`JT962.K53.T75.T4`,
`(1♥) X - 1♠ (2♥) 2♠ - 4♠`) and 739 without one, 732 of them after our
opening (`86532.A843.J87.4`, `1♣ (1♥) 1♠ - 2♠ - 4♠`); a count, not a price
(rule unseen).

| Pair | Leap (boards, plain / PD) | No leap `(1NT)` lane | No leap suit lane |
| --- | ---: | ---: | ---: |
| `f6 - base` | 91, -88 / -347 | 775, -918 / -905 | 1,235, +293 / -106 |
| `f4 - base` | 584, -1,062 / -2,527 | 1,005, -969 / -1,118 | 1,788, +207 / -517 |
| `f0 - base` | 1,316, -2,146 / -5,132 | 1,198, -974 / -1,202 | 2,413, +578 / -627 |

**What is left.** The no-leap suit lane above was positive plain and
negative PD in every arm (+0.12 to +0.24 plain IMPs/fired board, at most
+0.0002 IMPs/board, below 0.0003 to 0.0006 per-cell half-widths). Anchor
`f5237c0c` sized the net at +719 / +737 on 482 boards (about +1.5/board);
the rule also bid where the net passed.

**Next.** The knob stays `None`. The leap misfire is a base-arm lead and
gets its own knob and A/B (preemptive jump only in a suit partner named
first), queued next. Re-running without `(1NT)` is worth box time only if
that follow-up wins and flips; best case here is flat plain and a PD loss,
staying `None`.
