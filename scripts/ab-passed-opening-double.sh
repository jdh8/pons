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
# MEASURED 2026-12-17 at e5b1058a (pueue 6 `passed-opening-double`,
# SEED_BASE=1797464007981579860, 819200 bd/arm/vul).  IMPs/board +- 95%.
# Every divergent board is in the rule's shape (2,293 / 3,557 / 7,019 /
# 7,651 for d15 / d18 / d20 / d38), and the barred hand always passed.
#   cell  fired  plain DD          PD                verdicts
#   d15 - base
#   none  581    +0.0007 +-0.0003  +0.0005 +-0.0003  win / win
#   ns    566    +0.0011 +-0.0003  +0.0011 +-0.0003  win / win
#   ew    577    +0.0011 +-0.0004  +0.0006 +-0.0004  win / win
#   both  569    +0.0015 +-0.0004  +0.0012 +-0.0004  win / win
#   d18 - base
#   none  897    +0.0010 +-0.0003  +0.0010 +-0.0004  win / win
#   ns    882    +0.0016 +-0.0004  +0.0020 +-0.0004  win / win
#   ew    895    +0.0014 +-0.0005  +0.0012 +-0.0005  win / win
#   both  883    +0.0021 +-0.0005  +0.0022 +-0.0005  win / win
#   d20 - base
#   none  1794   +0.0001 +-0.0005  +0.0029 +-0.0006  non-inferior / win
#   ns    1715   +0.0019 +-0.0005  +0.0052 +-0.0007  win / win
#   ew    1792   +0.0010 +-0.0006  +0.0038 +-0.0007  win / win
#   both  1718   +0.0029 +-0.0006  +0.0061 +-0.0008  win / win
#   d38 - base
#   none  1964   -0.0004 +-0.0005  +0.0029 +-0.0006  non-inferior / win
#   ns    1861   +0.0015 +-0.0005  +0.0052 +-0.0007  win / win
#   ew    1964   +0.0005 +-0.0006  +0.0039 +-0.0007  non-inferior / win
#   both  1862   +0.0026 +-0.0007  +0.0062 +-0.0008  win / win
#   d18 - d15
#   none  316    +0.0002 +-0.0002  +0.0005 +-0.0002  win / win
#   ns    316    +0.0005 +-0.0002  +0.0009 +-0.0003  win / win
#   ew    318    +0.0003 +-0.0003  +0.0006 +-0.0003  win / win
#   both  314    +0.0006 +-0.0003  +0.0009 +-0.0003  win / win
#   d20 - d18
#   none  897    -0.0009 +-0.0003  +0.0019 +-0.0004  loss / win
#   ns    833    +0.0003 +-0.0004  +0.0032 +-0.0005  non-inferior / win
#   ew    897    -0.0005 +-0.0004  +0.0026 +-0.0005  loss / win
#   both  835    +0.0008 +-0.0004  +0.0039 +-0.0006  win / win
#   d38 - d20
#   none  170    -0.0005 +-0.0002  -0.0000 +-0.0002  loss / non-inferior
#   ns    146    -0.0004 +-0.0002  +0.0000 +-0.0002  loss / non-inferior
#   ew    172    -0.0005 +-0.0002  +0.0002 +-0.0002  loss / non-inferior
#   both  144    -0.0004 +-0.0002  +0.0001 +-0.0002  loss / non-inferior
# By HCP band barred (IMPs, plain / PD): 12-14 2,293 boards +3,619 / +2,772,
# 15-17 1,264 +1,375 / +2,444, 18-19 3,462 -155 / +9,536, 20+ 632 -1,413 /
# +246.
# VERDICT.  d18 wins plain and PD 4/4 and so does its step from d15; the
# step d20 - d18 is a plain loss at none and ew.  By the rule
# `passed_opening_double_floor = Some(18)` is proposed.  The flip is
# jdh8's.  Breakdown: docs/ml-opt-out/passed-opening-double.md.
# FLIPPED 2026-12-17 (jdh8): `Some(18)` is the crate default now, so this
# runner's `base` arm is no longer the off arm at HEAD; rerun it from a
# checkout before the flip.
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
