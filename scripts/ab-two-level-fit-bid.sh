#!/bin/sh
# ab-two-level-fit-bid.sh — the advancer's raise of partner's one-level
# overcall to two on nine known trumps, whatever the points, once RHO bids
# at the two level and not once RHO doubles (`decision.instinct.two_level_fit`,
# default off), on the ladder arm, vs BBA, four cells, plain DD + perfect
# defense from one solve.  Arms are sequential and share one persistent
# fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh two-level-fit-bid \
#       scripts/ab-two-level-fit-bid.sh ab-results/two-level-fit-bid
#
#   base  … (the knob off, the default)
#   b9    … --ns-two-level-fit 9   (four cards opposite the overcall)
#
# Why.  `scripts/ab-two-level-fit.sh` (read 2026-12-17) measured the raise
# over RHO's bid and RHO's double as one rule: plain wins at none, ew and
# both, non-inferior at ns.  The gain is the bid: 1,462 boards, +1,763 plain
# / +1,474 PD IMPs, against 1,402, +336 / +18 over the double.  The double
# is now `two_level_fit_doubled`, off.  docs/ml-opt-out/two-level-fit.md.
#
# Prediction from that seed (95% half-widths there at 819,200 boards), plain
# / PD IMPs a board: none +0.0005 +-0.0003 / +0.0004, ns +0.0003 +-0.0003 /
# +0.0002, ew +0.0008 +-0.0004 / +0.0007, both +0.0005 +-0.0004 / +0.0004.
# The ns cell missed a win by a hair (+0.00032 +-0.00032), so this run deals
# twice the boards.  The class was chosen after that read: this seed is the
# test.
#
# PRE-REGISTERED (2026-12-17, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - b9 a plain win in all four cells, or plain non-inferior in all four
#     with a plain win in at least three and no PD loss in any -> proposed
#     to jdh8 as the default.  The flip is jdh8's and owes
#     `scripts/smoke-identity.sh … default`.
#   - Otherwise the knob stays `None` and the lane closes: no third seed.
#   - A plain loss in any cell owes a trace of the worst boards first.
# Read first: fired per cell, and that every divergent board parts where b9
# bids two of partner's one-level overcall suit and base passes, after RHO's
# two-level bid.  Break down by RHO (raise / new suit), by suit, by HCP, by
# the overcaller's next call and by the final contract (ours higher doubled
# was the losing one, 474 boards, -857 / -1,211 over both halves).
#
# MEASURED 2026-12-18 at d3f84346 (pueue 1 `two-level-fit-bid`,
# SEED_BASE=1797494239395957274, 1638400 bd/arm/vul).  IMPs/board +- 95%.
# Every divergent board is in the rule's shape (2,906, +1,346 plain / +321
# PD IMPs); no deal is shared with the first seed.
#   cell  fired  plain DD          PD                verdicts
#   b9 - base
#   none  723    +0.0003 +-0.0002  +0.0001 +-0.0002  win / non-inferior
#   ns    724    -0.0000 +-0.0002  -0.0002 +-0.0002  non-inferior / non-inferior
#   ew    735    +0.0005 +-0.0003  +0.0003 +-0.0003  win / win
#   both  724    +0.0001 +-0.0003  -0.0000 +-0.0003  non-inferior / non-inferior
# Not vulnerable 1,458 boards +1,174 / +726 IMPs, vulnerable 1,448 +172 /
# -405; ours higher doubled is the losing contract again (567, -1,704 /
# -1,947).
# VERDICT.  Two plain wins, the rule wants three: the knob stays `None` and
# the lane closes, no third seed.  Breakdown: docs/ml-opt-out/two-level-fit.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-two-level-fit-bid.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== two-level-fit-bid A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm b9 "$vul" --our-floor american-instinct --ns-two-level-fit 9
    diffpair b9 base "$vul"
done
log "=== two-level-fit-bid A/B done"
