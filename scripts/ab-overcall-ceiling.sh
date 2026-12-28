#!/bin/sh
# ab-overcall-ceiling.sh — the most points for a simple overcall
# (`decision.instinct.overcall_ceiling`, default 16), on the ladder arm, vs
# BBA, four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh overcall-ceiling \
#       scripts/ab-overcall-ceiling.sh ab-results/overcall-ceiling
#
#   base  … --ns-overcall-ceiling 16   (the default: 17 points double first)
#   c18   … --ns-overcall-ceiling 18
#   c20   … --ns-overcall-ceiling 20
#
# Why.  `(1♦) - (1♠) 2♥` on `K6.AKQJ65.9.Q854`.  The ladder's overcall
# rule stops at 16 points and length counts toward points, so 15 HCP and
# a six-card suit doubles first on the strong double (17 points, any
# shape).  At the anchor `4f8f485a` (409,600 boards, cells none and both)
# the net bids a new suit as our side's first action where the ladder
# doubles on 688 boards, +1,213 plain / +1,281 PD IMPs for the net (none
# 388, +496 / +529; both 300, +717 / +752).  By HCP: 15 is 126 boards
# (+187 / +190), 16 is 230 (+559 / +564), 17 is 171 (+316 / +345), 18 is
# 64 (+69 / +130), 19 is 32 (+90 / +72).  Five cards 342 (+680 / +758),
# six 276 (+367 / +433).  By seat: `(1x) - (1y)` 164 (+517 / +425), over
# their three-level opening 154 (+120 / +267), `(1x) - (2y)` 73 (+205 /
# +165), the pass-out seat over one of a suit 73 (+91 / +171).  The
# rule's three levels at the cheapest level are 486 of the 688 (+998 /
# +916): one 107 (+344 / +273), two 192 (+504 / +473), three 187 (+150 /
# +170); the rest are four-level bids and 18 jumps, which the rule does
# not make.  The net picks its hands; the knob overcalls on every hand
# of the band, so the trace is an upper bound.
# docs/ml-opt-out/fourth-seat-overcalls.md.
#
# Prediction (upper bound): c20 +0.0024 plain / +0.0022 PD IMPs/board,
# most of it by c18; the plain half-width is about 0.0003.
#
# PRE-REGISTERED (2026-12-28, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - c20 wins plain 4/4 and the step c20 - c18 loses plain in no cell ->
#     `20` is proposed to jdh8.
#   - Otherwise, c18 wins plain 4/4 -> `18` is proposed.
#   - Otherwise the knob stays `16`, a recorded opt-in; a plain loss in any
#     cell owes a trace of the worst boards by class first (by level of the
#     overcall, by seat, by suit length).
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`
# (`american()` runs the ladder only in the constructive book, so
# IDENTICAL is expected).
# Read first: fired per cell, and that every divergent board parts where
# the arm bids a suit and base doubles, as our side's first action (check
# `off_call != '-'`).  Break down by cell, by the overcall's level (1 / 2
# / 3), by suit length (5 / 6+), by points band (17-18 / 19-20), by seat
# (direct / over RHO's response / pass-out), and by how the arm's auction
# ended (the overcall passed out, our partscore, our game, they bid on).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-overcall-ceiling.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== overcall-ceiling A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --ns-overcall-ceiling 16
    arm c18 "$vul" --our-floor american-instinct --ns-overcall-ceiling 18
    arm c20 "$vul" --our-floor american-instinct --ns-overcall-ceiling 20
    diffpair c18 base "$vul"
    diffpair c20 base "$vul"
    diffpair c20 c18 "$vul"
done
log "=== overcall-ceiling A/B done"
