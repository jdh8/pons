#!/bin/sh
# ab-trusted-notrump-count.sh — a higher count for raising partner's live
# `1NT` to `3NT` on his stoppers
# (`decision.instinct.trusted_one_notrump_count`) on the ladder arm, vs BBA,
# four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh trusted-notrump-count \
#       scripts/ab-trusted-notrump-count.sh ab-results/trusted-notrump-count
#
#   base    … (the default: our points plus partner's shown floor reach 25)
#   c26     … --ns-trusted-one-notrump-count 26
#   c27     … --ns-trusted-one-notrump-count 27
#
# Why.  docs/ml-opt-out.md §5, "Partner's notrump stops" (pueue 31): of the
# 3,463 trusted raises of a live `1NT` in 6,553,600 boards, the 473 under 24
# true combined HCP were the one negative class, -496 plain / -1,424 PD
# IMPs; 24-25 was +2.35 plain a board.  The suspect is the shown floor of a
# floor-made `1NT` overstating the hand.  The knob asks our HCP plus the HCP
# floor partner has shown to reach `n` before a `1NT` is trusted; his `2NT`
# is untouched.  The prize is small (about +0.0001 plain IMPs/board if only
# the negative class goes) and a higher count also drops winning raises, so
# no prediction is made.
#
# PRE-REGISTERED (2026-12-11, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
#   - An arm that wins plain in all four cells is proposed to jdh8 as the
#     default; of two, the one not beaten by the other beyond delta.  The
#     flip is his and owes `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior without a 4/4 win -> the knob stays `None`, a
#     recorded wash (the expected outcome at this size).
#   - A plain loss in any cell -> stays `None`; no trace owed unless it
#     exceeds delta.
# Read first: fired per cell, and that every divergent board parts at base's
# `3NT` over partner's live `1NT` after RHO's pass where the arm does not
# bid it.  Break down by true combined HCP, by our HCP plus the shown floor
# (the quantity the knob counts), by who opened, and by our vulnerability.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-trusted-notrump-count.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== trusted-notrump-count A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm c26 "$vul" --our-floor american-instinct --ns-trusted-one-notrump-count 26
    arm c27 "$vul" --our-floor american-instinct --ns-trusted-one-notrump-count 27
    diffpair c26 base "$vul"
    diffpair c27 base "$vul"
    diffpair c27 c26 "$vul"
done
log "=== trusted-notrump-count A/B done"
