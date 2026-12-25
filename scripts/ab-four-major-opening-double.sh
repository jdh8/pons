#!/bin/sh
# ab-four-major-opening-double.sh — the direct double of their `4♥` or
# `4♠` opening on HCP (`decision.instinct.four_major_opening_double`,
# default off), on the ladder arm, vs BBA, four cells, plain DD + perfect
# defense from one solve.  Arms are sequential and share one persistent
# fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh four-major-opening-double \
#       scripts/ab-four-major-opening-double.sh \
#       ab-results/four-major-opening-double
#
#   base  … (the default: `high_level_double`, 19 HCP in our own hand)
#   d15   … --ns-four-major-opening-double 15
#   d13   … --ns-four-major-opening-double 13
#
# Why.  `(4♠) X` on `K4.J872.AK87.KQ3`.  The takeout doubles stop at the
# three level and `high_level_double` (default 19) counts our HCP plus
# partner's shown floor, nothing yet.  At the anchor `1a11529b` (409,600
# boards, cells none and both) the net doubles `P* (4♥)` or `P* (4♠)`
# directly where the ladder passes on 76 boards, +370 plain / +57 PD IMPs
# for the net: `(4♠)` 37 (+209 / +18), `(4♥)` 39 (+161 / +39); 13 or 14
# HCP 17 (+94 / +17), 15 or more 59 (+276 / +40); at most two cards in
# their suit 58 (+272 / +92), three or more 18 (+98 / -35); none 48
# (+223 / +27), both 28 (+147 / +30).  The net's partner passes the
# double out on 56 (+258 / +0) and bids on 20; the ladder's advance of a
# double stops at the three level, so the arm's partner always passes.  The net picks its hands; the knob
# doubles on every hand of the count, so the trace is an upper bound, and
# a plain gain with PD flat is what a penalty double looks like.
#
# Prediction (upper bound): d15 +0.0007 plain / +0.0001 PD IMPs/board, the
# step d13 - d15 +0.0002 / +0.0000; the plain half-width is about 0.0003.
#
# PRE-REGISTERED (2026-12-24, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - d13 wins plain 4/4 and the step d13 - d15 loses plain in no cell ->
#     `Some(13)` is proposed to jdh8.
#   - Otherwise, d15 wins plain 4/4 -> `Some(15)` is proposed.
#   - A win only where we are vulnerable or only where we are not -> the
#     split by vulnerability is offered as a follow-up, the knob stays
#     `None`.
#   - Otherwise the knob stays `None`, a recorded opt-in; a plain loss in
#     any cell owes a trace of the worst boards by class first.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts where
# the arm doubles and base passes, directly over `P* (4♥)` or `P* (4♠)`
# (check `off_call != '-'`).  Break down by cell, by their suit, by HCP
# (13-14 / 15-16 / 17-18), by our length in their suit (0-1 / 2 / 3+), by
# our length in the other major, and by how the arm's auction ended (the
# double passed out and made / down, they ran, we bid on).
#
# MEASURED 2026-12-25 at d193998a (the queue snapshot, unsigned twin of the
# authoring commit 3f48f274; pueue 34 `four-major-opening-double`,
# SEED_BASE=1798146941827930159, 1638400 bd/arm/vul).  IMPs/board +- 95%:
#   pair        cell  fired  plain DD           PD                 verdicts
#   d15 - base  none  601    +0.00081 +-0.0002  -0.00003 +-0.0000  win / non-inf
#   d15 - base  ns    316    +0.00013 +-0.0001  -0.00006 +-0.0000  win / loss
#   d15 - base  ew    603    +0.00126 +-0.0002  +0.00005 +-0.0001  win / non-inf
#   d15 - base  both  323    +0.00033 +-0.0002  -0.00005 +-0.0000  win / loss
#   d13 - base  none  1138   +0.00098 +-0.0002  -0.00005 +-0.0001  win / non-inf
#   d13 - base  ns    586    +0.00014 +-0.0002  -0.00009 +-0.0001  non-inf / loss
#   d13 - base  ew    1142   +0.00167 +-0.0003  +0.00006 +-0.0001  win / non-inf
#   d13 - base  both  594    +0.00043 +-0.0002  -0.00008 +-0.0001  win / loss
#   d13 - d15   none  537    +0.00018 +-0.0002  -0.00002 +-0.0000  win / non-inf
#   d13 - d15   ns    270    +0.00000 +-0.0001  -0.00003 +-0.0000  non-inf / non-inf
#   d13 - d15   ew    539    +0.00041 +-0.0002  +0.00001 +-0.0001  win / non-inf
#   d13 - d15   both  271    +0.00010 +-0.0001  -0.00003 +-0.0000  non-inf / non-inf
# Read first held on every board; the double is passed out on all but 22.
# Second branch: `d13` is non-inferior at ns, `d15` wins plain 4/4 (pooled
# by deal +4,142 +-974 IMPs, PD -155 +-253), so `Some(15)` is proposed.
# Read block: docs/ml-opt-out/high-level-pass.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-four-major-opening-double.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== four-major-opening-double A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm d15 "$vul" --our-floor american-instinct --ns-four-major-opening-double 15
    arm d13 "$vul" --our-floor american-instinct --ns-four-major-opening-double 13
    diffpair d15 base "$vul"
    diffpair d13 base "$vul"
    diffpair d13 d15 "$vul"
done
log "=== four-major-opening-double A/B done"
