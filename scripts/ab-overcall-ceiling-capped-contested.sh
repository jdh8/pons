#!/bin/sh
# ab-overcall-ceiling-capped-contested.sh — the raised overcall ceiling
# kept to their one-level openings (`decision.instinct.overcall_ceiling`
# above 16 with `overcall_ceiling_over_preempt = Some(16)`), measured
# against a control whose takeout doubler can name its suit once they bid
# again (`doubler_new_suit_contested = Some(17)` with
# `doubler_new_suit_contested_major_double`), on the ladder arm, vs BBA,
# four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh overcall-ceiling-capped-contested \
#       scripts/ab-overcall-ceiling-capped-contested.sh \
#       ab-results/overcall-ceiling-capped-contested
#
#   g17        … --ns-doubler-new-suit-contested 17
#                --ns-doubler-new-suit-contested-major-double
#                --ns-overcall-ceiling 16          (the control)
#   c18p16g17  … g17 with --ns-overcall-ceiling 18
#                --ns-overcall-ceiling-over-preempt 16
#   c20p16g17  … g17 with --ns-overcall-ceiling 20
#                --ns-overcall-ceiling-over-preempt 16
#
# Why.  A/B `overcall-ceiling-over-preempt` (read 2026-12-30): the capped
# ceilings 18 and 20 won plain 4/4 against the default ladder, but over
# half of the gain sat where the control's doubler could only double a
# second time, so the win is conditional under docs/measurement.md item 10
# (a win against the mainstream double-then-bid line flips only against a
# control whose mainstream line is complete).  A/B
# `doubler-new-suit-contested-major` (read 2026-12-30) completed that
# line (`g17 - base` wins plain 4/4) and measured only the uncapped
# ceiling 18 against it (non-inferior at ew, not 4/4).  This run is the
# capped ceiling against the completed control.
# docs/ml-opt-out/fourth-seat-overcalls.md.
#
# Prediction (in-sample, split after the read: every divergent board of
# `c18g17 - g17` in `doubler-new-suit-contested-major` whose auction they
# opened at the one level; expect less).  IMPs/board, plain / PD, cells
# none, ns, ew, both:
#   c18p16g17 - g17   +0.0014 / +0.0006, +0.0018 / +0.0011,
#                     +0.0011 / +0.0002, +0.0014 / +0.0006
# No prediction for ceiling 20 beyond the sign; against the default
# ladder its step over 18 was +0.0001 to +0.0007 plain and lost PD in
# three cells.  The plain half-width is about 0.0005.
#
# PRE-REGISTERED (2026-12-30, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - c20p16g17 wins plain 4/4 and the step c20p16g17 - c18p16g17 loses
#     plain in no cell -> ceiling 20 with the cap at 16 is proposed to jdh8.
#   - Otherwise, c18p16g17 wins plain 4/4 -> ceiling 18 with the cap at 16
#     is proposed.
#   - Otherwise both ceiling knobs stay as they are, recorded opt-ins, and
#     the lane closes; a plain loss in any cell owes a trace of the worst
#     boards by class first.
# A proposal here presumes the doubler's tail is on (`Some(17)` with the
# major gate): the ceiling flips with it or after it, never before.  A flip
# is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that no divergent board has their
# opening above the one level.  Class the first divergent call (arm suit /
# control double; control pass; control notrump; a later turn).  The
# item-10 trace of the intended class: by the declaring side in each arm,
# and by what the control's doubler did at its next turn (named its suit /
# doubled again / passed / the double was passed out).  Break down by
# cell, by the overcall's level, by suit length (5 / 6+), by seat, and by
# overcaller HCP.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-overcall-ceiling-capped-contested.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== overcall-ceiling-capped-contested A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
G="--our-floor american-instinct --ns-doubler-new-suit-contested 17 --ns-doubler-new-suit-contested-major-double"
for vul in $VULS; do
    arm g17 "$vul" $G --ns-overcall-ceiling 16
    arm c18p16g17 "$vul" $G --ns-overcall-ceiling 18 --ns-overcall-ceiling-over-preempt 16
    arm c20p16g17 "$vul" $G --ns-overcall-ceiling 20 --ns-overcall-ceiling-over-preempt 16
    diffpair c18p16g17 g17 "$vul"
    diffpair c20p16g17 g17 "$vul"
    diffpair c20p16g17 c18p16g17 "$vul"
done
log "=== overcall-ceiling-capped-contested A/B done"
