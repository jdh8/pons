#!/bin/sh
# ab-flip-gate.sh — the ML flip's gate (docs/ml-opt-out.md §6) as a dress
# rehearsal: `american_instinct()` with the flip ledger's knobs on, against
# `american()`, vs BBA, four cells, a fresh seed, plain DD + perfect defense
# from one solve.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh flip-gate \
#       scripts/ab-flip-gate.sh ab-results/flip-gate
#
#   net     … --our-floor american            (the shipped default)
#   ladder  … --our-floor american-instinct --ns-three-level-fit 10
#             --ns-three-level-fit-not-vulnerable 9
#             (the flip ledger as of 2026-12-26; add a flag here when a row
#             joins the ledger)
#
# Why.  The anchor reads the net floor's paired worth at 204,800 boards in
# cells none and both and without the ledger's knobs (+0.142 plain / +0.144
# PD at `4b21316e`).  The gate asks four cells on a fresh seed with them.
# This run is that measurement at eight times the anchor's boards.  It is
# expected to FAIL the gate: the ladder side has to be non-inferior at
# delta = 0.002 and the worth is seventy times that.  What it buys is the
# price of an early flip per cell, which is jdh8's call as a recorded
# trade-off, and a four-cell worklist of where the worth sits.
#
# PRE-REGISTERED (2026-12-26, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  The pair is ladder -
# net; delta = 0.002 IMPs/board; plain DD is the verdict, PD is reported
# beside it.  A scorer's verdict is its worst cell.
#   - ladder is non-inferior or wins plain 4/4 -> the gate is passed on the
#     BBA side; the flip is proposed to jdh8 with the BEN reading
#     (scripts/ab-ben-flip-gate.sh) beside it.
#   - Otherwise (expected) -> no flip is proposed.  The record is the price
#     per cell, plain and PD, in docs/ml-opt-out.md §6 and §10, and the
#     worklist by first divergent call from the jsonl
#     (scripts/floor-divergence.py), with the ns and ew cells the anchor
#     never reads set beside none and both.
# Read first: the divergent rate per cell against the anchor's (about a
# quarter of boards), and that the pooled none / both figure sits within
# the anchor's interval of -0.142 / -0.144 less what the two ledger knobs
# are worth; a figure outside it is a harness difference to find before any
# number is quoted.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-flip-gate.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none both ns ew}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== flip-gate A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm net "$vul" --our-floor american
    arm ladder "$vul" --our-floor american-instinct \
        --ns-three-level-fit 10 --ns-three-level-fit-not-vulnerable 9
    diffpair ladder net "$vul"
done
log "=== flip-gate A/B done"
