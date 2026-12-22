#!/bin/sh
# ab-opener-redouble.sh — opener's redouble of the reopening double on 18
# HCP (`decision.instinct.opener_redouble`, default off), on the ladder arm,
# vs BBA, four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh opener-redouble \
#       scripts/ab-opener-redouble.sh ab-results/opener-redouble
#
#   base  … (the default: opener passes the double)
#   x18   … --ns-opener-redouble 18
#
# Why.  `1♦ - - (X) XX` on `AQ4.K3.AQJ84.Q52`.  At the anchor `f2627ded`
# (409,600 boards, cells none and both) the net redoubles where the ladder
# passes on 89 boards on 18 HCP or more, +147 plain / +217 PD IMPs for the
# net (46 at both, +85 / +94; 43 at none, +62 / +123), and on six more on
# 17.  The
# knob authors the redouble alone: it carries no reading (the reader takes
# no count from a redouble, so `american()` cannot move), and opener's
# next call and partner's answer are the ladder's as they stand.  The net
# plays its own continuations, so the trace is an upper bound and the
# continuations are where a loss would sit.
#
# Prediction (upper bound): x18 fires on about 0.02% of boards (about 400
# a cell at 1,638,400), +0.0004 plain / +0.0005 PD IMPs/board; the plain
# half-width is about 0.0002, so a win is not assured even if the trace
# holds.
#
# PRE-REGISTERED (2026-12-22, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - x18 wins plain 4/4, or is plain non-inferior 4/4 with a PD win 4/4 ->
#     `Some(18)` is proposed to jdh8.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior without either -> the knob stays `None`, a
#     recorded opt-in; the continuations (opener's second call, partner's
#     answer, a reading) are offered as the follow-up if the per-board
#     gain is positive.
#   - A plain loss in any cell -> the knob stays `None`, and the worst
#     boards are traced by class first (who bid next, whether the redouble
#     was left in).
# Read first: fired per cell, and that every divergent board parts where
# x18 redoubles and base passes, after `P* 1x - - (X)` on 18 HCP or more
# (check `off_call != '-'`: a six-card rebid sits below the redouble).
# Break down by cell, by HCP, by the next three calls after the redouble,
# and by how x18's auction ended (the opening redoubled, ours higher,
# theirs undoubled / doubled).
#
# MEASURED 2026-12-23 at 0e9c1545 (the queue snapshot of the authoring
# commit; pueue 6 `opener-redouble`, SEED_BASE=1797951452041709751,
# 1638400 bd/arm/vul).  IMPs/board +- 95%:
#   pair        cell  fired  plain DD            PD                  verdicts
#   x18 - base  none  215    +0.00020 +-0.00012  +0.00004 +-0.00011  win / non-inf
#   x18 - base  ns    212    +0.00014 +-0.00015  +0.00006 +-0.00011  non-inf / non-inf
#   x18 - base  ew    199    +0.00024 +-0.00013  -0.00004 +-0.00012  win / non-inf
#   x18 - base  both  207    +0.00020 +-0.00015  +0.00000 +-0.00012  win / non-inf
# Read first held: x18 redoubles and base passes on all 833 divergent
# boards.  Fired at half the predicted rate.  The whole plain gain is the
# redouble passed out (216 boards, +1402 plain / -117 PD); the rest is
# -136 / +218.  Plain non-inferior without a 4/4 win on either scorer:
# the knob stays None, a recorded opt-in; the follow-up (a 19-HCP or
# five-card form, partner's calls after the redouble) is offered.
# Breakdowns: docs/ml-opt-out/ladder-doubles.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-opener-redouble.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== opener-redouble A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm x18 "$vul" --our-floor american-instinct --ns-opener-redouble 18
    diffpair x18 base "$vul"
done
log "=== opener-redouble A/B done"
