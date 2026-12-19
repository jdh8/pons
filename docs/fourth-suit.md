# Fourth suit forcing

**Status (2026-10-08):** 4SF is **not** a system-wide agreement.  Authored in
the `1♥ - 1♠` lane only; the ten `1x - 1y - 1z` one-level prefixes belong to
XYZ by decision; the reverses were measured and closed as a wash (parked on
`park/reverse-weak-responses`); the net floor already plays BBA's reverse
structure, so the remaining two-level nodes are not a book gap.  The census
below is a read-only walk of `src/bidding/american` at anchor `25aea82c`
(102k boards), nothing measured except where it says so.  Ledger row 58 in
[ai-bidder/21gf-ledger.md](ai-bidder/21gf-ledger.md) points here.

## Our book, lane by lane

- **Authored 4SF: the `1♥ - 1♠` lane only** — `2♣ - 2♦` (`points` 12+,
  answers + game-only placements, no slam try: 82 boards −760) and
  `2♦ - 3♣` (HCP 13+, `rebid.diamond_rebid_fourth_suit`, shipped a77ecbe4).
  The two are not symmetric (`points` vs HCP; the clubs answer table has no
  four-card `3♦` rung).
- **The four `1x - 1y - 1z` lanes belong to XYZ** (`xyz.rs`), whose table is
  total, so the floor never fires there.  `1♣ - 1♥ - 1♠ - 2♦` is the XYZ
  game force and so *is* 4SF by coincidence; `1♦ - 1♥ - 1♠ - 2♣` is the XYZ
  relay (invitational), correct and not a gap.  **Gap:** responder's
  placement after every XYZ game-force answer is the floor's, and opener's
  `2NT` answer promises no stopper in the fourth suit.  The commonest
  prefixes in the census.
- **Reverses** (`1♣ - 1♥ - 2♦`, `1♣ - 1♠ - 2♦` / `2♥`, `1♦ - 1♠ - 2♥`, 17+):
  responder's whole node is the floor — no 4SF, no Blackout / Ingberman / Lebensohl
  `2NT`; the instinct floor is natural only (`instinct.rs:18-25`).  Measured
  below.
- `1♦ - 1M - 2♣`: our opener never reaches it by default
  (`one_diamond_two_clubs` off, a wash); with it on the fourth suit is the
  floor's, by design (`rebids.rs:378-382`).
- **Opener's jump shifts** (18+): over `1♥ - 1♠` authored with responder's
  whole answer table (`rebid.heart_spade_jump_shift`, shipped 2026-10-08,
  CHANGELOG).  After a minor opening (`extras_ladder.rs`) responder's node
  is still wholly floor — and the floor **passes** the forcing jump shift
  with a weak hand (`1♦ - 1♠ - 3♣ -` with ♠KJ8752 ♥42 ♦Q93 ♣84); authoring
  the answers lost, verdict under Owed.
- **Disclosure:** `card.rs` sets "Fourth suit" / "Fourth suit game force" to
  1 whenever either knob is on, so the card claims 4SF everywhere while the
  book plays it in one lane.  Owes a correction once the agreement is
  decided: either author 4SF as a system rule (every three-suit round-2
  node, one shared answer/placement scheme) or narrow the card row.  **Decided
  by jdh8 2026-12-16:** keep the row (BBA reads our fourth suit as 4SF in
  every lane regardless, and the floor's natural reading only matters to
  us); no system-wide rule; the XYZ placements are the next authoring step.
- **Ours in practice, same anchor:** two lanes bid it (`1♥ - 1♠ - 2♣ - 2♦`
  39 % at 10–22, `1♣ - 1♥ - 1♠ - 2♦` 42 % — the XYZ force), the rest never
  (`1♥ - 1♠ - 2♦` 0 / 2014 before a77ecbe4, `1♠ - 2♣ - 2♥` 0 / 929,
  `1♠ - 2♦ - 2♥` 0 / 447, every reverse 0); our `1♥ - 2♣ - 2♦ - 2♠` is the
  natural four-spade bid, not a probe.  The 2/1 lanes agree with BBA
  (natural) only by omission — the tables have no fourth-suit rung.

