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
# Resumable (ab-lib.sh); SEED_BASE persists in $R/seed.  Do NOT rebuild while it runs.
R=${1:?usage: ab-stayman-defense.sh RESULTS_DIR}
BUILD_EXTRA='--example ab-dump-sd'
. "$(dirname "$0")/ab-lib.sh"

SEED_BASE=$(seed_for)
common="--isolate-defense --filter-1nt"
log "=== stayman-defense SEED_BASE=$SEED_BASE sha=$SHA shards=$SHARDS per-shard=$PER_SHARD"
for v in $VULS; do
    # shellcheck disable=SC2086  # deliberate word-split of the flag list
    arm on  "$v" --ns-defense-to-their-stayman $common
    # shellcheck disable=SC2086
    arm off "$v" $common
    DENSITY=$(density_of "$R/off-$v")
    log "density $v: $DENSITY"
    diffpair on off "$v"
    sddiff on off "$v" --on-ns-stayman-defense
done
log "stayman-defense A/B done"
