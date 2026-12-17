#!/bin/sh
# ab-two-level-fit-jump.sh — HELD: do not queue until the A/B
# `two-level-fit-bid` (scripts/ab-two-level-fit-bid.sh) is read AND
# `two_level_fit` has become the default.  If it does not become the
# default, this never runs: that runner pre-registered no third seed, and
# the jump against passing is a subset of the same class.  The knob then
# stays an unmeasured opt-in.
#
# The advancer's jump to three of partner's one-level overcall suit on four
# trumps with a singleton or void, once RHO bids a suit at the two level,
# with the overcaller's game raise kept to 17 points opposite it
# (`decision.instinct.two_level_fit_jump_shortness`, default off), against
# the raise to two, on the ladder arm, vs BBA, four cells, plain DD +
# perfect defense from one solve.  Arms are sequential and share one
# persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh two-level-fit-jump \
#       scripts/ab-two-level-fit-jump.sh ab-results/two-level-fit-jump
#
#   b9  … --ns-two-level-fit 9   (the raise to two on every shape)
#   j9  … --ns-two-level-fit 9 --ns-two-level-fit-jump-shortness 1
#
# Why.  At the anchor d7975402 (409,600 boards, none + both) the net jumps
# to three there where the ladder passes: 75 boards (39 deals) with a
# singleton or void, +202 +-181 plain / +140 +-171 PD IMPs, intervals
# clustered by deal.  That is +2.7 / +1.9 a board on boards selected for
# the net's jump; the raise to two earned about +2.4 / +2.3 on all 370
# fired boards of this hand type in `scripts/ab-two-level-fit.sh`.  Three
# is not shown to beat two.  docs/ml-opt-out/two-level-fit.md.
#
# Prediction: j9 fires on about 0.026% of boards, roughly 420 a cell.  The
# step j9 - b9 is most likely under +0.0001 plain IMPs a board and at most
# about +0.0002, against a pooled 95% half-width near +-0.00013: a wash is
# the likeliest result.  DD gives no credit for obstruction, so a wash does
# not show the jump is wrong at the table.
#
# PRE-REGISTERED (2026-12-17, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md).  The verdict
# is the plain swing j9 - b9 POOLED over the four cells, its interval
# clustered by deal, because the cells deal the same boards.  The diffpair
# reports are per cell; the pooled figure needs the divergence JSONL.
#   - A pooled plain win, every cell plain non-inferior (95% lower bound
#     above -delta), and no pooled PD loss -> `Some(1)` is proposed to jdh8
#     as the default.  The flip is his and owes
#     `scripts/smoke-identity.sh … default` (`american()` expected
#     IDENTICAL: only ladder rules change).
#   - Otherwise the knob stays `None`, and no second seed.
# Read first: fired per cell, and that every divergent board parts where j9
# bids three of partner's suit and b9 bids two.  Break down by suit, by
# RHO's new suit or raise, by the overcaller's next call, and by later
# saves over their game.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-two-level-fit-jump.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== two-level-fit-jump A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm b9 "$vul" --our-floor american-instinct --ns-two-level-fit 9
    arm j9 "$vul" --our-floor american-instinct --ns-two-level-fit 9 --ns-two-level-fit-jump-shortness 1
    diffpair j9 b9 "$vul"
done
log "=== two-level-fit-jump A/B done"
