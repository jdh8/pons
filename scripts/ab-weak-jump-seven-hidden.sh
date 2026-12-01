#!/bin/sh
# ab-weak-jump-seven-hidden.sh — the seven-card weak jump read as the
# six-card jump, and a fresh-seed confirmation of floor 4 read as 5, vs BBA,
# four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh weak-jump-seven-hidden \
#       scripts/ab-weak-jump-seven-hidden.sh ab-results/weak-jump-seven-hidden
#
# Why.  Pueue 75 (`scripts/ab-weak-jump-read-floor.sh`): the seven-card
# jump on 0-4 HCP lost plain, -0.0003 to -0.0010 IMPs/board.  Its own jumps
# won +346 to +496 a cell; advancer, reading `2M` as six or seven cards with
# no point floor, stopped competing over the ordinary six-card jump (-746 to
# -1,125 a cell).  `weak_jump_seven_card` now reads as the six-card jump, so
# advancer's reading is base's.  Floor 4 read as 5 won plain (ew and both
# CI-clear, none and ns inside the CI) and its default flip is jdh8's: a
# second seed, and the two together.
#
#   base   the default
#   r5     --ns-weak-jump-overcall-points 4 --ns-weak-jump-overcall-read-points 5
#   s7     --ns-weak-jump-seven-card (now hidden from the reading)
#   r5s7   both
#
# Read s7 and r5 against base, r5s7 against r5 (does s7 stack?).  For s7,
# split the jumper's new 2M (seven cards, 0-4 HCP) from the rest; the rest
# should be near empty now.  The gate is `theirs`.  Verdict per
# docs/measurement.md: plain DD is the verdict, PD the guard (against BBA a
# PD loss is recorded, not a veto); delta = 0.002 IMPs/board.  DD is blind
# to obstruction.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-weak-jump-seven-hidden.sh RESULTS_DIR}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence'
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

R5='--ns-weak-jump-overcall-points 4 --ns-weak-jump-overcall-read-points 5'
log "=== weak-jump-seven-hidden A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul"
    # shellcheck disable=SC2086
    arm r5 "$vul" $R5
    arm s7 "$vul" --ns-weak-jump-seven-card
    # shellcheck disable=SC2086
    arm r5s7 "$vul" $R5 --ns-weak-jump-seven-card
    for pair in "r5 base" "s7 base" "r5s7 r5"; do
        set -- $pair
        gatepair "$1" "$2" "$vul" theirs \
            || log "isolation gate $1 vs $2 ($vul) FAILED, scoring anyway"
        diffpair "$1" "$2" "$vul"
    done
done
log "=== weak-jump-seven-hidden A/B done"
