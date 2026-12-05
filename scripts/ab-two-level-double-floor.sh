#!/bin/sh
# ab-two-level-double-floor.sh — an HCP floor for a two-level bidder's takeout
# double of their two-level bid, facing a silent partner
# (`decision.instinct.two_level_double_floor`) on the ladder arm, vs BBA, four
# cells, plain DD + perfect defense from one solve.  Arms are sequential and
# share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh two-level-double-floor \
#       scripts/ab-two-level-double-floor.sh ab-results/two-level-double-floor
#
# Why.  The leak of `silent_rebid_length` (docs/ml-opt-out.md §5,
# scripts/ab-three-level-overbid.sh): with the six-card three-level rebid
# blocked, a hand whose first call was `2♣`, `2♦` or `2♥` falls to the generic
# takeout double of their two-level bid instead of passing.  3,797 boards of
# 3,276,800, -7,205 plain / -6,283 PD against the `3x` rebid it replaced.
# Every board: they opened, we overcalled at the two level, partner silent.
# By doubler HCP 12-14 2,219 boards -2.10 a board, 15-16 1,135 -1.82, 17+ 443
# -1.11; by length in the doubled suit 0-1 1,042 -1.68, 2 1,768 -1.49, 3-4
# 987 -2.84.  `second_double_floor` gates the three level only.
#
#   base    … (no floor, the default)
#   never   … --ns-two-level-double-floor 38 (no such double at all)
#
# The floor binds when our first non-pass call was a two-level suit bid,
# partner has only passed, and their live bid is at the two level.  Any floor
# nests inside `never`, so read floors off `never` by the doubler's HCP (the
# second-double A/B verified the nesting exactly).
#
# Read: fired per cell; check that every divergent board parts at our pass
# where base doubles a two-level bid.  Band `never` by doubler HCP (12-14, 15,
# 16, 17, 18, 19+; a strong `2♣` opener is 22+, read it apart), by direct
# versus pass-out seat, by overcall versus weak two, and by length in the
# doubled suit.  Verdict per docs/measurement.md and docs/ml-opt-out.md §4:
# plain DD is the verdict, PD the guard; delta = 0.002 IMPs/board.  A ladder
# rule; `american()` is checked by the seeded `smoke-default` identity
# (`scripts/smoke-identity.sh`) if the default flips.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-two-level-double-floor.sh RESULTS_DIR}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence'
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== two-level-double-floor A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm never "$vul" --our-floor american-instinct --ns-two-level-double-floor 38
    diffpair never base "$vul"
done
log "=== two-level-double-floor A/B done"
