#!/bin/sh
# ab-passed-opening-double.sh — an HCP floor for the takeout double by an
# opener whose partner passed the opening
# (`decision.instinct.passed_opening_double_floor`, default off), on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh passed-opening-double \
#       scripts/ab-passed-opening-double.sh ab-results/passed-opening-double
#
#   base  … (the knob off, the default: 12 HCP with shape, or 17 points)
#   d15   … --ns-passed-opening-double-floor 15
#   d18   … --ns-passed-opening-double-floor 18
#   d20   … --ns-passed-opening-double-floor 20
#   d38   … --ns-passed-opening-double-floor 38   (never)
#
# Why.  `1♦ - - (1♠) X`, `1♣ - - (X) - (1♥) - - X`: partner passed our
# one-level suit opening over LHO's pass, so partner is short of a response
# and no trap pass sits behind the double.  At the anchor `b8a0adab` (net
# minus ladder, 409,600 boards, none and both) the ladder's opener makes
# this double, partner still silent, at or after the first divergence on
# 872 boards, +1,640 plain / +2,442 PD IMPs for the net.  Every band loses:
# 12-14 HCP 285 boards +417 / +671, 15-17 179 +378 / +411, 18-19 338 +645 /
# +1,135, 20+ 70 +200 / +225.  On 374 of the boards the double is the first
# divergent call (+526 / +550; the net passes on 125 of them and bids a
# suit or notrump on the rest); on 498 an earlier call already differed
# (+1,114 / +1,892), 130 of them the net's redouble of `1x - - (X)` on 18+
# (+445 / +782), after which the net passes their advance and the ladder,
# having passed, doubles it.  docs/ml-opt-out/passed-opening-double.md.
#
# Prediction, an upper bound (the later boards carry an earlier call's
# swing too, and the hand barred from doubling falls to the ladder's other
# rules, mostly a pass, where the net often bids): d15 at most +0.0010
# plain / +0.0016 PD IMPs a board, d18 +0.0019 / +0.0026, d20 +0.0035 /
# +0.0054, d38 +0.0040 / +0.0060 on 0.21% of boards.  The boards where the
# net itself passes at that turn are 345, +899 / +1,577: expect d38 near
# +0.0022 / +0.0039.
#
# PRE-REGISTERED (2026-12-17, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  Each arm is read against base, and
# the steps `d18 - d15`, `d20 - d18`, `d38 - d20`.  A scorer's verdict is
# its worst cell.
#   - Walk up from d15.  The highest floor that wins plain in all four
#     cells against base, with no step up to it a plain loss in any cell,
#     is proposed to jdh8 as the default.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`: the node is competitive (we
#     opened), so shipped `american()` answers with the net and should not
#     consult the rule.
#   - No arm wins plain 4/4 -> the knob stays `None`.
#   - A plain loss in any cell of an arm or a step owes a trace of the
#     worst boards by class first (the usual culprits: the strong hand that
#     now passes out their partscore with a game on, the two-suiter that
#     had no other call, their balancing `1NT`).
# Read first: fired per cell, and that every divergent board parts where
# base doubles and the arm does not, at the opener's turn after `1x - -`
# with partner silent.  Break down by cell, by HCP band, by the sequence
# (their balancing overcall / their double and advance), by the level of
# their live bid, by what the arm bids instead (pass / a suit / notrump),
# and by the final contract (theirs undoubled, ours, theirs doubled).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-passed-opening-double.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== passed-opening-double A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    for floor in 15 18 20 38; do
        arm "d$floor" "$vul" --our-floor american-instinct --ns-passed-opening-double-floor "$floor"
        diffpair "d$floor" base "$vul"
    done
    diffpair d18 d15 "$vul"
    diffpair d20 d18 "$vul"
    diffpair d38 d20 "$vul"
done
log "=== passed-opening-double A/B done"
