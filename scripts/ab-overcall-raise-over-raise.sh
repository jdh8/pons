#!/bin/sh
# ab-overcall-raise-over-raise.sh — the raise of partner's two-level
# overcall to three over RHO's raise of the opening, on our own length
# (`decision.instinct.overcall_raise_over_raise`, default off), on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh overcall-raise-over-raise \
#       scripts/ab-overcall-raise-over-raise.sh ab-results/overcall-raise-over-raise
#
#   base  … (the default: the point-count raise, 10 points)
#   s4    … --ns-overcall-raise-over-raise 4
#   s3    … --ns-overcall-raise-over-raise 3
#
# Why.  `(1♠) 2♥ (2♠) 3♥` on `842.K943.Q84.J52`.  At the anchor `f2627ded`
# (409,600 boards, cells none and both) the net makes this raise where the
# ladder passes on 302 boards with four cards (+825 plain / +841 PD IMPs
# for the net) and on 286 with three (+463 / +440).  Over RHO's new suit
# the same raise on four cards is flat or negative (264 boards, -69 / -196)
# and is not authored.  The net picks its hands (nearly all on 4 HCP or
# more); the knob raises on every hand of the length, so the trace is an
# upper bound.
#
# Prediction (upper bound, the ladder's pass playing as the net's raise
# does): s4 +0.0021 plain / +0.0020 PD IMPs/board (four cards or more, 353
# boards), the step s3 - s4 +0.0011 / +0.0011; fired above the net's 0.07% for each class.
#
# PRE-REGISTERED (2026-12-22, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - s4 wins plain 4/4 -> `Some(4)` is proposed to jdh8, unless the step
#     s3 - s4 also wins plain 4/4, in which case `Some(3)` is proposed.
#   - s4 does not win plain 4/4 and s3 does -> `Some(3)` is proposed.
#   - A win only where we are vulnerable or only where we are not -> the
#     split by vulnerability is offered as a follow-up, the knob stays
#     `None`.
#   - Otherwise the knob stays `None`, a recorded opt-in; a plain loss in
#     any cell owes a trace of the worst boards by class first.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts where
# the arm bids three of partner's suit and base passes, at advancer's first
# turn after `(1x) 2y (2x)` with our side otherwise silent (check
# `off_call != '-'`).  Break down by cell, by our length (3 / 4 / 5+), by
# HCP band, by partner's suit, and by how the arm's auction ended (three of
# the suit undoubled / doubled, ours higher, their partscore, their game).
#
# MEASURED 2026-12-23 at 3c23f798 (the queue snapshot of the authoring
# commit; pueue 4 `overcall-raise-over-raise`,
# SEED_BASE=1797931467981456265, 819200 bd/arm/vul).  IMPs/board +- 95%:
#   pair       cell  fired  plain DD          PD                verdicts
#   s4 - base  none  1096   +0.0019 +-0.0004  +0.0018 +-0.0004  win / win
#   s4 - base  ns    1022   +0.0020 +-0.0004  +0.0016 +-0.0004  win / win
#   s4 - base  ew    1090   +0.0024 +-0.0005  +0.0024 +-0.0005  win / win
#   s4 - base  both  1011   +0.0021 +-0.0005  +0.0021 +-0.0005  win / win
#   s3 - s4    none  1463   +0.0015 +-0.0004  +0.0009 +-0.0005  win / win
#   s3 - s4    ns    1369   +0.0008 +-0.0005  -0.0003 +-0.0006  win / non-inf
#   s3 - s4    ew    1481   +0.0019 +-0.0006  +0.0013 +-0.0007  win / win
#   s3 - s4    both  1365   +0.0013 +-0.0006  +0.0008 +-0.0007  win / win
# Read first did NOT fully hold: the arm's call is three of partner's suit
# on every divergent board, but RHO's two of the opening suit is opener's
# own rebid (partner overcalled in fourth or balancing seat) on 753 of
# s4's 4219 boards and 1205 of the step's 5678; there the three-card raise
# is -45 plain / -1195 PD.  The predicate is wider than its doc: flagged.
# s4 and the step both win plain 4/4: Some(3) is proposed to jdh8.
# Breakdowns: docs/ml-opt-out/overcall-raise-fit.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-overcall-raise-over-raise.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== overcall-raise-over-raise A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm s4 "$vul" --our-floor american-instinct --ns-overcall-raise-over-raise 4
    arm s3 "$vul" --our-floor american-instinct --ns-overcall-raise-over-raise 3
    diffpair s4 base "$vul"
    diffpair s3 base "$vul"
    diffpair s3 s4 "$vul"
done
log "=== overcall-raise-over-raise A/B done"
