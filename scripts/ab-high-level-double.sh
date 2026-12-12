#!/bin/sh
# ab-high-level-double.sh — the ladder's penalty double of their four- or
# five-level suit bid (`decision.instinct.high_level_double`,
# `decision.instinct.double_over_our_game`) on the ladder arm, vs BBA, four
# cells, plain DD + perfect defense from one solve.  Arms are sequential and
# share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh high-level-double \
#       scripts/ab-high-level-double.sh ab-results/high-level-double
#
#   base    … --ns-double-over-our-game 0 --ns-high-level-double 0  (the
#             default when this ran: no double above the three level)
#   g14     … --ns-double-over-our-game 14 --ns-high-level-double 0
#   h19     … --ns-double-over-our-game 0 --ns-high-level-double 19
#   g14h19  … --ns-double-over-our-game 14 --ns-high-level-double 19
#
# FLIPPED 2026-12-12 (jdh8): the defaults are 14 and 19, so every arm now
# spells both counts out (`0` = off) and a rerun measures the same pairs.
#
# Why.  docs/ml-opt-out.md §5, "The ladder's high-level pass" (anchor
# `f5237c0c`): the net doubles their four- or five-level suit bid where the
# ladder passes on 4,160 boards of 409,600, +11,206 plain / +218 PD IMPs,
# and the double ends the auction on 3,433 of them.  The ladder passes such
# a contract out on 141,891 table-boards.  Replaying those through the rule
# and scoring the double as final on the anchor's DD tables put the
# break-even at a count (our HCP plus the HCP floor partner has shown) of 14
# when they bid over our game and 19 otherwise; the numbers are in the doc
# section.  That replay assumes they sit and it sees only boards with a
# cached DD table, so it sizes the arms and is no verdict.
#
# PRE-REGISTERED (2026-12-11, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
# PD prices a double of a failing contract at nothing, so a plain win with a
# PD wash is the expected shape and no doubling artifact; against BBA a PD
# loss is recorded and is no veto.
#   - `g14` and `h19` are each read against base, `g14h19` against base and
#     against `g14` (what the wide count adds on top).
#   - An arm that wins plain in all four cells is proposed to jdh8 as the
#     default; of several, the widest whose step over the narrower one is
#     itself not a plain loss in any cell.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior without a 4/4 win -> both knobs stay `None`, and the
#     count is re-sized from the per-count breakdown below before a re-run.
#   - A plain loss in any cell -> stays `None`; trace the worst boards
#     first (they run from the double, they redouble, partner had a bid).
# Read first: fired per cell, and that every divergent board parts at the
# arm's double of their four- or five-level suit bid where base passes.
# Break down by the count, by true combined HCP, by their bid (`4♣`/`4♦`
# apart from the games), by seat (direct, pass-out), by whether they stood
# the double, and by our vulnerability.
#
# MEASURED 2026-12-12 at 5dc792ab (pueue `high-level-double`, the tree of
# ef04c37a, SEED_BASE=1796971912920845886, 819200 bd/arm/vul): all three
# arms WIN plain 4/4 with the expected PD wash; g14h19 is the widest and its
# step over g14 is no plain loss, so g14h19 is proposed to jdh8 as the
# default.  Both knobs stay `None` until he flips.  IMPs/board, 95% CI,
# plain / PD:
#   g14-base     none  +0.0319 +-0.0014 / -0.0003 +-0.0003    9936 fired
#                ns    +0.0028 +-0.0008 / -0.0003 +-0.0002    4483 fired
#                ew    +0.1004 +-0.0024 / +0.0002 +-0.0004   15265 fired
#                both  +0.0362 +-0.0016 / -0.0005 +-0.0003    8645 fired
#   h19-base     none  +0.0349 +-0.0016 / -0.0010 +-0.0003   13099 fired
#                ns    +0.0040 +-0.0011 / -0.0005 +-0.0003    6889 fired
#                ew    +0.0990 +-0.0025 / -0.0012 +-0.0005   17848 fired
#                both  +0.0327 +-0.0017 / -0.0009 +-0.0004   10169 fired
#   g14h19-base  none  +0.0446 +-0.0018 / -0.0012 +-0.0004   18241 fired
#                ns    +0.0037 +-0.0013 / -0.0006 +-0.0003    9826 fired
#                ew    +0.1284 +-0.0029 / -0.0013 +-0.0005   24588 fired
#                both  +0.0462 +-0.0021 / -0.0010 +-0.0004   14989 fired
#   g14h19-g14   none  +0.0127 +-0.0012 / -0.0008 +-0.0003    8388 fired
#                ns    +0.0010 +-0.0010 / -0.0003 +-0.0002    5366 fired
#                ew    +0.0281 +-0.0017 / -0.0015 +-0.0004    9449 fired
#                both  +0.0099 +-0.0013 / -0.0006 +-0.0003    6409 fired
# 67640 of the 67644 g14h19 - base boards part at the double where base
# passes; the double stands on 66260.  Not cut by the rule's own count (the
# diff carries no inferences): true combined HCP breaks even at 18 over our
# game and 22 otherwise.  docs/ml-opt-out.md section 5 has the breakdown.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-high-level-double.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== high-level-double A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    # Both counts are spelled out on every arm (`0` = off): they default to
    # 14 and 19 since 2026-12-12, and `base` is the old default.
    arm base "$vul" --our-floor american-instinct --ns-double-over-our-game 0 \
        --ns-high-level-double 0
    arm g14 "$vul" --our-floor american-instinct --ns-double-over-our-game 14 \
        --ns-high-level-double 0
    arm h19 "$vul" --our-floor american-instinct --ns-double-over-our-game 0 \
        --ns-high-level-double 19
    arm g14h19 "$vul" --our-floor american-instinct --ns-double-over-our-game 14 \
        --ns-high-level-double 19
    diffpair g14 base "$vul"
    diffpair h19 base "$vul"
    diffpair g14h19 base "$vul"
    diffpair g14h19 g14 "$vul"
done
log "=== high-level-double A/B done"
