#!/bin/sh
# ab-game-level-fit.sh — the known fit bids over their four-level or higher
# suit bid (`decision.instinct.game_level_fit`) on the ladder arm, vs BBA,
# four cells, plain DD + perfect defense from one solve.  Arms are sequential
# and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh game-level-fit \
#       scripts/ab-game-level-fit.sh ab-results/game-level-fit
#
#   base    … (the default: the ladder passes)
#   f10     … --ns-game-level-fit 10   (the Law: 10 trumps for four, 11 for five)
#   f9      … --ns-game-level-fit 9
#   f8      … --ns-game-level-fit 8
#
# Why.  Worklist item 3 of docs/ml-opt-out.md §5, the ladder's passes.  At
# the BBA anchor 9285a501 (net minus ladder, 409,600 boards, none + both) the
# net bids four or five of a suit over their undoubled four- or five-level
# suit bid where the ladder passes on 3,469 boards: +13,904 plain / +8,274
# PD IMPs for the net (+0.034 / +0.020 per board), the sharpest slice of the
# "net acts, ladder passes" move and positive on PD too.  By true combined
# trumps: 8 +4.13 plain per board, 9 +4.43, 10 +4.20, 11+ +3.63, 7 or fewer
# -0.80.  The ladder has no rule there: its raise ladder stops at a
# 13-point four-level raise.
#
# `Some(n)` bids the cheapest four-level bid of a suit they have not bid on
# `n` known trumps (our length plus partner's shown minimum), the cheapest
# five-level bid on `n + 1`.  A ladder rule the net arm never runs
# (docs/ml-opt-out.md §4, first row).
#
# The trace sees only boards the net chose; the rule also bids where the net
# passes, so no prediction is made.  The arms nest by known fit, which the
# dumps do not record: read each arm against base, and `f9 - f10`,
# `f8 - f9` for the marginal trump.
#
# PRE-REGISTERED (2026-12-08, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
#   - The widest arm that wins plain in all four cells, and is not beaten on
#     plain by a narrower arm in any cell beyond delta, is proposed to jdh8
#     as the default.  A PD loss against BBA is recorded, not a veto.  The
#     flip is his and owes `scripts/smoke-identity.sh … default`.
#   - No arm wins plain 4/4 -> stays off; trace the worst boards by class
#     before calling it dead.
# Read first: fired per cell, and that every divergent board parts at our
# four- or five-level suit bid where base passes over their live undoubled
# four-level or higher suit bid.  Break down by level (four / five), by who
# named the suit (bidder, partner, both), by their bid, by our
# vulnerability, and by whether we or they bought the contract.
#
# MEASURED 2026-12-09 at 700da77f (pueue 23, SEED_BASE=1796672608770864267,
# 819200 bd/arm/vul): NO ARM WINS PLAIN 4/4, the knob stays `None`.  f10 wins
# plain none / ew / both and is non-inferior ns, with a PD loss ns; f9 and f8
# lose.  IMPs/board, 95% CI, plain / PD:
#   f10-base  none  +0.0085 +-0.0011 / +0.0031 +-0.0011    4183 fired
#             ns    +0.0005 +-0.0011 / -0.0049 +-0.0011    3301 fired
#             ew    +0.0121 +-0.0012 / +0.0064 +-0.0013    4240 fired
#             both  +0.0037 +-0.0012 / -0.0010 +-0.0012    3445 fired
#   f9-base   none  +0.0004 +-0.0023 / -0.0275 +-0.0024   17612 fired
#             ns    -0.0329 +-0.0024 / -0.0538 +-0.0025   13543 fired
#             ew    +0.0218 +-0.0025 / -0.0118 +-0.0028   18141 fired
#             both  -0.0161 +-0.0026 / -0.0375 +-0.0027   14380 fired
#   f8-base   none  -0.0697 +-0.0036 / -0.1355 +-0.0038   38215 fired
#             ns    -0.1387 +-0.0039 / -0.1810 +-0.0041   29542 fired
#             ew    -0.0271 +-0.0039 / -0.1151 +-0.0044   40421 fired
#             both  -0.1073 +-0.0041 / -0.1572 +-0.0043   32189 fired
# The marginal trump, plain: f9-f10 -0.0076 / -0.0333 / +0.0099 / -0.0196
# (PD loss 4/4), f8-f9 -0.0687 / -0.1048 / -0.0478 / -0.0903.
# All 15169 f10 boards part at our four- or five-level suit bid where base
# passes over their live undoubled four-level or higher suit bid.  (f9-f10
# 28 boards and f8-f9 180 are the wider arm naming a cheaper suit where the
# narrower one also bids: the nesting.)  f10-base pooled, boards / plain per
# board / PD per board:
#   their 4H or 4S    7013  +3.11  +2.33   (plain IMPs by cell +5793 / +2414
#                                           / +8818 / +4758, PD +4492 / +839
#                                           / +7365 / +3611: positive 4/4 on
#                                           both)
#   their 4C or 4D    6257  -0.55  -1.81   (plain by cell +256 / -1330 / -505
#                                           / -1884)
#   their five level  1899  +1.06  -1.08   (plain by cell +886 / -645 / +1628
#                                           / +148)
#   we bid four      10005  +0.85  -0.16
#   we bid five       5164  +2.29  +0.88
#   suit: bidder's     460  +5.34  +4.58
#         partner's   7049  +1.26  +0.21
#         both named  7377  +1.07  -0.24
#         unnamed      283  +3.98  +4.12
#   we buy           10743  +1.39  -0.64
#   they buy          4426  +1.21  +2.21
# The loss is the bid over their four of a minor, which is not a game: they
# were not there on values and we push them into one or go down ourselves.
# Over their major game the rule pays in every cell on both scorers.  That
# slice was picked after the read, so it is a lead, not a verdict: the
# confirmation is a fresh-seed A/B of the rule restricted to their game.
# RESTRICTED 2026-12-09: the rule now fires only over their suit game or
# higher, so this runner no longer reproduces the numbers above (check out
# 700da77f for that).  The confirmation is `scripts/ab-game-level-fit-game.sh`.
#
# FLIPPED 2026-12-10 (jdh8): the default is Some(10).  The base arm is
# spelled --ns-game-level-fit 14 (never bids) so a rerun still measures it.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-game-level-fit.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== game-level-fit A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --ns-game-level-fit 14
    arm f10 "$vul" --our-floor american-instinct --ns-game-level-fit 10
    arm f9 "$vul" --our-floor american-instinct --ns-game-level-fit 9
    arm f8 "$vul" --our-floor american-instinct --ns-game-level-fit 8
    diffpair f10 base "$vul"
    diffpair f9 base "$vul"
    diffpair f8 base "$vul"
    diffpair f9 f10 "$vul"
    diffpair f8 f9 "$vul"
done
log "=== game-level-fit A/B done"
