#!/bin/sh
# ab-balancing-over-notrump-rebid.sh — the vulnerable two-level overcall in
# the pass-out seat over opener's `1NT` rebid: how many cards
# (`decision.instinct.balancing_overcall_over_notrump_rebid_vulnerable`,
# default off)?  Ladder arm, vs BBA, the two cells where we are vulnerable,
# plain DD + perfect defense from one solve.  Arms are sequential and share
# one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh balancing-over-notrump-rebid \
#       scripts/ab-balancing-over-notrump-rebid.sh \
#       ab-results/balancing-over-notrump-rebid
#
#   base  … (the default: any five-card suit on 10 points)
#   l6    … --ns-balancing-overcall-over-notrump-rebid-vulnerable 6
#
# Why.  `(1♣) - (1♥) - (1NT) - - 2♦` on `T52.A63.AQJ73.J9`, vulnerable.  At
# the anchor `4f8f485a` (snapshot `ab-results/anchor/2026-12-27-5e95bcf0`,
# 204,800 boards a cell) the ladder bids a five-card suit at the two level
# after `P* (1x) - (1y) - (1NT) - -` where the net passes on 210 boards at
# both, +242 plain / +845 PD IMPs for the net (a minor 134, +168 / +516; a
# major 76, +74 / +329; 8-9 HCP 27, -17 / +79; 10-11 HCP 139, +227 / +612;
# 12-13 HCP 44, +32 / +154).  Every one is exactly five cards.  At none no
# board parts there.  It is the sibling of
# `balancing_overcall_over_notrump_vulnerable` (their `1NT` opening,
# default 6 since 2026-12-23) one round later: they have shown two suits
# and a balanced minimum, and partner could not act twice.
#
# Cells.  None and ew do not move and are not run.
#
# Prediction (upper bound): l6 fires on about 0.10% of boards, +0.0012
# plain / +0.0041 PD IMPs/board.
#
# PRE-REGISTERED (2026-12-30, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - l6 wins plain 2/2 -> `Some(6)` is proposed to jdh8.
#   - l6 is plain non-inferior 2/2 and wins PD 2/2 -> `Some(6)` is proposed
#     on the guard, the plain gain not established (the route
#     `overcall_raise_fit_support` took).
#   - Otherwise the knob stays `None`, a recorded opt-in; a plain loss in
#     either cell owes a trace of the worst boards by class first.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts in the
# pass-out seat after `P* (1x) - (1y) - (1NT) - -`, base a two-level suit
# bid on five cards and the arm a pass.  Break down by cell, by the suit
# bid (minor / major), by HCP (8-9 / 10-11 / 12+), by their two suits, and
# by how base's auction ended (the overcall passed out, they bid on, we
# were doubled).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-balancing-over-notrump-rebid.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-ns both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== balancing-over-notrump-rebid A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm l6 "$vul" --our-floor american-instinct --ns-balancing-overcall-over-notrump-rebid-vulnerable 6
    diffpair l6 base "$vul"
done
log "=== balancing-over-notrump-rebid A/B done"
