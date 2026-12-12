# Partner's notrump stops their suit

This file holds the trace, authoring, and A/B read for
`partner_notrump_stops`, which lets the `3NT` raise trust partner's live
natural `1NT` or `2NT` as a stopper. It is part of [the deterministic
campaign](../ml-opt-out.md), and any "§N" reference inside it points to that
plan's sections.

## Partner's notrump stops their suit: traced and authored (2026-12-08)

**Scope and method.** Read `diff.floor.{none,both}.jsonl` of BBA anchor
`a8db8257` (409,600 boards, vulnerabilities none and both), ad hoc script, net
minus ladder. Trace, not measurement: boards where both floors pass are not in
the diff. Stopper: A, Kx, Qxx, or Jxxx. Third worklist "net bids `3NT`, ladder
passes": 1,093 boards, +3,479 plain / +2,340 PD.

**The slice.** Partner's `1NT` or `2NT` is live, undoubled, RHO passed, net
raises to `3NT`, ladder passes: 620 boards, +2,751 plain / +2,377 PD (+0.0067
/ +0.0058 IMPs/board over 409,600), +4.4 plain a board fired. Over `2NT`: 455
(+2,175 / +1,933; we opened 357, +4.56; they opened 98, +5.59). Over `1NT`:
165 (+576 / +444). No own stopper: 567 of 620 (+2,784 plain / +2,489 PD).

| Bid | No stopper (bds, plain/PD, /bd) | Holds stopper (bds, plain/PD, /bd) |
|---|---|---|
| `2NT` | 414, +2,189 / +2,002 (+5.29) | 41, −14 / −69 (−0.34) |
| `1NT` | 153, +595 / +487 (+3.89) | 12, −19 / −43 (−1.58) |

| Combined HCP (bds, plain/bd) | 22-23 or fewer | 24-25 | 26-27 | 28 or more |
|---|---|---|---|---|
| `2NT` | 22 (+1.55) | 186 (+3.39) | 172 (+5.64) | 75 (+7.20) |
| `1NT` | 14 (−3.57) | 57 (+0.05) | 72 (+6.33) | 22 (+7.59) |

Largest auctions (boards, plain / PD): `(2♥) 2NT -` 46 (+247 / +235),
`(2♠) 2NT -` 34 (+192 / +175), `1♣ (1♥) 2♦ - 2NT -` 24 (+180 / +178),
`1♣ (1♠) 1NT -` 27 (+133 / +95), `1♦ (1♠) 2♣ - 2NT -` 17 (+117 / +110),
`1♦ (2♥) 2NT -` 20 (+110 / +103), `(2♦) 2NT -` 18 (+109 / +103).

**Why the ladder passes.** Its `3NT` game bid (weight 140) asks our points
plus partner's shown floor to reach 25 and `stopper_in_their_suits()`, which
looks only at our own hand; partner's notrump over their suit is the stopper.
Probed on `american_instinct()`: after `(2♥) 2NT -` (reads 16+, balanced),
`A93.82.KJ98.Q754` (10 HCP, two small hearts) passes; with `K2` it bids `3NT`.

**Authored (default off).** `decision.instinct.partner_notrump_stops: bool` on
`InstinctProfile`, default `false` (byte-identical), no web toggle, CLI
`bba-gen --ns-partner-notrump-stops`. On, `3NT` treats their suits as stopped
when partner's `1NT` or `2NT` is live, RHO passed, they bid a suit, and partner
reads no five-card suit (excluding unusual NT). Count unchanged: our points
plus partner's shown floor >= 25, or the accountant's estimate where that knob
prices it; doubled NT, the NT overcall, and hands with a stopper are untouched.
On: `(2♥) 2NT -` bids `3NT` with `A93.82.KJ98.Q754`, passes
`A93.82.J987.Q754` (7 HCP); `(2♥) 2NT (X)` passes; `1♦ (2♥) 2NT -` bids `3NT`
with opener's `A93.82.AKJ98.Q75` (14 HCP facing shown 11; passed off). Test:
`partner_notrump_stops_their_suit_for_the_game_raise`. Caveat: count rests on
partner's shown floor; floor-made natural NT reads 11 or 12 (`1♦ (2♥) 2NT`: 11;
`1♣ (1♥) 2♦ - 2NT`: 12), responder's `1NT` over an overcall reads 6, so it
fires less often than the trace over `1NT` (if A/B loses, the shown floor of a
floor-made NT is first suspect). Ship rule (§4 row 1; net never runs ladder
rules): ladder-arm A/B, `smoke-default` identity of `american()` as guard.

