# Balancing takeout double

This file holds the trace, authoring, and queued A/B specification for
`balancing_double`, covering light takeout doubles in the pass-out seat `(1x)
- -` and advancer's adjusted jumps. It is part of [the deterministic
campaign](../ml-opt-out.md), and any "§N" reference inside it points to that
plan's sections.

## The balancing double: traced and authored (2026-12-12)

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
