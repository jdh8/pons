#!/bin/sh
# ab-overcall-raise-fit-split.sh — the raise of partner's two-level overcall
# on nine known trumps while we are not vulnerable
# (`decision.instinct.overcall_raise_fit_not_vulnerable`, default off) on
# top of ten at any vulnerability, on the ladder arm, vs BBA, plain DD +
# perfect defense from one solve.  Arms are sequential and share one
# persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh overcall-raise-fit-split \
#       scripts/ab-overcall-raise-fit-split.sh \
#       ab-results/overcall-raise-fit-split
#
#   f10     … --ns-overcall-raise-fit 10   (the control; proposed as the
#                                           default 2026-12-17)
#   split   … --ns-overcall-raise-fit 10 --ns-overcall-raise-fit-not-vulnerable 9
#
# Cells: none and ew only.  We sit N/S, so at ns and both we are vulnerable
# and split is f10 by construction.
#
# Why.  `scripts/ab-overcall-raise-fit.sh` (read 2026-12-17): the step from
# ten to nine won plain at none and ew (+0.0032 / +0.0031), lost at ns and
# both (-0.0014 / -0.0017) and lost PD in every cell (-0.0042 / -0.0050
# where we are not vulnerable).  By class at none and ew (boards, plain / PD
# IMPs): four cards facing a simple overcall 4,220 +3,657 / -2,209, over
# their `1NT` 1,791 +2,072 / -2,525, three cards facing a jump overcall
# 2,435 -526 / -2,881.  docs/ml-opt-out/overcall-raise-fit.md.
#
# Prediction from that seed: split - f10 about +0.003 plain, -0.0045 PD.
#
# PRE-REGISTERED (2026-12-17, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.
#   - split wins plain against f10 in both cells -> `Some(9)` is proposed to
#     jdh8 beside `overcall_raise_fit = Some(10)`, with the PD loss stated.
#     The flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
#   - If the three-card raise of a jump loses plain summed over the two cells
#     again, the proposal says so and offers a four-card condition, to be
#     authored and measured on its own.
#   - Otherwise the knob stays `None` and the first seed's gain was its own.
# Read first: fired per cell, and that every divergent board parts where
# split bids three of partner's two-level overcall suit on exactly nine
# known trumps and f10 does not (f10 bids a new suit on a few).  Break down
# by the overcall (simple / jump / over `1NT`), major / minor, RHO (pass /
# double), HCP, the overcaller's next call and the final contract.
#
# MEASURED 2026-12-18 at d3f84346 (pueue 2 `overcall-raise-fit-split`,
# SEED_BASE=1797509475089999738, 819200 bd/arm/vul).  IMPs/board +- 95%.
# 8,545 of 8,557 boards are in the rule's shape; on 12 f10 advances in a new
# suit and split raises (+42 / +49 IMPs).  No deal is shared with the first
# seed.
#   cell  fired  plain DD          PD                verdicts
#   split - f10
#   none  4240   +0.0037 +-0.0008  -0.0040 +-0.0009  win / loss
#   ew    4317   +0.0033 +-0.0010  -0.0050 +-0.0011  win / loss
# By class, boards, plain / PD IMPs: four cards facing a simple overcall
# 4,506 +4,555 / -2,216, over their `1NT` 1,740 +1,856 / -2,281, three cards
# facing a jump overcall 2,299 -710 / -2,970.
# VERDICT.  Plain wins both cells: `Some(9)` is proposed to jdh8 beside
# `overcall_raise_fit = Some(10)`, the PD loss stated.  The raise of a jump
# loses plain again, so a four-card condition is offered, not authored.
# Breakdown: docs/ml-opt-out/overcall-raise-fit.md.
# FLIPPED 2026-12-18 (jdh8): `Some(9)` is the default, so the `f10` arm no
# longer turns it off; rerun from a pre-flip checkout.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-overcall-raise-fit-split.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ew}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== overcall-raise-fit-split A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm f10 "$vul" --our-floor american-instinct --ns-overcall-raise-fit 10
    arm split "$vul" --our-floor american-instinct --ns-overcall-raise-fit 10 \
        --ns-overcall-raise-fit-not-vulnerable 9
    diffpair split f10 "$vul"
done
log "=== overcall-raise-fit-split A/B done"
