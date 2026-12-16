#!/bin/sh
# ab-declared-lebensohl.sh — should the declared EPBot book read EPBot's
# answers to our natural overcall of its `1NT` as plain Lebensohl?  The book
# is built from our shipped defaults, so it inherits `lebensohl_style =
# Transfer` and reads EPBot's `(1NT) 2♦ 3♥` as five spades.  EPBot bids its
# three-level suits naturally over `2♦` / `2♥` / `2♠` and only the cue is
# artificial (`probe-bba-book --prefix="1NT 2♦"` under our card,
# 2026-12-16).  The working tree pins `lebensohl_style = Plain` in
# `common::european_minors_opponents`, beside the four pins already there.
# Under it the natural suits read as nothing (0-13), not as the suit bid:
# the pin removes a wrong reading, it does not add the right one.
#
# A harness change with no knob, so the arms differ by BINARY, on paired
# deals, both floors, the house four cells, plain DD + perfect defense:
#
#   base-<floor>   $R/bin/bba-gen-base, built at the commit named in
#                  $R/bin/base.sha (series break 11, no pin)
#   plain-<floor>  this checkout: the pin
#
# Preparation (done 2026-12-16): the release bba-gen of the control commit
# is copied to $R/bin/bba-gen-base and its sha to $R/bin/base.sha.
#
#   BOARDS=204800 scripts/queue-ab.sh declared-lebensohl \
#       scripts/ab-declared-lebensohl.sh ab-results/declared-lebensohl
#
# PRE-REGISTERED: a soundness correction of the harness, not a treatment,
# under the same rule as `ab-declared-our-defense.sh`.  It ships on plain
# non-inferiority (lower bound above −0.002 IMPs/board) in all four cells
# on both floors; PD is reported beside it.  A loss gets its worst
# divergent boards traced before any conclusion.  Shipped or not, one
# re-anchor follows and opens the segment after series break 11
# (docs/bba-gap-campaign.md, "Rules the series taught").
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir → a new seed).
set -eu
R=${1:?usage: ab-declared-lebensohl.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)
BIN=$PWD/$R/bin
[ -x "$BIN/bba-gen-base" ] || { echo "ab-declared-lebensohl: $BIN/bba-gen-base missing" >&2; exit 1; }

log "=== declared-lebensohl A/B start, sha=$SHA, control=$(cat "$BIN/base.sha"), SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    for floor in american american-instinct; do
        (BBA_GEN=$BIN/bba-gen-base; export BBA_GEN; arm "base-$floor" "$vul" --our-floor "$floor") || exit 1
        (unset BBA_GEN; arm "plain-$floor" "$vul" --our-floor "$floor") || exit 1
        diffpair "plain-$floor" "base-$floor" "$vul"
    done
done
log "=== declared-lebensohl A/B done"
