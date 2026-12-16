# The raise of partner's two-level overcall

This file holds the trace, authoring and (later) A/B read for
`overcall_raise_fit`, part of [the deterministic campaign](../ml-opt-out.md);
"§N" refers to that plan's sections.

## The raise on known trumps: traced and authored (2026-12-16)

**Scope and method.** The second class of the three-level lane
([three-level-new-suit.md](three-level-new-suit.md), "Raise of partner's
live two-level bid"), left unauthored there. An ad hoc script read
`diff.floor.{none,both}.jsonl` of BBA anchor `b8a0adab` (409,600 boards, none
and both vulnerable), net minus ladder. A trace, not a measurement: boards
where both floors pass are absent, and true trumps count both hands while
the bidder sees one. First divergence where the net bids three of the suit
partner bid at the two level, that bid is still live (RHO passed or
doubled), and the ladder passes: 1,819 boards, +2,080 plain / -232 PD (plain
double-dummy IMPs / perfect-defense IMPs).

**One role earns.** By who we are:

| Role | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| Advancer of partner's overcall, their one-level opening | 1,325 | +2,238 | +329 |
| Advancer of partner's overcall, their weak two | 67 | -28 | -132 |
| Partner opened and bid two of the suit later | 216 | -41 | -220 |
| Partner's weak two, doubled | 103 | -59 | -105 |
| We doubled, partner advanced at the two level | 55 | +3 | -20 |
| We opened, partner responded at the two level | 36 | -32 | -83 |

The remaining 17 boards are small cells. The lead is the first row, +0.0055
/ +0.0008 IMPs/board over 409,600.

**The lead by what the advancer knows.** Known trumps are our length plus
five for an overcall and six for a jump overcall, which is what the reading
shows (`(1♠) 2♣` reads five clubs, `(1♣) 2♠` six spades):

| Known trumps | Boards | Plain | PD | Plain/bd |
| --- | ---: | ---: | ---: | ---: |
| 8 | 6 | +17 | +10 | +2.83 |
| 9 | 922 | +1,413 | +3 | +1.53 |
| 10 or more | 397 | +808 | +316 | +2.04 |

By true combined trumps: nine 731 boards (+712 / -503), ten or more 591
(+1,527 / +840); the six-card simple overcall is what separates the two
counts. By the overcall: simple 646 (+938 / +211), jump 267 (+436 / +146),
over their `1NT` 412 (+864 / -28). By RHO: over a suit opening, pass 683
(+1,141 / +290) and double 230 (+233 / +67); over `1NT`, pass 73 (+121 /
+20) and double 339 (+743 / -48), since the book owns `(1NT) 2x -` and the
floor mostly sees the doubled twin. By the overcall's seat: direct 1,149
(+1,979 / +294), fourth 176 (+259 / +35). By cell and known trumps: none,
nine 468 (+890 / +318) and ten 195 (+372 / +197); both, nine 454 (+523 /
-315) and ten 202 (+436 / +119). By suit: a minor on nine 618 (+1,059 /
+246), a major on nine 304 (+354 / -243). By HCP on nine or more known:
0-3 79 boards (+92 / +17), 4-5 238 (+238 / -113), 6-7 492 (+951 / +227),
8-9 510 (+940 / +188); no board has ten, because the ladder's point raise
takes those.

**Why the ladder passes.** The raise ladder asks three-card support and ten
points for the three level, and the Rubens cue-raise takes the limit raise
or better. A weak hand with four trumps has no call.
`three_level_fit` ([three-level-fit.md](three-level-fit.md)) is the same bid
on the same count, but it reads their live undoubled bid; here partner's bid
is live.

**Authored, default off.** `decision.instinct.overcall_raise_fit`, an
`Option<u8>` on `InstinctProfile`, default `None` (byte-identical), CLI
`bba-gen --ns-overcall-raise-fit TRUMPS`, no web toggle. Under `Some(n)`,
when they opened at the one level (a suit or `1NT`), partner's two-level suit
bid is our side's first action and the last bid, and RHO passed or doubled,
the advancer bids three of the suit when our length plus the length partner
has shown reaches `n`, whatever the points. Weight 118, the weight of
`three_level_fit`: below the point-count raises (120), so the hand with the
values keeps its own call. Natural and preemptive, no alert. The count uses
the reading, so an artificial two-level call that shows the named suit short
is never raised. Examples: `(1♠) 2♣ -` with `83.Q842.J93.K742` passes off,
bids `3♣` at `Some(9)`, passes at `Some(10)`; `(1♠) 2♣ (X)` the same;
`(1NT) 2♥ (X)` with four hearts bids `3♥`; `(1♣) 2♠ -` with `Q83.842.J932.K74`
bids `3♠` at `Some(9)`. Out of scope: RHO's bid (that is `three_level_fit`),
their weak two, partner's two-level bid after our side has acted, the
overcaller's answer (left to the existing ladder, which may read the raise
as ten points). Test:
`overcall_raise_fit_raises_partners_two_level_overcall`.

**The A/B.** `scripts/ab-overcall-raise-fit.sh`, queued 2026-12-16 as
`overcall-raise-fit`: ladder (`--our-floor american-instinct`) vs BBA,
819,200 boards/arm/cell, four vulnerability cells, one fresh seed, arms
`base`, `f10`, `f9` (`overcall_raise_fit` at 10 and 9), results in
`ab-results/overcall-raise-fit`. Upper-bound prediction (the trace counts
the net's raises where the ladder passes; the rule also raises where the net
passes, and the `ns` and `ew` cells were not traced): `f10` at most +0.0020
plain / +0.0008 PD a board on 0.10% of boards, `f9` at most +0.0054 /
+0.0008 on 0.32%. Pre-registered in the runner header (the agent's proposal;
jdh8 may replace it before the read): the widest arm that wins plain in all
four cells, and whose step from the narrower arm is not a plain loss in any
cell, is proposed as the default; a step `f9 - f10` that loses plain only
where we are vulnerable proposes `f10` with a not-vulnerable split of nine
as the follow-up; no arm winning plain 4/4 leaves the knob `None`, and a
plain loss in any cell owes a trace of the worst boards first. The flip is
jdh8's and owes `scripts/smoke-identity.sh` with `default`; if `american()`
moves there, the `american()` pair decides the default and a ladder-only win
goes on the flip ledger (§6). Read owed.
