# Anchor worklists and backlog

This file holds every re-anchor net-versus-ladder worklist, starting at
`bc64fc7a`, in chronological order, plus the pre-worklist candidate themes
from the anchor buckets. It is part of [the deterministic
campaign](../ml-opt-out.md), and any "§N" reference inside it points to that
plan's sections. Each new BBA re-anchor appends its worklist at the end.

## The first worklist (`bc64fc7a`, read 2026-12-02)

`scripts/floor-lanes.sh` bucketed the net-minus-ladder direct A/B of the BBA
anchor `bc64fc7a` by first divergent call into `lanes.floor.txt` in snapshot
`ab-results/anchor/2026-11-29-bc64fc7a/`: 102,650 divergent boards of 409,600
(vulnerabilities none and both pooled), +0.3894 plain / +0.4656 PD per board,
matching the ledger. ON is the net, so positive numbers are IMPs the ladder
gives up; our side made the first divergent call on every board, and all
figures below are IMPs/board over all 409,600.

The worth is shaped by the move, not by the lane. The lanes are diffuse: at
depth 2 the largest lane, `1♦ (1♥)` opened in first seat, is +0.0066, under 2%
of the total; no single auction prefix is worth a campaign.

| move | boards | plain | PD |
| --- | ---: | ---: | ---: |
| net acts, ladder passes | 41,632 | +0.2021 | +0.0885 |
| net passes, ladder acts | 38,948 | +0.1381 | +0.3213 |
| net bids, ladder doubles | 4,520 | +0.0226 | +0.0229 |
| net bids higher | 4,752 | +0.0134 | +0.0051 |
| net bids lower | 9,305 | +0.0068 | +0.0141 |
| net doubles, ladder bids | 3,493 | +0.0065 | +0.0137 |

Ranked worklist:

1. **The ladder's doubles.** Pair "net passes, ladder doubles": 11,010 boards,
   +0.0702 plain, +0.1255 PD (net wins 6,291, loses 3,485). The largest single
   pair: 18% of plain worth and 27% of PD worth. A discipline fix (remove or
   gate doubles), cheap to try.
2. **The ladder's three-level overbids.** Net passes where the ladder bids
   `3♠` (5,214 boards, +0.0196 plain, +0.0465 PD), `3♥` (2,914, +0.0114,
   +0.0232), or `3♦` (1,732, +0.0066, +0.0143).
3. **The ladder's passes.** Net bids where the ladder passes; largest pairs,
   plain: `4♠` +0.0199, `3♥` +0.0160, `2♠` +0.0147, `3♦` +0.0136, `3♣` +0.0116,
   `2♦` +0.0095, `2♥` +0.0091, `4♥` +0.0091, `3♠` +0.0086, `3NT` +0.0084,
   `5♥` +0.0083. This is the missing competitive raise and the missing
   advance. Caveat: the whole "net acts, ladder passes" move is +0.2021 plain
   but only +0.0885 PD, and its "net doubles, ladder passes" pair is +0.0387
   plain but +0.0008 PD (8,772 boards), so the net's own doubles are not worth
   copying.

Where to look, by phase and opening (depth-1 lanes): defensive +0.2162,
competitive +0.1733; nothing constructive, by construction (the net floors
only the contested and defensive books). They open one of a suit: +0.0888 in
first seat, +0.0408 in second, +0.0305 in third. We open and they interfere:
after our `1♣`/`1♦` +0.1003 across seats one to three, after our `1♥`/`1♠`
+0.0380; minor openings trail 2.6 times as much as majors. Their `1NT` +0.0138,
their weak twos (first seat) +0.0142.

The bottom of the lane table (where the ladder beats the net) is noise-sized:
the worst lane is `1NT (X)` opened in third seat at −0.0007, and our doubled
`1NT` in any of the first three seats sums to −0.0014.

The four candidate bullets that follow this subsection predate this worklist;
items 1 and 2 above cut across all of them and come first.

## Candidates from the anchor buckets

- **Continuations after our defensive round-1 action**: advances and the
  overcaller's or doubler's rebid. The ladder arm's #1 bucket in every anchor.
  [next-steps.md](../next-steps.md) parks "improve the defensive bidding system"
  because the net floor is at par with BBA there; that finding applies only to
  the net arm, while on the ladder arm the lane remains open. Start from
  [defensive-overcalls.md](../defensive-overcalls.md) and
  [takeout-double-layers.md](../takeout-double-layers.md).
- **`floor#3`, the opaque pass**, rounds 1 and 2 (−20,761 and −14,277 plain).
  Closed on 2026-09-26 as a series of rails on the net
  ([floor-rail-campaign.md](../floor-rail-campaign.md)), with the residue left to
  a retrain. On the ladder, it has never been addressed with authored rules.
- **A bilans-style arithmetic floor.** BBA's off-book engine uses analytic
  winner-and-loser arithmetic on reconstructed hands
  ([ai-bidder/bba-floor.md](../ai-bidder/bba-floor.md) §5–§6). Ours is a learned
  net asked the same question. The one-way form,
  `max(level, winning_tricks − 6)`, was never built. The same doc's §4 lists
  three more techniques to adopt: suit-variable rule templates, parametric
  decisions in place of enumerated ones, and letting the floor fire keycard and
  control bids.
- **Competitive / book / round-1** (−33,126 plain on the ladder arm versus
  −7,337 on the net arm). Start from
  [one-notrump-competitive.md](../one-notrump-competitive.md) and
  [competitive-book.md](../competitive-book.md).

## The second worklist (`9285a501`, read 2026-12-05)

The three ladder defaults (`decision.instinct.doubled_rebid_runout`
`b4d0ed2f`, `decision.instinct.redoubled_takeout_runout` with the five-trump
sit `708b54d4`, and `decision.instinct.second_double_floor = Some(18)`
`9285a501`) cut the net floor's paired worth (`diff.floor.*`) from +0.389 /
+0.466 at the 2026-12-02 baseline to +0.330 plain / +0.410 PD, closing 0.059
plain / 0.056 PD (15% / 12% of baseline). Cells are +0.3038 ±0.0124 (none,
25.06% fired) and +0.3572 ±0.0154 (both, 23.07% fired) plain, +0.3390
±0.0141 / +0.4801 ±0.0177 PD, across 98,579 divergent boards of 409,600 (was
102,650). On the paired `9285a501` − `bc64fc7a` window, `american_instinct()`
gained +0.0575 ±0.0054 / +0.0856 ±0.0069 plain (+0.072 pooled; 6,720 / 6,271
fired) and +0.0486 ±0.0062 / +0.0498 ±0.0076 PD (+0.049 pooled), `win` both;
instinct minus shipping is +0.063 plain / +0.057 PD, matching the floor
drop.

In `lanes.floor.txt` (net minus ladder over all 409,600 boards, plain / PD),
the "net passes, ladder doubles" pair fell from 11,010 boards (+0.0702 /
+0.1255) to 7,922 (+0.0338 / +0.0878): halved on plain, still the largest
single pair. Move totals are "net acts, ladder passes" at 41,045 boards,
+0.1897 / +0.0773 (was +0.2021 / +0.0885, now 57% of plain worth), and "net
passes, ladder acts" at 36,074 boards, +0.0989 / +0.2813 (was +0.1381 /
+0.3213); by phase, defensive is +0.1827 and competitive +0.1478 plain.
Worklist item 2 (three-level overbids where net passes) is untouched and
next: ladder `3♠` is 5,216 boards, +0.0195 / +0.0465 (was 5,214, +0.0196 /
+0.0465), `3♥` 2,957 (+0.0115 / +0.0234), and `3♦` 1,754 (+0.0057 /
+0.0127). Lanes remain diffuse, with net bids where ladder passes
essentially unchanged (`4♠` +0.0213, `3♥` +0.0151, `2♠` +0.0138, `3♦`
+0.0117, `3♣` +0.0096 plain).

## The third worklist (`a8db8257`, read 2026-12-08)

The four ladder defaults (`decision.instinct.silent_rebid_length = Some(7)`
and `decision.instinct.reraise_fit = Some(9)` in `ee69c1f6`;
`decision.instinct.two_level_double_floor = Some(15)` in `cd64bb4f`;
`decision.instinct.wide_two_level_double_floor = Some(19)` scoped to openers
and 1NT in `978459ae`, `67048e0f`) cut the net floor's paired worth
(`diff.floor.*`, direct A/B net minus ladder at one table in
`ab-results/anchor/2026-12-07-a8db8257/`) from +0.330 plain / +0.410 PD at
`9285a501` to +0.289 plain / +0.297 PD (cells none / both: plain +0.2896
±0.0121 at 23.87% fired and +0.2891 ±0.0148 at 21.32% fired; PD +0.2601
±0.0136 / +0.3339 ±0.0169; 92,546 divergent boards of 409,600, down from
98,579). This window closed 0.041 plain / 0.113 PD, bringing the total closed
since the `bc64fc7a` baseline (+0.389 / +0.466) to 0.100 plain / 0.169 PD (26%
/ 36% of baseline worth). PD worth is now level with plain (it was 0.08
above), because the window's defaults are pass-instead-of-double and
pass-instead-of-overbid gates, which PD prices most. Over the paired window
(`a8db8257` − `9285a501`, same deals, 95% CI, none / both), the instinct arm
gained +0.0150 ±0.0043 / +0.0690 ±0.0056 plain (8,721 / 7,939 boards fired,
`win` both, pooled +0.042) and +0.0798 ±0.0055 / +0.1487 ±0.0071 PD (`win`
both, pooled +0.114); the shipping arm moved +0.0002 ±0.0003 / +0.0003 ±0.0004
plain (+39 / +60 IMPs) and +0.0001 ±0.0004 / +0.0003 ±0.0005 PD (+30 / +52
IMPs) on 41 boards fired per cell (`non-inferior` in all four, from the
Stayman double `0d61b0d0` plus two auctions the overbid gates moved). Instinct
minus shipping over the window is +0.042 plain / +0.114 PD, matching the 0.041
/ 0.113 drop in the floor's paired worth.

In `lanes.floor.txt` (net minus ladder over all 409,600 boards, plain / PD),
"net passes, ladder acts" fell from 36,074 boards (+0.0989 / +0.2813) to
26,993 (+0.0509 / +0.1836), while "net acts, ladder passes" rose from 41,045
(+0.1897 / +0.0773) to 44,414 (+0.1986 / +0.0710), now 69% of the plain worth;
by phase on plain, defensive fell from +0.1827 to +0.1602 and competitive from
+0.1478 to +0.1291. The "net passes, ladder doubles" pair fell from 7,922
boards (+0.0338 / +0.0878; baseline 11,010, +0.0702 / +0.1255) to 5,982
(+0.0241 / +0.0690). Worklist item 2, the ladder's three-level overbids where
the net passes, collapsed: `3♠` fell to 1,714 boards, +0.0031 / +0.0103 (was
5,216, +0.0195 / +0.0465); `3♥` to 1,130, +0.0029 / +0.0069 (was 2,957,
+0.0115 / +0.0234); `3♦` to 859, +0.0018 / +0.0054 (was 1,754, +0.0057 /
+0.0127). The mirror grew where the net bids and the ladder now passes: `3♥`
reached 4,926 boards, +0.0182 plain (was 3,832, +0.0151); `3♠` 2,960, +0.0131
(was 2,065, +0.0091); `3♦` 3,606, +0.0131 (was 3,067, +0.0117); `3♣` 2,922,
+0.0101 (was 2,612, +0.0096); the gates pass some hands the net bids on,
shifting about 0.009 plain IMPs/board across the four strains to the other
side of the ledger. The largest single pair on plain is now "net doubles,
ladder passes" at 9,113 boards, +0.0397 / +0.0004 (was 8,919, +0.0398 /
+0.0001), untouched by this window and a plain-only worth. Next largest
untouched is the net's `4♠` where the ladder passes at 2,432 boards, +0.0214 /
+0.0154 (worklist item 3, bids over their game, traced 2026-12-08; its A/B
`game-level-fit`, pueue 23, read 2026-12-09: no arm wins plain 4/4, the
knob stays `None`, a re-measure restricted to their game is owed). The only lanes where the ladder
beats the net remain our doubled 1NT: `1NT (X)` in seats one to three sums to
−719 plain IMPs (−0.0018 IMPs/board) and +182 PD, the lead behind
`decision.instinct.one_nt_runout_rails`.

## The fourth worklist (`f5237c0c`, read 2026-12-11)

The seven ladder defaults (all `decision.instinct.*`:
`doubled_artificial_runout` on in `ef2e3555`; `notrump_overcall_over_notrump`
off in `2139eb3d`; `three_level_double_floor = Some(15)` in `d14794cf`;
`partner_notrump_stops` on in `eb0a5e57`; `one_nt_runout_rails` on in
`08260888`; `game_level_fit = Some(10)` in `ba1c487e`; and
`four_level_minor_raise` off in `f5237c0c`) cut the net floor's paired worth
(`diff.floor.*`, direct A/B net minus ladder at one table in
`ab-results/anchor/2026-12-10-f5237c0c/`) from +0.289 plain / +0.297 PD at
`a8db8257` to +0.237 plain / +0.203 PD (cells none / both: plain +0.2552
±0.0117 at 23.05% fired and +0.2188 ±0.0143 at 20.38% fired; PD +0.1811
±0.0132 / +0.2241 ±0.0163; 88,958 divergent boards of 409,600, down from
92,546). This window closed 0.052 plain / 0.094 PD, bringing the total closed
since the `bc64fc7a` baseline (+0.389 / +0.466) to 0.152 plain / 0.263 PD
(39% / 56% of baseline worth). PD worth is now below plain (it was level at
`a8db8257`, 0.08 above before that). Over the paired window (`f5237c0c` −
`a8db8257`, same deals, 95% CI, none / both), the instinct arm gained +0.0382
±0.0042 / +0.0749 ±0.0052 plain (5,937 / 5,208 boards fired, `win` both,
pooled +0.057) and +0.0811 ±0.0053 / +0.1119 ±0.0063 PD (`win` both, pooled
+0.097); the shipping arm gained +0.0024 ±0.0008 / +0.0028 ±0.0010 plain
(+491 / +579 IMPs, pooled +0.0026) and +0.0013 ±0.0009 / +0.0023 ±0.0011 PD
(+271 / +464 IMPs, pooled +0.0018) on 381 / 389 boards fired (`win` in
all four cells, on the three ladder flips that reach
`american()`: the runout rail, the game-level fit, and the minor re-raise
off). Instinct
minus shipping over the window is +0.054 plain / +0.095 PD, matching the
0.052 / 0.094 drop in the floor's paired worth.

