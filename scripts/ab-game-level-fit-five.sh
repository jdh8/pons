#!/bin/sh
# ab-game-level-fit-five.sh — the five-level cut of the fit bid over their
# game (`decision.instinct.game_level_fit_over_five`) on the ladder arm, vs
# BBA, four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh game-level-fit-five \
#       scripts/ab-game-level-fit-five.sh ab-results/game-level-fit-five
#
#   base    … (the default: `game_level_fit` 10 answers their 4♥, 4♠ and
#             any five-level suit bid)
#   cut     … --ns-no-game-level-fit-over-five   (their 4♥ and 4♠ only)
#
# Why.  docs/ml-opt-out.md §5, the pre-registered next cut of
# `scripts/ab-game-level-fit-game.sh` (pueue 35): the bids over their
# five-level suit bid were 755 boards at ns for -827 plain / -2,058 PD IMPs
# (-1.10 / -2.73 a board), the one slice with a loss.  It is thin (about one
# board in 2,000 per cell), hence the doubled sample.
#
# PRE-REGISTERED (2026-12-11, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
#   - cut wins plain in the two cells where we are vulnerable (ns, both) and
#     is plain non-inferior in the other two -> proposed to jdh8 as the
#     default (off).  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - cut loses plain in any cell -> stays on; the loss at ns in pueue 35 is
#     then one seed's.
#   - Anything else is a recorded wash and the default stays.
# DD caveat (docs/measurement.md): a five-level bid over their five-level
# bid is part sacrifice, which DD prices, and part push, which it cannot.
# Read first: fired per cell, and that every divergent board parts at base's
# five-level suit bid over their live five-level suit bid where cut passes.
# Break down by their bid, our suit (major or minor), combined shown
# trumps, our vulnerability, and who buys the contract.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-game-level-fit-five.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== game-level-fit-five A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm cut "$vul" --our-floor american-instinct --ns-no-game-level-fit-over-five
    diffpair cut base "$vul"
done
log "=== game-level-fit-five A/B done"
