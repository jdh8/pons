#!/bin/sh
# ab-balancing-double-over-raise.sh — the takeout double after their
# major-suit raise is passed round to us
# (`decision.instinct.balancing_double_over_raise`, default off), on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh balancing-double-over-raise \
#       scripts/ab-balancing-double-over-raise.sh ab-results/balancing-double-over-raise
#
#   base  … (the default: the shape double, 12 HCP and no flat hand)
#   d11   … --ns-balancing-double-over-raise 11
#
# Why.  `(1♥) - (2♥) - - X` on `KJ84.932.AJ8.K53`.  At the anchor
# `f2627ded` (409,600 boards, cells none and both) the net doubles where
# the ladder passes on 155 boards, +218 plain / +139 PD IMPs for the net:
# 115 at none (+181 / +170) and 40 at both (+37 / -31); 95 are 4333 (+172
# / +118), which the shape double bars below 15 HCP; 147 are on 11 to 14
# HCP and seven on 10.
# Both sides are authored: the advancer of a double in this seat gives the
# king back (four of a major on 14 points, `3NT` on 16 HCP).  The floor is
# 11, the count the reader already gives a defensive double, so no reading
# moves and `american()` cannot.
#
# Prediction (upper bound): d11 fires on about 0.04% of boards (about 600
# a cell at 1,638,400), +0.0009 plain / +0.0008 PD IMPs/board at none and
# ew, +0.0002 / -0.0002 at ns and both; the plain half-width is about
# 0.0002.
#
# PRE-REGISTERED (2026-12-22, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - d11 wins plain 4/4 -> `Some(11)` is proposed to jdh8.  The flip is his
#     and owes `scripts/smoke-identity.sh … default`.
#   - d11 wins plain at none and ew and is plain non-inferior at ns and
#     both -> `Some(11)` is still proposed, the vulnerable cells recorded.
#   - d11 wins plain at none and ew and loses at ns or both -> a
#     not-vulnerable form is offered as a follow-up; the knob stays `None`.
#   - Otherwise the knob stays `None`, a recorded opt-in; a plain loss at
#     none or ew owes a trace of the worst boards by class first (the
#     shape, what the advancer bid, whether they bid on).
# Read first: fired per cell, and that every divergent board parts at the
# double in the pass-out seat after `P* (1M) - (2M) - -`, or at the
# advancer's call over it (the give-back also binds on base's own 12-HCP
# doubles; report those boards apart).  Break down by cell, by shape (4333
# / 4432 / other), by cards in their major, by HCP, and by how d11's
# auction ended (ours at the two level, the three level, higher, theirs at
# three, their two doubled).
#
# MEASURED 2026-12-23 at b641ef6a (the queue snapshot of the authoring
# commit; pueue 8 `balancing-double-over-raise`,
# SEED_BASE=1797968517552374859, 1638400 bd/arm/vul).  IMPs/board +- 95%;
# fired = divergent boards:
#   pair        cell  fired  plain DD          PD                verdicts
#   d11 - base  none  1000   +0.0007 +-0.0001  +0.0010 +-0.0002  win / win
#   d11 - base  ns    1028   +0.0001 +-0.0002  -0.0005 +-0.0002  non-inf / loss
#   d11 - base  ew    996    +0.0008 +-0.0002  +0.0013 +-0.0002  win / win
#   d11 - base  both  1024   -0.0000 +-0.0002  -0.0005 +-0.0002  non-inf / loss
# Read first held: 3990 of 4048 divergent boards part at the double, the
# other 58 at the advancer's give-back over base's own double (-99 plain
# / -5 PD in all, inside the noise).  The double gains by pushing them to
# three; vulnerable, the double of their spade raise loses (1046 boards,
# -445 plain / -1663 PD) and of their heart raise gains plain (972, +637
# / +0).  The rule's second branch: Some(11) is proposed to jdh8, the
# vulnerable cells and their PD loss recorded.
# Breakdowns: docs/ml-opt-out/balancing-double.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-balancing-double-over-raise.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== balancing-double-over-raise A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm d11 "$vul" --our-floor american-instinct --ns-balancing-double-over-raise 11
    diffpair d11 base "$vul"
done
log "=== balancing-double-over-raise A/B done"
