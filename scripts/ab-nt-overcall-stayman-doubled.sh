#!/bin/sh
# ab-nt-overcall-stayman-doubled.sh — systems on after they double the
# Stayman of our 1NT overcall, or the answer to it
# (`defense.nt_overcall_stayman_doubled`, default on since 2026-12-18), vs BBA, four cells,
# plain DD + perfect defense from one solve.  Four arms a cell, sequential,
# on one persistent fresh seed: the node is a book node, so it moves
# `american()` as well as the ladder.
#
#   BOARDS=819200 scripts/queue-ab.sh nt-overcall-stayman-doubled \
#       scripts/ab-nt-overcall-stayman-doubled.sh ab-results/nt-overcall-stayman-doubled
#
#   ladder-off  --our-floor american-instinct --no-ns-nt-overcall-stayman-doubled
#   ladder-on   --our-floor american-instinct
#   net-off     american() with --no-ns-nt-overcall-stayman-doubled
#   net-on      the shipped default, american()
# (As measured the knob was off and the on arms passed
# `--ns-nt-overcall-stayman-doubled`; the arms are the same systems.)
#
# Why.  The graft under our `1NT` overcall authors only uncontested keys, so
# `(1t) 1NT - 2♣ (X)` is the floor's.  The ladder reads `2♣` as no suit at
# all, passes, and we play `2♣` doubled.  The package reuses the entries of
# our own `1NT - 2♣ (X)`.  Trace (anchor d7975402, 409,600 boards): 78
# boards, 40 distinct deals, net minus ladder +450 plain / +330 PD IMPs.
#
# Prediction: about 155 boards fired per ladder cell of 819,200; ladder plain
# +0.0005 to +0.0011 IMPs/board (the upper figure replays them passing
# wherever no recorded auction applies); american() about 0 (replay -7 IMPs
# over 409,600 boards).
#
# PRE-REGISTERED (2026-12-17, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md).  The ladder
# pair is the verdict, the american() pair the non-inferiority guard.  A PD
# loss against BBA is recorded and is no veto.
#   - Ladder plain win 4/4 AND american() plain non-inferior 4/4 (every 95%
#     lower bound above -delta) -> default-on is proposed to jdh8.  The flip
#     is his and owes the alert-sites fixture and the `basic()` value.
#   - Plain non-inferior on both pairs without the ladder's 4/4 -> the knob
#     stays off, a recorded wash.
#   - A plain loss in any cell of either pair -> the knob stays off and the
#     worst boards are traced.
#   - Anything else (a lower bound at or below -delta without a loss) is
#     inconclusive: the knob stays off.
# Read first: the isolation gate (0 foreign: they opened every divergent
# board) and fired per cell.  Break down by trigger (`2♣ (X)` against the
# doubled answer) and by the rule's call.  Known losers, kept in: partner
# with exactly 8 HCP, and boards where they would have run from `2♣` doubled.
#
# MEASURED 2026-12-18 at 1c6d0182 (pueue 6 `nt-overcall-stayman-doubled`,
# SEED_BASE=1797527307263463439, 819200 bd/arm/vul).  on - off, IMPs/board
# +- 95%.  Isolation gate passed 8/8, 0 foreign.
#   pair    cell  fired  plain DD          PD                verdicts
#   ladder  none  132    +0.0009 +-0.0002  +0.0008 +-0.0002  win / win
#   ladder  ns    139    +0.0012 +-0.0003  +0.0011 +-0.0003  win / win
#   ladder  ew    135    +0.0009 +-0.0002  +0.0007 +-0.0003  win / win
#   ladder  both  137    +0.0011 +-0.0003  +0.0010 +-0.0003  win / win
#   net     none  62     +0.0001 +-0.0001  +0.0001 +-0.0001  non-inferior / win
#   net     ns    69     +0.0002 +-0.0002  +0.0002 +-0.0002  win / win
#   net     ew    60     +0.0001 +-0.0001  +0.0001 +-0.0002  non-inferior / non-inferior
#   net     both  65     +0.0002 +-0.0002  +0.0002 +-0.0002  win / non-inferior
# The gain is `2♣` doubled no longer passed out (311 ladder boards, +2,877
# plain / +2,909 PD IMPs).  Neither feared loser lost.  The stopperless pass
# and its `XX` re-ask never fired: unpriced.
# VERDICT.  First branch: default-on was proposed to jdh8, who flipped it
# the same day.  Breakdown: docs/ml-opt-out/doubled-artificial-bid.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-nt-overcall-stayman-doubled.sh RESULTS_DIR}
BOARDS=${BOARDS:-819200}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
BUILD_EXTRA='--example probe-divergence'
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== nt-overcall-stayman-doubled A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm ladder-off "$vul" --our-floor american-instinct --no-ns-nt-overcall-stayman-doubled
    arm ladder-on "$vul" --our-floor american-instinct
    gatepair ladder-on ladder-off "$vul" theirs
    diffpair ladder-on ladder-off "$vul"
    arm net-off "$vul" --no-ns-nt-overcall-stayman-doubled
    arm net-on "$vul"
    gatepair net-on net-off "$vul" theirs
    diffpair net-on net-off "$vul"
done
log "=== nt-overcall-stayman-doubled A/B done"
