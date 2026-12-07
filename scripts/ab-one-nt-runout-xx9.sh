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
#     flip is his, owes `scripts/smoke-identity.sh`, and needs a ruling on
#     where the 9 lives: `runout_xx_min` is a ladder knob (default 7), so
#     moving it also moves `american_instinct()`.
#   - a plain loss in any cell -> stays off; trace the worst boards first.
#   - anything else is reported, not applied.
# Read first: fired per cell, and that every divergent board parts at a
# railed node (after our 1NT opening or overcall, their double).  Break down
# by the first divergent call (XX / escape / pass) and XX by responder HCP;
# a 7-8 HCP redouble in the diff is a leak.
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
    arm base "$vul" --filter-1nt --wide-1nt
    arm xx9 "$vul" --filter-1nt --wide-1nt --ns-one-nt-runout-rails --ns-runout-xx-min 9
    DENSITY=$(density_of "$R/base-$vul")
    diffpair xx9 base "$vul"
done
log "=== one-nt-runout-xx9 A/B done"
