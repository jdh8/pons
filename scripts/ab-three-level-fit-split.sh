#!/bin/sh
# ab-three-level-fit-split.sh — the three-level fit bid on nine trumps when
# we are not vulnerable (`decision.instinct.three_level_fit_not_vulnerable`)
# on the ladder arm, vs BBA, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh three-level-fit-split \
#       scripts/ab-three-level-fit-split.sh ab-results/three-level-fit-split
#
#   base    … (the default: the three-level raise asks ten points)
#   t10     … --ns-three-level-fit 10
#   split   … --ns-three-level-fit 10 --ns-three-level-fit-not-vulnerable 9
#
# Cells: none and ew only.  We sit N/S, so at ns and both we are vulnerable
# and split is t10 by construction; t10's numbers there stand from
# `scripts/ab-three-level-fit.sh` (pueue 29).
#
# Why.  docs/ml-opt-out.md §5, "The three-level fit": the ninth trump on
# top of ten (t9 - t10, pueue 29) gained +0.0100 plain at none and +0.0077
# at ew and lost at ns and both, with a PD loss in every cell (-0.0055 /
# -0.0076 where we are not vulnerable).  The split keeps the ninth trump
# where it won.  Predicted from that seed: split - t10 about +0.009 plain,
# -0.007 PD.
#
# PRE-REGISTERED (2026-12-11, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
#   - split wins plain against t10 in both cells -> recorded as the better
#     ladder setting.  `three_level_fit` itself is held at `None` by its
#     `american()` pair (non-inferior, no win), so nothing flips on this
#     run alone; the pair to queue next is split on `american()`.
#   - Otherwise the knob stays `None` and pueue 29's gain was one seed's.
#   - A PD loss against BBA is recorded, not a veto.
# DD caveat (docs/measurement.md): a three-level raise on trumps alone is
# part obstruction, which double dummy cannot see.
# Read first: fired per cell, and that every split - t10 board parts at our
# three-level suit bid on exactly nine shown trumps where t10 passes or
# doubles.  Break down as pueue 29 did: who named the suit, seat, their
# bid, the bidder's HCP, and who buys the contract.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-three-level-fit-split.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ew}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== three-level-fit-split A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm t10 "$vul" --our-floor american-instinct --ns-three-level-fit 10
    arm split "$vul" --our-floor american-instinct --ns-three-level-fit 10 --ns-three-level-fit-not-vulnerable 9
    diffpair t10 base "$vul"
    diffpair split base "$vul"
    diffpair split t10 "$vul"
done
log "=== three-level-fit-split A/B done"
