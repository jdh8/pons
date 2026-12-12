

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
