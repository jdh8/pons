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
#   base  floor 8 (the default until 2026-11-30, now passed explicitly)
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
# MEASURED 2026-11-30 (pueue 61, sha 0c2eb94d; seed 1795985151815169706;
# 819,200 bd/cell).  IMPs/board none / ns / ew / both, 95% CI about ±0.001:
#
#   p5 vs base  plain +0.0016 / +0.0012 / +0.0030 / +0.0019  (win 4/4)
#               PD    +0.0011 / +0.0001 / +0.0022 / +0.0007  (no loss)
#               fired 3901 / 3807 / 3852 / 3735 (0.46-0.48%)
#   p6 vs base  plain +0.0011 / +0.0008 / +0.0022 / +0.0012  (win 3/4, ns NI)
#               PD    +0.0006 / -0.0001 / +0.0016 / +0.0002  (no loss)
#               fired 2937 / 2896 / 2968 / 2850 (0.35-0.36%)
#
# Isolation gate passed in every pair.  The gain is the jump itself (`1♣ 2♠`
# +1,886 plain over four cells, `1♣ 2♦` +1,463, `1♥ 2♠` +1,428); what gives
# some back is advancer's raise level (`1♦ 2♥ - 3♥` where base bid `4♥`,
# -314).  The sweep is monotone (5 > 6 > 8), so the floor's edge is not yet
# found.  Default stays 8; the flip to 5 is jdh8's.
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
    arm base "$vul" --ns-weak-jump-overcall-points 8
    arm p6 "$vul" --ns-weak-jump-overcall-points 6
    arm p5 "$vul" --ns-weak-jump-overcall-points 5
    for on in p6 p5; do
        gatepair "$on" base "$vul" theirs \
            || log "isolation gate $on vs base ($vul) FAILED, scoring anyway"
        diffpair "$on" base "$vul"
    done
done
log "=== weak-jump-floor A/B done"
