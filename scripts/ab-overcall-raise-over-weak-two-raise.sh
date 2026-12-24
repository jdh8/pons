#!/bin/sh
# ab-overcall-raise-over-weak-two-raise.sh — the raise of partner's
# two-level overcall of their weak two to three over RHO's raise, on our
# own length (`decision.instinct.overcall_raise_over_weak_two_raise`,
# default off), on the ladder arm, vs BBA, four cells, plain DD + perfect
# defense from one solve.  Arms are sequential and share one persistent
# fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh overcall-raise-over-weak-two-raise \
#       scripts/ab-overcall-raise-over-weak-two-raise.sh \
#       ab-results/overcall-raise-over-weak-two-raise
#
#   base  … (the default: the point-count raise, 10 points)
#   s4    … --ns-overcall-raise-over-weak-two-raise 4
#   s3    … --ns-overcall-raise-over-weak-two-raise 3
#
# Why.  `(2♦) 2♠ (3♦) 3♠` on `K94.Q843.84.J852`.
# `overcall_raise_over_raise` (default 3) makes this raise a level lower,
# over a one-level opening; over their weak two the ladder still asks 10
# points.  At the anchor `1a11529b` (409,600 boards, cells none and both)
# the net bids three of partner's suit there where the ladder passes on 119
# boards, +381 plain / +207 PD IMPs for the net: three cards 67 (+253 /
# +169), four 50 (+126 / +44), five 2; none 89 (+247 / +138), both 30
# (+134 / +69); `(2♦) 2♠` 48 (+146 / +88), `(2♥) 2♠` 35 (+149 / +89),
# `(2♦) 2♥` 35 (+85 / +29).  All are under 10 HCP.  The net picks its hands;
# the knob raises on every hand of the length, so the trace is an upper
# bound.
#
# Prediction (upper bound): s4 +0.0003 plain / +0.0001 PD IMPs/board, the
# step s3 - s4 +0.0006 / +0.0004; s3 fires above the net's 0.03% of boards
# (about 480 a cell at 1,638,400); the plain half-width is about 0.0002.
#
# PRE-REGISTERED (2026-12-23, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - s3 wins plain 4/4 and the step s3 - s4 loses plain in no cell ->
#     `Some(3)` is proposed to jdh8.
#   - Otherwise, s4 wins plain 4/4 -> `Some(4)` is proposed.
#   - A win only where we are vulnerable or only where we are not -> the
#     split by vulnerability is offered as a follow-up, the knob stays
#     `None`.
#   - Otherwise the knob stays `None`, a recorded opt-in; a plain loss in
#     any cell owes a trace of the worst boards by class first.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts where
# the arm bids three of partner's suit and base passes, at advancer's first
# turn after `P* (2x) 2y (3x)` (check `off_call != '-'`).  Break down by
# cell, by our length (3 / 4 / 5+), by HCP band, by their suit and
# partner's, and by how the arm's auction ended (three of the suit
# undoubled / doubled, ours higher, their partscore, their game).
#
# MEASURED 2026-12-24 at 14cd95d2 (the queue snapshot, unsigned twin of the
# authoring commit cd442cda; pueue 25 `overcall-raise-over-weak-two-raise`,
# SEED_BASE=1798048216001026349, 1638400 bd/arm/vul).  IMPs/board +- 95%:
#   pair       cell  fired  plain DD          PD                verdicts
#   s4 - base  none   336   +0.0005 +-0.0001  +0.0002 +-0.0001  win / win
#   s4 - base  ns     141   +0.0002 +-0.0001  -0.0001 +-0.0001  win / non-inf
#   s4 - base  ew     320   +0.0004 +-0.0001  +0.0001 +-0.0002  win / non-inf
#   s4 - base  both   155   +0.0001 +-0.0001  -0.0002 +-0.0001  win / loss
#   s3 - base  none   832   +0.0008 +-0.0002  -0.0002 +-0.0002  win / non-inf
#   s3 - base  ns     401   +0.0002 +-0.0002  -0.0006 +-0.0002  non-inf / loss
#   s3 - base  ew     820   +0.0007 +-0.0002  -0.0001 +-0.0003  win / non-inf
#   s3 - base  both   410   +0.0001 +-0.0002  -0.0007 +-0.0002  non-inf / loss
#   s3 - s4    none   496   +0.0003 +-0.0002  -0.0004 +-0.0002  win / loss
#   s3 - s4    ns     260   -0.0000 +-0.0001  -0.0006 +-0.0002  non-inf / loss
#   s3 - s4    ew     500   +0.0003 +-0.0002  -0.0003 +-0.0002  win / loss
#   s3 - s4    both   255   -0.0000 +-0.0001  -0.0005 +-0.0002  non-inf / loss
# Read first held on every divergent board.  Second branch: s3 is not a
# plain win 4/4, s4 is, so `Some(4)` is proposed to jdh8 (PD loss at both
# recorded).  The three-card raise gains plain only on 7 HCP or more and
# loses PD under 9.  Read block: docs/ml-opt-out/overcall-raise-fit.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-overcall-raise-over-weak-two-raise.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== overcall-raise-over-weak-two-raise A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm s4 "$vul" --our-floor american-instinct --ns-overcall-raise-over-weak-two-raise 4
    arm s3 "$vul" --our-floor american-instinct --ns-overcall-raise-over-weak-two-raise 3
    diffpair s4 base "$vul"
    diffpair s3 base "$vul"
    diffpair s3 s4 "$vul"
done
log "=== overcall-raise-over-weak-two-raise A/B done"
