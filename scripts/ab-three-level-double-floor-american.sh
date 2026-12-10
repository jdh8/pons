#!/bin/sh
# ab-three-level-double-floor-american.sh — the three-level double floor at
# 15 (`decision.instinct.three_level_double_floor`) on the SHIPPED system
# (`american()`, the net floor), vs BBA, four cells, plain DD + perfect
# defense from one solve.  Arms are sequential and share one fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh three-level-double-floor-american \
#       scripts/ab-three-level-double-floor-american.sh \
#       ab-results/three-level-double-floor-american
#
#   base    … --ns-three-level-double-floor 0  (american(), no floor;
#             spelled out since the default became 15 on 2026-12-10)
#   d15     … --ns-three-level-double-floor 15
#
# Why.  Pueue 28 (`scripts/ab-three-level-double-floor.sh`) won 4/4 on the
# ladder arm and jdh8 decided the flip to `Some(15)` on 2026-12-09, on the
# premise that the net arm never runs this ladder rule.  The premise is
# false: with the default flipped, `american()` passes `KQ32.AJ53.2.A942`
# over `(3♦)` where it doubled (`tests/american_instinct.rs`,
# `test_takeout_double_of_preempt`).  The ladder owns the direct seat over
# their three-level opening in the shipped system, so the flip moves
# `american()` and docs/measurement.md's ship rule applies: the `american()`
# pair decides the default, the ladder pair (pueue 28) the campaign credit.
# In pueue 28 that class (nobody on our side has acted, 6,880 boards under
# d15) read +0.80 plain a board pooled but -0.21 at none.
#
# PRE-REGISTERED (2026-12-09, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard.
#   - d15 wins plain 4/4, or is plain non-inferior 4/4 with a PD win 4/4 ->
#     the flip to Some(15) goes ahead as jdh8 decided.
#   - Anything else -> the default stays None; Some(15) is a ladder win that
#     ships opt-in with a row in the flip ledger (docs/ml-opt-out.md §6).
#     A PD loss against BBA is recorded, not a veto.
# Read first: fired per cell (expected far below pueue 28's 5,256 to 7,386:
# the net answers most of these seats), and that every divergent board
# parts at base's double of their three-level bid where d15 passes.  Break
# down by who has acted, by the doubler's HCP and length in their suit, and
# by seat: this names the positions where the ladder floors `american()`.
#
# MEASURED 2026-12-09 at 7514e275 (pueue 34, SEED_BASE=1796770135764637885,
# 819200 bd/arm/vul): 0 boards fired in every cell; the two arms bid all
# 3276800 boards identically (plain and PD +0.0000, non-inferior 4/4).  The
# flip does NOT move the shipped system: the net floor owns the takeout
# double of their three-level bid, and the ladder rule is not reached.
# The premise above is a misreading.  tests/common/mod.rs re-exports
# `pons::american_instinct` as `american`, so
# `test_takeout_double_of_preempt` pins the ladder arm.  Probed on main,
# `pons::american()` doubles KQ32.AJ53.2.A942 over (3D) with the crate
# default and the Agreements value each at None or Some(15), all four
# combinations, identical logits.  (2828d372 called this run void and
# reported a knob discrepancy in american(); both claims are withdrawn.)
# The branches above assumed movement; with none, the ladder-rule ship rule
# applies (ladder pair pueue 28 + a byte-identical american()).  The flip to
# Some(15) owes only scripts/smoke-identity.sh.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-three-level-double-floor-american.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== three-level-double-floor-american A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --ns-three-level-double-floor 0
    arm d15 "$vul" --ns-three-level-double-floor 15
    diffpair d15 base "$vul"
done
log "=== three-level-double-floor-american A/B done"
