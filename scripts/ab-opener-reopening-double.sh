#!/bin/sh
# ab-opener-reopening-double.sh — opener's reopening double of a one-level
# overcall on shortness (`decision.instinct.opener_reopening_double`,
# default off), on the ladder arm, vs BBA, four cells, plain DD + perfect
# defense from one solve.  Arms are sequential and share one persistent
# fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh opener-reopening-double \
#       scripts/ab-opener-reopening-double.sh \
#       ab-results/opener-reopening-double
#
#   base  … (the default: the direct seat's double, 12 HCP and its shape
#           discipline)
#   l1    … --ns-opener-reopening-double 1
#   l2    … --ns-opener-reopening-double 2
#
# Why.  `1♥ (1♠) - - X` on `A.Q9653.J92.AQ64` (11 HCP) and on
# `97.AQT72.KT7.AQ6` (a 5-3-3-2 of 13).  The ladder holds opener's
# reopening double to the direct seat's rule, 12 HCP and no 5-3-3-2 or
# 4-4-3-2 under 14, though partner's pass over the overcall may be a trap
# pass.  At the anchor `1a11529b` (409,600 boards, cells none and both) the
# net doubles `1x (1y) - -` where the ladder passes on 155 boards, +319
# plain / +201 PD IMPs for the net, every one with three or more cards in
# each unbid suit but three: a void or singleton in LHO's suit 52 (+173 /
# +60), 39 of them on 11 HCP (+167 / +38); a doubleton 70 (+48 / +74);
# three cards 30 (+78 / +38), not authored.  At most two cards: none 60
# (+124 / +84), both 64 (+112 / +74).  The net picks its hands; the knob
# doubles on every hand of the shape, so the trace is an upper bound.
#
# Prediction (upper bound): l1 +0.0004 plain / +0.0001 PD IMPs/board, the
# step l2 - l1 +0.0001 / +0.0002; the plain half-width is about 0.0002.
#
# PRE-REGISTERED (2026-12-24, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - l2 wins plain 4/4 and the step l2 - l1 loses plain in no cell ->
#     `Some(2)` is proposed to jdh8.
#   - Otherwise, l1 wins plain 4/4 -> `Some(1)` is proposed.
#   - A win only where we are vulnerable or only where we are not -> the
#     split by vulnerability is offered as a follow-up, the knob stays
#     `None`.
#   - Otherwise the knob stays `None`, a recorded opt-in; a plain loss in
#     any cell owes a trace of the worst boards by class first.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts where
# the arm doubles and base passes, in opener's seat after `1x (1y) - -`
# (check `off_call != '-'`; a board where base bids a suit or `1NT` is a
# shadowing bug, the double must not outrank those).  Break down by cell,
# by our length in LHO's suit (0-1 / 2), by HCP (11 / 12-13 / 14+), by our
# pattern (5-3-3-2 / 4-4-3-2 / other), by the suits, and by how the arm's
# auction ended (the double passed out, partner's suit at the one or two
# level, they bid on).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-opener-reopening-double.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== opener-reopening-double A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm l1 "$vul" --our-floor american-instinct --ns-opener-reopening-double 1
    arm l2 "$vul" --our-floor american-instinct --ns-opener-reopening-double 2
    diffpair l1 base "$vul"
    diffpair l2 base "$vul"
    diffpair l2 l1 "$vul"
done
log "=== opener-reopening-double A/B done"
