#!/bin/sh
# ab-stayman-defense.sh — the stale-pop re-measure of `set_stayman_defense`
# (docs/bidding-options.md A5): our opt-in defense to `(1NT) - (2♣)` vs BBA,
# on vs off, both vuls, plain + PD + sd-lead.  The ON arm's sd read discloses
# the defense, so the blind leader reads `X` as lead-directing clubs.
#
# SCOPE (2026-10-16): their 1NT.  BBA opens 1NT on 98.0% strict-balanced
# hands and 2.0% 5m422, so the strict scan covers the trigger to within 2%
# (docs/research-method-review.md, "Filter scope").
#
#   JOBS=24 BOARDS=409600 setsid nohup scripts/idle-run.sh scripts/ab-stayman-defense.sh \
#       ab-results/stayman-defense >ab-results/stayman-defense.log 2>&1 < /dev/null &
#
# NON-INFERIORITY RE-MEASURE, queued 2026-12-07 (jdh8: default on if plain and
# PD are both non-inferior).  The 2026-09-28 doubler-rows read was a plain / PD
# wash on two cells with no --density, so it printed no Verdict line.  Four
# cells at HEAD on a fresh seed, density passed:
#
#   BOARDS=409600 VULS="none ns ew both" scripts/queue-ab.sh stayman-defense-ni \
#       scripts/ab-stayman-defense.sh ab-results/stayman-defense-ni
#
# Read each cell's plain and PD `Verdict` line: the flip needs `win` or
# `non-inferior` on both scorers in all four.  A flip also owes the card row
# and the `smoke-identity.sh` note that it is a deliberate move.
#
# READ 2026-12-07 (pueue 14, sha 3bbacc71, SEED_BASE=1796630005077509708,
# 409,600 boards/arm/cell, american() vs BBA, delta 0.002), none / ns / ew / both:
#   plain DD  +0.0000 ±0.0006 / +0.0001 ±0.0007 / +0.0004 ±0.0008 / +0.0003 ±0.0008  non-inferior x4
#   PD        +0.0002 ±0.0007 / +0.0001 ±0.0007 / +0.0005 ±0.0008 / +0.0004 ±0.0009  non-inferior x4
#   plain SD  +0.0012 ±0.0007 / +0.0015 ±0.0008 / +0.0019 ±0.0009 / +0.0020 ±0.0010  win x4
#   SD-PD     +0.0014 ±0.0008 / +0.0018 ±0.0008 / +0.0022 ±0.0009 / +0.0024 ±0.0010  win x4
# The flip condition holds: `defense.stayman_defense_enabled` is on by default
# from this commit.  The arms below are inverted to match (ON = the default,
# OFF = `--no-ns-defense-to-their-stayman`); the run above used the old flags.
#
# Resumable (ab-lib.sh); SEED_BASE persists in $R/seed.  Do NOT rebuild while it runs.
R=${1:?usage: ab-stayman-defense.sh RESULTS_DIR}
BUILD_EXTRA='--example ab-dump-sd'
. "$(dirname "$0")/ab-lib.sh"

SEED_BASE=$(seed_for)
common="--isolate-defense --filter-1nt"
log "=== stayman-defense SEED_BASE=$SEED_BASE sha=$SHA shards=$SHARDS per-shard=$PER_SHARD"
for v in $VULS; do
    # shellcheck disable=SC2086  # deliberate word-split of the flag list
    arm on  "$v" $common
    # shellcheck disable=SC2086
    arm off "$v" --no-ns-defense-to-their-stayman $common
    DENSITY=$(density_of "$R/off-$v")
    log "density $v: $DENSITY"
    diffpair on off "$v"
    sddiff on off "$v" --off-no-ns-stayman-defense
done
log "stayman-defense A/B done"