## How BBA and BEN play it

- **BBA** (book walk 2026-10-07, one node per prefix — recipe in
  [ai-bidder/bba-book.md](ai-bidder/bba-book.md) § Reproduce — on our card):
  `Fourth suit game force` fires on **every** three-suit round-2 node, the
  one-level lanes included (`1♣ - 1♦ - 1♥ - 1♠`, `1♦ - 1♥ - 1♠ - 2♣`),
  reading **14+ HCP**; after a **reverse** it reads **9+**, beside a 6–8
  `2NT` and 6–9 simple preferences (BBA's reverse structure is "2NT weak",
  not Lebensohl).  Where the auction is already game-forcing the fourth suit
  is **natural**: `1♠ - 2♣ - 2♦ - 2♥` is 4–6 hearts 13+, `1♠ - 2♦ - 2♥ - 3♣`
  4–6 clubs 13+.  Opener's answers are natural — the delayed three-card
  raise of responder's major first (`2♠` 11–17 over `1♥ - 1♠ - 2♣ - 2♦`), a
  six-card rebid, the fourth suit raised with four, `2NT` / `3NT` with it
  stopped, jump answers 14+.  Practice (the 25aea82c anchor, 102k boards):
  25–30 % of each non-reverse lane at **11–12+ HCP, median 13** (the book's
  14 is its hand-free reading), 8 % for the three-level `3♣` over
  `1♥ - 1♠ - 2♦` (median 16), 40–66 % after a reverse (median 9–12); 3NT the
  commonest final everywhere.
- **BBA does not play XYZ**: our card's `Two Way New Minor Forcing = 1` fires
  only over a `1NT` rebid (`2♣` 6–12 relay, `2♦` 13+), so over `1x - 1y - 1z`
  BBA reads our relay `1♦ - 1♥ - 1♠ - 2♣` as a 14+ game force and our game
  force `1♣ - 1♦ - 1♠ - 2♦` as a 6–9 diamond rebid.  A competition-only
  disclosure gap with no card row to fix.
- **BEN** is distilled BBA on `BEN-21GF.bbsa` (`Fourth suit = 0`, `Fourth
  suit game force = 1`), and its anchor dumps (tiers F and S, ~10k boards
  each) show the same book: the fourth suit on 23–35 % of each lane at 13–20
  HCP (median 14–15), the three-level `3♣` over `1♥ - 1♠ - 2♦` only on
  15–17, the one-level `1♠` over `1♣ - 1♦ - 1♥` on 13–18; answers and
  placements as BBA's.

## Decisions

- **2026-10-07 (jdh8): XYZ takes precedence over 4SF** on the ten one-level
  prefixes.  The open 4SF nodes are therefore the two-level ones: the
  reverses (BBA: 9+ GF beside a weak `2NT`), and the `1♦ - 1M - 2♣` /
  `1♦ - 1♠ - 2♥`-type non-reverse nodes we never reach or author.
- The disclosure row (above) awaits jdh8.

## Reverses, measured 2026-10-07 — closed as a wash

The census priced the *instinct* arms; on the shipping (net-floor) arms the
four reverses are 943 boards, −372 plain / −111 PD per 409,600, with 43
forcing reverses passed by the floor.  BBA's whole structure authored in
full (fourth suit 9+ GF with opener's answers and responder's placement,
`2NT` 6–8, `2M` / `3m` / `3y` 6–9, `3NT` 9–14, heart raise and keycard ask)
**lost** against the net floor on two seeds (1791362460 plain −0.0004 /
−0.0007; with a `6NT` rung on 15+, 1791363144 plain −0.0002 / −0.0003):
every loss a game or slam the floor's shape evaluation bid better than an
HCP band — its `3NT`, `6NT`, `7NT` jumps make — the fourth suit itself at
zero, every gain a weak hand with a fit the floor had passed.  Cut to that
weak table (`rebid.reverse_weak_responses`, ≤7 HCP, partial, 8+ and the
misfit the floor's) it is a wash on two seeds (1791366826, 1791367325:
pooled plain +0.0001 / +0.0000, PD +0.0001 / +0.0000, every cell inside its
CI; ~20 boards fire per 204,800).

