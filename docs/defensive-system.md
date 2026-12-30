# The defensive system: BWS 2017 Part VI as the coverage map

**Status:** Census run on 2026-12-30 at commit `0d967749`. Nothing is authored
yet; this document is a census and a plan. Over 130 probe hands covering the
69 rows of Bridge World Standard 2017 Part VI, the net arm bids the prescribed
call on 66, the ladder arm on 44, and neither on 59. jdh8 took the four
proposed defaults the same day (section 7).

## 1. Why, and what BWS is here

"Defensive" means auctions the opponents open. Defensive bidding is the less
charted half of the engine, and it is where the ladder trails.

At the 2026-12-27 anchor (`4f8f485a`, 409,600 boards), the net's paired worth
over the ladder is +56,554 plain IMPs, +0.138 a board. Auctions the opponents
open carry +31,181 of that (55%); auctions we open carry +25,373. By move,
"the net acts where the ladder passes" carries +40,703 (72%). The gap is
mostly missing actions, which makes it a coverage problem.

The net's divergences are the only oracle the campaign has, and that oracle
goes away at the flip ([ml-opt-out.md](ml-opt-out.md) §6, §7). A specification
still defines what should exist after the flip. It also identifies holes that
both arms share, which the oracle cannot see.

Bridge World Standard 2017 Part VI is public
(<https://bridgeworld.com/bridge-world-standard>), records polled expert
consensus for a 2/1 system, and was already censused once in
[bws-2017.md](bws-2017.md). It partitions the defensive space by seat: A
initial action (direct, reopening, their preempts, artificial openings, their
`1NT`, the sandwich seat), B after our double, C after our suit overcall, D
after our `1NT` overcall, E after we reopen, F their preempt, G after our
sandwich action, and H delayed entry.

Part VI specifies meanings and forcing status, with about a dozen numbers.
Thresholds come from BBA's decompiled ladder
([defensive-auctions-reference.md](defensive-auctions-reference.md) §2), the
valuation censuses, and A/Bs.

Part VI is the map, not the card. The rule carried over from
[bws-2017.md](bws-2017.md) §4 applies: each row is a knob, measured alone, and
a row that wins becomes the default. Rows already measured as losses stay off:
Woolsey over their `1NT` (the `bws` preset's largest plain cost), the transfer
defense, plain lebensohl advances, and the light flat takeout double
(`suppress_flat_4333_takeout` won its paired A/B).

The defensive system is not coupled to the constructive one (jdh8, 2026-11-26,
recorded in [strawberry.md](strawberry.md)): one defensive book serves
`american()`, `strawberry()`, and the `bws` preset.

## 2. Where the net's worth sits, by section

`scripts/floor-by-section.py` buckets each divergent board of the
net-versus-ladder A/B by the Part VI section that owns the first divergent
call, read off the shared prefix, from snapshot
`ab-results/anchor/2026-12-27-5e95bcf0/` (cells none and both).

| Part VI | Where the arms first part | Boards | Plain | PD | Share of plain | Plain where the ladder passes |
| --- | --- | --- | --- | --- | --- | --- |
| C | After our direct suit overcall | 17,528 | +8,823 | +5,224 | 15.6% | +7,739 |
| A | Our first action over a one-bid, sandwich seat | 7,065 | +3,890 | +6,811 | 6.9% | +1,743 |
| B | After our direct double of a one-bid | 3,709 | +3,740 | +4,576 | 6.6% | +1,899 |
| none | After our two-suiter (the cue or `2NT`) | 1,226 | +2,782 | +2,431 | 4.9% | +2,404 |
| F | Their preempt, after our double | 1,275 | +2,042 | +2,078 | 3.6% | +1,694 |
| F | Their preempt, after our bid | 2,395 | +1,520 | +725 | 2.7% | +1,524 |
| A | Our first action over a preempt, reopening | 1,609 | +1,001 | +2,003 | 1.8% | +849 |
| A | Their `1NT`, after our bid | 1,172 | +971 | +1,324 | 1.7% | +512 |
| A | Our first action over a preempt, direct | 1,799 | +872 | +828 | 1.5% | +786 |
| A, H | Our first action over a one-bid, delayed | 2,349 | +838 | +3,024 | 1.5% | +374 |
| G | After our sandwich suit overcall | 1,472 | +824 | +1,300 | 1.5% | +734 |
| A | Our first action over a one-bid, reopening | 2,111 | +738 | +2,085 | 1.3% | +277 |
| B, E | After our reopening double | 645 | +504 | +789 | 0.9% | +248 |
| A | Our first action over their `2♣`, direct | 498 | +484 | +378 | 0.9% | +329 |
| D | After our direct `1NT` overcall | 789 | +458 | −148 | 0.8% | +672 |
| A | Our first action over a preempt, sandwich seat | 554 | +454 | +386 | 0.8% | +289 |
| A | Our first action over their `1NT`, delayed | 297 | +327 | +772 | 0.6% | −17 |
| B, G | After our sandwich double | 212 | +282 | +615 | 0.5% | +50 |
| A | Our first action over a preempt, delayed | 130 | +264 | +316 | 0.5% | +47 |
| E | After our reopening suit overcall | 911 | +182 | −348 | 0.3% | +193 |
| A | Their `1NT`, after our double | 199 | +107 | −74 | 0.2% | +137 |
| A | Our first action over their `1NT`, sandwich seat | 912 | +54 | +844 | 0.1% | −90 |
| A | Our first action over their `1NT`, reopening | 484 | +25 | +1,290 | 0.0% | +61 |
| | Seven smaller buckets | 222 | −1 | +35 | 0.0% | +42 |
| | **They open, total** | 49,563 | +31,181 | +37,264 | 55.1% | +22,496 |
| | We open | 33,680 | +25,373 | +20,005 | 44.9% | +18,207 |

Readings from the table:

- The direct seat over a one-bid has no row: the book answers it on both arms,
  so the arms never part there.
- Advances of our direct suit overcall are the largest section at +8,823 plain
  on 17,528 boards, and +7,739 of that comes from boards where the ladder
  passes.
- "After our two-suiter" (Michaels or the unusual `2NT`) is the richest per
  board at +2,782 on 1,226 boards. Part VI says nothing about those
  continuations.
- The oracle prices only what the net does and the ladder does not. A row that
  neither arm plays is invisible here (section 4, third list).

## 3. The census

`scripts/bws-defense-census.tsv` holds one or more canonical hands per row:
the auction, the hand, and the call Part VI prescribes.
`scripts/bws-defense-census.sh` bids each hand on both arms with
`probe-decision` and prints the call and whether the book or the floor
answered. A debug build is enough, at about a second a probe, light enough to
run beside the queue. Re-run it after every authored lane and update the
table.

Row ids are ours: the BWS text letters only its sub-items, so paragraphs are
numbered in the text's order within each section. A probe is one hand, so a
miss can be a threshold rather than a missing agreement. Where both arms
missed on a marginal hand, a stronger twin was added (ids ending in `s`).
Treat a class as a lead until the lane is traced. Rows about forcing status or
about conventions the opponents must disclose are marked not probed.

| Class | Meaning |
| --- | --- |
| `SAME` | An authored node bids it on both arms. |
| `FLOOR` | No node; both floors bid it. |
| `NET` | No node; only the net bids it. Lost at the flip unless the ladder learns it. |
| `LADDER` | No node; only the ladder bids it. |
| `PARTIAL` | Played with a different threshold, or one branch is missing. |
| `KNOB` | An authored state says what BWS says; the default is elsewhere. |
| `DIFFERS` | Played with another meaning. |
| `HOLE` | Neither arm bids it. |

| Section | Probes | Both arms | Net only | Ladder only | Neither |
| --- | --- | --- | --- | --- | --- |
| A | 74 | 25 | 14 | 1 | 34 |
| B | 17 | 5 | 4 | 0 | 8 |
| C | 19 | 3 | 5 | 3 | 8 |
| D | 3 | 2 | 1 | 0 | 0 |
| E | 1 | 1 | 0 | 0 | 0 |
| F | 8 | 2 | 2 | 0 | 4 |
| G | 3 | 1 | 1 | 0 | 1 |
| H | 5 | 0 | 0 | 1 | 4 |
| Total | 130 | 39 | 27 | 5 | 59 |

In the census table below, the third column writes each probe as `id
wanted-call: net / ladder`, with a call in bold when it matches BWS.

| Row | BWS | Probe, wanted call: net / ladder | Class | pons today |
| --- | --- | --- | --- | --- |
| A1 | Constructive actions moderate; two-level overcalls sound | A1a 2♦: **2♦** / **2♦**; A1b P: **P** / **P** | SAME | Book: 5+ cards and 8+ points at the one level, 11+ points at the two level (9 by a passed hand). |
| A2 | Preemptive actions possibly light | A2a 2♠: **2♠** / **2♠**; A2b 3♣: P / P; A2c 3♦: **3♦** / **3♦** | PARTIAL | The weak jump to the two level and the double jump (`double_jump_overcall`) are book. The single jump to the three level, `(1♥) 3♣`, passes (O6). |
| A3 | `AQxxx xxx Qxxx x` is a minimum `1♠` over `(1♣)` | A3 1♠: **1♠** / **1♠** | SAME | |
| A4 | `Axxx Axxx Qxxx x` is a minimum double of `(1♣)` | A4 X: P / P | DIFFERS | The double wants 12 HCP. |
| A5 | No minimum equal-level conversion | not probed | SAME | Read from the rule, not probed: the double wants three cards in every unbid suit, or 18 HCP. |
| A6 | `AKQTx AKx Qxxx x` is too strong to overcall | A6 X: **X** / **X** | SAME | `strong_double_hcp = Some(18)`. |
| A7 | Overcall maximum 18 HCP 5332 | A7 1♠: X / X | PARTIAL | Ceiling 17 HCP; 18 doubles. |
| A8 | Direct `1NT` 15-18 | A8a 1NT: **1NT** / **1NT**; A8b 1NT: **1NT** / **1NT** | SAME | |
| A9 | Reopening `1NT` 10-14 (passed hand: 10 up), reopening `2NT` 18-19 | A9a 1NT: X / P; A9b 1NT: **1NT** / P; A9c 2NT: X / 1NT | HOLE | No node. The net bids `1NT` only as a passed hand; the ladder passes 11 and 12 and bids `1NT` on 18. |
| A10 | Cue = both majors over a minor, other major and a minor over a major; direct or reopening; passed hand too | A10a 2♦: **2♦** / **2♦**; A10b 2♠: **2♠** / **2♠**; A10c 2♦: **2♦** / 1♥; A10d 2♦: **2♦** / **2♦** | SAME, reopening NET | Book `michaels`, from 8 HCP (`two_suiter_hcp_floor`). The reopening seat has no node. |
| A11 | `2NT` = two lowest unbid suits; a passed hand's `1NT` is the same type, weaker | A11a 2NT: **2NT** / **2NT**; A11b 2NT: **2NT** / **2NT**; A11c 2NT: **2NT** / **2NT**; A11d 1NT: 2♣ / 2♣ | PARTIAL | `2NT` is book, 8-13 HCP (`unusual_notrump_range`). The passed-hand `1NT` is unauthored. |
| A12 | Jump cue: natural in their minor; a stopper ask in their major and in reopening seat | A12a 3♣: P / P; A12b 3♥: 2♦ / 2♦; A12c 3♥: X / X | HOLE | |
| A13 | Jump overcall: preemptive direct, intermediate (an opening and a strong six-card suit) reopening | A13 2♠: 1♠ / 1♠; A13s 2♠: 1♠ / 4♠ | HOLE | The direct half is A2. Reopening, both arms overcall `1♠` on 13; on 14 the ladder jumps to game. |
| A14a | Their preempt: double is takeout through `4♠` | A14a1 X: **X** / P; A14a1s X: **X** / **X**; A14a2 X: **X** / **X**; A14a3 X: **X** / **X** | FLOOR | No node above the weak two. Over `(3♦)` the net doubles on 14, the ladder from 15 (`three_level_double_floor`). |
| A14b | `4NT`: two-suiter over `4♠`, minors over `4♥`, natural over `4m` | A14b1 4NT: 5♣ / X; A14b2 4NT: X / X; A14b3 4NT: X / X | HOLE | |
| A14c | A strong jump is natural; `4m` over a weak `2M` = that minor and the other major | A14c1 3♠: X / X; A14c2 4♣: **4♣** / **4♣**; A14c3 4♦: **4♦** / **4♦** | PARTIAL | Leaping Michaels is book. The strong jump doubles instead. |
| A14d | Three-level cue asks for a stopper | A14d 3♥: X / X | HOLE | `weak_two_cue` (off) is Michaels, not the ask. |
| A14e | Four-level cue: majors over a minor, other major and a minor over a major | A14e1 4♣: **4♣** / X; A14e2 4♥: **4♥** / X | NET | |
| A14f | Lurker's new suit facing a reopening overcall of a preempt is non-forcing | not probed | not probed | |
| A15-A21, A23 | Flannery `2♥` and `2♦`, Multi `2♦`, a strong artificial `1♣`/`2♣`, Namyats, transfer and two-suited preempts, a limited natural two-bid | not probed | HOLE | No channel discloses an artificial opening: `TheirDisclosures` holds only their Landy and Multi overcalls of our `1NT`. |
| A22 | Their `1NT`: double = four-card major and longer minor, `2♣` majors, `2♦` one major, `2M` that major and a minor, `2NT` minors, three of a suit natural | A22a X: 2♦ / 2♦; A22b 2♣: 2♥ / 2♥; A22c 2♦: 2♠ / 2♠; A22d 2♠: 2♣ / 2♣; A22e 2NT: **2NT** / **2NT**; A22f 3♣: 2♣ / 2♣ | KNOB | `decision.reading.notrump_defense = Woolsey`; natural is the default on its measurement. The natural three-level overcall is authored under neither. |
| A24 | An undiscussed double of an artificial suit bid shows that suit | A24 X: **X** / P | NET | |
| A25 | Sandwich double after two suits = the unbid suits | A25 X: P / 2♦; A25s X: **X** / **X** | FLOOR | Both double on 14 HCP four-four; on 11 with four-five neither does. |
| A26 | Over `(1x) - (1y)`: `1NT`, opener's suit and two of responder's suit natural; `2NT` unbid suits; three of responder's suit a stopper ask | A26a1 1NT: **1NT** / **1NT**; A26a2 2♣: P / P; A26a3 2♥: P / P; A26b 2NT: 1♠ / 1♠; A26c 3♥: 2♦ / X | PARTIAL | `1NT` is natural on both floors. The natural bids of their suits, `2NT` and the ask are unplayed. |
| A27 | Over `(1x) - (1NT)`: double is takeout of opener's suit, the cue as in direct seat, `2NT` two lowest unbid | A27a X: **X** / P; A27b 2♥: **2♥** / 2♠; A27c 2NT: **2NT** / 2♣ | NET | |
| A28 | Over a two-over-one: cue of opener's suit or `2NT` is takeout; responder's suit is natural | A28a 2NT or 2♠ or X: **2NT** / 2♥; A28b 3♣: **3♣** / P | NET | |
| A29 | A strong jump shift is treated as a two-over-one | not probed | not probed | |
| A30 | Over a single raise: the cue as in direct seat; a jump overcall is preemptive | A30a1 3♦: 2♠ / 2♥; A30a2 3♥: 2♠ / 2♠; A30b 3♠: **3♠** / **3♠**; A30c X: 2♠ / **X** | PARTIAL | The jump is on both floors. The cue is unplayed. The takeout double is the ladder's only; the net bids a four-card `2♠`. |
| A31 | Preempt and raise, one-bid and jump raise: as over responder's call as an opening | A31a X: **X** / P; A31b X: P / P; A31bs X: **X** / **X** | FLOOR, thin | Both double `(1♥) - (3♥)` on 18 and pass 14. On 15 over `(3♦) - (4♦)` only the net doubles. |
| A32 | Double of an artificial raise: takeout if invitational, weak or a passed-hand device; lead-directing over a splinter or a game force | A32T X: P / P | HOLE, splinter NET | The splinter case is A24. |
| A33 | Weak two and a forcing `2NT`: as in direct seat | A33 X: P / P; A33s X: **X** / P | NET, thin | Both pass 14. On 18 the net doubles and the ladder passes. |
| A34 | Preempt and a new suit: double = the two unbid suits | A34 X: 3♠ / 3♠ | HOLE | |
| A35 | Double of an artificial positive to a strong artificial opening shows the suit | not probed | HOLE | As A15. |
| A36 | Double of Stayman over a strong `1NT` shows clubs | A36 X: **X** / **X** | SAME | `stayman_defense_enabled`, on since 2026-12-07. |
| A37 | Double of `2♣` over a weak `1NT` shows general strength | not probed | HOLE | Their notrump range is not disclosed. |
| A38 | Their transfer: double shows the suit doubled, the indicated suit is takeout | A38a X: **X** / P; A38b 2♥: P / P | KNOB | `transfer_defense_enabled` (off, a plain loss); its indicated-suit bid is Michaels, not takeout. |
| A39 | Lurker's delayed double after three suits: strength and length in opener's suit | A39 X: P / P | HOLE | |
| B1 | `1NT` advance 7-10 with a stopper | B1a 1NT: **1NT** / **1NT**; B1b 1NT: 2♦ / 2♦ | PARTIAL | Book: 8-10. |
| B2 | Cue advance: game interest, forcing until a suit is bid twice or game; advancer's `2NT` is forcing | B2a 2♥: **2♥** / **2♥**; B2b not P: P / P | PARTIAL | The cue is book (10+, one round). The doubler passes advancer's `2NT` on both floors. |
| B3 | Doubler's raise: four cards, an ace above a minimum; a queen above when the raise is competitive; a minimum when both are | B3a 2♠: **2♠** / P; B3b P: **P** / **P**; B3c 2♠: **2♠** / P; B3d 2♠: **2♠** / **2♠** | NET | The ladder raises only when both calls are competitive. |
| B4 | Doubler's strength-showing cue, also four-card support too strong to raise | B4a 2♣: 1NT / P; B4b 2♣ or 3♠ or 4♠: **4♠** / P | HOLE | The net rebids `1NT` on a 20-count with no stopper; the ladder passes 19 and 20. `defensive_seam_split` (off) authors the cue from 17. |
| B5 | Doubler's jump in notrump does not deny a fit | B5 1NT or 2NT: **1NT** / P | NET | The text gives no range; the net rebids `1NT` on 20, the ladder passes. |
| B6-B8 | After doubler's jump or new suit: advancer's bids are game-forcing, constructive, or deny a fifth card | not probed | not probed | |
| B9 | Over responder's redouble: a new-suit jump is preemptive; over a major `1NT` is for escape and a cue constructive | B9a 2♠: 1♠ / 1♠; B9b 1NT: P / 2♣ | HOLE | |
| B10 | Over responder's new suit: double is penalty; a cue of either suit is an artificial force | B10a X: P / P; B10b 1♠: X / P; B10c 2♣ or 2♥: X / P | DIFFERS | No node. The net's double shows the unbid suits; the ladder passes all three hands. |
| B11 | Over responder's raise: double is responsive | B11 X: **X** / **X** | SAME | |
| C1 | New suit natural and non-forcing (constructive over a two-level overcall); a new-suit jump is invitational | C1a 2♦: P / **2♦**; C1b P: **P** / **P**; C1c 3♦: 2♦ / 2♦; C1d 3♣: **3♣** / **3♣** | LADDER, jump HOLE | `advance_new_suit` on the ladder; the net passes 10 HCP and six diamonds. |
| C2 | Cue = strong raise, or a prelude to a forcing new suit; jump cue = mixed raise | C2a 2♥: **2♥** / 4♠; C2b 3♥: 2♠ / 2♠ | NET, mixed raise HOLE | On 12 with four trumps the ladder jumps to `4♠`. |
| C3 | Over responder's bid, a new-suit jump below game is a fit jump | C3 3♦: 2♠ / 2♠ | HOLE | |
| C4 | Single raise as of a major opening; jump raises preemptive | C4a 2♠: P / **2♠**; C4b 3♠: **3♠** / P | raise LADDER, jump raise NET | |
| C5 | `1NT` advance 8-11 with a stopper, `2NT` 12-13 | C5a 1NT: **1NT** / P; C5b 2NT: 1NT / P | NET, `2NT` HOLE | On the ladder `overcall_notrump_advance` lost plain 4/4 (2026-12-29), all of it in the overcaller's unauthored rebids. |
| C6 | An overcall then a lower suit shows only four cards there | not probed | not probed | |
| C7 | Over responder's new suit: double = the unbid suit and tolerance; a cue of responder's suit a strong raise; the unbid suit non-forcing | C7a X: P / P; C7c 2♠ or 2♣: **2♣** / 2♥; C7d 2♦: P / **2♦** | PARTIAL | The double is unplayed. The cue raise is the net's, the unbid suit the ladder's. |
| C8 | Over a `1NT` response: double = the unbid suits; a cue = strong raise | C8a X: P / P; C8b 2♥: **2♥** / 2♠ | cue NET, double HOLE | |
| C9 | Over responder's raise: double is not for penalty | C9 X: **X** / **X** | SAME | `responsive_overcall_enabled`, on since 2026-11-29. |
| C10 | `(1x) 1y (2x) 2y (3x)`: double is a game try when no suit is left below `3y` | C10 X: 3♠ / P | HOLE | |
| C11 | Over the negative double: redouble shows strength | C11 XX: P / P | HOLE | |
| D1 | After our `1NT` overcall, direct or reopening: as after a `1NT` opening | D1a 2♣: **2♣** / **2♣**; D1b 2♥: **2♥** / **2♥**; D1c 2♥: **2♥** / P | SAME, reopening NET | |
| E1 | Facing a reopening jump overcall: `2NT` and a new suit force one round | E1 not P: **3♠** / **4♠** | FLOOR | Moot while A13 is a hole. |
| E2 | After a reopening overcall and opener's new suit: the cue of opener's first suit is forcing | not probed | not probed | |
| F1 | Advancing the double of a weak two: lebensohl; a direct three-level suit shows moderate values | F1a 2NT: **2NT** / **2NT**; F1b 3♦: 3♣ / 3♣ | KNOB | `defense.advance_sohl_style`: `Transfer` is the default, `Plain` is BWS. |
| F2 | A direct `3NT` strongly suggests notrump; through `2NT` is tentative | F2 3NT: 2NT / 2NT | KNOB | The same knob; the default goes through `2NT`. |
| F3 | A direct cue asks for a major; no notrump from the doubler without a full stopper | F3 3♥: **3♥** / **3♥** | SAME | |
| F4 | `3♠` over `(2♥) X` is invitational with five; through `2NT` it is forcing | F4 3♠: 3♦ / 3♦ | KNOB | The same knob; the default transfers. |
| F5 | Advancing our `2NT` overcall of a weak two: transfers, with the transfer into their major as Stayman | F5a 3♥: **3♥** / P; F5b 3♦: P / P; F5c 3♥: **3♥** / P | NET, partial | No node. `weak_two_notrump_advances_enabled` (off) is a relay scheme, not transfers. Neither arm has the Stayman. |
| G1 | After our sandwich double: opener's suit is natural; the cue of responder's suit is forcing | G1a 2♣: 1NT / 1NT; G1b 1♠: **1♠** / **1♠** | PARTIAL | The simple advance is on both floors; the natural bid of opener's suit is not. |
| G2 | After our sandwich `1NT`: as after a `1NT` opening | G2 2♥: **2♥** / P | NET | |
| H1 | A lurker's two of opener's minor over a `1NT` response or rebid is natural | H1a 2♦: P / P; H1b 2♦: P / P | HOLE | |
| H2 | A lurker's double of a `1NT` response, a `1NT` rebid or opener's simple rebid is penalty | H2a X: P / P; H2b X: P / P; H2c P: 2♥ / **P** | HOLE | Neither arm doubles. Facing that double the net pulls it and the ladder passes. |

## 4. What the census found

The direct seat is authored and conforms.

- Book on both arms: overcalls, the `1NT` overcall, the strong double,
  Michaels, the unusual `2NT`, weak and double jumps, Leaping Michaels, the
  responsive double, the double of Stayman, and the first advance of a takeout
  double.
- The two direct-seat differences are thresholds: the takeout double wants 12
  HCP where BWS doubles a 10-count 4441 (A4), and the overcall stops at 17 HCP
  where BWS allows 18 (A7).

Past the first call and the few authored advances the floors decide, so these
net-only actions are lost at the flip unless the ladder learns them.

- The doubler's rebid (B3 to B5): after `(1♣) X - 1♠ -`, the ladder passes a
  15-count with four spades, a 19-count with four spades, and a balanced
  20-count. It bids its own new suit (`doubler_new_suit`) and little else.
- Advancing our overcall (C2, C4, C5): on 12 HCP with four trumps, the ladder
  jumps to `4♠` where the net cue-raises. It has no `1NT` advance and no
  preemptive jump raise.
- The sandwich seat over a `1NT` response and over a two-over-one (A27, A28):
  the takeout double, the cue, and `2NT` belong to the net alone.
- Reopening Michaels (A10), systems on after a reopening or sandwich `1NT`
  overcall (D1, G2), transfers facing our `2NT` overcall of a weak two (F5),
  and four-level cues of a preempt (A14e).
- Over `(3♦)`, the ladder's takeout double starts at 15 HCP
  (`three_level_double_floor`); the net doubles on 14.

These rows are holes on both arms, invisible to the oracle.

- The reopening `1NT` and `2NT`, and the intermediate reopening jump (A9,
  A13).
- Jump cues (A12), `4NT` over a four-level opening (A14b), and the stopper-ask
  cue of a weak two (A14d).
- Natural bids in their suits and `2NT` for the unbid suits in the sandwich
  seat (A26), and the cue over a raise (A30).
- The mixed raise, the fit jump, and the invitational jump (C1 to C3), plus
  the double showing the unbid suit over responder's new suit, the game-try
  double, and the strength redouble (C7, C10, C11).
- Penalty doubles of responder's new suit and by a lurker (B10, H2), and the
  lurker's natural two of opener's minor (H1).
- Every artificial opening (A15 to A21).

Three net behaviors should not be copied into a deterministic replacement: its
double of `(1♣) X (1♥)` shows the unbid suits where BWS plays penalty (B10);
it pulls a lurker's penalty double (H2c); and it rebids `1NT` on a 20-count
with no stopper after `(1♣) X - 1♠ -` (B4a).

On forcing status, after `(1♥) X - 2♥ - 2♠ - 2NT -` the doubler passes on both
arms, where BWS plays the cue as forcing until a suit is agreed (B2).

## 5. The plan: lanes in order

Lane 1 is first because its package already exists. Lanes 2 to 5 follow the
oracle's worth. Lanes 6 to 9 are ones the oracle cannot rank. Each lane is one
package containing both sides' continuations and the interfered tails, per the
iron rule in [measurement.md](measurement.md).

| Lane | Rows | Oracle plain / PD | State today | First step |
| --- | --- | --- | --- | --- |
| 1. After our double | B2 to B10 | +3,740 / +4,576 (3,709 boards); +757 / +1,501 after reopening, sandwich, or delayed double | `doubler-rebid` authored behind `defense.defensive_seam_split`, off; advancer's answer to the cue added 2026-12-30 | Four-arm A/B `seam-split` queued 2026-12-30, read owed; then the tails |
| 2. Advancing our suit overcall | C1 to C11 | +8,823 / +5,224 (17,528 boards) | Three earlier attempts lost; traced 2026-12-30, no package left | Worklist classes, one A/B each |
| 3. Their preempts | A14, A33, A34, F1 to F5 | +5,889 plain (5 buckets) | Floor thresholds and holes; the doubled Sohl puppet authored 2026-12-30 behind `defense.advance_sohl_doubled`, off | Four-arm A/B `advance-sohl-doubled` queued 2026-12-30, read owed; then four-level cues, advances of `2NT` overcall |
| 4. The sandwich seat | A25 to A34, G1, G2 | +3,890 / +6,811 (7,065 first actions); +824 / +1,300 after sandwich overcall | Net only over `(1x) - (1NT)` and two-over-one; A26, A30 holes | Takeout double, cue, and `2NT` over `(1x) - (1NT)` and two-over-one |
| 5. After our two-suiter | Outside Part VI | +2,782 / +2,431 (1,226 boards) | Book authors only the first advance | Trace first |
| 6. The reopening seat | A9, A10, A13, D1, E1, E2 | +738 / +2,085 (first actions; underpriced) | A9, A13 holes on both arms; the 2026-09-27 gate ran on the net arm only | Start from BBA's ladder bands |
| 7. Delayed entry and penalty doubles | H1, H2, B10, A39 | +838 / +3,024 (delayed first actions) | Holes on both arms | One knob per row, measured alone |
| 8. Thresholds | A4, A7, B1 | None: the book answers on both arms | Book thresholds | One knob and one A/B each |
| 9. Artificial openings | A15 to A21, A23, A35, A37 | None against BBA or BEN | Holes on both arms | Book-lab work against Strawberry |

**Lane 1 (After our double).** The `doubler-rebid` package already authors
twelve nodes (`1NT` 19 to 21, new suit from 15, raise on four cards from 15,
the cue from 17) behind `defense.defensive_seam_split`, off. On 2026-08-13 it
was a wash on the net arm against BBA and BEN (plain +0.0011 ±0.0014 none,
+0.0011 ±0.0018 both against BBA;
[takeout-double-layers.md](takeout-double-layers.md)), which is what a net
that already bids this way predicts. No ladder-arm run is recorded.

The package was not complete on the ladder (probed 2026-12-30 before
queueing). With the knob on, the ladder's advancer passed the doubler's cue:
`(1♣) X - 1♠ - 2♣ -` was passed out in their suit on 1 HCP and on 6. When they
doubled the cue, advancer and then the doubler sat for it. The net answered
`2♠` in both places. Advancer's answer is now part of the package, with and
without their double: the cheapest rebid of advancer's suit is negative, as in
BWS (B4), and a jump shows five cards and 6 HCP (5 after a two-level advance;
no jump to four of a minor). After the negative the ladder's doubler passes a
20-count and bids `3NT` on 23; after the jump it bids game. The August numbers
are therefore not this package's.

The four-arm A/B `seam-split` (`scripts/ab-seam-split.sh`, 819,200 boards a
cell, four cells, both pairs on one seed) was queued on 2026-12-30 with its
rule pre-registered in the runner; the read is owed. Then author the tails:
the forcing `2NT`, the redouble, and responder's new suit.

**Lane 2 (Advancing our suit overcall).** This is the largest section. Three
earlier attempts lost, and the losses show what was missing. On 2026-12-29,
`overcall_notrump_advance` lost plain in all four cells, all of it where the
auction stopped in `2NT` or three of the overcaller's suit (18,003 boards,
−22,658 plain), so the overcaller's rebids are the missing half.
`free_advance` lost on 2026-12-13, and the Rubens transfers lost on
2026-07-31. First step: author one package with the overcaller's side,
covering the cue raise and its answer, `1NT` and `2NT` with the overcaller's
rebids, and the preemptive jump raise. Then add the mixed raise and the
contested rows C7 to C11.

**Traced 2026-12-30: the cue raise is not where the worth is.** An ad hoc
script split the section's 17,528 divergent boards (+8,823 / +5,224) at anchor
snapshot `ab-results/anchor/2026-12-27-5e95bcf0/` by the overcall's level, by
who is at turn at the first divergent call, and by the pair of calls; this is a
trace, not a measurement. The net bids their suit at advancer's first turn (the
cue raise) on 721 boards for +32 / -528 in total. On 628 of those boards the
ladder raises partner's suit directly instead, and there the ladder is ahead
(-73 / -517 for the net). Authoring the cue raise as a book package, the lane's
planned first step, is withdrawn before any code was written. The worth sits
instead across these splits (boards, plain / PD): advancer's first turn over a
one-level overcall (6,577, +2,468 / +3,189), advancer's first turn over a
two-level overcall (3,101, +2,030 / -349), advancer's second turn after a
one-level overcall (971, +1,204 / +619), advancer's first turn over a jump
overcall (1,257, +738 / +1,352), the overcaller's second turn after a one-level
overcall (2,885, +551 / -228), and advancer's second turn after a two-level
overcall (562, +518 / -217).

