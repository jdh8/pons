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
