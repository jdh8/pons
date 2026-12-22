#!/bin/sh
# ab-balancing-over-notrump.sh — the vulnerable two-level overcall of their
# `1NT` opening in the pass-out seat: how many cards
# (`decision.instinct.balancing_overcall_over_notrump_vulnerable`, default
# off)?  Ladder arm, vs BBA, the two cells where we are vulnerable, plain DD
# + perfect defense from one solve.  Arms are sequential and share one
# persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh balancing-over-notrump \
#       scripts/ab-balancing-over-notrump.sh ab-results/balancing-over-notrump
#
#   base  … (the default: any five-card suit on 10 points)
#   l6    … --ns-balancing-overcall-over-notrump-vulnerable 6
#   l7    … --ns-balancing-overcall-over-notrump-vulnerable 7
#
# Why.  `(1NT) - - 2♥` on `K94.AQ954.J82.Q7`, vulnerable.  At the anchor
# `f2627ded` (204,800 boards a cell) the ladder bids where the net passes
# on 383 boards at both, +567 plain / +2,097 PD IMPs for the net: five
# cards 322 boards, +470 / +1,766; six 59, +86 / +305; seven 2.  Every HCP class
# from 9 to 14 gains from the pass, and no suit stands out.  At none the
# ladder's bid gains plain (369 boards, -155 / +1,016 for the net), so the
# knob binds only while we are vulnerable.
#
# Cells.  None and ew do not move and are not run.
#
# Prediction (upper bound): l6 fires on about 0.16% of boards, +0.0023
# plain / +0.0086 PD IMPs/board; the step l7 - l6 on about 0.03%, +0.0004 /
# +0.0015.
#
# PRE-REGISTERED (2026-12-22, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - l6 wins plain in both cells -> `Some(6)` is proposed to jdh8, unless
#     the step l7 - l6 also wins plain in both cells, in which case
#     `Some(7)` is proposed.
#   - l6 does not win plain 2/2 and l7 does -> `Some(7)` is proposed.
#   - Neither wins plain 2/2 -> the knob stays `None`, a recorded opt-in; a
#     plain loss in either cell owes a trace of the worst boards by class
#     first.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts where
# base bids two of a suit and the arm does not, in the pass-out seat after
# `P* (1NT) - -`, vulnerable (report what the arm calls: a double may
# outrank the pass; check `on_call != '-'`).  Break down by cell, by length
# (5 / 6 / 7+), by HCP, by the suit, and by how base's auction ended (ours
# undoubled / doubled, theirs).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-balancing-over-notrump.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-ns both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== balancing-over-notrump A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm l6 "$vul" --our-floor american-instinct \
        --ns-balancing-overcall-over-notrump-vulnerable 6
    arm l7 "$vul" --our-floor american-instinct \
        --ns-balancing-overcall-over-notrump-vulnerable 7
    diffpair l6 base "$vul"
    diffpair l7 base "$vul"
    diffpair l7 l6 "$vul"
done
log "=== balancing-over-notrump A/B done"