No single pair of calls is worth more than about +650 plain IMPs (+0.0016
IMPs/board on 409,600 boards). The largest are advancer's second-turn bid of
three of partner's suit where the ladder passes (573 boards, +645 / +8; already
priced by `three_level_fit`, which sits in the flip ledger), a new suit over a
two-level overcall where the ladder passes (548 boards, +520 / -425), and one
where the ladder is ahead: `(1x) 1y (X)` with the net bidding `1NT` and the
ladder raising (460 boards, -752 / -968). Most of the rest is a weak hand with
four trumps raising over RHO's action, which obstructs BBA; those raises were
already measured as their own knobs: `two_level_fit` (short of its rule, off),
`overcall_raise_over_cue` (a plain loss, off), and `overcall_raise_over_raise`
(on). The lane has no package left to author. What remains is the residue of
knobs already read, in classes of about +0.001 IMPs/board each, and it is
worked the way the worklists in `docs/ml-opt-out/worklists.md` work it, one
class and one A/B at a time.

**Lane 3 (Their preempts).** The +5,889 plain figure sums five buckets: after
our double (+2,042), after our bid (+1,520), our first action reopening
(+1,001), direct (+872), and sandwich (+454). First steps: the ladder's
three-level double at 14, the four-level cues, and the advances of our `2NT`
overcall.

