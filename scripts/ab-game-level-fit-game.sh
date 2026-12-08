#!/bin/sh
# ab-game-level-fit-game.sh — the known fit bids over their GAME or higher
# suit bid (`decision.instinct.game_level_fit`, restricted 2026-12-09) on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh game-level-fit-game \
#       scripts/ab-game-level-fit-game.sh ab-results/game-level-fit-game
#
#   base    … (the default: the ladder passes)
#   g10     … --ns-game-level-fit 10   (the Law: 10 trumps for four, 11 for five)
#
# Why.  Pueue 23 (`scripts/ab-game-level-fit.sh`, the rule over any
# four-level or higher suit bid) had no arm winning plain 4/4: f10 was
# non-inferior at ns.  Its trace put the loss on the bid over their `4♣` /
# `4♦`, which is not a game (6,257 boards, -0.55 plain / -1.81 PD a board);
# over their `4♥` / `4♠` f10 was positive in every cell on both scorers
# (7,013 boards, +3.11 / +2.33).  That slice was chosen after the read, so
# it is a lead.  The rule now fires only over their suit game or higher
# (`4♥`, `4♠`, any suit bid from the five level), and this is the
# fresh-seed confirmation.  Twice the boards: the trigger is rarer.
#
# Prediction from pueue 23's slices (their major game plus their five
# level), plain IMPs/board: +0.0082 / +0.0022 / +0.0128 / +0.0060.  The
# five-level slice was a plain loss at ns there (358 boards, -1.80).
#
# PRE-REGISTERED (2026-12-09, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
#   - g10 wins plain in all four cells -> proposed to jdh8 as the default.
#     A PD loss against BBA is recorded, not a veto.  The flip is his and
#     owes `scripts/smoke-identity.sh`, and an `american()` pair if that
#     identity moves (the ladder floors some seats of the shipped system).
#   - Anything else -> stays off.  If the five-level slice alone carries a
#     loss at ns, that is recorded as the next cut; it is not applied here.
# Read first: fired per cell, and that every divergent board parts at our
# four- or five-level suit bid where base passes over their live undoubled
# `4♥`, `4♠` or five-level suit bid; none over `4♣` / `4♦`.  Break down by
# their bid (major game / five level), by the level we bid, by who named
# the suit, by our vulnerability, and by whether we or they bought it.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-game-level-fit-game.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== game-level-fit-game A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm g10 "$vul" --our-floor american-instinct --ns-game-level-fit 10
    diffpair g10 base "$vul"
done
log "=== game-level-fit-game A/B done"
