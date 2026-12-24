#!/bin/sh
# ab-balancing-double-over-three-short.sh — the takeout double after their
# three-level opening is passed round to us, on 12 HCP with a void or
# singleton in their suit (`decision.instinct.balancing_double_over_three =
# Some(12)` with `balancing_double_over_three_shortness` at its default 1),
# on the ladder arm, vs BBA, four cells, plain DD + perfect defense from one
# solve.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh balancing-double-over-three-short \
#       scripts/ab-balancing-double-over-three-short.sh \
#       ab-results/balancing-double-over-three-short
#
#   base  … (the default: `balancing_double_over_three = None`, 15 HCP)
#   t12s  … --ns-balancing-double-over-three 12
#
# Why.  A/B `balancing-double-over-preempt` (2026-12-24, 1,638,400 boards a
# cell, seed 1798065978566990611) read `Some(12)` on any shape double as a
# plain win at none, ns and ew, non-inferior at both, and a PD loss in all
# four cells larger than the plain gain (+2,129 plain / -3,749 PD IMPs on
# 1,698 boards).  Split post hoc by cards in their suit, the void or
# singleton hands are 591 boards, +1,664 / -194 (plain per cell +0.00025
# +-0.00009 none, +0.00025 +-0.00012 ns, +0.00026 +-0.00012 ew, +0.00025
# +-0.00012 both; PD -0.00001 / +0.00001 / -0.00007 / -0.00005), and the
# doubleton hands 1,107 boards, +465 / -3,555 (plain below zero at ns and
# both).  jdh8 held the flip for the short form (2026-12-24).  The split
# was chosen after seeing the numbers, so it is measured again here on a
# fresh seed.
#
# Prediction (from that split, so regressed toward zero): t12s +0.0002
# plain / -0.0000 PD IMPs/board, fired about 150 a cell; the plain
# half-width is about 0.0001.
#
# PRE-REGISTERED (2026-12-24, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - t12s wins plain 4/4 -> `balancing_double_over_three = Some(12)` (with
#     the shortness at 1) is proposed to jdh8.
#   - Otherwise, t12s is plain non-inferior 4/4 and the plain interval of
#     the two runs pooled by cell (this run plus the void-or-singleton
#     boards of `ab-results/balancing-double-over-preempt/diff.t12.vs.base.*.jsonl`)
#     is above zero in every cell -> still proposed, as a recorded
#     trade-off with both runs side by side.
#   - Otherwise the knob stays `None` and the lane closes; a plain loss in
#     any cell owes a trace of the worst boards by class first.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts at the
# double in the pass-out seat after `P* (3x) - -` where base passes
# (check `off_call == '-'`), on 12 to 14 HCP with at most one card in their
# suit.  Break down by cell, by their suit, by HCP, void against
# singleton, and by how the arm's auction ended (ours at each level, theirs
# higher, their preempt doubled and passed out).
#
# MEASURED 2026-12-24 at 93214370 (the queue snapshot, unsigned twin of the
# authoring commit 2e3b172b; pueue 31 `balancing-double-over-three-short`,
# SEED_BASE=1798113852920842832, 1638400 bd/arm/vul).  IMPs/board +- 95%:
#   pair         cell  fired  plain DD            PD                  verdicts
#   t12s - base  none  173    +0.00033 +-0.00010  +0.00001 +-0.00009  win / non-inf
#   t12s - base  ns    175    +0.00025 +-0.00011  -0.00006 +-0.00012  win / non-inf
#   t12s - base  ew    171    +0.00034 +-0.00012  +0.00001 +-0.00011  win / non-inf
#   t12s - base  both  167    +0.00030 +-0.00012  -0.00006 +-0.00012  win / non-inf
# Read first held (686 boards on 241 deals, all the double where base
# passes, 12 to 14 HCP, void or singleton).  Pooled by deal: +1994 +-622
# plain, -176 +-540 PD.  First branch: `Some(12)` with the shortness at 1 is
# proposed to jdh8.  Their preempt doubled and passed out 205, +793 / +0;
# theirs higher 175, +724 / +747; ours at the three level 120, -52 / -645.
# Read block: docs/ml-opt-out/balancing-double.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-balancing-double-over-three-short.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== balancing-double-over-three-short A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm t12s "$vul" --our-floor american-instinct --ns-balancing-double-over-three 12
    diffpair t12s base "$vul"
done
log "=== balancing-double-over-three-short A/B done"
