#!/bin/sh
# ab-ladder-overbids.sh — two of the ladder's bids the net passes: the
# four-level raise of partner's minor
# (`decision.instinct.four_level_minor_raise`) and the notrump overcall over
# their notrump (`decision.instinct.notrump_overcall_over_notrump`), each
# turned off against the base on the ladder arm, vs BBA, four cells, plain
# DD + perfect defense from one solve.  Arms are sequential and share one
# persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh ladder-overbids \
#       scripts/ab-ladder-overbids.sh ab-results/ladder-overbids
#
#   base    … --ns-notrump-overcall-over-notrump (both rules on)
#   no4m    … the same plus --ns-no-four-level-minor-raise
#   no2nt   … (the default since 2026-12-09)
#
# Why.  docs/ml-opt-out.md §5, "Two overbids".  At the BBA anchor a8db8257
# (net minus ladder, 409,600 boards, none + both):
#   - The ladder bids `4♣` or `4♦` where the net passes on 1,778 boards,
#     +3,481 plain / +7,750 PD IMPs for the net, every one in a suit our
#     side had named.  Partner's own three-level bid is live on 1,102 of
#     them: undoubled 977 / +1,770 / +3,863, doubled 125 / +649 / +834; they
#     had bid over it on 674 / +1,062 / +3,053.  The largest auctions are
#     opener's raise of a jump raise: `1♣ (1♦) 3♣ -` then `4♣` 115 boards
#     +277 plain / +611 PD, `1♣ (1♥) 3♣ -` 119 / +221 / +586,
#     `1♦ (1♠) 3♦ -` 116 / +195 / +433.  The raise ladder's top rung is
#     three-card support and 13 points in any suit; in a minor it is not
#     game.
#   - The ladder bids `2NT` where the net passes on 337 boards, +1,114 plain
#     / +2,642 PD, with 15 to 17 HCP on 318 of them.  Their live bid is `1NT`
#     on 217 (+850 / +1,899, +3.9 plain a board): `(1NT) - -` 94 boards,
#     `(1♠) - (1NT)` 48.  The natural notrump overcall (15 to 18, balanced,
#     their suits stopped) bids at the cheapest level whatever they bid.
# Both are ladder rules the net arm never runs (docs/ml-opt-out.md §4,
# first row).  The two lanes share no auction, so each arm is read against
# base on its own.
#
# The trace sees only boards where the net passes; each knob also removes
# bids the net makes, so no prediction is made.
#
# PRE-REGISTERED (2026-12-08, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
# For each arm separately:
#   - Plain win in all four cells -> the knob is proposed to jdh8 as
#     default off.  PD is expected to win with it; a PD loss against BBA is
#     recorded, not a veto.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior 4/4 (every lower bound above -delta) with a PD win
#     4/4 -> also proposed, as a recorded PD-led change.
#   - Otherwise it stays on; read the classes below before calling it dead.
# Read first: fired per cell, and that every divergent board parts at
# base's `4m` raise (no4m) or base's notrump overcall over their notrump
# (no2nt).  no4m: break down by whether partner's bid or theirs is live, by
# what the arm does instead (pass, `3NT`, `5m`, double), by the raiser's
# points and trumps.  no2nt: by their live bid (`1NT`, a two-level response
# to it), by seat, by what the arm does instead (pass, double, a suit), by
# HCP.  Both by our vulnerability.
#
# MEASURED 2026-12-09 at 6b3bb10e (pueue 30, SEED_BASE=1796747254046908266,
# 819200 bd/arm/vul): no2nt WINS plain and PD 4/4 and is proposed to jdh8 as
# default off (first branch).  no4m wins plain at ns / ew / both and is only
# non-inferior at none, PD inconclusive at none: neither branch, it STAYS ON.
# IMPs/board, 95% CI, plain / PD:
#   no4m-base   none  -0.0007 +-0.0011 / -0.0014 +-0.0015    8561 fired
#               ns    +0.0025 +-0.0012 / +0.0080 +-0.0016    7750 fired
#               ew    +0.0028 +-0.0012 / +0.0028 +-0.0016    8453 fired
#               both  +0.0049 +-0.0012 / +0.0102 +-0.0016    7665 fired
#   no2nt-base  none  +0.0013 +-0.0004 / +0.0037 +-0.0005     677 fired
#               ns    +0.0026 +-0.0004 / +0.0050 +-0.0006     682 fired
#               ew    +0.0016 +-0.0004 / +0.0042 +-0.0006     660 fired
#               both  +0.0031 +-0.0005 / +0.0056 +-0.0007     707 fired
# Read first holds on every board: all 32429 no4m boards part at base's 4C
# (16061) or 4D (16368), all 2726 no2nt boards at base's 2NT (2369) or 3NT
# (357) over their notrump.
# no4m-base pooled, boards / plain per board / PD per board:
#   partner's bid live        19232  +0.99  +1.86   (593 of them doubled)
#   our own bid live, doubled   325  +4.70  +4.45
#   their bid live            12872  -0.99  -1.63
#     arm passes               5253  +0.51  +3.35
#     arm doubles              7574  -2.03  -5.08
#     arm bids                   45  -1.47  -2.67   (16 of them 3NT)
#   arm passes, all           24810  +0.94  +2.21
#   doubler under 15 HCP       4344  -2.31  -5.10
#   doubler 15+ HCP            3230  -1.66  -5.07
#   3 / 4 / 5 / 6+ trumps     10449 +1.11 +2.02 / 10201 +0.12 +0.12 /
#                              8271 -0.36 -0.36 / 3508 -0.60 -0.91
#   9-11 / 12-14 HCP            621 -0.57 +0.97 / 20287 +0.35 +1.06
#   15-17 / 18+                6380 -0.15 -0.85 /  5141 +0.36 -0.11
#   base 4C / 4D              16061 +0.50 +0.77 / 16368 -0.01 +0.23
# The arm never bids 5m.  Per cell, plain IMPs per board dealt, the passes /
# the doubles: none +0.0035 / -0.0041, ns +0.0087 / -0.0062, ew +0.0062 /
# -0.0033, both +0.0100 / -0.0052.  Passing instead of the minor raise wins
# every cell; the knob loses where the hand falls through to the generic
# takeout double of their three-level bid (the arm's final contract is 3NT
# on 6748 boards, -2.92 plain / -6.99 PD).  Re-measure owed on top of
# `three_level_double_floor` 15, which gates the under-15 doubles of their
# three-level bids (scripts/ab-four-level-minor-raise-d15.sh).
# no2nt-base pooled:
#   their 1NT live             2014  +1.90  +5.43
#   their 2NT live              272  +7.11  +9.50   (base bids 3NT)
#   their 2C/2D/2H/2S over 1NT  355  +2.97  +3.14
#   their three-level bid        85  +3.34  +5.66
#   direct / pass-out          1990 +2.28 +4.28 /  736 +3.50 +8.96
#   arm passes                 2261  +2.64  +6.00
#   arm doubles                 200  +1.73  +1.33
#   arm bids a suit             265  +2.97  +4.80
#   15 / 16 / 17 / 18 HCP      1176 +3.31 +6.36 / 743 +3.42 +6.80 /
#                               498 +0.54 +3.19 / 309 +1.30 +3.20
#   (1NT) - -                   712  +3.37  +8.82
#   (1S) - (1NT)                702  +0.15  +1.78
#   (1H) - (1NT)                280  +0.98  +3.89
#   (1D) - (1NT)                296  +3.15  +7.28
# No class above is negative on plain.
# FLIPPED 2026-12-09 (jdh8): `notrump_overcall_over_notrump` is default off.
# The arms below are spelled out so a rerun still measures the same pairs.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-ladder-overbids.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== ladder-overbids A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
# FLIPPED 2026-12-10 (jdh8): four_level_minor_raise is off by default and the
# flag is now --ns-four-level-minor-raise (on).  The arms below are spelled
# out so a rerun still measures the same pair.
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --ns-notrump-overcall-over-notrump --ns-four-level-minor-raise
    arm no4m "$vul" --our-floor american-instinct --ns-notrump-overcall-over-notrump
    arm no2nt "$vul" --our-floor american-instinct --ns-four-level-minor-raise
    diffpair no4m base "$vul"
    diffpair no2nt base "$vul"
done
log "=== ladder-overbids A/B done"
