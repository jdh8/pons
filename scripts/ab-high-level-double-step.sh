#!/bin/sh
# ab-high-level-double-step.sh — one count either side of the ladder's
# high-level penalty double (`decision.instinct.double_over_our_game`,
# `decision.instinct.high_level_double`) on the ladder arm, vs BBA, four
# cells, plain DD + perfect defense from one solve.  Arms are sequential and
# share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh high-level-double-step \
#       scripts/ab-high-level-double-step.sh ab-results/high-level-double-step
#
#   ctl   … --ns-double-over-our-game 14 --ns-high-level-double 19
#   g13   … --ns-double-over-our-game 13 --ns-high-level-double 19
#   g15   … --ns-double-over-our-game 15 --ns-high-level-double 19
#   h18   … --ns-double-over-our-game 14 --ns-high-level-double 18
#   h20   … --ns-double-over-our-game 14 --ns-high-level-double 20
#
# Why.  `scripts/ab-high-level-double.sh` (pueue `high-level-double`, read
# 2026-12-12) has `g14h19` winning plain 4/4 against the default, and it is
# the arm proposed to jdh8.  The counts came from a replay sized on the
# anchor's boards.  On the A/B's own boards, by true combined HCP: over our
# game the double still gains at 18-19 (6,067 boards, +0.73 plain a board)
# and loses below (2,450 boards, -1.86); otherwise it loses at 18-19 (2,516,
# -1.98) and at 20-21 (8,384, -0.56) and gains from 22.  The rule counts our
# HCP plus partner's shown floor, not true HCP, so whether 13 or 15, 18 or
# 20 is the better count is not readable from that run.
#
# PRE-REGISTERED (2026-12-12, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md);
# against BBA a PD loss is recorded and is no veto.  Each arm is read
# against `ctl`.
#   - An arm that wins plain in all four cells replaces its count in the
#     proposal to jdh8 (13 or 15 for 14; 18 or 20 for 19).  Both arms of one
#     knob cannot win; if both knobs move, the two moves are proposed
#     together as a recorded gap (never measured as one arm).
#   - Otherwise 14 and 19 stand.  A step that is plain non-inferior 4/4 is
#     recorded as flat; a step with a plain loss in any cell is recorded as
#     the wrong side.
#   - Nothing flips on this run: the flip is jdh8's and owes
#     `scripts/smoke-identity.sh ... default`.
# Read first: fired per cell, and that every divergent board parts at one
# arm's double where the other passes.  Break down by cell, by their bid,
# and by true combined HCP.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-high-level-double-step.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== high-level-double-step A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm ctl "$vul" --our-floor american-instinct --ns-double-over-our-game 14 \
        --ns-high-level-double 19
    arm g13 "$vul" --our-floor american-instinct --ns-double-over-our-game 13 \
        --ns-high-level-double 19
    arm g15 "$vul" --our-floor american-instinct --ns-double-over-our-game 15 \
        --ns-high-level-double 19
    arm h18 "$vul" --our-floor american-instinct --ns-double-over-our-game 14 \
        --ns-high-level-double 18
    arm h20 "$vul" --our-floor american-instinct --ns-double-over-our-game 14 \
        --ns-high-level-double 20
    diffpair g13 ctl "$vul"
    diffpair g15 ctl "$vul"
    diffpair h18 ctl "$vul"
    diffpair h20 ctl "$vul"
done
log "=== high-level-double-step A/B done"
