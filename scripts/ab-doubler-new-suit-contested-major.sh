#!/bin/sh
# ab-doubler-new-suit-contested-major.sh — the takeout doubler's own suit
# once they have bid over the double
# (`decision.instinct.doubler_new_suit_contested`, default off), narrowed by
# `doubler_new_suit_contested_major_double` (keep the second double with
# four cards in an unbid major) and `doubler_new_suit_contested_length`
# (six cards), on the ladder arm, vs BBA, four cells, plain DD + perfect
# defense from one solve.  Arms are sequential and share one persistent
# fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh doubler-new-suit-contested-major \
#       scripts/ab-doubler-new-suit-contested-major.sh \
#       ab-results/doubler-new-suit-contested-major
#
#   base    … --ns-overcall-ceiling 16
#   t17     … --ns-doubler-new-suit-contested 17
#   g17     … t17 --ns-doubler-new-suit-contested-major-double
#   g17l6   … g17 --ns-doubler-new-suit-contested-length 6
#   c18g17  … g17 --ns-overcall-ceiling 18
#
# Why.  A/B `doubler-new-suit-contested` (read 2026-12-30): `t17 - base`
# won plain at none and ns and was non-inferior at ew and both, so the knob
# stayed off.  Its class split, post hoc: a doubler holding a four-card
# unbid major lost plain in every cell (2,537 board-cells, -3,155 +-1,276
# IMPs pooled by deal) and the rest gained in every cell (11,292, +8,064
# +-2,534); six-card and longer suits carried the gain (3,993, +4,456
# +-1,596) and five-card suits were flat (9,836, +453 +-2,358).  The first
# is the mainstream preference the authoring note left unauthored.  Both
# splits were chosen after the read; this run is the fresh seed they owe,
# and `c18g17` is the ceiling's diff against the narrowed control.
# docs/ml-opt-out/fourth-seat-overcalls.md.
#
# No prediction beyond the sign: a post-hoc split is expected to give less
# on a fresh seed.
#
# PRE-REGISTERED (2026-12-30, before any number of this run is read; the
# agent's proposal, jdh8 may replace it before the read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md);
# against BBA a PD loss is recorded and is no veto.  A scorer's verdict is
# its worst cell.
#   - The gated tail (`g17 - base`): if it wins plain 4/4, `Some(17)` with
#     `doubler_new_suit_contested_major_double = true` is proposed.
#   - Otherwise, if `g17l6 - base` wins plain 4/4, the same with
#     `doubler_new_suit_contested_length = 6` is proposed.
#   - If both win, five cards are proposed unless `g17 - g17l6` loses plain
#     in any cell, then six.
#   - Anything else: all three knobs stay as they are, recorded opt-ins; a
#     plain loss in any cell of `g17 - base` owes a trace by class first
#     (partner silent against partner having bid; the level of our bid;
#     what `base` did).
#   - `g17 - t17` is the gate's own step and `t17 - base` the replication
#     of the first run; both are reported.  The gate is supported only if
#     `g17 - t17` loses plain in no cell.
#   - The ceiling (`c18g17 - g17`): if the gated tail won, ceiling 18 is
#     supported only if this diff wins plain 4/4; otherwise it stays 16.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`
# (`american()` runs the ladder only in the constructive book, so
# IDENTICAL is expected).
# Read first: fired per cell; that every board of `g17 - base` parts at
# the doubler's suit bid at its second turn and none of them holds four
# cards in an unbid major; that every board of `g17 - t17` does.
#
# MEASURED 2026-12-30 at 9329a039 (the queue snapshot, a freeze of the
# authoring commit 294f68cf; pueue 16 `doubler-new-suit-contested-major`,
# SEED_BASE=1798579876682350335, 1638400 bd/arm/vul).  IMPs/board +- 95%:
#   pair           cell  fired  plain DD          PD                verdicts
#   g17 - base     none  2848   +0.0015 +-0.0004  +0.0005 +-0.0004  win / win
#   g17 - base     ns    2790   +0.0016 +-0.0004  +0.0004 +-0.0005  win / non-inferior
#   g17 - base     ew    2825   +0.0009 +-0.0004  -0.0003 +-0.0005  win / non-inferior
#   g17 - base     both  2794   +0.0009 +-0.0005  -0.0004 +-0.0005  win / non-inferior
#   g17l6 - base   none  932    +0.0008 +-0.0002  +0.0006 +-0.0003  win / win
#   g17l6 - base   ns    891    +0.0009 +-0.0003  +0.0005 +-0.0003  win / win
#   g17l6 - base   ew    905    +0.0006 +-0.0003  +0.0004 +-0.0003  win / win
#   g17l6 - base   both  881    +0.0007 +-0.0003  +0.0002 +-0.0003  win / non-inferior
#   g17 - g17l6    none  1917   +0.0007 +-0.0003  -0.0001 +-0.0003  win / non-inferior
#   g17 - g17l6    ns    1901   +0.0007 +-0.0003  -0.0001 +-0.0004  win / non-inferior
#   g17 - g17l6    ew    1921   +0.0003 +-0.0004  -0.0007 +-0.0004  non-inferior / loss
#   g17 - g17l6    both  1915   +0.0003 +-0.0004  -0.0007 +-0.0004  non-inferior / loss
#   g17 - t17      none  576    -0.0000 +-0.0002  +0.0003 +-0.0002  non-inferior / win
#   g17 - t17      ns    630    +0.0000 +-0.0002  +0.0004 +-0.0002  non-inferior / win
#   g17 - t17      ew    576    +0.0000 +-0.0002  +0.0004 +-0.0002  non-inferior / win
#   g17 - t17      both  639    +0.0001 +-0.0002  +0.0006 +-0.0003  non-inferior / win
#   t17 - base     none  3424   +0.0015 +-0.0004  +0.0001 +-0.0005  win / non-inferior
#   t17 - base     ns    3420   +0.0016 +-0.0005  -0.0000 +-0.0006  win / non-inferior
#   t17 - base     ew    3401   +0.0008 +-0.0005  -0.0007 +-0.0006  win / loss
#   t17 - base     both  3433   +0.0008 +-0.0005  -0.0010 +-0.0006  win / loss
#   c18g17 - g17   none  4109   +0.0011 +-0.0005  +0.0004 +-0.0005  win / non-inferior
#   c18g17 - g17   ns    3552   +0.0021 +-0.0005  +0.0015 +-0.0006  win / win
#   c18g17 - g17   ew    4123   -0.0004 +-0.0006  -0.0014 +-0.0006  non-inferior / loss
#   c18g17 - g17   both  3583   +0.0010 +-0.0006  +0.0003 +-0.0006  win / non-inferior
# VERDICT: g17 - base wins plain 4/4, so `Some(17)` with the major gate
# on is proposed to jdh8; g17l6 - base wins 4/4 too and g17 - g17l6 loses
# plain nowhere, so five cards.  The gate is supported: g17 - t17 loses
# plain in no cell (flat) and wins PD 4/4.  The ceiling is not: c18g17 -
# g17 is only non-inferior at ew, so `overcall_ceiling` stays 16.  The
# read-first checks held (all 11,257 board-cells of g17 - base part at
# the doubler's suit bid right after its double, none with four cards in
# another unbid major; all 2,421 of g17 - t17 hold one).  The first run's
# plain loss of the four-card-major class did not replicate (2,421,
# -236 plain / -2,783 PD); its PD loss did.
# Read: docs/ml-opt-out/fourth-seat-overcalls.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-doubler-new-suit-contested-major.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== doubler-new-suit-contested-major A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
T="--our-floor american-instinct --ns-doubler-new-suit-contested 17"
G="$T --ns-doubler-new-suit-contested-major-double"
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --ns-overcall-ceiling 16
    arm t17 "$vul" $T --ns-overcall-ceiling 16
    arm g17 "$vul" $G --ns-overcall-ceiling 16
    arm g17l6 "$vul" $G --ns-overcall-ceiling 16 --ns-doubler-new-suit-contested-length 6
    arm c18g17 "$vul" $G --ns-overcall-ceiling 18
    diffpair g17 base "$vul"
    diffpair g17l6 base "$vul"
    diffpair g17 g17l6 "$vul"
    diffpair g17 t17 "$vul"
    diffpair t17 base "$vul"
    diffpair c18g17 g17 "$vul"
done
log "=== doubler-new-suit-contested-major A/B done"