**The A/B.** `scripts/ab-partner-notrump-stops.sh`, queued 2026-12-08 as
`partner-notrump-stops`: ladder (`--our-floor american-instinct`) vs BBA,
1,638,400 boards/arm/cell (twice usual: ~1 board in 700), four vul cells, one
fresh seed, arms `base`/`trust`, in `ab-results/partner-notrump-stops`. No
prediction: the trace sees only boards the net chose to raise. Pre-registered
in header: `trust` winning plain 4/4 is proposed as default; a PD loss vs BBA
is recorded, not a veto; plain non-inferior without 4/4 stays off (recorded
wash); a plain loss in any cell stays off, worst boards traced.

**Measured (2026-12-09): `trust` wins plain 4/4 and PD 4/4; proposed as the
default.** Run pueue 31 (`partner-notrump-stops`,
`scripts/ab-partner-notrump-stops.sh`, snapshot `a35c2ba5`,
`SEED_BASE=1796757990343650051`) compared `base` and `trust` on the ladder
arm (`--our-floor american-instinct`) against BBA over 1,638,400 boards per
arm per vulnerability cell (none, ns, ew, both; we sit N/S, so ns and both
are vulnerable for us). Plain DD is the verdict scorer and PD (perfect
defense) is the guard, with delta = 0.002 IMPs/board. `trust` minus `base` in
IMPs/board (95% CI half-width):

| Arm | Cell | Plain (95% CI) | PD (95% CI) | Fired | Plain / PD verdict |
| --- | --- | --- | --- | --- | --- |
| `trust` | none | +0.0060 (0.0004) | +0.0053 (0.0004) | 2,869 | win / win |
| `trust` | ns | +0.0111 (0.0006) | +0.0094 (0.0007) | 3,308 | win / win |
| `trust` | ew | +0.0058 (0.0004) | +0.0054 (0.0004) | 2,821 | win / win |
| `trust` | both | +0.0111 (0.0006) | +0.0094 (0.0007) | 3,340 | win / win |

All eight are `win` (lower bound above 0); plain IMPs per fired board are
+3.45 (none), +5.48 (ns), +3.39 (ew), and +5.45 (both). Read-first check
passes on all 12,338 divergent boards (four cells pooled): every one parts at
our `3NT` over partner's live `1NT` or `2NT` after RHO's pass, where `base`
passes. Pooled over the four cells: +55,785 plain / +48,271 PD IMPs (+4.52 /
+3.91 per board).

Pooled `trust` minus `base` breakdowns on the 12,338 boards (count, plain /
PD IMPs per board): partner's bid `2NT` 8,875 (+4.90 / +4.37), `1NT` 3,463
(+3.56 / +2.74); who opened: we 8,198 (+4.52 / +3.92), they 4,140 (+4.52 /
+3.89), split as `2NT` we opened 5,656 (+4.93 / +4.43), `2NT` they opened
3,219 (+4.83 / +4.26), `1NT` we opened 2,542 (+3.61 / +2.79), `1NT` they
opened 921 (+3.44 / +2.60); our vulnerability: not vulnerable (none + ew)
5,690 (+3.42 / +3.08), vulnerable (ns + both) 6,648 (+5.47 / +4.63); our HCP:
under 8 221 (+2.61 / +1.53), 8-9 1,912 (+4.09 / +3.31), 10-11 1,965 (+5.14 /
+4.49), 12-13 2,824 (+3.94 / +3.23), 14-15 2,491 (+5.11 / +4.68), 16-17 1,600
(+4.11 / +3.53), 18-19 1,124 (+4.97 / +4.56), 20+ 201 (+6.31 / +6.08); no
band is negative.

