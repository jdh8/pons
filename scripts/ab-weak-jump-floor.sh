#!/bin/sh
# ab-weak-jump-floor.sh — the weak single-jump overcall's point floor
# (`defense.weak_jump_overcall_points`, default 8), vs BBA, four cells, plain
# DD + perfect defense from one solve.  Arms are sequential and share one
# persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh weak-jump-floor \
#       scripts/ab-weak-jump-floor.sh ab-results/weak-jump-floor
#
# Why.  Lead 6 of the BBA anchor `bc64fc7a` (docs/bba-gap-campaign.md): over
# their `1m` / `1♥` we pass where BBA jumps to `2M`, 1,571 rows, -2,554 plain
# / -937 PD.  The dense slice is six cards on 5-7 HCP, below our 8-point
# floor: 1,146 rows, -1,574 / -390.  This is the band-edge sweep
# docs/defensive-overcalls.md O6 owes (floor 8 -> 6), never run before.
#
#   base  the default, floor 8
#   p6    --ns-weak-jump-overcall-points 6
#   p5    --ns-weak-jump-overcall-points 5
#
# Each arm only adds jumps on hands that pass by default (a lower floor never
# removes one), so its fired set is the hands the floor admits.  The floor
# also moves `(1♣) 2♦`.  The gate is `theirs`.
#
# Verdict per docs/measurement.md: plain DD is the verdict, PD the guard
# (against BBA a PD loss is recorded, not a veto); delta = 0.002 IMPs/board.
# DD is blind to obstruction, so a negative here is not a refutation.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-weak-jump-floor.sh RESULTS_DIR}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence'
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== weak-jump-floor A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul"
    arm p6 "$vul" --ns-weak-jump-overcall-points 6
    arm p5 "$vul" --ns-weak-jump-overcall-points 5
    for on in p6 p5; do
        gatepair "$on" base "$vul" theirs \
            || log "isolation gate $on vs base ($vul) FAILED, scoring anyway"
        diffpair "$on" base "$vul"
    done
done
log "=== weak-jump-floor A/B done"
