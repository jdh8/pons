#!/bin/sh
# ab-four-level-overcall.sh — overcall a major at the four level over their
# four-level suit bid (`decision.instinct.four_level_overcall`, default off,
# and its five-card widening `four_level_overcall_five`) on the ladder arm,
# vs BBA, four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh four-level-overcall \
#       scripts/ab-four-level-overcall.sh ab-results/four-level-overcall
#
#   base  … (both knobs off, the default)
#   p13   … --ns-four-level-overcall 13   (six cards, 13 points)
#   p10   … --ns-four-level-overcall 10   (six cards, 10 points)
#   f1    … --ns-four-level-overcall 10 --ns-four-level-overcall-five 1
#           (p10, or five cards and at most a singleton in their suit)
#
# Why.  The ladder's overcall rule stops at the three level, so a hand that
# has not bid passes `AKJ6532.J.A7.Q42` over `(4H)`.  At the anchor
# `7b8296d9` (net minus ladder, 409,600 boards) the net bids 4H or 4S at
# the cheapest level over their live four-level suit bid, before our side
# has bid, where the ladder passes or doubles, on 348 boards, +1,337 plain
# / +878 PD IMPs.  By the bidder's hand: six or more cards 210, +834 /
# +527 (13+ HCP 93, +561 / +314; 10-12 HCP 57, +220 / +150; under 10 HCP
# 60, +53 / +63); five with at most a singleton in their suit 97, +380 /
# +255; five with two or more 41, +123 / +96.  Over `(3S)`, where 4H is
# the cheapest bid too, 123 boards, +178 / +54: left out
# (docs/ml-opt-out/four-level-overcall.md).
#
# Prediction, an upper bound (a trace of the net's choices, not of this
# rule: boards where both floors pass are absent, and the rule counts
# points, not HCP): p13 at most +0.0014 plain / +0.0008 PD IMPs a board,
# p10 +0.0019 / +0.0011, f1 +0.0028 / +0.0018, each on under 0.1% of
# boards.
#
# PRE-REGISTERED (2026-12-14, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md);
# against BBA a PD loss is recorded and is no veto.  Each arm is read
# against base, and the steps `p10 - p13`, `f1 - p10`.
#   - The widest arm that wins plain in all four cells, and whose step from
#     the next narrower arm is not a plain loss in any cell, is proposed to
#     jdh8 as the default.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - No arm wins plain 4/4 -> the knobs stay `None`; a plain loss in any
#     cell owes a trace of the worst boards by class first (the usual
#     culprits: partner's unauthored answer, their five-level bid over our
#     game, the doubler who bids again on a five-card suit).
# Read first: fired per cell, and that every divergent board parts at the
# arm's 4H or 4S where base passes or doubles, over their live four-level
# suit bid, before our side has bid.  Break down by cell, by base's call
# (pass / double), by seat (direct / balancing), by their bid (4C / 4D /
# 4H), by whether the bidder doubled earlier, by length and cards in their
# suit, by points, and by the final contract (our major, the same doubled,
# theirs at the five level).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-four-level-overcall.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== four-level-overcall A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm p13 "$vul" --our-floor american-instinct --ns-four-level-overcall 13
    arm p10 "$vul" --our-floor american-instinct --ns-four-level-overcall 10
    arm f1 "$vul" --our-floor american-instinct --ns-four-level-overcall 10 --ns-four-level-overcall-five 1
    diffpair p13 base "$vul"
    diffpair p10 base "$vul"
    diffpair f1 base "$vul"
    diffpair p10 p13 "$vul"
    diffpair f1 p10 "$vul"
done
log "=== four-level-overcall A/B done"
