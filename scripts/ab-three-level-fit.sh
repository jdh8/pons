#!/bin/sh
# ab-three-level-fit.sh — the known fit bids three over their live suit bid
# (`decision.instinct.three_level_fit`) on the ladder arm, vs BBA, four
# cells, plain DD + perfect defense from one solve.  Arms are sequential and
# share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh three-level-fit \
#       scripts/ab-three-level-fit.sh ab-results/three-level-fit
#
#   base    … (the default: the three-level raise asks ten points)
#   t10     … --ns-three-level-fit 10
#   t9      … --ns-three-level-fit 9    (the Law)
#   t8      … --ns-three-level-fit 8
#
# Why.  docs/ml-opt-out.md §5, "The three-level fit".  At the BBA anchor
# a8db8257 (net minus ladder, 409,600 boards, none + both) the net bids
# three of a suit our side has named over their live undoubled bid where
# the ladder passes on 7,418 boards, +9,792 plain / +1,324 PD IMPs for the
# net (+0.024 / +0.003 per board), the largest named-suit slice of the "net
# acts, ladder passes" move.  By true combined trumps: 7 or fewer 283
# boards -0.19 plain a board, 8 2,854 / +1.00 (PD -1,416), 9 3,066 / +1.54
# (PD +1,832), 10 1,074 / +1.67, 11 or more 141 / +3.48.  The bidder holds
# under 12 HCP on 5,631 of them: the ladder's three-level raise asks ten
# points and its `reraise_fit` gate nine trumps, so a weak hand with the
# trumps passes.
#
# `Some(n)` bids three of a suit they have not bid when their live undoubled
# bid is a suit bid, three is the cheapest level of ours, and our length
# plus partner's shown minimum reaches `n`, whatever the points.  A ladder
# rule the net arm never runs (docs/ml-opt-out.md §4, first row).
#
# The trace sees only boards the net chose and true trumps, which the bidder
# cannot see; the rule counts shown trumps and also bids where the net
# passes, so no prediction is made.  The arms nest: read each against base,
# and `t9 - t10`, `t8 - t9` for the marginal trump.
#
# PRE-REGISTERED (2026-12-08, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
#   - The widest arm that wins plain in all four cells, and is not beaten on
#     plain by a narrower arm in any cell beyond delta, is proposed to jdh8
#     as the default.  A PD loss against BBA is recorded, not a veto.  The
#     flip is his and owes `scripts/smoke-identity.sh`.
#   - No arm wins plain 4/4 -> stays off; trace the worst boards by class
#     before calling it dead.
# DD caveat (docs/measurement.md): a three-level raise on trumps alone is
# part obstruction, which double dummy cannot see, so a wash here is not a
# refutation.
# Read first: fired per cell, and that every divergent board parts at our
# three-level suit bid where base passes over their live undoubled suit bid.
# Break down by who named the suit (bidder, partner, both, nobody), by seat
# (direct, pass-out), by their bid, by the bidder's HCP, by our
# vulnerability, and by whether we or they bought the contract.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-three-level-fit.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== three-level-fit A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm t10 "$vul" --our-floor american-instinct --ns-three-level-fit 10
    arm t9 "$vul" --our-floor american-instinct --ns-three-level-fit 9
    arm t8 "$vul" --our-floor american-instinct --ns-three-level-fit 8
    diffpair t10 base "$vul"
    diffpair t9 base "$vul"
    diffpair t8 base "$vul"
    diffpair t9 t10 "$vul"
    diffpair t8 t9 "$vul"
done
log "=== three-level-fit A/B done"
