#!/bin/sh
# ab-reopening-double.sh — opener's reopening double of LHO's three-level
# overcall on the three-level floor instead of the second-double floor
# (`decision.instinct.reopening_double_floor`, default off), on the ladder
# arm, vs BBA, four cells, plain DD + perfect defense from one solve.  Arms
# are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh reopening-double \
#       scripts/ab-reopening-double.sh ab-results/reopening-double
#
#   base  … (the default: `second_double_floor = Some(18)` binds there)
#   r15   … --ns-reopening-double-floor 15
#
# Why.  `1♦ (3♠) - - X`.  The second-double floor asks 18 HCP of any
# three-level takeout double by a hand that has already acted while partner
# has only passed.  It was traced on doubles of a raised or rebid suit
# (docs/ml-opt-out/ladder-doubles.md); opener's reopening seat over a jump
# overcall is another case, because partner's pass there says less (a
# penalty pass, or values short of a free bid at the three level).  At the
# anchor `3b7459de` the net doubles in that seat where the ladder passes on
# 132 boards of 409,600, +498 plain / +5 PD IMPs: 15-17 HCP 96 boards
# +417 / +89, 12-14 20 +55 / -10, 18+ 16 +26 / -74; a void or singleton in
# their suit 112 boards +471 / +90.  `r15` hands the seat to the
# three-level floor (`three_level_double_floor = Some(15)`) and its two
# shape gates, which still bind.
#
# Prediction (an upper bound: the trace counts the net's doubles and its
# partner's answers): r15 fires on about 0.03% of boards, about 250 a
# cell, +0.0010 plain / +0.0002 PD IMPs a board.
#
# PRE-REGISTERED (2026-12-18, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board.
# The knob adds doubles, so plain DD arbitrates and PD is reported as a
# double-blind column (docs/measurement.md, the domain addendum); against
# BBA a PD loss is recorded and is no veto.  A scorer's verdict is its
# worst cell.
#   - r15 wins plain in all four cells -> `Some(15)` is proposed to jdh8 as
#     the default.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior in every cell without winning them all -> the knob
#     stays `None` and the lane closes as a recorded opt-in.
#   - A plain loss in any cell -> the knob stays `None`, and the worst
#     boards are traced by class first (partner's forced advance on a bust
#     against the doubles he leaves in).
# Read first: fired per cell, and that every divergent board parts where
# r15 doubles and base passes, at opener's turn after `1x (3y) - -`, opener
# on 15-17 HCP.  Break down by cell, by opener's length in their suit, by
# partner's answer (pass / suit / notrump / game) and by the final contract
# (theirs doubled, ours undoubled, ours doubled).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-reopening-double.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== reopening-double A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm r15 "$vul" --our-floor american-instinct --ns-reopening-double-floor 15
    diffpair r15 base "$vul"
done
log "=== reopening-double A/B done"
