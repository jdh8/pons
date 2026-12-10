#!/bin/sh
# ab-four-level-minor-raise-d15.sh — the four-level minor raise
# (`decision.instinct.four_level_minor_raise`) turned off on top of the
# three-level double floor at 15
# (`decision.instinct.three_level_double_floor`), on the ladder arm, vs BBA,
# four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh four-level-minor-raise-d15 \
#       scripts/ab-four-level-minor-raise-d15.sh \
#       ab-results/four-level-minor-raise-d15
#
#   d15     … --ns-three-level-double-floor 15
#   no4m    … --ns-three-level-double-floor 15 --ns-no-four-level-minor-raise
#
# Why.  Pueue 30 (`scripts/ab-ladder-overbids.sh`, its MEASURED header):
# `no4m` won plain at ns / ew / both and was only non-inferior at none
# (-0.0007 +-0.0011), so the rung stayed on.  Passing instead of the raise
# won every cell (24,810 boards, +0.94 plain / +2.21 PD a board); the loss
# was the 7,574 boards where, their three-level bid live, the hand fell
# through to the generic takeout double (-2.03 / -5.08), 4,344 of them under
# 15 HCP (-2.31 / -5.10).  That double is the one the three-level floor
# gates; `Some(15)` won 4/4 on the ladder (pueue 28) and jdh8 decided the
# flip on 2026-12-09 (held on its `american()` pair), so the base pueue 30
# measured against is not the ladder that ships.
#
# No prediction: the gated doubles become passes or other bids whose value
# pueue 30 did not measure, and the 15+ doubles (3,230, -1.66 / -5.07) stay.
#
# PRE-REGISTERED (2026-12-09, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
# The rule of pueue 30, unchanged:
#   - Plain win in all four cells -> `four_level_minor_raise = false` is
#     proposed to jdh8 as the default, conditional on the three-level floor
#     shipping at 15.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior 4/4 with a PD win 4/4 -> also proposed, as a
#     recorded PD-led change.
#   - Otherwise it stays on.
# Read first: fired per cell, and that every divergent board parts at d15's
# `4m` raise.  Break down by whose bid is live, by what the arm does instead
# (pass, double, `3NT`), by the raiser's HCP and trumps, by our
# vulnerability; the remaining doubles by HCP and by length in their suit.
#
# MEASURED 2026-12-09 at 3f3ee67e (pueue 37, SEED_BASE=1796788657062302298,
# 819200 bd/arm/vul): no4m WINS plain 4/4 and PD 4/4 on top of d15.  First
# branch: four_level_minor_raise = false is proposed to jdh8 as the default,
# conditional on the three-level floor shipping at 15 (that flip is held
# on its smoke-default identity).  IMPs/board, 95% CI, plain / PD:
#   no4m-d15  none  +0.0015 +-0.0010 / +0.0101 +-0.0013   8525 fired
#             ns    +0.0069 +-0.0011 / +0.0194 +-0.0014   7580 fired
#             ew    +0.0056 +-0.0011 / +0.0154 +-0.0015   8418 fired
#             both  +0.0094 +-0.0011 / +0.0230 +-0.0015   7497 fired
# Read first holds on all 32020 boards (each parts at d15's 4C or 4D raise):
# +19158 plain / +55650 PD IMPs.
# Pooled, boards / plain per board / PD per board:
#   instead: pass           28670  +0.87  +2.53
#            double          3316  -1.76  -5.06
#            3S / 3H / 4D      29 / 4 / 1; never 3NT
#   live bid partner's      19524  +1.19  +2.34
#            theirs         12252  -0.43  +0.71   (holds all the doubles)
#            our own          244  +5.20  +5.32
#   raiser 9-11 HCP           622  -1.19  +0.52
#          12-14            19851  +0.95  +3.05
#          15-17             6621  -0.12  -0.73
#          18+               4926  +0.39  -0.08
#   trumps three            10616  +1.18  +2.59
#          four             10191  +0.57  +1.69
#          five              7751  +0.29  +1.23
#          six or more       3462  -0.39  +0.42
#   not vulnerable          16943  +0.34  +1.24
#   vulnerable              15077  +0.89  +2.30
# The 3316 remaining doubles (15+ HCP by the floor):
#   15 / 16 HCP               599 -2.38 -5.41 /  707 -1.24 -4.49
#   17 / 18-19                720 -2.30 -6.30 / 1117 -1.38 -4.52
#   20+                       173 -1.94 -4.51
#   their suit void / one      73 -3.74 -6.68 / 1189 -2.33 -5.19
#     two / three            1129 -1.42 -5.49 /  791 -1.04 -3.97
#     four or more            134 -2.90 -5.83
# The floor cut the fall-through doubles from 7574 (pueue 30) to 3316 and
# turned the none cell; those left lose at every strength and every length
# in their suit.  Lead, not queued: bar the generic takeout double with
# three or more of partner's bid minor.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-four-level-minor-raise-d15.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== four-level-minor-raise-d15 A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
# `notrump_overcall_over_notrump` was on when this was measured and is
# default off since 2026-12-09; both arms spell it out so a rerun still
# measures the same pair.
# FLIPPED 2026-12-10 (jdh8): four_level_minor_raise is off by default and the
# flag is now --ns-four-level-minor-raise (on).  The arms below are spelled
# out so a rerun still measures the same pair.
for vul in $VULS; do
    arm d15 "$vul" --our-floor american-instinct --ns-notrump-overcall-over-notrump --ns-three-level-double-floor 15 --ns-four-level-minor-raise
    arm no4m "$vul" --our-floor american-instinct --ns-notrump-overcall-over-notrump --ns-three-level-double-floor 15
    diffpair no4m d15 "$vul"
done
log "=== four-level-minor-raise-d15 A/B done"
