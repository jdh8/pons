#!/bin/sh
# ab-sandwich-overcall-16.sh — the vulnerable five-card two-level overcall
# over RHO's one-level response on 14 and 15 HCP: does the floor
# (`decision.instinct.sandwich_overcall_five_vulnerable`, default `Some(14)`
# since 2026-12-21) belong at 16?  Ladder arm, vs BBA, the two cells where we
# are vulnerable, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=3276800 scripts/queue-ab.sh sandwich-overcall-16 \
#       scripts/ab-sandwich-overcall-16.sh ab-results/sandwich-overcall-16
#
#   base  … (the default, `Some(14)`)
#   v16   … --ns-sandwich-overcall-five-vulnerable 16
#
# Why.  `(1♦) - (1♥) 2♣` on `K94.A7.J82.AQ954`, vulnerable.  In A/B
# `sandwich-overcall` (read 2026-12-21, seed 1797848354241449354, 819,200 a
# cell) the pass beat the overcall in every HCP class it reached, per
# divergent board over both cells: 10 HCP 4,920 boards, +2,591 plain /
# +9,047 PD IMPs; 11: 3,407, +2,329 / +6,529; 12: 1,463, +524 / +1,887; 13:
# 1,328, +262 / +588.  The gain per board falls with strength (+0.53, +0.68,
# +0.36, +0.20 plain) but had not reached zero at 13, and 14 was the highest
# floor measured.  At the anchor `34b72969` the net passes 230 of the
# ladder's 693 vulnerable five-card overcalls on 14 HCP or more in this
# seat.  jdh8 asked for the arm (2026-12-21).
#
# Cells.  The floor binds only while we are vulnerable, so none and ew do
# not move and are not run.
#
# Prediction.  v16 fires on about 0.2% of boards (about 6,500 a cell).  The
# trend puts the plain gain per fired board between -0.1 and +0.1, so
# between -0.0002 and +0.0002 IMPs/board; the plain half-width at this
# density and 3,276,800 boards is about 0.0003.  The likely read is a wash.
#
# PRE-REGISTERED (2026-12-21, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - v16 wins plain in both cells -> `Some(16)` is proposed to jdh8.  The
#     flip is his and owes `scripts/smoke-identity.sh … default`.
#   - Anything else -> the default stays `Some(14)` and the lane closes; a
#     plain loss in either cell owes no trace (14 stays either way).
# Read first: fired per cell, and that every divergent board parts where
# base bids two of a five-card suit and v16 does not (report what v16
# calls; check `on_call != '-'`: in `sandwich-overcall` the arm doubled on
# 263 boards and bid another two-level suit on 80), in fourth seat after
# `(1x) - (1y)` with our side silent, vulnerable, on 14 or 15 HCP.  Break
# down by cell, by HCP (14 / 15), by RHO's response (a suit or `1NT`), by
# v16's call, and by how base's auction ended (ours undoubled / doubled,
# theirs).
#
# MEASURED 2026-12-22 at e77719c3 (the queue snapshot, unsigned twin of
# f2627ded; pueue 30 `sandwich-overcall-16`, SEED_BASE=1797894778277824977,
# 3276800 bd/arm/vul).  IMPs/board +- 95%:
#   pair        cell  fired  plain DD          PD                verdicts
#   v16 - base  ns    3074   -0.0005 +-0.0002  -0.0006 +-0.0002  loss / loss
#   v16 - base  both  3082   -0.0006 +-0.0002  -0.0005 +-0.0003  loss / loss
# Read first held: base overcalls two of a suit on 14 or 15 HCP on every
# divergent board; v16 passes on 2306 / 2305, doubles on 753 / 762 and bids
# another two-level suit on 15 / 15.  Fired at half the predicted rate, and
# a clear loss, not a wash.  v16 loses plain in both cells: Some(14) stays
# and the lane closes.  Breakdowns: docs/ml-opt-out/fourth-seat-overcalls.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-sandwich-overcall-16.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-ns both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== sandwich-overcall-16 A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm v16 "$vul" --our-floor american-instinct \
        --ns-sandwich-overcall-five-vulnerable 16
    diffpair v16 base "$vul"
done
log "=== sandwich-overcall-16 A/B done"
