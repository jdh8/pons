#!/bin/sh
# ab-three-level-double-shape.sh — two shape gates on the takeout double of
# their three-level bid (`decision.instinct.three_level_double_minor_support`,
# `decision.instinct.three_level_double_shortness`) on the ladder arm, vs
# BBA, four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh three-level-double-shape \
#       scripts/ab-three-level-double-shape.sh ab-results/three-level-double-shape
#
#   base    … (the default: the HCP floor of 15, no shape gate)
#   m3      … --ns-three-level-double-minor-support 3
#   s2      … --ns-three-level-double-shortness 2
#   s1      … --ns-three-level-double-shortness 1
#
# Why.  docs/ml-opt-out.md §5, two unqueued leads.
#   m3: with the four-level minor raise off (default since 2026-12-10), 3,316
#   hands of 3,276,800 that used to raise partner's minor double their
#   three-level bid instead (pueue 37), all on 15+ HCP: -1.76 plain / -5.06
#   PD a board, -5,847 plain IMPs, losing at every strength and every length
#   in their suit.  The gate passes with three cards in a minor partner has
#   bid (reading: natural).  Predicted about +0.0018 plain IMPs/board if all
#   of them pass at par.
#   s2 / s1: above the floor of 15 (pueue 28), the doubles on 16+ HCP with a
#   doubleton or longer in their suit were 15,070 boards of 3,276,800 for
#   -11,670 plain IMPs (singleton +0.19 plain a board, doubleton +1.35 for
#   the pass, three cards +2.19).  The shape double is already short, so the
#   gate binds the 17-point double.  s2 cuts three or more, s1 the doubleton
#   too.
# The two gates overlap (a hand with partner's minor and length in theirs),
# so each is read against base and they are not summed.
#
# PRE-REGISTERED (2026-12-11, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
#   - m3 wins plain in all four cells -> proposed to jdh8 as the default.
#   - Of s2 and s1, the tighter arm that wins plain in all four cells and is
#     not beaten on plain by the other in any cell beyond delta is proposed.
#   - A PD loss against BBA is recorded, not a veto.  Each flip is jdh8's
#     and owes `scripts/smoke-identity.sh … default`.
#   - An arm that does not win plain 4/4 stays off; trace its worst boards
#     by class before calling it dead.
# Read first: fired per cell, and that every divergent board parts at base's
# double of their live three-level bid where the arm passes.  Break down by
# the doubler's HCP, length in their suit, length in partner's minor, who
# has acted (first action, second, partner bid), their bid, and our
# vulnerability; for m3 also by whether the minor was ours first.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-three-level-double-shape.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== three-level-double-shape A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm m3 "$vul" --our-floor american-instinct --ns-three-level-double-minor-support 3
    arm s2 "$vul" --our-floor american-instinct --ns-three-level-double-shortness 2
    arm s1 "$vul" --our-floor american-instinct --ns-three-level-double-shortness 1
    diffpair m3 base "$vul"
    diffpair s2 base "$vul"
    diffpair s1 base "$vul"
    diffpair s1 s2 "$vul"
done
log "=== three-level-double-shape A/B done"