The first of those steps is already priced by the 2026-12-09 run of
`scripts/ab-three-level-double-floor.sh`
(`docs/ml-opt-out/three-level-doubles.md`), where a takeout double of their
three-level bid on 14 to 15 HCP wins plain only with a singleton or a void in
their suit and loses with a doubleton or longer, so a blanket floor of 14 in
place of the shipped 15 is not a candidate. What remains of that step is a
shortness-dependent floor, which the same table puts at roughly +0.0005
IMPs/board (an estimate: the 14-count's share of the singleton band is
assumed), too small for one seed to read.

**The doubled puppet (authored 2026-12-30, read owed).** The Sohl advance of
our takeout double of a weak two (`advance_sohl_style`, shipped) is registered
on the clean auction only, so when they double the `3♣` puppet in `(2♦) X - 2NT
- 3♣ (X)`, the floor answers. The ladder's advancer passes there on
`JT8763.T42.843.5`, and its doubler sits when that pass comes back; the
ladder's `doubled_artificial_runout` rule names this case as its ceiling, a
doubled relay that shows no suit. On the same anchor snapshot, the net runs
where the ladder passes on 30 of 409,600 boards (+402 / +402): 10 at advancer's
turn (+129 / +129) and 20 at the doubler's turn (+273 / +273), though the net's
advancer is nearly indifferent on that hand (`3♠` 7.712 against pass 7.698).
New knob `defense.advance_sohl_doubled`, default off, keeps the relay completed
over their double of `2NT`, keeps advancer's rebid table in force over their
double of `3♣` (with a forced relay also bidding `3♦` on four diamonds with
fewer than four clubs), and has the doubler sit for advancer's pass unless it
holds a six-card suit beside at most one club. The same rows cover the
Gladiator `(1M) 1NT (2Y)` advance, which shares the tables; all added calls are
natural, so there is no new alert.

