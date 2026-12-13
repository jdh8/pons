#!/bin/sh
# ab-high-level-double-fit.sh — with the high-level penalty double's count,
# bid our fit over their major game on fewer trumps
# (`decision.instinct.high_level_double_fit`) on the ladder arm, vs BBA,
# four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh high-level-double-fit \
#       scripts/ab-high-level-double-fit.sh ab-results/high-level-double-fit
#
#   base  … --ns-no-high-level-double-fit     (the default when this ran:
#           the plain count, then the double)
#   h8    … --ns-high-level-double-fit 8      (eight at the four level, nine at five)
#   h7    … --ns-high-level-double-fit 7
#   h6    … --ns-high-level-double-fit 6
#
# Why.  The fifth worklist (docs/ml-opt-out/worklists.md, anchor a8225c79)
# names new net-bid against ladder-double pairs.  In its `diff.floor`
# (819,200 boards, none + both), where the ladder makes the high-level
# double of their live four- or five-level suit bid and the net does
# something else: the net bids a suit on 960 boards, +3,792 plain / +2,295
# PD IMPs, and passes on 1,201, +523 / +203.  Over their `4H` / `4S` the
# bids are 641 boards, +2,799 / +1,815; over four of a minor 218, +774 /
# +370; over the five level 100, +206 / +97.  It is positive on both
# scorers whatever the bidder holds in their suit (void 188, +971 / +774;
# singleton 399, +1,149 / +485; doubleton 249, +1,104 / +721; three 105,
# +458 / +273) and whoever named ours (partner 180, +1,022 / +721; the
# bidder 286, +986 / +611; both 290, +752 / +217; nobody 204, +1,032 /
# +746).  The trace sees only the boards where the net chose to bid, and
# cannot count the ladder's known trumps, so it sizes the lane and is no
# verdict.  The `game-level-fit-shortness` A/B already showed the fit bid
# beating the double (878 boards, +3,222 / +1,789), on a singleton or void.
#
# The knob keeps `game_level_fit`'s scope (their live undoubled `4H` or
# `4S`, the cheapest four- or five-level bid of a suit they have not bid)
# and lowers its trump count only for a hand that holds the double's count.
# The fit bid already outranks the double, so no weight moves.
#
# No prediction: the trace's 641 boards are the net's choices on unknown
# trump counts.  An eight-card fit is the conventional floor; h7 and h6
# also take a long suit of our own facing no shown support.
#
# PRE-REGISTERED (2026-12-13, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md);
# against BBA a PD loss is recorded and is no veto.  Each arm is read
# against base, and each step against the narrower arm (`h7 - h8`,
# `h6 - h7`).
#   - An arm that wins plain in all four cells is proposed to jdh8 as the
#     default; of several, the widest whose step over the narrower one is
#     not a plain loss in any cell.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior without a 4/4 win -> the knob stays `None`,
#     recorded as flat.
#   - A plain loss in any cell -> stays `None`; trace the worst boards
#     first (a seven-card fit doubled at the five level, a penalty we gave
#     up that was the only plus score).
# Read first: fired per cell, and that every divergent board parts at the
# arm's four- or five-level suit bid over their live undoubled `4H` or
# `4S` where the other arm doubles.  Break down by cell, by our level
# (four / five), by their suit, by the bidder's length in our suit and in
# theirs, by who named our suit (bidder, partner, both, nobody), and by who
# bought the contract.
#
# MEASURED 2026-12-14 at 72ac17c2 (unsigned twin of 35283efe; pueue 4
# `high-level-double-fit`, SEED_BASE=1797164774302626475, 819200
# bd/arm/vul).  Total IMPs (IMPs/board +- 95%):
#   h8 - base   fired   plain DD                      PD
#   none        1873    +3386 (+0.004133 +-0.000882)  +213  (+0.000260 +-0.000817)
#   ns          1164    +2829 (+0.003453 +-0.000805)  +59   (+0.000072 +-0.000760)
#   ew          2260    +1249 (+0.001525 +-0.001133)  -1886 (-0.002302 +-0.001086)
#   both        1658    +3015 (+0.003680 +-0.001013)  -235  (-0.000287 +-0.000945)
#   h7 - base
#   none        4294    +2963 (+0.003617 +-0.001343)  -3996  (-0.004878 +-0.001282)
#   ns          2591    +2118 (+0.002585 +-0.001208)  -3917  (-0.004781 +-0.001180)
#   ew          5382    -3668 (-0.004478 +-0.001768)  -10883 (-0.013285 +-0.001727)
#   both        3843    +669  (+0.000817 +-0.001558)  -6558  (-0.008005 +-0.001494)
#   h6 - base
#   none        5857    +1519 (+0.001854 +-0.001585)  -7977  (-0.009738 +-0.001543)
#   ns          3559    +301  (+0.000367 +-0.001442)  -7816  (-0.009541 +-0.001441)
#   ew          7403    -7847 (-0.009579 +-0.002087)  -17825 (-0.021759 +-0.002056)
#   both        5100    -1714 (-0.002092 +-0.001812)  -11180 (-0.013647 +-0.001767)
#   h7 - h8
#   none        2440    -427  (-0.000521 +-0.001015)  -4215 (-0.005145 +-0.000988)
#   ns          1445    -725  (-0.000885 +-0.000904)  -3995 (-0.004877 +-0.000906)
#   ew          3136    -4918 (-0.006003 +-0.001358)  -8998 (-0.010984 +-0.001344)
#   both        2199    -2369 (-0.002892 +-0.001186)  -6350 (-0.007751 +-0.001160)
#   h6 - h7
#   none        1700    -1492 (-0.001821 +-0.000866)  -4016 (-0.004902 +-0.000882)
#   ns          1067    -1829 (-0.002233 +-0.000813)  -3983 (-0.004862 +-0.000847)
#   ew          2195    -4308 (-0.005259 +-0.001137)  -7082 (-0.008645 +-0.001144)
#   both        1385    -2432 (-0.002969 +-0.000956)  -4699 (-0.005736 +-0.000968)
# h8 wins plain 4/4 (PD non-inferior at none, ns, both; a loss at ew,
# recorded, no veto against BBA); h7 loses plain at ew, h6 at ew and both,
# and both steps lose: by the rule `Some(8)` is proposed to jdh8.  6,954 of
# h8's 6,955 divergent boards part at its suit bid over their live undoubled
# 4H / 4S where base doubles.  Plain / PD on those: four level (4S over 4H)
# 871 +3478 / +2471, five level 6083 +6996 / -4327; their 4H 1543 +5789 /
# +3703, their 4S 5411 +4685 / -5559.  Bidder's length in ours: <=2 114
# -62 / -245, 3 819 +1082 / -183, 4 3425 +5079 / -874, 5 1287 +1946 / -575,
# 6 1076 +2060 / +13, 7+ 233 +369 / +8.  In theirs: void 421 +1721 / +1040,
# 1 1822 +5240 / +2162, 2 2749 +4554 / -882, 3 1490 +423 / -2108, 4+ 472
# -1464 / -2068.  Named ours: partner 1725 +5329 / +2632, bidder 1091 +2180
# / +232, nobody 419 +1585 / +1107, both 3719 +1380 / -5827.  Bought: BBA
# bid on to five of their major doubled on 1494 for +11534 / +10307 (the
# whole gain); we played undoubled on 2588 (+2042 / -2958) and doubled on
# 2858 (-3213 / -9309); other 14.
#
# FLIPPED 2026-12-14 (jdh8): the default is 8, so `base` now spells the
# knob off (`--ns-no-high-level-double-fit`) and a rerun measures the same
# pairs (`h8` is then the default spelled out).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-high-level-double-fit.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== high-level-double-fit A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    # `base` is the old default: the knob is 8 since 2026-12-14.
    arm base "$vul" --our-floor american-instinct --ns-no-high-level-double-fit
    arm h8 "$vul" --our-floor american-instinct --ns-high-level-double-fit 8
    arm h7 "$vul" --our-floor american-instinct --ns-high-level-double-fit 7
    arm h6 "$vul" --our-floor american-instinct --ns-high-level-double-fit 6
    diffpair h8 base "$vul"
    diffpair h7 base "$vul"
    diffpair h6 base "$vul"
    diffpair h7 h8 "$vul"
    diffpair h6 h7 "$vul"
done
log "=== high-level-double-fit A/B done"
