#!/bin/sh
# ab-notrump-overcall-raise-doubled.sh — the point-count raise to three of
# partner's overcall of their `1NT` once RHO doubles it
# (`decision.instinct.notrump_overcall_raise_doubled`, default on), on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one
# solve.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh notrump-overcall-raise-doubled \
#       scripts/ab-notrump-overcall-raise-doubled.sh \
#       ab-results/notrump-overcall-raise-doubled
#
#   base  … (the default: three-card support and 10 points raise to three)
#   pass  … --ns-no-notrump-overcall-raise-doubled
#
# Why.  `(1NT) 2♥ (X) 3♥` on `K542.865.A43.K92`.  RHO's double of the
# overcall is one more live bid to the ladder's raise ladder, so the hand
# that would have passed `(1NT) 2♥ (-)` bids three, into the doubler.  At
# the anchor `4b21316e` (409,600 boards, cells none and both) the ladder
# raises there where the net passes on 126 boards, +252 plain / +760 PD
# IMPs for the net (none 62, +48 / +279; both 64, +204 / +481); by HCP 10
# is 72 boards (+220 / +506) and 11 is 30 (+37 / +133).  The net passes
# and then bids on some of them; `pass` only passes, so the trace is an
# upper bound.
#
# Prediction (upper bound): pass +0.0006 plain / +0.0019 PD IMPs/board,
# more at both than at none; the plain half-width is about 0.0003.
#
# PRE-REGISTERED (2026-12-26, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - pass wins plain 4/4 -> `false` is proposed to jdh8.
#   - Otherwise, pass is plain non-inferior 4/4 and wins PD 4/4 -> `false`
#     is proposed on the guard, the plain gain not established.
#   - Otherwise the knob stays `true`; a plain loss in any cell owes a
#     trace of the worst boards by class first.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts at
# advancer's call over `P* (1NT) 2x (X)`, base three of partner's suit
# and the arm pass (`on_call == '-'`).  Break down by cell, by HCP (10 /
# 11 / 12+), by partner's suit (major / minor), by our length in it (3 /
# 4+), and by how base's auction ended (three of the suit doubled or not,
# they bid on).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-notrump-overcall-raise-doubled.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== notrump-overcall-raise-doubled A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm pass "$vul" --our-floor american-instinct --ns-no-notrump-overcall-raise-doubled
    diffpair pass base "$vul"
done
log "=== notrump-overcall-raise-doubled A/B done"
