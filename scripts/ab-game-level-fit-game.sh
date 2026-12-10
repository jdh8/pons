#!/bin/sh
# ab-game-level-fit-game.sh — the known fit bids over their GAME or higher
# suit bid (`decision.instinct.game_level_fit`, restricted 2026-12-09) on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh game-level-fit-game \
#       scripts/ab-game-level-fit-game.sh ab-results/game-level-fit-game
#
#   base    … (the default: the ladder passes)
#   g10     … --ns-game-level-fit 10   (the Law: 10 trumps for four, 11 for five)
#
# Why.  Pueue 23 (`scripts/ab-game-level-fit.sh`, the rule over any
# four-level or higher suit bid) had no arm winning plain 4/4: f10 was
# non-inferior at ns.  Its trace put the loss on the bid over their `4♣` /
# `4♦`, which is not a game (6,257 boards, -0.55 plain / -1.81 PD a board);
# over their `4♥` / `4♠` f10 was positive in every cell on both scorers
# (7,013 boards, +3.11 / +2.33).  That slice was chosen after the read, so
# it is a lead.  The rule now fires only over their suit game or higher
# (`4♥`, `4♠`, any suit bid from the five level), and this is the
# fresh-seed confirmation.  Twice the boards: the trigger is rarer.
#
# Prediction from pueue 23's slices (their major game plus their five
# level), plain IMPs/board: +0.0082 / +0.0022 / +0.0128 / +0.0060.  The
# five-level slice was a plain loss at ns there (358 boards, -1.80).
#
# PRE-REGISTERED (2026-12-09, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
#   - g10 wins plain in all four cells -> proposed to jdh8 as the default.
#     A PD loss against BBA is recorded, not a veto.  The flip is his and
#     owes `scripts/smoke-identity.sh … default`, and an `american()` pair if
#     that identity moves (the ladder floors some seats of the shipped system).
#   - Anything else -> stays off.  If the five-level slice alone carries a
#     loss at ns, that is recorded as the next cut; it is not applied here.
# Read first: fired per cell, and that every divergent board parts at our
# four- or five-level suit bid where base passes over their live undoubled
# `4♥`, `4♠` or five-level suit bid; none over `4♣` / `4♦`.  Break down by
# their bid (major game / five level), by the level we bid, by who named
# the suit, by our vulnerability, and by whether we or they bought it.
#
# MEASURED 2026-12-09 at 5372b053 (pueue 35, SEED_BASE=1796776834605868071,
# 1638400 bd/arm/vul): g10 WINS plain 4/4; PD wins none / ew / both and
# loses at ns (recorded, not a veto).  First branch: Some(10) is proposed to
# jdh8 as the default.  IMPs/board, 95% CI, plain / PD:
#   g10-base  none  +0.0085 +-0.0006 / +0.0053 +-0.0006   5118 fired
#             ns    +0.0021 +-0.0006 / -0.0007 +-0.0006   4121 fired
#             ew    +0.0136 +-0.0007 / +0.0096 +-0.0008   5265 fired
#             both  +0.0067 +-0.0007 / +0.0038 +-0.0007   4452 fired
# (Predicted from pueue 23's slices: +0.0082 / +0.0022 / +0.0128 / +0.0060.)
# Read first holds on all 18956 boards (our four- or five-level suit bid
# over their live undoubled 4H, 4S or five-level suit bid, base passes;
# none over 4C / 4D): +50562 plain / +29675 PD IMPs.
# Pooled, boards / plain per board / PD per board:
#   their 4H                10358  +3.18  +2.45
#         4S                 4502  +2.84  +1.90
#         5C                 1883  +0.83  -1.23
#         5D                 1596  +1.40  -0.65
#         5H                  617  +1.72  -1.40
#   major game, none         3998  +3.07  +2.37
#               ns           3366  +1.26  +0.28
#               ew           4018  +4.79  +4.01
#               both         3478  +2.85  +2.12
#   five level, none         1120  +1.49  -0.67
#               ns            755  -1.10  -2.73
#               ew           1247  +2.40  -0.28
#               both          974  +1.05  -1.11
#   we bid at four           8131  +3.30  +2.56
#   we bid at five          10825  +2.19  +0.82   (ns: 2282 +0.21 -0.91)
#   suit named by partner    8721  +2.43  +1.59
#                 both       9372  +2.66  +1.35
#                 bidder      497  +5.21  +3.11
#                 nobody      366  +4.91  +4.61
#   not vulnerable          10383  +3.49  +2.36
#   vulnerable               8573  +1.67  +0.61
#   we buy                  13308  +2.65  +0.71   (vulnerable: 6110 +1.33 -0.46)
#   they buy                 5648  +2.71  +3.58
# The next cut, recorded and not applied: the bid over their five-level suit
# bid alone loses at ns (755 boards, -827 plain / -2058 PD in all).
#
# FLIPPED 2026-12-10 (jdh8): the default is Some(10).  The base arm is
# spelled --ns-game-level-fit 14 (never bids) so a rerun still measures it.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-game-level-fit-game.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== game-level-fit-game A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --ns-game-level-fit 14
    arm g10 "$vul" --our-floor american-instinct --ns-game-level-fit 10
    diffpair g10 base "$vul"
done
log "=== game-level-fit-game A/B done"
