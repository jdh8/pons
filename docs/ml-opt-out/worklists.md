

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