In `lanes.floor.txt` (net minus ladder over all 409,600 boards, plain / PD
IMPs/board unless IMPs are stated), "net acts, ladder passes" moved from
44,414 boards (+0.1986 / +0.0710) to 44,101 (+0.1723 / +0.0336), now 73% of
the plain worth, while "net passes, ladder acts" fell from 26,993 (+0.0509 /
+0.1836) to 23,908 (+0.0289 / +0.1324); by phase on plain, defensive fell
from +0.1602 to +0.1333 and competitive from +0.1291 to +0.1037. The "net
passes, ladder doubles" pair fell from 5,982 boards (+0.0241 / +0.0690) to
4,470 (+0.0131 / +0.0436) on the three-level double floor of 15. The largest
single pair on plain remains "net doubles, ladder passes" at 9,607 boards,
+0.0422 plain / −305 IMPs PD (was 9,113, +0.0397 / +0.0004 per board),
untouched for three anchors and a plain-only worth; traced on 2026-12-11
(section "The ladder's high-level pass"), its default-off knobs
`high_level_double` and `double_over_our_game` win plain 4/4 at 14 and 19
(read 2026-12-12; the flip is jdh8's). Net's `4♠` where the ladder passes
fell to 2,110 boards, +0.0176 / +0.0122 (was 2,432, +0.0214 / +0.0154) after
`game_level_fit = Some(10)`. Where the net bids at three and the ladder
passes (plain), `3♥` is 4,892 boards, +0.0146 (was 4,926, +0.0182); `3♠`
3,090, +0.0122 (was 2,960, +0.0131); `3♦` 3,514, +0.0102 (was 3,606,
+0.0131); `3♣` 2,726, +0.0079 (was 2,922, +0.0101), with `three_level_fit`
as the lead (held at `None` by its `american()` pair; `three-level-fit-split`
queued). Net's `3NT` where the ladder passes collapsed to 652 boards, +597
plain / −486 PD IMPs (was 1,093, +3,479 / +2,340) after
`partner_notrump_stops`; the mirror, ladder bids `3NT` where the net passes,
is now the largest pair where the ladder beats the net at 1,129 boards, −896
plain / +2,493 PD IMPs (was 1,109, −400 / +3,091). Ladder's `4♣` where the
net passes fell to 181 boards, +793 plain IMPs (was 862, +1,806) after the
minor re-raise off, while the mirror grew: net bids `4♣` where the ladder
passes reached 1,304 boards, +1,133 plain / −503 PD IMPs (was 998, +714 /
−173), and `4♦` 1,233, +1,358 / −1,125 (was 851, +988 / −118), plain-only
worth with PD negative. Our doubled `1NT` (`1NT (X)`) shrank to 55 boards in
seats two and three, −228 plain IMPs (was −719 over three seats; the
first-seat lane is no longer among the forty worst), the runout rail's effect. Read
2026-12-12: `high-level-double` (both counts win plain 4/4). Read (§5, "Five queued
leads"): `three-level-double-shape`, `game-level-fit-five` (the five-level
bid stays), `three-level-fit-split` (the ninth trump wins plain when we are
not vulnerable; its `american()` pair is owed) and `trusted-notrump-count`
(a higher count loses; the knob stays `None`). Read 2026-12-12:
`three-level-fit-split-american` (non-inferior on `american()`, 249 boards;
the split goes to the flip ledger).

## The fifth worklist (`a8225c79`, read 2026-12-13)

The three ladder defaults (all `decision.instinct.*`: shape gates
`three_level_double_minor_support = Some(3)` and
`three_level_double_shortness = Some(2)` in `5b1c6f39`,
`double_over_our_game = Some(14)` and `high_level_double = Some(19)` in
`4ea002b0`, and `balancing_double = Some(8)` in `a8225c79` after
`balancing-double` won 4/4) cut the net floor's paired worth
(`diff.floor.*`, direct A/B net minus ladder at one table in
`ab-results/anchor/2026-12-12-a8225c79/`, 100.00% replay) from +0.237 plain
/ +0.203 PD at `f5237c0c` to +0.188 / +0.176 (cells none / both: plain
+0.2099 ±0.0116 at 22.31% fired and +0.1667 ±0.0143 at 19.87%; PD +0.1532
±0.0130 / +0.1997 ±0.0161; 86,368 divergent boards, down from 88,958). This
window closed 0.049 plain / 0.026 PD, and 0.201 / 0.290 (52% / 62%) since
`bc64fc7a` (+0.389 / +0.466); plain closed faster than PD because the flips
were doubles, reversing the prior window (0.052 / 0.094). Pooled BBA scores
moved to -0.438 / -0.323 on instinct (was -0.544 / -0.379) and -0.086 /
+0.015 on shipping (was -0.087 / +0.011). In `window.sh` vs
`2026-12-10-f5237c0c` (95% CI, none / both), instinct won both cells on
plain (+0.0465 ±0.0040 / +0.0552 ±0.0045, 5,733 / 4,518 fired, pooled
+0.051) and PD (+0.0291 ±0.0031 / +0.0250 ±0.0031, pooled +0.027); shipping
(354 / 276 fired) was `non-inferior` on plain (+0.0001 ±0.0009 / -0.0001
±0.0011) and `win` on PD (+0.0017 ±0.0011 / +0.0017 ±0.0014). All three
flips reach `american()` (smoke identities moved 244, 84 and 1,051 of
400,000, queueing `balancing-double-american`); instinct minus shipping
(+0.051 / +0.025) matched the 0.049 / 0.026 drop.

In `lanes.floor.txt` (net minus ladder, 409,600 boards, IMPs), "net acts,
ladder passes" fell to 40,370 (+55,254 / +8,686; +0.1349 plain/board, 72% of
plain worth; was 44,101, +70,563 / +13,747) and "net passes, ladder acts"
moved to 24,644 (+8,726 / +49,056; was +11,855 / +54,228); plain fell to
+0.1128 defensive (was +0.1333) and +0.0755 competitive (was +0.1037). "Net
doubles, ladder passes" stayed largest on plain at 6,537 (+7,744 / -955),
under half its `f5237c0c` worth (9,607, +17,283 / -305) after the high-level
and balancing doubles took 3,070 boards and 9,539 plain IMPs; "net passes,
ladder doubles" moved to 5,089 (+3,835 / +12,622). New net-bid vs double
pairs appeared (`5♥` +1,338 / +608, `4♠` +967 / +686, `4♥` +651 / +517, `5♣`
+484 / +391), cutting net `5♥` vs pass to 543 (+1,190 / +803; was +3,014 /
+1,302). Next largest were net bids vs pass: `4♠` (+6,012 / +4,257; was
+7,205 / +4,984), `3♥` (+5,926 / -708), `3♠` (+5,076 / +179), `2♠` (+4,520 /
+1,547), `3♦` (+4,203 / +708), `3♣` (+3,146 / +923), plus plain-only
negative-PD `4♦`, `4♣` and `2♥`. Three-level bids stayed unchanged for two
anchors (`three_level_fit` remains the lead at `None`), while `free-advance`
lost plain in every arm and stays `None`, its trace finding the weak
"preemptive jump to game" in a bidder's own suit as the next lead. The
ladder won plain most on `3NT` vs pass (-1,019 / +2,535), `4♥` vs net `3♥`
(-812 / -8; was -104 / -11), `4♠` vs net `2♠` (-523 / +216), and a new `4♠`
vs pass (-513 / +2,023).

## The sixth worklist (`7b8296d9`, read 2026-12-14)

Snapshot `ab-results/anchor/2026-12-13-7b8296d9/` (pueue 3 `anchor-7b8296d9`,
`scripts/anchor.sh`, seed 1783375064, 409,600 boards per arm across cells
`none` and `both` at 204,800 each, 100.00% replay, 0 mismatches; `7b8296d9` is
the unsigned twin of `8ce9580f`) measures two `decision.instinct.*` ladder
default flips since the fifth anchor `a8225c79`:
`own_suit_preemptive_jump = false` in `5b186b68` (after `own-suit-jump` won
plain and PD 4/4) and `game_level_fit_shortness = Some(1)` in `9cff1cb2`
(after `game-level-fit-shortness` won plain 4/4). Net floor's paired worth
(`diff.floor.*`, direct A/B net minus ladder at one table; plain / PD
throughout) fell to +0.180 / +0.167 from +0.188 / +0.176 at `a8225c79`, on
86,094 divergent boards (down from 86,368). By cell (`none` / `both`), plain
is +0.2018 +-0.0116 at 22.23% fired and +0.1588 +-0.0142 at 19.81%, and PD is
+0.1435 +-0.0129 / +0.1898 +-0.0161. This window closed 0.008 / 0.009, the
smallest so far (prior windows 0.049 / 0.026 and 0.052 / 0.094); since
`bc64fc7a` (+0.389 / +0.466), the ladder has closed 0.209 / 0.299 (54% / 64%).
Against `2026-12-12-a8225c79`, `window.sh` (95% CI, `none` / `both`) gave
`instinct` wins in both cells on plain (+0.0083 +-0.0018 / +0.0080 +-0.0021,
784 / 724 fired) and PD (+0.0102 +-0.0018 / +0.0111 +-0.0022), pooled +0.008 /
+0.011; `shipping` (15 / 24 fired) was `non-inferior` on plain (+0.0001
+-0.0001 / +0.0002 +-0.0002) and `win` on PD (+0.0003 +-0.0002 / +0.0006
+-0.0004). Only `own_suit_preemptive_jump` reaches `american()` (smoke
identity moved 136 of 400,000, and `own-suit-jump-american` read plain and PD
wins 4/4; the shortness flip's identity was IDENTICAL), and the `instinct`
minus `shipping` window (+0.008 / +0.010) matches the 0.008 / 0.009 drop in
worth. Pooled BBA scores are -0.421 / -0.302 for `instinct` (was -0.438 /
-0.323) and -0.086 / +0.016 for `shipping` (was -0.086 / +0.015).

In `lanes.floor.txt` (net minus ladder, 409,600 boards, IMPs), "net acts,
ladder passes" is 40,128 boards (+53,827 / +7,295; +0.1314 plain/board, 73% of
plain worth; was 40,370, +55,254 / +8,686), and "net passes, ladder acts" is
24,723 (+7,450 / +47,206; was 24,644, +8,726 / +49,056); by phase on plain,
defensive is +0.1093 (was +0.1128) and competitive is +0.0711 (was +0.0755).
Both flips show in the call pairs: net `4♠` vs ladder pass fell to 1,786
(+5,336 / +3,706; was 1,906, +6,012 / +4,257) as the shortness discount lets
the ladder bid game on a singleton; net `5♥`, `5♦`, and `5♣` vs pass fell to
474 (+977 / +608), 363 (+1,219 / +786), and 348 (+946 / +548) (were 543 +1,190
/ +803, 420 +1,489 / +997, 387 +1,157 / +723); and the ladder's own plain wins
(negative IMPs) grew as its losing leaps left and the discount added game
bids, with net pass vs ladder `4♠`
at 1,761 (-779 / +1,734; was -513 / +2,023) and net pass vs ladder `4♥` at
1,551 (-383 / +1,183; was -135 / +1,606). Unchanged and still largest on plain
are net `X` vs ladder pass at 6,536 (+7,734 / -973), net bids vs pass `3♥`
4,946 (+5,997 / -649), `3♠` 3,165 (+4,970 / +30), `2♠` 2,981 (+4,446 /
+1,440), `3♦` 3,540 (+4,276 / +764), and `3♣` 2,734 (+3,199 / +992), plus "net
passes, ladder doubles" at 5,132 (+3,723 / +12,453). Ladder wins plain most on
ladder `3NT` vs net pass 1,148 (-1,019 / +2,535), ladder `4♠` vs net pass
(-779 / +1,734), ladder `4♥` vs net `3♥` 916 (-769 / -34), and ladder `4♠` vs
net `2♠` 551 (-523 / +216). BBA-facing `instinct` buckets kept their order on
plain: #1 Constructive / book / opening -29,942 (was -31,503), #2 Defensive /
book / round-1 -21,169 (was -22,455), and #3 Competitive / book / round-1
-19,634 (was -20,314). Net bids vs ladder double (the lane default-off
`high_level_double_fit` was authored for) show `5♥` 349 (+1,222 / +540), `4♠`
207 (+864 / +598), `4♥` 183 (+651 / +517), and `5♣` 85 (+422 / +354); its A/B
`high-level-double-fit` is the next read. Beyond it, the three-level bids vs
pass remain the largest untouched plain worth for a third anchor
(`three_level_fit` remains the lead knob there at `None`), whereas `X` vs pass
is PD-negative and not a clean lead.

## The seventh worklist (`cc2154cf`, read 2026-12-15)

Snapshot `ab-results/anchor/2026-12-14-cc2154cf/` (pueue 0 `anchor-cc2154cf`,
`scripts/anchor.sh`, seed 1783375064, 409,600 boards per arm across cells
`none` and `both` at 204,800 each, 100.00% replay, 0 mismatches, 45 minutes,
11 new DD tables; opponent BBA; arms `instinct` for the ladder
`american_instinct()` and `shipping` for `american()`, whose contested floor
is the policy net) measures two ladder default flips since the sixth anchor
`7b8296d9`: `high_level_double_fit = Some(8)` in `01ac423b` (its A/B won plain
4/4 and was non-inferior 4/4 on `american()`) and `advance_new_suit = Some(0)`
in `69dc5e04` (its A/B won plain 4/4 and lost PD in the `ns` and `both` cells;
smoke identity on `american()` IDENTICAL). The net floor's paired worth over
the ladder (`diff.floor.*`, net minus ladder at one table) is +0.175 / +0.169,
from +0.180 / +0.167 at `7b8296d9`, on 86,317 divergent boards (up from
86,094); by `none` / `both` cell, plain is +0.1946 +-0.0116 at 22.25% fired
and +0.1556 +-0.0142 at 19.90%, and PD is +0.1436 +-0.0130 / +0.1948 +-0.0161.
This window closed 0.005 plain and widened PD by 0.003 (+0.1666 to +0.1692
unrounded), the first window in
which PD worth rose (previous windows closed 0.008 / 0.009 and 0.049 / 0.026);
since the `bc64fc7a` baseline (+0.389 / +0.466), the ladder has closed 0.214 /
0.297, or 55% / 64%. In the paired window against `2026-12-13-7b8296d9`
(`window.sh`, 95% CI, `none` / `both`), `instinct` won plain in both cells at
+0.0074 +-0.0021 / +0.0039 +-0.0025 (1,147 / 1,064 boards fired, pooled
+0.006) and scored -0.0000 +-0.0023 (inconclusive) / -0.0048 +-0.0028 (loss)
on PD (pooled -0.002), the first anchor window with a PD loss cell on the
ladder arm. That matches the `advance_new_suit` A/B, which lost PD when
vulnerable; against BBA the real doubles are already in plain, so a PD loss is
recorded and is not a veto, and the worst PD boards are the new advance itself
(`1♠ 2♦ - 3♣` passed out). On `shipping`, one board fired per cell
(`2♣ - 3♦ 4♠`, now `5♦` instead of a double, +8 / +9 IMPs), giving +0.0000
+-0.0001 in all four, non-inferior. Pooled scores against BBA are `instinct`
-0.413 / -0.310 (was -0.421 / -0.302) and `shipping` -0.086 / +0.016
(unchanged).

In `lanes.floor.txt` (net minus ladder across 409,600 boards, IMPs, plain /
PD), move totals are "net acts, ladder passes" 39,548 boards, +52,771 /
+6,850, +0.1288 plain per board, 74% of the plain worth (was 40,128, +53,827 /
+7,295); "net passes, ladder acts" 25,467, +7,349 / +48,751 (was 24,723,
+7,450 / +47,206), where the ladder now acts on 744 more boards (flat on
plain, 1,545 IMPs dearer on PD, the advance flip); and "net bids, ladder
doubles" 4,033, +6,603 / +6,071 (was 4,329, +7,707 / +6,732, the fit flip). By
phase, plain per board is defensive +0.1058 (was +0.1093) and competitive
+0.0693 (was +0.0711). Call pairs showing the fit flip are net `5♥` vs ladder
double 188 boards (+686 / +312, was 349, +1,222 / +540) and net `4♠` vs ladder
double 161 (+635 / +421, was 207, +864 / +598), while net `4♥` vs ladder
double is unchanged at 183 (+651 / +517); a small new cost of the fit bid is
net double vs ladder `5♦` at 51 boards (-211 / -158, was 9, -61 / -46). Still
the largest on plain, essentially unchanged, are net `X` vs ladder pass 6,520
(+7,735 / -1,009); net bids vs ladder pass `3♥` 4,937 (+5,914 / -755), `4♠`
1,759 (+5,303 / +3,699), `3♠` 3,167 (+4,950 / +13), `3♦` 3,516 (+4,189 /
+712), `2♠` 2,845 (+4,097 / +1,319), and `3♣` 2,655 (+3,143 / +970); and "net
passes, ladder doubles" 5,069 (+3,647 / +12,428). Where the ladder wins plain
most: ladder `3NT` vs net pass 1,152 (-1,024 / +2,533), ladder `4♠` vs net
pass 1,779 (-752 / +1,782), ladder `4♥` vs net `3♥` 926 (-573 / +209), ladder
`6♠` vs net pass 74 (-496 / -481), ladder `4♥` vs net pass 1,547 (-485 /
+1,332), and ladder `4♠` vs net `2♠` 554 (-478 / +268).

BBA-facing `instinct` buckets kept their order through the top ten on plain:
#1 Constructive / book / opening -28,818 (was -29,942), #2 Defensive / book /
round-1 -20,446 (was -21,169), and #3 Competitive / book / round-1 -18,408
(was -19,634); `shipping` buckets are unchanged (#1 -9,938, #2 -8,055, #3
-7,987). What comes next is the running `four-level-overcall` A/B (knobs
`four_level_overcall` and `four_level_overcall_five`, default `None`, a
`4♥`/`4♠` overcall of their four-level bid aimed at the net `4♠` vs ladder
pass pair). Beyond it, the three-level bids against a pass remain the largest
untouched plain worth for a fourth anchor (`three_level_fit` remains the lead
knob there at `None`); `X` vs pass stays PD-negative and is not a clean lead.

## The eighth worklist (`34a5d402`, read 2026-12-16)

Snapshot `ab-results/anchor/2026-12-15-34a5d402/` (pueue 13 `anchor-34a5d402`,
`scripts/anchor.sh`, seed 1783375064, 409,600 boards per arm across cells
`none` and `both` at 204,800 each, 100.00% replay, 0 mismatches, 37 minutes,
35 new DD tables; opponent BBA; arms `instinct` for the ladder
`american_instinct()` and `shipping` for `american()`) measures one ladder
default flip since the seventh anchor `cc2154cf`:
`four_level_overcall = Some(10)` with `four_level_overcall_five = Some(1)` in
`61590cb4` (a `4♥`/`4♠` overcall of their four-level bid on six cards and 10
points, or five cards with a singleton; its A/B `four-level-overcall` arm f1
won plain in all four cells, and flip smoke identity on `american()` was
IDENTICAL). The net floor's paired worth over the ladder (`diff.floor.*`, net
minus ladder at one table) is +0.171 / +0.167 (unrounded +0.1705 / +0.1669),
from +0.175 / +0.169 (+0.1751 / +0.1692) at `cc2154cf`, on 86,366 divergent
boards (was 86,317); by `none` / `both` cell, plain is +0.1896 +-0.0116 at
22.25% fired and +0.1515 +-0.0143 at 19.92%, and PD is +0.1406 +-0.0130 /
+0.1932 +-0.0162. This window closed 0.005 plain and 0.002 PD (previous window
closed 0.005 plain and widened PD by 0.003); since the `bc64fc7a` baseline
(+0.389 / +0.466), the ladder has closed 0.219 / 0.299, or 56% / 64%. In the
paired window against `2026-12-14-cc2154cf` (`window.sh`, 95% CI, `none` /
`both`), `instinct` scored a `win` in all four cells: plain +0.0049 +-0.0014 /
+0.0041 +-0.0017 (346 / 340 boards fired, pooled +0.0045) and PD +0.0030
+-0.0013 / +0.0018 +-0.0016 (pooled +0.0024). The window equals the drop in
worth (0.0046 / 0.0023). On `shipping`, 0 boards fired in every cell with
byte-identical dumps, non-inferior. Pooled scores against BBA are `instinct`
-0.403 / -0.306 (was -0.413 / -0.310) and `shipping` -0.086 / +0.016
(unchanged).

