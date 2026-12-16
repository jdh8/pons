# The raise of partner's one-level overcall

This file holds the trace, authoring and (later) A/B read for
`two_level_fit`, part of [the deterministic campaign](../ml-opt-out.md);
"§N" refers to that plan's sections.

## The two-level raise on known trumps: traced and authored (2026-12-17)

**Scope and method.** The two-level twin of
[three_level_fit](three-level-fit.md), which that trace left alone as small
and PD-negative over the whole class (1,196 boards, +967 / -386). An ad hoc
script read `diff.floor.{none,both}.jsonl` of BBA anchor `b8a0adab` (409,600
boards, none and both vulnerable), net minus ladder, plain double-dummy IMPs
/ perfect-defense IMPs. A trace, not a measurement: boards where both floors
pass are absent. The slice is one role: they opened at the one level,
partner overcalled in a suit at the one level, we have not acted, and the
net raises partner's suit where the ladder passes.

**The ladder passes a bust with four trumps.** Its two-level raise asks
three-card support and six points, and its preemptive raise jumps to game
on five trumps. Every board below is four-card support and under 6 HCP. By
RHO's call, with two the cheapest level of our suit:

| RHO | Net bids two | Plain | PD | Net jumps to three | Plain | PD |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bid at the two level | 149 | +424 | +326 | 93 | +311 | +228 |
| Doubled | 154 | +231 | +151 | 35 | +54 | +18 |
| Bid at the one level | 70 | -19 | -62 | 117 | +34 | -28 |
| Passed | 62 | -50 | -61 | 46 | -2 | -30 |

The raise earns once RHO has shown a fit or values at the two level, or
doubled; over a pass or a one-level bid it does not. The first two rows are
431 boards, +1,020 / +723; the two-level bids alone are 303, +655 / +477
(+0.0016 / +0.0012 IMPs/board over 409,600). Over RHO's two-level bid both
vulnerabilities gain alike: none 77 boards, +215 / +175; both 72, +209 /
+151. Over the double: none 82, +151 / +108; both 72, +80 / +43. Of the 163
two-level raises over RHO's two-level bid (any length, 149 on four cards),
RHO had raised opener on 65, +148 / +115, and bid a new suit on 98, +288 /
+224; spades are 136 of them, +394 / +317, hearts 20, +10 / -15, diamonds 7,
+32 / +37.

**Left to `three_level_fit`.** Where RHO's two-level bid outranks our suit
and three is the cheapest level, the net bids three on four cards and the
ladder passes on 136 boards, +342 / +197 (under 6 HCP 62, +122 / +93; 6 to
9 HCP 74, +220 / +104). That is `three_level_fit`'s bid on nine known
trumps, on the flip ledger at ten and at nine not vulnerable (§6); nothing
is authored for it here. Over RHO's three-level bid the same hand is 115
boards, +53 / -67.

**Authored, default off.** `decision.instinct.two_level_fit`, an
`Option<u8>` on `InstinctProfile`, default `None` (byte-identical), CLI
`bba-gen --ns-two-level-fit TRUMPS`, no web toggle. Under `Some(n)`, when
they opened at the one level, partner's one-level suit bid is our side's
only action, RHO bid at the two level or doubled, and two is the cheapest
level of partner's suit, the advancer bids two on `n` known trumps (our
length plus the length partner has shown), whatever the points. Weight 118,
`three_level_fit`'s: below the point-count raises (120), so a hand with the
values still picks its own level, and above pass. Natural, no alert.
Examples at `Some(9)`: `(1♥) 1♠ (2♥)` with `T543.876.64.A852` passes off
and bids `2♠` on, as it does over `(1♣) 1♠ (2♦)` and `(1♥) 1♠ (X)`; three
spades pass. Out of scope: RHO's pass and one-level bid (the trace has them
losing), `2NT` and a two-level bid above our suit (three is then the
cheapest level), a jump to three (the net's choice on 128 of the 431
boards), a two-level overcall (`overcall_raise_fit`). Caveat: the
overcaller reads the raise as the ladder's six points and may bid on. Test:
`two_level_fit_raises_partners_one_level_overcall`.

**The A/B.** `scripts/ab-two-level-fit.sh`, queued 2026-12-17 as
`two-level-fit`: ladder (`--our-floor american-instinct`) vs BBA, 819,200
boards/arm/cell, four vulnerability cells, one fresh seed, arms `base` and
`t9` (`two_level_fit` at 9), results in `ab-results/two-level-fit`.
Upper-bound prediction: at most +0.0016 plain / +0.0012 PD a board on 0.07%
of boards from the hands the net raises to two, and up to +0.0025 / +0.0018
on 0.11% if two earns what the net's jump to three does; expect about half.
Pre-registered in the runner header (the agent's proposal; jdh8 may replace
it before the read): `t9` a plain win in all four cells is proposed as the
default; plain non-inferior without four wins leaves the knob `None`; a
plain loss in any cell owes a trace of the worst boards first. The flip is
jdh8's and owes `scripts/smoke-identity.sh` with `default`: the node is
defensive (they opened), so shipped `american()` answers with the net and
should not consult the rule. Read owed.
