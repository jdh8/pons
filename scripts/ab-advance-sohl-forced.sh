#!/bin/sh
# ab-advance-sohl-forced.sh — advancer of our takeout double of a weak two
# passes only with a trump stack (`defense.advance_sohl_forced`, opt-in), vs
# BBA, four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh advance-sohl-forced \
#       scripts/ab-advance-sohl-forced.sh ab-results/advance-sohl-forced
#
# Why.  Lead 8 of the BBA anchor `bc64fc7a` (docs/bba-gap-campaign.md): at
# `2♠ X -` advancer passes where BBA bids `2NT`, 110 rows on 60 deals, -639
# plain / +118 PD.  Traced 2026-11-29: every pass is the catch-all `0+ HCP`
# of the Sohl table, which is the `1NT (2x)` responder's, so the weak hand
# without a five-card suit (or under 6 HCP) converts partner's takeout
# double, holding one to three spades and often four hearts.
#
#   base    the default
#   forced  --ns-advance-sohl-forced: a trump stack (4+ of theirs, two top
#           honors, 6+ HCP) sits; every other hand left over relays `2NT`;
#           over `2NT - 3♣` a four-card unbid major bids it
#
# Over (2♦), (2♥) and (2♠).  The gate is `theirs`.  Verdict per
# docs/measurement.md: plain DD is the verdict, PD the guard (against BBA a
# PD loss is recorded, not a veto); delta = 0.002 IMPs/board.  The PD side
# of lead 8 is positive (the converted double scores under perfect
# defense), so read the PD column beside plain.
#
# MEASURED 2026-11-30 (pueue 63, sha 0c2eb94d; seed 1796003024741343831;
# 1,638,400 bd/cell).  IMPs/board none / ns / ew / both, 95% CI about ±0.001:
#
#   forced vs base  plain +0.0004 / +0.0052 / -0.0049 / +0.0024  (ew LOSS)
#                   PD    -0.0131 / -0.0052 / -0.0209 / -0.0108  (loss 4/4)
#                   fired 6899 / 4550 / 6688 / 4598 (0.28-0.42%)
#
# Every divergence is the `2NT` relay where base passed (the converted
# double).  Split by the weak two's seat (plain / PD IMPs, rows):
#
#   first and second seat   plain positive in every cell, +0.0018 to +0.0038
#                           IMPs/board; PD negative in every cell
#   third seat              none -5,526 / -13,858 (3,247 rows)
#                           ns   +2,435 /  -1,872 (1,232)
#                           ew  -11,818 / -20,773 (3,168)
#                           both +1,047 /  -4,082 (1,213)
#
# The loss is BBA's third-seat weak two when we are not vulnerable: BBA opens
# it nearly three times as often there, and the light ones are the ones to
# convert.  A PD loss this size is the forced relay landing in a partscore
# that PD then doubles, against a base that already sits in a doubled
# contract.  Verdict: LOSS, stays opt-in.  A seat gate (forced except over a
# third-seat opening) is a proposal for jdh8, not authored.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
# RETIRED 2026-12-01: the ungated forced arm is gone.  `advance_sohl_forced`
# is now the third-seat-gated form, default on (`ab-advance-sohl-seat.sh`).
# To reproduce this run, check out 0c2eb94d.
echo "ab-advance-sohl-forced.sh: retired 2026-12-01; check out 0c2eb94d" >&2
exit 1
R=${1:?usage: ab-advance-sohl-forced.sh RESULTS_DIR}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence'
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== advance-sohl-forced A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul"
    arm forced "$vul" --ns-advance-sohl-forced
    gatepair forced base "$vul" theirs \
        || log "isolation gate forced vs base ($vul) FAILED, scoring anyway"
    diffpair forced base "$vul"
done
log "=== advance-sohl-forced A/B done"