| Park | Numbers | Flip plan |
| --- | --- | --- |
| `park/reverse-weak-responses` (code, knob, tests, `scripts/ab-reverse-weak-responses.sh` and CHANGELOG entry live there, nothing on `main`) | wash, two seeds, pooled plain +0.0001 / +0.0000, PD +0.0001 / +0.0000 | the weak heart raise on five-card support loses to the floor's direct `4♥` on every seed; add a `4♥` rung on 5+ support (or drop the raise), rebase, re-measure |

Two findings on the way:

1. **A partial table is unsound under the systems-on rebase** — their
   double stripped, the uncontested key found, the rejection answered as a
   pass of the forcing reverse (−59 IMPs on one seed, three boards).  The
   fix is a `Pattern::guarded` row admitting only `context.undisturbed()`,
   listed in `KNOWN_PARTIAL_TABLES` (`rows.rs`); that is now the idiom for
   any book node that means to leave hands to the floor
   ([bidding-architecture.md](bidding-architecture.md) § Resolution and
   shadowing).
2. **The net floor already plays BBA's reverse structure** (it is distilled
   from it), so the 4SF program's remaining two-level nodes are not a book
   gap.

Results in `ab-results/reverse-fourth-suit-v{1,2}` and
`ab-results/reverse-weak-responses{,-2,-v3,-v3-2,-v4,-v4-2}`.

## XYZ minor-slam placements (authored 2026-12-17)

**Auction and hole.** After XYZ's `2♦` game force (opponents silent),
responder lacked direct `6m` placements in opener's minor. Game-level
placements, notrump slams without a fit, and major keycard asks priced on the
same traces as losses or washes and were not authored.

**Rule and structure.** Responder bids natural `6m` in opener's minor (weight
100, no alert, no card row) with 4 cards in `m` (18-20 points) or 5+ (16-20)
and >=2 of 5 keycards for `m`, on eight guarded partial tables
(`- (undisturbed)`, in `KNOWN_PARTIAL_TABLES`, now 10 entries):
- A: `1m - 1M - 1NT - 2♦ - 2NT` (4 keys).
- B: `1♦ - 1M - 1NT - 2♦ - 2M`, exactly 4 cards in `M` (2 keys).
- C: `1m - 1♥ - 1♠ - 2♦ - 2NT`, <=3 spades (2 keys).

The guard is needed because the `1m (X)` systems-on rebase hits all eight keys
(a test pins refusal). On the two `1m - 1♠ - 1NT - 2♦ - 2NT` keys the `3♥` row
of `unbalanced_1nt_rebid` shares the guard since 2026-12-18 ("Owed", below).
`new_minor_forcing` removes A and B. Both `american()` and
`american_instinct()` move (shared constructive book/floor).

**Floor.** Other hands fall to the floor; opener passes `6m` via the floor
(one tested hand also passes `6♦ (X)`).

**Evidence (static re-pricing, not an A/B).** Seven 409,600-board anchor
seeds: mean +575 plain IMPs/seed on 126 nodes, positive on all seven, PD
similar. Limits: rungs were chosen on those same seeds, and DD flatters
slams.

**Knob, CLI, tests.** `Agreements.rebid.xyz_minor_slam`
(`RebidKnobs::xyz_minor_slam`), `bool`, default `false`, off in mirror
(`src/bidding/common.rs`). CLI: `bba-gen --ns-xyz-minor-slam`; reading flag
`ab-dump-sd --on-ns-xyz-minor-slam`. Tests cover `1m (X)`
rebase refusal and opener passing `6♦ (X)`.

