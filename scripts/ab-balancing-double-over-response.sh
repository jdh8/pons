#!/bin/sh
# ab-balancing-double-over-response.sh — the double once their one-level
# response is passed round to us
# (`decision.instinct.balancing_double_over_response`, default off), on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one
# solve.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh balancing-double-over-response \
#       scripts/ab-balancing-double-over-response.sh \
#       ab-results/balancing-double-over-response
#
#   base  … (the default: pass short of the direct seat's double)
#   d11   … --ns-balancing-double-over-response 11
#   d9    … --ns-balancing-double-over-response 9
#
# Why.  `(1♦) - (1♠) - - X` on `84.Q42.AT832.AJ3`.  Opener passed a
# one-level response, so both of them are limited and partner holds the
# balance.  At the anchor `4b21316e` (409,600 boards, cells none and both)
# the net doubles `P* (1x) - (1y) - -` where the ladder passes on 202
# boards, +217 plain / +185 PD IMPs for the net (none 118, +129 / +116;
# both 84, +88 / +69), 196 of them `(1m) - (1M) - -`.  With at most three
# cards in the suit they play and three or more in each unbid suit, 9 HCP
# or more is 177 boards (+201 / +187) and 11 or more 139 (+155 / +102).
# The net picks its hands; the knob doubles on every hand of the shape,
# so the trace is an upper bound.  Advancer's jumps give back a king
# (four of a major 14 points, `3NT` 16 HCP), as facing the balancing
# double.
#
# Prediction (upper bound): d11 +0.0004 plain / +0.0002 PD IMPs/board,
# the step d9 - d11 +0.0001 / +0.0002; the plain half-width is about
# 0.0002.
#
# PRE-REGISTERED (2026-12-26, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - d9 wins plain 4/4 and the step d9 - d11 loses plain in no cell ->
#     `Some(9)` is proposed to jdh8.
#   - Otherwise, d11 wins plain 4/4 -> `Some(11)` is proposed.
#   - A win only where we are vulnerable or only where we are not -> the
#     split by vulnerability is offered as a follow-up, the knob stays
#     `None`.
#   - Otherwise the knob stays `None`, a recorded opt-in; a plain loss in
#     any cell owes a trace of the worst boards by class first.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts where
# the arm doubles and base passes, in the pass-out seat after
# `P* (1x) - (1y) - -` (check `off_call != '-'`).  Break down by cell, by
# HCP (9-10 / 11-12 / 13+), by our length in their live suit (0-1 / 2 /
# 3), by the pair of their suits (minor then major / other), and by how
# the arm's auction ended (the double passed out, our partscore, our
# game, they bid on).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-balancing-double-over-response.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== balancing-double-over-response A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm d11 "$vul" --our-floor american-instinct --ns-balancing-double-over-response 11
    arm d9 "$vul" --our-floor american-instinct --ns-balancing-double-over-response 9
    diffpair d11 base "$vul"
    diffpair d9 base "$vul"
    diffpair d9 d11 "$vul"
done
log "=== balancing-double-over-response A/B done"
