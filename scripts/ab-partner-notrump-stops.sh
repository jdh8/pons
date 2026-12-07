#!/bin/sh
# ab-partner-notrump-stops.sh — the `3NT` raise of partner's live natural
# notrump trusts him for the stoppers
# (`decision.instinct.partner_notrump_stops`) on the ladder arm, vs BBA,
# four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh partner-notrump-stops \
#       scripts/ab-partner-notrump-stops.sh ab-results/partner-notrump-stops
#
#   base    … (the default: our own hand must stop every suit they bid)
#   trust   … --ns-partner-notrump-stops
#
# Why.  docs/ml-opt-out.md §5, "Partner's notrump stops their suit".  At the
# BBA anchor a8db8257 (net minus ladder, 409,600 boards, none + both) the
# net raises partner's live undoubled `1NT` or `2NT` to `3NT` where the
# ladder passes on 620 boards, +2,751 plain / +2,377 PD IMPs for the net
# (`2NT` 455 / +2,175 / +1,933, `1NT` 165 / +576 / +444).  On 567 of the
# 620 the passing hand holds no stopper in a suit they bid: +2,784 plain /
# +2,489 PD, +4.9 plain a board; the 53 where it does hold one are -33
# plain.  By true combined HCP over partner's `2NT`: 22-23 22 boards +1.55
# a board, 24-25 186 / +3.39, 26-27 172 / +5.64, 28 and up 75 / +7.20.
# Largest auctions: `(2♥) 2NT -` 46 boards +247 plain, `(2♠) 2NT -` 34
# / +192, `1♣ (1♥) 2♦ - 2NT -` 24 / +180, `1♦ (2♥) 2NT -` 20 / +110.
# The ladder's `3NT` game bid asks our points plus partner's shown floor to
# reach 25 and our own hand to stop their suits, though partner has just
# bid notrump over them.
#
# `trust` counts their suits as stopped when partner's `1NT` or `2NT` is the
# live bid, RHO has passed and the reading shows partner no five-card suit;
# the count is unchanged.  A ladder rule the net arm never runs
# (docs/ml-opt-out.md §4, first row).  It fires on about one board in 700,
# hence twice the usual boards.
#
# PRE-REGISTERED (2026-12-08, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
#   - `trust` wins plain in all four cells -> proposed to jdh8 as the
#     default.  A PD loss against BBA is recorded, not a veto.  The flip is
#     his and owes `scripts/smoke-identity.sh`.
#   - Plain non-inferior 4/4 without a win 4/4 -> stays off, a recorded
#     wash.
#   - A plain loss in any cell -> stays off; trace the worst boards by class
#     before calling it dead (the first suspect is the shown floor of a
#     floor-made notrump).
# Read first: fired per cell, and that every divergent board parts at our
# `3NT` over partner's live `1NT` or `2NT` where base passes.  Break down by
# partner's bid (`1NT`, `2NT`), by who opened, by partner's shown floor
# against his true HCP, by our HCP, by whether partner in fact held the
# stopper, and by our vulnerability.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-partner-notrump-stops.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== partner-notrump-stops A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm trust "$vul" --our-floor american-instinct --ns-partner-notrump-stops
    diffpair trust base "$vul"
done
log "=== partner-notrump-stops A/B done"
