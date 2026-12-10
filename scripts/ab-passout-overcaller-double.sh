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
# None until jdh8 flips it; a flip owes `scripts/smoke-identity.sh … default`.
#
# MEASURED 2026-12-08 at dd99a99d (pueue 20, SEED_BASE=1796657277179657172,
# 819200 bd/arm/vul): the exemption pays only when we are not vulnerable.
# IMPs/board, 95% CI, plain / PD:
#   b17   none  +0.0008 +-0.0003 / +0.0001 +-0.0003    843 fired
#         ns    +0.0002 +-0.0003 / -0.0013 +-0.0004    800 fired
#         ew    +0.0008 +-0.0003 / +0.0002 +-0.0004    768 fired
#         both  -0.0001 +-0.0004 / -0.0015 +-0.0005    790 fired
# Plain win / non-inferior / win / non-inferior; PD non-inferior / loss /
# non-inferior / loss.  All 3201 divergent boards are in scope (our double
# where base passes, 1NT overcall, partner silent, pass-out seat, 15-16 HCP).
# Boards / plain IMPs / PD IMPs:
#   15 HCP  none 498 +298  -44   ew 453 +327  +53
#           ns   475  -55 -733   both 469 -178 -812
#   16 HCP  none 345 +365 +126   ew 315 +290  +87
#           ns   325 +180 -306   both 321 +120 -418
# The default stays None.  CLOSED by jdh8 2026-12-08: no not-vulnerable-only
# scope is built (best case about +0.0008 in two cells, under half of delta).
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
