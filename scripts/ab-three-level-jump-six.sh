#!/bin/sh
# ab-three-level-jump-six.sh — the six-card weak jump overcall to three over
# RHO's two-level response, their `1NT` opening excepted
# (`decision.instinct.three_level_jump_overcall = Some(6)`), on the ladder
# arm, vs BBA, four cells, plain DD + perfect defense from one solve.  Arms
# are sequential and share one persistent fresh seed.
#
#   BOARDS=3276800 scripts/queue-ab.sh three-level-jump-six \
#       scripts/ab-three-level-jump-six.sh ab-results/three-level-jump-six
#
#   base  … (the default since 2026-12-19: `Some(7)`, seven cards)
#   j6    … --ns-three-level-jump-overcall 6
#           (six cards over a suit opening; still seven over their `1NT`)
#
# Why.  `(1♦) - (2♣) 3♥` on six hearts under 10 points.  A/B
# `three-level-overcall` (2026-12-19, seed 1797608921453741970) refused
# `Some(6)`: the step `j6 - j7` lost plain at ns.  The loss was one class.
# Over their `1NT` opening (Stayman or a transfer) the six-card jump was
# 1,765 boards at -2,639 plain / -4,190 PD IMPs, 675 of them doubled for
# -3,508; over a suit opening it was 4,421 boards at +2,740 / +806, by cell
# +0.0004 / +0.0002 / +0.0007 / +0.0004 plain.  jdh8 asked for the
# exception built into the rule, with no knob: over their `1NT` the jump
# needs the larger of the knob's value and seven cards.  `Some(7)` and
# `three_level_overcall_six` are unchanged.
#
# Prediction: j6 fires on about 0.07% of boards, about 2,200 a cell; +0.0004
# / +0.0002 / +0.0007 / +0.0004 plain IMPs a board at none / ns / ew / both,
# PD +0.0001 / -0.0001 / +0.0004 / +0.0000.  The split by their opening was
# chosen after the read, so expect regression toward zero; this run is twice
# the size of the last for that reason (half-widths near +-0.0002 to
# +-0.0003).
#
# PRE-REGISTERED (2026-12-19, before any number is read; agreed with jdh8).
# delta = 0.002 IMPs/board; plain DD is the verdict, PD the guard
# (docs/measurement.md); against BBA a PD loss is recorded and is no veto.
# A scorer's verdict is its worst cell.
#   - j6 wins plain in all four cells -> `Some(6)` is proposed to jdh8 as
#     the default.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - Anything else -> the default stays `Some(7)`; a plain loss in any cell
#     owes a trace of the worst boards by class first.
#   - The rule is not sliced further (jdh8): the jump after a raise and
#     after a new-suit response stay together, and the read reports them.
# Read first: fired per cell; that on every divergent board j6 jumps to
# three on exactly six cards and base PASSES (check `off_call != '-'`
# first); and that no divergent board follows their `1NT` opening.  Break
# down by cell, by RHO's response (a raise / a new suit), by HCP (0-5 / 6-8
# / 9), by major or minor, by LHO's action and partner's answer, and by the
# final contract (ours undoubled / doubled, theirs lower, the same or higher
# than base's).
#
# MEASURED 2026-12-21 at 7437a396 (unsigned twin of e98b4c0f; pueue 12
# `three-level-jump-six`, SEED_BASE=1797704277352999602, 3276800
# bd/arm/vul).  IMPs/board +- 95%.  j6 - base:
#   cell  fired  plain DD          PD                verdicts
#   none  2224   +0.0005 +-0.0002  +0.0003 +-0.0002  win / win
#   ns    2222   +0.0003 +-0.0002  -0.0000 +-0.0002  win / non-inferior
#   ew    2248   +0.0008 +-0.0003  +0.0006 +-0.0003  win / win
#   both  2236   +0.0005 +-0.0003  +0.0001 +-0.0003  win / non-inferior
# Read first held on all 8,930 divergent boards.  Plain 4/4 meets the rule:
# Some(6) is proposed to jdh8.  Breakdowns:
# docs/ml-opt-out/fourth-seat-overcalls.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-three-level-jump-six.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== three-level-jump-six A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm j6 "$vul" --our-floor american-instinct --ns-three-level-jump-overcall 6
    diffpair j6 base "$vul"
done
log "=== three-level-jump-six A/B done"
