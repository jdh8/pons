#!/bin/sh
# ab-four-level-overcall-five.sh — a points floor of its own for the
# five-card four-level overcall
# (`decision.instinct.four_level_overcall_five_points`, default `None`: the
# six-card floor) on the ladder arm, vs BBA, four cells, plain DD + perfect
# defense from one solve.  Arms are sequential and share one persistent
# fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh four-level-overcall-five \
#       scripts/ab-four-level-overcall-five.sh ab-results/four-level-overcall-five
#
#   base  … (the default since 2026-12-15: six cards on 10 points, or five
#           with at most a singleton in their suit on the same 10)
#   q13   … --ns-four-level-overcall-five-points 13   (five cards need 13)
#
# Why.  In the `four-level-overcall` read (docs/ml-opt-out/four-level-
# overcall.md) the five-card step earned its plain on 13+ HCP in every cell;
# under 13 HCP it lost when we were vulnerable (ns: 410 boards, -491 plain /
# -892 PD IMPs; both: 464, +133 / -254) and gained when we were not (none:
# 435, +275 / -61; ew: 472, +993 / +586).
#
# Prediction from that trace (HCP bands; the rule counts points): q13 about
# +0.0006 plain at ns, -0.0002 at both, -0.0003 at none, -0.0012 at ew.  A
# 4/4 win is not expected; the run measures the split.
#
# PRE-REGISTERED (jdh8, 2026-12-15, before any number is read).  delta =
# 0.002 IMPs/board; plain DD is the verdict, PD the guard; against BBA a PD
# loss is recorded and is no veto.
#   - q13 replaces the default only on a plain win in all four cells;
#     otherwise the knob stays `None`.
#   - q13 wins plain at ns and both and loses at none and ew -> a
#     vulnerable-only floor is proposed to jdh8, not built.
# Read first: fired per cell, and that every divergent board parts at base's
# 4H or 4S on a five-card suit where q13 passes or doubles.  Break down by
# cell, points, seat (direct / balancing) and final contract.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-four-level-overcall-five.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== four-level-overcall-five A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm q13 "$vul" --our-floor american-instinct --ns-four-level-overcall-five-points 13
    diffpair q13 base "$vul"
done
log "=== four-level-overcall-five A/B done"
