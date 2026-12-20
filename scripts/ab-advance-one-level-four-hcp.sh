#!/bin/sh
# ab-advance-one-level-four-hcp.sh — the four-card one-level advance with
# shortness in partner's suit on 9+ HCP
# (`decision.instinct.advance_one_level_four_support = Some(1)` with
# `advance_one_level_four_hcp = 9`), on the ladder arm, vs BBA, four cells,
# plain DD + perfect defense from one solve.  Arms are sequential and share
# one persistent fresh seed.
#
#   BOARDS=3276800 scripts/queue-ab.sh advance-one-level-four-hcp \
#       scripts/ab-advance-one-level-four-hcp.sh ab-results/advance-one-level-four-hcp
#
#   base  … (the shipped defaults: the four-card advance off)
#   h9    … --ns-advance-one-level-four-support 1
#           --ns-advance-one-level-four-hcp 9
#
# Why.  `(1♦) 1♥ - 1♠` on four spades, a singleton heart and 9+ HCP.  A/B
# `advance-one-level-four` (2026-12-20, seed 1797698558683193080, 819,200 a
# cell) won plain at none / ns / ew and was non-inferior at both, short of
# its 4/4 rule, with PD losing 3/4.  By HCP the 6-8 band carried the PD cost
# (575 boards, +270 plain / -785 PD), 9-11 and 12+ together 644 boards,
# +576 / -509.  jdh8 asked for the 9+ floor as its own A/B (2026-12-20).
# The cut was chosen after reading those numbers, hence a fresh seed and
# four times the boards (the effect is about +0.0002 a board, the 819,200
# CI was +-0.0002).
#
# Prediction: h9 fires on about 160 boards per 819,200, so about 640 a
# cell; +0.0002 plain / -0.0002 PD IMPs a board, with regression toward
# zero expected because the cut is post-hoc.
#
# PRE-REGISTERED (2026-12-20, before any number is read).
# delta = 0.002 IMPs/board; plain DD is the verdict, PD the guard
# (docs/measurement.md); against BBA a PD loss is recorded and is no veto.
# A scorer's verdict is its worst cell.
#   - h9 wins plain in all four cells -> `Some(1)` with a floor of 9 is
#     proposed to jdh8 as the default.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - Anything else -> both knobs stay at their defaults (None, 6) and the
#     lane closes; a plain loss in any cell owes a trace of the worst boards
#     by class first.
# Read first: fired per cell, and that on every divergent board h9 bids a
# one-level major on exactly four cards, at most a singleton in partner's
# suit and 9+ HCP, where base PASSES (check `off_call != '-'`).  Break down
# by cell, by HCP (9-11 / 12+), by the overcaller's answer and by the final
# contract (1M / 2M partscores against games).
#
# MEASURED 2026-12-21 at 24b6cc76 (unsigned twin of fd4a95ea; pueue 16
# `advance-one-level-four-hcp`, SEED_BASE=1797742494075755706, 3276800
# bd/arm/vul).  IMPs/board +- 95%.  h9 - base:
#   cell  fired  plain DD          PD                verdicts
#   none   682   +0.0002 +-0.0001  -0.0000 +-0.0001  win / non-inferior
#   ns     668   +0.0002 +-0.0001  -0.0000 +-0.0001  win / non-inferior
#   ew     692   +0.0001 +-0.0001  -0.0002 +-0.0001  win / loss
#   both   665   +0.0002 +-0.0001  -0.0002 +-0.0001  win / loss
# Read first held on all 2,707 divergent boards.  Plain 4/4 meets the rule:
# Some(1) with a floor of 9 is proposed to jdh8.  Breakdowns:
# docs/ml-opt-out/advance-new-suit.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-advance-one-level-four-hcp.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== advance-one-level-four-hcp A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm h9 "$vul" --our-floor american-instinct \
        --ns-advance-one-level-four-support 1 \
        --ns-advance-one-level-four-hcp 9
    diffpair h9 base "$vul"
done
log "=== advance-one-level-four-hcp A/B done"