True combined HCP over partner's `2NT`: under 22 3 boards, 22-23 416 (+2.03 /
+0.71), 24-25 3,648 (+3.44 / +2.64), 26-27 3,487 (+5.86 / +5.55), 28+ 1,321
(+7.27 / +7.19). True combined HCP over partner's `1NT`: under 22 6 (-6.33 /
-10.33), 22-23 467 (-0.98 / -2.92), 24-25 1,317 (+2.35 / +1.33), 26-27 1,252
(+5.47 / +5.08), 28+ 421 (+6.88 / +6.66); the 473 `1NT` boards under 24
combined are the only negative class, totaling -496 plain / -1,424 PD IMPs.
Partner's true HCP when his bid was `1NT`: under 6 18 (-2.67 / -4.44), 6-7
841 (+1.61 / +0.55), 8-9 1,142 (+4.39 / +3.85), 10-11 269 (+5.83 / +5.68),
12-13 692 (+3.13 / +2.15), 14-15 327 (+4.49 / +3.51), 16-17 114 (+6.36 /
+4.92), 18+ 60 (+1.62 / -0.17). The shown floor (from the reading) was not
recomputed for this read; the true-HCP tables above stand in for it. The
pre-registered suspect (the shown floor of a floor-made notrump overstating
the hand) shows only in the `1NT` under-24 class, and it is too small to turn
any cell.

Partner in fact stops every suit they bid (A, Kx, Qxx, or Jxxx) on 12,244
boards (+4.54 / +3.94) and does not on 94 (+2.15 / +0.89); our own hand holds
no such stopper on any of the 12,338 (by construction: with one, `base` bids
`3NT` too). Largest auctions (leading passes stripped): `(2♠) 2NT -` 949
(+4.94 / +4.51), `(2♥) 2NT -` 941 (+5.45 / +4.98), `(2♦) 2NT -` 822 (+5.07 /
+4.61), `1♣ (1♦) 2NT -` 618 (+4.28 / +3.54), `1♦ (1♠) 2NT -` 459 (+4.51 /
+3.96), and `(1♠) X - 1NT -` 265 (+1.66 / +0.98), the thinnest large auction.
Worst boards are the advance `1NT` of our takeout double raised to `3NT` when
the doubler had a suit contract (`(1♠) X - 1NT - 3NT` against a `base`
auction reaching `4♥` or `6♥`), 11 to 14 IMPs each; isolated, the class as a
whole is positive.

Status: default remains off. Under the pre-registered rule (first branch),
`trust` winning plain in all four cells proposes
`decision.instinct.partner_notrump_stops` (`--ns-partner-notrump-stops`) to
jdh8 as the default. The flip is jdh8's decision and owes
`scripts/smoke-identity.sh`, which is a real gate rather than a formality:
a sibling flip on 2026-12-09 (`three_level_fit`, pueue 32) showed the ladder
floors `american()` in some seats, so if the identity moves, the flip owes an `american()` A/B pair
first. Lead (authored 2026-12-11, "Five queued leads"): a true-count check
on the `1NT` raise (the under-24 combined class). Read 2026-12-11: refuted, a
shown count of 26 or 27 loses in every cell.

**Flipped (2026-12-10, jdh8).** Pueue 43 `smoke-partner-nt`
(`scripts/smoke-identity.sh`, 400,000 boards, seed 1, control e9c57310) is
IDENTICAL on `american()`, clearing jdh8's 2026-12-09 decision to flip
`decision.instinct.partner_notrump_stops` to on. The ladder's `3NT` game
raise now treats opponents' suits as stopped when partner's live natural
notrump bid was made over them. Ladder evidence is pueue 31
(`scripts/ab-partner-notrump-stops.sh`, a35c2ba5,
`SEED_BASE=1796757990343650051`, ladder vs BBA, 1,638,400 boards/arm/cell):
`trust` minus `base` won plain 4/4 (+0.0060 / +0.0111 / +0.0058 / +0.0111,
none / ns / ew / both) and PD 4/4 (+0.0053 / +0.0094 / +0.0054 / +0.0094)
across 12,338 boards. The CLI flag becomes `--ns-no-partner-notrump-stops`,
which turns it back off, and the runner's `base` arm is spelled with it.
