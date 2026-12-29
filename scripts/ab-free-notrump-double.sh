#!/bin/sh
# ab-free-notrump-double.sh — opener's takeout double of their two-level
# bid over responder's free `1NT`: an HCP floor
# (`decision.instinct.free_notrump_double_floor`, default off), on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh free-notrump-double \
#       scripts/ab-free-notrump-double.sh ab-results/free-notrump-double
#
#   base  … (the default: the generic takeout double, 12 HCP with at most
#           three cards in their suits)
#   d15   … --ns-free-notrump-double-floor 15
#
# Why.  `1♦ (1♥) 1NT (2♥) X` on `A65.J6.AQ872.KT2`: partner has limited the
# hand to 6-10 with their suit stopped, and a 14-count has nothing to ask.
# The other double floors stand aside there because partner has bid.  At the
# anchor `4f8f485a` (snapshot `ab-results/anchor/2026-12-27-5e95bcf0`,
# 409,600 boards, cells none and both) the ladder doubles
# `P* 1x (1y) 1NT (2z)` on 12 to 14 HCP where the net passes on 150 boards,
# +132 plain / +386 PD IMPs for the net (none 67, +9 / +71; both 83, +123 /
# +315; 12 HCP 58, +83 / +144; 13 HCP 57, +34 / +130; 14 HCP 35, +15 /
# +112), 144 of them over their raise; where the net bids three of a minor
# it is 68 more, +129 / +11, which the floor turns into a pass, not that
# bid.  On 15 HCP or more the two floors part on 13 boards, -14 / -17.
#
# Prediction (upper bound): d15 fires on about 0.06% of boards, +0.0003
# plain / +0.0009 PD IMPs/board, most of it where we are vulnerable.
#
# PRE-REGISTERED (2026-12-30, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - d15 wins plain 4/4 -> `Some(15)` is proposed to jdh8.
#   - d15 wins plain at ns and both and is plain non-inferior at none and ew
#     -> `Some(15)` is proposed with the flat cells recorded.
#   - Otherwise the knob stays `None`, a recorded opt-in; a plain loss in
#     any cell owes a trace of the worst boards by class first (the first
#     suspect: a six-card minor that wanted the three-level rebid).
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts at
# opener's call after `P* 1x (1y) 1NT (2z)`, base a double and the arm a
# pass or a bid.  Break down by cell, by HCP (12 / 13 / 14), by RHO's bid
# (the raise / a new suit), by opener's length in RHO's suit, by opener's
# longest suit (five or fewer / six or more), and by how base's auction
# ended (the double left in, responder's suit, `2NT` or `3NT`).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-free-notrump-double.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== free-notrump-double A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm d15 "$vul" --our-floor american-instinct --ns-free-notrump-double-floor 15
    diffpair d15 base "$vul"
done
log "=== free-notrump-double A/B done"
