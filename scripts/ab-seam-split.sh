#!/bin/sh
# ab-seam-split.sh — the seam split and the doubler's rebids
# (`defense.defensive_seam_split`, default off), on BOTH arms, vs BBA, four
# cells, plain DD + perfect defense from one solve.  Arms are sequential and
# share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh seam-split \
#       scripts/ab-seam-split.sh ab-results/seam-split
#
#   lbase … --our-floor american-instinct           (the ladder as shipped)
#   lseam … + --ns-defensive-seam-split
#   abase … american() as shipped                   (the net floor)
#   aseam … --ns-defensive-seam-split
#
# Why.  Lane 1 of docs/defensive-system.md.  After `(1x) X - {minimum
# advance} -` the ladder's doubler passes a 15-count with four-card support
# and a balanced 20-count (census rows B3 to B5, 2026-12-30); the net bids
# them, and at anchor 4f8f485a the net's worth over the ladder after our
# direct double of a one-bid is +3,740 plain / +4,576 PD IMPs on 3,709 of
# 409,600 boards.  The knob's `doubler-rebid` package authors those rebids
# (`1NT` 19-21, a new suit from 15, the raise on four cards from 15, the cue
# from 17) and moves the two-level 17-count from the overcall into the
# double.  It was a wash on `american()` on 2026-08-13 (plain +0.0011 ±0.0014
# none, ±0.0018 both, 204,800 boards; docs/takeout-double-layers.md), which
# is what a net that already bids this way predicts.  It has never run on
# the ladder.
#
# Completed 2026-12-30, before this run: with the knob on, the ladder's
# advancer passed the doubler's cue (`(1♣) X - 1♠ - 2♣ -` passed out in their
# suit), and the ladder's doubler sat for their double of it.  Advancer's
# answer is now part of the package, with and without their double: the
# cheapest rebid of its suit is negative, a jump shows five cards and 6 HCP
# (5 after a two-level advance; no jump to four of a minor).  The August
# numbers are therefore not this package's.
#
# Prediction: the ladder pair plain-positive in every cell; `american()` a
# wash, as in August.  Fired about 0.3% of boards on `american()` in August.
#
# PRE-REGISTERED (2026-12-30, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  Plain DD is the verdict,
# PD the guard (docs/measurement.md); against BBA a PD loss is recorded and
# is no veto.  A book package both arms run, so docs/ml-opt-out.md §4 row 2:
# the ladder pair is the campaign verdict, the `american()` pair decides the
# default.  seam - base, per arm:
#   - Ladder plain win 4/4 and `american()` plain non-inferior 4/4 -> `true`
#     is proposed to jdh8.
#   - Ladder plain win 4/4 and `american()` a plain loss in any cell -> the
#     knob stays off, with a row in the flip ledger (ml-opt-out.md §6).
#   - Anything else -> the knob stays off.  Before the lane closes, trace
#     the worst boards by rung (item 10 of the checklist): the seam itself,
#     each of the doubler's five rungs, advancer's answer to the cue.
# A flip is jdh8's.
# Read first: fired per cell and arm.  Class every divergent board at its
# first divergent call: the direct seat (the two-level overcall that became
# a double), the doubler's rebid by rung (`1NT`, new suit, raise, cue, pass),
# advancer's answer to the cue, or elsewhere.  Count the boards where the
# cue, or its answer, is passed out, and where the knob arm plays their suit:
# both should be zero.  Break the raise down by the doubler's HCP (15-16,
# 17-18, 19+), since the package has no jump raise.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-seam-split.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)
SEAM=--ns-defensive-seam-split

log "=== seam-split A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm lbase "$vul" --our-floor american-instinct
    arm lseam "$vul" --our-floor american-instinct $SEAM
    diffpair lseam lbase "$vul"
    arm abase "$vul"
    arm aseam "$vul" $SEAM
    diffpair aseam abase "$vul"
done
log "=== seam-split A/B done"
