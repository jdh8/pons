#!/bin/sh
# ab-high-level-double-fit-length.sh — keep the fit bid on the high-level
# double's count (`decision.instinct.high_level_double_fit`, default 8) to
# a hand short in their suit
# (`decision.instinct.high_level_double_fit_their_length`) on the ladder
# arm, vs BBA, four cells, plain DD + perfect defense from one solve.  Arms
# are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh high-level-double-fit-length \
#       scripts/ab-high-level-double-fit-length.sh \
#       ab-results/high-level-double-fit-length
#
#   base  …                                            (no gate, the default)
#   t3    … --ns-high-level-double-fit-their-length 3  (four or more double)
#   t2    … --ns-high-level-double-fit-their-length 2  (three or more double)
#
# Why.  A post hoc lead from `scripts/ab-high-level-double-fit.sh` (`h8`
# minus `base`, 6,954 boards where h8 bids our suit over their live `4H` /
# `4S` and base doubles), by the bidder's length in their suit, plain / PD
# IMPs: void 421 +1721 / +1040, singleton 1822 +5240 / +2162, doubleton
# 2749 +4554 / -882, three 1490 +423 / -2108, four or more 472 -1464 /
# -2068.  Length in their major is defence and is wasted in our contract.
# The gate returns the longer holdings to the plain trump count
# (`game_level_fit`), where they double as before the flip.
#
# Prediction, optimistic because the same boards chose the gate: over four
# cells of 819,200, t3 about +1,464 plain / +2,068 PD IMPs on about 470
# boards (+0.0004 / +0.0006 a board), t2 about +1,041 / +4,176 on about
# 1,960 (+0.0003 / +0.0013).  Neither is likely to win plain in every cell
# at this size; the PD is where the gate should show, and `h8`'s recorded PD
# loss was at ew (-0.0023).
#
# PRE-REGISTERED (2026-12-14, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md);
# against BBA a PD loss is recorded and is no veto.  Each arm is read
# against base, and the step `t2 - t3`.
#   - An arm that wins plain in all four cells is proposed to jdh8 as the
#     default; if both do, t2 unless the step is a plain loss in any cell.
#     The flip is his and owes `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior in all four cells without a 4/4 win -> the knob
#     stays `None`, recorded as flat on plain; if the arm also wins PD at ew
#     and loses PD nowhere, that is reported to jdh8 as an option (it would
#     retire the flip's recorded PD trade-off), his call.
#   - A plain loss in any cell -> stays `None`; trace the worst boards
#     first (BBA would have bid on to five of their major doubled).
# Read first: fired per cell, and that every divergent board parts at
# base's four- or five-level suit bid over their live undoubled `4H` or
# `4S` where the arm doubles, with more than the arm's cards in their suit.
# Break down by cell, by our level (four / five), by their suit, by the
# bidder's length in theirs and in ours, and by who bought the contract.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-high-level-double-fit-length.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== high-level-double-fit-length A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm t3 "$vul" --our-floor american-instinct --ns-high-level-double-fit-their-length 3
    arm t2 "$vul" --our-floor american-instinct --ns-high-level-double-fit-their-length 2
    diffpair t3 base "$vul"
    diffpair t2 base "$vul"
    diffpair t2 t3 "$vul"
done
log "=== high-level-double-fit-length A/B done"