**A/B (`xyz-minor-slam`).** `BOARDS=819200 scripts/queue-ab.sh xyz-minor-slam
scripts/ab-xyz-minor-slam.sh ab-results/xyz-minor-slam`: `none`/`both`,
819,200 boards/arm/cell vs BBA, one seed; arms `off`/`on` (`american()`) and
`ladder-off`/`ladder-on` (`--our-floor american-instinct`), isolation gate
and plain+PD diffpair per pair/cell. Predicted: ~+0.0006 (`none`) / +0.0008
(`both`) IMPs/board, 95% half-width ~0.0003. Rule: plain win in both cells on
`american()` and ladder at least plain non-inferior (delta 0.002) in both
proposes the flip to jdh8 (nothing ships automatically; flip owes
`scripts/smoke-identity.sh`); else stays off, split fired boards by rung.
Beside the verdict (outside rule): single-dummy declarer reading (`ab-dump-sd
--sd-declarer`, `sd.*` files), using `american()`'s readings for the ladder
pair.

### The A/B, read 2026-12-18

**Setup.** pueue 8 (`xyz-minor-slam`), snapshot `b7637df0`,
`scripts/ab-xyz-minor-slam.sh`, `SEED_BASE=1797550925132991734`, vs BBA,
819,200 boards/arm/cell, cells `none` and `both`, 1.8 hours. Knob
`rebid.xyz_minor_slam` (responder's natural `6m` on a known fit in opener's
minor after XYZ's `2♦` game force). Pairs: `on - off` on `american()` (the
verdict) and `ladder-on - ladder-off` on `american_instinct()`. Plain DD is the
verdict, PD (perfect defense) the guard, delta = 0.002 IMPs/board.

**Read-first check.** The isolation gate passed 4/4 with 0 foreign boards
(every divergent board is opened by us, we differ first, game is reached in
both arms, and declarer never changes sides). Every divergent board parts at
one of rungs A, B, or C with `6m` in the on arm and opponents silent. The two
pairs are the same boards with the same auctions (diff files are
byte-identical), as expected of a constructive-book node under a shared floor.

Per-cell results (IMPs/board +- 95%):

| Pair | Cell | Fired | Plain | PD | Verdicts |
| --- | --- | ---: | --- | --- | --- |
| `on - off` (`american()`) | none | 131 | +0.0005 +-0.0003 | +0.0005 +-0.0003 | win / win |
| `on - off` (`american()`) | both | 141 | +0.0007 +-0.0003 | +0.0007 +-0.0003 | win / win |
| `ladder-on - ladder-off` (`american_instinct()`) | none | 131 | +0.0005 +-0.0003 | +0.0005 +-0.0003 | win / win |
| `ladder-on - ladder-off` (`american_instinct()`) | both | 141 | +0.0007 +-0.0003 | +0.0007 +-0.0003 | win / win |

IMP sums: none +429 plain / +416 PD; both +574 plain / +563 PD. Per fired
board: +3.3 (none) and +4.1 (both) plain.

**By rung.** Boards and plain / PD IMP sums (+- is 95% on the plain sum):

| Rung | Sequence | None boards | None plain / PD IMPs | Both boards | Both plain / PD IMPs |
| --- | --- | ---: | --- | ---: | --- |
| A | `1m - 1M - 1NT - 2♦ - 2NT` | 66 | +238 +-144 / +230 | 69 | +331 +-178 / +323 |
| B | `1♦ - 1M - 1NT - 2♦ - 2M` | 23 | -36 +-82 / -38 | 27 | -28 +-106 / -30 |
| C | `1m - 1♥ - 1♠ - 2♦ - 2NT` | 42 | +227 +-121 / +224 | 45 | +271 +-147 / +270 |

