# The floor junk-action rail series

**Status: closed 2026-09-26** (stop criterion 1 — the census is dry). Five
rails shipped default-on — 3NT-pull, 2NT-double, unusual-4NT, game-pull,
2NT-bid — and three attempts stay opt-in (`new_suit_veto`,
`their_2nt_unusual_veto` a wash, `silent_cue_veto` a loss). At the R6
re-anchor (`7e0bc648`, four of the five in) the defensive + competitive floor
pool had fallen from −0.068 to −0.018 PD/board and no single "we act / BBA
passes" lane reached 0.5k PD; R7 was the last family over the bar. What
remains is a long tail for the retrain, not a rail (see *When to stop*,
criteria 1 and 5). Companion ranking of the other campaign candidates:
[next-steps.md](next-steps.md). **Reopened 2026-10-19 (jdh8) for one family
only**, R8 in the task queue (the 1NT-invite rail, A/B owed); the closure
stands for everything else.

## What the series is

The 2026-09-25 priced decompose of the **shipping arm** (`american()`, v6
learned floor, snapshot `ab-results/anchor/2026-09-20-c3bb94a7/`) overturned
the old reading of the defensive-floor buckets: the floor's fault is junk
**action**, not silence. With our side silent and theirs having bid twice,
"we `X` / BBA passes" is −11.6k plain / −15.2k PD IMPs over 4,081 boards and
"we bid / BBA passes" −6.7k / −12.5k over 5,513 (worst rows all 4–9 HCP),
while every "we pass / BBA acts" slice is **PD-positive**. Pool at the census:
≈ −0.045 plain / −0.068 PD per board across
`Defensive / floor / round-1+2` and `Competitive / floor / round-2`.

A **rail** is a deterministic veto on the learned floor's candidate menu:

- One `InstinctProfile` field (bool, doc comment carries the ship numbers),
  a structural gate function in [instinct.rs](../src/bidding/instinct.rs)
  (`their_2nt_gate`, `their_contract_gate`), and a mask in the
  [neural_floor.rs](../src/bidding/neural_floor.rs) rail ladder. The net
  keeps the judgement middle; the rail only removes calls. `Pass` always
  survives (the finite-catch-all invariant).
- Rails constrain the **learned floor only**. `instinct()` never sees them,
  so the anchor's decompose series stays comparable (bba-gap rule 7: rail
  work is visible on the shipping arm and the paired diff, never the
  instinct arm).
- **Parametric or nothing**: a gate is context predicates (their last bid
  class, our side silent, a suit-length condition) — never an exact auction.
  A candidate that needs an exact sequence is retrain fodder, not a rail
  (see *When to stop*).

Why the net can't learn this itself: `features_v6` has no alert column and
sets the we-bid-this-strain bit for artificial calls too, so a conventional
call and a natural one are the same input. The rail is the output-side patch;
the input-side fix is a retrain
([new-suit-veto.md](ai-bidder/new-suit-veto.md) has the full argument).

## How to find tasks — the priced census

