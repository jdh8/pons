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
# MEASURED 2026-12-18 at 0872a9f3 (pueue 7 `responder-minor-retreat`,
# SEED_BASE=1797541658218710879, 819200 bd/arm/vul).  IMPs/board +- 95%.
# Every divergent board is the retreat against base's pass; responder has
# exactly four cards in the minor on all of them.
#   pair      cell  fired  plain DD          PD                verdicts
#   r10-base  none  140    +0.0000 +-0.0001  +0.0001 +-0.0002  non-inferior / non-inferior
#   r10-base  ns    190    +0.0001 +-0.0001  +0.0003 +-0.0002  non-inferior / win
#   r10-base  ew    136    +0.0001 +-0.0001  +0.0002 +-0.0002  non-inferior / non-inferior
#   r10-base  both  175    +0.0001 +-0.0001  +0.0003 +-0.0002  non-inferior / win
#   r8-base   none  57     +0.0000 +-0.0001  +0.0001 +-0.0001  non-inferior / non-inferior
#   r8-base   ns    79     +0.0001 +-0.0001  +0.0003 +-0.0002  win / win
#   r8-base   ew    56     +0.0000 +-0.0001  +0.0001 +-0.0001  non-inferior / non-inferior
#   r8-base   both  69     +0.0001 +-0.0001  +0.0002 +-0.0002  win / win
#   r10-r8    all four cells non-inferior on both scorers, plain -3 / -18 /
#             +12 / +8 IMPs
# A third of the predicted reach.  Summed over the cells (one deal set, four
# ways): r10 +243 plain / +811 PD IMPs on 641 boards, r8 +244 / +605 on 261.
# The loser is `2♣` facing a three-card club suit (r10: 71 boards, -147 /
# -235); a four-card diamond suit carries the gain (209, +251 / +482).
# VERDICT.  Third branch: plain non-inferior in every cell, no worst-cell
# win on either scorer, so the knob stays `None`.  Breakdown:
# docs/ml-opt-out/responder-preference.md.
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
