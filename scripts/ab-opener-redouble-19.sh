#!/bin/sh
# ab-opener-redouble-19.sh — opener's redouble of the reopening double on
# 19 HCP (`decision.instinct.opener_redouble`, default off), on the ladder
# arm, vs BBA, four cells, plain DD + perfect defense from one solve.  Arms
# are sequential and share one persistent fresh seed.  The follow-up to
# `ab-opener-redouble.sh`, asked for by jdh8 on 2026-12-23.
#
#   BOARDS=3276800 scripts/queue-ab.sh opener-redouble-19 \
#       scripts/ab-opener-redouble-19.sh ab-results/opener-redouble-19
#
#   base  … (the default: opener passes the double)
#   x19   … --ns-opener-redouble 19
#
# Why.  `x18` (1,638,400 boards a cell) won plain in three cells and was
# non-inferior at ns, PD flat; the knob stayed `None`.  On that seed 18 HCP
# alone was 358 boards, +193 plain / -123 PD IMPs, and 19 or more 475
# boards, +1,073 / +224.  That split was read off the seed, so it owes a
# fresh one.  No code changes: the knob is the HCP floor.
#
# Prediction (from the x18 seed's 19+ boards, not an upper bound): x19
# fires on about 0.007% of boards (about 240 a cell at 3,276,800),
# +0.00016 plain / +0.00003 PD IMPs/board; the plain half-width at that
# size is about 0.00008, so a 4/4 plain win is likely only if the split
# holds.
#
# PRE-REGISTERED (2026-12-23, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - x19 wins plain 4/4, or is plain non-inferior 4/4 with a PD win 4/4 ->
#     `Some(19)` is proposed to jdh8.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior without either -> the knob stays `None`, a
#     recorded opt-in, and the HCP floor closes; partner's calls after the
#     redouble (the `3NT` jump on a hand that passed the opening, the pull
#     of opener's double of their runout) are the remaining follow-up.
#   - A plain loss in any cell -> the knob stays `None`, and the worst
#     boards are traced by class first.
# Read first: fired per cell, and that every divergent board parts where
# x19 redoubles and base passes, after `P* 1x - - (X)` on 19 HCP or more
# (check `off_call != '-'`).  In the jsonl the calls after the redouble run
# LHO, partner, the doubler.  Break down by cell, by HCP, by the opening and
# opener's length in it (three or four cards against five or more), by
# whether the redouble was passed out (the x18 seed's whole plain gain:
# 216 boards, +1,402 / -117), by LHO's call over it, and by partner's
# calls after it.
#
# MEASURED 2026-12-23 at d4c43b7c (pueue 13 `opener-redouble-19`,
# SEED_BASE=1797980845978641839, 3276800 bd/arm/vul).  IMPs/board +- 95%;
# fired = divergent boards:
#   pair        cell  fired  plain DD            PD                  verdicts
#   x19 - base  none  222    +0.00012 +-0.00006  -0.00001 +-0.00005  win / non-inf
#   x19 - base  ns    209    +0.00012 +-0.00008  +0.00007 +-0.00005  win / win
#   x19 - base  ew    194    +0.00013 +-0.00006  -0.00003 +-0.00006  win / non-inf
#   x19 - base  both  200    +0.00019 +-0.00008  +0.00006 +-0.00006  win / win
# Read first held: x19 redoubles and base passes on all 825 divergent
# boards, after `P* 1x - - (X)` on 19 HCP or more.  The whole plain gain is
# the redouble passed out (202 boards, +1792 plain / -126 PD; the rest +17
# / +414), as on the x18 seed.  x19 wins plain 4/4: Some(19) is proposed
# to jdh8.
# Breakdowns: docs/ml-opt-out/ladder-doubles.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-opener-redouble-19.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== opener-redouble-19 A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm x19 "$vul" --our-floor american-instinct --ns-opener-redouble 19
    diffpair x19 base "$vul"
done
log "=== opener-redouble-19 A/B done"
