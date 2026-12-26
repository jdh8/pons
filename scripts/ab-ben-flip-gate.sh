#!/bin/sh
# ab-ben-flip-gate.sh — the BEN reading of the ML flip's gate
# (docs/ml-opt-out.md §6, decision 1 of §9): `american_instinct()` with the
# flip ledger's knobs on, against `american()`, vs BEN Tier F, four cells,
# plain DD + perfect defense from one solve.  One paired measurement,
# recorded beside the BBA verdict (scripts/ab-flip-gate.sh), never a veto.
#
#   BOARDS=204800 scripts/queue-ab.sh ben-flip-gate \
#       scripts/ab-ben-flip-gate.sh ab-results/ben-flip-gate
#
#   net     … --our-floor american
#   ladder  … --our-floor american-instinct --ns-three-level-fit 10
#             --ns-three-level-fit-not-vulnerable 9
#
# The BEN fleet.  Unlike the other BEN runners this one is written to run
# unattended: it starts SERVERS (default 16) Tier-F servers itself
# (`scripts/ben-servers.sh start`, which adopts a matching fleet that is
# already up and refuses any other) and, if it started them, stops them
# when it exits, so a queue behind it gets the box back.  A resume restarts
# the fleet from the same checkout and so writes the same manifest.  JOBS is
# the server count, so BOARDS alone sets the sample.  KEEP_FLEET=1 leaves
# the servers up.
#
# Sizing.  A 102,400-board arm took 3.6 to 4.7 hours against 16 servers
# (ab-results/ben-law-raise/log, 2026-11-14), so 204,800 boards a cell is
# about 66 hours for the eight arms.  The floors part on about a quarter of
# boards against BBA; if BEN is alike, the pair's 95% interval is near
# +-0.01 IMPs/board a cell, against a worth of +0.14 against BBA.  Cells
# run none and both first, the two the BBA anchor reads, so a run stopped
# early has the comparable pair.
#
# Why.  BEN is the north star and its series has only ever run the shipping
# arm (docs/ben-gap-campaign.md), so nobody knows what the net floor is
# worth against it.
#
# PRE-REGISTERED (2026-12-26, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  The pair is ladder -
# net; delta = 0.002 IMPs/board; plain DD is the verdict, PD is reported
# beside it; against BEN a PD loss is recorded and is no veto.
#   - The record is the paired worth per cell, plain and PD, beside the BBA
#     figure in docs/ml-opt-out.md §6 and a row in docs/ben-gap-campaign.md.
#     It changes no default and proposes no flip by itself.
#   - ladder non-inferior or winning plain 4/4 would mean the net floor is
#     worth nothing against BEN: reported to jdh8 as a reason to weigh an
#     early flip, with the BBA price beside it.
#   - A worth against BEN above the BBA figure in every cell -> the BEN
#     worklist (the jsonl by first divergent call) is read before the next
#     BBA lane is picked.
# Read first: every shard's note carries one fleet sha256; the divergent
# rate per cell; and the ten largest first-divergent-call buckets against
# the BBA anchor's, to see whether the worth sits in the same lanes.
#
# Resumable; SEED_BASE persists in $R/ben-flip-gate.seed.  Iron rule: do NOT
# rebuild binaries or touch the BEN fleet while this runs.
R=${1:?usage: ab-ben-flip-gate.sh RESULTS_DIR}
SERVERS=${SERVERS:-16}
SHOW=${SHOW:-50}
HERE=$(cd "$(dirname "$0")" && pwd)
if ! curl -s -m 30 "http://localhost:8085/bid?hand=AK97543.K.T3.AK7&seat=N&dealer=N&vul=&ctx=" 2>/dev/null | grep -q '"bid"' \
    && [ "${KEEP_FLEET:-0}" != 1 ]; then
    trap '"$HERE/ben-servers.sh" stop' EXIT
fi
"$HERE/ben-servers.sh" start "$SERVERS" f || exit 1
GENERATOR=ben-gen
JOBS=$SERVERS
VULS=${VULS:-none both ns ew}
. "$HERE/ab-lib.sh"
NOTE=$(ben_note)
SEED_BASE=$(seed_for ben-flip-gate)

log "=== ben-flip-gate start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS, $NOTE"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm net "$vul" -t f --note "$NOTE" --our-floor american
    arm ladder "$vul" -t f --note "$NOTE" --our-floor american-instinct \
        --ns-three-level-fit 10 --ns-three-level-fit-not-vulnerable 9
    diffpair ladder net "$vul"
done
log "=== ben-flip-gate done"
