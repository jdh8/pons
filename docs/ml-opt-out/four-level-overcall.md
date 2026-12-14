# The four-level overcall

This file holds the trace, authoring and (later) A/B read for
`four_level_overcall` and `four_level_overcall_five`, part of
[the deterministic campaign](../ml-opt-out.md); "§N" refers to that
plan's sections.

## The four-level overcall: traced and authored (2026-12-14)

**Scope and method.** Sixth worklist's lane "net bids `4♠` / `4♥`, ladder
passes". An ad hoc script over `diff.floor.{none,both}.jsonl` of BBA anchor
`7b8296d9` (409,600 boards, none and both vulnerable), net minus ladder. It is
a trace, not a measurement: boards where both floors pass are absent. The net
bids `4♥` or `4♠` where the ladder passes on 3,257 boards, +7,705 / +4,688
(the worklist's `4♠` 1,786, +5,336 / +3,706; `4♥` 1,471, +2,369 / +982). By
who on our side had named the major before:

| Named by | Boards | Plain | PD |
|---|---:|---:|---:|
| Nobody | 1,073 | +3,169 | +2,452 |
| Partner only | 981 | +2,587 | +1,324 |
| Bidder only | 552 | +474 | +37 |
| Both | 298 | +478 | +96 |

The other 353 boards are in a major the opponents named. Slice: the major is
named by nobody, our side has not bid (doubles do not count), the bid is at
the cheapest level, their suit bid is live, and the ladder passes or doubles.
That is 471 boards, +1,515 / +932: 123 (+178 / +54) over their three-level bid
(`(3♠)` then `4♥`), and 348 (+1,337 / +878; +0.0033 / +0.0021 a board on
409,600) over their four-level bid. On the 348, the ladder passes on 299
(+1,159 / +765) and doubles on 49 (+178 / +113). The 348 by holding:

| Holding | Boards | Plain | PD | Plain/bd |
|---|---:|---:|---:|---:|
| Six or more cards | 210 | +834 | +527 | +3.97 |
| Five, at most a singleton in their suit | 97 | +380 | +255 | +3.92 |
| Five, two or more in their suit | 41 | +123 | +96 | +3.00 |

The first two holdings by HCP:

| Holding | HCP | Boards | Plain | PD |
|---|---|---:|---:|---:|
| Six or more cards | Under 10 | 60 | +53 | +63 |
| Six or more cards | 10 to 12 | 57 | +220 | +150 |
| Six or more cards | 13 to 15 | 48 | +325 | +220 |
| Six or more cards | 16 or more | 45 | +236 | +94 |
| Five, at most a singleton | Under 10 | 24 | +9 | -7 |
| Five, at most a singleton | 10 to 12 | 24 | +102 | +50 |
| Five, at most a singleton | 13 to 15 | 31 | +163 | +148 |
| Five, at most a singleton | 16 or more | 18 | +106 | +64 |

Totals matching the arms: six or more with 13+ HCP is 93 boards, +561 / +314
(+0.0014 / +0.0008 a board); six or more with 10+ HCP is 150, +781 / +464
(+0.0019 / +0.0011); adding five-card suits with at most a singleton and 10+
HCP (73, +371 / +262) gives 223, +1,152 / +726 (+0.0028 / +0.0018). Splits of
the 150 (six or more, 10+ HCP): direct seat 134 (+681 / +393), balancing 16
(+100 / +71); their bid `4♥` 91 (+478 / +361), `4♣` 34 (+192 / +64), `4♦` 25
(+111 / +39); none vulnerable 80 (+399 / +252), both 70 (+382 / +212); ladder
passes 129 (+688 / +404), doubles 21 (+93 / +60). Largest shapes on the 150:
`(3x) - (4x)` 51 (+226 / +78), `(4x)` 32 (+160 / +70), `(2x) - (4x)` 24
(+137 / +83), `(1x) - (4x)` 16 (+111 / +120); the bidder had doubled earlier
on `(1x) X (4x) - -` 7 (+35 / +10) and `(2x) X (4x) - -` 6 (+42 / +48). Splits
of the 73 (five, at most a singleton, 10+ HCP): direct 55 (+283 / +223),
balancing 18 (+88 / +39); over `4♥` 65 (+330 / +247); `(1x) - (4x)` 26
(+159 / +139), `(2x) - (4x)` 16 (+90 / +73).

**Why the ladder passes.** Its overcall rule is a table of level and points,
(1, 8), (2, 10), (3, 13), on a five-card suit with at most 16 points, anchored
on `we_have_not_bid`. It has no row for the four level. `game_level_fit`
(default `Some(10)`, less one for shortness, eight with the high-level
double's count) counts combined trumps from partner's shown length, which is
zero while partner is silent, so even a seven-card suit falls short. The
generic game rule needs 25 combined points with partner's shown floor. The
high-level double needs 19 HCP (`high_level_double = Some(19)`). So
`AKJ6532.J.A7.Q42` passes over `(4♥)`.

**Authored (default off).** Two knobs on `InstinctProfile`, both default
`None` (byte-identical), no web toggle.
`decision.instinct.four_level_overcall: Option<u8>` (CLI
`bba-gen --ns-four-level-overcall POINTS`) bids `4♥` or `4♠`, a major they
have not bid, under `Some(p)` on `p` points and six cards when our side has
not bid (a double is not a bid, so a hand that doubled earlier, or whose
partner did, qualifies), the penalty latch is not in force
(`may_pull_penalty`), and their live undoubled bid is a four-level suit bid
(`4♣`, `4♦` or `4♥`). Points are the ladder's point count, the overcall
table's currency (HCP plus upgrades), not raw HCP.
`decision.instinct.four_level_overcall_five: Option<u8>` (CLI
`bba-gen --ns-four-level-overcall-five CARDS`, requiring the first flag) adds
under `Some(n)` five cards with at most `n` cards in the suit of their live
bid, on the same points; it does nothing while `four_level_overcall` is
`None`. Weight is 105 (100 plus the major bonus), the overcall rule's weight:
above the high-level double (85) and pass, and below `game_level_fit` (125)
and the forced advances of partner's double (145). Natural, to play, no alert,
no upper limit. Examples at `Some(13)`: `AKJ6532.J.A7.Q42` bids `4♠` over
`(4♥)`, `(1♥) - (4♥)`, `(3♥) - (4♥)` and `(4♥) - -`; `A7.AKJ653.J2.Q42` bids
`4♥` over `(4♣)`. `KQJ653.4.A72.842` (10 HCP) passes at 13 and bids at 10.
With five: `AK963.4.AJ2.Q943` over `(1♥) - (4♥)` bids `4♠` at
`four_level_overcall_five = Some(1)` and passes at `Some(0)` or `None`. Fixed,
not knobs: majors only; their bid at the four level only (not `(3♠) 4♥`, where
the trace found +178 / +54 on 123 boards); not once our side has bid; not
while partner's double of their bid is live (the forced-advance rules own
that). Continuations, checked by probe and not authored: partner passes
`(4♥) 4♠ -` on a flat 12 HCP and on 17 HCP with a doubleton spade, so there is
no slam try (a named ceiling); over `(4♥) 4♠ (5♥)` the existing
`double_over_our_game` count doubles; `(4♥) 4♠ (X)` is passed. Caveats: the
trace counts the net's choices, not this rule's (boards where both floors pass
are absent, and the trace bands are HCP while the rule counts points);
double-dummy cannot price what `4♠` does to their five-level decision. Tests:
`four_level_overcall_bids_a_long_major_over_their_four_level_bid` and
`four_level_overcall_is_inert_under_the_net_floor`.

**The A/B.** `scripts/ab-four-level-overcall.sh`, queued 2026-12-14 as
`four-level-overcall`: the ladder (`--our-floor american-instinct`) against
BBA, 819,200 boards per arm per cell, four vulnerability cells, one fresh
seed. Arms: `base` (off), `p13` (`Some(13)`), `p10` (`Some(10)`), `f1`
(`Some(10)` with `four_level_overcall_five = Some(1)`). Results in
`ab-results/four-level-overcall`. Pre-registered in the runner's header: the
widest arm that wins plain in all four cells, and whose step from the next
narrower arm is not a plain loss in any cell, is proposed to jdh8 as the
default (the flip is his and owes `scripts/smoke-identity.sh` with `default`);
otherwise both knobs stay `None`, and a plain loss in any cell owes a trace of
the worst boards by class. Upper-bound predictions, plain / PD IMPs a board:
`p13` +0.0014 / +0.0008, `p10` +0.0019 / +0.0011, `f1` +0.0028 / +0.0018, each
on under 0.1% of boards. The node is defensive (they opened), so the shipped
`american()` answers with the net and should never consult the rule; a unit
test asserts it and the flip's smoke identity will check it. Read below.

**Smoke identity of the default-off add (read 2026-12-15).** Pueue 2
`smoke-four-level-overcall` (`scripts/smoke-identity.sh cc2154cf`, snapshot
`1a914f99`, the tree landed on `main` unchanged; `smoke-default`, seed 1,
400,000 boards per arm): `IDENTICAL` on `default` (`american()`) and
`IDENTICAL` on `instinct` (the ladder arm). With both knobs `None` the add
moves no call on either arm, so it owes KR1 nothing further; a flip owes its
own identity run.

**Leads left by the same trace.** Not authored and not measured; each figure
is plain / PD on the same 409,600 boards. The net pulls partner's `3NT` to
`4♥` or `4♠` in a major nobody named on 311 boards, +794 / +931 (six cards
124, +435 / +479; five 126, +218 / +247); untraced, and it may be a transfer
the ladder does not read. The same four-level major after our side has bid
(`(1x) 2y (4z) 4M`) occurs on 131 boards, +624 / +478; outside this rule,
which needs `we_have_not_bid`. A first-action five of a minor over their
four-level bid is 55 boards, +214 / +168. A first-action four of a minor over
their three-level bid is 113 boards, +186 / -178, negative on PD. Below the
three level (the net bids a one- or two-level suit where the ladder passes on
9,848 boards, +11,510 / +2,146 before `advance_new_suit` took its share):
opener's two-level rebid over partner's free `1NT`, `1x (1y) 1NT - 2z`, is 403
boards, +307 / +513; the sandwich overcall over `(1x) - (1NT)` is 101 boards,
+402 / +297; the free advance of partner's double is 658 boards, +981 / +662,
which `free_advance` already measured as a plain loss; opener's reopening bid
is 1,430 boards, +750 / -618, negative on PD.
