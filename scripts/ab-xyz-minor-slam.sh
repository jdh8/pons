#!/bin/sh
# ab-xyz-minor-slam.sh — responder's `6m` on a known fit in opener's minor
# after XYZ's `2♦` game force (`rebid.xyz_minor_slam`, default on since
# 2026-12-18), vs BBA,
# on both arms of the system, cells none and both, plain DD + perfect
# defense from one solve.  Arms are sequential and share one fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh xyz-minor-slam \
#       scripts/ab-xyz-minor-slam.sh ab-results/xyz-minor-slam
#
#   off / on                 american() with --no-ns-xyz-minor-slam / the default
#   ladder-off / ladder-on   the same pair under --our-floor american-instinct
# (As measured the knob was off and the on arms passed `--ns-xyz-minor-slam`;
# the arms are the same systems.)
#
# What is being tested.  Off, the placement is the instinct floor's, which
# has no call for a fit in opener's minor: 16-20 points bid `3NT`, or `6NT`
# at the top.  On, four cards in m and 18-20 points, or five and 16-20, with
# two keycards, bid `6m` at
#   A  1m - 1M - 1NT - 2♦ - 2NT
#   B  1♦ - 1M - 1NT - 2♦ - 2M   (exactly four in M)
#   C  1m - 1♥ - 1♠ - 2♦ - 2NT   (at most three spades)
#
# Prediction.  Re-pricing seven anchor seeds (409,600 boards each, both
# tables): mean +575 plain IMPs a seed, positive on every seed, PD about the
# same (A +319, B +124, C +131).  Here: about 0.015% of boards fire, +0.0006
# (none) / +0.0008 (both) IMPs/board, 95% half-width about 0.0003.  The
# rungs were chosen on those seeds, so this run is their first honest test.
#
# PRE-REGISTERED (2026-12-17, before any number is read; jdh8 may replace it
# before the read).  delta = 0.002 IMPs/board; plain DD is the verdict, PD
# the guard (docs/measurement.md).  Nothing here ships automatically.
#   - A plain win for `on` in both cells on american(), and the ladder pair
#     at least plain non-inferior in both -> the flip is proposed to jdh8.
#     It is his, and owes `scripts/smoke-identity.sh`.
#   - Anything else -> the knob stays off, and the fired boards are split by
#     rung.  A carries over half the gain; B or C can be dropped alone.
# Read first: the isolation gate (0 foreign), fired per cell, and that every
# divergent board parts at one of the keys above with `6m` in the on arm.
#
# Read beside the verdict, not part of the rule: the single-dummy declarer
# (`ab-dump-sd --sd-declarer`, the sd.* files), because DD never misguesses
# and so flatters the arm bidding more slams.  It is the lower bound.
#
# MEASURED 2026-12-18 at b7637df0 (pueue 8 `xyz-minor-slam`,
# SEED_BASE=1797550925132991734, 819200 bd/arm/vul).  on - off, IMPs/board
# +- 95%.  Isolation gate passed 4/4, 0 foreign.  The ladder pair is the
# same boards and auctions as the american() pair (byte-identical diffs).
#   cell  fired  plain DD          PD                verdicts   SD declarer
#   none  131    +0.0005 +-0.0003  +0.0005 +-0.0003  win / win  +0.0002 +-0.0003
#   both  141    +0.0007 +-0.0003  +0.0007 +-0.0003  win / win  +0.0005 +-0.0003
# By rung, plain IMPs none / both: A +238 / +331 (66 / 69 boards), B -36 /
# -28 (23 / 27), C +227 / +271 (42 / 45).  B does not replicate its static
# share and sits inside its interval.  `6m` against `6NT` is flat; the gain
# is slams the off arm stopped in `3NT`.
# VERDICT.  First branch: a plain win in both cells on both arms; default-on
# was proposed to jdh8, who flipped it the same day, rung B kept.  Breakdown: docs/fourth-suit.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-xyz-minor-slam.sh RESULTS_DIR}
BOARDS=${BOARDS:-819200}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence --example ab-dump-sd'
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== xyz-minor-slam A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm off "$vul" --no-ns-xyz-minor-slam
    arm on "$vul"
    gatepair on off "$vul"
    diffpair on off "$vul"
    arm ladder-off "$vul" --our-floor american-instinct --no-ns-xyz-minor-slam
    arm ladder-on "$vul" --our-floor american-instinct
    gatepair ladder-on ladder-off "$vul"
    diffpair ladder-on ladder-off "$vul"
done
for vul in $VULS; do
    sddiff on off "$vul" --sd-declarer --off-no-ns-xyz-minor-slam
    sddiff ladder-on ladder-off "$vul" --sd-declarer --off-no-ns-xyz-minor-slam
done
log "=== xyz-minor-slam A/B done"
