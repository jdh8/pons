#!/bin/sh
# ab-one-nt-runout-rails.sh — the doubled-1NT runout nodes railed to the
# ladder (`decision.instinct.one_nt_runout_rails`) against the shipped net
# floor, vs BBA, four cells, plain DD + perfect defense from one solve.  Arms
# are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh one-nt-runout-rails \
#       scripts/ab-one-nt-runout-rails.sh ab-results/one-nt-runout-rails
#
# Why.  The responder runout (`one_nt_runout`: five-plus-card escape, business
# XX from `runout_xx_min` = 7 HCP, opener's pass, the universal balancing
# escape and SOS XX) lives in the ladder.  Under the net floor only opener's
# turn over a 2♦/2♥ escape is a `forced` rail, so the net answers `1NT (X) ?`
# and it sits:
#   - self-play census (`ab-one-nt-runout --coverage --filter-1nt -c 40000
#     --seed 7`): the net redoubles 1 of 55 balanced 7-9 counts;
#   - §4e S2 of docs/ai-bidder/logit-calibration.md (self-play, 5,391
#     decisions at `1NT (X)`): Pass on 5,176; always redoubling instead gains
#     +1.46 ± 0.15 plain / +2.06 ± 0.17 PD IMPs per pass.  Most of that is an
#     exploit of our own defense, which never sits for `(1NT) X (XX)`
#     (`defense.xx_dont_runout`), so it is a lead, not an estimate;
#   - the BBA anchor at bc64fc7a (docs/ml-opt-out.md §5): net minus ladder
#     with our doubled 1NT as first divergence sums to −0.0014 IMPs/board over
#     seats one to three, the one lane where the ladder beats the net.
# The rail is the same exact-auction delegation as `xx_runout_rails`
# (docs/floor-rail-campaign.md, owner exception 2026-10-19), on our side.
#
# Arms, per cell, identical deals (`--filter-1nt --wide-1nt`), all on
# `american()`:
#   base    … (the default: the net answers)
#   rails   … --ns-one-nt-runout-rails
#   noxx    … --ns-one-nt-runout-rails --ns-runout-xx-min 38
# `rails − base` is the verdict; `rails − noxx` is the business redouble's
# own worth (Pass versus XX on 7+ HCP), `noxx − base` the escapes' and the
# universal layer's.
#
# PRE-REGISTERED (2026-12-07, before any number is read).  δ = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md; the
# rail adds a business redouble, so PD is the double-blind column).
#   - `rails − base` plain win or non-inferior (lower bound above −δ) with a
#     PD win, in all four cells → propose default-on to jdh8 (the flip owes
#     `scripts/smoke-identity.sh` and is his).
#   - plain loss in any cell → stays off; trace the worst divergent boards by
#     first divergent call before calling it dead, and read `rails − noxx`
#     and `noxx − base` to see which half lost.
#   - anything else is reported, not applied.
# Read first: fired per cell, and that every divergent board parts at one of
# the railed nodes (our 1NT, their double, our side's next call).  Break
# `rails − base` down by the first divergent call (XX / escape / pass) and XX
# by responder HCP (7, 8, 9, 10+).  The ladder arm (`american_instinct()`)
# does not move: the rail is inert under the instinct floor.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-one-nt-runout-rails.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== one-nt-runout-rails A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --filter-1nt --wide-1nt
    arm rails "$vul" --filter-1nt --wide-1nt --ns-one-nt-runout-rails
    arm noxx "$vul" --filter-1nt --wide-1nt --ns-one-nt-runout-rails --ns-runout-xx-min 38
    DENSITY=$(density_of "$R/base-$vul")
    diffpair rails base "$vul"
    diffpair rails noxx "$vul"
    diffpair noxx base "$vul"
done
log "=== one-nt-runout-rails A/B done"
