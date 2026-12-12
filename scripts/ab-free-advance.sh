#!/bin/sh
# ab-free-advance.sh — the ladder's free advance of partner's takeout double
# over RHO's one-level bid (`decision.instinct.free_advance`) on the ladder
# arm, vs BBA, four cells, plain DD + perfect defense from one solve.  Arms
# are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh free-advance \
#       scripts/ab-free-advance.sh ab-results/free-advance
#
#   base  … --our-floor american-instinct   (the overcall rule: 8 / 10 points)
#   f6    … --ns-free-advance 6
#   f4    … --ns-free-advance 4
#   f0    … --ns-free-advance 0
#
# Why.  docs/ml-opt-out/free-advance.md (anchor `f5237c0c`): over
# `P* (1x) X (1y)` and `P* (1x) X (1NT)` (also after a balancing double) the
# net bids a suit at the cheapest level where the ladder passes on 584
# boards of 409,600, +884 plain / +810 PD IMPs; 482 of them on five or more
# cards, +719 / +737 (four cards: 101, +164 / +77, left alone).  By the
# bidder's HCP on the 482 (boards, plain / PD): 8+: 78, +140 / +181; 6-7:
# 113, +206 / +203; 4-5: 171, +188 / +129; 0-3: 120, +185 / +224.  By
# vulnerability: none 244, +450 / +454; both 238, +269 / +283.  The trace
# sees only the boards where the net chose to bid and the net's own
# continuations, so it sizes the arms and is no verdict.
#
# PRE-REGISTERED (2026-12-12, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md);
# against BBA a PD loss is recorded and is no veto.  Each arm is read
# against base, and each step against the narrower arm (`f4 - f6`,
# `f0 - f4`).
#   - An arm that wins plain in all four cells is proposed to jdh8 as the
#     default; of several, the widest whose step over the narrower one is
#     not a plain loss in any cell.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior without a 4/4 win -> the knob stays `None`,
#     recorded as flat.
#   - A plain loss in any cell -> stays `None`; trace the worst boards first
#     (the doubler raising a bust on his own count, a strong doubler passing
#     a bid he now reads as weak, our bid pushing them into a making game).
# Read first: fired per cell, and that every divergent board parts at the
# arm's suit bid over `P* (1x) X (1y)` where the other arm passes (or bids
# something else).  Break down by cell, by RHO's bid (suit / 1NT), by our
# level, by the bidder's HCP, and by what followed (the bid stood, the
# doubler raised, they bid on, they doubled).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-free-advance.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== free-advance A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm f6 "$vul" --our-floor american-instinct --ns-free-advance 6
    arm f4 "$vul" --our-floor american-instinct --ns-free-advance 4
    arm f0 "$vul" --our-floor american-instinct --ns-free-advance 0
    diffpair f6 base "$vul"
    diffpair f4 base "$vul"
    diffpair f0 base "$vul"
    diffpair f4 f6 "$vul"
    diffpair f0 f4 "$vul"
done
log "=== free-advance A/B done"
