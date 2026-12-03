#!/bin/sh
# ab-redoubled-takeout-runout.sh — the advance of partner's takeout double
# over their redouble (`… (bid) X (XX)`,
# `decision.instinct.redoubled_takeout_runout`) on the ladder arm, vs BBA,
# four cells, plain DD + perfect defense from one solve.  Arms are sequential
# and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh redoubled-takeout-runout \
#       scripts/ab-redoubled-takeout-runout.sh ab-results/redoubled-takeout-runout
#
# Why.  Class A of the ladder's doubles (docs/ml-opt-out.md §5, traced
# 2026-12-02).  The ladder reads partner's double as live only after RHO's
# pass, so over BBA's redouble the advancer takes the unforced pass, the
# doubler passes too, and they play a redoubled partscore.  At the anchor
# `bc64fc7a` the net-versus-ladder diff holds 737 such boards of 409,600
# (none + both): +8,147 plain for the net, +11.05 a board, they made 651.
#
#   base    --our-floor american-instinct --no-ns-redoubled-takeout-runout
#   runout  --our-floor american-instinct (the default): the advancer bids
#           over the redouble as over a pass (cheapest four-card suit, the
#           notrump escape; a trump stack still sits, four small trumps no
#           longer defend)
#
# Read runout against base: fired per cell, then by the first divergent call
# (our suit / notrump escape against base's pass) and by the level they were
# redoubled at.  No opener gate: the rule fires whoever opened.  Instead
# check that every divergent board parts at our call over `X (XX)`.  Verdict per
# docs/measurement.md and docs/ml-opt-out.md §4 (a ladder rule the net arm
# never runs): plain DD is the verdict, PD the guard (PD drops a real double
# from a making contract, so expect PD to understate this one; against BBA a
# PD loss is recorded, not a veto); delta = 0.002 IMPs/board.  `american()` is
# untouched by construction: the knob is inert
# under the net floor (`redoubled_takeout_runout_is_inert_under_the_net_floor`).
#
# MEASURED 2026-12-02 at d7f3ec01 (tree of e386a1e8; pueue 84,
# SEED_BASE=1796214426642422299, 819200 bd/arm/vul): WON 4/4 on plain, LOST
# 4/4 on PD (recorded, not a veto: the PD scorer prices base's making
# redoubled contract undoubled and every failing escape doubled).
# IMPs/board, 95% CI, plain / PD:
#   none  +0.0238 +-0.0015 / -0.0147 +-0.0012   4199 fired, +4.65 / fired
#   ns    +0.0227 +-0.0016 / -0.0185 +-0.0013   4286 fired, +4.33 / fired
#   ew    +0.0309 +-0.0019 / -0.0189 +-0.0014   4147 fired, +6.11 / fired
#   both  +0.0289 +-0.0019 / -0.0240 +-0.0015   4216 fired, +5.62 / fired
# Pooled 16848 divergent, +87138 plain / -62365 PD, 10917 wins and 5141
# losses.  Every one parts at our call over `X (XX)`.  Suit escapes 13699
# boards +79648 plain; notrump escapes 3138 boards +7530 (3NT 1520 +4358).
# The leak is running with 5+ of their trumps: 1240 boards, -1637 plain.
# Default on since 2026-12-03 (jdh8), with a sit on five or more of their
# trumps added after this run; the flags below are the post-flip spelling
# (the run above used the opt-in `--ns-redoubled-takeout-runout` on arm).
#
# MEASURED 2026-12-03 at 7841b0af (tree of 708b54d4; pueue 84 again, results
# ab-results/redoubled-takeout-runout-sit5, SEED_BASE=1796282372375227025,
# 819200 bd/arm/vul): the shipped default (runout + the five-trump sit) WON
# 4/4 on plain, LOST 4/4 on PD (recorded, as above).  Plain / PD:
#   none  +0.0250 +-0.0015 / -0.0149 +-0.0012   4005 fired, +5.11 / fired
#   ns    +0.0233 +-0.0016 / -0.0183 +-0.0013   4127 fired, +4.62 / fired
#   ew    +0.0324 +-0.0018 / -0.0183 +-0.0014   3928 fired, +6.76 / fired
#   both  +0.0305 +-0.0019 / -0.0230 +-0.0015   4039 fired, +6.19 / fired
# Pooled 16099 divergent, +91077 plain / -61099 PD, 10838 wins and 4542
# losses.  Every one parts at our call over `X (XX)`; none runs with 5+ of
# their trumps.  Suit escapes 13494 boards +81241 plain; notrump escapes 2597
# boards +9860 (3NT 1479 +5252).  The sit also passes 8 boards (two deals)
# where base bid 1S on five spades: -24 plain.  The sit's own gain (+0.0005
# projected) is below what two seeds resolve.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-redoubled-takeout-runout.sh RESULTS_DIR}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence'
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== redoubled-takeout-runout A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --no-ns-redoubled-takeout-runout
    arm runout "$vul" --our-floor american-instinct
    diffpair runout base "$vul"
done
log "=== redoubled-takeout-runout A/B done"
