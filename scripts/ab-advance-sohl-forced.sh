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
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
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
