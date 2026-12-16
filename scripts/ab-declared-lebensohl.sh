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
# MEASURED 2026-12-16 at 376b5faa (78986756 plus the stashed pin; control
# 3ca1dfb8; pueue 0 `declared-lebensohl`, SEED_BASE=1797433067086157349,
# 204800 bd/arm/vul).  IMPs/board +- 95%:
#   plain - base, american   fired  plain DD          PD
#   none                     32     +0.0001 +-0.0003  +0.0002 +-0.0003
#   ns                       19     +0.0001 +-0.0003  +0.0004 +-0.0004
#   ew                       37     +0.0001 +-0.0004  +0.0001 +-0.0004
#   both                     22     +0.0001 +-0.0003  +0.0002 +-0.0003
#   plain - base, american-instinct
#   none / ns / ew / both    1      +3 / -2 / +3 / -2 IMPs on the one deal
#                                   (0.0000 a board; PD +2 / -2 / +2 / -2)
# Non-inferior 16/16: the pre-registered rule is met on both floors.
# `american()` moves 110 boards, `(1NT) 2♥` (62), `(1NT) 2♠` (43) and
# `(1NT) 2♦` (5), for +93 plain / +177 PD IMPs; the ladder arm moves one
# deal (index 56557, `(1NT) 2♥ (3♣) - - 4♥` where the control bid `3♥`).
# Shipped 2026-12-17 by the rule; it closes the open flag of series break
# 11 in docs/bba-gap-campaign.md.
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
