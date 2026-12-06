#!/bin/sh
# ab-wide-two-level-double-floor.sh — an HCP floor for every other second
# takeout double of their two-level bid, facing a silent partner
# (`decision.instinct.wide_two_level_double_floor`) on the ladder arm, vs BBA,
# four cells, plain DD + perfect defense from one solve.  Arms are sequential
# and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh wide-two-level-double-floor \
#       scripts/ab-wide-two-level-double-floor.sh \
#       ab-results/wide-two-level-double-floor
#
# Why.  `two_level_double_floor` (default 15, scripts/ab-two-level-double-floor.sh)
# gates the double only after a two-level suit first call.  The anchor diff at
# 9285a501 (net minus ladder, 409600 boards, none + both; docs/ml-opt-out.md
# §5 "Wider two-level second doubles") shows the same double losing after
# other first calls, the net passing where the ladder doubles, plain / PD:
#   we opened 1NT                      702   +1425 / +3892
#   we overcalled 1NT                  388    +776 / +1720
#   we opened 1-suit, direct seat      732   +1576 / +2435
#   we opened 1-suit, pass-out seat    432    +101 / +1539   (12-14 HCP -133)
#   takeout double, direct seat        210    +346 /  +646
#   takeout double, pass-out seat       86     -31 /  +249
# The ladder is right on opener's reopening double, so that seat is exempt.
#
#   base    … (no floor, the default)
#   never   … --ns-wide-two-level-double-floor 38 (no such double at all)
#
# The floor binds when we have already made a non-pass call other than a
# two-level suit bid, partner has only passed, and their live bid is at the
# two level, unless we opened one of a suit and sit in the pass-out seat.
# The one-level suit overcaller's second double is in scope although the
# trace has no row for it.  Any floor nests inside `never`, so read floors off
# `never` by the doubler's HCP.
#
# Read: fired per cell; check that every divergent board parts at our pass
# where base doubles a two-level bid, and that none is opener's pass-out
# reopening double or follows a two-level suit first call.  Break `never`
# down by class (first call: 1NT opening, 1NT overcall, 1-suit opening,
# 1-suit overcall, double; crossed with direct versus pass-out seat), and
# within each class by doubler HCP (12, 13, 14, 15, 16, 17, 18+) and by
# length in the doubled suit.  A class that loses leaves the gate; a 1NT
# opener is 15-17, so there the only floors that bind are 16, 17 and never,
# and one HCP floor may not fit every class (then the knob needs a scope, a
# code change to flag, not to guess here).  Verdict per docs/measurement.md
# and docs/ml-opt-out.md §4: plain DD is the verdict, PD the guard; delta =
# 0.002 IMPs/board.  A ladder rule; `american()` is checked by the seeded
# `smoke-default` identity (`scripts/smoke-identity.sh`) if the default flips.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-wide-two-level-double-floor.sh RESULTS_DIR}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence'
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== wide-two-level-double-floor A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm never "$vul" --our-floor american-instinct --ns-wide-two-level-double-floor 38
    diffpair never base "$vul"
done
log "=== wide-two-level-double-floor A/B done"
