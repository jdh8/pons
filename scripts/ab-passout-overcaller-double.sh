#!/bin/sh
# ab-passout-overcaller-double.sh — spare the light `1NT` overcaller in the
# pass-out seat the wide two-level double floor
# (`decision.instinct.passout_overcaller_double_below`) on the ladder arm, vs
# BBA, four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh passout-overcaller-double \
#       scripts/ab-passout-overcaller-double.sh \
#       ab-results/passout-overcaller-double
#
#   base    … (the default: `wide_two_level_double_floor` 19 binds everyone)
#   b17     … --ns-passout-overcaller-double-below 17
#
# Why.  `(1♠) 1NT (2♠) - -`: both runs of the wide floor vs BBA
# (scripts/ab-wide-two-level-double-floor.sh) lost on plain where the floor
# stops a 15-16 HCP overcaller's second double in the pass-out seat and
# gained at 17-18.  Round 2 (pueue 15, 3,276,800 boards over four cells):
# 15-16 HCP 2,993 boards, -0.51 plain / +0.37 PD per board (-1,524 / +1,118
# IMPs); 17-18 HCP 2,422 boards, +1.77 / +4.91.  `b17` hands the 15-16 back.
#
# Predicted, pooled: plain about +0.0005 IMPs/board, PD about -0.0003, on
# roughly 750 fired boards per cell.  The band was read off two runs' boards,
# so this is the confirmation on a fresh seed.
#
# Read: fired per cell; check that every divergent board parts at our double
# where base passes, that our first call was a `1NT` overcall, partner
# silent, the last call a pass, and the doubler under 17 HCP.  Verdict per
# docs/measurement.md and docs/ml-opt-out.md §4: plain DD is the verdict, PD
# the guard, delta = 0.002 IMPs/board.  A predicted effect this far inside
# delta can win a cell only on its CI; a wash here is inconclusive, and the
# predicted PD loss makes a plain-only win NDNT-suspect (against BBA the real
# doubles are already in plain, so record it, no veto).  The default stays
# None until jdh8 flips it; a flip owes `scripts/smoke-identity.sh`.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-passout-overcaller-double.sh RESULTS_DIR}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence'
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== passout-overcaller-double A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm b17 "$vul" --our-floor american-instinct --ns-passout-overcaller-double-below 17
    diffpair b17 base "$vul"
done
log "=== passout-overcaller-double A/B done"