In `lanes.floor.txt` (net minus ladder across 409,600 boards, IMPs, plain /
PD), move totals are "net acts, ladder passes" 39,296 boards, +51,317 /
+6,092, +0.1253 plain per board, 73% of plain worth (was 39,548, +52,771 /
+6,850); "net passes, ladder acts" 25,761, +7,276 / +48,758 (was 25,467,
+7,349 / +48,751); and "net bids, ladder doubles" 3,992, +6,326 / +5,843 (was
4,033, +6,603 / +6,071). By phase, plain per board is defensive +0.1013 (was
+0.1058) and competitive +0.0693 (unchanged). Call pairs showing the flip are
net `4♠` vs ladder pass 1,562 boards (+4,339 / +3,058; was 1,759, +5,303 /
+3,699) and net `4♥` vs ladder pass 1,440 (+2,236 / +934; was 1,459, +2,357 /
+979); on the cost side, ladder `4♠` vs net pass is 1,985 (-807 / +1,702; was
1,779, -752 / +1,782), ladder `4♥` vs net pass is 1,596 (-464 / +1,419; was
1,547, -485 / +1,332), and net double vs ladder `4♠` is 144 (-375 / -136; was
115, -275 / -100). Still the largest on plain are net `X` vs ladder pass 6,470
(+7,366 / -1,226; was 6,520, +7,735 / -1,009); net bids vs ladder pass `3♥`
4,942 (+5,871 / -768), `3♠` 3,173 (+4,968 / +112), `4♠` (above), `3♦` 3,515
(+4,186 / +710), `2♠` 2,846 (+4,149 / +1,377), and `3♣` 2,655 (+3,143 / +970);
and "net passes, ladder doubles" 5,108 (+3,608 / +12,428). Where the ladder
wins plain most: ladder `3NT` vs net pass 1,152 (-1,024 / +2,533), ladder `4♠`
vs net pass (above), ladder `4♥` vs net `3♥` 926 (-573 / +209), ladder `6♠` vs
net pass 74 (-496 / -481), ladder `4♠` vs net `2♠` 554 (-478 / +268), and
ladder `2♥` vs net `1NT` 259 (-471 / -633).

BBA-facing `instinct` buckets kept their order through the top sixteen on
plain: #1 Constructive / book / opening -27,148 (was -28,818), #2 Defensive /
book / round-1 -20,267 (was -20,446), and #3 Competitive / book / round-1
-18,408 (unchanged); `shipping` buckets are unchanged (#1 -9,938, #2 -8,055,
#3 -7,987). What comes next is the `three-level-new-suit` A/B (knobs
`preempt_advance_new_suit` and `doubler_new_suit`, both default `None`,
authored in `cc88aa08` after this snapshot, aimed at the three-level bids
against a pass), which finished in the same harvest and is the next read. The
three-level bids against a pass (`3♥`, `3♠`, `3♦`, `3♣`: +18,168 plain
together) remain the largest plain worth; `X` vs pass stays PD-negative and is
not a clean lead.

## The ninth worklist (`b8a0adab`, read 2026-12-16)