`scripts/ab-advance-sohl-doubled.sh` runs four arms on one seed (the ladder
pair and the `american()` pair), 1,638,400 boards a cell across four cells
against BBA, with the rule pre-registered in the runner. It was queued
2026-12-30 behind the seam-split run, and the read is owed; its recorded
prediction is about 0.007% of boards firing on the ladder for about +0.001
IMPs/board. Two leads from the same sub-bucket were traced and not authored:
after `(2x) X (3x)` the net bids a five-card suit freely where the ladder
passes on 44 boards (+221 plain), and after `(2x) X - 2NT - 3♣ (3x) - -` the
ladder's doubler doubles again where the net passes on 61 boards (+73 / +391).
The first lead is narrow: at that anchor the ladder already bids a suit on 141
of the 188 boards where advancer holds a five-card suit and 6 HCP (8 HCP when
the suit must be bid at the four level) after `(2x) X (3x)`, and passes on 40.

**Lane 6 (The reopening seat).** Because A9 and A13 are holes on both arms,
the oracle underprices the lane. An earlier gate on the net arm (2026-09-27,
[defensive-auctions-reference.md](defensive-auctions-reference.md) §7) found
the balancing loss plain-only and PD-positive; that gate was never run on the
ladder. BBA's ladder gives starting numbers (reopening `1NT` 12 to 15 there,
10 to 14 in BWS).

