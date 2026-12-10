#!/bin/sh
# ab-three-level-fit.sh — the known fit bids three over their live suit bid
# (`decision.instinct.three_level_fit`) on the ladder arm, vs BBA, four
# cells, plain DD + perfect defense from one solve.  Arms are sequential and
# share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh three-level-fit \
#       scripts/ab-three-level-fit.sh ab-results/three-level-fit
#
#   base    … (the default: the three-level raise asks ten points)
#   t10     … --ns-three-level-fit 10
#   t9      … --ns-three-level-fit 9    (the Law)
#   t8      … --ns-three-level-fit 8
#
# Why.  docs/ml-opt-out.md §5, "The three-level fit".  At the BBA anchor
# a8db8257 (net minus ladder, 409,600 boards, none + both) the net bids
# three of a suit our side has named over their live undoubled bid where
# the ladder passes on 7,418 boards, +9,792 plain / +1,324 PD IMPs for the
# net (+0.024 / +0.003 per board), the largest named-suit slice of the "net
# acts, ladder passes" move.  By true combined trumps: 7 or fewer 283
# boards -0.19 plain a board, 8 2,854 / +1.00 (PD -1,416), 9 3,066 / +1.54
# (PD +1,832), 10 1,074 / +1.67, 11 or more 141 / +3.48.  The bidder holds
# under 12 HCP on 5,631 of them: the ladder's three-level raise asks ten
# points and its `reraise_fit` gate nine trumps, so a weak hand with the
# trumps passes.
#
# `Some(n)` bids three of a suit they have not bid when their live undoubled
# bid is a suit bid, three is the cheapest level of ours, and our length
# plus partner's shown minimum reaches `n`, whatever the points.  A ladder
# rule the net arm never runs (docs/ml-opt-out.md §4, first row).
#
# The trace sees only boards the net chose and true trumps, which the bidder
# cannot see; the rule counts shown trumps and also bids where the net
# passes, so no prediction is made.  The arms nest: read each against base,
# and `t9 - t10`, `t8 - t9` for the marginal trump.
#
# PRE-REGISTERED (2026-12-08, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
#   - The widest arm that wins plain in all four cells, and is not beaten on
#     plain by a narrower arm in any cell beyond delta, is proposed to jdh8
#     as the default.  A PD loss against BBA is recorded, not a veto.  The
#     flip is his and owes `scripts/smoke-identity.sh … default`.
#   - No arm wins plain 4/4 -> stays off; trace the worst boards by class
#     before calling it dead.
# DD caveat (docs/measurement.md): a three-level raise on trumps alone is
# part obstruction, which double dummy cannot see, so a wash here is not a
# refutation.
# Read first: fired per cell, and that every divergent board parts at our
# three-level suit bid where base passes over their live undoubled suit bid.
# Break down by who named the suit (bidder, partner, both, nobody), by seat
# (direct, pass-out), by their bid, by the bidder's HCP, by our
# vulnerability, and by whether we or they bought the contract.
#
# MEASURED 2026-12-09 at af88d435 (pueue 29, SEED_BASE=1796730112940744907,
# 819200 bd/arm/vul): t10 WINS plain 4/4 (PD win none / ew, non-inferior ns
# / both); t9 is plain non-inferior at both with a PD loss 4/4; t8 loses.
# First branch: t10 is the widest arm winning plain 4/4 and is proposed to
# jdh8 as the default.  IMPs/board, 95% CI, plain / PD:
#   t10-base  none  +0.0041 +-0.0007 / +0.0024 +-0.0007    2568 fired
#             ns    +0.0035 +-0.0007 / +0.0001 +-0.0008    2406 fired
#             ew    +0.0039 +-0.0008 / +0.0024 +-0.0009    2563 fired
#             both  +0.0031 +-0.0008 / +0.0001 +-0.0009    2388 fired
#   t9-base   none  +0.0141 +-0.0015 / -0.0031 +-0.0017   13687 fired
#             ns    +0.0028 +-0.0016 / -0.0213 +-0.0019   12476 fired
#             ew    +0.0116 +-0.0018 / -0.0052 +-0.0021   13664 fired
#             both  +0.0004 +-0.0018 / -0.0231 +-0.0022   12383 fired
#   t8-base   none  -0.0068 +-0.0027 / -0.0855 +-0.0034   46845 fired
#             ns    -0.0641 +-0.0031 / -0.1596 +-0.0039   41279 fired
#             ew    -0.0206 +-0.0032 / -0.0982 +-0.0041   46668 fired
#             both  -0.0763 +-0.0035 / -0.1678 +-0.0043   40912 fired
# The marginal trump, plain / PD: t9-t10 +0.0100 / -0.0055, -0.0007 /
# -0.0215, +0.0077 / -0.0076, -0.0027 / -0.0232 (the ninth trump wins plain
# where we are not vulnerable and loses PD everywhere); t8-t9 loses every
# cell on both.
# Read first, with one exception: 9883 of the 9925 t10 boards part at our
# three-level suit bid where base passes over their live undoubled suit bid.
# On the other 42 base DOUBLES there (the rule's weight 118 is above the
# generic takeout double): -49 plain / -107 PD IMPs in all.  In t9-t10 that
# class is 956 boards, -364 plain / +326 PD (12 more are the wider arm
# naming another suit).
# t10-base pooled, boards / plain per board / PD per board; no class is
# negative on plain:
#   suit named by partner   7134  +0.99  +0.28
#                 both      2313  +1.71  +0.57
#                 bidder     161  +1.78  +1.17
#                 nobody     275  +2.41  +2.41
#   direct                  6656  +1.20  +0.38
#   pass-out                3227  +1.24  +0.49
#   their 2D / 2H / 2S       290 +1.13 +0.76 / 1462 +1.14 +0.28 / 2372 +1.37
#                           +0.74
#   their 3C / 3D / 3H      2559 +1.05 +0.19 / 1981 +1.20 +0.57 / 1219 +1.38
#                           +0.13
#   0-5 HCP                  850  +1.41  +1.18
#   6-8                     7009  +1.03  +0.12   (PD -0.26 ns, -0.32 both)
#   9-11                    1879  +1.75  +1.16
#   12+                      145  +2.01  +0.92
#   our 3x stands           2122  +2.83  +0.30
#   we buy higher           1863  +3.07  +0.47
#   they buy                5898  +0.04  +0.45
# The plain win is the contracts we play; pushing them higher is a plain
# wash (DD cannot see the obstruction) and a small PD gain.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-three-level-fit.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== three-level-fit A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm t10 "$vul" --our-floor american-instinct --ns-three-level-fit 10
    arm t9 "$vul" --our-floor american-instinct --ns-three-level-fit 9
    arm t8 "$vul" --our-floor american-instinct --ns-three-level-fit 8
    diffpair t10 base "$vul"
    diffpair t9 base "$vul"
    diffpair t8 base "$vul"
    diffpair t9 t10 "$vul"
    diffpair t8 t9 "$vul"
done
log "=== three-level-fit A/B done"
