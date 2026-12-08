#!/bin/sh
# ab-four-level-minor-raise-d15.sh — the four-level minor raise
# (`decision.instinct.four_level_minor_raise`) turned off on top of the
# three-level double floor at 15
# (`decision.instinct.three_level_double_floor`), on the ladder arm, vs BBA,
# four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh four-level-minor-raise-d15 \
#       scripts/ab-four-level-minor-raise-d15.sh \
#       ab-results/four-level-minor-raise-d15
#
#   d15     … --ns-three-level-double-floor 15
#   no4m    … --ns-three-level-double-floor 15 --ns-no-four-level-minor-raise
#
# Why.  Pueue 30 (`scripts/ab-ladder-overbids.sh`, its MEASURED header):
# `no4m` won plain at ns / ew / both and was only non-inferior at none
# (-0.0007 +-0.0011), so the rung stayed on.  Passing instead of the raise
# won every cell (24,810 boards, +0.94 plain / +2.21 PD a board); the loss
# was the 7,574 boards where, their three-level bid live, the hand fell
# through to the generic takeout double (-2.03 / -5.08), 4,344 of them under
# 15 HCP (-2.31 / -5.10).  That double is the one the three-level floor
# gates; `Some(15)` won 4/4 on the ladder (pueue 28) and jdh8 decided the
# flip on 2026-12-09 (held on its `american()` pair), so the base pueue 30
# measured against is not the ladder that ships.
#
# No prediction: the gated doubles become passes or other bids whose value
# pueue 30 did not measure, and the 15+ doubles (3,230, -1.66 / -5.07) stay.
#
# PRE-REGISTERED (2026-12-09, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
# The rule of pueue 30, unchanged:
#   - Plain win in all four cells -> `four_level_minor_raise = false` is
#     proposed to jdh8 as the default, conditional on the three-level floor
#     shipping at 15.  The flip is his and owes `scripts/smoke-identity.sh`.
#   - Plain non-inferior 4/4 with a PD win 4/4 -> also proposed, as a
#     recorded PD-led change.
#   - Otherwise it stays on.
# Read first: fired per cell, and that every divergent board parts at d15's
# `4m` raise.  Break down by whose bid is live, by what the arm does instead
# (pass, double, `3NT`), by the raiser's HCP and trumps, by our
# vulnerability; the remaining doubles by HCP and by length in their suit.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-four-level-minor-raise-d15.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== four-level-minor-raise-d15 A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm d15 "$vul" --our-floor american-instinct --ns-three-level-double-floor 15
    arm no4m "$vul" --our-floor american-instinct --ns-three-level-double-floor 15 --ns-no-four-level-minor-raise
    diffpair no4m d15 "$vul"
done
log "=== four-level-minor-raise-d15 A/B done"
