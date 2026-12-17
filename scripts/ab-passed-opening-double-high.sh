#!/bin/sh
# ab-passed-opening-double-high.sh — a higher HCP floor for the takeout
# double by an opener whose partner passed the opening, when their live bid
# is at the two level or higher
# (`decision.instinct.passed_opening_double_high_floor`, default off), on
# the ladder arm, vs BBA, four cells, plain DD + perfect defense from one
# solve.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh passed-opening-double-high \
#       scripts/ab-passed-opening-double-high.sh ab-results/passed-opening-double-high
#
#   base  … (the default: `passed_opening_double_floor = Some(18)` at every level)
#   h20   … --ns-passed-opening-double-high-floor 20
#
# Why.  `scripts/ab-passed-opening-double.sh` (read 2026-12-17) shipped the
# floor of 18; its step `d20 - d18` lost plain at none and ew.  The trace of
# that step (3,462 boards of 3,276,800, opener's 18-19 HCP) split by the
# level of their live bid: one 2,035 boards -1,283 plain / +2,793 PD IMPs,
# two 1,235 +985 / +5,712, three 192 +143 / +1,031.  This knob raises the
# floor to 20 from the two level up only.  The split was chosen after that
# read, so this run is its first honest test.
#
# Prediction: h20 fires on about 0.044% of boards, +0.0003 plain / +0.0021
# PD IMPs a board (the two rows above over 3,276,800 boards).  The plain
# effect is near the resolution of a cell even at 1,638,400 boards.
#
# PRE-REGISTERED (2026-12-17, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - h20 wins plain in all four cells -> `Some(20)` is proposed to jdh8 as
#     the default.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - h20 is plain non-inferior 4/4 without winning 4/4 -> the knob stays
#     `None`; the PD column is reported and the lane closes as a recorded
#     opt-in.
#   - A plain loss in any cell -> the knob stays `None`, and the worst
#     boards are traced by class first (the strong hand that now passes out
#     their two-level partscore with a game on).
# Read first: fired per cell, and that every divergent board parts where
# base doubles and h20 does not, at the opener's turn after `1x - -` with
# partner silent, their live bid at the two level or higher, opener on
# 18-19 HCP.  Break down by cell, by their level (two / three+), by the
# sequence (their balancing overcall / their double and advance), and by
# the final contract (theirs undoubled, ours, theirs doubled).
#
# MEASURED 2026-12-18 at 60892045 (pueue 4 `passed-opening-double-high`,
# SEED_BASE=1797514760510742158, 1638400 bd/arm/vul).  IMPs/board +- 95%.
# Every divergent board is in the rule's shape (3,784, +861 plain / +14,037
# PD IMPs); no deal is shared with the first seed.
#   cell  fired  plain DD          PD                verdicts
#   h20 - base
#   none  980    -0.0003 +-0.0002  +0.0016 +-0.0003  loss / win
#   ns    906    +0.0003 +-0.0002  +0.0023 +-0.0003  win / win
#   ew    984    -0.0001 +-0.0002  +0.0019 +-0.0003  non-inferior / win
#   both  914    +0.0007 +-0.0003  +0.0028 +-0.0003  win / win
# Trace, not vulnerable, by base's final contract: their doubled partscore
# 393 boards -1,056 / -55, our undoubled game 269 -143 / +1,322, our
# undoubled partscore 961 +716 / +4,752.
# VERDICT.  A plain loss at none: the knob stays `None`.  The loss is the
# doubles partner leaves in, not the missed game guessed above.  Breakdown:
# docs/ml-opt-out/passed-opening-double.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-passed-opening-double-high.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== passed-opening-double-high A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm h20 "$vul" --our-floor american-instinct --ns-passed-opening-double-high-floor 20
    diffpair h20 base "$vul"
done
log "=== passed-opening-double-high A/B done"