The off arm mostly bid `3NT` (none: 90 boards, +356 plain; both: 98, +484),
then `6NT` (none: 31, +12; both: 33, +17), then a major game (none: 10, +61;
both: 10, +73). The gain comes from slams the off arm stopped short of; `6m`
against `6NT` is flat. Rung B is slightly negative in both cells and inside its
interval, so unproven either way: against `3NT`, none 17 boards (-26) and both
20 boards (-16); against `6NT`, none 6 boards (-10) and both 7 boards (-12).

**Single-dummy declarer (beside the verdict).** `ab-dump-sd --sd-declarer`
(lead 16 x line 16, disclosed readings), the lower bound because DD never
misguesses a slam, identical on both pairs: none plain +0.0002 +-0.0003
(non-inferior), SD-PD +0.0002 +-0.0003 (non-inferior), +172 / +150 IMPs; both
plain +0.0005 +-0.0003 (win), SD-PD +0.0004 +-0.0003 (win), +370 / +343 IMPs.
About 40% (none) to 64% (both) of the DD gain survives.

**Against the prediction.** Predicted about 0.015% fired, +0.0006 (none) /
+0.0008 (both), half-width about 0.0003; measured 0.016% (none) and 0.017%
(both) fired, +0.0005 / +0.0007 +-0.0003. Static shares were A +319, B +124, C
+131 of +575 a seed (seven 409,600-board seeds, both tables); here A and C hold
and B does not replicate.

**Verdict.** The pre-registered rule's first branch: `on` is a plain win in
both cells on `american()`, and the ladder pair is a plain win too (so at least
non-inferior). The flip to default-on is proposed to jdh8; the knob stays off
until he takes it.

**What is owed.** The flip is jdh8's and owes `scripts/smoke-identity.sh` (both
arms are expected to move, by design). Open for his call with the flip: keep or
drop rung B (it can be dropped alone; this run neither convicts nor clears it).

**Flipped (2026-12-18, jdh8).** `rebid.xyz_minor_slam` now defaults to `true`,
keeping all three rungs (`1m - 1M - 1NT - 2♦ - 2NT`, `1♦ - 1M - 1NT - 2♦ - 2M`
with exactly four in M, and `1m - 1♥ - 1♠ - 2♦ - 2NT` with at most three
spades); rung B (`1♦ - 1M - 1NT - 2♦ - 2M`) read slightly negative inside its
interval and stays in, with dropping it alone still possible. After XYZ's `2♦`
game force with the opponents silent, responder bids a natural `6m` in opener's
minor on four cards in the minor and 18-20 points, or five and 16-20, with two
keycards, where the floor previously bid `3NT` or `6NT`. Evidence: A/B
`xyz-minor-slam` vs BBA at 819,200 boards a cell scored plain +0.0005 +-0.0003
at none and +0.0007 +-0.0003 at both (PD the same), a win in both cells on
`american()` and identically on `american_instinct()`, with single-dummy
declarer +0.0002 +-0.0003 / +0.0005 +-0.0003; this is a constructive-book node,
so both arms move, the A/B is the evidence for both, and no smoke identity
applies. `Agreements::basic()` and `Agreements::bws()` inherit the new default
(the call is natural and XYZ is on in both; agent's default, reversible by one
line), and `strawberry()` borrows the house `1♦` chapter and moves too,
unmeasured there. The undeclared mirror book already pinned it off,
`european_minors_opponents` in `examples/common/mod.rs` now pins it off so
BBA's calls keep the reading both A/B arms ran with, and `new_minor_forcing`
still removes the two `1NT`-rebid rungs. CLI: `bba-gen --ns-xyz-minor-slam` is
replaced by `--no-ns-xyz-minor-slam`, `ab-dump-sd --on-ns-xyz-minor-slam` is
replaced by `--off-no-ns-xyz-minor-slam`, and `scripts/ab-xyz-minor-slam.sh`
now passes the off flag to its `off` arms. The BBA anchor at `3eea7fdd` (read
2026-12-19, the thirteenth worklist in `docs/ml-opt-out/worklists.md`) carries
this flip together with `nt_overcall_stayman_doubled`: its paired window reads
+0.0007 +-0.0005 / +0.0008 +-0.0007 plain on `american()` and +0.0016 +-0.0007
/ +0.0021 +-0.0009 on `american_instinct()` (none / both), a win in all cells
on both scorers.

