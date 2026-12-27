#!/bin/sh
# ab-balancing-double-before-notrump.sh — the pass-out seat's double before
# the jump to `3NT` over their major
# (`decision.instinct.balancing_double_before_notrump`, default off), on
# the ladder arm, vs BBA, four cells, plain DD + perfect defense from one
# solve.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh balancing-double-before-notrump \
#       scripts/ab-balancing-double-before-notrump.sh \
#       ab-results/balancing-double-before-notrump
#
#   base  … --ns-balancing-double-before-notrump 0   (`3NT` whenever the
#           game rule says so; the default until the flip of 2026-12-27)
#   l1    … --ns-balancing-double-before-notrump 1   (`P* (1M) - -`)
#   l2    … --ns-balancing-double-before-notrump 2   (and `P* (2M) - -`)
#
# Why.  `(2♠) - - X` and not `3NT` on `K82.A2.AKT5.KQ97`; `(1♠) - - X` on
# `AT43.AQ2.A6.AT87`.  Partner's pass shows nothing, so the ladder's `3NT`
# game rule runs on the trick evaluator alone and jumps on 14 HCP and up;
# the double keeps the other major, the leave-in and `3NT` itself (the
# doubler bids it over the advance).  At the anchor `4b21316e` (409,600
# boards, cells none and both) the net doubles where the ladder bids
# `3NT` over their weak two in a major on 222 boards, +275 plain / +623
# PD IMPs for the net (none 93, +103 / +274; both 129, +172 / +349), and
# over their one of a major on 91, +108 / +262 (none 37, +34 / +97; both
# 54, +74 / +165).  The knob doubles on 17 HCP or the balancing
# double's shape; by HCP 17 or that shape is 199 of the 222 (+188 / +495)
# and all 91.  Over their minor the same pair is 135 boards, -62 / +32,
# so the knob leaves a minor alone.
#
# Prediction (upper bound): l1 +0.0003 plain / +0.0006 PD IMPs/board, the
# step l2 - l1 +0.0005 / +0.0012; the plain half-width is about 0.0003.
#
# PRE-REGISTERED (2026-12-26, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - l2 wins plain 4/4 and the step l2 - l1 loses plain in no cell ->
#     `Some(2)` is proposed to jdh8.
#   - Otherwise, l1 wins plain 4/4 -> `Some(1)` is proposed.
#   - Otherwise, the step l2 - l1 wins plain 4/4 -> a weak-two-only form
#     is offered as a follow-up (unauthored), the knob stays `None`.
#   - Otherwise the knob stays `None`, a recorded opt-in; a plain loss in
#     any cell owes a trace of the worst boards by class first.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts in the
# pass-out seat over `P* (1M) - -` or `P* (2M) - -`, base `3NT` and the
# arm double.  Break down by cell, by their opening (1♥ / 1♠ / 2♥ / 2♠),
# by HCP (14-16 / 17-19 / 20+), by our length in their suit, by the
# doubler's test (shape / 17 HCP only), and by how the arm's auction
# ended (the double passed out, `3NT` after the advance, a major-suit
# contract, a partscore).
#
# MEASURED 2026-12-27 at eb194086 (the queue snapshot, a freeze of the
# authoring commit 47209931; pueue 54 `balancing-double-before-notrump`,
# SEED_BASE=1798293031614290804, 1638400 bd/arm/vul).  IMPs/board +- 95%:
#   pair       cell  fired  plain DD          PD                verdicts
#   l1 - base  none  135    +0.0001 +-0.0001  +0.0002 +-0.0001  non-inferior / win
#   l1 - base  ns    217    -0.0000 +-0.0001  +0.0001 +-0.0002  non-inferior / non-inferior
#   l1 - base  ew    147    +0.0002 +-0.0001  +0.0004 +-0.0001  win / win
#   l1 - base  both  217    +0.0001 +-0.0002  +0.0003 +-0.0002  non-inferior / win
#   l2 - base  none  611    +0.0006 +-0.0002  +0.0014 +-0.0002  win / win
#   l2 - base  ns    777    +0.0005 +-0.0003  +0.0013 +-0.0003  win / win
#   l2 - base  ew    634    +0.0008 +-0.0002  +0.0015 +-0.0003  win / win
#   l2 - base  both  794    +0.0009 +-0.0003  +0.0018 +-0.0003  win / win
#   l2 - l1    none  476    +0.0006 +-0.0002  +0.0012 +-0.0002  win / win
#   l2 - l1    ns    560    +0.0005 +-0.0002  +0.0012 +-0.0003  win / win
#   l2 - l1    ew    487    +0.0006 +-0.0002  +0.0011 +-0.0002  win / win
#   l2 - l1    both  577    +0.0008 +-0.0003  +0.0015 +-0.0003  win / win
# Read first held (every divergent board is base `3NT`, arm double, in
# the pass-out seat over their major).  Pooled by deal, plain / PD:
# l1 - base +559 +-683 / +1553 +-795 on 716 boards; l2 - base +4550
# +-1406 / +9741 +-1669 on 2816; l2 - l1 +3991 +-1229 / +8188 +-1467 on
# 2100.  First branch: `Some(2)` is proposed to jdh8.  The double passed
# out 781, +3744 / +5544; our major game 670, +1582 / +1964; our minor
# partscore 538, -1197 / -318.  One level, 17 HCP without the shape:
# 466, -277 / +389.
# Read block: docs/ml-opt-out/balancing-double.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-balancing-double-before-notrump.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== balancing-double-before-notrump A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --ns-balancing-double-before-notrump 0
    arm l1 "$vul" --our-floor american-instinct --ns-balancing-double-before-notrump 1
    arm l2 "$vul" --our-floor american-instinct --ns-balancing-double-before-notrump 2
    diffpair l1 base "$vul"
    diffpair l2 base "$vul"
    diffpair l2 l1 "$vul"
done
log "=== balancing-double-before-notrump A/B done"