Snapshot `ab-results/anchor/2026-12-16-b8a0adab/` (pueue 1 `anchor-b8a0adab`,
`scripts/anchor.sh`, seed 1783375064, 409,600 boards per arm across cells
`none` and `both` at 204,800 each, 100.00% replay, 0 mismatches, 38 minutes,
0 new DD tables; opponent BBA; arms `instinct` for the ladder
`american_instinct()` and `shipping` for `american()`; `b8a0adab` is the
unsigned twin of `0e1eb065`) measures two ladder default flips since the
eighth anchor `34a5d402`, both in `61028896`:
`preempt_advance_new_suit = Some(9)` (a new suit at the three level over
partner's overcall of their preempt, `(2♠) 3♦ - 3♥`) and
`doubler_new_suit = Some(15)` (the doubler's own five-card suit over
partner's answer, `(1♠) X - 2♥ - 3♦`). Their A/B `three-level-new-suit` won
plain in all four cells for both knobs, and the flip's smoke identity on
`american()` was IDENTICAL. The window also holds two harness commits,
`c0d29e91` (bba-gen declares the opponents' book from the shipped defaults)
and its fix `b17ca6d8` (their 1NT disclosures stay in that book). A snapshot
taken between the two (`c1bbad78`, directory `2026-12-16-91533ec3`) moved
`american()` on 57 / 44 boards; it is contaminated and is not a series row.
This snapshot proves the fix: on `shipping`, 0 boards fired in every cell
against `34a5d402` with byte-identical dumps, non-inferior. The net floor's
paired worth over the ladder (`diff.floor.*`, net minus ladder at one table)
is +0.168 / +0.164 (unrounded +0.1678 / +0.1644), from +0.171 / +0.167
(+0.1705 / +0.1669) at `34a5d402`, on 86,245 divergent boards (was 86,366);
by `none` / `both` cell, plain is +0.1871 +-0.0116 at 22.22% fired and
+0.1485 +-0.0142 at 19.89%, and PD is +0.1385 +-0.0130 / +0.1904 +-0.0161.
This window closed 0.003 plain and 0.002 PD (previous window closed 0.005
plain and 0.002 PD); since the `bc64fc7a` baseline (+0.389 / +0.466), the
ladder has closed 0.221 / 0.302, or 57% / 65%. In the paired window against
`2026-12-15-34a5d402` (`window.sh`, 95% CI, `none` / `both`), `instinct`
scored a `win` in all four cells: plain +0.0025 +-0.0010 / +0.0029 +-0.0011
(445 / 242 boards fired, +502 / +601 IMPs, pooled +0.0027) and PD +0.0020
+-0.0013 / +0.0027 +-0.0013 (+417 / +557 IMPs, pooled +0.0024). The window
equals the drop in worth (0.0027 / 0.0025) and the A/B's sum for the two
knobs (+0.0012 and +0.0013 at `none`, +0.0012 and +0.0018 at `both`). Pooled
scores against BBA are `instinct` -0.399 / -0.303 (was -0.403 / -0.306) and
`shipping` -0.086 / +0.016 (unchanged).

In `lanes.floor.txt` (net minus ladder across 409,600 boards, IMPs, plain /
PD), move totals are "net acts, ladder passes" 38,920 boards, +50,203 /
+4,987, +0.1226 plain per board, 73% of plain worth (was 39,296, +51,317 /
+6,092); "net passes, ladder acts" 25,895, +7,339 / +48,966 (was 25,761,
+7,276 / +48,758); and "net bids, ladder doubles" 3,985, +6,290 / +5,796 (was
3,992, +6,326 / +5,843). By phase, plain per board is defensive +0.0985 (was
+0.1013) and competitive +0.0693 (unchanged: both flips are defensive). Call
pairs showing the flips are the net's three-level bids against a ladder pass:
`3♥` 4,855 boards (+5,527 / -1,085; was 4,942, +5,871 / -768), `3♠` 3,102
(+4,855 / -5; was 3,173, +4,968 / +112), `3♦` 3,494 (+4,005 / +519; was
3,515, +4,186 / +710), and `3♣` 2,569 (+2,957 / +755; was 2,655, +3,143 /
+970), together +17,344 plain (was +18,168). On the other side, where the
ladder now bids and the net passes, the net still leads on both scorers:
ladder `3♣` vs net pass 845 (+424 / +1,967; new to the listed pairs), `3♦`
943 (+582 / +1,956; was 918, +543 / +1,886), `3♥` 1,209 (+987 / +2,944; was
1,195, +977 / +2,920), and `3♠` 1,809 (+948 / +4,179; was 1,793, +1,013 /
+4,241). Still the largest on plain are net `X` vs ladder pass 6,470 (+7,366
/ -1,226, unchanged); the `3♥` and `3♠` pairs above; net `4♠` vs ladder pass
1,560 (+4,348 / +3,066); net `2♠` vs ladder pass 2,809 (+4,073 / +1,323);
the `3♦` pair above; and "net passes, ladder doubles" 5,113 (+3,603 /
+12,451). Where the ladder wins plain most: ladder `3NT` vs net pass 1,169
(-1,019 / +2,548), ladder `4♠` vs net pass 1,994 (-808 / +1,709), ladder `4♥`
vs net `3♥` 928 (-563 / +220), ladder `6♠` vs net pass 74 (-496 / -481),
ladder `4♠` vs net `2♠` 558 (-494 / +252), and ladder `2♥` vs net `1NT` 259
(-471 / -633).

BBA-facing `instinct` buckets kept their order through the top sixteen on
plain (#14 and #15 now tie at -2,390): #1 Constructive / book / opening
-26,490 (was -27,148), #2 Defensive / book / round-1 -20,037 (was -20,267),
and #3 Competitive / book / round-1 -18,408 (unchanged); Defensive / floor#4
moved most, round-1 to -9,734 (was -10,275) and round-2 to -9,669 (was
-10,000). `shipping` buckets are unchanged (#1 -9,938, #2 -8,055, #3 -7,987).
The `1x (X) 1y -` node owed a count on this anchor (jdh8, 2026-12-16,
[bba-gap-campaign.md](../bba-gap-campaign.md)): boards whose first divergence
is opener's rebid there are 141 on `instinct` (+16 plain / -60 PD IMPs) and
129 on `shipping` (+1 / +41), all `book+rb`. That is under the n >= 300
bucket floor and flat on plain, so there is no shadow table and the flag is
closed. What comes next is the overcaller's answer to the preempt advance,
which is unauthored: in the A/B partner passed the advance on 53% of the `p9`
boards and that class lost. The three-level bids against a pass (+17,344
plain together) remain the largest plain worth; `X` vs pass stays PD-negative
and is not a clean lead.

## The tenth worklist (`d7975402`, read 2026-12-17)

Snapshot `ab-results/anchor/2026-12-16-d7975402/` (pueue 3 `anchor-d7975402`,
`scripts/anchor.sh`, seed 1783375064, 409,600 boards per arm across cells
`none` and `both` at 204,800 each, 100.00% replay, 0 mismatches, 43 minutes,
0 new DD tables; `d7975402` is the unsigned twin of `471048e5`) carries no
bidding default changes since the ninth anchor `b8a0adab`. What changed is
the harness: `3ca1dfb8` (the declared BBA book is told our own `1NT` defense)
and `471048e5` (it reads EPBot's answers to our `1NT` overcall as plain
Lebensohl). It is the first row after series break 11 (rule 11 of
[bba-gap-campaign.md](../bba-gap-campaign.md)) and carries both changes. In
the paired window against `2026-12-16-b8a0adab` (`window.sh`, 95% CI, `none`
/ `both`), `shipping` scored plain -0.0005 +-0.0004 / -0.0004 +-0.0005 on 85
/ 65 boards (-106 / -72 IMPs) and PD -0.0005 +-0.0005 / -0.0001 +-0.0006
(-105 / -25 IMPs). The label reads `loss` at `none` on both scorers and
non-inferior at `both`, with every lower bound above -0.002. All 150 boards
start with our overcall of their `1NT`: `(1NT) 2♣` 53, `2♦` 49, `2♠` 35, and
`2♥` 13. It is the size of the break, a protocol change rather than a
regression: the same changes measured alone on fresh seeds were non-inferior
16/16 each with plain near zero. For comparison, the contaminated
`2026-12-16-91533ec3` snapshot, taken midway in an earlier harness rewrite,
moved `shipping` -0.0004 / -0.0005 on 57 / 44 boards. On `instinct` (the
ladder `american_instinct()`), 2 / 2 boards moved: plain +0.0001 +-0.0002 /
+0.0001 +-0.0002 (+23 / +26 IMPs) and PD +0.0001 / +0.0001, non-inferior in
all four cells. The net floor's paired worth over the ladder is +0.167 /
+0.164 (unrounded +0.1672 / +0.1640), from +0.168 / +0.164 (+0.1678 /
+0.1644), on 86,208 divergent boards (was 86,245); by `none` / `both` cell,
plain is +0.1864 +-0.0116 at 22.21% fired and +0.1480 +-0.0142 at 19.88%, and
PD is +0.1379 +-0.0130 / +0.1902 +-0.0161. Since the `bc64fc7a` baseline
(+0.389 / +0.466), 57% / 65% is closed, unchanged; the 0.0006 / 0.0004 drop
is the break, not ladder progress. Pooled scores against BBA are `instinct`
-0.399 / -0.303 (unchanged) and `shipping` -0.086 / +0.015 (was -0.086 /
+0.016).

In `lanes.floor.txt` (net minus ladder across 409,600 boards, IMPs, plain /
PD), move totals are "net acts, ladder passes" 38,893 boards, +50,003 /
+4,872, +0.1221 plain per board, 73% of plain worth (was 38,920, +50,203 /
+4,987); "net passes, ladder acts" 25,885, +7,336 / +48,934 (was 25,895); and
"net bids, ladder doubles" 3,985, +6,290 / +5,796 (unchanged). By phase,
plain per board is defensive +0.0980 (was +0.0985) and competitive +0.0693
(unchanged). Largest pairs on plain are net `X` vs ladder pass 6,449 (+7,316
/ -1,207); net `3♥` vs ladder pass 4,847 (+5,483 / -1,113); `3♠` 3,085
(+4,858 / +22); `4♠` 1,563 (+4,364 / +3,091); `2♠` 2,819 (+4,038 / +1,272);
`3♦` 3,500 (+4,001 / +509); `3♣` 2,576 (+2,928 / +705); and "net passes,
ladder doubles" 5,118 (+3,606 / +12,451). Together, the four three-level bids
against a pass are +17,270 plain (was +17,344). Where the ladder wins plain
most: ladder `3NT` vs net pass 1,169 (-1,019 / +2,548), ladder `4♠` vs net
pass 1,995 (-820 / +1,700), ladder `4♥` vs net `3♥` 928 (-563 / +220), ladder
`6♠` vs net pass 74 (-496 / -481), ladder `4♠` vs net `2♠` 558 (-494 / +252),
and ladder `2♥` vs net `1NT` 259 (-471 / -633).

BBA-facing `instinct` buckets kept their top order: #1 Constructive / book /
opening -26,491, #2 Defensive / book / round-1 -19,993 (was -20,037), and #3
Competitive / book / round-1 -18,408. On `shipping`, #1 is -9,937, #2 is
-8,055, and #3 is -7,987; Defensive / book / round-2 moved from -1,106 to
-1,084. Floor rule numbers in the bucket names shifted (`floor#83` is now
`floor#90`) because new ladder rules were inserted; compare buckets by
content. This snapshot predates `preempt_advance_rebid = Some(2)` (flipped
2026-12-17) and four measured ladder lanes (`overcall_raise_fit`,
`two_level_fit`, `passed_opening_double_floor`, and `responder_preference`),
whose A/Bs were read the same day. The next anchor measures whatever of those
is flipped. The three-level bids against a pass remain the largest plain
worth; `X` vs pass stays PD-negative.

## The eleventh worklist (`0a893d26`, read 2026-12-18)

Snapshot `ab-results/anchor/2026-12-17-0a893d26/` ran via `scripts/anchor.sh`
as pueue 3 (`anchor-0a893d26`) on seed 1783375064: 409,600 boards per arm
(cells none and both, 204,800 each), 100.00% replay, 0 mismatches, 37 minutes,
and 1 new DD table. Since the tenth anchor `d7975402`, four ladder defaults
flipped: `preempt_advance_rebid = Some(2)`, `overcall_raise_fit = Some(10)`,
`passed_opening_double_floor = Some(18)`, and `responder_preference = Some(0)`.
In the paired window against `2026-12-16-d7975402` (`window.sh`, 95% CI,
none / both), instinct (`american_instinct()`) gained +0.0038 +-0.0012 /
+0.0045 +-0.0016 plain on 553 / 532 boards (+776 / +926 IMPs) and
+0.0031 +-0.0013 / +0.0027 +-0.0016 PD (+630 / +547 IMPs), a win in all four.
The four knobs' own A/Bs sum to +0.0037 / +0.0046 plain in those cells.
Shipping (`american()`) moved on 0 / 0 boards, byte-identical.

The learned net floor's paired worth over the ladder is +0.163 / +0.161 plain
/ PD (unrounded +0.1631 / +0.1612), down from +0.167 / +0.164 (+0.1672 /
+0.1640), on 85,791 divergent boards (was 86,208). By none / both cell, plain
is +0.1827 +-0.0116 at 22.11% fired and +0.1434 +-0.0142 at 19.78%, and PD is
+0.1348 +-0.0129 / +0.1876 +-0.0161. Against the `bc64fc7a` baseline (+0.389 /
+0.466), 58% / 65% is closed (was 57% / 65%). In `lanes.floor.txt` (net minus
ladder, plain / PD IMPs), "net acts, ladder passes" is 38,574 boards at
+48,446 / +3,601 (+0.1183 plain per board, 73% of the plain worth; was 38,893,
+50,003 / +4,872), "net passes, ladder acts" is 25,852 boards at +7,226 /
+48,890 (was 25,885), and "net bids, ladder doubles" is 3,865 boards at +6,161
/ +5,815 (was 3,985, +6,290 / +5,796). By phase in plain IMPs per board,
defensive is +0.0962 (was +0.0980) and competitive is +0.0669 (was +0.0693).
The largest plain pairs for net call vs ladder pass (boards, plain / PD) are
`X` (6,532, +7,320 / -1,068), `3♥` (4,740, +5,210 / -1,290), `3♠` (2,929,
+4,603 / -33), `4♠` (1,553, +4,340 / +3,073), `2♠` (2,799, +3,935 / +1,132),
`3♦` (3,420, +3,800 / +402), and `3♣` (2,520, +2,834 / +706); "net passes,
ladder doubles" is 5,007 boards at +3,427 / +12,189. The four three-level bids
against a pass sum to +16,447 plain (was +17,270). Where the ladder wins plain
most (net minus ladder): ladder `3NT` vs net pass (1,172, -1,018 / +2,552),
ladder `4♠` vs net pass (2,023, -765 / +1,778), ladder `4♥` vs net `3♥` (927,
-558 / +232), ladder `6♠` vs net pass (74, -496 / -481), ladder `4♠` vs net
`2♠` (558, -494 / +252), and ladder `2♥` vs net `1NT` (259, -471 / -633).

Against BBA, pooled scores (plain / PD) are -0.389 / -0.296 for instinct (was
-0.399 / -0.303) and -0.086 / +0.015 for shipping (unchanged). In the
BBA-facing instinct buckets, the top order is unchanged in net plain IMPs:
#1 Constructive / book / opening at -26,030 (was -26,491), #2 Defensive /
book / round-1 at -19,149 (was -19,993), and #3 Competitive / book / round-1
at -18,100 (was -18,408). Shipping's own top three are unchanged at -9,937,
-8,055 and -7,987. Rule numbers in bucket names shifted again (`floor#90` is
now `floor#96`) because new ladder rules were inserted; compare buckets by
content.

The four three-level bids against a pass remain the largest plain worth over
the ladder, while `X` against a pass stays PD-negative. This snapshot predates
the default-off lanes authored 2026-12-17; a flip of
`overcall_raise_fit_not_vulnerable` (proposed to jdh8 2026-12-18) would owe
another anchor.

## The twelfth worklist (`3b7459de`, read 2026-12-18)

Snapshot `ab-results/anchor/2026-12-18-170bb741/` (the directory and pueue
label carry `170bb741`, the unsigned twin of `3b7459de` on the same tree) ran
via `scripts/anchor.sh` as pueue 11 (`anchor-170bb741`) on seed 1783375064:
409,600 boards per arm (cells none and both, 204,800 each), 100.00% replay, 0
mismatches, 38 minutes, and 20 new DD tables. Since the eleventh anchor
`0a893d26`, one ladder default flipped: `overcall_raise_fit_not_vulnerable =
Some(9)` (advancer raises partner's two-level overcall to three on nine known
trumps when not vulnerable), alongside the no-knob fix `1508e2e5` (the passed
XYZ game force at `1m (X) 1♠ - 1NT - 2♦ - 2NT -`) and the four default-off
lanes authored 2026-12-17. In the paired window against `2026-12-17-0a893d26`
(`window.sh`, 95% CI), instinct at none moved on 1,050 boards (0.51%) for
+0.0057 +-0.0017 plain (+1,159 IMPs, a win) and -0.0017 +-0.0018 PD (-342 IMPs,
inconclusive), and on 0 boards at both (the split is not-vulnerable only);
pooled over the two cells the window is +0.0028 plain / -0.0008 PD. Shipping
moved on 0 / 0 boards, byte-identical, confirming that the XYZ fix and the off
lanes moved nothing on this seed in either arm. The knob's own A/B
(`overcall-raise-fit-split`, 819,200 boards on another seed) read +0.0037
+-0.0008 plain / -0.0040 +-0.0009 PD at none on 0.52% of boards: same reach,
with this seed kinder on both scorers by about two standard errors.

The net floor's paired worth over the ladder is +0.160 / +0.162 plain / PD
(unrounded +0.1603 / +0.1621), from +0.163 / +0.161 (+0.1631 / +0.1612), on
85,731 divergent boards (was 85,791). By cell none / both, plain is +0.1771
+-0.0116 at 22.08% fired (was +0.1827 at 22.11%) and +0.1434 +-0.0142 at 19.78%
(unchanged); PD is +0.1366 +-0.0129 (was +0.1348) and +0.1876 +-0.0161
(unchanged). Against the `bc64fc7a` baseline (+0.389 / +0.466), 59% / 65% is
closed (was 58% / 65%). Plain worth fell and PD worth rose by the window's
amounts: the nine-trump raise buys plain and gives a little back on PD.

In `lanes.floor.txt` (net minus ladder, plain / PD IMPs), "net acts, ladder
passes" is 38,087 boards at +47,514 / +3,267 (+0.1160 plain per board, 72% of
the plain worth; was 38,574 at +48,446 / +3,601), "net passes, ladder acts" is
26,268 at +7,085 / +49,635 (was 25,852 at +7,226 / +48,890), and "net bids,
ladder doubles" is 3,865 at +6,161 / +5,815 (unchanged). By phase, plain per
board is defensive +0.0934 (was +0.0962) and competitive +0.0669 (unchanged).
The largest net-call-vs-ladder-pass pairs (boards, plain / PD) are `X` (6,536,
+7,326 / -1,078), `3♥` (4,637, +5,035 / -1,332), `3♠` (2,866, +4,493 / -17),
`4♠` (1,554, +4,332 / +3,064), `2♠` (2,777, +3,870 / +1,122), `3♦` (3,268,
+3,419 / +244), and `3♣` (2,354, +2,611 / +590), alongside "net passes, ladder
doubles" (5,008 at +3,425 / +12,189). The four three-level bids against a pass
sum to +15,558 plain (was +16,447; +17,270 before that). The mirror image grew:
net pass against the ladder's three-level bid is now `3♠` on 1,943 boards at
+925 / +4,369 (was 1,806 at +941 / +4,164), `3♥` on 1,318 at +946 / +2,953 (was
1,208 at +993 / +2,950), `3♦` on 985 at +528 / +1,905 (was 942 at +580 /
+1,940), and `3♣` on 833 at +409 / +1,922. Where the ladder wins plain most
(net minus ladder): ladder `3NT` vs net pass (1,174, -1,018 / +2,557), ladder
`4♠` vs net pass (2,050, -728 / +1,862), ladder `4♥` vs net `3♥` (927, -558 /
+232), ladder `6♠` vs net pass (74, -496 / -481), ladder `4♠` vs net `2♠` (558,
-494 / +252), and ladder `2♥` vs net `1NT` (259, -471 / -633).

Against BBA, pooled plain / PD scores are instinct -0.385 / -0.298 (was -0.389
/ -0.296) and shipping -0.086 / +0.015 (unchanged). By cell none / both,
instinct is plain -0.4200 / -0.3495 and PD -0.2299 / -0.3662; shipping is plain
-0.0932 / -0.0794 and PD +0.0231 / +0.0078. The BBA-facing instinct buckets
keep their top order in net plain IMPs: #1 Constructive / book / opening
-25,614 (was -26,030), #2 Defensive / book / round-1 -18,549 (was -19,149), and
#3 Competitive / book / round-1 -17,973 (was -18,100). Shipping's top three are
unchanged at -9,937, -8,055, and -7,987.

The worklist order does not change: the three-level bids against a pass remain
the largest plain worth over the ladder, and `X` against a pass remains
PD-negative. This snapshot predates `nt_overcall_stayman_doubled` turning on
(`3cb0b912`, 2026-12-18), which moves both arms, so the next anchor carries it.

## The thirteenth worklist (`3eea7fdd`, read 2026-12-19)

Snapshot `ab-results/anchor/2026-12-18-0965d3b0/` (the directory carries
`0965d3b0`, the unsigned twin of `3eea7fdd` on the same tree) ran via
`scripts/anchor.sh` as pueue 0 (`anchor-xyz-minor-slam`) on seed 1783375064:
409,600 boards per arm (cells none and both, 204,800 each), 100.00% replay, 0
mismatches, 40 minutes, and 5 new DD tables. Since the twelfth anchor
`3b7459de`, two defaults flipped, and unlike the last several windows both move
both arms (`american()` ships them too): `defense.nt_overcall_stayman_doubled =
true` (`3cb0b912`, systems on after they double the Stayman of our 1NT
overcall, `(1t) 1NT - 2♣ (X)`) and `rebid.xyz_minor_slam = true` (`92517075`,
responder places 6m in opener's minor after XYZ's 2♦ game force). No
ladder-only default flipped in this window. In the paired window against
`2026-12-18-170bb741` (`window.sh`, 95% CI, cells none / both), instinct
(`american_instinct()`) moved on 72 / 76 boards for +0.0016 +-0.0007 / +0.0021
+-0.0009 plain (+336 / +430 IMPs) and +0.0013 +-0.0007 / +0.0018 +-0.0009 PD
(+274 / +365 IMPs), all four labeled `win` by the reader. Shipping
(`american()`) moved on 45 / 50 boards for +0.0007 +-0.0005 / +0.0008 +-0.0007
plain (+135 / +159 IMPs) and +0.0006 +-0.0006 / +0.0008 +-0.0007 PD (+133 /
+154 IMPs), also all four labeled `win`: the first window since series break 11
in which shipping moves for a bidding reason. The flips' own A/Bs predicted it:
XYZ read +0.0005 +-0.0003 / +0.0007 +-0.0003 plain on both arms (819,200 boards
a cell, another seed), and the Stayman flip was expected to add about +0.0001
to +0.0002 on shipping and +0.0009 to +0.0011 on instinct, summing to about
+0.0006 to +0.0009 shipping and +0.0014 to +0.0018 instinct, which the window
matches. The window's worst boards on both arms are XYZ 6m placements that go
down (for example `1♦ - 1♥ - 1♠ - 2♦ - 2NT - 6♦` against 3NT, -10 to -13 IMPs
each, seven of the eight worst), i.e. the slam's ordinary variance, not a new
leak.

The net floor's paired worth over the ladder is +0.159 / +0.161 plain / PD
(unrounded +0.1591 / +0.1612), from +0.160 / +0.162 (+0.1603 / +0.1621), on
85,663 divergent boards (was 85,731). By cell none / both, plain is +0.1761
+-0.0116 at 22.06% fired (was +0.1771 at 22.08%) and +0.1421 +-0.0142 at 19.76%
(was +0.1434 at 19.78%); PD is +0.1358 +-0.0129 (was +0.1366) and +0.1865
+-0.0161 (was +0.1876). Against the `bc64fc7a` baseline (+0.389 / +0.466), 59%
/ 65% is closed (unchanged). Worth fell by about 0.001 on both scorers because
the Stayman flip is worth more to the ladder than to the net (the ladder used
to pass or flounder there), while XYZ is worth the same to both.

In `lanes.floor.txt` (net minus ladder, plain / PD IMPs), "net acts, ladder
passes" is 38,017 boards at +47,049 / +2,910 (+0.1149 plain per board, 72% of
the plain worth; was 38,087 at +47,514 / +3,267), "net passes, ladder acts" is
26,270 at +7,089 / +49,647 (was 26,268 at +7,085 / +49,635), and "net bids,
ladder doubles" is 3,865 at +6,161 / +5,815 (unchanged). By phase, plain per
board is defensive +0.0922 (was +0.0934) and competitive +0.0669 (unchanged).
The largest net-call-vs-ladder-pass pairs (boards, plain / PD) are `X` (6,536,
+7,326 / -1,078, unchanged), `3♥` (4,639, +5,024 / -1,353), `3♠` (2,868, +4,494
/ -21), `4♠` (1,554, +4,332 / +3,064), `2♠` (2,758, +3,706 / +958; was 2,777,
+3,870 / +1,122), `3♦` (3,267, +3,411 / +249), and `3♣` (2,354, +2,611 / +590),
alongside "net passes, ladder doubles" (5,009 at +3,429 / +12,198). The four
three-level bids against a pass sum to +15,540 plain (was +15,558). The mirror
image (net pass against the ladder's three-level bid) is unchanged: `3♠` on
1,943 boards at +925 / +4,369, `3♥` on 1,318 at +946 / +2,953, `3♦` on 985 at
+528 / +1,905, and `3♣` on 833 at +409 / +1,922. Where the ladder wins plain
most (net minus ladder): ladder `3NT` vs net pass (1,174, -1,018 / +2,557),
ladder `4♠` vs net pass (2,051, -728 / +1,865), ladder `4♥` vs net `3♥` (931,
-589 / +211), ladder `6♠` vs net pass (74, -496 / -481), ladder `4♠` vs net
`2♠` (558, -494 / +252), and ladder `2♥` vs net `1NT` (259, -471 / -633).

Against BBA, pooled plain / PD scores are instinct -0.382 / -0.295 (was -0.385
/ -0.298) and shipping -0.085 / +0.017 (was -0.086 / +0.015). By cell none /
both, instinct is plain -0.4172 / -0.3460 and PD -0.2277 / -0.3632; shipping is
plain -0.0921 / -0.0782 and PD +0.0241 / +0.0089. The BBA-facing instinct
buckets keep their top order in net plain IMPs: #1 Constructive / book /
opening -25,430 (was -25,614), #2 Defensive / book / round-1 -18,141 (was
-18,549), and #3 Competitive / book / round-1 -17,921 (was -17,973). Shipping's
top three are now -9,921 (Constructive / book / opening, was -9,937), -8,055
(Competitive / book / round-1, unchanged), and -7,567 (Constructive / book /
round-2, was -7,987; the XYZ placements live here).

The worklist order does not change: the three-level bids against a pass remain
the largest plain worth over the ladder, and `X` against a pass remains
PD-negative. This snapshot predates the nine default-off ladder knobs authored
2026-12-18 (six A/Bs queued as pueue 3-8); the next anchor carries whichever of
them flips.

## The fourteenth worklist (`34b72969`, read 2026-12-21)

Snapshot `ab-results/anchor/2026-12-20-c8cfeb83/` (the directory carries
`c8cfeb83`, the unsigned twin of `34b72969` on the same tree) ran via
`scripts/anchor.sh` as pueue 15 (`anchor-six-flips`) on seed 1783375064:
409,600 boards per arm (cells none and both, 204,800 each), 100.00% replay, 0
mismatches, 36 minutes, and 16 new DD tables. Since the thirteenth anchor
`3eea7fdd`, six ladder-only defaults flipped. In `42b1ae9c`:
`advance_one_level = Some(5)` (the advancer's new suit at the one level on
five cards, e.g. `(1♦) 1♥ - 1♠`), `three_level_overcall_six = Some(9)` and
`three_level_jump_overcall = Some(7)` (fourth-seat three-level overcalls over
RHO's two-level response), and `reopening_double_floor = Some(15)` (opener's
reopening double at the three level). In `34b72969`:
`passed_opening_double_high_length = Some(3)` (no takeout double of their bid
on four cards of it after `1x - -`) and `overcall_raise_fit_support = Some(4)`
(the raise of partner's two-level overcall needs four trumps of our own). Also
in the window but inert at the defaults: the six-card jump's `1NT` exception
(`e98b4c0f`) and one default-off knob (`advance_one_level_four_support`,
`eec6c676`). None of these moves `american()`: the two identity runs
`smoke-four-flips` and `smoke-two-flips` read IDENTICAL. In the paired window
against `2026-12-18-0965d3b0` (`window.sh`, 95% CI, cells none / both),
instinct (`american_instinct()`) moved on 903 / 617 boards for +0.0044
+-0.0016 / +0.0055 +-0.0018 plain (+895 / +1,132 IMPs), both labeled `win`,
and +0.0034 +-0.0018 (`win`) / +0.0018 +-0.0021 (`non-inferior`) PD (+694 /
+375 IMPs), pooled +0.0049 plain / +0.0026 PD. Shipping (`american()`) moved
on 0 / 0 boards, byte-identical. The flips' own A/Bs predicted it: summed
plain at none / both, the one-level advance read +0.0023 / +0.0025, the
nine-point six-card overcall +0.0009 / +0.0008, the seven-card jump +0.0002 /
+0.0002, the reopening double +0.0013 / +0.0006, the length cap +0.0003 /
+0.0008, and the raise's four trumps +0.0001 at none (not measured at both),
about +0.0051 / +0.0049 in all, which the window matches inside its interval.
The window's worst boards are the new bids themselves: three-level overcalls
over a two-level response that are doubled or that steer BBA into a making
contract (for example `- 1♦ - 2♦ 3♣ - - X` against their 3NT, -15) and
one-level advances that reach a failing slam (`1♦ 1♥ - 1♠ - 4♠ - 6♠ X`, -15);
no class of them was traced.

The net floor's paired worth over the ladder is +0.154 / +0.158 plain / PD
(unrounded +0.1539 / +0.1585), from +0.159 / +0.161 (+0.1591 / +0.1612), on
85,292 divergent boards (was 85,663). By cell none / both, plain is +0.1715
+-0.0115 at 21.89% fired (was +0.1761 at 22.06%) and +0.1363 +-0.0142 at
19.76% (was +0.1421 at 19.76%); PD is +0.1324 +-0.0129 (was +0.1358) and
+0.1846 +-0.0161 (was +0.1865). Against the `bc64fc7a` baseline (+0.389 /
+0.466), 60% / 66% is closed (was 59% / 65%). Worth fell by 0.005 plain and
0.003 PD: the six flips are ladder gains the net already had.

In `lanes.floor.txt` (net minus ladder, plain / PD IMPs), "net acts, ladder
passes" is 37,376 boards at +45,073 / +1,624 (+0.1100 plain per board, 72% of
the plain worth; was 38,017 at +47,049 / +2,910), "net passes, ladder acts" is
26,356 at +7,297 / +50,056 (was 26,270 at +7,089 / +49,647), and "net bids,
ladder doubles" is 3,882 at +6,039 / +5,778 (was 3,865 at +6,161 / +5,815). By
phase, plain per board is defensive +0.0893 (was +0.0922) and competitive
+0.0646 (was +0.0669). The largest net-call-vs-ladder-pass pairs (boards,
plain / PD) are `X` (6,446, +6,887 / -1,203; was 6,536, +7,326 / -1,078), `3♥`
(4,612, +4,890 / -1,443; was 4,639, +5,024 / -1,353), `3♠` (2,854, +4,476 /
-18), `4♠` (1,560, +4,339 / +3,059), `2♠` (2,724, +3,641 / +939), `3♦` (3,195,
+3,254 / +150; was 3,267, +3,411 / +249), and `3♣` (2,314, +2,527 / +498; was
2,354, +2,611 / +590), alongside "net passes, ladder doubles" (5,030 at +3,441
/ +12,291). The four three-level bids against a pass sum to +15,147 plain (was
+15,540). The one-level advance shows in `1♠` against a pass: 1,414 boards at
+1,219 / +101 (was 1,783 at +1,543 / +122). The mirror image (net pass against
the ladder's three-level bid) grew in the minors and shrank in the majors:
`3♠` on 1,826 boards at +941 / +4,174 (was 1,943 at +925 /
+4,369), `3♥` on 1,224 at +1,053 / +3,026 (was 1,318 at +946 / +2,953), `3♦`
on 1,000 at +586 / +2,057 (was 985 at +528 / +1,905), and `3♣` on 961 at +451
/ +2,105 (was 833 at +409 / +1,922). Where the ladder wins plain most (net
minus ladder): ladder `3NT` vs net pass (1,181, -1,070 / +2,513), ladder `4♠`
vs net pass (2,055, -760 / +1,841), ladder `4♥` vs net `3♥` (934, -594 /
+213), ladder `4♠` vs net `2♠` (566, -549 / +208), ladder `2♥` vs net `1NT`
(259, -471 / -633), and ladder `6♠` vs net pass (76, -469 / -454).

Against BBA, pooled plain / PD scores are instinct -0.372 / -0.290 (was -0.382
/ -0.295) and shipping -0.085 / +0.017 (unchanged, byte-identical). By cell
none / both, instinct is plain -0.4085 / -0.3346 and PD -0.2206 / -0.3592;
shipping is plain -0.0921 / -0.0782 and PD +0.0241 / +0.0089. In net plain
IMPs, the BBA-facing instinct buckets swap #2 and #3: #1 Constructive / book /
opening -24,752 (was -25,430), #2 Competitive / book / round-1 -17,657 (was #3
at -17,921), and #3 Defensive / book / round-1 -17,548 (was #2 at -18,141).
Shipping's top three are unchanged: -9,921, -8,055, and -7,567.

The worklist order does not change: the three-level bids against a pass remain
the largest plain worth over the ladder, and `X` against a pass remains
PD-negative. Two more ladder values have since read as wins and are proposed
to jdh8, not flipped: `three_level_jump_overcall = Some(6)` (A/B
`three-level-jump-six`, plain win 4/4) and
`passed_opening_double_high_floor_vulnerable = Some(20)` (A/B
`passed-opening-double-joint`, plain win 2/2); the next anchor carries
whichever of them flips.

## The fifteenth worklist (`a2ca0873`, read 2026-12-21)

Snapshot `ab-results/anchor/2026-12-21-6b03dad5/` (the directory carries
`6b03dad5`, the unsigned twin of `a2ca0873` on the same tree) ran via
`scripts/anchor.sh` as pueue 24 (`anchor-three-flips`) on seed 1783375064:
409,600 boards per arm (cells none and both, 204,800 each), 100.00% replay, 0
mismatches, 35 minutes, and 16 new DD tables. Since the fourteenth anchor
`34b72969`, three ladder-only defaults flipped, all in `529a1c6e`:
`three_level_jump_overcall = Some(6)` (from `Some(7)`; the fourth-seat
three-level jump overcall over RHO's two-level response on six cards),
`passed_opening_double_high_floor_vulnerable = Some(20)` (after `1x - -`, a
vulnerable opener needs 20 HCP to double their bid at the two level or
higher), and `advance_one_level_four_support = Some(1)` with
`advance_one_level_four_hcp = 9` (the advancer's four-card new suit at the
one level, e.g. `(1♦) 1♥ - 1♠`, on 9+ HCP). Also in the window, inert at the
defaults: `passed_opening_double_high_floor_short` (`a2ca0873`, default
`None`). None moves `american()`: identity run `smoke-three-flips` read
IDENTICAL. In the paired window against `2026-12-20-c8cfeb83` (`window.sh`,
95% CI, cells none / both), instinct (`american_instinct()`) moved on 191 /
266 boards for +0.0006 +-0.0009 / +0.0006 +-0.0013 plain (+124 / +132 IMPs),
both labeled `non-inferior`, and -0.0000 +-0.0010 / +0.0013 +-0.0015 PD (-10
/ +259 IMPs), both `non-inferior`; pooled +0.0006 plain / +0.0006 PD.
Shipping (`american()`) moved on 0 / 0 boards, byte-identical. The flips' own
A/Bs (3,276,800 boards a cell) read, plain at none / both: the six-card jump
+0.0005 / +0.0005, the vulnerable floor nothing at none (it binds only while
we are vulnerable) and +0.0002 at both, and the four-card advance +0.0002 /
+0.0002, about +0.0007 / +0.0009 in all. The window matches inside its
interval, but at 204,800 boards a cell it cannot resolve a gain this small:
the A/Bs are the evidence, and the anchor only confirms nothing broke. The
window's worst boards are the new six-card jumps over a two-over-one
response: one keeps BBA out of a failing grand slam and in a making small
slam (`1♠ - 2♣ 3♥ 4♦ - 5♦ - 6♦` against their `7♦`, -14 at none and -16 at
both), others are doubled (`1♦ - 2♣ 3♥ X`, -12; `1♥ - 2♦ 3♠ - - X`, -15);
and one passed-out `1♠ - - 2♥ - - -` where the 20-point floor stops a double
that reached `4♠` doubled making (-15; opener holds 19 HCP and a singleton
heart, the hand the short-holding exception restores). No class was traced.

The net floor's paired worth over the ladder is +0.153 / +0.158 plain / PD
(unrounded +0.1533 / +0.1579), from +0.154 / +0.158 (+0.1539 / +0.1585), on
85,492 divergent boards (was 85,292). By cell none / both, plain is +0.1709
+-0.0115 at 21.94% fired (was +0.1715 at 21.89%) and +0.1357 +-0.0142 at
19.81% (was +0.1363 at 19.76%); PD is +0.1324 +-0.0129 (was +0.1324) and
+0.1834 +-0.0161 (was +0.1846). Against the `bc64fc7a` baseline (+0.389 /
+0.466), 60.6% / 66.1% is closed (was 60.4% / 66.0%). Worth fell by 0.0006
plain and 0.0006 PD while the divergent boards rose by 200: the six-card jump
is a ladder bid the net does not make.

In `lanes.floor.txt` (net minus ladder, plain / PD IMPs), "net acts, ladder
passes" is 37,288 boards at +44,843 / +1,297 (+0.1095 plain per board, 71% of
plain worth; was 37,376 at +45,073 / +1,624), "net passes, ladder acts" is
26,616 at +7,297 / +50,158 (was 26,356 at +7,297 / +50,056), and "net bids,
ladder doubles" is 3,875 at +6,029 / +5,746 (was 3,882 at +6,039 / +5,778).
By phase, plain per board is defensive +0.0886 (was +0.0893) and competitive
+0.0647 (was +0.0646). The largest net-call-vs-ladder-pass pairs (boards,
plain / PD) are `X` (6,452, +6,924 / -1,212; was 6,446, +6,887 / -1,203),
`3♥` (4,613, +4,886 / -1,458; was 4,612, +4,890 / -1,443), `3♠` (2,851,
+4,470 / -17), `4♠` (1,560, +4,339 / +3,059), `2♠` (2,713, +3,568 / +870;
was 2,724, +3,641 / +939), `3♦` (3,192, +3,238 / +134), and `3♣` (2,315,
+2,535 / +504), alongside "net passes, ladder doubles" (5,023 at +3,461 /
+12,284; was 5,030 at +3,441 / +12,291). The four three-level bids against a
pass sum to +15,129 plain (was +15,147). The four-card advance shows in net
`1♠` against ladder pass: 1,344 boards at +1,076 / +65 (was 1,414 at +1,219
/ +101). The six-card jump shows in the mirror image (net pass against ladder
three-level bid): `3♠` on 1,962 boards at +954 / +4,271 (was 1,826 at +941 /
+4,174), `3♥` on 1,302 at +1,034 / +3,021 (was 1,224 at +1,053 / +3,026),
`3♦` on 1,041 at +537 / +2,003 (was 1,000 at +586 / +2,057), and `3♣` on 961
at +451 / +2,105 (unchanged). Where the ladder wins plain most is unchanged
(net minus ladder): ladder `3NT` vs net pass (1,181, -1,070 / +2,513), ladder
`4♠` vs net pass (2,055, -760 / +1,841), ladder `4♥` vs net `3♥` (934, -594
/ +213), ladder `4♠` vs net `2♠` (569, -559 / +200), ladder `2♥` vs net `1NT`
(259, -471 / -633), and ladder `6♠` vs net pass (76, -469 / -454).

Against BBA, pooled plain / PD scores are instinct -0.370 / -0.288 (was
-0.372 / -0.290) and shipping -0.085 / +0.017 (unchanged, byte-identical). By
cell none / both, instinct is plain -0.4074 / -0.3331 and PD -0.2207 /
-0.3562 (auction-divergent 87% / 86%); shipping is plain -0.0921 / -0.0782
and PD +0.0241 / +0.0089 (divergent 84% / 83%). Instinct's BBA-facing buckets
keep their order in net plain IMPs: #1 Constructive / book / opening -24,766
(was -24,752), #2 Competitive / book / round-1 -17,633 (was -17,657), and #3
Defensive / book / round-1 -17,558 (was -17,548). Shipping's top three are
unchanged: -9,921, -8,055, and -7,567.

Worklist order does not change: three-level bids against a pass remain the
largest plain worth over the ladder, and `X` against a pass remains
PD-negative. Read the same day and proposed to jdh8, not flipped:
`passed_opening_double_high_floor_short = Some(1)` (A/B
`passed-opening-double-short`, plain win 2/2); the next anchor carries it if
it flips.

## The sixteenth worklist (`f2627ded`, read 2026-12-22)

Snapshot `ab-results/anchor/2026-12-21-e77719c3/` (the directory carries
`e77719c3`, the unsigned twin of `f2627ded` on the same tree) ran via
`scripts/anchor.sh` as pueue 29 (`anchor-two-ladder-flips`) on seed 1783375064:
409,600 boards per arm (cells none and both, 204,800 each), 100.00% replay, 0
mismatches, 35 minutes, and 10 new DD tables. Since the fifteenth anchor
`a2ca0873`, two ladder-only defaults flipped, both in `bfb24128`:
`passed_opening_double_high_floor_short = Some(1)` (after `1x - -` with their
live bid a suit at the two level, opener on a void or singleton in it is spared
the high floors; the 18-HCP base floor and the length cap still bind) and
`sandwich_overcall_five_vulnerable = Some(14)` (vulnerable, fourth seat after
`(1x) - (1y)` with our side silent, a five-card two-level overcall needs 14
HCP). Both bind only while we are vulnerable. Neither moves `american()`:
identity run `smoke-two-ladder-flips` read IDENTICAL. In the paired window
against `2026-12-21-6b03dad5` (`window.sh`, 95% CI), instinct
(`american_instinct()`) moved on 0 boards at none, as both flips predict, and
on 1,687 boards (0.82%) at both: plain +0.0030 +-0.0027 (+624 IMPs, `win`) and
PD +0.0099 +-0.0033 (+2,036 IMPs, `win`); pooled +0.0015 plain / +0.0050 PD.
Shipping (`american()`) moved on 0 / 0 boards, byte-identical. The flips' own
A/Bs (3,276,800 boards a cell for the short holding, 819,200 for the sandwich
floor) read, plain at none / both: short holding +0 / +0.00018 and sandwich
floor +0 / +0.0040, about +0.0042 at both. The window's +0.0030 +-0.0027
matches inside its interval; PD in the sandwich A/B was +0.0137 at both, and
the window's PD +0.0099 agrees in sign and size. The window's worst boards at
both (plain, for the change) are sandwich passes where the ladder used to
overcall: the `2♥` overcall that found the doubled `5♥` save over their `4♠`
(`1♦ - 1♠ 2♥ 2♠ 4♥ 4♠ - - 5♥ X`; the pass leaves them in `4♠`, -17), the
`2♦` overcall that kept them out of a making `6♣` (`- - - 1♥ - 1♠ 2♦ 3NT`,
-16), and a double in place of `2♣` that ended in `2♥` redoubled
(`1♦ - 1♥ X XX 1NT 2♥ X - - XX`, -16). No class was traced.

The net floor's paired worth over the ladder is +0.152 / +0.153 plain / PD
(unrounded +0.1517 / +0.1528), from +0.153 / +0.158 (+0.1533 / +0.1579), on
84,438 divergent boards (was 85,492). By cell none / both, plain is +0.1709
+-0.0115 at 21.94% fired (unchanged) and +0.1325 +-0.0141 at 19.29% (was
+0.1357 at 19.81%); PD is +0.1324 +-0.0129 (unchanged) and +0.1733 +-0.0159
(was +0.1834). Against the `bc64fc7a` baseline (+0.389 / +0.466), 61.0% / 67.2%
is closed (was 60.6% / 66.1%). Worth fell and the divergent boards fell by
1,054: the ladder now passes where the net passed, so the net's lead there
shrinks; that is the flips closing the gap from the ladder's side, as intended.

In `lanes.floor.txt` (net minus ladder, plain / PD IMPs), "net acts, ladder
passes" is 37,437 boards at +44,735 / +1,101 (+0.1092 plain per board; was
37,288 at +44,843 / +1,297), "net passes, ladder acts" is 25,512 at +6,635 /
+48,016 (was 26,616 at +7,297 / +50,158), and "net bids, ladder doubles" is
3,885 at +6,062 / +5,790 (was 3,875 at +6,029 / +5,746). By phase, plain per
board is defensive +0.0871 (was +0.0886) and competitive +0.0646 (was +0.0647).
The largest net-call-vs-ladder-pass pairs (boards, plain / PD) are `X` (6,460,
+6,900 / -1,225), `3♥` (4,612, +4,880 / -1,451), `3♠` (2,844, +4,496 / +29),
`4♠` (1,559, +4,326 / +3,044), `2♠` (2,744, +3,544 / +857), `3♦` (3,185, +3,215
/ +122), and `3♣` (2,314, +2,516 / +483), alongside "net passes, ladder
doubles" (5,071 at +3,482 / +12,367; was 5,023 at +3,461 / +12,284). The
sandwich floor's footprint shows in net pass against a ladder two-level bid:
`2♣` on 1,956 boards at +633 / +3,709 (was 2,397 at +1,151 / +4,817), `2♦` on
2,034 at +808 / +3,395 (was 2,417 at +1,038 / +3,937), `2♥` on 2,530 at -388 /
+3,513 (was 2,851 at -223 / +4,223), and `2♠` on 2,212 at +497 / +4,147 (was
2,298 at +403 / +4,288): 1,231 fewer boards, -819 plain and -2,501 PD of net
worth. Where the ladder wins plain most is unchanged: ladder `3NT` vs net pass
(1,181, -1,070 / +2,513) and ladder `4♠` vs net pass (2,064, -738 / +1,850).

Against BBA, pooled plain / PD scores are instinct -0.367 / -0.277 (was -0.370
/ -0.288) and shipping -0.085 / +0.017 (unchanged, byte-identical). By cell
none / both, instinct is plain -0.4074 / -0.3272 and PD -0.2207 / -0.3331
(auction-divergent 87% / 86%); shipping is plain -0.0921 / -0.0782 and PD
+0.0241 / +0.0089 (divergent 84% / 83%). Instinct's BBA-facing buckets keep
their order in net plain IMPs: #1 Constructive / book / opening -24,748 (was
-24,766), #2 Competitive / book / round-1 -17,633 (unchanged), and #3 Defensive
/ book / round-1 -17,602 (was -17,558). Shipping's top three are unchanged:
-9,921, -8,055, and -7,567.

Worklist order does not change: three-level bids against a pass remain the
largest plain worth over the ladder, and `X` against a pass remains
PD-negative. A/B `sandwich-overcall-16` (whether 14 and 15 HCP should also
pass) ran on the same queue and is read in its own commit; the next anchor
carries any flip it brings.

## The seventeenth worklist (`1a11529b`, read 2026-12-23)

Snapshot `ab-results/anchor/2026-12-23-d19fad2b/` (the directory carries
`d19fad2b`, the unsigned twin of `1a11529b` on the same tree) ran via
`scripts/anchor.sh` as pueue 19 (`anchor-balancing-flips`) on seed 1783375064:
409,600 boards per arm (cells none and both, 204,800 each), 100.00% replay, 0
mismatches, 37 minutes, and 21 new DD tables. Since the sixteenth anchor
`f2627ded`, five ladder-only defaults flipped, in three commits: in `d27bf96f`,
`overcall_raise_over_raise = Some(3)` (advancer raises partner's two-level
overcall to the three level over RHO's two of the opening suit, responder's
raise or opener's rebid, on three-card support; e.g. `(1♠) 2♥ (2♠) 3♥`) and
`free_notrump_suit_rebid = Some(6)` (opener rebids a six-card suit at the two
level over responder's free 1NT, e.g. `1♦ (1♠) 1NT - 2♦`); in `6d2416cf`,
`balancing_overcall_over_notrump_vulnerable = Some(6)` (vulnerable, the
two-level balancing overcall over `(1NT) - -` needs six cards) and
`balancing_double_over_raise = Some(11)` (the balancing double of
`(1M) - (2M) - -` on 11 HCP or more); and in `1a11529b`,
`opener_redouble = Some(19)` (opener redoubles `1x - - (X)` on 19 HCP or more).
Identity runs on `american()` (the shipping arm): `smoke-raise-and-rebid-flips`
and `smoke-opener-redouble-flip` read IDENTICAL, while `smoke-balancing-flips`
MOVED on 23 of 400,000 boards, all the advancer's first call over the net's own
double of `(1M) - (2M) - -` (the reader's give-back that
`balancing_double_over_raise` turns on). The shipping arm's own A/B for that
move, `balancing-double-over-raise-american` (pueue 20), was read later the
same day: plain non-inferior in all four cells with a small loss (-385 plain /
-204 PD IMPs on 148 boards of 6,553,600), so keep-or-revert is jdh8's. In the paired window
against `2026-12-21-e77719c3` (`window.sh`, 95% CI), instinct
(`american_instinct()`) moved on 911 boards (0.44%) at none and 1,203 (0.59%)
at both: plain +0.0061 +-0.0013 (+1,240 IMPs, `win`) / +0.0080 +-0.0019
(+1,636 IMPs, `win`), PD +0.0056 +-0.0015 (+1,150 IMPs, `win`) / +0.0133
+-0.0025 (+2,727 IMPs, `win`); pooled +0.0070 plain / +0.0095 PD. Shipping
(`american()`) moved on 10 / 3 boards: plain -0.0001 +-0.0002 (-12 IMPs) /
+0.0000 +-0.0001 (+4 IMPs) and PD +0.0001 +-0.0002 (+14) / +0.0001 +-0.0001
(+21), non-inferior in all four; every moved board is the advancer's answer to
the net's double of `(1M) - (2M) - -`, a three-level or two-level bid or a pass
where it used to jump to game (e.g. `1♠ - 2♠ - - X - 3♥` against the old `4♥`).
This is the first shipping move since the thirteenth anchor. The flips' own
A/Bs read, plain at none / both: raise over RHO's raise +0.0034 / +0.0034 (s4
plus the step to s3), six-card rebid +0.0004 / +0.0008, vulnerable balancing
overcall +0 / +0.0018, balancing double +0.0007 / -0.0000, and opener's
redouble +0.0001 / +0.0002, summing to about +0.0046 / +0.0062. The window's
+0.0061 +-0.0013 / +0.0080 +-0.0019 sits above both sums, at none just past the
interval's lower edge and at both inside it. The window's worst boards for the
change, in both cells, are all the raise over RHO's raise pushing the auction
to a doubled `4♥` or a doubled three-level minor: `1♠ 2♥ 2♠ 3♥ - 4♥ - - X`
(old: `1♠ 2♥ 2♠ - 3♠`, -15 at both), `1♠ - 1NT 2♥ 2♠ 3♥ X 4♥ - - X` (-14), and
`- - 1♥ 2♣ 2♥ 3♣ X` (old: they play `4♥`, -14). Two of the eight worst at
both and four at none follow opener's rebid of his suit after 1NT or a two-over-one, the
predicate's second form, which its own A/B already recorded as negative on
three-card support. No class was traced.

The net floor's paired worth over the ladder is +0.145 / +0.143 plain / PD
(unrounded +0.1447 / +0.1433), from +0.152 / +0.153 (+0.1517 / +0.1528), on
83,588 divergent boards (was 84,438; 850 fewer). By cell none / both, plain is
+0.1649 +-0.0115 at 21.77% fired (was +0.1709 at 21.94%) and +0.1245 +-0.0140
at 19.04% (was +0.1325 at 19.29%); PD is +0.1269 +-0.0129 (was +0.1324) and
+0.1597 +-0.0158 (was +0.1733). Against the `bc64fc7a` baseline (+0.389 /
+0.466), 62.8% / 69.2% is closed (was 61.0% / 67.2%). Worth fell because the
ladder now acts where the net acted (the raise, the rebid, the double, the
redouble) and passes where it passed (the five-card vulnerable balance).

In `lanes.floor.txt` (net minus ladder, plain / PD IMPs), "net acts, ladder
passes" is 36,162 boards at +42,516 / -1,148 (+0.1038 plain per board; was
37,437 at +44,735 / +1,101), "net passes, ladder acts" is 25,676 at +6,186 /
+46,748 (was 25,512 at +6,635 / +48,016), and "net bids, ladder doubles" is
3,971 at +5,951 / +5,696 (was 3,885 at +6,062 / +5,790). By phase, plain per
board is defensive +0.0809 (was +0.0871) and competitive +0.0637 (was +0.0646).
The largest net-call-vs-ladder-pass pairs (boards, plain / PD) are `X` (6,338,
+6,635 / -1,407; was 6,460, +6,900 / -1,225), `3♥` (4,444, +4,636 / -1,678; was
4,612, +4,880 / -1,451), `3♠` (2,841, +4,500 / +36), `4♠` (1,559, +4,326 /
+3,044, unchanged), `2♠` (2,665, +3,389 / +799), `3♦` (2,951, +2,587 / -517;
was 3,185, +3,215 / +122), and `3♣` (1,977, +1,968 / +76; was 2,314, +2,516 /
+483), alongside "net passes, ladder doubles" (5,242 at +3,337 / +12,351; was
5,071 at +3,482 / +12,367). The raise's footprint is the three-level pairs:
`3♥`, `3♦`, and `3♣` against a pass lose 739 boards and -1,420 plain / -1,273
PD of net worth between them. The vulnerable balance's footprint is net pass
against a ladder two-level bid: `2♣` on 1,891 boards at +512 / +3,354 (was
1,956 at +633 / +3,709), `2♦` on 1,977 at +574 / +2,926 (was 2,034 at +808 /
+3,395), `2♥` on 2,443 at -432 / +3,133 (was 2,530 at -388 / +3,513), and `2♠`
on 2,137 at +359 / +3,667 (was 2,212 at +497 / +4,147): 284 fewer boards, -537
plain and -1,684 PD of net worth. Where the ladder wins plain most is
unchanged: ladder `3NT` vs net pass (1,184, -1,062 / +2,529) and ladder `4♠` vs
net pass (2,064, -738 / +1,850).

Against BBA, pooled plain / PD scores are instinct -0.355 / -0.259 (was -0.367
/ -0.277) and shipping -0.085 / +0.017 (unchanged at this rounding; 13 boards
moved). By cell none / both, instinct is plain -0.3965 / -0.3132 and PD -0.2104
/ -0.3082 (auction-divergent 87% / 86%); shipping is plain -0.0920 / -0.0781
and PD +0.0244 / +0.0091 (divergent 84% / 83%). Instinct's BBA-facing buckets
keep their order in net plain IMPs: #1 Constructive / book / opening -23,682
(was -24,748), #2 Competitive / book / round-1 -16,935 (was -17,633), and #3
Defensive / book / round-1 -16,500 (was -17,602). Shipping's top three are
-9,900 (was -9,921), -8,055, and -7,567 (the last two unchanged).

Worklist order does not change: three-level bids against a pass remain the
largest plain worth over the ladder, and `X` against a pass remains
PD-negative. `balancing-double-over-raise-american` (pueue 20) is read
([balancing-double.md](balancing-double.md)): the advancer's give-back is the
leak, not the double; the next anchor carries jdh8's decision.

**Traced 2026-12-23.** The "net acts, ladder passes" boards (36,162) were
split by the role of the net's call (raise of partner's suit, own suit
again, new suit, double), its level, and what RHO and partner last did. The
largest classes, the first four after their opening by a hand that has not
acted: the double in the pass-out seat (1,105 boards, +1,700 / +193), the
three-level raise of partner's bid over RHO's bid (1,506, +1,650 / +613),
the four-level raise of the same (543, +1,562 / +732), the direct double
over RHO's bid facing a silent partner (1,577, +1,263 / -474), and opener's
reopening double (851, +1,106 / -266). Three
lanes with one auction shape each were authored and queued, all default
`None`: `overcall_raise_over_cue` (196 boards, +588 / +403) and
`overcall_raise_over_weak_two_raise` (119, +381 / +207) in
[overcall-raise-fit.md](overcall-raise-fit.md), and the pair
`balancing_double_over_weak_two` (134, +330 / -86) and
`balancing_double_over_three` (58, +218 / +34) in
[balancing-double.md](balancing-double.md). Left untraced: the direct double
of their three- and four-level openings (`(3M) X` 161 boards, +312 / -394;
`(4M) X` 76, +370 / +57), opener's reopening double, and the raises to game
over RHO's raise to game.

