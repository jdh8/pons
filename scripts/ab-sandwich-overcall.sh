#!/bin/sh
# ab-sandwich-overcall.sh — an HCP floor for the vulnerable five-card
# two-level overcall over RHO's one-level response
# (`decision.instinct.sandwich_overcall_five_vulnerable`, default off), on
# the ladder arm, vs BBA, the two cells where we are vulnerable, plain DD +
# perfect defense from one solve.  Arms are sequential and share one
# persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh sandwich-overcall \
#       scripts/ab-sandwich-overcall.sh ab-results/sandwich-overcall
#
#   base  … (the knob off, the default)
#   v14   … --ns-sandwich-overcall-five-vulnerable 14
#   v12   … --ns-sandwich-overcall-five-vulnerable 12
#
# Why.  `(1♦) - (1♥) 2♣` on `K94.Q7.J82.AQ954`, vulnerable.  The overcall
# rule bids any five-card suit on 10 points, whatever the seat, and here
# both opponents have bid and partner has passed.  At the anchor `34b72969`
# (`ab-results/anchor/2026-12-20-c8cfeb83`, 204,800 boards a cell) the
# ladder makes a two-level overcall in this seat where the net passes on
# 3,773 boards, +844 plain / +6,372 PD IMPs for the net.  The plain loss is
# the vulnerable cell: both 2,080 boards, +1,370 / +4,590 (five cards 1,763,
# +1,148 / +3,982; six 317, +222 / +608); none 1,693, -526 / +1,782.  At
# both on five cards, by HCP: 9 or fewer 305, -47 / +405; 10: 653, +506 /
# +1,573; 11: 490, +349 / +1,018; 12: 147, +110 / +434; 13: 119, +170 /
# +382; 14 or more 49, +60 / +170.  Of the ladder's vulnerable five-card
# overcalls in this seat the net makes the same bid on 3 of 3,317 on 10 HCP
# or fewer, 188 of 2,690 on 11-13 and 463 of 693 on 14 or more; on six
# cards 287 of 1,194, 658 of 916 and 206 of 212.
#
# Cells.  The floor binds only while we are vulnerable, so none and ew do
# not move and are not run.
#
# Prediction (an upper bound: it takes the ladder's pass to play as the
# net's does).  v14 fires on about 0.84% of boards (about 6,900 a cell),
# +0.0053 plain / +0.0186 PD at both; v12 on about 0.71%, +0.0039 /
# +0.0146.  The plain half-width at this density is about 0.0008.
#
# PRE-REGISTERED (2026-12-21, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - v14 wins plain in both cells -> `Some(14)` is proposed to jdh8,
#     unless the step `v12 - v14` (the 12 and 13 HCP hands bid) also wins
#     plain in both cells, then `Some(12)`.
#   - v14 does not win plain 2/2 and v12 does -> `Some(12)` is proposed.
#   - Neither wins plain 2/2 -> the knob stays `None`, a recorded opt-in; a
#     plain loss in either cell owes a trace of the worst boards by class
#     first.
#   - A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts where
# base bids two of a five-card suit and the arm does not (report what the
# arm calls; check `on_call != '-'`: a double, `1NT` or a one-level bid in
# another suit may outrank the pass), in fourth seat after `(1x) - (1y)`
# with our side silent, vulnerable, under the arm's HCP.  Break down by
# cell, by RHO's response (a suit or `1NT`), by HCP, by the suit bid, by
# partner's action over base's overcall (pass / raise / new suit) and by how
# base's auction ended (ours undoubled / doubled, theirs lower, the same or
# higher than the arm's).
#
# MEASURED 2026-12-21 at 9f216768 (the queue snapshot holding 3dc696fd's
# change; pueue 25 `sandwich-overcall`, SEED_BASE=1797848354241449354,
# 819200 bd/arm/vul).  IMPs/board +- 95%:
#   pair        cell  fired  plain DD          PD                verdicts
#   v14 - base  ns    6793   +0.0029 +-0.0011  +0.0120 +-0.0014  win / win
#   v14 - base  both  6844   +0.0040 +-0.0013  +0.0137 +-0.0017  win / win
#   v12 - base  ns    5404   +0.0026 +-0.0010  +0.0108 +-0.0013  win / win
#   v12 - base  both  5442   +0.0033 +-0.0012  +0.0119 +-0.0015  win / win
#   v12 - v14   ns    1389   -0.0003 +-0.0005  -0.0013 +-0.0006  non-inferior / loss
#   v12 - v14   both  1402   -0.0006 +-0.0006  -0.0018 +-0.0008  loss / loss
# Read first held on all 13,637 divergent boards of v14 - base, except that
# v14 doubles on 263 and bids another two-level suit on 80 where base
# overcalls.  v14 plain 2/2 and no step win meet the rule: Some(14) is
# proposed to jdh8.  Breakdowns: docs/ml-opt-out/fourth-seat-overcalls.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-sandwich-overcall.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-ns both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== sandwich-overcall A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm v14 "$vul" --our-floor american-instinct \
        --ns-sandwich-overcall-five-vulnerable 14
    arm v12 "$vul" --our-floor american-instinct \
        --ns-sandwich-overcall-five-vulnerable 12
    diffpair v14 base "$vul"
    diffpair v12 base "$vul"
    diffpair v12 v14 "$vul"
done
log "=== sandwich-overcall A/B done"
