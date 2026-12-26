#!/bin/sh
# ab-weak-two-notrump-give-back.sh — the notrump half of the advancer's
# give-back facing the pass-out double of their weak two
# (`decision.instinct.balancing_double_over_weak_two_notrump_give_back`,
# default on), on BOTH arms, vs BBA, four cells, plain DD + perfect defense
# from one solve.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh weak-two-notrump-give-back \
#       scripts/ab-weak-two-notrump-give-back.sh \
#       ab-results/weak-two-notrump-give-back
#
#   lbase … --our-floor american-instinct           (the ladder as shipped)
#   lnong … + --ns-no-balancing-double-over-weak-two-notrump-give-back
#   abase … american() as shipped                   (the net floor)
#   anong … --ns-no-balancing-double-over-weak-two-notrump-give-back
#
# Why.  After `P* (2x) - - X -` the advancer bids `3NT` on 16 HCP instead of
# 13 and four of a major on 14 points instead of 11.  The major half pays
# (its leave-in is the gain); the notrump half lost on both arms, on
# independent seeds: `3NT` given up for a three-level minor was -769 plain /
# -658 PD on 207 boards of 6,553,600 on `american()` (pueue 36
# `balancing-double-over-weak-two-american`: 13 HCP 92 boards -266, 14 HCP
# 113 -499; a loss at either vulnerability) and -503 / -500 on 86 on the
# ladder (`balancing-double-over-preempt`).  Under 16 the hand has a stopper
# and no notrump invitation, so it falls to three of a minor.  Neither run
# priced the half apart: there the arms differed by the whole give-back, or
# by the double itself.
#
# Prediction: nong plain-positive on both arms, at every vulnerability;
# about 25 fired a cell on `american()` and about 10 on the ladder at this
# size, so single cells will not resolve and the pooled sum decides.
#
# PRE-REGISTERED (2026-12-26, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  Plain DD is the verdict,
# PD the guard (docs/measurement.md); against BBA a PD loss is recorded and
# is no veto.  delta = 0.002 IMPs/board is far wider than any effect this
# thin class can have, so the 95% interval against 0 is read as well.  Per
# arm, nong - base, the interval of the pooled sum clustered by deal:
#   - Both arms: plain non-inferior 4/4, no cell's plain interval wholly
#     below 0, and the pooled plain interval above 0 -> `false` is proposed
#     to jdh8.
#   - One arm so, the other with a pooled plain interval that holds 0 ->
#     `false` is proposed with that arm's wash recorded as a trade-off.
#   - Otherwise (either arm's pooled plain sum below 0 with its interval
#     excluding 0, or a cell lost) -> the knob stays `true`, opt-in.
# A flip is jdh8's.  `american()` moves by design and this run is its
# A/B, so the flip owes `scripts/smoke-identity.sh` only as a record of
# how many boards move.
# Read first: fired per cell and arm, and that every divergent board parts
# at the advancer's first call over the double of `P* (2x) - -`, nong `3NT`
# and base lower.  Break down by cell, by their suit, by base's call, by
# advancer's HCP (13 / 14 / 15), by our vulnerability and by who bought it;
# on the ladder, by whether the double is one the knob added (10 or 11 HCP).
# Report any board that parts elsewhere.
#
# MEASURED (read 2026-12-26; pueue 47, SEED_BASE=1798248395698436845,
# 819,200 boards a cell; docs/ml-opt-out/balancing-double.md).  nong - base,
# plain IMPs at none / ns / ew / both, then pooled by deal plain / PD:
#   ladder      +91 / +217 / +117 / +283   +708 +-343 / +528 +-380  (197 bd)
#   american()  +55 /  -17 /  +73 /  +25   +136 +-251 /  -51 +-299  (128 bd)
# Every divergent board is nong's `3NT` at the advancer's first call.
# Verdict: second branch.  The ladder passes; american()'s pooled plain
# interval holds 0, no cell lost.  `false` is proposed with american()'s
# wash the recorded trade-off; the flip is jdh8's.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-weak-two-notrump-give-back.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)
NONG=--ns-no-balancing-double-over-weak-two-notrump-give-back

log "=== weak-two-notrump-give-back A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm abase "$vul"
    arm anong "$vul" $NONG
    diffpair anong abase "$vul"
    arm lbase "$vul" --our-floor american-instinct
    arm lnong "$vul" --our-floor american-instinct $NONG
    diffpair lnong lbase "$vul"
done
log "=== weak-two-notrump-give-back A/B done"
