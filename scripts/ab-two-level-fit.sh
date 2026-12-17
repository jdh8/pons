#!/bin/sh
# ab-two-level-fit.sh — the advancer's raise of partner's one-level overcall
# to two on known trumps, whatever the points, once RHO bids at the two
# level or doubles (`decision.instinct.two_level_fit`, default off), on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh two-level-fit \
#       scripts/ab-two-level-fit.sh ab-results/two-level-fit
#
#   base  … (the knob off, the default)
#   t9    … --ns-two-level-fit 9   (four cards opposite the overcall)
#
# Why.  At the anchor `b8a0adab` (net minus ladder, 409,600 boards, none
# and both) the advancer holds four cards in partner's one-level overcall
# suit and under 6 HCP, the ladder passes (its two-level raise asks six
# points) and the net raises.  By RHO's call, the net's raise to two /
# its jump to three:
#   RHO bid at the two level  149 boards +424 / +326,  93 +311 / +228
#   RHO doubled               154        +231 / +151,  35  +54 /  +18
#   RHO bid at the one level   70         -19 /  -62, 117  +34 /  -28
#   RHO passed                 62         -50 /  -61,  46   -2 /  -30
# The rule takes the first two rows: 431 boards, +1,020 plain / +723 PD
# IMPs, 303 of them at the two level, +655 / +477.  Both vulnerabilities
# gain (RHO's bid, to two: none 77 boards +215 / +175, both 72, +209 /
# +151).  docs/ml-opt-out/two-level-fit.md.
#
# Prediction, an upper bound (a trace of the net's raises where the ladder
# passes; the rule also raises where the net passes, untraced, and the ns
# and ew cells were not traced): t9 at most +0.0016 plain / +0.0012 PD IMPs
# a board on 0.07% of boards from the hands the net raises to two, and up
# to +0.0025 / +0.0018 on 0.11% if two earns what the net's jump to three
# does.  Expect about half.
#
# PRE-REGISTERED (2026-12-17, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - t9 a plain win in all four cells -> proposed to jdh8 as the default.
#     The flip is his and owes `scripts/smoke-identity.sh … default`; if
#     `american()` moves there, the `american()` pair decides the default
#     and a ladder-only win goes on the flip ledger (docs/ml-opt-out.md §6).
#   - Plain non-inferior in every cell without four wins -> the knob stays
#     `None`; a win in the cells of one class only (RHO's bid, or RHO's
#     double) is a follow-up that splits the rule, not a flip.
#   - A plain loss in any cell owes a trace of the worst boards by class
#     first (the usual culprits: the overcaller's game or three-level bid
#     over a raise it reads as six points, their penalty double, the raise
#     over RHO's double running into the advance the doubler wanted).
# Read first: fired per cell, and that every divergent board parts where
# the arm bids two of partner's one-level overcall suit and base passes, at
# the advancer's first turn after RHO's two-level bid or double.  Break
# down by cell, by RHO (raise / new suit / double), by our length, by HCP,
# by major / minor, by what the overcaller did next (pass / three / game)
# and by the final contract (two of the suit, ours higher, theirs,
# doubled).
#
# MEASURED 2026-12-17 at f55829b6 (pueue 5 `two-level-fit`,
# SEED_BASE=1797458206388398825, 819200 bd/arm/vul).  IMPs/board +- 95%.
# Every divergent board is in the rule's shape (2,864, +2,099 plain /
# +1,492 PD IMPs).
#   cell  fired  plain DD          PD                verdicts
#   t9 - base
#   none  714    +0.0007 +-0.0004  +0.0005 +-0.0004  win / win
#   ns    717    +0.0004 +-0.0005  +0.0001 +-0.0005  non-inferior / non-inferior
#   ew    719    +0.0010 +-0.0005  +0.0008 +-0.0005  win / win
#   both  714    +0.0006 +-0.0005  +0.0003 +-0.0005  win / non-inferior
# By RHO: a two-level bid 1,462 boards +1,763 / +1,474 IMPs, a plain and PD
# win at none, ew and both; a double 1,402 +336 / +18, no win in any cell.
# VERDICT.  Three plain wins and a non-inferior ns cell are not four wins:
# the knob stays `None`.  The gain is one class (RHO's bid), so the rule is
# split and the bid half re-measured on a fresh seed.  Breakdown:
# docs/ml-opt-out/two-level-fit.md.
# SPLIT 2026-12-17: the raise over RHO's double moved to
# `two_level_fit_doubled`, so the arm as measured is both flags at 9 and the
# runner below passes both.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-two-level-fit.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== two-level-fit A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm t9 "$vul" --our-floor american-instinct --ns-two-level-fit 9 \
        --ns-two-level-fit-doubled 9
    diffpair t9 base "$vul"
done
log "=== two-level-fit A/B done"
