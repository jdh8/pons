#!/bin/sh
# ab-free-notrump-rebid.sh — opener's six-card suit again over responder's
# free `1NT` (`decision.instinct.free_notrump_suit_rebid`, default off), on
# the ladder arm, vs BBA, four cells, plain DD + perfect defense from one
# solve.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh free-notrump-rebid \
#       scripts/ab-free-notrump-rebid.sh ab-results/free-notrump-rebid
#
#   base  … (the default: opener passes `1NT`)
#   r6    … --ns-free-notrump-suit-rebid 6
#
# Why.  `1♦ (1♠) 1NT - 2♦` on `84.K3.AQJ842.Q52`.  At the anchor `f2627ded`
# (409,600 boards, cells none and both) the net rebids a six-card suit
# where the ladder passes on 195 boards, +205 plain / +418 PD IMPs for the
# net (clubs 100 boards, +75 / +167; diamonds 70, +58 / +142; hearts 25,
# +72 / +109), on 10 to 14 HCP.  The competitive rebid rule does not reach
# the seat: it wants their bid live, and here `1NT` is ours.
#
# Prediction (upper bound): r6 fires on about 0.05% of boards (about 800 a
# cell at 1,638,400), +0.0005 plain / +0.0010 PD IMPs/board; the plain
# half-width at that density is about 0.0002.
#
# PRE-REGISTERED (2026-12-22, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - r6 wins plain 4/4, or is plain non-inferior 4/4 with a PD win 4/4 ->
#     `Some(6)` is proposed to jdh8.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior without either -> the knob stays `None`, a
#     recorded opt-in, and the lane closes.
#   - A plain loss in any cell -> the knob stays `None`, and the worst
#     boards are traced by class first (the suit, the HCP, what responder
#     did over the rebid).
# Read first: fired per cell, and that every divergent board parts where
# r6 bids two of the opened suit on six cards or more and base passes,
# after `1x (1y) 1NT -`.  Break down by cell, by the suit, by HCP (to 14 /
# 15 and up), and by how r6's auction ended (two of the suit, ours higher,
# theirs).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-free-notrump-rebid.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== free-notrump-rebid A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm r6 "$vul" --our-floor american-instinct --ns-free-notrump-suit-rebid 6
    diffpair r6 base "$vul"
done
log "=== free-notrump-rebid A/B done"
