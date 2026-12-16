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
#
# MEASURED 2026-12-16 at b8a0adab (the tree of main 0e1eb065; pueue 2
# `two-over-one-natural-lengths`, SEED_BASE=1797416937936410762, 819200
# bd/arm/vul), `american()` vs BBA.  IMPs/board +- 95%:
#   nat - base  fired   plain DD          PD
#   none        585     -0.0002 +-0.0004  -0.0002 +-0.0004
#   ns          608     -0.0003 +-0.0005  -0.0004 +-0.0005
#   ew          583     -0.0002 +-0.0004  -0.0002 +-0.0004
#   both        595     -0.0003 +-0.0005  -0.0004 +-0.0005
# Non-inferior 8/8, no plain win in any cell (-766 plain / -936 PD IMPs on
# 2,371 boards): the knob stays opt-in.  By responder's hand, plain / PD
# IMPs over the four cells: the three-card `2♣` outranks a real suit,
#   five hearts, base `2♥`        795 boards  -495 / -463
#   five hearts, base `2♦`        154         -161 / -189
#   four diamonds, base `2♦`      305         -335 / -353
#   five diamonds, base `2♦`      792         +356 / +243
# while the catch-all proper (three clubs, no other suit, base `2♥` on
# four) is 20 boards, +96 / +96; later divergences 305 boards, -233 / -278.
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
