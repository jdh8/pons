#!/bin/sh
# ab-high-level-double.sh — the ladder's penalty double of their four- or
# five-level suit bid (`decision.instinct.high_level_double`,
# `decision.instinct.double_over_our_game`) on the ladder arm, vs BBA, four
# cells, plain DD + perfect defense from one solve.  Arms are sequential and
# share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh high-level-double \
#       scripts/ab-high-level-double.sh ab-results/high-level-double
#
#   base    … (the default: the ladder never doubles above the three level)
#   g14     … --ns-double-over-our-game 14
#   h19     … --ns-high-level-double 19
#   g14h19  … --ns-double-over-our-game 14 --ns-high-level-double 19
#
# Why.  docs/ml-opt-out.md §5, "The ladder's high-level pass" (anchor
# `f5237c0c`): the net doubles their four- or five-level suit bid where the
# ladder passes on 4,160 boards of 409,600, +11,206 plain / +218 PD IMPs,
# and the double ends the auction on 3,433 of them.  The ladder passes such
# a contract out on 141,891 table-boards.  Replaying those through the rule
# and scoring the double as final on the anchor's DD tables put the
# break-even at a count (our HCP plus the HCP floor partner has shown) of 14
# when they bid over our game and 19 otherwise; the numbers are in the doc
# section.  That replay assumes they sit and it sees only boards with a
# cached DD table, so it sizes the arms and is no verdict.
#
# PRE-REGISTERED (2026-12-11, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
# PD prices a double of a failing contract at nothing, so a plain win with a
# PD wash is the expected shape and no doubling artifact; against BBA a PD
# loss is recorded and is no veto.
#   - `g14` and `h19` are each read against base, `g14h19` against base and
#     against `g14` (what the wide count adds on top).
#   - An arm that wins plain in all four cells is proposed to jdh8 as the
#     default; of several, the widest whose step over the narrower one is
#     itself not a plain loss in any cell.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior without a 4/4 win -> both knobs stay `None`, and the
#     count is re-sized from the per-count breakdown below before a re-run.
#   - A plain loss in any cell -> stays `None`; trace the worst boards
#     first (they run from the double, they redouble, partner had a bid).
# Read first: fired per cell, and that every divergent board parts at the
# arm's double of their four- or five-level suit bid where base passes.
# Break down by the count, by true combined HCP, by their bid (`4♣`/`4♦`
# apart from the games), by seat (direct, pass-out), by whether they stood
# the double, and by our vulnerability.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-high-level-double.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== high-level-double A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm g14 "$vul" --our-floor american-instinct --ns-double-over-our-game 14
    arm h19 "$vul" --our-floor american-instinct --ns-high-level-double 19
    arm g14h19 "$vul" --our-floor american-instinct --ns-double-over-our-game 14 \
        --ns-high-level-double 19
    diffpair g14 base "$vul"
    diffpair h19 base "$vul"
    diffpair g14h19 base "$vul"
    diffpair g14h19 g14 "$vul"
done
log "=== high-level-double A/B done"
