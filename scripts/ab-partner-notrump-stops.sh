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
#   base    … --ns-no-partner-notrump-stops  (our own hand must stop every
#             suit they bid)
#   trust   … (the default since 2026-12-10)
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
#     his and owes `scripts/smoke-identity.sh … default`.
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
# MEASURED 2026-12-09 at a35c2ba5 (pueue 31, SEED_BASE=1796757990343650051,
# 1638400 bd/arm/vul): trust WINS plain 4/4 and PD 4/4.  First branch: trust
# is proposed to jdh8 as the default; the flip owes
# `smoke-identity.sh … default` as a real gate (the ladder floors american()
# in some seats; a moved identity owes an american() pair first).
# IMPs/board, 95% CI, plain / PD:
#   trust-base  none  +0.0060 +-0.0004 / +0.0053 +-0.0004   2869 fired
#               ns    +0.0111 +-0.0006 / +0.0094 +-0.0007   3308 fired
#               ew    +0.0058 +-0.0004 / +0.0054 +-0.0004   2821 fired
#               both  +0.0111 +-0.0006 / +0.0094 +-0.0007   3340 fired
# Read first holds on all 12338 boards (our 3NT over partner's live 1NT or
# 2NT after RHO's pass, base passes): +55785 plain / +48271 PD IMPs.
# Pooled, boards / plain per board / PD per board:
#   partner's 2NT            8875  +4.90  +4.37
#   partner's 1NT            3463  +3.56  +2.74
#   we opened                8198  +4.52  +3.92
#   they opened              4140  +4.52  +3.89
#   not vulnerable           5690  +3.42  +3.08
#   vulnerable               6648  +5.47  +4.63
#   our HCP <8 / 8-9          221 +2.61 +1.53 / 1912 +4.09 +3.31
#     10-11 / 12-13          1965 +5.14 +4.49 / 2824 +3.94 +3.23
#     14-15 / 16-17          2491 +5.11 +4.68 / 1600 +4.11 +3.53
#     18-19 / 20+            1124 +4.97 +4.56 /  201 +6.31 +6.08
#   2NT, true combined 22-23  416  +2.03  +0.71
#        24-25               3648  +3.44  +2.64
#        26-27               3487  +5.86  +5.55
#        28+                 1321  +7.27  +7.19
#   1NT, true combined <22      6  -6.33 -10.33
#        22-23                467  -0.98  -2.92
#        24-25               1317  +2.35  +1.33
#        26-27               1252  +5.47  +5.08
#        28+                  421  +6.88  +6.66
#   partner stops their suits 12244 +4.54 +3.94
#   partner does not            94  +2.15  +0.89
# Partner's shown floor was not recomputed; true HCP stands in.  The only
# negative class is the 1NT raise under 24 true combined (473 boards, -496
# plain / -1424 PD in all): a lead for a true-count check, not queued.
#
# FLIPPED 2026-12-10 (jdh8's decision of 2026-12-09; identity pueue 43
# IDENTICAL): the default is on.  The arms above are spelled out so a rerun
# still measures the knob: base = --ns-no-partner-notrump-stops.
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
    arm base "$vul" --our-floor american-instinct --ns-no-partner-notrump-stops
    arm trust "$vul" --our-floor american-instinct
    diffpair trust base "$vul"
done
log "=== partner-notrump-stops A/B done"
