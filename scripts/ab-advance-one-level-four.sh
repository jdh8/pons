#!/bin/sh
# ab-advance-one-level-four.sh — the four-card one-level advance with
# shortness in partner's suit
# (`decision.instinct.advance_one_level_four_support`, default off), on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh advance-one-level-four \
#       scripts/ab-advance-one-level-four.sh ab-results/advance-one-level-four
#
#   base  … (the default since 2026-12-19: `advance_one_level = Some(5)`,
#           at most a doubleton in partner's suit)
#   f1    … --ns-advance-one-level-four-support 1
#           (also a four-card major, with at most a singleton)
#
# Why.  `(1♦) 1♥ - 1♠` on four spades and a singleton heart.  A/B
# `advance-one-level` (2026-12-19, seed 1797594050069058414) split the step
# from five cards to four into two classes of opposite sign: four cards with
# a doubleton in partner's suit 3,071 boards, -800 plain / -5,777 PD IMPs;
# four cards with at most a singleton 1,438 boards, +1,698 / +40, its own
# pre-registered step `o4s1 - o5s1` (plain win 4/4: +0.0005 / +0.0006 /
# +0.0004 / +0.0006; PD non-inferior 4/4).  jdh8 flipped `Some(5)` and asked
# for the good half as its own knob.  Unlike that arm, the four-card rule
# here sits below the two-level new-suit advance, so it bids only where the
# ladder passed: in `o4s1` the four-card spade ahead of a six-card or longer
# minor was 72 boards at -181 plain, ahead of a five-card minor 34 at +78.
#
# Prediction: f1 fires on about 0.04% of boards, about 330 a cell; +0.0005
# plain / +0.0000 PD IMPs a board, the step's read plus about +100 IMPs in
# all from yielding to the two-level advance.  A replication of a
# pre-registered step, so regression toward zero should be small.
#
# PRE-REGISTERED (2026-12-19, before any number is read; agreed with jdh8).
# delta = 0.002 IMPs/board; plain DD is the verdict, PD the guard
# (docs/measurement.md); against BBA a PD loss is recorded and is no veto.
# A scorer's verdict is its worst cell.
#   - f1 wins plain in all four cells -> `Some(1)` is proposed to jdh8 as
#     the default.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - Anything else -> the knob stays `None`; a plain loss in any cell owes
#     a trace of the worst boards by class first.
# Read first: fired per cell, and that on every divergent board f1 bids one
# of a major on exactly four cards with at most a singleton in partner's
# suit and base PASSES (check `off_call != '-'` before anything else: the
# last run's rule outranked a call the note said it did not).  Break down
# by cell, by the suit, by the length in partner's suit (void / singleton),
# by HCP (6-8 / 9-11 / 12+), by the overcaller's answer (pass / raise / own
# suit / notrump) and by the final contract.
#
# MEASURED 2026-12-20 at bcf35aa6 (unsigned twin of eec6c676; pueue 11
# `advance-one-level-four`, SEED_BASE=1797698558683193080, 819200
# bd/arm/vul).  IMPs/board +- 95%.  f1 - base:
#   cell  fired  plain DD          PD                verdicts
#   none   303   +0.0004 +-0.0002  -0.0002 +-0.0002  win / non-inferior
#   ns     303   +0.0003 +-0.0002  -0.0004 +-0.0003  win / loss
#   ew     312   +0.0003 +-0.0002  -0.0004 +-0.0003  win / loss
#   both   301   +0.0001 +-0.0003  -0.0006 +-0.0003  non-inferior / loss
# Read first held on all 1,219 divergent boards.  Plain 3/4 is short of the
# rule: the knob stays None.  Breakdowns: docs/ml-opt-out/advance-new-suit.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-advance-one-level-four.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== advance-one-level-four A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm f1 "$vul" --our-floor american-instinct \
        --ns-advance-one-level-four-support 1
    diffpair f1 base "$vul"
done
log "=== advance-one-level-four A/B done"
