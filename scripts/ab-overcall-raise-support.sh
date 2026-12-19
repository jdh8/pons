#!/bin/sh
# ab-overcall-raise-support.sh — four cards of our own for the raise of
# partner's two-level overcall to three on known trumps
# (`decision.instinct.overcall_raise_fit_support`, default off), on the
# ladder arm, vs BBA, the two cells where we are not vulnerable, plain DD +
# perfect defense from one solve.  Arms are sequential and share one
# persistent fresh seed.
#
#   BOARDS=1638400 VULS="none ew" scripts/queue-ab.sh overcall-raise-support \
#       scripts/ab-overcall-raise-support.sh ab-results/overcall-raise-support
#
#   base  … (the default: ten known trumps, nine when we are not vulnerable)
#   s4    … --ns-overcall-raise-fit-support 4
#
# Why.  `(1♦) 2♠ - 3♠` on three spades.  Nine known trumps are four cards
# facing a simple overcall or three facing a weak jump.  The three-card
# raise of the jump lost plain on both seeds that ran the nine: -526 IMPs on
# the first (`scripts/ab-overcall-raise-fit.sh`), then -710 plain / -2,970 PD
# on 2,299 boards of 1,638,400 (`scripts/ab-overcall-raise-fit-split.sh`,
# -253 at none and -457 at ew).  `s4` asks four cards of our own, which
# drops that class and nothing else.
#
# Cells.  Vulnerable the threshold is ten, and ten trumps never met three
# cards in `scripts/ab-overcall-raise-fit.sh` (3,813 raises on 3,276,800
# boards: four cards or more on every one).  So ns and both do not move and
# are not run; the verdict covers none and ew.
#
# Prediction (from the split run): s4 fires on about 0.14% of boards, about
# 2,300 a cell at 1,638,400; +0.0003 plain at none and +0.0006 at ew,
# +0.0018 PD IMPs a board.  The plain effect is near the resolution of a
# cell.
#
# PRE-REGISTERED (2026-12-18, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - s4 is a plain win in both cells, or plain non-inferior in both with a
#     PD win in both -> `Some(4)` is proposed to jdh8 as the default.  The
#     flip is his and owes `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior without a PD win in both cells -> the knob stays
#     `None` and the lane closes as a recorded opt-in.
#   - A plain loss in either cell -> the knob stays `None`, and the worst
#     boards are traced by class first (the major against the minor jump).
# Read first: fired per cell, and that every divergent board parts where
# base bids three of partner's suit on exactly three cards and s4 passes,
# at advancer's first turn after their one-level opening, partner's
# two-level jump overcall and RHO's pass or double.  Break down by cell, by
# the suit (major / minor), by RHO's call, and by the final contract (three
# of the suit undoubled / doubled, ours higher, theirs).
#
# MEASURED 2026-12-19 at d5ac9016 (unsigned twin 89e43eb0 in the logs; pueue 8
# `overcall-raise-support`, SEED_BASE=1797657402234227560, 1638400
# bd/arm/vul).  IMPs/board +- 95%.  Every divergent board is in the rule's
# shape (4,909, +400 plain / +5,142 PD IMPs); no deal is shared with either
# earlier seed.
#   cell  fired  plain DD          PD                verdicts
#   s4 - base
#   none  2429   +0.0001 +-0.0003  +0.0015 +-0.0004  non-inferior / win
#   ew    2480   +0.0001 +-0.0004  +0.0016 +-0.0005  non-inferior / win
# By partner's jump, for barring the raise: 2♠ 2,360 boards +825 / +3,792,
# 2♥ 1,787 -238 / +990, 2♦ 762 -187 / +360.  By RHO: passed 3,092 -225 /
# +3,000, doubled 1,817 +625 / +2,142.
# VERDICT.  Plain non-inferior in both cells with a PD win in both, the
# rule's second route: `Some(4)` is proposed to jdh8.  The plain gain is a
# third of the prediction and not established.  Breakdown:
# docs/ml-opt-out/overcall-raise-fit.md.
# FLIPPED 2026-12-19 (jdh8): `Some(4)` is the crate default, so this
# runner's `base` arm is no longer the off arm at HEAD; rerun it from a
# checkout before the flip.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-overcall-raise-support.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ew}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== overcall-raise-support A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm s4 "$vul" --our-floor american-instinct --ns-overcall-raise-fit-support 4
    diffpair s4 base "$vul"
done
log "=== overcall-raise-support A/B done"
