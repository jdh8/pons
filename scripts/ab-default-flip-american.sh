#!/bin/sh
# ab-default-flip-american.sh — one `InstinctProfile` default flip on the
# SHIPPED system (`american()`, the net floor) vs BBA, four cells, plain DD
# + perfect defense from one solve.  Arms are sequential and share one fresh
# seed.
#
#   BOARDS=819200 scripts/queue-ab.sh SLUG scripts/ab-default-flip-american.sh \
#       ab-results/SLUG FLAG...
#
#   base    … american() as queued
#   flip    … FLAG...  (the `--ns-*` spelling of the candidate default)
#
# CLI arms since 2026-12-10.  The first version built two binaries (control
# and a default-flipped candidate) and passed no flag; that pair is inert,
# because `bba-gen` assigns these knobs from their flags whether given or
# not (see MEASURED below).  A `--ns-*` arm does reach `american()`.
#
# Queued 2026-12-09 for the held flip jdh8 decided that day:
#   three_level_fit 'Some(10)'            ladder pair pueue 29, 4/4 plain;
#                                         identity MOVED 7 of 400,000 (pueue 32)
# Queued 2026-12-10 with CLI arms:
#   --ns-three-level-fit 10               the same flip, re-queued
#   --ns-no-four-level-minor-raise        ladder pair pueue 37, 4/4 plain and
#                                         PD; identity MOVED 969 of 400,000
#                                         (pueue 42)
#
# PRE-REGISTERED (2026-12-09, before any number is read), the rule of
# `scripts/ab-three-level-double-floor-american.sh` unchanged.  delta = 0.002 IMPs/board; plain DD is the verdict, PD the
# guard (docs/measurement.md, ship rules).
#   - 0 boards fired in any cell -> VOID for a flip whose identity moved
#     (the cell is too thin to read); for one never shown to move it is
#     the identity itself.
#   - flip wins plain 4/4, or is plain non-inferior 4/4 with a PD win 4/4 ->
#     the flip goes ahead as jdh8 decided.
#   - Anything else -> the default stays; the value is a ladder win that
#     ships opt-in with a row in the flip ledger (docs/ml-opt-out.md §6).
#     A PD loss against BBA is recorded, not a veto.
# Read first: fired per cell, and that every divergent board parts at the
# call the knob governs (three_level_double_floor: base doubles their
# three-level bid where flip passes; three_level_fit: flip bids three of our
# suit where base passes).  Break down by who has acted and by seat: this
# names the positions where the ladder floors `american()`.
#
# MEASURED 2026-12-10 at 48df6a5a (pueue 40, three_level_fit 'Some(10)',
# SEED_BASE=1796846023783851018, 1638400 bd/arm/vul): INERT, not a verdict.
# 0 boards fired in every cell and all 6553600 board records are identical
# between the arms.  `bba-gen` (`arm_knobs`) assigns `three_level_fit` from
# `--ns-three-level-fit` unconditionally, so with no flag both builds ran
# `None`; the candidate's flipped default never reached the bidder.  The same
# holds for `game_level_fit`, `partner_notrump_stops` and
# `three_level_double_floor`.  `smoke-default` reads the crate default (7 of
# 400,000 moved, pueue 32).  The flip stays held; the pair is owed with a
# CLI arm.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-default-flip-american.sh RESULTS_DIR FLAG...}
shift
[ $# -gt 0 ] || { echo "usage: ab-default-flip-american.sh RESULTS_DIR FLAG..." >&2; exit 2; }
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== default-flip-american A/B start, sha=$SHA, flip=$*, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul"
    arm flip "$vul" "$@"
    diffpair flip base "$vul"
    if grep -q ': 0 fired' "$R/diff.flip.vs.base.$vul.plain.txt"; then
        log "VOID: 0 boards fired at $vul; the flip does not move american() here"
    fi
done
log "=== default-flip-american A/B done"
