#!/bin/sh
# ab-double-jump-overcall.sh — the seven-card double jump overcall
# (`defense.double_jump_overcall`, opt-in), vs BBA, four cells, plain DD +
# perfect defense from one solve.  Arms are sequential and share one
# persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh double-jump-overcall \
#       scripts/ab-double-jump-overcall.sh ab-results/double-jump-overcall
#
# Why.  Lead 7 of the BBA anchor `bc64fc7a` (docs/bba-gap-campaign.md): over
# their `1♣` we overcall `1♦` / `1♥` on seven cards where BBA jumps to `3♦` /
# `3♥`, 598 rows, -1,123 plain / -383 PD, 5-11 HCP.  docs/defensive-overcalls.md
# O6 files the three-level jumps as opt-in, not fought for.
#
#   base  a seven-card suit makes the simple overcall (since the 2026-11-30
#         flip, --no-ns-double-jump-overcall)
#   dj    the double jump (before the flip, --ns-double-jump-overcall): exactly seven cards, 5-10 HCP, jump to
#         the three level wherever the cheapest overcall is at the one level
#         (`(1♣) 3♦/3♥/3♠`, `(1♦) 3♥/3♠`, `(1♥) 3♠`).  Advancer's answer is the
#         floor's natural-preempt continuation.
#
# The gate is `theirs`.  Verdict per docs/measurement.md: plain DD is the
# verdict, PD the guard; delta = 0.002 IMPs/board.  A preempt that measures
# negative on DD is the harness (obstruction is invisible to DD): O6 owes an
# SD-PD read before such a loss is called, and ab-dump-sd has no flag for
# this knob yet.
#
# MEASURED 2026-11-30 (pueue 62, sha 0c2eb94d; seed 1795996380017946755;
# 819,200 bd/cell).  IMPs/board none / ns / ew / both, 95% CI about ±0.001:
#
#   dj vs base  plain +0.0046 / +0.0024 / +0.0052 / +0.0041  (win 4/4)
#               PD    +0.0015 / -0.0020 / +0.0019 / -0.0008  (ns loss)
#               fired 3014 / 2868 / 2969 / 2853 (0.35-0.37%)
#
# Isolation gate passed.  +1.2 to +1.4 IMPs/fired plain.  The gain is the
# jump itself over every opening (`1♦ 3♥` +1,094 plain over four cells,
# `1♣ 3♦` +1,085, `- 1♣ 3♦` +1,006); the worst slice is the third-seat `1♦`
# overcalled `3♠` where base bid `1♠` (-80 plain / -328 PD).  The ns PD loss
# (we are vulnerable, their doubles of the jump) is recorded, not a veto: the
# opponent is BBA, whose real doubles are in plain.  Not a DD loss, so the
# SD-PD read O6 owed is moot.  Stays opt-in; the flip is jdh8's.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-double-jump-overcall.sh RESULTS_DIR}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence'
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== double-jump-overcall A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --no-ns-double-jump-overcall
    arm dj "$vul"
    gatepair dj base "$vul" theirs \
        || log "isolation gate dj vs base ($vul) FAILED, scoring anyway"
    diffpair dj base "$vul"
done
log "=== double-jump-overcall A/B done"
