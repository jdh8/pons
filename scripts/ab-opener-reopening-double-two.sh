#!/bin/sh
# ab-opener-reopening-double-two.sh — opener's reopening double of a
# two-level overcall on shortness
# (`decision.instinct.opener_reopening_double_two`, default off), on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh opener-reopening-double-two \
#       scripts/ab-opener-reopening-double-two.sh \
#       ab-results/opener-reopening-double-two
#
#   base  … (the default: the generic takeout double, 12 HCP under its
#           shape discipline or 17 points)
#   l1    … --ns-opener-reopening-double-two 1
#   l2    … --ns-opener-reopening-double-two 2
#
# Why.  `1♥ (2♦) - - X` on `986.AKJ83.5.AJ93`, `1♦ (2♠) - - X` on
# `6.A975.AQJ32.T95` (11 HCP).  The one-level form
# (`opener_reopening_double`, default 2 since 2026-12-26) won plain 4/4;
# this is the same double a level up, which that lane recorded as not
# authored.  At the anchor `4b21316e` (snapshot
# `ab-results/anchor/2026-12-25-d2bd5801`, 409,600 boards, cells none and
# both) the net doubles `1x (2y) - -` where the ladder passes on 297
# boards, +166 plain / +134 PD IMPs for the net.  With three or more cards
# in each unbid suit: a void or singleton in LHO's suit 163 (+141 / +141),
# a doubleton 77 (+18 / +53); a short unbid suit 56 (+7 / -60), not
# authored.  By length alone: void 20 (-55 / -8), singleton 144 (+199 /
# +149), doubleton 129 (+17 / +1).  By HCP: 11 or fewer 68 (+141 / +79), 12
# to 13 133 (-50 / +24), 14 to 15 75 (+72 / +75), 16 or more 21 (+3 / -44).
# A jump overcall 50 (+54 / -3), a simple one 247 (+112 / +137).  none 155
# (+99 / +98), both 142 (+67 / +36).  The net picks its hands; the knob
# doubles on every hand of the shape, so the trace is an upper bound.
#
# Prediction (upper bound): l1 +0.0003 plain / +0.0003 PD IMPs/board, the
# step l2 - l1 +0.0000 / +0.0001; the plain half-width is about 0.0002.
#
# PRE-REGISTERED (2026-12-26, before any number is read; the agent's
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
# the arm doubles and base passes, in opener's seat after `1x (2y) - -`
# (check `off_call != '-'`; a board where base bids a suit or notrump is a
# shadowing bug, the double must not outrank those).  Break down by cell,
# by our length in LHO's suit (0 / 1 / 2), by HCP (11 or fewer / 12-13 /
# 14+), by jump or simple overcall, by the suits, and by how the arm's
# auction ended (the double passed out, partner's suit at the two or three
# level, they bid on).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-opener-reopening-double-two.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== opener-reopening-double-two A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm l1 "$vul" --our-floor american-instinct --ns-opener-reopening-double-two 1
    arm l2 "$vul" --our-floor american-instinct --ns-opener-reopening-double-two 2
    diffpair l1 base "$vul"
    diffpair l2 base "$vul"
    diffpair l2 l1 "$vul"
done
log "=== opener-reopening-double-two A/B done"
