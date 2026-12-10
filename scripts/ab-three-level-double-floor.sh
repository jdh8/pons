#!/bin/sh
# ab-three-level-double-floor.sh — an HCP floor for every takeout double of
# their three-level bid (`decision.instinct.three_level_double_floor`) on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh three-level-double-floor \
#       scripts/ab-three-level-double-floor.sh ab-results/three-level-double-floor
#
#   base    … --ns-three-level-double-floor 0  (no floor beyond
#             `second_double_floor`)
#   d15     … --ns-three-level-double-floor 15
#   d18     … --ns-three-level-double-floor 18
#   never   … --ns-three-level-double-floor 38
#
# Why.  docs/ml-opt-out.md §5, "The ladder's three-level doubles".  The
# generic takeout double asks for shortness and 12 HCP (or 17 points, any
# shape) at any level through three.  `second_double_floor` (default 18)
# gates it only for a hand that has acted facing a silent partner.  At the
# BBA anchor a8db8257 (net minus ladder, 409,600 boards, none + both) the
# ladder still doubles their three-level bid where the net passes on 2,601
# boards, +6,868 plain / +17,617 PD IMPs for the net (+2.64 plain a board;
# the two- and one-level doubles are +0.88 and +0.93).  By who has acted:
# both partners bid 1,219 boards +3,603 plain / +8,913 PD; nobody on our
# side 616 / +1,774 / +3,715; partner bid and we are silent 284 / +505 /
# +1,711; we bid and partner doubled 229 / +612 / +1,652; the gated class
# (we bid, partner silent) is down to 157 / +108.  By the doubler's HCP,
# both partners bidding: 12-13 +3.00 a board, 14-15 +2.98, 16-17 +2.97,
# 18-19 +2.07, so strength may not be the fix: the `never` arm bounds the
# lane.
#
# `Some(n)` demands `n` HCP of either generic double whenever their live bid
# is at the three level; the second-double floor still binds where it did.
# A ladder rule the net arm never runs (docs/ml-opt-out.md §4, first row).
#
# The trace sees only boards where the net passes; the floor also removes
# doubles the net makes, so no prediction is made.
#
# PRE-REGISTERED (2026-12-08, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
#   - The highest arm that wins plain in all four cells, and is not beaten
#     on plain by a lower arm in any cell beyond delta, is proposed to jdh8
#     as the default.  PD is expected to win with it; a PD loss against BBA
#     is recorded, not a veto.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - No arm wins plain 4/4 -> stays off; read the classes below before
#     calling it dead: a class that wins alone is the next knob.
# Read first: fired per cell, and that every divergent board parts at base's
# double of their three-level bid where the arm passes.  Break down by who
# has acted (both partners, nobody, partner only, we bid and partner
# doubled, we acted and partner silent), by the doubler's HCP in two-point
# bands, by length in their suit, by seat (direct, pass-out), and by our
# vulnerability.  The classes are what a narrower default would be cut from.
#
# MEASURED 2026-12-09 at 5d33cd58 (pueue 28, tree of 11ef7411,
# SEED_BASE=1796717027273325159, 819200 bd/arm/vul): d15 WINS plain 4/4 and
# PD 4/4; d18 is inconclusive at none, never loses there.  First branch: d15
# is the highest arm winning plain 4/4 and is proposed to jdh8 as the
# default.  IMPs/board, 95% CI, plain / PD:
#   d15-base    none  +0.0021 +-0.0011 / +0.0372 +-0.0017    7356 fired
#               ns    +0.0135 +-0.0012 / +0.0376 +-0.0018    5256 fired
#               ew    +0.0060 +-0.0012 / +0.0413 +-0.0018    7386 fired
#               both  +0.0169 +-0.0013 / +0.0431 +-0.0019    5444 fired
#   d18-base    none  -0.0006 +-0.0014 / +0.0588 +-0.0021   11751 fired
#               ns    +0.0166 +-0.0016 / +0.0549 +-0.0022    8085 fired
#               ew    +0.0074 +-0.0016 / +0.0662 +-0.0024   11776 fired
#               both  +0.0217 +-0.0017 / +0.0631 +-0.0023    8278 fired
#   never-base  none  -0.0052 +-0.0017 / +0.0755 +-0.0025   15511 fired
#               ns    +0.0176 +-0.0018 / +0.0695 +-0.0025   10574 fired
#               ew    +0.0054 +-0.0018 / +0.0848 +-0.0027   15691 fired
#               both  +0.0244 +-0.0020 / +0.0811 +-0.0026   10897 fired
# The marginal band, plain: d18-d15 -0.0028 / +0.0031 / +0.0014 / +0.0048,
# never-d18 -0.0046 / +0.0011 / -0.0019 / +0.0027.  Vulnerable (ns, both)
# every higher floor still gains; at none the 15-17 doubles earn their keep.
# All 25442 d15 and 52673 never boards part at base's double of their
# three-level bid where the arm passes.  never-base pooled is what every
# double is worth to the ARM that drops it, boards / plain per board / PD
# per board (positive = the double loses):
#   both partners bid        23667  +1.45  +5.70
#   we bid, partner doubled   3431  +1.24  +5.76
#   partner only              4597  +0.64  +5.17
#   we acted, partner silent  7082  -0.12  +4.04   (18+ by second_double_floor)
#   nobody                   13896  -0.43  +3.44
#   12-13 HCP                19176  +1.41  +5.34
#   14-15                    11319  +0.61  +4.63
#   16-17                     9395  +0.28  +4.71
#   18-19                     9935  +0.15  +4.60
#   20+                       2848  -1.25  +3.47
#   direct                   32531  +0.70  +4.79
#   pass-out                 20142  +0.58  +4.91
#   their suit: void          2388  -1.66  +0.90
#               singleton    12806  -0.68  +2.85
#               doubleton    22817  +0.82  +5.20
#               three+       14662  +1.94  +6.64
# Length in their suit sorts the doubles better than strength does.  With
# three or more cards the double loses in every HCP band (+2.39 / +1.94 /
# +1.69 / +1.73 / +0.59 from 12-13 up), with a doubleton in every band
# under 20, with a void it wins in every band (-0.37 at 12-13, -1.62 to
# -4.26 above), with a singleton from 14 up (-0.71 to -2.76).  The floor at
# 15 cuts across that: d15-base by length is void 918 -0.58 / +0.88,
# singleton 5709 +0.19 / +3.13, doubleton 12212 +1.35 / +5.63, three 6603
# +2.19 / +6.53, and above it 15070 doubles on 16+ HCP with a doubleton or
# longer stay in and lose 11670 plain IMPs.  A shortness gate is the lead
# for the next knob; it was read off this run, so it is not a verdict.
# FLIPPED 2026-12-09 (jdh8): the default is Some(15).  The arms below are
# spelled out so a rerun still measures the floor: base = floor 0 (none).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-three-level-double-floor.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== three-level-double-floor A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --ns-three-level-double-floor 0
    arm d15 "$vul" --our-floor american-instinct --ns-three-level-double-floor 15
    arm d18 "$vul" --our-floor american-instinct --ns-three-level-double-floor 18
    arm never "$vul" --our-floor american-instinct --ns-three-level-double-floor 38
    diffpair d15 base "$vul"
    diffpair d18 base "$vul"
    diffpair never base "$vul"
    diffpair d18 d15 "$vul"
    diffpair never d18 "$vul"
done
log "=== three-level-double-floor A/B done"
