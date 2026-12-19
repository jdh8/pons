#!/bin/sh
# ab-strong-overcall-over-notrump.sh — the two-level overcall above 16
# points over RHO's `1NT` response
# (`decision.instinct.strong_overcall_over_notrump`, default off), on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one
# solve.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh strong-overcall-over-notrump \
#       scripts/ab-strong-overcall-over-notrump.sh ab-results/strong-overcall-over-notrump
#
#   base  … (the knob off, the default)
#   on    … --ns-strong-overcall-over-notrump
#
# Why.  `(1♠) - (1NT) 2♦` on 17 HCP.  The overcall rule stops at 16 points
# because a stronger hand doubles first, and the takeout double needs their
# live bid in a suit.  Over RHO's `1NT` response neither applies, so the
# strong hand passes.  At the anchor `3b7459de`, in fourth seat after
# `(1x) - (1NT)` on 15 HCP or more, the net bids a suit where the ladder
# passes on 77 boards of 409,600, +331 plain / +291 PD IMPs, and doubles on
# 70 more, +139 / +232.  The knob authors the first class only: a five-card
# suit at the two level on 17 points or more.  The double of the `1NT`
# response stays unauthored (it needs the advancer's answers).
#
# Prediction (an upper bound: the trace counts the net's choices): fires
# on about 0.02% of boards, about 150 a cell, +0.0008 plain / +0.0007 PD
# IMPs a board.
#
# PRE-REGISTERED (2026-12-18, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - `on` is a plain win in all four cells, or plain non-inferior in all
#     four with a PD win in all four -> `true` is proposed to jdh8 as the
#     default.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior without meeting that -> the knob stays `false`, a
#     recorded opt-in.
#   - A plain loss in any cell -> the knob stays `false`, and the worst
#     boards are traced by class first (partner's raise of a suit the
#     reader takes for a minimum overcall).
# Read first: fired per cell, and that every divergent board parts where
# `on` bids two of a suit and base passes, in fourth seat after
# `(1x) - (1NT)`, on 17 points or more.  Break down by cell, by suit length
# (five / six or more), by HCP (under 17 / 17-18 / 19+), by partner's
# answer and by the final contract.
#
# MEASURED 2026-12-19 at d5ac9016 (pueue 5 `strong-overcall-over-notrump`,
# SEED_BASE=1797631734644282364, 819200 bd/arm/vul).  IMPs/board +- 95%.
#   cell  fired  plain DD          PD                verdicts
#   on - base
#   none  217    +0.0002 +-0.0002  -0.0001 +-0.0003  non-inferior / non-inferior
#   ns    205    +0.0002 +-0.0002  -0.0000 +-0.0003  non-inferior / non-inferior
#   ew    218    +0.0001 +-0.0003  -0.0002 +-0.0003  non-inferior / non-inferior
#   both  205    +0.0000 +-0.0003  -0.0002 +-0.0003  non-inferior / non-inferior
# All 845 divergent boards are in the rule's shape.  By class, boards,
# plain / PD IMPs: LHO passes the overcall 576 +767 / -115; LHO acts 269
# -298 / -264, of which the overcaller's re-entry double 85 -329 / -171.
# VERDICT.  Plain non-inferior 4/4 without a win, PD the same: the knob
# stays `false`, a recorded opt-in.  The overcall's second round (no
# re-entry double after showing the strong hand) is offered, not authored.
# Breakdown: docs/ml-opt-out/fourth-seat-overcalls.md.
# CLOSED 2026-12-19 (jdh8): the knob stays `false`, no follow-up.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-strong-overcall-over-notrump.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== strong-overcall-over-notrump A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm on "$vul" --our-floor american-instinct --ns-strong-overcall-over-notrump
    diffpair on base "$vul"
done
log "=== strong-overcall-over-notrump A/B done"
