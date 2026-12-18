#!/bin/sh
# ab-advance-one-level.sh — the advancer's new suit at the one level over
# partner's one-level overcall (`decision.instinct.advance_one_level` and
# `advance_one_level_support`, default off), on the ladder arm, vs BBA,
# four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh advance-one-level \
#       scripts/ab-advance-one-level.sh ab-results/advance-one-level
#
#   base  … (the knob off, the default: the advancer passes)
#   o5s1  … --ns-advance-one-level 5 --ns-advance-one-level-support 1
#   o5    … --ns-advance-one-level 5     (at most a doubleton in partner's suit)
#   o4s1  … --ns-advance-one-level 4 --ns-advance-one-level-support 1
#   o4    … --ns-advance-one-level 4
#
# Why.  `(1♦) 1♥ - 1♠`.  `advance_new_suit` (default `Some(0)`) bids at the
# two and three levels only, so a major that still fits under partner's
# one-level overcall has no rule and the advancer passes, 15 HCP or not.
# At the anchor `3b7459de` the net bids one of a major there where the
# ladder passes on 963 boards of 409,600, +1,082 plain / +221 PD IMPs.  By
# length: four cards 429 boards +516 / +132, five or more 534 +566 / +89.
# By length in partner's suit: at most a singleton 427 +760 / +377, a
# doubleton 536 +322 / -156.  The rule bids on 6 HCP; the reader claims four
# cards and no points for the call, as it does for the two-level advance,
# and the overcaller answers with the raise ladder as he does there.
#
# Prediction (the trace counts the net's choices and its own
# continuations, so these are upper bounds): o4 fires on about 0.24% of
# boards, +0.0026 plain / +0.0005 PD IMPs a board; o5 on about 0.13%,
# +0.0014 / +0.0002; o4s1 on about 0.10%, +0.0019 / +0.0009.  The
# overcaller's raise on three cards facing a four-card suit is the named
# risk of the two `o4` arms.
#
# PRE-REGISTERED (2026-12-18, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
# An arm is eligible when it wins plain in all four cells against base.
#   - o4 is proposed to jdh8 as the default if it is eligible and neither
#     step `o4 - o5` nor `o4 - o4s1` is a plain loss in any cell.
#   - Else o5 or o4s1, whichever is eligible with its step from `o5s1` not a
#     plain loss in any cell; if both are, o5 (the five-card advance is the
#     natural treatment).
#   - Else o5s1 if it is eligible.  Else the knob stays `None`.
#   - The flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
#   - A plain loss in any cell of any arm owes a trace of the worst boards
#     by class first.
# Read first: fired per cell, and that every divergent board parts where
# the arm bids one of a major and base passes, at advancer's first turn
# after their one-level opening, partner's one-level overcall and RHO's
# pass.  Break down by cell, by the suit and its length (four / five / six
# or more), by the length in partner's suit, by HCP (6-8 / 9-11 / 12+), by
# the overcaller's answer (pass / raise / own suit / notrump) and by the
# final contract (ours in the new suit, in partner's suit, theirs).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-advance-one-level.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== advance-one-level A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm o5s1 "$vul" --our-floor american-instinct --ns-advance-one-level 5 \
        --ns-advance-one-level-support 1
    arm o5 "$vul" --our-floor american-instinct --ns-advance-one-level 5
    arm o4s1 "$vul" --our-floor american-instinct --ns-advance-one-level 4 \
        --ns-advance-one-level-support 1
    arm o4 "$vul" --our-floor american-instinct --ns-advance-one-level 4
    for on in o5s1 o5 o4s1 o4; do
        diffpair "$on" base "$vul"
    done
    diffpair o5 o5s1 "$vul"
    diffpair o4s1 o5s1 "$vul"
    diffpair o4 o5 "$vul"
    diffpair o4 o4s1 "$vul"
done
log "=== advance-one-level A/B done"
