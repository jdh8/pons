#!/bin/sh
# ab-two-over-one-natural-lengths.sh — natural suit lengths in the major 2/1
# (`response.two_over_one_natural_lengths`, default off): `1♠ - 2♥` promises
# five, `1♠ - 2♣` allows three, every other 2/1 keeps four.  A constructive
# book knob, so it is judged on `american()` (docs/ml-opt-out.md §4, last
# row), vs BBA, four cells, plain DD + perfect defense from one solve.  Arms
# are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh two-over-one-natural-lengths \
#       scripts/ab-two-over-one-natural-lengths.sh \
#       ab-results/two-over-one-natural-lengths
#
#   base  … (the default)
#   nat   … --ns-two-over-one-natural-lengths
#
# Its sibling `two_over_one_major_discount` was inert under the shipped
# `Points13` gate and is removed (jdh8, 2026-12-16), so this knob runs alone.
# Ship rule: default-on only on a plain win; a wash keeps it an opt-in knob.
set -eu
R=${1:?usage: ab-two-over-one-natural-lengths.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== two-over-one-natural-lengths A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american
    arm nat "$vul" --our-floor american --ns-two-over-one-natural-lengths
    diffpair nat base "$vul"
done
log "=== two-over-one-natural-lengths A/B done"
