#!/bin/sh
# ab-accountant-floor-ladder.sh — the trick evaluator's worth on the ladder
# arm (`decision.instinct.accountant_floor`, default on): what the second
# net is worth once the flip has removed the first (docs/ml-opt-out.md §8).
# Vs BBA, four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh accountant-floor-ladder \
#       scripts/ab-accountant-floor-ladder.sh \
#       ab-results/accountant-floor-ladder
#
#   base  --our-floor american-instinct        (the evaluator prices the
#         game and slam gates)
#   off   … --no-ns-accountant                 (the authored point sums)
#
# Why.  §8 removes the evaluator after the flip, on its own A/B, and its
# only prices are on american(): +0.0546 / +0.0347 plain IMPs/board at ns /
# ew (2026-10-18, scripts/ab-accountant-floor-4cell.sh) and the none / both
# ship of 2026-07-21.  The ladder arm, which is what the evaluator will be
# removed from, has no price, and the ladder leans on the gates more than
# the net floor does (ten `points_or_net` sites in `instinct.rs`).  This is
# no ship decision: the default stays on whatever it reads.  It yields the
# number §8 owes and, from the per-board dump, the worklist of gates where
# the point arithmetic loses most.
#
# PRE-REGISTERED (2026-12-30, before any number is read).  Nothing flips.
# Recorded in docs/ml-opt-out.md §8: `base - off` per cell, plain and PD,
# with fired and the 95% interval.  Read first: fired per cell.  Break down
# by the contract `base` reaches against the one `off` reaches (game
# against partscore, slam against game, and the reverse of each), by
# strain (a major / a minor / notrump), by phase (uncontested / contested),
# and by first divergent call.  The three largest classes by plain IMPs
# are the worklist for the evaluator's replacement.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-accountant-floor-ladder.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== accountant-floor-ladder A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm off "$vul" --our-floor american-instinct --no-ns-accountant
    diffpair base off "$vul"
done
log "=== accountant-floor-ladder A/B done"
