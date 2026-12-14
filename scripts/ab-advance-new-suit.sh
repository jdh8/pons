#!/bin/sh
# ab-advance-new-suit.sh — advance partner's simple overcall in a new suit
# of our own (`decision.instinct.advance_new_suit`, default off) on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh advance-new-suit \
#       scripts/ab-advance-new-suit.sh ab-results/advance-new-suit
#
#   base  … --ns-no-advance-new-suit  (off, the default when this ran)
#   a0    … --ns-advance-new-suit 0   (six cards, or five and a void in partner's)
#   a1    … --ns-advance-new-suit 1   (… or five and at most a singleton)
#   a2    … --ns-advance-new-suit 2   (… or five and at most a doubleton)
#
# Why.  Once partner has overcalled, the ladder's overcall rule is closed
# (`we_have_not_bid`), so the advancer raises, transfers, cues or passes.
# At the anchor `7b8296d9` (net minus ladder, 409,600 boards) the net bids
# a suit neither side named at the two or three level where the ladder
# passes, after partner's suit overcall and before the advancer has bid, on
# 1,994 boards, +2,782 plain / +271 PD IMPs.  By the advancer's hand:
# six or more cards 789, +1,145 / +182; five with at most a singleton in
# partner's suit 413, +688 / +168; five with a doubleton 530, +587 / -127;
# five with three or more 193, +145 / -110 (docs/ml-opt-out/advance-new-suit.md).
#
# Prediction, an upper bound (a trace of the net's choices, not of this
# rule; the rule also needs 6 HCP and a simple overcall of a one-level
# opening): a1 at most +0.0045 plain / +0.0009 PD IMPs a board on 0.29% of
# boards (over four cells of 819,200: about 9,600 boards, +14,700 plain);
# a2 adds boards at +1.1 plain a board and a PD loss.
#
# PRE-REGISTERED (2026-12-14, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md);
# against BBA a PD loss is recorded and is no veto.  Each arm is read
# against base, and the steps `a1 - a0`, `a2 - a1`.
#   - The widest arm that wins plain in all four cells, and whose step from
#     the next narrower arm is not a plain loss in any cell, is proposed to
#     jdh8 as the default.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - No arm wins plain 4/4 -> the knob stays `None`; a plain loss in any
#     cell owes a trace of the worst boards by class first (the usual
#     culprits: the overcaller's unauthored answer, a strong advancer
#     passed in a partscore).
# Read first: fired per cell, and that every divergent board parts at the
# arm's two- or three-level bid in a new suit where base passes, at the
# advancer's first turn after partner's simple overcall.  Break down by
# cell, by RHO's call (pass / bid), by overcall level, by major / minor, by
# length and cards in partner's suit, by HCP, and by the final contract
# (our new suit, partner's suit, theirs).
#
# MEASURED 2026-12-14 at 6443174b (unsigned twin of 11339769; pueue 2
# `advance-new-suit`, SEED_BASE=1797206431067380396, 819200 bd/arm/vul).
# Total IMPs (IMPs/board +- 95%):
#   a0 - base   fired   plain DD                      PD
#   none        2727    +3273 (+0.003995 +-0.000612)  +333   (+0.000406 +-0.000805)
#   ns          2817    +2774 (+0.003386 +-0.000763)  -1383  (-0.001688 +-0.000987)
#   ew          2714    +2759 (+0.003368 +-0.000711)  -402   (-0.000491 +-0.000939)
#   both        2798    +2112 (+0.002578 +-0.000831)  -2190  (-0.002673 +-0.001069)
#   a1 - base
#   none        4551    +4026 (+0.004915 +-0.000781)  -2022  (-0.002468 +-0.001052)
#   ns          4706    +2244 (+0.002739 +-0.000987)  -5753  (-0.007023 +-0.001310)
#   ew          4543    +3008 (+0.003672 +-0.000903)  -3541  (-0.004323 +-0.001218)
#   both        4677    +1175 (+0.001434 +-0.001068)  -7063  (-0.008622 +-0.001402)
#   a2 - base
#   none        8397    +4156 (+0.005073 +-0.001030)  -9158  (-0.011179 +-0.001425)
#   ns          8747    -1191 (-0.001454 +-0.001318)  -18829 (-0.022985 +-0.001801)
#   ew          8395    +2451 (+0.002992 +-0.001204)  -11716 (-0.014302 +-0.001658)
#   both        8692    -2732 (-0.003335 +-0.001437)  -20706 (-0.025276 +-0.001924)
#   a1 - a0
#   none        1841    +749  (+0.000914 +-0.000487)  -2357  (-0.002877 +-0.000678)
#   ns          1908    -534  (-0.000652 +-0.000629)  -4371  (-0.005336 +-0.000864)
#   ew          1846    +243  (+0.000297 +-0.000558)  -3142  (-0.003835 +-0.000779)
#   both        1898    -945  (-0.001154 +-0.000675)  -4880  (-0.005957 +-0.000910)
#   a2 - a1
#   none        3856    +132  (+0.000161 +-0.000674)  -7136  (-0.008711 +-0.000964)
#   ns          4052    -3436 (-0.004194 +-0.000876)  -13073 (-0.015958 +-0.001238)
#   ew          3862    -551  (-0.000673 +-0.000799)  -8172  (-0.009976 +-0.001128)
#   both        4026    -3903 (-0.004764 +-0.000963)  -13636 (-0.016646 +-0.001320)
# a0 wins plain 4/4 (PD non-inferior at none and ew, a loss at ns and
# both, recorded, no veto against BBA).  a1 wins plain 4/4 too, but its
# step from a0 is a plain loss at ns and both; a2 loses plain at ns and
# both.  By the rule `Some(0)` is proposed to jdh8.
# Read-first check: 10,962 of a0's 11,056 divergent boards part at its
# two- or three-level new suit where base passes.  The other 94 part at
# the same turn where base DOUBLES (`(1S) 2D (2S) 3C` against `X`): the
# rule outranks the ladder's double there, -55 plain / -1 PD.  Precedence
# kept by jdh8 2026-12-14 (flat); read "where base passes" above as
# "passes or doubles".
# a0 on the 10,962, plain / PD.  RHO: pass 5692 +7449 / +1275, bid 5270
# +3524 / -4916.  Overcall level: one 5386 +3520 / -5014, two 5576 +7453 /
# +1373.  New suit: two level 6720 +9754 / +1198, three 4242 +1219 /
# -4839; major 4352 +6885 / +1101, minor 6610 +4088 / -4742.  Length:
# five and a void 1083 +637 / -857, six 8185 +6913 / -4725, 7+ 1694 +3423
# / +1941.  In partner's (six or longer): void 596 +1377 / +822, one 3209
# +3787 / -398, two 5206 +4452 / -2973, 3+ 868 +720 / -235.  HCP: 6-7
# 3780 +1580 / -4234, 8-9 3988 +4402 / -834, 10-11 2558 +3824 / +537, 12+
# 636 +1167 / +890.  Final contract: our new suit 6225 +8642 / -3781, the
# same doubled 378 -816 / -1622, partner's suit 615 -468 / -2003, notrump
# 438 +60 / -1375, theirs 3301 +3524 / +5115.
# The losing steps by class, plain: a1 - a0 our new suit doubled 381
# -2346, three level 1755 -1930, after RHO bids 2685 -1585; a2 - a1 our
# new suit 9537 -9595, the same doubled 684 -4940, minors 7992 -7896
# (majors 7752 +137).  The loss is the contract the rule reaches, not a
# continuation.
#
# FLIPPED 2026-12-14 (jdh8): the default is `Some(0)`.  `base` now spells
# the knob off (`--ns-no-advance-new-suit`) so a rerun measures the same
# pairs; the run above had no such flag (the default was off).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-advance-new-suit.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== advance-new-suit A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --ns-no-advance-new-suit
    arm a0 "$vul" --our-floor american-instinct --ns-advance-new-suit 0
    arm a1 "$vul" --our-floor american-instinct --ns-advance-new-suit 1
    arm a2 "$vul" --our-floor american-instinct --ns-advance-new-suit 2
    diffpair a0 base "$vul"
    diffpair a1 base "$vul"
    diffpair a2 base "$vul"
    diffpair a1 a0 "$vul"
    diffpair a2 a1 "$vul"
done
log "=== advance-new-suit A/B done"
