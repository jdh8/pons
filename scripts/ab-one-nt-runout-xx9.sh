#!/bin/sh
# ab-one-nt-runout-xx9.sh — the doubled-1NT runout rail
# (`decision.instinct.one_nt_runout_rails`) with the business redouble left
# where the net has it (`runout_xx_min` 9), against the shipped net floor, vs
# BBA, four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh one-nt-runout-xx9 \
#       scripts/ab-one-nt-runout-xx9.sh ab-results/one-nt-runout-xx9
#
#   base    … (the default: the net answers)
#   xx9     … --ns-one-nt-runout-rails --ns-runout-xx-min 9
#
# Why.  scripts/ab-one-nt-runout-rails.sh (pueue 17, 2026-12-08) read the
# rail at the ladder's `runout_xx_min` 7 as a plain win 4/4 and a PD loss
# 4/4.  The PD loss was the business XX on 7-8 HCP (pooled 1,748 boards,
# +3.82 plain / -2.93 PD per board); the net already redoubles from 9 (241
# of its 615 redoubles that the `noxx` arm removed were 9 counts, 4 were 8).
# Its `noxx` arm could not isolate the escapes, because it also dropped the
# net's own redouble.  This arm rails the escapes and keeps the redouble at
# the net's range.
#
# Predicted, from pueue 17's boards less its 7-8 HCP redoubles, plain / PD
# IMPs/board: none +0.0021 / +0.0003, ns +0.0027 / +0.0004, ew +0.0015 /
# -0.0005, both +0.0018 / -0.0006, on about 1,200 fired boards per cell.
#
# PRE-REGISTERED (2026-12-08, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
#   - `xx9 - base` a plain win in all four cells with PD non-inferior (lower
#     bound above -delta) in all four -> propose default-on to jdh8.  The
#     flip is his, owes `scripts/smoke-identity.sh … default`, and needs a
#     ruling on where the 9 lives: `runout_xx_min` is a ladder knob
#     (default 7), so moving it also moves `american_instinct()`.
#   - a plain loss in any cell -> stays off; trace the worst boards first.
#   - anything else is reported, not applied.
# Read first: fired per cell, and that every divergent board parts at a
# railed node (after our 1NT opening or overcall, their double).  Break down
# by the first divergent call (XX / escape / pass) and XX by responder HCP;
# a 7-8 HCP redouble in the diff is a leak.
#
# MEASURED 2026-12-08 at fec42f86 (pueue 21, SEED_BASE=1796663385249522336,
# 819200 bd/arm/vul): plain WIN 4/4, PD non-inferior none / ns, PD LOSS ew /
# both.  Neither pre-registered branch holds, so it is reported, not applied.
# IMPs/board, 95% CI, plain / PD:
#   xx9-base  none  +0.0018 +-0.0005 / -0.0003 +-0.0006   1492 fired
#             ns    +0.0020 +-0.0006 / -0.0006 +-0.0008   1526 fired
#             ew    +0.0010 +-0.0005 / -0.0012 +-0.0007   1483 fired
#             both  +0.0012 +-0.0006 / -0.0011 +-0.0008   1504 fired
# Plain is 0.0003 to 0.0007 below the prediction, PD 0.0005 to 0.0010.  All 6005
# divergent boards part at a railed node (13 at the overcaller's next turn
# after our doubled 1NT overcall, +68 plain / +80 PD).  No 7-8 HCP redouble
# in the diff: no leak.  By first divergent call, pooled, boards / plain per
# board / PD per board:
#   responder XX       206  +8.77  -0.70   (all 9 HCP; the net passed 201)
#   responder escape  5564  +0.49  -0.48   (0-4 HCP 2672 +0.88 -0.55, 5-6 HCP
#                                           1963 +0.05 -0.80, 7-8 HCP 851
#                                           +0.09 -0.15, 9+ HCP 78 +2.69 +6.31;
#                                           PD IMPs by cell -306 / -443 /
#                                           -1045 / -889)
#   responder pass      40  -6.70  -1.78   (22 are 8 HCP where the net
#                                           redoubles: -272 plain / -58 PD)
#   opener next turn   195  +2.95  +0.98   (SOS XX 119 +4.68 +0.78)
# The PD loss is the escapes on 0-6 HCP, not a redouble.  Those read worse
# here than in pueue 17 with the same classifier (there 4497 boards, +0.93
# plain / -0.19 PD; here 4635, +0.53 / -0.66): a different seed and a later
# snapshot (the wide two-level double floor moved to 19 in between), about
# three standard errors, untraced.
#
# SD BRACKET 2026-12-09 (pueue 26, `scripts/ab-one-nt-runout-sd.sh`, blind
# lead, 16 worlds, these dumps): plain SD WIN 4/4, SD-PD non-inferior none /
# ns / ew, LOSS both.  xx9-base, plain SD / SD-PD, auction-divergent fired:
#   none  +0.0020 +-0.0005 / +0.0001 +-0.0006   1667
#   ns    +0.0020 +-0.0006 / -0.0003 +-0.0007   1704
#   ew    +0.0014 +-0.0005 / -0.0006 +-0.0007   1643
#   both  +0.0014 +-0.0006 / -0.0008 +-0.0008   1673
#
# RULING (jdh8, 2026-12-08, before this read): there is one business-redouble
# threshold, `runout_xx_min`, and it stays 7; the rail carries none of its
# own, so this run is a record of what 9 costs, not a candidate default.
# Reopen trigger, pre-registered: `xx9 - base` plain at or above pueue 17's
# point estimate (+0.0041 / +0.0052 / +0.0031 / +0.0039) in at least three of
# four cells.  Met in 0 of 4: 7 stands.  Against pueue 17 (a different seed)
# the 9 gives up about half the plain win and keeps a PD loss in ew / both
# (docs/floor-rail-campaign.md).
#
# FLIPPED 2026-12-10 (jdh8): the rail is on by default.  The arms below are
# spelled out so a rerun still measures it: base = --ns-no-one-nt-runout-rails.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-one-nt-runout-xx9.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== one-nt-runout-xx9 A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --filter-1nt --wide-1nt --ns-no-one-nt-runout-rails
    arm xx9 "$vul" --filter-1nt --wide-1nt --ns-runout-xx-min 9
    DENSITY=$(density_of "$R/base-$vul")
    diffpair xx9 base "$vul"
done
log "=== one-nt-runout-xx9 A/B done"