1. **Snapshot.** Use the latest anchor (`ab-results/anchor/<date>-<sha>/`);
   if stale, re-anchor per the [bba-gap runbook](bba-gap-campaign.md#runbook).
2. **Decompose the shipping arm**: `bba-decompose --our-floor american` over
   both vulnerability dirs. Replay must read **100.00% / 0 mismatches** or
   the buckets are invalid (bba-gap rule 1).
3. **Slice `boards.jsonl`.** Rows carry `provenance`, `phase`, `family`,
   `our_call`, `their_call`, `points` (HCP), `swing_plain`, `swing_pd`,
   `hand`, and the `(seed, board)` join key back to the shard dumps (for the
   auction and the our-side-silent test). Filter `provenance == "floor"`,
   keep rows where **we act and the reference passes**, group by auction
   prefix × our call class, sum both swings, rank by **PD** (the honest
   scorer for junk action — the losses are doubling-shaped).
   Scratch scripts in the scratchpad are fine; the verdict rows land here,
   the scripts don't.
4. **Qualify a row** before it becomes a task:
   - the reference passes on (essentially) every board in the slice;
   - the hands share a structural signature (a low HCP band, a short suit)
     expressible as a parametric gate;
   - total ≥ ~0.5k PD IMPs over the 409.6k-board census — below that even
     the isolated 204.8k/vul A/B is resolving noise.
5. **Re-census after every ship.** Shipped rails mask rows (the 3NT-pull
   rail hid most of the `1♣ - 1♠ - 2NT - 3NT` bucket before the 4NT arm was
   priced separately); a pre-ship table over-states what remains.

## Task queue

Priced at `c3bb94a7`, in order:

| # | slice | boards | plain | PD | state |
| --- | --- | ---: | ---: | ---: | --- |
| R4 | fourth-round junk bid after `1NT - 2♣ …` | 113 | −0.6k | −1.1k | **done 2026-09-26** — traced below; the game-pull rail shipped |
| R4b | `4NT` over their `2NT` (mostly `1♠ - 2NT`, `2M - 2NT`) without two five-card suits | 123 | −0.45k | −0.50k | **wash 2026-09-26** — `their_2nt_unusual_veto` stays off; ledger below |
| R5 | junk `2♠` cue over `1♠ - 2♦` | 446 | −0.4k | −0.7k | **loss 2026-09-26** — generalised to `silent_cue_veto`, stays off; ledger below |
| R6 | re-run the census (post-R4/R5, or immediately if either refutes) | — | — | — | **done 2026-09-26** at `7e0bc648` — see below |
| R7 | our silent side **bids** over their `2NT` opening on ≤7 HCP | 201 | −0.98k | −1.25k | **shipped 2026-09-26** — `their_2nt_bid_veto`; ledger below |
| R8 | our silent side **doubles or bids** once their `1NT` auction reaches an invitation (responder's `2NT`, or responder's three-level true major raise) | 366¹ | −0.75k¹ (`none` only) | −0.61k¹ (`none` only) | **shipped 2026-10-20, both halves** (reopened 2026-10-19, jdh8, for this one family): `scripts/ab-nt-invite-rail.sh`, 196,608 accepted boards per cell, both rails vs neither plain +0.0151 to +0.0182, PD +0.0138 to +0.0166 per accepted board (`win \| win` every cell, ≈ +0.004 per random deal); the bid veto wins on top of the double veto (paired `dxb − dx`). Under the honest reading (`--declare-their-european-minors`, `bba-gen`'s default since the same day) it fires on only 1–17 boards per cell: mostly a misread compensator. CHANGELOG 2026-10-20 |
| R9 | **the Law raise** (not a veto: demotes `Pass`): they opened, we have only passed, partner bid one suit read as 5+, we hold 4+ of it, the floor passes where the reference raises | 572 | −0.97k | −0.50k | **shipped 2026-11-14, default `Some(0)`** — `advance_law_raise` (`Option<u8>` slack), `scripts/ab-law-raise.sh` vs BBA, 204,800 boards per cell, IMPs/board vs the rail off, plain \| PD, cells none / ns / ew / both. Slack 0 (raise may reach the Law level; fires on 0.43–0.55%): +0.0049 \| +0.0007, +0.0021 \| **−0.0039**, +0.0073 \| +0.0020, +0.0042 \| **−0.0037**: plain `win` 4/4, PD `loss` when we are vulnerable, recorded and not a veto (BBA's real doubles are already in plain). Slack 1 (0.11–0.18%): +0.0014 \| +0.0008, +0.0008 \| −0.0002, +0.0022 \| +0.0011, +0.0015 \| +0.0002: `win` 3/4, non-inferior at ns, no PD loss. Slack 0 beats slack 1 on plain in none, ew and both (non-inferior at ns), so a vulnerability-dependent slack is not worth a knob. Single-dummy plain wins 8/8; SD-PD never loses (slack 0 inconclusive at ns and both). Isolation gate passed 8/8. Worst boards traced 2026-11-15 (the R9 trace below): the trigger is exact and overcaller's continuation is not a leak. **BEN confirmed 2026-11-16** vs BEN Tier F (`scripts/ab-ben-law-raise.sh`, 102,400 boards per cell, seed 1794687180328296716), plain \| PD: none +0.0038 ±0.0022 \| −0.0004, ns +0.0008 ±0.0024 \| **−0.0050**, ew +0.0072 ±0.0029 \| +0.0008, both +0.0043 ±0.0031 \| **−0.0038**: plain `win` 3/4, non-inferior at ns, the same PD loss when we are vulnerable (recorded; BEN's real doubles are in plain). SD plain wins 3/4, non-inferior at ns; SD-PD a loss at ns only. Isolation gate passed 4/4. Census in [ben-gap-campaign.md](ben-gap-campaign.md) § `f43436de` |

¹ Not from the anchor census: the clean `--isolate-defense natural` forensic
at `f8286a5a` (`none`, `--filter-1nt --wide-1nt`, step 2 of the 1NT-defense
plan), BBA passing at every prefix. **Units.** The plain/PD cells are the
table's — k IMPs, but over the census's `none` half only (204.8k random
deals; the other rows sum `none` + `both`, 409.6k); `both` has no clean
pricing. They convert −0.0144 plain / −0.0117 PD per accepted board
(density 0.2536 accepted per random deal; ≈ −3.7 / −3.0 per 1,000 random
deals). **Those are all-fired figures from the un-narrowed gate** (a
three-level bid in any strain their side had bid): 470 boards. The gate as
built reads only responder's `2NT` or true major raise; it keeps the four
priced nodes below, **366 boards**, and the ≈ 100 dropped boards (responder's
own suit again, Stayman follow-ups, opener's calls) net ≈ 0 (+5 IMPs), so
the kept leak is about the same figure. Nodes, per fired board plain/PD: `(1NT) - (2NT)` suit bid 160 bd
−2.00/−2.92; `(1NT) - (2NT) - -` `X` 78 bd −6.85/−1.37;
`(1NT) - (2♣) - (2♥) - (2NT) - -` `3♣` 76 bd −8.57/−9.97;
`(1NT) - (2♣) - (2♥) - (3♥)` `X` 52 bd −10.4/−6.5. Pass was the best
surviving call on 56/56 sampled fired boards. The gate is parametric (their
`1NT` first, our side only passed, their last bid an invitation class), so it
also takes the R4 trace's `2♥ - 2NT` `3♣` lane that stop criterion 3 had left
to the retrain as one exact sequence. The bid veto spares six-card suits (the
R5 lesson: a gate that reads no length re-spends the masked mass). Part of
the cost is a misread: `bba-gen` reads EPBot's natural `(1NT) - (2NT)`
invitation as our Puppet diamond transfer, so the runner also carries a
harness reading arm (`--declare-their-european-minors`), whose win would go to
jdh8 as a protocol change, not ship.

**R4 trace (2026-09-26).** The pool (silent side acts after their
`1NT - 2♣`, BBA passes) splits three ways at `c3bb94a7`:

- `2♥ - 3NT` then our `4♥` (29 bd, −407 PD) — already masked by the shipped
  3NT-pull rail; the snapshot predates it.
- Smolen `2♦ - 3♠ - 4♥` then our `4♠` on junk (54 bd, −702 PD) — generalised
  to *our silent side pulls their game (`4♥`/`4♠`/`5♣`/`5♦`) into a suit of
  four cards or fewer*: 48 bd, −197 plain / −577 PD over every game, BBA
  passing 48 of 50; five-card pulls are a wash, six-card ones a gain.
  Shipped as `their_game_pull_veto` (ledger below), sharing the renamed
  `their_contract_gate`; `scripts/ab-game-pull-veto.sh`. Its worst A/B
  boards are their *artificial* `5♣`/`5♦` (a keycard reply, a cue) where our
  masked junk sacrifice had happened to stop their slam — the rail reads the
  level, not the meaning, and wins anyway. The meaning-reading variant,
  `their_game_pull_alert_exempt`, is inert (1 board in 204.8k, lost) and its
  code is dropped — ledger below. A "code" there was alerted *and* promising
  fewer than three cards in its strain, because `completion_alerts` alerts
  the Smolen landing too; over their Jacoby keycard
  `1♠ - 2NT - 4♠ - 4NT - 5♣` the net sacrificed `5♦` on three diamonds and
  went for 1100 where the rail's `X` led to their `6♠`.
- `2♥ - 2NT` then our `3♣` (38 bd, −410 PD) — one exact sequence, so it
  stays with the retrain (stop criterion 3).

Over their `4NT` the v6 floor acts on 8 boards (−79 PD) — below the bar at
this snapshot; the v8 suspect's worst boards are a different net.

**R5 trace (2026-09-26).** The row is a silent side (their `1♠ - 2♦` 2/1,
we passed) cueing `2♠` on 0–8 HCP: 287 boards, −0.30k plain / −0.46k PD at
`c3bb94a7` — under the bar alone. It is one lane of a family: *our side has
only passed, both opponents have bid, we bid a suit they bid at the 2- or
3-level on 8 HCP or fewer* — 1,376 floor boards, −1,343 plain / −2,391 PD
with BBA passing (`1♠ - 2♦`, `1♠ - 2♣`, `1♥ - 1♠ - 2♥`, `1NT - 2♠ - 3♣`,
Stayman). The HCP cut is where the cue stops being junk: on 8 or fewer BBA
matched our cue on 33 boards and differed on 2,471; above it, 302 against
447. Authored as `silent_cue_veto`, `silent_cue_gate`,
`scripts/ab-silent-cue-veto.sh` — **a loss**: plain DD −0.0037 ± 0.0021 /
−0.0009, PD −0.0011 / +0.0028 ± 0.0028, single-dummy plain −0.0050 ± 0.0022
at none. Two causes on the worst boards: the net re-spends the masked mass
on other junk (`3NT` over their auction, doubled), and a "cue" of
responder's suit is often natural (`1♦ - 1♠ - 2♥` `2♠` on five spades) —
the gate reads HCP but no length. This is the broad-gate failure again
(cf. `new_suit_veto`): 0.37% firing is 10× every shipped rail.

**R6 census (2026-09-26, anchor `7e0bc648`).** Replay 100.00% / 0 on all
four arms. The defensive + competitive floor pool is 58,213 divergent boards,
−38.7k plain / **−7.4k PD** (−0.018 PD/board, from −0.068 at `c3bb94a7`):
junk action still costs (def "we bid / BBA passes" −12.1k PD over 9,533,
"we X / BBA passes" −4.1k; comp −2.7k / −2.2k), but the silence slices now
offset most of it (def "we pass / BBA bids" +10.5k PD, "we pass / BBA
doubles" +3.1k). The action loss is a long tail: **no single lane reaches
0.5k PD**. The top lane is R5's own `1♠ 2♦` `2♠` (287 bd, −461), already
measured as a loss in its generalised form; the next are all −0.43k or
less. One family of lanes clears the raised ~1k bar with a narrow trigger —
R7: over their `2NT` opening (`2NT 3♣ 3♦` `3♥`, `2NT 3NT` `4♣`,
`2NT 3♣ 3♥` `4♣`, …), our silent side bids on ≤7 HCP: 201 boards,
−976 plain / −1,250 PD, BBA passing 201 of the 213 boards where we act on
≤7 HCP. With 8+ HCP it is 50 boards, −194 PD — below the bar, outside the
row. Stop criterion 2 said: re-census, and stop if nothing new ranks. R7 is
new, so the series has one more candidate; after it, the census is dry
(criterion 1).

Done (ledger; full cells in each `InstinctProfile` doc comment and the
CHANGELOG):

| rail | knob | shipped | plain | PD | fired | seed |
| --- | --- | --- | --- | --- | ---: | --- |
| 3NT suit-pull veto | `their_3nt_pull_veto` | 2026-09-25 | +0.0081/+0.0102 | +0.0152/+0.0175 | 0.12–0.13% | 1790283934 |
| 2NT-double veto | `their_2nt_double_veto` | 2026-09-25 `bf7d7cce` | +0.0143/+0.0177 | +0.0159/+0.0199 | 0.35% | 1790318091 |
| unusual-4NT veto | `their_3nt_unusual_veto` | 2026-09-25 `56ecccdd` | +0.0035/+0.0045 | +0.0041/+0.0053 | 0.03–0.04% | 1790324543 |
| game-pull veto (R4) | `their_game_pull_veto` | 2026-09-26 | +0.0016/+0.0031 | +0.0026/+0.0048 | 0.03–0.05% | 1790405692 |
| 2NT-bid veto (R7) | `their_2nt_bid_veto` | 2026-09-26 | +0.0010/+0.0011 | +0.0020/+0.0021 | 0.05% | 1790409954 |
| 2NT short-bid veto (R9 trace) | `their_2nt_short_bid_veto` | 2026-11-15, on naturalness behind a non-inferiority proof: none / ns / ew / both, non-inferior 4/4 on both scorers, `win` at ew | +0.0001 / −0.0000 / +0.0003 / −0.0000 | +0.0001 / −0.0000 / +0.0003 / −0.0000 | 4–8 bd | 1794675113521988853 |
| *(inert)* game-pull code exemption | `their_game_pull_alert_exempt` (dropped, `83989dd4`) | **off** 2026-09-26 | −0.0001/−0.0001 | −0.0001/−0.0001 | 1 bd | 1790419919 |
| *(wash)* unusual-4NT over `2NT` (R4b) | `their_2nt_unusual_veto` | **off** 2026-09-26 | +0.0003/+0.0000 | +0.0003/+0.0000 | 0.02% | 1790406670 |
| *(loss)* silent cue (R5) | `silent_cue_veto` | **off** 2026-09-26 | −0.0037/−0.0009 | −0.0011/+0.0028 | 0.36–0.38% | 1790407171 |

The shipping cells above are none/both. **Four-cell check, 2026-10-16** (fresh
seeds, 409,728 boards, `ns`/`ew`):

- `their_2nt_double_veto` holds at both cells: plain +0.0161/+0.0196, PD
  non-inferior.
- `their_3nt_pull_veto` wins every scorer at `ns`. At `ew` (we are
  favourable) it reads plain **−0.0010 ±0.0007 loss**, PD +0.0087 win: the
  pulls it vetoes go down undoubled against BBA. **Kept on as a recorded
  trade-off (jdh8, 2026-10-17)**: plain lower bound −0.0017 at `ew`, the
  off arm's gain being pulls BBA failed to double.

Numbers in
[research-method-review-closed.md §6](archive/research-method-review-closed.md#6-asymmetric-vulnerability-the-evidence-and-the-four-cell-runs).
| *(predecessor)* new-suit veto | `new_suit_veto` | refuted in aggregate, **off** | — | — | — | see [new-suit-veto.md](ai-bidder/new-suit-veto.md) |

Every shipped rail was a win in **every** cell with single-dummy alike — the
vein's final hit rate is 5/6 on the narrow gates and 0/2 on the broad ones.
R4b, the first wash, sat right at the census bar (−0.50k PD); its masked
`4NT` was sometimes an accidental obstruction that pushed them overboard, so
the census over-stated it. Rows at the bar are coin flips — price the next
ones against ~1k PD, not 0.5k.

**R9 trace (2026-11-15).** Slack 0 against the rail off, every
contract-divergent board of the four cells (4,057, `ab-dump-diff --jsonl` on
`ab-results/law-raise`), counted in full, not read off the worst tail. IMPs
are sums with a 95% half-width, plain | PD.

- **The trigger is exact.** All 4,057 boards diverge at our raise of
  partner's suit; no other call moves first.
- **Overcaller's continuation is not a leak.** Our side acts again after the
  raise on 628 boards: +88 | −187 when we are vulnerable (ns + both),
  +312 | +185 when we are not. Nothing to author there.
- **The PD loss is doubles BBA does not make.** The raise ends the auction
  undoubled on 1,459 boards: +1,848 | −1,938. When BBA does double and we
  sit (574 boards) plain is −237 ±297 vulnerable and +279 ±243 not. The
  recorded PD loss stands as recorded.
- **Lead 1, a floor bug the rail exposes.** At `(2NT) - (3♣)` the net's top
  call is `3♥` on a short suit (`T73.Q3.J74.AQ964`: `3♥` 8.90, `Pass` 8.09):
  26 of the 27 such `3♥` bids in the 204,800-board ns control hold fewer than
  five hearts, and `their_2nt_bid_veto` stops at 7 HCP. The call reads as
  five-plus hearts, so the rail raises to `4♥` doubled: 12 fired boards over
  the four cells, −159 ±91 | −159. The bug predates the rail and belongs to
  the `their_2nt_gate` family, not to `law_raise_gate`. **Fixed 2026-11-15**
  by `their_2nt_short_bid_veto` (the shipped-rails table below).
- **Lead 2, `(1NT) 2M (X) 3M`.** Nearly every raise directly over their `1NT` opening comes
  after responder's double (177 of 179 in the ns cell). The major raise is 329 boards, −169 ±217 |
  −1,177 ±267 (vulnerable −210 ±161 | −766; not vulnerable +41 | −411); the
  minor twin `(1NT) 2m (X) 3m` is 396 boards, +1,134 ±257 | +204. A slice
  chosen after the fact, and a plain wash: **unverified, no knob built.** It
  carries about half of the vulnerable PD loss, so it is the first slice to
  re-read on the BEN run.
- **Lead 3, their preempts.** After their two- or three-level suit opening:
  243 boards, −193 ±172 | −432. Same caveat as lead 2.
- **Re-read on the BEN run (2026-11-16)**, the same slicer on its 1,971
  divergent boards, ns + both pooled as vulnerable, none + ew as not (the
  four cells share deals). Lead 2's major raise is 71 boards
  +92 ±94 | −89 ±123 vulnerable, 72 boards +151 ±92 | −2 not: the BBA loss
  does not replicate, so it was the after-the-fact slice it looked like.
  Lead 3 is again a plain wash, −18 ±84 | −175 ±114 vulnerable (59 boards),
  −29 ±63 | −159 ±83 not (62): a PD-only channel, not a veto against BEN.
  Neither lead earns a knob; both are closed.
- Raising over their `3NT` (44 boards, −215 ±136) is lead 1 and little else:
  without the phantom `3♥` boards it is 34 boards, −75 ±104.

**After the series: an exact-auction forced delegation (2026-10-19).**
`InstinctProfile::xx_runout_rails` (default off, A/B owed:
`scripts/ab-xx-runout-rails.sh`) is *not* a rail in this series' sense. It
masks no call: it makes `instinct::forced` answer `true` at two exact
auctions, `(1NT) X (XX)` and `(1NT) X (XX) - -`, so the neural shell hands
the whole decision there to the ladder's June runouts
(`advancer_xx_runout`, `InstinctKnobs::doubler_xx_runout`), which are inert
under the net floor without it. That breaks the *parametric or nothing*
rule above on purpose — **allowed by owner decision (jdh8, 2026-10-19)**: the
nodes are a runout structure the ladder already authors and measured, not
junk the net should learn to avoid, so delegation, not a veto mask, is the
patch. It covers five-plus-card runouts only; the four-card bust piece is
the book alternative `defense.xx_dont_runout` (built 2026-10-20, shipped
on 2026-10-21; [defensive-overcalls.md](defensive-overcalls.md#the-dont-style-runout-after-1nt-x-xx-built-2026-10-20-shipped-2026-10-21)),
which shadows this rail at every node it keys when both are on, so the two
are measured as separate arms of `scripts/ab-xx-runout-rails.sh`.

| rail | knob | shipped | plain | PD | fired | seed |
| --- | --- | --- | --- | --- | ---: | --- |
| *(owed)* XX runouts, forced delegation (exact auction) | `xx_runout_rails` | **off**, A/B owed | — | — | — | — |
| our doubled-`1NT` runout, forced delegation (exact auctions), vs BBA, none / ns / ew / both | `one_nt_runout_rails` | **on** since 2026-12-10 (jdh8; plain win 4/4, PD loss 4/4; SD pair 2026-12-09: plain SD win 4/4, SD-PD loss ew / both) | +0.0041 / +0.0052 / +0.0031 / +0.0039 | −0.0007 / −0.0010 / −0.0024 / −0.0026 | 1671 / 1724 / 1648 / 1687 | 1796645823091385362 |
| the same rail vs BEN Tier F (the tie-break, 51,200 boards/cell) | `one_nt_runout_rails` | **on** since 2026-12-10 (plain win 4/4, PD win none, non-inferior ns / ew / both; SD pair alike; pooled plain +0.0069 ±0.0030: the tie breaks for the rail, flipped on 2026-12-10) | +0.0075 / +0.0077 / +0.0055 / +0.0068 | +0.0049 / +0.0038 / +0.0020 / +0.0021 | 184 / 182 / 184 / 186 | 1796794721006169951 |
| the same with `--ns-runout-xx-min 9` (a cost record: the threshold stays 7) | `one_nt_runout_rails` | **off** (plain win 4/4, PD loss ew / both; SD pair: plain SD win 4/4, SD-PD loss both; reopen trigger met 0/4) | +0.0018 / +0.0020 / +0.0010 / +0.0012 | −0.0003 / −0.0006 / −0.0012 / −0.0011 | 1492 / 1526 / 1483 / 1504 | 1796663385249522336 |

**Owner ruling (2026-12-08, jdh8): the 2026-10-19 owner exception to the
"parametric or nothing" rule is a class, not a single instance.** The class is
exact-auction forced delegation to a ladder runout that the ladder already
authors and that has been measured; nothing else qualifies, and a veto mask or
an unmeasured structure does not. `InstinctProfile::one_nt_runout_rails`
(2026-12-07) is covered by it. It is the same delegation as `xx_runout_rails`
on our side of the table: `1NT (X) ?`, opener's next turn, and the universal
layer's balancing and SOS nodes go to the ladder's runout (`one_nt_runout`),
which the net floor otherwise leaves inert outside the transfer rail. The
balancing and SOS nodes are the widest part, and pueue 17's `noxx − base` diff
shows them a wash, not a leak.

Pueue 17 (`scripts/ab-one-nt-runout-rails.sh`, snapshot 9a8926c4,
SEED_BASE=1796645823091385362, `american()` vs BBA, `--filter-1nt --wide-1nt`,
819,200 boards/arm/cell, `ab-results/one-nt-runout-rails`) tested
`decision.instinct.one_nt_runout_rails` on doubled-1NT runouts (`1NT (X) ?`,
opener's turn, balancing, SOS). `rails − base` (none/ns/ew/both,
1671/1724/1648/1687 fired, 6,730 total) won 4/4 plain (+0.0041 ±0.0006,
+0.0052 ±0.0008, +0.0031 ±0.0006, +0.0039 ±0.0008) and lost 4/4 PD (−0.0007
±0.0007, −0.0010 ±0.0008, −0.0024 ±0.0008, −0.0026 ±0.0009). Escapes (4,600,
+1.02/−0.02 plain/PD per board) and opener's turn (163, +288/+156 IMPs) gain
plain; business `XX` (1,967, +4.25/−2.80 per board) drives the PD loss (`rails
− noxx`, `--ns-runout-xx-min 38`: +0.0035/+0.0045/+0.0030/+0.0041 plain,
−0.0015/−0.0018/−0.0025/−0.0027 PD; `noxx − base` is
win/win/non-inferior/non-inferior while stripping the net's 9+ HCP `XX`).
Neither pre-registered branch held (against BBA, PD loss is recorded, not a
veto), so it stays off; left to jdh8 to enable, leave off, or queue
`--ns-one-nt-runout-rails --ns-runout-xx-min 9` (or `10`).

**Owner ruling (2026-12-08, jdh8): there is one business-redouble threshold,
`runout_xx_min`, and it stays 7; the rail carries no threshold of its own.**
The rail exists only while the net is the floor, so a rail-owned 9 would
vanish at the ML flip and leave the ladder's 7 live; the ladder arm is the
campaign target; and against BBA a PD loss is recorded, never a veto, with
plain DD as the verdict. Consequently, pueue 17 (`rails − base`, plain win
4/4, PD loss 4/4) stands as the rail's evidence, and pueue 21
`one-nt-runout-xx9` (`scripts/ab-one-nt-runout-xx9.sh`) is now a record of
what a threshold of 9 would cost, not a candidate default. Pre-registered
reopen trigger (2026-12-08, before pueue 21 was read): 7 is reopened only if
`xx9 − base` plain is at or above pueue 17's point estimate (+0.0041 / +0.0052
/ +0.0031 / +0.0039, none / ns / ew / both) in at least three of the four
cells, which would mean the 7-8 HCP redoubles earned nothing; because the
comparison is across seeds, anything short of the trigger leaves 7 standing,
and a reopen owes a same-seed 7 versus 9 run before anything moves. The
default flip of the rail itself is still jdh8's and is asked after pueue 21 is
read.

Pueue 21 (`scripts/ab-one-nt-runout-xx9.sh`, snapshot fec42f86,
SEED_BASE=1796663385249522336, `american()` vs BBA, `--filter-1nt --wide-1nt`,
819,200 boards/arm/cell, `ab-results/one-nt-runout-xx9`) measured `xx9`
(`--ns-one-nt-runout-rails --ns-runout-xx-min 9`) against `base`. `xx9 − base`
(none / ns / ew / both, 1492 / 1526 / 1483 / 1504 fired, 6,005 total) won 4/4
plain (+0.0018 ±0.0005, +0.0020 ±0.0006, +0.0010 ±0.0005, +0.0012 ±0.0006) and
was PD non-inferior in none and ns (−0.0003 ±0.0006, −0.0006 ±0.0008) but lost
PD in ew and both (−0.0012 ±0.0007, −0.0011 ±0.0008); the runner's
pre-registered rule gives "anything else", so the knob stays off. The reopen
trigger was met in 0 of 4 cells (none reached pueue 17's plain point estimates
of +0.0041 / +0.0052 / +0.0031 / +0.0039), so `runout_xx_min` stands at 7 and
no same-seed 7-versus-9 run is owed; against pueue 17 (different seed,
indicative only), 9 gives up about half the plain win while still losing PD in
ew and both. All 6,005 divergent boards part at a railed node with no 7-8 HCP
redouble leak; the PD loss lives in responder's 0-6 HCP escapes (4,635 boards,
+0.53 plain / −0.66 PD per board: 0-4 HCP 2,672 at +0.88 / −0.55, 5-6 HCP
1,963 at +0.05 / −0.80), while all 5,564 suit escapes total −306 / −443 /
−1,045 / −889 PD IMPs by cell, the 851 escapes on 7-8 HCP are a wash (+0.09 /
−0.15), business `XX` on 9 counts is 206 boards (+8.77 / −0.70), and opener's
turn is 195 boards (+2.95 / +0.98). Cross-seed caveat: those 0-6 HCP escapes
read worse than in pueue 17 under the same classifier (4,497 boards, +0.93 /
−0.19 per board), an untraced gap of about three standard errors across a
different seed and a later snapshot (the wide two-level double floor default
moved to 19 between 9a8926c4 and fec42f86), so pueue 17's statement that the
escapes are a PD wash did not replicate. The default flip of the rail itself
(on at 7 on pueue 17's evidence, or leave off) remains jdh8's decision.

Pueue 26 (`scripts/ab-one-nt-runout-sd.sh`, snapshot 709fb307, read 2026-12-09)
re-scored the existing pueue 17 (`rails − base`, business redouble from 7 HCP)
and pueue 21 (`xx9 − base`, redouble from 9 HCP cost record; threshold stays 7
by owner ruling) dumps with `ab-dump-sd` (single-dummy, blind opening lead, 16
worlds, reporting plain SD and SD-PD), with no arm regenerated. jdh8 requested
the bracket because double-dummy PD is pessimistic around 1NT, where defenders
always find the killing lead. With delta = 0.002 IMPs/board on
`--filter-1nt --wide-1nt` runs enriched at density 0.2527 (margin 0.0079 per
drawn board), both pairs hit branch 2 of the pre-registered three-branch rule
(branch 1: plain SD win/non-inferior and SD-PD non-inferior 4/4 means the DD
PD loss was the lead; branch 2: any SD-PD loss means the PD loss survives a
blind lead, recorded beside PD and not a veto against BBA; branch 3: any plain
SD loss keeps the rail off). Plain SD wins 4/4 for both pairs (IMPs/board, 95%
CI half-width in parentheses):

| pair | cell | plain SD | SD-PD | fired | SD-PD verdict |
| --- | --- | --- | --- | ---: | --- |
| `rails − base` | none | +0.0045 (0.0006) | −0.0001 (0.0007) | 1,920 | non-inferior |
| `rails − base` | ns | +0.0055 (0.0008) | −0.0004 (0.0008) | 1,968 | non-inferior |
| `rails − base` | ew | +0.0040 (0.0007) | −0.0013 (0.0007) | 1,877 | loss |
| `rails − base` | both | +0.0047 (0.0008) | −0.0015 (0.0008) | 1,919 | loss |
| `xx9 − base` | none | +0.0020 (0.0005) | +0.0001 (0.0006) | 1,667 | non-inferior |
| `xx9 − base` | ns | +0.0020 (0.0006) | −0.0003 (0.0007) | 1,704 | non-inferior |
| `xx9 − base` | ew | +0.0014 (0.0005) | −0.0006 (0.0007) | 1,643 | non-inferior |
| `xx9 − base` | both | +0.0014 (0.0006) | −0.0008 (0.0008) | 1,673 | loss |

Against DD, the blind lead moves plain up by 0.0000 to 0.0009 and PD up by
0.0003 to 0.0011. Plain SD confirms the plain DD win in every cell, slightly
larger. At 7 HCP, about half of the DD PD loss (−0.0007 / −0.0010 / −0.0024 /
−0.0026) was the lead: the not-vulnerable-opponent cells (none, ns) clear to
non-inferior, while an SD-PD loss of −0.0013 / −0.0015 remains where they are
vulnerable (ew, both). Read-first check, corrected: the runner pre-registered
that fired per cell equals the DD diff's, which does not and could not hold
because `ab-dump-sd` fires on every auction-divergent board (a different
auction gives the blind leader a different reading) whereas `ab-dump-diff`
fires only on contract-divergent boards. Counted directly over the dumps, the
contract-divergent boards equal the DD figures exactly in all eight cells
(1,671 / 1,724 / 1,648 / 1,687 for `rails − base` and 1,492 / 1,526 / 1,483 /
1,504 for `xx9 − base`). Sampling fallback hit 1.2% to 2.3% of worlds (2.5% to
4.2% of boards), alike in both arms. The knob
(`decision.instinct.one_nt_runout_rails`) stays off; flipping the rail at 7 is
jdh8's decision, now with plain DD win 4/4, plain SD win 4/4, PD loss 4/4,
and SD-PD loss in ew / both, and a flip would owe `scripts/smoke-identity.sh`.

Pueue 38 (`scripts/ab-ben-one-nt-runout-rails.sh`, snapshot 1d5b9b46,
SEED_BASE=1796794721006169951, read 2026-12-10) is the "tie-break against BEN"
jdh8 asked for on 2026-12-09 on `decision.instinct.one_nt_runout_rails`
(default off: rails doubled-1NT runout nodes `1NT (X) ?`, opener's next turn,
balancing, and SOS to the ladder; business XX from 7 HCP, `runout_xx_min`),
after the BBA runs gave plain DD win 4/4, plain SD win 4/4, PD loss 4/4, and
SD-PD loss on ew / both. Arm `rails` (`american()` with
`--ns-one-nt-runout-rails`) minus arm `base` (`american()` as shipped) played
51,200 boards/arm/cell vs BEN Tier F (16 servers, manifest sha256 81a95838...)
with `--filter-1nt --wide-1nt`, density 0.2530, delta = 0.002 IMPs/board
scaled by density (results in `ab-results/ben-one-nt-runout-rails`). In
IMPs/board with 95% CI half-width for cells none / ns / ew / both: plain DD
+0.0075 ±0.0028, +0.0077 ±0.0034, +0.0055 ±0.0029, +0.0068 ±0.0037 (win 4/4);
PD +0.0049 ±0.0034 (win), +0.0038 ±0.0040, +0.0020 ±0.0035, +0.0021 ±0.0043
(the last three non-inferior); contract-divergent fired 184 / 182 / 184 / 186
(0.36%), 736 total over 212 distinct deals. Single-dummy (blind lead, 16
worlds): plain SD +0.0065 ±0.0029, +0.0067 ±0.0035, +0.0055 ±0.0030,
+0.0064 ±0.0036 (win 4/4); SD-PD +0.0046 ±0.0034 (win), +0.0038 ±0.0040,
+0.0031 ±0.0035, +0.0025 ±0.0043 (the last three non-inferior); SD fired
(auction-divergent) 300 / 298 / 305 / 306. Pooled per deal over the four cells
(same deals in every cell): plain +0.0069 ±0.0030, PD +0.0032 ±0.0035. Under
the pre-registered rule written 2026-12-09 before any number, branch 1 (plain
DD win or non-inferior in every cell and pooled per-deal plain interval
excluding zero) breaks the tie FOR the rail and proposes the flip at 7 to
jdh8. Branch 1 holds; the flip is jdh8's and owes `scripts/smoke-identity.sh`,
and the knob stays off until then.

Read-first checks: all 736 divergent boards part at a railed node (0
elsewhere), none after our 1NT overcall. By first divergent call, pooled
(boards, plain / PD per board): responder escape 546, +2.05 / +1.22; opener's
balancing turn after `1NT (X) - -` 135 (117 of them the SOS redouble), +2.61 /
−1.95; responder business XX 51, −0.71 / +4.92 (7 HCP: 34, +0.26 / +5.15; 8
HCP: 9, +3.33 / +8.89; 9 HCP: 8, −9.38 / −0.50); opener's turn after a `2♠`
escape 4, −7.75 / −0.50. The picture is the reverse of BBA's. Against BBA
(pueue 17, 6,730 divergent), the business XX was 1,967 boards (29%) at +4.25 /
−2.80 and carried most of the plain win and all the PD loss, and BBA passed
out `1NT (X) XX` on 989 of the 1,967 (50%). Against BEN, the XX is 51 of 736
(7%), BEN sat for it 0 times in 51 (it ran immediately or after one pass), the
XX is a plain wash, and the plain win is the escapes; so the PD loss vs BBA
was BBA sitting for the redouble, and BEN does not. Caveat: 51 XX boards is
thin, and the 9 HCP row (8 boards, −9.38 plain) is noise-sized, not a finding;
the opener-turn PD figure (−1.95 per board on 135) is the one negative PD
slice, recorded, not a veto against BEN. State of evidence for the flip at 7:
plain DD win 4/4 vs BBA and vs BEN, plain SD win 4/4 vs both, PD loss vs BBA
only.

**Flipped (2026-12-10, jdh8).** `decision.instinct.one_nt_runout_rails` now
defaults ON in `american()` after the BEN tie-break; `american_instinct()`
does not move (inert under the instinct floor). On `--filter-1nt --wide-1nt`
(density about 0.25), rails minus base gives plain DD win 4/4 vs BBA and vs
BEN, plain SD win 4/4 vs both, and PD loss vs BBA only (recorded, not a veto
against BBA). `runout_xx_min` stays 7 HCP (one threshold per jdh8's 2026-12-08
ruling). CLI: `bba-gen` and `ben-gen` take `--ns-no-one-nt-runout-rails` to
turn it off, `ab-dump-sd` reads the off arm via
`--off-ns-no-one-nt-runout-rails`, and all four runners spell their arms.
Discrepancy: earlier notes said the flip owes `scripts/smoke-identity.sh`, but
the rail moves `american()` by design, so byte identity cannot hold and is not
the ship proof; the `american()` A/Bs above are (`docs/ml-opt-out.md`, ship
rules, "anything else" row), and `smoke-runout-rails` is queued only as a
`smoke-default` census (expected MOVED).

**Census (2026-12-10): the flips move 1,011 of 400,000 `smoke-default`
auctions.** Pueue 47 (`smoke-runout-rails`) ran
`scripts/smoke-identity.sh d6c65038 ab-results/smoke-runout-rails`, comparing
candidate `ba1c487e` (`one_nt_runout_rails` on plus
`game_level_fit = Some(10)`) against control `d6c65038` on `smoke-default`
(shipped `american()`, both sides, 400,000 boards, seed 1). The run reported
`MOVED` on 1,011 lines (0.25%, about one `smoke-default` board in 400);
`smoke-identity.sh` exits 1 on a move so pueue lists it Failed, which is the
census rather than a crash or a gate (the ship proof is the A/Bs above).
Attributed by the first diverging call (leading passes stripped), 1,009 moves
belong to the doubled-1NT rail and 2 to `game_level_fit`, matching pueue 44
(2 of 400,000), with nothing moving outside those two knobs' positions.
Responder's direct call after `1NT (X)` accounts for 83% of moved lines (840:
63% of all moves are two-level suit escapes from 1NT doubled, 19% are `XX`),
and opener's reopening redouble after `1NT (X) - -` accounts for another 15%
(148 of 166 opener-turn moves; 2 later in the auction and 1 in a doubled 1NT
overcall complete the rail's 1,009).

| Position | Change (control -> candidate) | Lines |
| --- | --- | ---: |
| `1NT (X) ?` | pass -> two-level suit (`2♣` 141, `2♦` 197, `2♥` 147, `2♠` 145) | 630 |
| `1NT (X) ?` | pass -> `XX` | 193 |
| `1NT (X) ?` | pass -> `4♥`/`4♠` | 4 |
| `1NT (X) ?` | other bid -> bid (e.g. `3♥` -> `4♥` 3, `3♦` -> `4♥` 2, `4♠` -> `2♠` 2, `3♥` -> `2♥` 2) | 13 |
| `1NT (X) - - ?` | pass -> `XX` | 148 |
| `1NT (X) - - ?` | pass -> two-level suit | 7 |
| `1NT (X) - - ?` | action -> pass (`XX` 4, `2♦` 4, other two-level suit 3) | 11 |
| `1NT (X) 2♣ - ?` | `2♠` -> pass | 1 |
| `1NT (X) - - XX - ?` | `2♦` -> `2♠` | 1 |
| `(1♠) 1NT (X) 2♦ (2♠) ?` | `3♥` -> pass | 1 |
| `1NT (2♥) 3♣ (4♥) ?` (game fit) | pass -> `5♦` | 1 |
| `1NT - 4♣ (4♠) ?` (game fit) | pass -> `5♥` | 1 |
| **Total** | **1,009 rail + 2 game-level fit** | **1,011** |

## Per-rail runbook

1. **Trace.** Join the slice's rows back to the dumps, confirm the reference
   passes throughout, read the HCP band and a handful of worst boards. If
   the reference sometimes acts too, the row is judgement, not junk — skip.
2. **Author, default off.** Profile field + gate + mask + test in
   [neural_floor/tests.rs](../src/bidding/neural_floor/tests.rs) + `bba-gen`
   flag + runner cloned from
   [ab-2nt-double-veto.sh](../scripts/ab-2nt-double-veto.sh) (the gate reads
   `theirs` when the rail only fires on their openings). Watch the clap trap:
   the `bba-gen` default must equal the crate default
   (`default_args_arm_the_shipped_system` pins it, bba-gap rule 1).
3. **Measure.** 204,800 bd/vul, fresh `SEED_BASE`, `scripts/idle-run.sh`,
   arms sequential, no rebuilds in flight. Verdict from
   `diff.on.vs.plain.{none,both}.{plain,pd}.txt` + `sd.*` per the
   [measurement.md](measurement.md) decision table.
4. **Ship on a win.** Flip `InstinctProfile::default()`, invert the flag to a
   `--no-ns-*` control, cells into the doc comment + CHANGELOG, row here and
   in [bba-gap-campaign.md](bba-gap-campaign.md) open-work item 4. Full gate
   list including `cd web && cargo test` — the knob crosses the public API.
5. **Refuted or wash?** Knob stays, default off (house rule), row updated
   here with the cells. Two in a row → *When to stop*, criterion 2.

## When to stop

The series ends the first time any of these holds:

1. **The census dries.** No qualifying slice ≥ ~0.5k PD remains. The two
   queued rows are already near this floor; expect the census, not the
   authoring, to end the series.
2. **Two consecutive wash/loss verdicts.** The hit rate has collapsed —
   re-census instead of authoring a third; if the fresh census ranks nothing
   new, stop.
3. **The next candidate isn't parametric.** An exact-auction gate is a node
   per sequence wearing a rail costume. Record the row as retrain evidence
   and stop rather than author it.
4. **The residual flips to silence.** Rails only delete actions. When the
   remaining floor loss is "we pass / reference acts" (PD-positive today) or
   wall-bound obstruction, this series has no material — that's the floor
   backlog and the retrain, not a rail.
5. **A matched retrain lands.** Every rail is scaffolding over a v6 input
   blindness. *(2026-09-26: the retrain is built — `features_v8`, M32 labels
   transplanted, no relabel, [ai-bidder/features-v8.md](ai-bidder/features-v8.md) —
   measured **suspect** (plain win, PD erases it), stays opt-in; the rails stand. Its worst boards name a v8-only rail candidate: our silent side acting over their 4NT (8 boards on v6). Retrain work is deferred by jdh8 as of 2026-09-26 — the re-arbitration below is owed, not scheduled.)* At the next matched policy/evaluator retrain, re-run each
   shipped rail's A/B against the new net (the runners make this cheap); a
   rail whose win vanished gets its default flipped off. Rails must not
   accumulate past the net that needed them.

**Owed when a retrain lands** (runners exist, each ~10 min):
`ab-3nt-pull-veto.sh`, `ab-2nt-double-veto.sh`, `ab-3nt-unusual-veto.sh`,
`ab-game-pull-veto.sh`, `ab-2nt-bid-veto.sh` against the new net; flip off
any whose win vanished. Also re-price the opt-in three
(`their_2nt_unusual_veto`, `silent_cue_veto`, `new_suit_veto`) only if the
new net's census names their slices again.

Stopping is a verdict, not a failure: the series was designed to cash a
bounded pool (−0.068 PD/board at `c3bb94a7`), and the three ships plus the
queue account for the large rows already.
