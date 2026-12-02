#!/bin/sh
# ab-doubled-rebid-runout.sh — responder's runout from opener's doubled minor
# rebid (`1M - 1NT - 2m (X)`, `instinct.doubled_rebid_runout`) on the ladder
# arm, vs BBA, four cells, plain DD + perfect defense from one solve.  Arms
# are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh doubled-rebid-runout \
#       scripts/ab-doubled-rebid-runout.sh ab-results/doubled-rebid-runout
#
# Why.  The first lane of the deterministic campaign (docs/ml-opt-out.md).
# Since b7aec33a the card says `Semi forcing 1NT = 1`, and BBA doubles our
# two-level minor rebid for penalty: at the anchor `bc64fc7a` the doubler
# held five or six of the minor on 118 of 131 boards.  The ladder has no
# preference rule, so responder passes on every hand: 65 / 66 table-boards
# (none / both) passed out, -444 / -594 plain vs BBA, against 10 / 5 boards
# at `4592d0a3`.  The net arm passes out 14 / 12 and is positive.  Priced
# double-dummy on the 120 minor boards, `2m` doubled takes 5.99 tricks and
# `2M` 7.62; the preference beats the pass by about 8 IMPs a board.
#
#   base    --our-floor american-instinct --no-ns-doubled-rebid-runout
#   runout  --our-floor american-instinct: `2M` on two-plus cards,
#           a long suit of responder's own when short in the major, `3M` on
#           the three-card limit raise, pass on five of the minor; opener
#           passes the runout and accepts the limit raise on 14+ points
#
# Read runout against base: fired per cell, then by the first divergent call
# (our `2M` / own suit / `3M` against base's pass).  The gate is `ours`: every
# divergent board is one we opened.  Verdict per docs/measurement.md and
# docs/ml-opt-out.md §4 (a ladder rule the net arm never runs): plain DD is
# the verdict, PD the guard (against BBA a PD loss is recorded, not a veto);
# delta = 0.002 IMPs/board.  `american()` is untouched by construction: the
# knob is default off, and on it is inert under the net floor
# (`doubled_rebid_runout_is_inert_under_the_net_floor`).
#
# MEASURED 2026-12-02 at 6f19265c (pueue 82, SEED_BASE=1796174861692141965,
# 819200 bd/arm/vul): WON 4/4, plain and PD.  IMPs/board, 95% CI, plain / PD:
#   none  +0.0008 +-0.0002 / +0.0009 +-0.0002   118 fired, +5.65 / fired
#   ns    +0.0010 +-0.0003 / +0.0011 +-0.0003   116 fired, +7.39 / fired
#   ew    +0.0008 +-0.0002 / +0.0009 +-0.0002   118 fired, +5.75 / fired
#   both  +0.0010 +-0.0003 / +0.0011 +-0.0003   115 fired, +7.37 / fired
# Gate PASSED in all four cells.  Pooled 467 fired, +3050 plain / +3252 PD,
# 367 wins and 72 losses.  By first call against base's pass (plain): 2S 182
# boards +1204, 2H 96 +635, 2D 42 +363, 3C 30 +244, 3S 16 +144, 3H 11 +120.
# The only negative lane is the third-seat 1S opening (28 boards, -28).
# Default on since 2026-12-02 (jdh8).  Run with the knob as an opt-in
# `--ns-doubled-rebid-runout` on arm; the flags below are the post-flip
# spelling.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-doubled-rebid-runout.sh RESULTS_DIR}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence'
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== doubled-rebid-runout A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --no-ns-doubled-rebid-runout
    arm runout "$vul" --our-floor american-instinct
    gatepair runout base "$vul" \
        || log "isolation gate runout vs base ($vul) FAILED, scoring anyway"
    diffpair runout base "$vul"
done
log "=== doubled-rebid-runout A/B done"
