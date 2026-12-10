#!/bin/sh
# ab-wide-two-level-double-floor.sh — an HCP floor for the second takeout
# double of their two-level bid by a one-of-a-suit opener (direct seat) or a
# 1NT bidder, facing a silent partner
# (`decision.instinct.wide_two_level_double_floor`) on the ladder arm, vs BBA,
# four cells, plain DD + perfect defense from one solve.  Arms are sequential
# and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh wide-two-level-double-floor-19 \
#       scripts/ab-wide-two-level-double-floor.sh \
#       ab-results/wide-two-level-double-floor-19
#
# ROUND 2 (queued 2026-12-07, READ below): the narrowed gate, run directly.
#
#   base    … (no floor, the default)
#   f19     … --ns-wide-two-level-double-floor 19
#
# Round 1 (below) picked the scope and the floor off its own boards; this is
# the confirmation on a fresh seed.  Predicted plain: none +0.0061, ns
# +0.0135, ew +0.0087, both +0.0166.  Read: fired per cell; check that every
# divergent board parts at our pass where base doubles a two-level suit bid,
# that our first call was 1NT or a one-of-a-suit opening with RHO just acting,
# and that the doubler holds at most 18 HCP.  Same classes by HCP as round 1;
# read the pass-out 1NT overcaller apart (15-16 HCP lost there, 17-18 gained).
# Verdict as in round 1.  A default flip is jdh8's and owes
# `scripts/smoke-identity.sh … default`.
#
# MEASURED 2026-12-07 at 978459ae (pueue 15, SEED_BASE=1796639108830033854,
# 819200 bd/arm/vul): f19 WON 4/4 on plain and 4/4 on PD, on the prediction.
# IMPs/board, 95% CI, plain / PD:
#   f19   none  +0.0069 +-0.0010 / +0.0189 +-0.0013    6051 fired
#         ns    +0.0139 +-0.0012 / +0.0262 +-0.0015    5717 fired
#         ew    +0.0092 +-0.0012 / +0.0205 +-0.0014    5897 fired
#         both  +0.0168 +-0.0014 / +0.0283 +-0.0016    5688 fired
# All 23353 divergent boards part at our pass where base doubles a two-level
# suit bid, partner silent, first call 1NT or a one-of-a-suit opening in the
# direct seat, doubler at most 18 HCP (on 1819 we had also acted again in
# between).  Pooled, boards / plain per board / PD per board:
#   1-suit opening  direct   10555  +2.23  +2.77   (every HCP 12-18 gains,
#                                                   +2.70 at 12 to +1.44 at 17)
#   1NT opening     direct    3034  +1.74  +5.08   pass-out  2367  +1.81  +4.93
#   1NT overcall    direct    1982  +1.27  +3.84   pass-out  5415  +0.51  +2.40
# The pass-out 1NT overcaller splits as in round 1: 15-16 HCP 2993 boards
# -0.51 plain / +0.37 PD per board (-1524 / +1118 IMPs), 17-18 HCP 2422
# boards +1.77 / +4.91.  By cell that class is none -0.17, ew +0.05, ns
# +0.85, both +1.31 plain per board; every other class gains in every cell.
# FLIPPED 2026-12-07 (jdh8): the default is Some(19).  The arms below are
# spelled out so a rerun still measures the floor: base = floor 0 (none).
#
# ROUND 1 (2026-12-07, the wide gate at 05a25d4f; check that commit out to
# rerun it).  It also gated the one-level suit overcaller and the doubler.
#
# Why.  `two_level_double_floor` (default 15, scripts/ab-two-level-double-floor.sh)
# gates the double only after a two-level suit first call.  The anchor diff at
# 9285a501 (net minus ladder, 409600 boards, none + both; docs/ml-opt-out.md
# §5 "Wider two-level second doubles") shows the same double losing after
# other first calls, the net passing where the ladder doubles, plain / PD:
#   we opened 1NT                      702   +1425 / +3892
#   we overcalled 1NT                  388    +776 / +1720
#   we opened 1-suit, direct seat      732   +1576 / +2435
#   we opened 1-suit, pass-out seat    432    +101 / +1539   (12-14 HCP -133)
#   takeout double, direct seat        210    +346 /  +646
#   takeout double, pass-out seat       86     -31 /  +249
# The ladder is right on opener's reopening double, so that seat is exempt.
#
#   base    … (no floor, the default)
#   never   … --ns-wide-two-level-double-floor 38 (no such double at all)
#
# The floor binds when we have already made a non-pass call other than a
# two-level suit bid, partner has only passed, and their live bid is at the
# two level, unless we opened one of a suit and sit in the pass-out seat.
# The one-level suit overcaller's second double is in scope although the
# trace has no row for it.  Any floor nests inside `never`, so read floors off
# `never` by the doubler's HCP.
#
# Read: fired per cell; check that every divergent board parts at our pass
# where base doubles a two-level bid, and that none is opener's pass-out
# reopening double or follows a two-level suit first call.  Break `never`
# down by class (first call: 1NT opening, 1NT overcall, 1-suit opening,
# 1-suit overcall, double; crossed with direct versus pass-out seat), and
# within each class by doubler HCP (12, 13, 14, 15, 16, 17, 18+) and by
# length in the doubled suit.  A class that loses leaves the gate; a 1NT
# opener is 15-17, so there the only floors that bind are 16, 17 and never,
# and one HCP floor may not fit every class (then the knob needs a scope, a
# code change to flag, not to guess here).  Verdict per docs/measurement.md
# and docs/ml-opt-out.md §4: plain DD is the verdict, PD the guard; delta =
# 0.002 IMPs/board.  A ladder rule; `american()` is checked by the seeded
# `smoke-default` identity (`scripts/smoke-identity.sh … default`) if the
# default flips.
#
# MEASURED 2026-12-07 at 05a25d4f (pueue 11, SEED_BASE=1796584208288915937,
# 819200 bd/arm/vul): `never` WON 4/4 on plain and 4/4 on PD, but two of the
# five classes lose.  IMPs/board, 95% CI, plain / PD:
#   never none  +0.0015 +-0.0013 / +0.0219 +-0.0016   10273 fired
#         ns    +0.0128 +-0.0015 / +0.0354 +-0.0019    9778 fired
#         ew    +0.0059 +-0.0015 / +0.0260 +-0.0018   10055 fired
#         both  +0.0175 +-0.0017 / +0.0390 +-0.0020    9705 fired
# Every divergent board (39811 rows) parts at our pass where base doubles a
# two-level suit bid, partner silent; no exempt reopening double, no two-level
# suit first call.  Pooled, boards / plain per board / PD per board:
#   1-suit opening  direct   11699  +1.81  +2.69
#   1NT opening     direct    3086  +1.92  +5.27   pass-out  2379  +1.90  +4.83
#   1NT overcall    direct    1874  +1.67  +4.12   pass-out  5205  +0.38  +2.33
#   1-suit overcall direct    1664  -0.17  +1.47   pass-out   895  -0.99  +0.78
#   double          direct    6722  +0.01  +1.53   pass-out  6287  -0.76  +1.22
# The overcaller and the doubler lose on plain at none and ew at every floor
# 15-19: they leave the gate.  Opener gains at 12-18 HCP in all four cells and
# washes at 19+, so one floor, 19, fits what stays (1NT hands hold at most 18).
# 1-suit opener (direct) + any 1NT first call at 19, read off `never`:
#   f19   none  +0.0061 +-0.0010 / +0.0180 +-0.0013    5959 fired
#         ns    +0.0135 +-0.0012 / +0.0258 +-0.0015    5644 fired
#         ew    +0.0087 +-0.0012 / +0.0197 +-0.0014    5827 fired
#         both  +0.0166 +-0.0013 / +0.0281 +-0.0016    5595 fired
# Scope and floor were picked on these boards, so round 2 runs the narrowed
# gate on a fresh seed.  Default stays None until jdh8 flips it.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-wide-two-level-double-floor.sh RESULTS_DIR}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence'
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== wide-two-level-double-floor A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --ns-wide-two-level-double-floor 0
    arm f19 "$vul" --our-floor american-instinct --ns-wide-two-level-double-floor 19
    diffpair f19 base "$vul"
done
log "=== wide-two-level-double-floor A/B done"
