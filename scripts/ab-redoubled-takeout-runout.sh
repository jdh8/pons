#!/bin/sh
# ab-redoubled-takeout-runout.sh — the advance of partner's takeout double
# over their redouble (`… (bid) X (XX)`,
# `decision.instinct.redoubled_takeout_runout`) on the ladder arm, vs BBA,
# four cells, plain DD + perfect defense from one solve.  Arms are sequential
# and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh redoubled-takeout-runout \
#       scripts/ab-redoubled-takeout-runout.sh ab-results/redoubled-takeout-runout
#
# Why.  Class A of the ladder's doubles (docs/ml-opt-out.md §5, traced
# 2026-12-02).  The ladder reads partner's double as live only after RHO's
# pass, so over BBA's redouble the advancer takes the unforced pass, the
# doubler passes too, and they play a redoubled partscore.  At the anchor
# `bc64fc7a` the net-versus-ladder diff holds 737 such boards of 409,600
# (none + both): +8,147 plain for the net, +11.05 a board, they made 651.
#
#   base    --our-floor american-instinct
#   runout  the same, plus --ns-redoubled-takeout-runout: the advancer bids
#           over the redouble as over a pass (cheapest four-card suit, the
#           notrump escape; a trump stack still sits, four small trumps no
#           longer defend)
#
# Read runout against base: fired per cell, then by the first divergent call
# (our suit / notrump escape against base's pass) and by the level they were
# redoubled at.  No opener gate: the rule fires whoever opened.  Instead
# check that every divergent board parts at our call over `X (XX)`.  Verdict per
# docs/measurement.md and docs/ml-opt-out.md §4 (a ladder rule the net arm
# never runs): plain DD is the verdict, PD the guard (PD drops a real double
# from a making contract, so expect PD to understate this one; against BBA a
# PD loss is recorded, not a veto); delta = 0.002 IMPs/board.  `american()` is
# untouched by construction: the knob is default off, and on it is inert
# under the net floor (`redoubled_takeout_runout_is_inert_under_the_net_floor`).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-redoubled-takeout-runout.sh RESULTS_DIR}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence'
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== redoubled-takeout-runout A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm runout "$vul" --our-floor american-instinct --ns-redoubled-takeout-runout
    diffpair runout base "$vul"
done
log "=== redoubled-takeout-runout A/B done"
