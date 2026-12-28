#!/bin/sh
# ab-overcall-notrump-advance.sh — the natural notrump advance of partner's
# two- or three-level overcall (`decision.instinct.overcall_notrump_advance`,
# default off), alone and under each overcall ceiling
# (`decision.instinct.overcall_ceiling`, default 16), on the ladder arm, vs
# BBA, four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh overcall-notrump-advance \
#       scripts/ab-overcall-notrump-advance.sh ab-results/overcall-notrump-advance
#
#   base   … --ns-overcall-ceiling 16
#   a8     … --ns-overcall-ceiling 16 --ns-overcall-notrump-advance 8
#   c18    … --ns-overcall-ceiling 18
#   c18a8  … --ns-overcall-ceiling 18 --ns-overcall-notrump-advance 8
#   c20    … --ns-overcall-ceiling 20
#   c20a8  … --ns-overcall-ceiling 20 --ns-overcall-notrump-advance 8
#
# Why.  `(1♥) - - 2♦ - -` passed out on `AKJT.9842.63.Q82` facing
# `Q5.K7.AKQT52.K63`.  The ladder advances an overcall by raising, in a
# new suit or with the cue; it has no notrump advance, so values with no
# fit pass.  A/B `overcall-ceiling` measured the higher ceiling without
# any continuation of its own.  In its first two cells (none, ns;
# 1,638,400 boards each, interim, read before that run finished) `c18 -
# base` parted on 8,671 boards, +6,701 plain IMPs, and the one losing
# class was the overcall passed out: 2,193 boards, -1,156 plain.  Partner
# held 8 HCP or more on 586 of them, -2,033; on 188 of those (-978) base's
# double was passed for penalty, which no advance recovers, leaving 398
# boards, -1,055.  This run prices the advance so the ceilings compete
# with their continuation.  docs/ml-opt-out/fourth-seat-overcalls.md.
#
# The knob at 8: over a two-level overcall `2NT` on 8 to 12 HCP and `3NT`
# on 13; over a three-level overcall `3NT` on 10; a stopper in every suit
# they bid, at most two cards in partner's major.  The overcaller answers
# `2NT` with `3NT` on 15 points, three of a six-card suit below that.
#
# No prediction: the trace bounds the loss the advance could recover (398
# boards, -1,055 plain in two cells of `c18`, about +0.0003 IMPs/board),
# not what bidding notrump on every such hand costs.
#
# PRE-REGISTERED (2026-12-28, before any number of this run is read; the
# agent's proposal, jdh8 may replace it before the read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md);
# against BBA a PD loss is recorded and is no veto.  A scorer's verdict is
# its worst cell.
#   - The advance, per ceiling N in 16 / 18 / 20 (diffs `a8 - base`,
#     `c18a8 - c18`, `c20a8 - c20`): it goes with ceiling N if the pair
#     wins plain 4/4.  A pair that loses plain in any cell owes a trace by
#     class first (2NT passed, 2NT raised to 3NT, the direct 3NT over a
#     two-level overcall, 3NT over a three-level overcall; by HCP and by
#     the overcall's suit rank).  Anything else: the advance stays off at
#     that ceiling, a recorded opt-in.
#   - The ceiling: each ceiling enters with the advance if its pair won,
#     without it otherwise, and `overcall-ceiling`'s rule applies to those
#     configurations: 20 is proposed if its configuration wins plain 4/4
#     against `base` and its step over 18's configuration loses plain in no
#     cell; otherwise 18 if its configuration wins plain 4/4; otherwise 16.
#   - `a8 - base` winning plain 4/4 proposes `Some(8)` whatever the ceiling.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`
# (`american()` runs the ladder only in the constructive book, so
# IDENTICAL is expected).
# Read first: fired per cell, and that every board of an advance pair
# parts at our notrump advance or at the overcaller's answer to it.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-overcall-notrump-advance.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== overcall-notrump-advance A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --ns-overcall-ceiling 16
    arm a8 "$vul" --our-floor american-instinct --ns-overcall-ceiling 16 --ns-overcall-notrump-advance 8
    arm c18 "$vul" --our-floor american-instinct --ns-overcall-ceiling 18
    arm c18a8 "$vul" --our-floor american-instinct --ns-overcall-ceiling 18 --ns-overcall-notrump-advance 8
    arm c20 "$vul" --our-floor american-instinct --ns-overcall-ceiling 20
    arm c20a8 "$vul" --our-floor american-instinct --ns-overcall-ceiling 20 --ns-overcall-notrump-advance 8
    diffpair a8 base "$vul"
    diffpair c18a8 c18 "$vul"
    diffpair c20a8 c20 "$vul"
    diffpair c18a8 base "$vul"
    diffpair c20a8 base "$vul"
    diffpair c20a8 c18a8 "$vul"
done
log "=== overcall-notrump-advance A/B done"
