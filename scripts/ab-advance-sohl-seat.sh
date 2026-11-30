#!/bin/sh
# ab-advance-sohl-seat.sh — the forced Sohl advance of our takeout double of
# a weak two, gated off over a third-seat opening
# (`defense.advance_sohl_forced`, default-on since 2026-12-01; measured as
# the forced knob + `advance_sohl_forced_third_seat = false`),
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
#   base   no forcing (--no-ns-advance-sohl-forced since 2026-12-01; the
#          default until then)
#   gated  the default since 2026-12-01 (measured at 659c5a73 as
#          --ns-advance-sohl-forced --ns-advance-sohl-forced-skip-third-seat)
#
# Fourth-seat weak twos stay forced.  The gate is `theirs`.  Verdict per
# docs/measurement.md: plain DD is the verdict, PD the guard (against BBA a
# PD loss is recorded, not a veto); delta = 0.002 IMPs/board.  Expect a PD
# loss: the relay lands in partscores PD doubles, against a base that sits
# in a doubled contract.
#
# MEASURED 2026-12-01 (pueue 69, sha 659c5a73; seed 1796052485980090212;
# 1,638,400 bd/cell).  IMPs/board none / ns / ew / both:
#
#   gated vs base   plain +0.0030 / +0.0030 / +0.0016 / +0.0010  (win 4/4,
#                   CI ±0.0006-0.0007, every lower bound above 0)
#                   PD    -0.0050 / -0.0044 / -0.0083 / -0.0087  (loss 4/4)
#                   fired 3607 / 3225 / 3469 / 3340 (0.20-0.22%)
#
# Isolation gate passed in every cell.  Split by the weak two's seat (rows,
# plain / PD IMPs): first seat 1700-1921 rows, second 1525-1686, third and
# fourth ZERO; the gate removes the whole third-seat slice, and no
# fourth-seat weak two reached this position.  Plain is positive in both
# seats in every cell.  PD loss as expected (the relay lands in partscores
# PD doubles).  Verdict: plain WIN 4/4 vs BBA; the PD loss is recorded, not
# a veto.  The default flip is jdh8's.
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
    arm base "$vul" --no-ns-advance-sohl-forced
    arm gated "$vul"
    gatepair gated base "$vul" theirs \
        || log "isolation gate gated vs base ($vul) FAILED, scoring anyway"
    diffpair gated base "$vul"
done
log "=== advance-sohl-seat A/B done"
