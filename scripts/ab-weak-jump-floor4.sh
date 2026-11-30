#!/bin/sh
# ab-weak-jump-floor4.sh — the weak single-jump overcall's point floor at 4
# against the shipped 5 (`defense.weak_jump_overcall_points`), vs BBA, four
# cells, plain DD + perfect defense from one solve.  Arms are sequential and
# share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh weak-jump-floor4 \
#       scripts/ab-weak-jump-floor4.sh ab-results/weak-jump-floor4
#
# Why.  The floor sweep (`scripts/ab-weak-jump-floor.sh`, pueue 61) was
# monotone: 5 beat 6, which beat 8, so the edge is not yet found.  Floor 5
# shipped default-on 2026-11-30 (93786d85).  BBA's lead-6 slice also held six
# cards on 0-4 HCP (244 rows, -337 plain / -50 PD).
#
#   base  the default, floor 5
#   p4    --ns-weak-jump-overcall-points 4
#
# MEASURED 2026-12-01 (pueue 68, worktree at 659c5a73; seed
# 1796045237038357295; 819,200 bd/cell; gate PASSED 4/4).  p4 vs base,
# IMPs/board none / ns / ew / both:
#
#   plain  -0.0002 / -0.0001 / +0.0002 / +0.0003  (CI +-0.0004..0.0005)
#   PD     -0.0000 / -0.0001 / +0.0002 / +0.0003  all non-inferior
#   fired  0.10% / 0.09% / 0.10% / 0.09%
#
# A wash.  The jumper's new hands (six cards, 0-4 HCP, ~440 bd/cell) win
# +481 / +388 / +653 / +549 plain; advancer, reading the 4-point floor,
# passes where base raised (first divergence an NS pass, ~300 bd/cell):
# -625 / -368 / -447 / -172 plain.  Default stays 5; no arm at 3.
#
# A lower floor only adds jumps on hands that pass at 5.  The gate is
# `theirs`.  Verdict per docs/measurement.md: plain DD is the verdict, PD the
# guard (against BBA a PD loss is recorded, not a veto); delta = 0.002
# IMPs/board.  DD is blind to obstruction, so a negative is not a refutation.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-weak-jump-floor4.sh RESULTS_DIR}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence'
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== weak-jump-floor4 A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul"
    arm p4 "$vul" --ns-weak-jump-overcall-points 4
    gatepair p4 base "$vul" theirs \
        || log "isolation gate p4 vs base ($vul) FAILED, scoring anyway"
    diffpair p4 base "$vul"
done
log "=== weak-jump-floor4 A/B done"
