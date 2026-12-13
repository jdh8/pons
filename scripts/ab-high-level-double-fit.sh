#!/bin/sh
# ab-high-level-double-fit.sh — with the high-level penalty double's count,
# bid our fit over their major game on fewer trumps
# (`decision.instinct.high_level_double_fit`) on the ladder arm, vs BBA,
# four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh high-level-double-fit \
#       scripts/ab-high-level-double-fit.sh ab-results/high-level-double-fit
#
#   base  … --our-floor american-instinct     (the plain count, then the double)
#   h8    … --ns-high-level-double-fit 8      (eight at the four level, nine at five)
#   h7    … --ns-high-level-double-fit 7
#   h6    … --ns-high-level-double-fit 6
#
# Why.  The fifth worklist (docs/ml-opt-out/worklists.md, anchor a8225c79)
# names new net-bid against ladder-double pairs.  In its `diff.floor`
# (819,200 boards, none + both), where the ladder makes the high-level
# double of their live four- or five-level suit bid and the net does
# something else: the net bids a suit on 960 boards, +3,792 plain / +2,295
# PD IMPs, and passes on 1,201, +523 / +203.  Over their `4H` / `4S` the
# bids are 641 boards, +2,799 / +1,815; over four of a minor 218, +774 /
# +370; over the five level 100, +206 / +97.  It is positive on both
# scorers whatever the bidder holds in their suit (void 188, +971 / +774;
# singleton 399, +1,149 / +485; doubleton 249, +1,104 / +721; three 105,
# +458 / +273) and whoever named ours (partner 180, +1,022 / +721; the
# bidder 286, +986 / +611; both 290, +752 / +217; nobody 204, +1,032 /
# +746).  The trace sees only the boards where the net chose to bid, and
# cannot count the ladder's known trumps, so it sizes the lane and is no
# verdict.  The `game-level-fit-shortness` A/B already showed the fit bid
# beating the double (878 boards, +3,222 / +1,789), on a singleton or void.
#
# The knob keeps `game_level_fit`'s scope (their live undoubled `4H` or
# `4S`, the cheapest four- or five-level bid of a suit they have not bid)
# and lowers its trump count only for a hand that holds the double's count.
# The fit bid already outranks the double, so no weight moves.
#
# No prediction: the trace's 641 boards are the net's choices on unknown
# trump counts.  An eight-card fit is the conventional floor; h7 and h6
# also take a long suit of our own facing no shown support.
#
# PRE-REGISTERED (2026-12-13, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md);
# against BBA a PD loss is recorded and is no veto.  Each arm is read
# against base, and each step against the narrower arm (`h7 - h8`,
# `h6 - h7`).
#   - An arm that wins plain in all four cells is proposed to jdh8 as the
#     default; of several, the widest whose step over the narrower one is
#     not a plain loss in any cell.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior without a 4/4 win -> the knob stays `None`,
#     recorded as flat.
#   - A plain loss in any cell -> stays `None`; trace the worst boards
#     first (a seven-card fit doubled at the five level, a penalty we gave
#     up that was the only plus score).
# Read first: fired per cell, and that every divergent board parts at the
# arm's four- or five-level suit bid over their live undoubled `4H` or
# `4S` where the other arm doubles.  Break down by cell, by our level
# (four / five), by their suit, by the bidder's length in our suit and in
# theirs, by who named our suit (bidder, partner, both, nobody), and by who
# bought the contract.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-high-level-double-fit.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== high-level-double-fit A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm h8 "$vul" --our-floor american-instinct --ns-high-level-double-fit 8
    arm h7 "$vul" --our-floor american-instinct --ns-high-level-double-fit 7
    arm h6 "$vul" --our-floor american-instinct --ns-high-level-double-fit 6
    diffpair h8 base "$vul"
    diffpair h7 base "$vul"
    diffpair h6 base "$vul"
    diffpair h7 h8 "$vul"
    diffpair h6 h7 "$vul"
done
log "=== high-level-double-fit A/B done"
