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
#   base   --our-floor american-instinct (the default: no floor)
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
# delta = 0.002 IMPs/board.  `american()` is untouched by construction: the
# default is `None`.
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
    arm base "$vul" --our-floor american-instinct
    for floor in 15 16; do
        arm "f$floor" "$vul" --our-floor american-instinct --ns-second-double-floor "$floor"
        diffpair "f$floor" base "$vul"
    done
    arm never "$vul" --our-floor american-instinct --ns-second-double-floor 38
    diffpair never base "$vul"
done
log "=== second-double-floor A/B done"
