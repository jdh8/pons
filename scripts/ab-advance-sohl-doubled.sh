#!/bin/sh
# ab-advance-sohl-doubled.sh — the Sohl advance through their double of the
# `2NT` relay or of the `3♣` puppet (`defense.advance_sohl_doubled`, default
# off), on BOTH arms, vs BBA, four cells, plain DD + perfect defense from one
# solve.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh advance-sohl-doubled \
#       scripts/ab-advance-sohl-doubled.sh ab-results/advance-sohl-doubled
#
#   lbase … --our-floor american-instinct           (the ladder as shipped)
#   ldbl  … + --ns-advance-sohl-doubled
#   abase … american() as shipped                   (the net floor)
#   adbl  … --ns-advance-sohl-doubled
#
# Why.  Lane 3 of docs/defensive-system.md (their preempts, after our
# double).  The Sohl advance of our double of a weak two is registered on the
# clean auction, so their double of the `3♣` puppet drops to the floor.  The
# ladder's advancer passes `(2♦) X - 2NT - 3♣ (X)` on `JT8763.T42.843.5`, and
# its doubler sits when the pass comes back; `doubled_artificial_runout`
# names this as its ceiling (a doubled relay that shows no suit).  At anchor
# 4f8f485a the net runs where the ladder passes on 30 of 409,600 boards,
# +402 plain / +402 PD IMPs: 10 at advancer's turn (+129), 20 at the
# doubler's (+273).  The net's own advancer is close to a coin flip there
# (`3♠` 7.712 against the pass 7.698 on the hand above).
#
# The knob keeps the tables in force: the relay is completed over their
# double of `2NT`; advancer's rebid table answers their double of `3♣` (a
# forced relay also bids four diamonds with fewer than four clubs); the
# puppeteer sits for advancer's pass unless it holds a six-card suit beside
# at most one club.  Same rows for the Gladiator `(1M) 1NT (2Y)` advance.
#
# Prediction: about 0.007% of boards fire on the ladder, at about +13 plain
# IMPs a board, so about +0.001 IMPs/board in each cell; `american()` near
# zero.  At 1,638,400 boards a cell that is about 120 fired boards a pair.
#
# PRE-REGISTERED (2026-12-30, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  Plain DD is the verdict,
# PD the guard (docs/measurement.md); against BBA a PD loss is recorded and
# is no veto.  A book package both arms run, so docs/ml-opt-out.md §4 row 2:
# the ladder pair is the campaign verdict, the `american()` pair decides the
# default.  dbl - base, per arm:
#   - Ladder plain win 4/4 and `american()` plain non-inferior 4/4 -> `true`
#     is proposed to jdh8.
#   - Ladder plain win 4/4 and `american()` a plain loss in any cell -> the
#     knob stays off, with a row in the flip ledger (ml-opt-out.md §6).
#   - Ladder non-inferior 4/4 with a win in at least two cells and none on
#     `american()` lost -> a second seed is owed before any proposal; the
#     effect is small enough that one seed may leave a cell inconclusive.
#   - Anything else -> the knob stays off.  Before the lane closes, trace
#     the worst boards by node (item 10 of the checklist).
# A flip is jdh8's.
# Read first: fired per cell and arm.  Class every divergent board at its
# first divergent call: advancer over the doubled puppet (by its call: the
# five-card sign-off, the four-card major, the four diamonds, the pass), the
# puppeteer after advancer's pass (the sit, the six-card run), the completion
# over the doubled relay, the Gladiator lane, or elsewhere.  Elsewhere should
# be zero.  Count the boards where the knob arm still plays `3♣` doubled, and
# split them by advancer's club length.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-advance-sohl-doubled.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)
DBL=--ns-advance-sohl-doubled

log "=== advance-sohl-doubled A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm lbase "$vul" --our-floor american-instinct
    arm ldbl "$vul" --our-floor american-instinct $DBL
    diffpair ldbl lbase "$vul"
    arm abase "$vul"
    arm adbl "$vul" $DBL
    diffpair adbl abase "$vul"
done
log "=== advance-sohl-doubled A/B done"
