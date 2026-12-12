#!/bin/sh
# ab-game-level-fit-shortness.sh — shortness in their major game's suit is
# worth a trump to the fit bid (`decision.instinct.game_level_fit_shortness`)
# on the ladder arm, vs BBA, four cells, plain DD + perfect defense from one
# solve.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh game-level-fit-shortness \
#       scripts/ab-game-level-fit-shortness.sh ab-results/game-level-fit-shortness
#
#   base  … --our-floor american-instinct     (ten known trumps, the default)
#   s1    … --ns-game-level-fit-shortness 1   (nine with a singleton or void)
#   s0    … --ns-game-level-fit-shortness 0   (nine with a void)
#
# Why.  The fifth worklist (docs/ml-opt-out/worklists.md, anchor a8225c79):
# net `4S` against the ladder's pass is 1,906 boards, +6,012 plain / +4,257
# PD IMPs of 409,600, the largest pair positive on both scorers.  With
# partner having shown spades it is 865 boards, +3,082 / +2,053, of them 316
# over their `4H` (+1,445 / +1,034): true nine-card fits, which
# `game_level_fit = Some(10)` passes.  Over the 865, by the bidder's
# shortest side suit: void +6.6 plain a board, singleton +3.9, doubleton
# +2.7, none shorter than three -0.5.
#
# The ninth trump was already priced, and lost: `f9 - f10` in
# scripts/ab-game-level-fit.sh (pueue 23, 700da77f, 819,200 boards per arm
# per cell).  Cut by the bidder's length in the suit of their live bid, its
# boards over their `4H` / `4S` split (none / ns / ew / both, plain IMPs):
#   at most one card   6,929 boards  +5,275 / +2,263 / +8,023 / +4,707
#                                PD  +3,839 / +1,118 / +6,210 / +3,537
#   two or more       17,882 boards    +976 / -9,482 / +10,116 / -2,394
#                                PD  -3,458 / -13,115 / +5,247 / -5,656
# Over their five-level bid a singleton lost (3,484 boards, -5,228 plain)
# and only a void paid (907, +3,662), so the knob leaves those alone.
#
# PREDICTED for s1 - base from that cut, IMPs/board plain / PD:
#   none +0.0064 / +0.0047   ns +0.0028 / +0.0014
#   ew   +0.0098 / +0.0076   both +0.0057 / +0.0043
# and for s0 - base about +0.0020 plain in every cell (1,150 boards, +6,563
# plain / +5,675 PD pooled).  The cut was chosen after reading pueue 23, so
# it is a lead; this is its fresh-seed confirmation.  The base has moved
# since (the high-level doubles), so the prediction is a size, not a bound.
#
# PRE-REGISTERED (2026-12-13, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md);
# against BBA a PD loss is recorded and is no veto.
#   - s1 wins plain in all four cells -> `Some(1)` is proposed to jdh8 as
#     the default.  The flip is his and owes `scripts/smoke-identity.sh …
#     default` (game_level_fit moved 2 of 400,000 `american()` auctions).
#   - s1 does not, s0 wins plain 4/4 -> `Some(0)` is proposed instead.
#   - Neither -> stays `None`; trace the worst boards by class first.
# Read first: fired per cell, and that every divergent board parts at our
# four- or five-level suit bid where base passes over their live undoubled
# `4H` or `4S`, the bidder holding at most one (s1) or no (s0) card in it.
# Break down by cell, by our level (four / five), by their suit, by void /
# singleton (`s1 - s0`), by who named our suit (bidder, partner, both), by
# our vulnerability, and by who bought the contract.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-game-level-fit-shortness.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== game-level-fit-shortness A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm s1 "$vul" --our-floor american-instinct --ns-game-level-fit-shortness 1
    arm s0 "$vul" --our-floor american-instinct --ns-game-level-fit-shortness 0
    diffpair s1 base "$vul"
    diffpair s0 base "$vul"
    diffpair s1 s0 "$vul"
done
log "=== game-level-fit-shortness A/B done"
