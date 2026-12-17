#!/bin/sh
# ab-responder-minor-retreat.sh — responder's retreat to two of opener's
# minor over opener's `1NT` rebid in a contested auction, and opener's pass
# of it (`decision.instinct.responder_minor_retreat`, default off), on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh responder-minor-retreat \
#       scripts/ab-responder-minor-retreat.sh ab-results/responder-minor-retreat
#
#   base  … (the knob off, the default: responder passes 1NT)
#   r10   … --ns-responder-minor-retreat 10   (at most 10 HCP)
#   r8    … --ns-responder-minor-retreat 8    (at most 8 HCP)
#
# Why.  `1♦ (1♥) X - 1NT - 2♦ - -`.  With partner's last bid in notrump no
# ladder rule names opener's suit, so the weight-0 Pass wins.  At the anchor
# `d7975402` the net bids two of the minor where the ladder passes on 38
# boards, +103 plain / +149 PD IMPs.  Every ladder pass there with 4+ cards
# in the minor and at most 10 HCP, both tables: 214 boards, two of the minor
# over 1NT, both passed out, +211 +-114 plain / +306 PD; the 64 boards where
# the net retreats give +180 of it and the 145 where it also passes +27
# +-76, so that part is unproven.  Three other seeds, cached boards only:
# 382 boards, +428 +-157 / +670.  11 HCP is a wash and 12+ loses.
#
# Prediction (static, from those tables): r10 fires on about 0.05% of
# boards, about 430 a cell, +0.0005 plain / +0.0007 PD IMPs a board; r8 on
# about 0.03%, +0.0004 / +0.0006.  The step `r10 - r8`, about +0.00015, may
# read only non-inferior.
#
# PRE-REGISTERED (2026-12-17, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  Each arm is read against base, and
# the step `r10 - r8`.  A scorer's verdict is its worst cell.
#   - r10 is proposed to jdh8 as the default if it is a plain win, or plain
#     non-inferior with a PD win, and the step `r10 - r8` is not a plain
#     loss in any cell.  Else r8 on the same test against base.  The flip
#     is his and owes `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior in every cell without a win on either scorer: the
#     knob stays `None`.
#   - A plain loss in any cell owes a trace of the worst boards by class
#     first.
# Read first: fired per cell, and that every divergent board parts where
# the arm bids two of opener's minor and base passes, at responder's turn
# over opener's `1NT` rebid.  Break down by cell, by opener's minor and
# responder's first call (`1♣` after a double is the weak one), by opener's
# true length in the minor, and by LHO's call over the retreat (pass /
# double / bid: the floor answers a bid, and may read the retreat as
# unlimited).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-responder-minor-retreat.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== responder-minor-retreat A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm r10 "$vul" --our-floor american-instinct --ns-responder-minor-retreat 10
    arm r8 "$vul" --our-floor american-instinct --ns-responder-minor-retreat 8
    diffpair r10 base "$vul"
    diffpair r8 base "$vul"
    diffpair r10 r8 "$vul"
done
log "=== responder-minor-retreat A/B done"
