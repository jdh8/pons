#!/bin/sh
# ab-high-level-double-fit-length.sh — keep the fit bid on the high-level
# double's count (`decision.instinct.high_level_double_fit`, default 8) to
# a hand short in their suit
# (`decision.instinct.high_level_double_fit_their_length`) on the ladder
# arm, vs BBA, four cells, plain DD + perfect defense from one solve.  Arms
# are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh high-level-double-fit-length \
#       scripts/ab-high-level-double-fit-length.sh \
#       ab-results/high-level-double-fit-length
#
#   base  …                                            (no gate, the default)
#   t3    … --ns-high-level-double-fit-their-length 3  (four or more double)
#   t2    … --ns-high-level-double-fit-their-length 2  (three or more double)
#
# Why.  A post hoc lead from `scripts/ab-high-level-double-fit.sh` (`h8`
# minus `base`, 6,954 boards where h8 bids our suit over their live `4H` /
# `4S` and base doubles), by the bidder's length in their suit, plain / PD
# IMPs: void 421 +1721 / +1040, singleton 1822 +5240 / +2162, doubleton
# 2749 +4554 / -882, three 1490 +423 / -2108, four or more 472 -1464 /
# -2068.  Length in their major is defence and is wasted in our contract.
# The gate returns the longer holdings to the plain trump count
# (`game_level_fit`), where they double as before the flip.
#
# Prediction, optimistic because the same boards chose the gate: over four
# cells of 819,200, t3 about +1,464 plain / +2,068 PD IMPs on about 470
# boards (+0.0004 / +0.0006 a board), t2 about +1,041 / +4,176 on about
# 1,960 (+0.0003 / +0.0013).  Neither is likely to win plain in every cell
# at this size; the PD is where the gate should show, and `h8`'s recorded PD
# loss was at ew (-0.0023).
#
# PRE-REGISTERED (2026-12-14, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md);
# against BBA a PD loss is recorded and is no veto.  Each arm is read
# against base, and the step `t2 - t3`.
#   - An arm that wins plain in all four cells is proposed to jdh8 as the
#     default; if both do, t2 unless the step is a plain loss in any cell.
#     The flip is his and owes `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior in all four cells without a 4/4 win -> the knob
#     stays `None`, recorded as flat on plain; if the arm also wins PD at ew
#     and loses PD nowhere, that is reported to jdh8 as an option (it would
#     retire the flip's recorded PD trade-off), his call.
#   - A plain loss in any cell -> stays `None`; trace the worst boards
#     first (BBA would have bid on to five of their major doubled).
# Read first: fired per cell, and that every divergent board parts at
# base's four- or five-level suit bid over their live undoubled `4H` or
# `4S` where the arm doubles, with more than the arm's cards in their suit.
# Break down by cell, by our level (four / five), by their suit, by the
# bidder's length in theirs and in ours, and by who bought the contract.
#
# MEASURED 2026-12-14 at 1d92163f (snapshot of the then-uncommitted knob,
# committed 2b24bb2f; pueue 1 `high-level-double-fit-length`,
# SEED_BASE=1797196894454772878, 819200 bd/arm/vul).  Total IMPs
# (IMPs/board +- 95%):
#   t3 - base   fired   plain DD                      PD
#   none        115     -3    (-0.000004 +-0.000235)  +177  (+0.000216 +-0.000224)
#   ns          81      -54   (-0.000066 +-0.000218)  +84   (+0.000103 +-0.000215)
#   ew          145     +319  (+0.000389 +-0.000288)  +492  (+0.000601 +-0.000289)
#   both        102     +67   (+0.000082 +-0.000257)  +250  (+0.000305 +-0.000249)
#   t2 - base
#   none        524     -637  (-0.000778 +-0.000487)  +213  (+0.000260 +-0.000453)
#   ns          352     -532  (-0.000649 +-0.000446)  +171  (+0.000209 +-0.000435)
#   ew          660     +450  (+0.000549 +-0.000614)  +1273 (+0.001554 +-0.000600)
#   both        497     -599  (-0.000731 +-0.000559)  +275  (+0.000336 +-0.000528)
#   t2 - t3
#   none        409     -634  (-0.000774 +-0.000427)  +36   (+0.000044 +-0.000394)
#   ns          271     -478  (-0.000583 +-0.000389)  +87   (+0.000106 +-0.000378)
#   ew          515     +131  (+0.000160 +-0.000542)  +781  (+0.000953 +-0.000526)
#   both        395     -666  (-0.000813 +-0.000496)  +25   (+0.000031 +-0.000466)
# t3: plain non-inferior 4/4 (a win at ew only), PD a win at ew and both,
# a loss nowhere: stays `None`, reported to jdh8 as an option.  It returns
# about a quarter of the flip's recorded ew PD loss (-0.0023), not all of
# it.  t2: plain loss at none, ns and both, and so is the step: stays
# `None`.  Read-first check clean: all 443 / 2,033 divergent boards part at
# base's suit bid over their live undoubled 4H / 4S where the arm doubles,
# with more than the arm's cards in their suit.  Plain / PD, t3 then t2.
# Level: four 60 +14 / +50, five 383 +315 / +953; t2 four 229 -850 / -641,
# five 1804 -468 / +2573.  Their suit: 4H 76 +98 / +153, 4S 367 +231 /
# +850; t2 4H 383 -1148 / -730, 4S 1650 -170 / +2662.  Bidder's length in
# theirs: three (t2 only) 1590 -1647 / +929, four 395 -23 / +613, five 44
# +316 / +354, six 4 +36 / +36.  In ours, t3: <=3 106 +465 / +614, four
# 233 -89 / +319, five 82 +38 / +120, six 22 -85 / -50; t2: <=3 364 +392
# / +900, four 1086 -904 / +891, five 382 -467 / +79, 6+ 201 -339 / +62.
# By what base's bid bought: we play doubled 228 +224 / +775, undoubled
# 172 +444 / +594, BBA bids on 43 -339 / -366; t2 981 +1039 / +3126, 684
# +552 / +1494, 368 -2909 / -2688.  The t2 loss is the traced one: with
# three of their major base's bid pushes BBA on, mostly to five of it
# doubled, a level higher on the same tricks than the arm's doubled four.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-high-level-double-fit-length.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== high-level-double-fit-length A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm t3 "$vul" --our-floor american-instinct --ns-high-level-double-fit-their-length 3
    arm t2 "$vul" --our-floor american-instinct --ns-high-level-double-fit-their-length 2
    diffpair t3 base "$vul"
    diffpair t2 base "$vul"
    diffpair t2 t3 "$vul"
done
log "=== high-level-double-fit-length A/B done"
