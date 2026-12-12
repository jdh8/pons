#!/bin/sh
# ab-balancing-double.sh — the ladder's light takeout double in the pass-out
# seat (`decision.instinct.balancing_double`) on the ladder arm, vs BBA, four
# cells, plain DD + perfect defense from one solve.  Arms are sequential and
# share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh balancing-double \
#       scripts/ab-balancing-double.sh ab-results/balancing-double
#
#   base  … --our-floor american-instinct        (the shape double asks 12 HCP)
#   b10   … --ns-balancing-double 10
#   b9    … --ns-balancing-double 9
#   b8    … --ns-balancing-double 8
#
# Why.  docs/ml-opt-out.md §5, "The balancing double" (anchor `f5237c0c`):
# over `P* (1x) - -` the net doubles where the ladder passes on 962 boards of
# 409,600, +869 plain / +235 PD IMPs.  The 643 with at most two cards in
# their suit and three or more in each other suit carry +784 / +437; the
# other 319 carry +85 / -202, so the rule asks that shape.  By the doubler's
# HCP on the 643 (boards, plain / PD): 11: 176, +305 / +212; 10: 143, +245 /
# +168; 9: 164, +99 / -39; 8: 114, +126 / +136; 7: 35, +2 / -53.  The trace
# sees only the boards where the net chose to double and the net's own
# continuations, so it sizes the arms and is no verdict.
#
# PRE-REGISTERED (2026-12-12, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md);
# against BBA a PD loss is recorded and is no veto.  Each arm is read
# against base, and each step against the narrower arm (`b9 - b10`,
# `b8 - b9`).
#   - An arm that wins plain in all four cells is proposed to jdh8 as the
#     default; of several, the widest whose step over the narrower one is
#     not a plain loss in any cell.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior without a 4/4 win -> the knob stays `None`,
#     recorded as flat.
#   - A plain loss in any cell -> stays `None`; trace the worst boards first
#     (the advancer's jump on the old count, opener's redouble, a pass-out
#     we now disturb into their better spot).
# Read first: fired per cell, and that every divergent board parts at the
# arm's double over `P* (1x) - -` where the other arm passes.  Break down by
# cell, by their opening, by the doubler's HCP, and by what followed (the
# advance stood, they bid on, they redoubled, partner passed for penalty).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-balancing-double.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== balancing-double A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm b10 "$vul" --our-floor american-instinct --ns-balancing-double 10
    arm b9 "$vul" --our-floor american-instinct --ns-balancing-double 9
    arm b8 "$vul" --our-floor american-instinct --ns-balancing-double 8
    diffpair b10 base "$vul"
    diffpair b9 base "$vul"
    diffpair b8 base "$vul"
    diffpair b9 b10 "$vul"
    diffpair b8 b9 "$vul"
done
log "=== balancing-double A/B done"