## Owed

- The `1♥ - 1♠ - 2♣ - 2♦` tail places only at game.  Re-counted on the
  shipping arm: 757 boards, −1,114 plain per 409,600, our game against
  BBA's slam or grand 104 of them, −909 (by deal: clubs 17, hearts 14,
  spades 8, notrump 10).  The major-fit keycard ask
  (`rebid.fourth_suit_keycard`, 16+ points, two keycards) measured a
  **wash** 2026-10-07 (two seeds, every cell +0.0001 to +0.0003 and inside
  its CI; CHANGELOG) and stays opt-in.  Untouched: the club slams (a `4NT`
  names one suit per node, so clubs need their own ask — a `4♣` set-trump
  or Kickback) and the no-fit notrump slams (a quantitative `4NT`).
- The card row stays as it is (jdh8, 2026-12-16); of the XYZ
  placements after the game-forcing answers, only the minor slam priced as a
  gain; it is authored off (section above), read 2026-12-18 as a win
  and flipped on the same day.
- **Fixed (2026-12-18): a passed game force.** At
  `1m (X) 1♠ - 1NT - 2♦ - 2NT -`, default `american()` passed our `2♦` force:
  the systems-on rebase stripped their double, hit `unbalanced_1nt_rebid`'s
  exact, partial `3♥` row, and read rejection as Pass. Under
  `xyz_minor_slam`'s `- (undisturbed)` guard, uncontested `3♥` is unchanged
  and the floor places the contract (`KQJ8.J2.AKJT.A43` over `1♦`,
  `KQJ3.AT2.8.KQJ63` over `1♣` bid `3NT`). No knob; no play effect expected
  (0/~409,600 anchor boards, 0/6,001 shapely 6-9 HCP 5+ spade samples);
  `smoke-xyz-undisturbed` (pueue 9, read 2026-12-18; candidate `1508e2e5`,
  control `a17d3d3d`, 400,000 boards, seed 1) is IDENTICAL on `american()`
  and on `american_instinct()`, so no A/B is owed.
- **Flag — `1♠ - 2♣ - 2♦ - 4♥`:** 22 boards, responder 11–12 HCP with a
  spade void and 6–7 hearts, the floor's natural jump in the fourth suit,
  passed 22 / 22.  Proposed default: a natural `2♥` rung (BBA's reading) in
  `responder_rebid`, measured with the lane.  Low priority.
- The park's flip plan (table above).
- **The minor-lane jump shifts are passed by the floor — authoring the
  answers measured a loss (2026-10-08).**  The extras ladder's
  `1m - 1x - J(y)` has no responder table, and the floor passes it with a
  weak responder.  The `1♥ - 1♠ - 3m` table's shape on all ten nodes
  (major-fit keycards / raise, minor slam raises with opener's keycard ask,
  six-card major rebid, `5m`, `3NT`; code dropped, built on `85522eba`) lost
  on seed 1791445201: plain −0.0015 / −0.0017, PD −0.0017 / −0.0019, every
  cell outside its CI.  Every responder band from 8 HCP loses — the floor's
  `6NT` / `7NT` / `6m` against our `3NT` catch-all, the reverse lesson again;
  at ≤7 HCP the repaired passes (+43 / +58) are cancelled by the floor's
  weak `4♠` on five spades (−71 / −99).  A ≤7 guarded cut caps at the
  passes, ~+0.0003 — the reverses' weak cut measured that size as a wash.
  So the passes stay: they cost less than any table we can write over the
  floor.  Why the `1♥ - 1♠` table won where this lost (unverified): there
  it rode a new rebid that moved hands *into* the jump shift, so the gain
  was the rebid's; here only the answers change.  Results in
  `ab-results/minor-jump-shift-answers`.