**Lane 8 (Thresholds).** Each row is one knob and one A/B. The 10-count double
is untested for 4441; its 4333 form was refused.

**Lane 9 (Artificial openings).** These rows have no value against BBA or BEN,
which open none of them. They matter when the house defense faces Strawberry's
Multi, Polish `1♣`, and Muiderberg. That requires a disclosure channel for
openings and a pons-versus-pons run: book-lab work
([book-lab.md](book-lab.md)).

## 6. How a row is authored and measured

**Form.** A natural judgement call (a raise, a new suit, a pass-or-double
threshold) is a ladder knob under `decision.instinct.*`. The net arm never
runs it, so it owes one ladder pair and the smoke identity. An artificial call
(a cue raise, a jump cue, `2NT` for suits, a transfer, a stopper ask) is
authored as book rows behind an `Agreements` knob, with its alert and its
reading. Both arms run it, so it owes four arms on one seed
([ml-opt-out.md](ml-opt-out.md) §4). A win on both pairs ships default-on; a
ladder win with an `american()` loss ships off with a row in the flip ledger.
After the flip, the ladder's defensive rules can be lifted into rows on
byte-identity.

**What double-dummy cannot price.** Preemptive and mixed raises (A30, C2, C4),
lead-directing doubles (A24, A32, A36, A38), and a stopper ask unless declarer
actually moves cannot be priced by double-dummy. Author those rows as knobs
and leave them opt-in until a single-dummy read, per
[measurement.md](measurement.md).

**Numbers.** Start from BBA's decompiled bands, then sweep.

**After each lane.** Re-run `scripts/bws-defense-census.sh`, move the row's
class, and re-run `scripts/floor-by-section.py` at the next anchor.

## 7. Decisions

jdh8 accepted all four proposed defaults on 2026-12-30 ("yes to all four").
None is owed; each stays reversible.

1. Role. **Part VI is the coverage map and each row is a knob**, not a card to
   conform to.
2. Form. **Natural calls stay ladder knobs until the flip; artificial calls go
   in as book rows now** (section 6).
3. Artificial openings. **Out of scope for the first key result; a book-lab
   item** when the house defense is to test Strawberry.
4. First lane. **Queue lane 1's four-arm run of the existing
   `defensive_seam_split` package, then author lane 2.** The alternative is to
   start with lane 2, the larger one, which needs authoring first.
