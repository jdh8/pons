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
#     `scripts/smoke-identity.sh … default` and is his).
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
# MEASURED 2026-12-08 at 9a8926c4 (pueue 17, SEED_BASE=1796645823091385362,
# 819200 bd/arm/vul): plain WIN 4/4, PD LOSS 4/4.  Neither pre-registered
# branch holds, so it is reported, not applied: the knob stays off.
# IMPs/board, 95% CI, plain / PD:
#   rails-base  none  +0.0041 +-0.0006 / -0.0007 +-0.0007   1671 fired
#               ns    +0.0052 +-0.0008 / -0.0010 +-0.0008   1724 fired
#               ew    +0.0031 +-0.0006 / -0.0024 +-0.0008   1648 fired
#               both  +0.0039 +-0.0008 / -0.0026 +-0.0009   1687 fired
#   rails-noxx  none  +0.0035 +-0.0006 / -0.0015 +-0.0004    664 fired
#               ns    +0.0045 +-0.0007 / -0.0018 +-0.0005    670 fired
#               ew    +0.0030 +-0.0006 / -0.0025 +-0.0005    668 fired
#               both  +0.0041 +-0.0007 / -0.0027 +-0.0006    665 fired
#   noxx-base   none  +0.0006 +-0.0005 / +0.0008 +-0.0006   1480 fired
#               ns    +0.0007 +-0.0007 / +0.0009 +-0.0008   1541 fired
#               ew    +0.0000 +-0.0006 / +0.0001 +-0.0007   1503 fired
#               both  -0.0003 +-0.0007 / +0.0001 +-0.0008   1548 fired
# All 6730 rails-base divergent boards part at a railed node; 9 of them at
# the overcaller's next turn after our doubled 1NT overcall (-36 plain): the
# rail is overcall-aware, as the ladder's runout is.  By first divergent
# call, pooled, boards / plain per board / PD per board:
#   responder XX      1967  +4.25  -2.80   (7 HCP 987 +3.05 -2.97, 8 HCP 761
#                                           +4.80 -2.88, 9 HCP 219 +7.68 -1.79)
#   responder escape  4600  +1.02  -0.02   (PD +0.31 none, +0.25 ns, -0.28 ew,
#                                           -0.36 both)
#   opener next turn   163  +1.77  +0.96
# `noxx - base` understates the escapes: noxx also drops the net's own
# redouble (9+ HCP) on 140-167 boards per cell, -738 to -1222 plain / +390 to
# +728 PD IMPs per cell.  Without those boards it is +0.0016 / +0.0021 /
# +0.0009 / +0.0012 plain, +0.0003 / +0.0003 / -0.0007 / -0.0008 PD.
# Unmeasured: the escapes railed with the XX left where the net has it
# (`--ns-runout-xx-min 9` or 10).
#
# SD BRACKET 2026-12-09 (pueue 26, `scripts/ab-one-nt-runout-sd.sh`, blind
# lead, 16 worlds, these dumps): plain SD WIN 4/4, SD-PD non-inferior none /
# ns, LOSS ew / both.  rails-base, plain SD / SD-PD, auction-divergent fired:
#   none  +0.0045 +-0.0006 / -0.0001 +-0.0007   1920
#   ns    +0.0055 +-0.0008 / -0.0004 +-0.0008   1968
#   ew    +0.0040 +-0.0007 / -0.0013 +-0.0007   1877
#   both  +0.0047 +-0.0008 / -0.0015 +-0.0008   1919
# About half of the PD loss above was the double-dummy lead; the rest
# survives it where they are vulnerable.
#
# FLIPPED 2026-12-10 (jdh8): the rail is on by default.  The arms below are
# spelled out so a rerun still measures it: base = --ns-no-one-nt-runout-rails.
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
    arm base "$vul" --filter-1nt --wide-1nt --ns-no-one-nt-runout-rails
    arm rails "$vul" --filter-1nt --wide-1nt
    arm noxx "$vul" --filter-1nt --wide-1nt --ns-runout-xx-min 38
    DENSITY=$(density_of "$R/base-$vul")
    diffpair rails base "$vul"
    diffpair rails noxx "$vul"
    diffpair noxx base "$vul"
done
log "=== one-nt-runout-rails A/B done"
