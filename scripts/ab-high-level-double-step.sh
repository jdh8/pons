#!/bin/sh
# ab-high-level-double-step.sh — one count either side of the ladder's
# high-level penalty double (`decision.instinct.double_over_our_game`,
# `decision.instinct.high_level_double`) on the ladder arm, vs BBA, four
# cells, plain DD + perfect defense from one solve.  Arms are sequential and
# share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh high-level-double-step \
#       scripts/ab-high-level-double-step.sh ab-results/high-level-double-step
#
#   ctl   … --ns-double-over-our-game 14 --ns-high-level-double 19
#   g13   … --ns-double-over-our-game 13 --ns-high-level-double 19
#   g15   … --ns-double-over-our-game 15 --ns-high-level-double 19
#   h18   … --ns-double-over-our-game 14 --ns-high-level-double 18
#   h20   … --ns-double-over-our-game 14 --ns-high-level-double 20
#
# Why.  `scripts/ab-high-level-double.sh` (pueue `high-level-double`, read
# 2026-12-12) has `g14h19` winning plain 4/4 against the default, and it is
# the arm proposed to jdh8.  The counts came from a replay sized on the
# anchor's boards.  On the A/B's own boards, by true combined HCP: over our
# game the double still gains at 18-19 (6,067 boards, +0.73 plain a board)
# and loses below (2,450 boards, -1.86); otherwise it loses at 18-19 (2,516,
# -1.98) and at 20-21 (8,384, -0.56) and gains from 22.  The rule counts our
# HCP plus partner's shown floor, not true HCP, so whether 13 or 15, 18 or
# 20 is the better count is not readable from that run.
#
# PRE-REGISTERED (2026-12-12, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md);
# against BBA a PD loss is recorded and is no veto.  Each arm is read
# against `ctl`.
#   - An arm that wins plain in all four cells replaces its count in the
#     proposal to jdh8 (13 or 15 for 14; 18 or 20 for 19).  Both arms of one
#     knob cannot win; if both knobs move, the two moves are proposed
#     together as a recorded gap (never measured as one arm).
#   - Otherwise 14 and 19 stand.  A step that is plain non-inferior 4/4 is
#     recorded as flat; a step with a plain loss in any cell is recorded as
#     the wrong side.
#   - Nothing flips on this run: the flip is jdh8's and owes
#     `scripts/smoke-identity.sh ... default`.
# Read first: fired per cell, and that every divergent board parts at one
# arm's double where the other passes.  Break down by cell, by their bid,
# and by true combined HCP.
#
# MEASURED 2026-12-12 at 2c757fe2 (queued as 6b793418 before signing; pueue
# `high-level-double-step`, SEED_BASE=1797035599229508769, 819200
# bd/arm/vul), arm - ctl, plain DD IMPs/board +- 95% (fired), cells none /
# ns / ew / both:
#   g13   -0.0009+-0.0003 (616)   -0.0013+-0.0003 (494)
#         -0.0000+-0.0005 (680)   -0.0006+-0.0004 (626)
#   g15   +0.0002+-0.0004 (751)   +0.0011+-0.0003 (532)
#         -0.0011+-0.0005 (867)   +0.0000+-0.0004 (742)
#   h18   -0.0046+-0.0009 (4189)  -0.0054+-0.0008 (3175)
#         -0.0028+-0.0011 (4363)  -0.0045+-0.0010 (3316)
#   h20   -0.0003+-0.0007 (2709)  +0.0015+-0.0005 (1908)
#         -0.0030+-0.0009 (2920)  -0.0003+-0.0007 (2054)
# PD is flat: every cell within +-0.0002 of zero except h18 ew -0.0006
# +-0.0003 and h20 ew +0.0004 +-0.0002.
# No arm wins plain 4/4: 14 and 19 stand.  Every step has a plain loss in
# some cell, so all four are the wrong side: g13 at none, ns, both; h18 in
# all four beyond delta; g15 and h20 at ew, while both win at ns and wash
# at none and both.  Every divergent board parts at one arm's double where
# the other passes, by our side: g13 doubles where ctl passes (2416), g15
# passes where ctl doubles (2892), h18 doubles (15043), h20 passes (9591).
# By true combined HCP, plain per board: g13's extra doubles -3.46 at <=17
# (1269), +0.48 at 18-19 (654), +2.05 at 20-21 (305); g15's withheld
# doubles +2.76 at <=17 (959), -2.30 at 20-21 (654), -5.09 at 22-23 (211);
# h18's extra doubles -2.04 at 18-19 (5990), -1.15 at 20-21 (4940), +3.89
# at 24+ (1279); h20's withheld doubles +1.64 at 18-19 (2144), +0.53 at
# 20-21 (3814), -0.93 at 22-23 (2035), -3.80 at 24+ (1515).  By their bid:
# h18 loses at the four level (13842, -1.15) and gains at the five (1201,
# +1.41); h20 is flat at the four (8577, +0.15) and loses at the five
# (1014, -2.96).  Open, not queued: a vulnerability split (the stricter
# counts win only at ns) and a four- against five-level split of
# `high_level_double`.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-high-level-double-step.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== high-level-double-step A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm ctl "$vul" --our-floor american-instinct --ns-double-over-our-game 14 \
        --ns-high-level-double 19
    arm g13 "$vul" --our-floor american-instinct --ns-double-over-our-game 13 \
        --ns-high-level-double 19
    arm g15 "$vul" --our-floor american-instinct --ns-double-over-our-game 15 \
        --ns-high-level-double 19
    arm h18 "$vul" --our-floor american-instinct --ns-double-over-our-game 14 \
        --ns-high-level-double 18
    arm h20 "$vul" --our-floor american-instinct --ns-double-over-our-game 14 \
        --ns-high-level-double 20
    diffpair g13 ctl "$vul"
    diffpair g15 ctl "$vul"
    diffpair h18 ctl "$vul"
    diffpair h20 ctl "$vul"
done
log "=== high-level-double-step A/B done"
