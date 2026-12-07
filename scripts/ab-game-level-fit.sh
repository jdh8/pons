#!/bin/sh
# ab-game-level-fit.sh — the known fit bids over their four-level or higher
# suit bid (`decision.instinct.game_level_fit`) on the ladder arm, vs BBA,
# four cells, plain DD + perfect defense from one solve.  Arms are sequential
# and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh game-level-fit \
#       scripts/ab-game-level-fit.sh ab-results/game-level-fit
#
#   base    … (the default: the ladder passes)
#   f10     … --ns-game-level-fit 10   (the Law: 10 trumps for four, 11 for five)
#   f9      … --ns-game-level-fit 9
#   f8      … --ns-game-level-fit 8
#
# Why.  Worklist item 3 of docs/ml-opt-out.md §5, the ladder's passes.  At
# the BBA anchor 9285a501 (net minus ladder, 409,600 boards, none + both) the
# net bids four or five of a suit over their undoubled four- or five-level
# suit bid where the ladder passes on 3,469 boards: +13,904 plain / +8,274
# PD IMPs for the net (+0.034 / +0.020 per board), the sharpest slice of the
# "net acts, ladder passes" move and positive on PD too.  By true combined
# trumps: 8 +4.13 plain per board, 9 +4.43, 10 +4.20, 11+ +3.63, 7 or fewer
# -0.80.  The ladder has no rule there: its raise ladder stops at a
# 13-point four-level raise.
#
# `Some(n)` bids the cheapest four-level bid of a suit they have not bid on
# `n` known trumps (our length plus partner's shown minimum), the cheapest
# five-level bid on `n + 1`.  A ladder rule the net arm never runs
# (docs/ml-opt-out.md §4, first row).
#
# The trace sees only boards the net chose; the rule also bids where the net
# passes, so no prediction is made.  The arms nest by known fit, which the
# dumps do not record: read each arm against base, and `f9 - f10`,
# `f8 - f9` for the marginal trump.
#
# PRE-REGISTERED (2026-12-08, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
#   - The widest arm that wins plain in all four cells, and is not beaten on
#     plain by a narrower arm in any cell beyond delta, is proposed to jdh8
#     as the default.  A PD loss against BBA is recorded, not a veto.  The
#     flip is his and owes `scripts/smoke-identity.sh`.
#   - No arm wins plain 4/4 -> stays off; trace the worst boards by class
#     before calling it dead.
# Read first: fired per cell, and that every divergent board parts at our
# four- or five-level suit bid where base passes over their live undoubled
# four-level or higher suit bid.  Break down by level (four / five), by who
# named the suit (bidder, partner, both), by their bid, by our
# vulnerability, and by whether we or they bought the contract.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-game-level-fit.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== game-level-fit A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm f10 "$vul" --our-floor american-instinct --ns-game-level-fit 10
    arm f9 "$vul" --our-floor american-instinct --ns-game-level-fit 9
    arm f8 "$vul" --our-floor american-instinct --ns-game-level-fit 8
    diffpair f10 base "$vul"
    diffpair f9 base "$vul"
    diffpair f8 base "$vul"
    diffpair f9 f10 "$vul"
    diffpair f8 f9 "$vul"
done
log "=== game-level-fit A/B done"
