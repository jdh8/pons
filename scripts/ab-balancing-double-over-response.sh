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
#   base  … --ns-balancing-double-over-response 0   (pass short of the
#           direct seat's double; the default until the flip of 2026-12-27)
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
# MEASURED 2026-12-27 at ade46f6b (the queue snapshot, a freeze of the
# authoring commit 47209931; pueue 56 `balancing-double-over-response`,
# SEED_BASE=1798324033278196872, 1638400 bd/arm/vul).  IMPs/board +- 95%:
#   pair        cell  fired  plain DD          PD                verdicts
#   d11 - base  none  627    +0.0005 +-0.0001  +0.0003 +-0.0001  win / win
#   d11 - base  ns    681    +0.0004 +-0.0001  +0.0002 +-0.0001  win / win
#   d11 - base  ew    627    +0.0005 +-0.0001  +0.0003 +-0.0001  win / win
#   d11 - base  both  677    +0.0004 +-0.0001  +0.0001 +-0.0002  win / non-inferior
#   d9 - base   none  1099   +0.0007 +-0.0001  +0.0004 +-0.0001  win / win
#   d9 - base   ns    1236   +0.0005 +-0.0002  +0.0001 +-0.0002  win / non-inferior
#   d9 - base   ew    1099   +0.0007 +-0.0002  +0.0004 +-0.0002  win / win
#   d9 - base   both  1232   +0.0004 +-0.0002  -0.0000 +-0.0002  win / non-inferior
#   d9 - d11    none  472    +0.0002 +-0.0001  +0.0001 +-0.0001  win / non-inferior
#   d9 - d11    ns    555    +0.0001 +-0.0001  -0.0001 +-0.0001  non-inferior / non-inferior
#   d9 - d11    ew    472    +0.0002 +-0.0001  +0.0001 +-0.0001  win / non-inferior
#   d9 - d11    both  555    +0.0000 +-0.0001  -0.0001 +-0.0002  non-inferior / non-inferior
# Read first held but for one deal (index 950649, four boards, -3 each:
# base already doubles `(1♦) - (1♥) - -` in the direct-seat form and the
# give-back turns advancer's `4♠` into a pass).  Pooled by deal, plain /
# PD: d11 - base +3078 +-800 / +1509 +-889 on 2612 boards; d9 - base
# +3748 +-1028 / +1369 +-1174 on 4666; d9 - d11 +670 +-645 / -140 +-766
# on 2054.  First branch: `Some(9)` is proposed to jdh8.  They bid on
# 1920, +2650 / +4343; our partscore undoubled 1584, +2134 / -2041;
# doubled 232, -741 / -933.  The step by our vulnerability: not
# vulnerable 944, +549 / +247; vulnerable 1110, +121 / -387.
# Read block: docs/ml-opt-out/balancing-double.md.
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
    arm base "$vul" --our-floor american-instinct --ns-balancing-double-over-response 0
    arm d11 "$vul" --our-floor american-instinct --ns-balancing-double-over-response 11
    arm d9 "$vul" --our-floor american-instinct --ns-balancing-double-over-response 9
    diffpair d11 base "$vul"
    diffpair d9 base "$vul"
    diffpair d9 d11 "$vul"
done
log "=== balancing-double-over-response A/B done"
