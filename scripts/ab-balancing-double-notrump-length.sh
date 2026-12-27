#!/bin/sh
# ab-balancing-double-notrump-length.sh — a cap on the 17 HCP hand's
# length in their suit for the pass-out seat's double before `3NT` over
# their one of a major
# (`decision.instinct.balancing_double_before_notrump_one_level_length`,
# default off), on the ladder arm, vs BBA, four cells, plain DD + perfect
# defense from one solve.  Arms are sequential and share one persistent
# fresh seed.
#
#   BOARDS=3276800 scripts/queue-ab.sh balancing-double-notrump-length \
#       scripts/ab-balancing-double-notrump-length.sh \
#       ab-results/balancing-double-notrump-length
#
#   base  … (the default: any 17 HCP hand doubles `P* (1M) - -` first)
#   n3    … --ns-balancing-double-before-notrump-one-level-length 3
#
# Why.  `(1♠) - - 3NT`, not the double, on `AT43.AQ2.A6.AT87`.  In A/B
# `balancing-double-before-notrump` (1,638,400 boards a cell, four cells)
# the one-level double on four or more cards in their suit was 135 boards
# on 58 deals, -306 +-259 plain / -137 +-307 PD IMPs (four cards 93, -138
# / -21; five or more 42, -168 / -116; `1♥` 72, -281 / -212; `1♠` 63, -25
# / +75; none 23, -32 / +6; ns 44, -135 / -90; ew 24, -13 / +28; both 44,
# -126 / -81).  Such a hand is never the shape, so it doubles on the 17
# HCP test alone, and the advance lands in a partscore.  With three cards
# or fewer the 17 HCP hand without the shape was 331 boards, +29 / +526.
# The slice was read after the run (post hoc), so regression to the mean
# is expected; twice the boards here for a footprint of 0.002%.
#
# Prediction (upper bound): n3 +0.00005 plain / +0.00002 PD IMPs/board,
# about 70 boards a cell; pooled plain half-width about 0.00003.
#
# PRE-REGISTERED (2026-12-27, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.
#   - n3 loses plain in no cell and its plain sum pooled by deal over the
#     four cells has a 95% interval above 0 -> `Some(3)` is proposed to
#     jdh8.
#   - Otherwise the knob stays `None`, a recorded opt-in, and the lane is
#     closed: no second slice.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts in the
# pass-out seat over `P* (1M) - -`, base double and the arm `3NT`, on 17
# HCP or more with four or more cards in their suit.  Break down by cell,
# by their major, by our length in it (4 / 5+), by HCP (17-19 / 20+), and
# by how base's auction ended (the double passed out, our partscore, our
# game, their contract).
#
# MEASURED 2026-12-28 at aeb8c063 (the queue snapshot, a freeze of the
# authoring commit 3449bd41; pueue 62 `balancing-double-notrump-length`,
# SEED_BASE=1798365517897649982, 3276800 bd/arm/vul).  IMP sums +- 95%
# (per board every cell is 0.0000 +-0.0000):
#   pair       cell  fired  plain DD   PD         verdicts
#   n3 - base  none  55     -53 +-99   -89 +-117  non-inferior / non-inferior
#   n3 - base  ns    79     +24 +-136  -62 +-160  non-inferior / non-inferior
#   n3 - base  ew    56     -82 +-111  -120 +-127 non-inferior / non-inferior
#   n3 - base  both  79     -36 +-139  -128 +-161 non-inferior / non-inferior
# Read first held (269 boards on 106 deals, all base double and n3 `3NT`
# in the pass-out seat over their major, 17+ HCP, four or more cards in
# it).  Pooled by deal, plain / PD: -147 +-396 / -399 +-473.  No cell a
# plain loss, the pooled interval not above 0: second branch, the knob
# stays `None`, the lane is closed.  The post-hoc slice did not
# replicate.  Four cards 233, -209 / -454; five or more 36, +62 / +55;
# base ended in our partscore 120, +90 / -2; in our game 68, -118 / -96.
# Read block: docs/ml-opt-out/balancing-double.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-balancing-double-notrump-length.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== balancing-double-notrump-length A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm n3 "$vul" --our-floor american-instinct --ns-balancing-double-before-notrump-one-level-length 3
    diffpair n3 base "$vul"
done
log "=== balancing-double-notrump-length A/B done"
