#!/bin/sh
# ab-doubled-artificial-runout.sh — the ladder runs from RHO's double of
# partner's artificial bid (`decision.instinct.doubled_artificial_runout`),
# ladder arm vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh doubled-artificial-runout \
#       scripts/ab-doubled-artificial-runout.sh ab-results/doubled-artificial-runout
#
#   base    … --no-ns-doubled-artificial-runout (the ladder passes the
#             doubled bid out)
#   run     … (the default since 2026-12-09)
#
# Why.  docs/ml-opt-out.md §5, "The doubled artificial bid".  At the BBA
# anchor a8db8257 (net minus ladder, 409,600 boards, none + both) the net
# bids a suit at the two to four level over RHO's double of partner's live
# bid where the ladder passes on 2,144 boards, +9,003 plain / +6,996 PD IMPs
# for the net, natural bids included.  The sharp part is partner's
# artificial bid: `(1♠) 2♠ (X)` then `3♥` 54 boards +634 plain (+11.7 a
# board), `(1♥) 2♥ (X)` then `2♠` 47 / +592, partner's doubled `2NT` 175 /
# +1,469, `2M - 2NT - 3♣ (X)` 32 / +464, `1♦ - 1♠ - 1NT - 2♣ (X)` then
# `2♦` 50 / +375.  The book authors the clean
# continuation only; over the double the ladder has no rule and passes a
# contract nobody has trumps for.
#
# `run` bids the cheapest level of the suit with the longest known fit among
# those partner has shown (five cards on any holding, four on a known
# seven-card fit) when the reading says the doubled bid was not natural;
# five cards of our own in the doubled suit sit.  A ladder rule the net arm
# never runs (docs/ml-opt-out.md §4, first row).  It fires on about one
# board in 400, hence twice the usual boards.
#
# PRE-REGISTERED (2026-12-08, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
#   - `run` wins plain in all four cells -> proposed to jdh8 as the default.
#     A PD loss against BBA is recorded, not a veto.  The flip is his and
#     owes `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior 4/4 without a win 4/4 -> stays off, a recorded
#     wash; trace the losing classes.
#   - A plain loss in any cell -> stays off; trace the worst boards by class
#     before calling it dead.
# Read first: fired per cell, and that every divergent board parts at our
# bid where base passes with RHO's double of partner's bid live.  Break down
# by partner's doubled bid (cue, notrump, other), by the level we run to, by
# our length in the suit we run to, by our vulnerability, and by whether the
# runout was doubled.  The known gap is the doubled relay that shows no suit
# (XYZ `2♣`, an overcaller's Stayman): count the boards base and `run` both
# pass out doubled.
#
# MEASURED 2026-12-09 at 72ad9733 (pueue 27, SEED_BASE=1796705556816458095,
# 1638400 bd/arm/vul): plain WIN 4/4, PD WIN 4/4.  First branch: `run` is
# proposed to jdh8 as the default.  IMPs/board, 95% CI, plain / PD:
#   run-base  none  +0.0137 +-0.0007 / +0.0131 +-0.0007   2630 fired
#             ns    +0.0180 +-0.0008 / +0.0167 +-0.0008   2933 fired
#             ew    +0.0143 +-0.0007 / +0.0138 +-0.0007   2695 fired
#             both  +0.0195 +-0.0008 / +0.0183 +-0.0008   3026 fired
# +8.5 to +10.5 plain IMPs per fired board.  All 11284 divergent boards part
# at our bid where base passes with RHO's double of partner's bid live.
# Pooled, boards / plain per board / PD per board; no class is negative:
#   partner's cue      6587   +9.71   +9.41
#   partner's notrump  2675   +8.02   +6.73   (2NT 2444 +7.68, 3NT 231 +11.60)
#   partner's other    2022  +10.84  +10.60
#   run to two         5286   +8.90   +8.60
#   run to three       5133   +9.50   +8.75
#   run to four         865  +13.31  +12.80
#   our length 0-1      441   +7.37   +5.68
#              2       2357   +9.74   +8.71
#              3       4770   +9.60   +9.26
#              4       2761   +9.72   +9.35
#              5+       955   +8.90   +8.79
#   runout doubled     1001   +8.34   +7.75
#   not doubled       10283   +9.63   +9.11
# By doubled bid the only negative is 4H, 4 boards, -30 plain / +2 PD.
# The known gap, unpriced (both arms pass): our `2C` over partner's 1NT,
# doubled and passed out, on 911 boards over the four cells (220 to 236 per
# cell): 586 after partner's 1NT overcall, 325 after the 1NT rebid (XYZ).
# FLIPPED 2026-12-09 (jdh8): the default is on.  The arms below are spelled
# out so a rerun still measures the rule: base = it off.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-doubled-artificial-runout.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== doubled-artificial-runout A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --no-ns-doubled-artificial-runout
    arm run "$vul" --our-floor american-instinct
    diffpair run base "$vul"
done
log "=== doubled-artificial-runout A/B done"