**Traced 2026-12-24.** The seventeenth worklist's untraced classes were read.
Where the net bids and the ladder passes on raises to game over RHO's
four-level bid: four level 326 boards, +1,209 / +800; five level over their
four-level bid 284, +958 / +735; the slice with one auction shape (a silent
hand raising partner's single bid of a major to four) is 126, +630 / +477.
The direct double of `(4♥)` / `(4♠)` is 76 boards, +370 / +57. Opener's
reopening double: one level 155 boards, +319 / +201; two level 297,
+166 / +134; three level 41, +74 / -114. Three lanes were authored and
queued, all default `None`: `overcall_raise_over_four` in
[overcall-raise-fit.md](overcall-raise-fit.md), `four_major_opening_double`
in [high-level-pass.md](high-level-pass.md), and `opener_reopening_double` in
[ladder-doubles.md](ladder-doubles.md). Left alone: the direct double of
their three-level openings (161 boards over a major, +312 / -394;
`three_level_double_floor` already priced it), the five-level raise, and the
two-level reopening double. The eighteenth anchor is queued as
`anchor-preempt-flips` at `2e3b172b` (carrying
`overcall_raise_over_rebid = Some(4)`,
`overcall_raise_over_weak_two_raise = Some(4)`, and
`balancing_double_over_weak_two = Some(10)`), read owed.

## The eighteenth worklist (`2e3b172b`, read 2026-12-25)

Snapshot `ab-results/anchor/2026-12-24-2e3b172b/` (a clean HEAD, so the
directory carries the signed SHA itself) ran via `scripts/anchor.sh` as pueue
32 (`anchor-preempt-flips`) on seed 1783375064: 409,600 boards per arm (cells
none and both, 204,800 each), 100.00% replay, 0 mismatches, 35 minutes, and 23
new DD tables. Since the seventeenth anchor `1a11529b`, three ladder-only
defaults changed, in two commits: in `bcde58ee`,
`overcall_raise_over_rebid = Some(4)` (the raise of partner's two-level
overcall over opener's rebid of his suit now asks four cards, was three under
`overcall_raise_over_raise`; e.g. `1♠ - 1NT 2♥ 2♠ 3♥` needs four hearts); in
`b4ee66cb`, `overcall_raise_over_weak_two_raise = Some(4)` (advancer bids
three of partner's suit on four cards over their raised weak two, e.g.
`(2♦) 2♠ (3♦) 3♠`) and `balancing_double_over_weak_two = Some(10)` (the
pass-out seat doubles `(2x) - -` on 10 HCP with at most two cards in their
suit). On `american()` (the shipping arm), identity run
`smoke-raise-over-rebid` read IDENTICAL; `smoke-preempt-flips` MOVED on 168 of
400,000 boards, all the advancer's first call over the net's own double of
`(2x) - -` (the give-back that `balancing_double_over_weak_two` turns on; none
in the weak-two-raise auction), and the shipping arm's own A/B for that move,
`balancing-double-over-weak-two-american` (pueue 36), was read 2026-12-26:
`base - flip` -190 +-910 plain / +1,887 +-1,004 PD IMPs pooled by deal on
1,430 boards, a plain win where we are not vulnerable and a loss at ns
([read block](balancing-double.md#ab-balancing-double-over-weak-two-american-read-2026-12-26)). In
the paired window against `2026-12-23-d19fad2b` (`window.sh`, 95% CI),
instinct (`american_instinct()`) moved on 314 boards (0.15%) at none and 292
(0.14%) at both: plain +0.0018 +-0.0010 (+373 IMPs, `win`) / +0.0011 +-0.0011
(+221 IMPs, `non-inferior`), PD +0.0002 +-0.0009 (+31 IMPs, `non-inferior`) /
-0.0003 +-0.0011 (-62 IMPs, `non-inferior`), pooled +0.0015 plain / -0.0001
PD. Shipping (`american()`) moved on 45 / 44 boards: plain +0.0002 +-0.0004
(+34 IMPs) / +0.0003 +-0.0006 (+55 IMPs), PD +0.0004 +-0.0005 (+90) / +0.0005
+-0.0006 (+106), non-inferior in all four; all sixteen boards the window lists
are the advancer's answer to the net's double of `(2x) - -`, a lower bid or a
pass where it used to jump to game (e.g. `2♠ - - X - 3♥ - 4♥` against the old
`4♥ - 4NT - 5♥ - 6♥`). The flips' own A/Bs read, plain at none / both, +0.0016
/ +0.0011 for the weak-two double and +0.0005 / +0.0001 for the raise over
their raised weak two, with the rebid narrowing priced flat plain off its
parent's jsonl (no run of its own), summing to about +0.0021 / +0.0012; the
window's +0.0018 +-0.0010 / +0.0011 +-0.0011 contains both sums, and the
weak-two double's A/B also read a PD loss at ew and flat PD elsewhere while
the window's PD is flat in both cells. The single worst window board for the
change in both cells is the rebid narrowing no longer raising on three cards
(`1♠ - 1NT 2♦ 2♠ - 4♠`, where the old `3♦` raise led to `5♦` doubled over
`4♠`, -14 at none and -16 at both); the rest are mostly the new
double of a weak two, e.g. `- 2♥ - - X - - -` and `2♠ - - X - - -` left in (-10 to -14; six of the eight worst at both, three at none).
No class was traced.

The net floor's paired worth over the ladder is +0.144 / +0.144 plain / PD
(unrounded +0.1435 / +0.1440), from +0.145 / +0.143 (+0.1447 / +0.1433), on
83,599 divergent boards (was 83,588; 11 more). By cell none / both, plain is
+0.1633 +-0.0115 at 21.75% fired (was +0.1649 at 21.77%) and +0.1237 +-0.0141
at 19.07% (was +0.1245 at 19.04%); PD is +0.1273 +-0.0129 (was +0.1269) and
+0.1607 +-0.0158 (was +0.1597). Against the `bc64fc7a` baseline (+0.389 /
+0.466), 63.1% / 69.1% is closed (was 62.8% / 69.2%). Plain worth fell mainly because
the ladder now doubles the weak two where the net did; PD worth did not fall.

In `lanes.floor.txt` (net minus ladder, plain / PD IMPs), "net acts, ladder
passes" is 35,980 boards at +41,979 / -1,127 (+0.1025 plain per board; was
36,162 at +42,516 / -1,148), "net passes, ladder acts" is 25,846 at +6,054 /
+46,784 (was 25,676 at +6,186 / +46,748), and "net bids, ladder doubles" is
3,991 at +5,970 / +5,718 (was 3,971 at +5,951 / +5,696). By phase, plain per
board is defensive +0.0798 (was +0.0809) and competitive +0.0637 (unchanged,
to the board). The largest net-call-vs-ladder-pass pairs (boards, plain / PD)
are `X` 6,200 at +6,249 / -1,346 (was 6,338 at +6,635 / -1,407), `3♥` 4,441 at
+4,591 / -1,715 (was 4,444 at +4,636 / -1,678), `3♠` 2,810 at +4,420 / +20
(was 2,841 at +4,500 / +36), `4♠` 1,556 at +4,323 / +3,041, `2♠` 2,666 at
+3,389 / +799, `3♦` 2,951 at +2,583 / -517, and `3♣` 1,972 at +1,967 / +97,
alongside "net passes, ladder doubles" at 5,446 boards, +3,230 / +12,510 (was
5,242 at +3,337 / +12,351). The weak-two double's footprint is those two
double pairs: `X` against a pass loses 138 boards and -386 plain / +61 PD of
net worth, and the ladder doubles where the net passes on 204 more boards
(-107 / +159). `3♠` against a pass, 31 fewer boards and -80 plain, is consistent with the
weak-two raise. Where the ladder wins plain most is unchanged: ladder
`3NT` vs net pass (1,184, -1,062 / +2,529).

Against BBA, pooled plain / PD is instinct -0.352 / -0.259 (was -0.355 /
-0.259) and shipping -0.085 / +0.018 (was -0.085 / +0.017; 89 boards moved).
By cell none / both, instinct reads plain -0.3926 / -0.3106 and PD -0.2098 /
-0.3090 (auction-divergent 87% / 86%); shipping reads plain -0.0913 / -0.0780
and PD +0.0255 / +0.0098 (divergent 84% / 83%). Instinct's BBA-facing buckets
keep their order in net plain IMPs: #1 Constructive / book / opening -22,799
(was -23,682), #2 Competitive / book / round-1 -16,935 (unchanged), and #3
Defensive / book / round-1 -16,435 (was -16,500). Shipping's top three are
-9,796 (was -9,900), -8,055 (unchanged), and -7,571 (was -7,567).

The worklist order does not change: three-level bids against a pass remain the
largest plain worth over the ladder, and `X` against a pass remains
PD-negative. Read in the same harvest (2026-12-24/25), in
[balancing-double.md](balancing-double.md) and
[overcall-raise-fit.md](overcall-raise-fit.md), are
`balancing-double-give-back` (the give-back facing the raise double stays on
the ladder; keep-or-revert of `balancing_double_over_raise` is jdh8's),
`overcall-raise-over-cue-three` (flat at ns, stays `None`), and
`balancing-double-over-three-short` (plain win 4/4, `Some(12)` proposed).
Three lanes off the seventeenth worklist were queued:
`overcall-raise-over-four` (read 2026-12-25: a plain win only where we are
not vulnerable, stays `None`), `four-major-opening-double` (read
2026-12-25: `d15` wins plain 4/4, `Some(15)` proposed), and
`opener-reopening-double` (read 2026-12-25: `l2` wins plain 4/4,
`Some(2)` proposed). jdh8 flipped both proposed defaults on 2026-12-26. The next anchor carries whatever of these jdh8
flips. No new trace was made at this anchor.

## The nineteenth worklist (`4b21316e`, read 2026-12-26)

Snapshot `ab-results/anchor/2026-12-25-d2bd5801/` (the directory keeps the SHA
the queue froze, the unsigned twin of the head commit) ran via
`scripts/anchor.sh` as pueue 45 (`anchor-d2bd5801`) on seed 1783375064:
409,600 boards per arm (cells none and both, 204,800 each), 100.00% replay, 0
mismatches, 35 minutes, 0 new DD tables. Since the eighteenth anchor
`2e3b172b`, three ladder-only defaults changed in two commits: in `cd373182`,
`balancing_double_over_three = Some(12)` (pass-out seat doubles their
passed-out three-level opening on 12 HCP with a singleton or void in their
suit, `(3x) - -`); in `d28e0931`, `four_major_opening_double = Some(15)`
(direct seat doubles their `4♥` or `4♠` opening on 15 HCP) and
`opener_reopening_double = Some(2)` (opener reopens `1x (1y) - -` with a
double holding at most two cards in their suit). On shipping,
`smoke-three-level-balancing-double` and `smoke-ladder-double-flips` both read
IDENTICAL on 400,000 boards, and the window agrees: shipping moved on 0 boards
in both cells. In the paired window against `2026-12-24-2e3b172b`
(`window.sh`, 95% CI), instinct moved on 164 boards (0.08%) at none and 123
(0.06%) at both: plain +0.0013 +-0.0007 (+269 IMPs, `win`) / +0.0010 +-0.0007
(+212 IMPs, `win`), PD +0.0002 +-0.0004 (+43 IMPs, `non-inferior`) / -0.0000
+-0.0005 (-1 IMP, `non-inferior`), pooled +0.0012 plain / +0.0001 PD. Every
moved board is one of the three flips, classed at the first divergent call
(boards, plain / PD IMPs, none then both): four-major direct double 80 (+105 /
-26) and 43 (+96 / -14), opener's reopening double 69 (+93 / +53) and 69 (+88
/ +46), and three-level balancing double 15 (+71 / +16) and 11 (+28 / -33).
The flips' own A/Bs read +0.0008 / +0.0003 for the four-major double, +0.0004
/ +0.0004 for opener's reopening double, and +0.00033 / +0.00030 for the
three-level balancing double plain at none / both, summing to about +0.0015 /
+0.0010; the window's +0.0013 +-0.0007 / +0.0010 +-0.0007 contains both sums.
The four-major double's A/B read PD flat, and the window's PD is flat. At
none, the two worst window boards are the direct double of `4♥` left in where
the old pass let partner balance with `4♠` (`4♥ X - - -` against
`4♥ - - 4♠ 5♣ 6♠`, -13; and against `4♥ - - 4♠`, -9); at both, the worst is
`- 4♥ X XX - - -` (-13). The rest of the eight worst in each cell are doubles
of `4♠` passed out (-7 at none, -11 at both) and opener's reopening double
restarting an auction they win (`1♣ 1♠ - - X XX - 4♥`, -8 / -11;
`1♣ 1♥ - - X 3♥ - 4♣ - 4♥`, -6 / -10). No class was traced.

The net floor's paired worth over the ladder is +0.142 / +0.144 plain / PD
(+0.1424 / +0.1438 unrounded), from +0.144 / +0.144 (+0.1435 / +0.1440), on
83,469 divergent boards (was 83,599; 130 fewer). By cell none / both: plain
+0.1619 +-0.0115 at 21.72% fired (was +0.1633 at 21.75%) / +0.1228 +-0.0140 at
19.04% (was +0.1237 at 19.07%); PD +0.1270 +-0.0129 (was +0.1273) / +0.1607
+-0.0158 (unchanged). Against the `bc64fc7a` baseline (+0.389 / +0.466), 63.4%
/ 69.1% is closed (was 63.1% / 69.1%). Plain worth fell because the ladder now
makes three doubles the net made; PD worth barely moved.

In `lanes.floor.txt` (net minus ladder, plain / PD IMPs): "net acts, ladder
passes" 35,755 boards at +41,382 / -1,247 (+0.1010 plain per board; was 35,980
at +41,979 / -1,127); "net passes, ladder acts" 25,884 at +6,085 / +46,792
(was 25,846 at +6,054 / +46,784); "net bids, ladder doubles" 4,041 at +6,048 /
+5,738 (was 3,991 at +5,970 / +5,718). By phase, plain per board is +0.0791
defensive (was +0.0798) and +0.0633 competitive (was +0.0637). Largest
net-call-vs-ladder-pass pairs (boards, plain / PD): `X` 6,010 at +5,691 /
-1,545 (was 6,200 at +6,249 / -1,346), `3♥` 4,441 at +4,591 / -1,715
(unchanged), `3♠` 2,810 at +4,420 / +20 (unchanged), `4♠` 1,555 at +4,283 /
+3,002, `2♠` 2,666 at +3,389 / +799, `3♦` 2,950 at +2,575 / -521, and `3♣`
1,974 at +1,976 / +109. "Net passes, ladder doubles" is 5,481 at +3,289 /
+12,524 (was 5,446 at +3,230 / +12,510). The flips' footprint is those two
double pairs: `X` against a pass loses 190 boards and -558 plain / -199 PD of
net worth, while the ladder doubles where the net passes on 35 more boards
(+59 / +14). Where the ladder wins plain most is unchanged: ladder `3NT` vs
net pass (1,186, -1,074 / +2,523).

Against BBA, pooled plain / PD is -0.349 / -0.259 for instinct (was -0.352 /
-0.259) and -0.085 / +0.018 for shipping (unchanged, no board moved). By cell
none / both: instinct plain -0.3900 / -0.3084, PD -0.2095 / -0.3091
(auction-divergent 87% / 86%); shipping plain -0.0913 / -0.0780, PD +0.0255 /
+0.0098 (divergent 84% / 83%). Instinct's BBA-facing buckets keep their order
in net plain IMPs: #1 Constructive / book / opening -22,322 (was -22,799), #2
Competitive / book / round-1 -16,743 (was -16,935), and #3 Defensive / book /
round-1 -16,350 (was -16,435). Shipping's top three are unchanged: -9,796,
-8,055, -7,571.

Worklist order does not change: three-level bids against a pass remain the
largest plain worth over the ladder (`3♥`, `3♠`, `3♦`, `3♣`), and `X` against
a pass remains the largest single pair and PD-negative. Read in the same
harvest (2026-12-26), in [overcall-raise-fit.md](overcall-raise-fit.md):
`overcall-raise-over-four-hcp` (the 7 HCP floor wins plain at none, ew and
both and is non-inferior at ns; the not-vulnerable form is proposed, both
knobs stay off, the pick is jdh8's). Still in flight:
`weak-two-notrump-give-back` (both arms), on which jdh8 hung the
keep-or-revert of `balancing_double_over_weak_two`. Left on the worklist,
unauthored: the five-level raise over RHO's four-level bid, the two-level
reopening double, and the direct double of their three-level openings (already
priced by `three_level_double_floor`). No new trace was made at this anchor.

Traced 2026-12-26, after the read, at jdh8's request to queue more work.
Four lanes were authored as opt-in knobs and queued, each with its note.
In [overcall-raise-fit.md](overcall-raise-fit.md),
`notrump_overcall_raise_doubled` drops the three-level raise in
`(1NT) 2x (X)` (126 boards, +252 / +760). In
[balancing-double.md](balancing-double.md), `balancing_double_before_notrump`
doubles before `3NT` in `P* (1M) - -` and `P* (2M) - -` (313 boards,
+383 / +885 over their major) and `balancing_double_over_response` doubles
`P* (1x) - (1y) - -` (202 boards, +217 / +185). In
[high-level-pass.md](high-level-pass.md), `cue_raise_game_over_four` bids
four of our major facing a cue raise over RHO's four-level bid, as in
`1♠ (2♣) 3♣ (4♣)` (98 boards, +493 / +360). Traced and left unauthored: in
the pass-out seat over `(1M) - -` the net doubles where the ladder overcalls
a five-card minor at the two level (312 boards, +193 / +374) or bids `1NT`
(187 boards, +193 / +238), and in the pass-out seat the ladder bids our
raised suit at the four level where the net passes (204 boards, +604 / +973,
spread over many auctions, the largest `1M (X) 3M - - (4m) - -` at 33
boards, +141 / +183). Still unauthored from before: the five-level raise
over RHO's four-level bid and the two-level reopening double.
Both were authored later the same day, as `overcall_raise_to_five`
([overcall-raise-fit.md](overcall-raise-fit.md)) and
`opener_reopening_double_two` ([ladder-doubles.md](ladder-doubles.md));
their A/Bs wait for the unattended week's queue
([away-queue-2027-01.md](../away-queue-2027-01.md)).

## The twentieth worklist (`01de4cb5`, read 2026-12-27)

Snapshot `ab-results/anchor/2026-12-26-f93ca9a5/` (the directory keeps the
SHA the queue froze, a `queue-ab` freeze commit whose code is identical to
the signed head `01de4cb5`) ran via `scripts/anchor.sh` as pueue 51
(`anchor-notrump-give-back`) on seed 1783375064: 409,600 boards per arm
(cells none and both, 204,800 each), 100.00% replay, 0 mismatches, 35
minutes, 2 new DD tables. Since the nineteenth anchor `4b21316e`, two
defaults changed: in `f1b66f9d`, `overcall_raise_over_four = Some(4)` with
`overcall_raise_over_four_hcp = 7` (advancer raises partner's major-suit
overcall to four over RHO's four-level bid on four-card support and 7 HCP;
ladder only), and in `01de4cb5`,
`balancing_double_over_weak_two_notrump_give_back = false` (facing the double
of `P* (2x) - -`, advancer bids `3NT` on 13 HCP and a stopper, not 16; read
by both arms, because on shipping the advancer faces the net's own double).
On shipping, `smoke-overcall-raise-over-four-flip` read IDENTICAL and
`smoke-weak-two-notrump-give-back-flip` read MOVED on 36 of 400,000 boards,
all that `3NT`.

In the paired window against `2026-12-25-d2bd5801` (`window.sh`, 95% CI),
instinct moved on 110 boards (0.05%) at none and 117 (0.06%) at both: plain
+0.0017 +-0.0007 (+348 IMPs, `win`) / +0.0017 +-0.0009 (+341 IMPs, `win`), PD
+0.0012 +-0.0007 (+252 IMPs, `win`) / +0.0010 +-0.0009 (+215 IMPs, `win`),
pooled +0.0017 plain / +0.0011 PD. Every moved board is one of the two flips,
classed at the first divergent call (boards, plain / PD IMPs, none then
both): the four-level raise on 96 (+325 / +241) and 99 (+290 / +194), and the
give-back `3NT` on 14 (+23 / +11) and 18 (+51 / +21); in 3 and 2 of the raise
boards the raise replaces the ladder's old double, and in the rest its pass.
Shipping moved on 11 boards at none and 12 at both, every one the give-back
`3NT`: plain +0.0001 +-0.0002 (+25 IMPs) / +0.0000 +-0.0002 (+1 IMP), PD
+0.0001 +-0.0002 (+24 IMPs) / -0.0000 +-0.0003 (-7 IMPs), `non-inferior` in
all four. In the flips' own A/Bs, the raise (`overcall-raise-over-four-hcp`,
arm `h7`) read plain +0.0011 / +0.0010 and PD +0.0007 / +0.0004, and the
give-back (`weak-two-notrump-give-back`) read about +0.0001 / +0.0003 plain
on the ladder (+91 / +283 IMPs on 819,200 boards a cell) and +0.0001 /
+0.0000 on shipping (+55 / +25 IMPs); the ladder sum is about +0.0012 /
+0.0013 plain, both inside the window's +0.0017 +-0.0007 / +0.0017 +-0.0009,
and shipping's window matches its A/B, a wash. The worst instinct window
boards are the raise pushing them to a five-level contract that the ladder
then doubles (`- 1♦ 1♠ 4♦ 4♠ 5♦ - - X - - -` against
`- 1♦ 1♠ 4♦ - - -`, -11 at none, -14 at both), the raise where the ladder
used to double (`3♣ 3♠ 4♣ 4♠` against `3♣ 3♠ 4♣ X`, -11 at none), and at both
a run of four-major raises doubled for -12 each (`1♥ - 2♥ 2♠ 4♥ 4♠ X`,
`- - - 1♦ - 1♥ 1♠ 4♥ 4♠ X`); the give-back's worst is `3NT` where the old
three-level suit bid scored better (`2♠ - - X - 3NT` against `3♥`, -10 PD at
none; `- - 2♥ - - X - 3NT` against `3♦`, -14 PD at both). No class was
traced.

The net floor's paired worth over the ladder (`diff.floor.*`) is +0.141 /
+0.143 plain / PD (+0.1408 / +0.1428 unrounded), down from +0.142 / +0.144
(+0.1424 / +0.1438), on 83,453 divergent boards (was 83,469; 16 fewer). By
cell, plain is +0.1603 +-0.0115 at 21.71% fired (was +0.1619 at 21.72%) /
+0.1212 +-0.0140 at 19.04% (was +0.1228 at 19.04%) and PD is +0.1259 +-0.0129
(was +0.1270) / +0.1597 +-0.0158 (was +0.1607). Against the `bc64fc7a`
baseline (+0.389 / +0.466 plain / PD), 63.8% / 69.4% is closed (was 63.4% /
69.1%). Both plain and PD worth fell because the ladder now makes a raise the
net made and both arms share the give-back.

In `lanes.floor.txt` (net minus ladder, plain / PD IMPs), "net acts, ladder
passes" is 35,675 boards at +40,984 / -1,487 (+0.1001 plain per board; was
35,755 at +41,382 / -1,247), "net passes, ladder acts" is 25,963 at +5,970 /
+46,701 (was 25,884 at +6,085 / +46,792), and "net bids, ladder doubles" is
4,036 at +5,996 / +5,721 (was 4,041 at +6,048 / +5,738). By phase, plain per
board is +0.0775 defensive (was +0.0791) and +0.0633 competitive (unchanged).
The largest net-call-vs-ladder-pass pairs (boards, plain / PD) are `X` 6,009
at +5,694 / -1,539 (was 6,010 at +5,691 / -1,545), `3♥` 4,444 at +4,624 /
-1,671, `3♠` 2,809 at +4,392 / +1, `4♠` 1,502 at +4,026 / +2,799 (was 1,555
at +4,283 / +3,002), `2♠` 2,666 at +3,382 / +796, `3♦` 2,948 at +2,558 /
-538, `4♥` 1,416 at +2,050 / +832 (was 1,441 at +2,174 / +879), and `3♣`
1,974 at +1,976 / +109; "net passes, ladder doubles" is 5,490 at +3,297 /
+12,539 (was 5,481 at +3,289 / +12,524). The raise flip's footprint is the
four-major pairs: `4♠` against a pass loses 53 boards and -257 plain / -203
PD of net worth, and `4♥` against a pass loses 25 boards and -124 / -47,
while the ladder now bids `4♠` where the net passes on 47 more boards (2,125
at -754 / +1,862, was 2,078 at -715 / +1,892) and `4♥` on 13 more (1,753 at
-191 / +1,939, was 1,740 at -118 / +2,003). Where the ladder wins plain most
is unchanged: ladder `3NT` vs net pass (1,186, -1,074 / +2,523).

Against BBA, pooled plain / PD is -0.346 / -0.258 for instinct (was -0.349 /
-0.259) and -0.085 / +0.018 for shipping (unchanged at three decimals; 23
boards moved). By cell, instinct is plain -0.3872 / -0.3056 and PD -0.2078 /
-0.3081 (auction-divergent 87% / 86%); shipping is plain -0.0912 / -0.0778
and PD +0.0256 / +0.0099 (divergent 84% / 83%). Instinct's BBA-facing buckets
keep their order in net plain IMPs: #1 Constructive / book / opening -21,853
(was -22,322), #2 Competitive / book / round-1 -16,600 (was -16,743), and #3
Defensive / book / round-1 -16,193 (was -16,350). Shipping's top three are
-9,786 (was -9,796), -8,055, and -7,571.

Both flips hold at the anchor, and worklist order does not change:
three-level bids against a pass remain the largest plain worth over the
ladder (`3♥`, `3♠`, `3♦`, `3♣`), and `X` against a pass remains the largest
single pair and PD-negative. Read in the same harvest (2026-12-27) were
`play-make` and the smoke above. Still in flight are the four opt-in knobs
authored off the nineteenth worklist: `cue-raise-game-over-four`,
`balancing-double-before-notrump`, `notrump-overcall-raise-doubled`, and
`balancing-double-over-response`. The five-level raise
(`overcall_raise_to_five`) and the two-level reopening double
(`opener_reopening_double_two`) wait for the unattended week's queue
([away-queue-2027-01.md](../away-queue-2027-01.md)). Left on the worklist,
unauthored, are the pass-out `(1M) - -` double in place of the five-card `2m`
overcall or `1NT`, and the ladder's four-level bid of our raised suit in the
pass-out seat. No new trace was made at this anchor.

## The twenty-first worklist (`4f8f485a`, read 2026-12-28)

Snapshot `ab-results/anchor/2026-12-27-5e95bcf0/` (clean HEAD, so the
directory carries the head's own SHA) ran via `scripts/anchor.sh` as pueue 0
(`anchor-5e95bcf0`) on seed 1783375064: 409,600 boards per arm (cells none and
both, 204,800 each), 100.00% replay, 0 mismatches, 49 minutes, 0 new DD
tables. Since the twentieth anchor `01de4cb5`, three defaults
changed: in `6150cf32`, `cue_raise_game_over_four = true` (facing partner's
cue raise, opener bids four of the major we opened over RHO's four-level bid,
`1♠ (2♣) 3♣ (4♣) 4♠`, where the ladder used to double); in `fdd918cb`,
`balancing_double_before_notrump = Some(2)` (after `P* (1M) - -` and
`P* (2M) - -`, a hand the `3NT` rule would bid doubles first on 17 HCP or on
the balancing double's shape); and in `fdd918cb`,
`balancing_double_over_response = Some(9)` (after `P* (1x) - (1y) - -`, the
pass-out seat doubles on 9 HCP with at most three cards in the suit they play
and three or more in each unbid suit, and advancer's jumps give back a king;
the give-back binds facing any double in that seat, so it is read by both
arms). On shipping (`american()`), `smoke-cue-raise-game-flip` read IDENTICAL
and `smoke-balancing-flips` read MOVED on 11 of 400,000 boards, all the
give-back over the net's own double of `P* (1m) - (1M) - -`.

In the paired window against `2026-12-26-f93ca9a5` (`window.sh`, 95% CI),
instinct moved on 280 boards (0.14%) at none and 334 (0.16%) at both: plain
+0.0025 +-0.0009 (+503 IMPs, `win`) / +0.0030 +-0.0012 (+623 IMPs, `win`), PD
+0.0028 +-0.0010 (+582 IMPs, `win`) / +0.0032 +-0.0014 (+647 IMPs, `win`),
pooled +0.0027 plain / +0.0030 PD. Every moved board is one of the three
flips, classed at the first divergent call (boards, plain / PD IMPs, none then
both): the response double (`X` after `P* (1x) - (1y) - -`, where the ladder
used to pass) on 150 (+175 / +125) and 166 (+138 / +44); the double before
`3NT` (where the ladder used to bid `3NT`) on 86 (+119 / +308) and 114 (+122 /
+331), of which 63 (+74 / +235) and 81 (+78 / +251) are over a weak two and 23
(+45 / +73) and 33 (+44 / +80) are over one of a major; and the cue-raise game
on 44 (+209 / +149) and 54 (+363 / +272), replacing the ladder's old double on
42 and 52 of them and its pass on 2 and 2. Shipping moved on 4 boards at none
and 1 at both, every one advancer's call over the net's own double of
`(1m) - (1M) - -` (the give-back): the old jump to four of the other major
becomes `2♥` on four of the five and a pass of the double on one
(`- - 1♦ - 1♥ - - X - - -` against `4♠` doubled, +12 / +12); plain +0.0001
+-0.0001 (+27 IMPs) / +0.0000 +-0.0001 (+7 IMPs), PD +0.0002 +-0.0002 (+36
IMPs) / +0.0001 +-0.0001 (+12 IMPs), `non-inferior` in all four. In the flips'
own A/Bs (none / both), the cue-raise game (`cue-raise-game-over-four`) read
plain +0.0010 / +0.0015 and PD +0.0007 / +0.0010, the double before `3NT`
(`balancing-double-before-notrump`, `l2 - base`) read plain +0.0006 / +0.0009
and PD +0.0014 / +0.0018, and the response double
(`balancing-double-over-response`, `d9 - base`) read plain +0.0007 / +0.0004
and PD +0.0004 / -0.0000; their sum is about +0.0023 / +0.0028 plain and
+0.0025 / +0.0028 PD, both inside the window's intervals. Per class, the
window reads the same as the A/Bs per board: plain +0.0010 / +0.0018 for the
cue-raise game, +0.0006 / +0.0006 for the double before `3NT`, and +0.0009 /
+0.0007 for the response double. Shipping's window agrees with its own A/B
(`balancing-double-over-response-american`, +0.00009 / +0.00006 plain at none
/ both). Worst instinct window boards (plain IMPs): the cue-raise game pushing
them to five where the ladder used to double four and then play our major
(`1♥ 2NT 3♣ 4♣ 4♥ - - 5♣ X - - -` against `1♥ 2NT 3♣ 4♣ X - 4♥ - - -`, -16 at
both; `- 1♠ 2NT 3♣ 4♦ 4♠ 5♦ X - - -` against `... 4♦ X - 4♠`, -11 at none and
-12 at both); the weak-two double where advancer's suit is doubled or game is
missed and the old `3NT` scored (`2♠ - - X - 3♣ X - - -`, -12 at none, and
another deal -14 at both; `2♥ - - X - 3♦ X - - -`, -11 / -13;
`2♥ - - X - 3♦ 3♥ - - -`, -11 / -13; `2♥ - - X - 2♠ - 6♠ - - -`, -11 / -13, a
slam off the double); and at one level `1♠ - - X - 2♥ - 3♥ - - -` against
`3NT`, -12 at both. No class was traced.

The net floor's paired worth over the ladder (`diff.floor.*`) is +0.138 /
+0.140 plain / PD (+0.1381 / +0.1398 unrounded), down from +0.141 / +0.143
(+0.1408 / +0.1428), on 83,243 divergent boards (was 83,453; 210 fewer). By
cell (none / both): plain +0.1581 +-0.0115 at 21.65% fired (was +0.1603 at
21.71%) / +0.1180 +-0.0140 at 19.00% (was +0.1212 at 19.04%); PD +0.1232
+-0.0128 (was +0.1259) / +0.1564 +-0.0158 (was +0.1597). Against the
`bc64fc7a` baseline (+0.389 / +0.466 plain / PD), 64.5% / 70.0% is closed (was
63.8% / 69.4%). Both fell because the ladder now makes three calls the net
already made.

In `lanes.floor.txt` (net minus ladder, boards at plain / PD IMPs), "net acts,
ladder passes" is 35,574 at +40,703 / -1,800 (+0.0994 plain per board; was
35,675 at +40,984 / -1,487); "net passes, ladder acts" is 26,128 at +5,875 /
+46,808 (was 25,963 at +5,970 / +46,701); "net bids, ladder doubles" is 3,998
at +5,675 / +5,556 (was 4,036 at +5,996 / +5,721); and "net doubles, ladder
bids" is 3,192 at +783 / +3,109 (was 3,458 at +1,085 / +3,830), the double
before `3NT`, which the net already made. By phase, plain per board is +0.0761
defensive (was +0.0775) and +0.0619 competitive (was +0.0633). The largest
net-call-vs-ladder-pass pairs are `X` 5,835 at +5,507 / -1,708 (was 6,009 at
+5,694 / -1,539; the response double's footprint, 174 fewer boards), `3♥`
4,452 at +4,695 / -1,599, `3♠` 2,811 at +4,383 / -11, `4♠` 1,501 at +4,018 /
+2,792, `2♠` 2,667 at +3,385 / +803, `3♦` 2,953 at +2,566 / -537, `4♥` 1,427
at +2,000 / +775, and `3♣` 1,974 at +1,976 / +109 (unchanged). "net passes,
ladder doubles" is 5,638 at +3,222 / +12,656 (was 5,490 at +3,297 / +12,539;
148 more boards, the ladder's new doubles where the net passes). In the
cue-raise game's footprint, `4♥` against the ladder's double falls to 130
boards at +390 / +361 (was 172 at +587 / +486), and `4♠` against the double
(was 139 at +533 / +380) drops out of the printed pairs. Where the ladder wins
plain most is unchanged: ladder `3NT` vs net pass (1,179, -1,071 / +2,480; was
1,186, -1,074 / +2,523).

Against BBA, pooled plain / PD is -0.341 / -0.252 for instinct (was -0.346 /
-0.258) and -0.084 / +0.018 for shipping (was -0.085 / +0.018; 5 boards moved,
the third decimal turns on rounding). By cell (none / both): instinct plain
-0.3826 / -0.2993, PD -0.2025 / -0.3018 (auction-divergent 87% / 86%);
shipping plain -0.0910 / -0.0776, PD +0.0259 / +0.0103 (divergent 84% / 83%).
Instinct's BBA-facing buckets keep their order in net plain IMPs: #1
Constructive / book / opening -21,412 (was -21,853), #2 Competitive / book /
round-1 -16,577 (was -16,600), and #3 Defensive / book / round-1 -16,210 (was
-16,193). Shipping's top three are -9,713 (was -9,786), -8,055, and
Constructive / book / round-2 -7,558 (was -7,571).

All three flips hold at the anchor and worklist order does not change:
three-level bids against a pass remain the largest plain worth over the ladder
(`3♥`, `3♠`, `3♦`, `3♣`), and `X` against a pass remains the largest single
pair and PD-negative. Read in the same harvest (2026-12-28): the BEN-free half
of play stage 1 and `smoke-one-level-defend-pass`. Still in flight:
`one-level-defend-pass` (six arms on advancer's one-level defend pass,
[balancing-double.md](balancing-double.md)). The five-level raise
(`overcall_raise_to_five`), the two-level reopening double
(`opener_reopening_double_two`), and the flip gates wait for the unattended
week's queue ([away-queue-2027-01.md](../away-queue-2027-01.md)). Left on the
worklist, unauthored: the pass-out `(1M) - -` double in place of the five-card
`2m` overcall or `1NT`, and the ladder's four-level bid of our raised suit in
the pass-out seat. No new trace was made at this anchor.

Traced 2026-12-28, after the read. Two lanes were authored as opt-in knobs
and queued while `one-level-defend-pass` (pueue 3) ran, with identity run
`smoke-ceiling-and-unusual-raise` queued as pueue 4: `overcall_ceiling` in
[fourth-seat-overcalls.md](fourth-seat-overcalls.md) (new-suit bids as our
side's first action where the ladder doubles: 688 boards, +1,213 / +1,281
plain / PD; 486, +998 / +916 in the rule's cheapest one-to-three-level range;
A/B `overcall-ceiling`, pueue 5) and `unusual_notrump_game_raise` in
[high-level-pass.md](high-level-pass.md) (raising partner's three-level major
preference after our unusual `2NT` to four where the ladder passes: 49
boards, +211 / +217; A/B `unusual-notrump-game-raise`, pueue 6).

Three other classes were seen and left unauthored. The largest clean class at
this anchor was advancer's raise of partner's one-level overcall over RHO's
two-level call (382 boards, +1,303 / +1,067: to two 139, +435 / +338; to
three 211, +698 / +570; to four 32, +170 / +159); its three knobs
(`two_level_fit`, `two_level_fit_jump_shortness`, `overcall_raise_over_cue`)
were measured or closed by jdh8 between 2026-12-18 and 2026-12-25. Advancer's
free bid after partner's takeout double and RHO's one-level response or `1NT`
was 663 boards (+998 / +646; `free_advance` lost plain on every arm on
2026-12-13). Opener's suit bid where the ladder makes the reopening double of
`1x (1y) - -` was 322 boards (+396 / +289; 4-4-3-2 hands 75, +198 / +199).

Traced 2026-12-30, at jdh8's request to fill the unattended week. The
vulnerable two-level balancing overcall after `P* (1x) - (1y) - (1NT) - -`
(210 five-card boards in cell both at anchor `4f8f485a`, +242 / +845 for the
net) is gated by
`decision.instinct.balancing_overcall_over_notrump_rebid_vulnerable`, default
`None`, with A/B `balancing-over-notrump-rebid` queued; see
`fourth-seat-overcalls.md`. Opener's takeout double after
`P* 1x (1y) 1NT (2z)` on 12 to 14 HCP (150 boards, +132 / +386 for the net) is
gated by `decision.instinct.free_notrump_double_floor`, default `None`, with
A/B `free-notrump-double` queued; see `free-notrump-rebid.md`.

Two existing reading knobs, `decision.reading.one_diamond_floor` and
`decision.reading.walk_axes` (both default off, no new code), are queued on
the ladder arm. Both were built 2026-11-05 (items B2.4 and B2.5 of
`docs/bba-gap-campaign.md`, item 7); each changes what a call reads as and no
call's own rule, which moves a net input under the net floor, so they were
measured only with retrained nets (read 2026-11-06, no ship) before
`docs/ml-opt-out.md` §3 closed that batch and restricted re-entry to ladder or
book work. Neither knob was ever measured on `american_instinct()`, which has
no weights. The lane was found while tracing responder selling out to
`1m - 1M (1♠) - -`, where the net bids two of opener's diamonds on four cards
while the ladder passes (36 boards, +148 / +77; the net's `1NT` there is 63
boards, +141 / -3); a narrow responder knob was written and deleted the same
day when the probe showed the cause was the reading. Because the better-minor
`1♦` opening is an opaque comparator, it reads as `♦ 0..13` while `1♣` reads
`♣ 3..13`; the ladder's support raise asks for "3+ shown by partner", so it
fires after `1♣` and never after `1♦`. `QJ2.QJ87.K932.52` passes
`1♦ - 1♥ (1♠) - -` and raises to `2♦` with `one_diamond_floor` on (new test
`one_diamond_floor_lets_responder_raise_diamonds`), whereas the same shape
over `1♣` already raises; bidding of the opening itself is byte-identical. At
anchor `4f8f485a`, after partner's `1♦` opening, the net bids diamonds holding
four or more where the ladder passes on 1,200 boards, +2,036 / +534 for the
net (to the two level: 308, +528 / +270; three: 469, +667 / +217; four: 280,
+278 / -317; five: 143, +563 / +364); how much of that the reading recovers is
the question, since the raise rules still ask their own trump counts.
`walk_axes` has no trace and is included because it shares the history. A/B
`reading-knobs-ladder` (runner `scripts/ab-reading-knobs-ladder.sh`, queued by
`scripts/away-queue-2027-01.sh` for 2026-12-31 20:00 local, read owed
2027-01-09) runs seven arms across four cells, 1,638,400 boards per arm per
cell vs BBA, one fresh seed, plain DD verdict, PD guard, delta 0.002
IMPs/board (worst cell; PD loss vs BBA recorded, no veto): ladder `lbase`,
`ld` (`--ns-one-diamond-floor`), `lw` (`--ns-walk-axes`), `ldw` (both), and
`american()` `abase`, `ad`, `aw`, with diffs `ld - lbase`, `lw - lbase`,
`ldw - lbase`, `ldw - ld`, `ldw - lw`, `ad - abase`, `aw - abase`. By the
pre-registered rule in the runner header (per knob, following
`docs/ml-opt-out.md` §4 second row; flips are jdh8's call): if the ladder arm
wins plain 4/4 and `american()` is plain non-inferior 4/4, propose default-on;
if the ladder wins plain 4/4 and `american()` loses plain in any cell, keep
the knob off and propose a flip-ledger row (§6); if the ladder is non-inferior
4/4 without a win, keep it off, record it, and for `one_diamond_floor` trace
the raises it unlocks by class before closing the lane; if the ladder loses
plain in any cell, keep it off and trace the worst boards first. If both
qualify, `ldw` against the better single arm must lose plain in no cell for
both to be proposed together.

Looked at and not queued: the pass-out double in place of the five-card `2m`
overcall over `(1M) - -` (312 boards, +193 / +374 at anchor `4f8f485a`: 0.6
IMPs a board and mixed by class, no clean rule); the net's `3♥` over
`(1♥) - (2NT)` (225 boards, +367 / +303: it gains because BBA then misses its
slam, an exploit and not a bridge rule); responder's `1NT` after
`1m - 1M (1♠) - -` (63 boards, +141 / -3, plain only).
