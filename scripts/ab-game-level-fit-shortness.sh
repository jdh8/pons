#!/bin/sh
# ab-game-level-fit-shortness.sh — shortness in their major game's suit is
# worth a trump to the fit bid (`decision.instinct.game_level_fit_shortness`)
# on the ladder arm, vs BBA, four cells, plain DD + perfect defense from one
# solve.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh game-level-fit-shortness \
#       scripts/ab-game-level-fit-shortness.sh ab-results/game-level-fit-shortness
#
#   base  … --ns-no-game-level-fit-shortness  (the default when this ran:
#           ten known trumps)
#   s1    … --ns-game-level-fit-shortness 1   (nine with a singleton or void)
#   s0    … --ns-game-level-fit-shortness 0   (nine with a void)
#
# Why.  The fifth worklist (docs/ml-opt-out/worklists.md, anchor a8225c79):
# net `4S` against the ladder's pass is 1,906 boards, +6,012 plain / +4,257
# PD IMPs of 409,600, the largest pair positive on both scorers.  With
# partner having shown spades it is 865 boards, +3,082 / +2,053, of them 316
# over their `4H` (+1,445 / +1,034): true nine-card fits, which
# `game_level_fit = Some(10)` passes.  Over the 865, by the bidder's
# shortest side suit: void +6.6 plain a board, singleton +3.9, doubleton
# +2.7, none shorter than three -0.5.
#
# The ninth trump was already priced, and lost: `f9 - f10` in
# scripts/ab-game-level-fit.sh (pueue 23, 700da77f, 819,200 boards per arm
# per cell).  Cut by the bidder's length in the suit of their live bid, its
# boards over their `4H` / `4S` split (none / ns / ew / both, plain IMPs):
#   at most one card   6,929 boards  +5,275 / +2,263 / +8,023 / +4,707
#                                PD  +3,839 / +1,118 / +6,210 / +3,537
#   two or more       17,882 boards    +976 / -9,482 / +10,116 / -2,394
#                                PD  -3,458 / -13,115 / +5,247 / -5,656
# Over their five-level bid a singleton lost (3,484 boards, -5,228 plain)
# and only a void paid (907, +3,662), so the knob leaves those alone.
#
# PREDICTED for s1 - base from that cut, IMPs/board plain / PD:
#   none +0.0064 / +0.0047   ns +0.0028 / +0.0014
#   ew   +0.0098 / +0.0076   both +0.0057 / +0.0043
# and for s0 - base about +0.0020 plain in every cell (1,150 boards, +6,563
# plain / +5,675 PD pooled).  The cut was chosen after reading pueue 23, so
# it is a lead; this is its fresh-seed confirmation.  The base has moved
# since (the high-level doubles), so the prediction is a size, not a bound.
#
# PRE-REGISTERED (2026-12-13, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md);
# against BBA a PD loss is recorded and is no veto.
#   - s1 wins plain in all four cells -> `Some(1)` is proposed to jdh8 as
#     the default.  The flip is his and owes `scripts/smoke-identity.sh …
#     default` (game_level_fit moved 2 of 400,000 `american()` auctions).
#   - s1 does not, s0 wins plain 4/4 -> `Some(0)` is proposed instead.
#   - Neither -> stays `None`; trace the worst boards by class first.
# Read first: fired per cell, and that every divergent board parts at our
# four- or five-level suit bid where base passes over their live undoubled
# `4H` or `4S`, the bidder holding at most one (s1) or no (s0) card in it.
# Break down by cell, by our level (four / five), by their suit, by void /
# singleton (`s1 - s0`), by who named our suit (bidder, partner, both), by
# our vulnerability, and by who bought the contract.
#
# MEASURED 2026-12-13 at 1c3fb169 (pueue 2 `game-level-fit-shortness`,
# SEED_BASE=1797124736369638618, 819200 bd/arm/vul), total IMPs (IMPs/board
# +- 95%):
#   pair       vul   fired  plain DD                      PD
#   s1 - base  none  1779   +3921 (+0.004786 +-0.000741)  +2875 (+0.003510 +-0.000701)
#   s1 - base  ns    1521   +797  (+0.000973 +-0.000780)  -208  (-0.000254 +-0.000758)
#   s1 - base  ew    1784   +6517 (+0.007955 +-0.000902)  +5320 (+0.006494 +-0.000874)
#   s1 - base  both  1580   +3080 (+0.003760 +-0.000854)  +2062 (+0.002517 +-0.000811)
#   s0 - base  none  293    +1375 (+0.001678 +-0.000347)  +1191 (+0.001454 +-0.000315)
#   s0 - base  ns    233    +1020 (+0.001245 +-0.000348)  +912  (+0.001113 +-0.000318)
#   s0 - base  ew    302    +1705 (+0.002081 +-0.000414)  +1456 (+0.001777 +-0.000387)
#   s0 - base  both  244    +1266 (+0.001545 +-0.000376)  +1133 (+0.001383 +-0.000343)
#   s1 - s0    none  1486   +2546 (+0.003108 +-0.000655)  +1684 (+0.002056 +-0.000627)
#   s1 - s0    ns    1288   -223  (-0.000272 +-0.000698)  -1120 (-0.001367 +-0.000688)
#   s1 - s0    ew    1482   +4812 (+0.005874 +-0.000802)  +3864 (+0.004717 +-0.000784)
#   s1 - s0    both  1336   +1814 (+0.002214 +-0.000766)  +929  (+0.001134 +-0.000734)
# s1 wins plain 4/4 (PD 3/4, non-inferior at ns): `Some(1)` is proposed to
# jdh8 (the flip is his and owes the smoke identity).  s0 wins both 4/4.
# Against PREDICTED: same order of cells, about 0.002 IMPs/board smaller
# in each.  All 6664 s1 boards part at our four- or five-level suit bid
# over their live undoubled 4H / 4S on at most one card in it; base passes
# on 5785 (+11108 plain / +8274 PD), doubles on 878 (+3222 / +1789, the
# high-level double, which the read-first line above did not foresee) and
# bids on 1.  Where base passes: void 896 +4378 / +3891, singleton 4889
# +6730 / +4383; the singleton by cell none 1293 +2001 / +1406, ns 1162
# -699 / -1285, ew 1266 +4250 / +3603, both 1168 +1178 / +659.  4S over 4H
# 2112 +5877 / +4333, a five-level bid 3673 +5231 / +3941.  We bought it
# on 3823 (+5135 / -291), BBA bid on on 1962 (+5973 / +8565).
#
# FLIPPED 2026-12-13 (jdh8): the default is 1, so `base` now spells the
# discount off (`--ns-no-game-level-fit-shortness`) and a rerun measures
# the same pairs.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-game-level-fit-shortness.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== game-level-fit-shortness A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    # `base` is the old default: the discount is 1 since 2026-12-13.
    arm base "$vul" --our-floor american-instinct --ns-no-game-level-fit-shortness
    arm s1 "$vul" --our-floor american-instinct --ns-game-level-fit-shortness 1
    arm s0 "$vul" --our-floor american-instinct --ns-game-level-fit-shortness 0
    diffpair s1 base "$vul"
    diffpair s0 base "$vul"
    diffpair s1 s0 "$vul"
done
log "=== game-level-fit-shortness A/B done"
