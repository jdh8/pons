#!/bin/sh
# ab-weak-jump-seven-hidden.sh — the seven-card weak jump read as the
# six-card jump, and a fresh-seed confirmation of floor 4 read as 5, vs BBA,
# four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh weak-jump-seven-hidden \
#       scripts/ab-weak-jump-seven-hidden.sh ab-results/weak-jump-seven-hidden
#
# Why.  Pueue 75 (`scripts/ab-weak-jump-read-floor.sh`): the seven-card
# jump on 0-4 HCP lost plain, -0.0003 to -0.0010 IMPs/board.  Its own jumps
# won +346 to +496 a cell; advancer, reading `2M` as six or seven cards with
# no point floor, stopped competing over the ordinary six-card jump (-746 to
# -1,125 a cell).  `weak_jump_seven_card` now reads as the six-card jump, so
# advancer's reading is base's.  Floor 4 read as 5 won plain (ew and both
# CI-clear, none and ns inside the CI) and its default flip is jdh8's: a
# second seed, and the two together.
#
#   base   the default
#   r5     --ns-weak-jump-overcall-points 4 --ns-weak-jump-overcall-read-points 5
#   s7     --ns-weak-jump-seven-card before the flip (now hidden from the reading)
#   r5s7   both (since the flips, the default)
#
# Read s7 and r5 against base, r5s7 against r5 (does s7 stack?).  For s7,
# split the jumper's new 2M (seven cards, 0-4 HCP) from the rest; the rest
# should be near empty now.  The gate is `theirs`.  Verdict per
# docs/measurement.md: plain DD is the verdict, PD the guard (against BBA a
# PD loss is recorded, not a veto); delta = 0.002 IMPs/board.  DD is blind
# to obstruction.
#
# MEASURED 2026-12-02 (pueue 78, worktree at f7a82240; seed
# 1796139650487390681; 819,200 bd/cell; gate PASSED 12/12).  base is
# floor 5 (the default before b4756521).  IMPs/board none / ns / ew / both:
#
#   r5 vs base    plain  +0.0003 / +0.0001 / +0.0005 / +0.0002  (CI +-0.0004)
#                 PD     +0.0000 / -0.0002 / +0.0002 / -0.0001
#                 fired  0.05..0.06%
#   s7 vs base    plain  +0.0005 / +0.0005 / +0.0006 / +0.0006  (CI +-0.0003..4)
#                 PD     +0.0003 / +0.0003 / +0.0004 / +0.0004
#                 fired  0.03..0.04%
#   r5s7 vs r5    plain  +0.0005 / +0.0005 / +0.0006 / +0.0006
#                 PD     +0.0003 / +0.0003 / +0.0004 / +0.0004
#
# r5: non-inferior 4/4 (ew a win), the second seed of the shipped default.
# s7: a plain win 4/4, every cell CI-clear, PD a win 4/4; it stacks on r5
# unchanged.  Every divergent board is the jumper's new seven-card jump
# (the rest is empty; ~50 a cell are 2D over 1C).  Plain by HCP, a cell:
# 0-1 HCP 25 bd, +18 / +4 / +26 / +13 (PD +2 / -13 / +5 / -7); 2-4 HCP
# ~260 bd, +363 / +370 / +429 / +469.  Hiding the seven from advancer's
# reading kept the jumps' gain and removed pueue 75's advancer loss.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-weak-jump-seven-hidden.sh RESULTS_DIR}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence'
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

R5='--ns-weak-jump-overcall-points 4 --ns-weak-jump-overcall-read-points 5'
log "=== weak-jump-seven-hidden A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    # The defaults before b4756521 and the seven-card flip.
    arm base "$vul" --ns-weak-jump-overcall-points 5 --ns-weak-jump-overcall-read-points 5 --no-ns-weak-jump-seven-card
    # shellcheck disable=SC2086
    arm r5 "$vul" $R5 --no-ns-weak-jump-seven-card
    arm s7 "$vul" --ns-weak-jump-overcall-points 5 --ns-weak-jump-overcall-read-points 5
    # shellcheck disable=SC2086
    arm r5s7 "$vul" $R5
    for pair in "r5 base" "s7 base" "r5s7 r5"; do
        set -- $pair
        gatepair "$1" "$2" "$vul" theirs \
            || log "isolation gate $1 vs $2 ($vul) FAILED, scoring anyway"
        diffpair "$1" "$2" "$vul"
    done
done
log "=== weak-jump-seven-hidden A/B done"
