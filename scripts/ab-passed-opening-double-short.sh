#!/bin/sh
# ab-passed-opening-double-short.sh — the passed-opening double on a void or
# singleton in their suit at the two level, spared the vulnerable high
# floor (`decision.instinct.passed_opening_double_high_floor_short =
# Some(1)`), on the ladder arm, vs BBA, the two cells where we are
# vulnerable, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=3276800 scripts/queue-ab.sh passed-opening-double-short \
#       scripts/ab-passed-opening-double-short.sh ab-results/passed-opening-double-short
#
#   base  … (the defaults since 2026-12-21: the length cap `Some(3)` and
#           the vulnerable high floor `Some(20)`)
#   s1    … --ns-passed-opening-double-high-floor-short 1
#
# Why.  `1♣ - - (X) - (2♥) - - X` by a vulnerable opener on 18-19 HCP and a
# singleton heart.  The vulnerable floor of 20 bars it.  In A/B
# `passed-opening-double-joint` (read 2026-12-21, seed 1797728865604331322,
# 3,276,800 a cell) the floor won plain 2/2, but on a void or singleton in
# their suit at the two level it lost: 530 boards, -1,157 plain / -385 PD
# IMPs (ns 260, -518 / -171; both 270, -639 / -214).  The singleton lost
# plain on the two earlier seeds as well.  At the three level the short
# holdings gained under the floor (208 boards, +83 / +706), so the exception
# is the two level only.  jdh8 asked for it authored (2026-12-21).  The cut
# was chosen after reading those numbers, hence a fresh seed.
#
# Cells.  The exception lifts only the high floor, which at the defaults
# exists only while we are vulnerable, so none and ew do not move and are
# not run.
#
# Prediction.  s1 fires on about 0.008% of boards (about 265 a cell),
# +0.00016 plain at ns and +0.00020 at both, +0.00005 / +0.00007 PD, less
# whatever regresses.  The plain half-width at this density is about
# 0.00005.
#
# PRE-REGISTERED (2026-12-21, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - s1 wins plain in both cells -> `Some(1)` is proposed to jdh8 as the
#     default.  The flip is his and owes `scripts/smoke-identity.sh …
#     default`.
#   - Anything else -> the knob stays `None` and the lane closes as a
#     recorded opt-in; a plain loss in either cell owes a trace of the worst
#     boards by class first.
# Read first: fired per cell, and that every divergent board parts where s1
# doubles and base does not (report what base calls; check
# `off_call != '-'`), at the opener's turn after `1x - -` with partner
# silent, opener vulnerable on 18-19 HCP, their live bid a suit at the two
# level, opener on a void or singleton in it.  Break down by cell, by void
# against singleton, by HCP (18 / 19), by opener's earlier action (first /
# doubled before / bid before), by partner's answer to the double (pass /
# suit / notrump) and by how s1's auction ended (their contract doubled or
# not, ours).
#
# MEASURED 2026-12-21 at 6b03dad5 (unsigned twin of a2ca0873; pueue 23
# `passed-opening-double-short`, SEED_BASE=1797835043505716567, 3276800
# bd/arm/vul).  IMPs/board, 95% interval.  s1 - base:
#   cell  fired  plain DD                        PD                              verdicts
#   ns    286    +0.00014 [+0.00009, +0.00020]   +0.00002 [-0.00003, +0.00007]   win / non-inferior
#   both  299    +0.00018 [+0.00011, +0.00025]   +0.00002 [-0.00004, +0.00008]   win / non-inferior
# Read first held on all 585 divergent boards.  Plain 2/2 meets the rule:
# Some(1) is proposed to jdh8.  Breakdowns:
# docs/ml-opt-out/passed-opening-double.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-passed-opening-double-short.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-ns both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== passed-opening-double-short A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm s1 "$vul" --our-floor american-instinct \
        --ns-passed-opening-double-high-floor-short 1
    diffpair s1 base "$vul"
done
log "=== passed-opening-double-short A/B done"
