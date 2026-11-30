#!/bin/sh
# ab-advance-sohl-seat.sh — the forced Sohl advance of our takeout double of
# a weak two, gated off over a third-seat opening
# (`defense.advance_sohl_forced` + `advance_sohl_forced_third_seat = false`),
# vs BBA, four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh advance-sohl-seat \
#       scripts/ab-advance-sohl-seat.sh ab-results/advance-sohl-seat
#
# Why.  The ungated knob lost plain at ew (-0.0049 IMPs/board, pueue 63,
# `scripts/ab-advance-sohl-forced.sh`).  Traced: plain was positive over
# first- and second-seat weak twos in every cell (+0.0018 to +0.0038
# IMPs/board); the whole loss was BBA's light third-seat weak two when we
# are not vulnerable, where converting the double pays.
#
#   base   the default (no forcing)
#   gated  --ns-advance-sohl-forced --ns-advance-sohl-forced-skip-third-seat
#
# Fourth-seat weak twos stay forced.  The gate is `theirs`.  Verdict per
# docs/measurement.md: plain DD is the verdict, PD the guard (against BBA a
# PD loss is recorded, not a veto); delta = 0.002 IMPs/board.  Expect a PD
# loss: the relay lands in partscores PD doubles, against a base that sits
# in a doubled contract.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-advance-sohl-seat.sh RESULTS_DIR}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence'
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== advance-sohl-seat A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul"
    arm gated "$vul" --ns-advance-sohl-forced --ns-advance-sohl-forced-skip-third-seat
    gatepair gated base "$vul" theirs \
        || log "isolation gate gated vs base ($vul) FAILED, scoring anyway"
    diffpair gated base "$vul"
done
log "=== advance-sohl-seat A/B done"
