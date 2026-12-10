#!/bin/sh
# ab-second-double-floor.sh — an HCP floor for a second takeout double facing
# a silent partner at the three level
# (`decision.instinct.second_double_floor`) on the ladder arm, vs BBA, four
# cells, plain DD + perfect defense from one solve.  Arms are sequential and
# share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh second-double-floor \
#       scripts/ab-second-double-floor.sh ab-results/second-double-floor
#
# Why.  Class B of the ladder's doubles (docs/ml-opt-out.md §5, traced
# 2026-12-02).  The generic takeout double asks for shortness and 12 HCP (or
# 17 points, any shape) whoever has shown what, so a minimum that has already
# bid its hand doubles again and a partner who could not act a level lower
# must answer at the three level.  At the anchor `bc64fc7a` the net passes
# these; in the net-versus-ladder diff (409,600 boards, none + both) the 12 to
# 14 HCP three-level slice is 1,683 boards, +5,372 plain / +10,984 PD for the
# net.  The 15 to 16 and 17+ rows of class B (all levels) lose nearly as much
# per board (+1.88, +1.89 against +2.24), so strength may not be the fix:
# the `never` arm bounds the lane.
#
#   base   … --ns-second-double-floor 0 (no floor; the default until
#          2026-12-04, when the run below used the bare flags)
#   f15    … --ns-second-double-floor 15
#   f16    … --ns-second-double-floor 16
#   never  … --ns-second-double-floor 38 (no such double at all)
#
# The floor binds when we have made a non-pass call, partner has only passed,
# and their live bid is at the three level; it gates both the shape double
# (weight 90) and the 17-point double (weight 80).
#
# Read each arm against base: fired per cell, then by the doubler's HCP band
# (12-14, 15-16, 17+) and by who opened.  Check that every divergent board
# parts at our pass where base doubles a three-level bid.  f16 minus f15 is
# the 15-HCP band; never minus f16 is 16+.  Verdict per docs/measurement.md
# and docs/ml-opt-out.md §4: plain DD is the verdict, PD the guard;
# delta = 0.002 IMPs/board.  `american()` is checked by the seeded
# `smoke-default` identity (`scripts/smoke-identity.sh … default`).
#
# MEASURED 2026-12-04 at 73b79994 (tree of 980097c8; pueue 87,
# SEED_BASE=1796303001198478868, 819200 bd/arm/vul): all three arms WON 4/4
# on plain and 4/4 on PD.  IMPs/board, 95% CI, plain / PD:
#   f15   none  +0.0162 +-0.0012 / +0.0429 +-0.0018    7035 fired
#         ns    +0.0279 +-0.0014 / +0.0487 +-0.0020    5757 fired
#         ew    +0.0181 +-0.0014 / +0.0417 +-0.0019    7166 fired
#         both  +0.0318 +-0.0016 / +0.0537 +-0.0021    6001 fired
#   f16   none  +0.0181 +-0.0014 / +0.0520 +-0.0020    8783 fired
#         ns    +0.0328 +-0.0016 / +0.0598 +-0.0022    7232 fired
#         ew    +0.0201 +-0.0016 / +0.0500 +-0.0021    8909 fired
#         both  +0.0376 +-0.0017 / +0.0657 +-0.0023    7491 fired
#   never none  +0.0169 +-0.0017 / +0.0728 +-0.0024   13677 fired
#         ns    +0.0404 +-0.0020 / +0.0863 +-0.0027   11204 fired
#         ew    +0.0208 +-0.0019 / +0.0708 +-0.0026   14091 fired
#         both  +0.0475 +-0.0021 / +0.0962 +-0.0028   11684 fired
# Every divergent board (109030 rows) parts at our pass where base doubles a
# three-level bid, and the arms nest exactly, so any floor reads off `never`
# by the doubler's HCP.  Pooled over the cells, boards / plain per board /
# PD per board:
#   12-14  25959  +2.97  +5.90      17   5254  +1.40  +4.90
#   15      6456  +1.85  +5.14      18   3570  -0.03  +4.06
#   16      5923  +1.49  +4.69      19+  3494  -0.63  +3.66
# 15, 16 and 17 each gain on plain in all four cells; 18 and up lose when we
# are not vulnerable (18: none -0.0012 +-0.0004, ew -0.0006 +-0.0005).  They
# opened 28452 boards +2.18, we opened 22204 +1.84: no side stands out.
# The best single floor is 18, not run as an arm; off `never` it reads
#   none +0.0200 / +0.0664, ns +0.0397 / +0.0779,
#   ew   +0.0226 / +0.0630, both +0.0460 / +0.0855.
# Default `Some(18)` since 2026-12-04 (jdh8).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-second-double-floor.sh RESULTS_DIR}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence'
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== second-double-floor A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --ns-second-double-floor 0
    for floor in 15 16; do
        arm "f$floor" "$vul" --our-floor american-instinct --ns-second-double-floor "$floor"
        diffpair "f$floor" base "$vul"
    done
    arm never "$vul" --our-floor american-instinct --ns-second-double-floor 38
    diffpair never base "$vul"
done
log "=== second-double-floor A/B done"
