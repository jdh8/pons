#!/bin/sh
# ab-overcall-raise-over-cue.sh — the cheapest raise of partner's direct
# overcall over RHO's cue-bid of it, on our own length
# (`decision.instinct.overcall_raise_over_cue`, default off), on the ladder
# arm, vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh overcall-raise-over-cue \
#       scripts/ab-overcall-raise-over-cue.sh ab-results/overcall-raise-over-cue
#
#   base  … (the default: no raise rule bids a suit they have bid)
#   c4    … --ns-overcall-raise-over-cue 4
#
# Why.  `(1♥) 1♠ (2♠) 3♠` on `K943.842.Q84.852`, `(1♠) 2♥ (3♥) 4♥` on
# `842.K943.Q84.852`.  Every raise rule of the ladder asks that they have
# not bid the suit, so once RHO cue-bids partner's overcall the ladder
# passes whatever it holds.  At the anchor `1a11529b` (409,600 boards,
# cells none and both) the net makes the cheapest raise there where the
# ladder passes on 196 boards, +588 plain / +403 PD IMPs for the net: four
# cards 128 (+341 / +231), five or more 62 (+179 / +109), three 6 (+68 /
# +63); over a one-level overcall 118 (+325 / +217), over a two-level one
# 78 (+263 / +186).  In fourth seat (`(1♥) - (1NT) 2♠ (3♠)`) it is 10
# boards, -6 / -5, and is not authored; nor is the jump to game over the
# two-level cue (34 boards, +132 / +129).  The net picks its hands; the
# knob raises on every hand of the length, so the trace is an upper bound.
#
# Prediction (upper bound): c4 +0.0014 plain / +0.0010 PD IMPs/board, fired
# above the net's 0.05% of boards (about 800 a cell at 1,638,400); the
# plain half-width is about 0.0003.
#
# PRE-REGISTERED (2026-12-23, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - c4 wins plain 4/4 -> `Some(4)` is proposed to jdh8.  The flip is his
#     and owes `scripts/smoke-identity.sh … default`.
#   - c4 wins plain in some cells and is plain non-inferior in the rest ->
#     the knob stays `None`; the split the cells suggest (by vulnerability,
#     by overcall level, five cards) is offered as a follow-up on a fresh
#     seed.
#   - Otherwise the knob stays `None`, a recorded opt-in; a plain loss in
#     any cell owes a trace of the worst boards by class first.
# Read first: fired per cell, and that every divergent board parts where
# the arm raises and base passes, at advancer's first turn after
# `P* (open) overcall (cue)` (check `off_call != '-'`).  Break down by
# cell, by our length (4 / 5 / 6+), by HCP band, by overcall level (three
# of the suit over a one-level overcall, four over a two-level one), by
# major or minor, and by how the arm's auction ended (our raise undoubled /
# doubled, ours higher, their partscore, their game, their slam).
#
# MEASURED 2026-12-24 at 14cd95d2 (the queue snapshot, unsigned twin of the
# authoring commit cd442cda; pueue 24 `overcall-raise-over-cue`,
# SEED_BASE=1798036812396188605, 1638400 bd/arm/vul).  IMPs/board +- 95%:
#   pair       cell  fired  plain DD          PD                verdicts
#   c4 - base  none  1667   -0.0006 +-0.0004  -0.0011 +-0.0004  loss / loss
#   c4 - base  ns    1655   -0.0020 +-0.0004  -0.0027 +-0.0004  loss / loss
#   c4 - base  ew    1673   -0.0000 +-0.0004  -0.0005 +-0.0004  non-inf / loss
#   c4 - base  both  1632   -0.0017 +-0.0004  -0.0022 +-0.0005  loss / loss
# Read first did NOT fully hold: on 94 of 6,627 divergent boards base bid a
# new suit and the raise outranked it (+146 / +138).  The knob stays `None`
# (third branch).  The loss is the four-card raise to the four level over a
# two-level overcall (4,439 boards, -8,949 / -11,524), doubled where base
# left them in a partscore or 3NT; the three-level raise is +1,298 / +729
# on 1,462 boards, the four-level raise on five or more +380 / +35 on 632.
# Read block: docs/ml-opt-out/overcall-raise-fit.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-overcall-raise-over-cue.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== overcall-raise-over-cue A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm c4 "$vul" --our-floor american-instinct --ns-overcall-raise-over-cue 4
    diffpair c4 base "$vul"
done
log "=== overcall-raise-over-cue A/B done"
