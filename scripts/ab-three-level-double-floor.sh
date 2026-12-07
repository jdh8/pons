#!/bin/sh
# ab-three-level-double-floor.sh — an HCP floor for every takeout double of
# their three-level bid (`decision.instinct.three_level_double_floor`) on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh three-level-double-floor \
#       scripts/ab-three-level-double-floor.sh ab-results/three-level-double-floor
#
#   base    … (the default: no floor beyond `second_double_floor`)
#   d15     … --ns-three-level-double-floor 15
#   d18     … --ns-three-level-double-floor 18
#   never   … --ns-three-level-double-floor 38
#
# Why.  docs/ml-opt-out.md §5, "The ladder's three-level doubles".  The
# generic takeout double asks for shortness and 12 HCP (or 17 points, any
# shape) at any level through three.  `second_double_floor` (default 18)
# gates it only for a hand that has acted facing a silent partner.  At the
# BBA anchor a8db8257 (net minus ladder, 409,600 boards, none + both) the
# ladder still doubles their three-level bid where the net passes on 2,601
# boards, +6,868 plain / +17,617 PD IMPs for the net (+2.64 plain a board;
# the two- and one-level doubles are +0.88 and +0.93).  By who has acted:
# both partners bid 1,219 boards +3,603 plain / +8,913 PD; nobody on our
# side 616 / +1,774 / +3,715; partner bid and we are silent 284 / +505 /
# +1,711; we bid and partner doubled 229 / +612 / +1,652; the gated class
# (we bid, partner silent) is down to 157 / +108.  By the doubler's HCP,
# both partners bidding: 12-13 +3.00 a board, 14-15 +2.98, 16-17 +2.97,
# 18-19 +2.07, so strength may not be the fix: the `never` arm bounds the
# lane.
#
# `Some(n)` demands `n` HCP of either generic double whenever their live bid
# is at the three level; the second-double floor still binds where it did.
# A ladder rule the net arm never runs (docs/ml-opt-out.md §4, first row).
#
# The trace sees only boards where the net passes; the floor also removes
# doubles the net makes, so no prediction is made.
#
# PRE-REGISTERED (2026-12-08, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
#   - The highest arm that wins plain in all four cells, and is not beaten
#     on plain by a lower arm in any cell beyond delta, is proposed to jdh8
#     as the default.  PD is expected to win with it; a PD loss against BBA
#     is recorded, not a veto.  The flip is his and owes
#     `scripts/smoke-identity.sh`.
#   - No arm wins plain 4/4 -> stays off; read the classes below before
#     calling it dead: a class that wins alone is the next knob.
# Read first: fired per cell, and that every divergent board parts at base's
# double of their three-level bid where the arm passes.  Break down by who
# has acted (both partners, nobody, partner only, we bid and partner
# doubled, we acted and partner silent), by the doubler's HCP in two-point
# bands, by length in their suit, by seat (direct, pass-out), and by our
# vulnerability.  The classes are what a narrower default would be cut from.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-three-level-double-floor.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== three-level-double-floor A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm d15 "$vul" --our-floor american-instinct --ns-three-level-double-floor 15
    arm d18 "$vul" --our-floor american-instinct --ns-three-level-double-floor 18
    arm never "$vul" --our-floor american-instinct --ns-three-level-double-floor 38
    diffpair d15 base "$vul"
    diffpair d18 base "$vul"
    diffpair never base "$vul"
    diffpair d18 d15 "$vul"
    diffpair never d18 "$vul"
done
log "=== three-level-double-floor A/B done"
