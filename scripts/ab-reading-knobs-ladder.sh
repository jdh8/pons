#!/bin/sh
# ab-reading-knobs-ladder.sh — the two reading knobs that were parked as
# retrain-gated, read on the ladder arm for the first time:
# `decision.reading.one_diamond_floor` (the `1♦` opening reads three
# diamonds) and `decision.reading.walk_axes` (the natural walk fills the
# axes an authored reading leaves open).  Both default off.  Vs BBA, four
# cells, plain DD + perfect defense from one solve.  Arms are sequential
# and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh reading-knobs-ladder \
#       scripts/ab-reading-knobs-ladder.sh ab-results/reading-knobs-ladder
#
#   lbase  --our-floor american-instinct
#   ld     … --ns-one-diamond-floor
#   lw     … --ns-walk-axes
#   ldw    … --ns-one-diamond-floor --ns-walk-axes
#   abase  american() as shipped
#   ad     --ns-one-diamond-floor
#   aw     --ns-walk-axes
#
# Why.  Both knobs change what a call reads as and no call's own rule, so
# under the net floor each moved a net input and was measured only with
# nets retrained under it (2026-11-06: no ship, docs/bba-gap-campaign.md
# item 7).  The ladder has no weights: there a reading is book work
# (docs/ml-opt-out.md §3, the retrain batch "re-enters only as ladder or
# book work").  The mechanism for the first: the ladder's support raise
# asks `3+ shown by partner`, which `1♣` publishes and `1♦` does not, so
# `1♦ - 1♥ (1♠) - - ?` passes `QJ2.QJ87.K932.52` where the same hand over
# `1♣` raises (unit test `one_diamond_floor_lets_responder_raise_diamonds`).
# At the anchor `4f8f485a` (snapshot `ab-results/anchor/2026-12-27-5e95bcf0`,
# 409,600 boards, cells none and both), after partner's `1♦` opening the
# net bids diamonds on four or more of them where the ladder passes on
# 1,200 boards, +2,036 plain / +534 PD IMPs for the net (to the two level
# 308, +528 / +270; three 469, +667 / +217; four 280, +278 / -317; five
# 143, +563 / +364).  How much of that the reading recovers is the
# question; the raise ladder still asks its own trump counts.  `walk_axes`
# has no trace: it is here because it shares the history and the price.
#
# Prediction: ld fires on 0.2% to 0.5% of boards and is at most +0.005
# plain IMPs/board; no prediction for lw.  On american() both are expected
# to lose plain where we are vulnerable, as on the nets of 2026-11-06.
#
# PRE-REGISTERED (2026-12-30, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
# Per knob k in {d, w}, by docs/ml-opt-out.md §4, second row:
#   - lk wins plain 4/4 on the ladder and ak is plain non-inferior 4/4 on
#     american() -> the knob is proposed default-on.
#   - lk wins plain 4/4 and ak loses plain in any cell -> the knob stays
#     off and a flip-ledger row (§6) is proposed: the flip turns it on.
#   - lk is plain non-inferior 4/4 without a win -> stays off, recorded;
#     for `one_diamond_floor` the raise rules it unlocks are traced by
#     class (level, trump count) before the lane is closed.
#   - lk loses plain in any cell -> stays off; trace the worst boards by
#     first divergent call first.
# If both qualify on the ladder, ldw against the better single arm must
# lose plain in no cell for both to be proposed together; otherwise the
# better one alone.
# Read first: fired per cell and arm; for ld that every divergent board
# has a `1♦` opening by either side before the first divergent call, and
# which side's.  Break down by cell, by whose `1♦` it was, by the first
# divergent call (a raise, by level / a pass / a double / other), by the
# actor's diamond length, and by phase (uncontested / contested).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-reading-knobs-ladder.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)
L='--our-floor american-instinct'
D=--ns-one-diamond-floor
W=--ns-walk-axes

log "=== reading-knobs-ladder A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    # shellcheck disable=SC2086
    {
        arm lbase "$vul" $L
        arm ld "$vul" $L $D
        arm lw "$vul" $L $W
        arm ldw "$vul" $L $D $W
    }
    diffpair ld lbase "$vul"
    diffpair lw lbase "$vul"
    diffpair ldw lbase "$vul"
    diffpair ldw ld "$vul"
    diffpair ldw lw "$vul"
    arm abase "$vul"
    arm ad "$vul" $D
    arm aw "$vul" $W
    diffpair ad abase "$vul"
    diffpair aw abase "$vul"
done
log "=== reading-knobs-ladder A/B done"
