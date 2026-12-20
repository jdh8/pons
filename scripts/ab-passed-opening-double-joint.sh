#!/bin/sh
# ab-passed-opening-double-joint.sh — the passed-opening double's vulnerable
# high floor on top of the length cap, on the ladder arm, vs BBA, the two
# cells where we are vulnerable, plain DD + perfect defense from one solve:
# `decision.instinct.passed_opening_double_high_floor_vulnerable` with
# `decision.instinct.passed_opening_double_high_length = Some(3)` on both
# arms.  Both default off.  Arms are sequential and share one persistent
# fresh seed.
#
#   BOARDS=3276800 scripts/queue-ab.sh passed-opening-double-joint \
#       scripts/ab-passed-opening-double-joint.sh ab-results/passed-opening-double-joint
#
#   l3     … --ns-passed-opening-double-high-length 3   (the control)
#   l3v20  … the same, plus --ns-passed-opening-double-high-floor-vulnerable 20
#
# Why.  `scripts/ab-passed-opening-double-length.sh` (read 2026-12-19) ran
# l3 and v20 each against the default, and both won plain in every cell, so
# its rule proposed both.  It did not measure them together.  408 of v20's
# 1,927 boards were also l3's (opener on four or more cards of their suit)
# and carried +1,729 of its +2,195 plain IMPs.  On the other 1,519 boards
# v20 scored +0.0001 +-0.0002 plain at ns (757 boards, +161 IMPs) and
# +0.0002 +-0.0002 at both (762, +305); PD +0.0016 and +0.0018.  That split
# was chosen after the read.  This run is its honest test: what v20 adds
# once l3 is the default.  It is moot if jdh8 does not flip l3.
#
# Cells.  The knob binds only while we are vulnerable, so none and ew do
# not move and are not run.
#
# Prediction (from that seed's net-of-l3 split).  l3v20 fires on about
# 0.046% of boards (about 1,520 a cell at 3,276,800), +0.0001 plain at ns
# and +0.0002 at both, +0.0016 / +0.0018 PD.  At this size the plain
# half-width is about 0.00014, so ns is expected near the edge of a win.
#
# PRE-REGISTERED (2026-12-19, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
# The rule is the high floor's:
#   - l3v20 wins plain in both cells -> `Some(20)` is proposed to jdh8 as
#     the default beside `passed_opening_double_high_length = Some(3)`.
#     The flip is his and owes `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior in both without winning both -> the knob stays
#     `None`; the PD column is reported and the lane closes as a recorded
#     opt-in.
#   - A plain loss in either cell -> the knob stays `None`, and the worst
#     boards are traced by class first.
# Read first: fired per cell, and that every divergent board parts where l3
# doubles and l3v20 does not, at the opener's turn after `1x - -` with
# partner silent, opener on 18-19 HCP, their live bid at the two level or
# higher, and at the two level opener on three or fewer cards of that suit.
# Break down by cell, by opener's length in their suit (void / singleton /
# doubleton / three; the singleton lost plain on both earlier seeds), by
# their level, by opener's earlier action (first / doubled before / bid
# before), and by how l3's auction ended (their contract doubled or not,
# ours).
#
# MEASURED 2026-12-21 at 8cd7a20c (unsigned twin of 3e957552; pueue 13
# `passed-opening-double-joint`, SEED_BASE=1797728865604331322, 3276800
# bd/arm/vul).  IMPs/board +- 95%.  l3v20 - l3:
#   cell  fired  plain DD          PD                verdicts
#   ns    1402   +0.0001 +-0.0001  +0.0015 +-0.0002  win / win
#   both  1422   +0.0002 +-0.0001  +0.0017 +-0.0002  win / win
# Read first held on all 2,824 divergent boards.  Plain 2/2 meets the rule:
# Some(20) is proposed to jdh8.  Breakdowns:
# docs/ml-opt-out/passed-opening-double.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-passed-opening-double-joint.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-ns both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== passed-opening-double-joint A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm l3 "$vul" --our-floor american-instinct --ns-passed-opening-double-high-length 3
    arm l3v20 "$vul" --our-floor american-instinct --ns-passed-opening-double-high-length 3 \
        --ns-passed-opening-double-high-floor-vulnerable 20
    diffpair l3v20 l3 "$vul"
done
log "=== passed-opening-double-joint A/B done"
