#!/bin/sh
# ab-three-level-double-shape.sh — two shape gates on the takeout double of
# their three-level bid (`decision.instinct.three_level_double_minor_support`,
# `decision.instinct.three_level_double_shortness`) on the ladder arm, vs
# BBA, four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh three-level-double-shape \
#       scripts/ab-three-level-double-shape.sh ab-results/three-level-double-shape
#
#   base    … the HCP floor of 15, no shape gate
#   m3      … --ns-three-level-double-minor-support 3
#   s2      … --ns-three-level-double-shortness 2
#   s1      … --ns-three-level-double-shortness 1
# Both gates are the default since 2026-12-11 (minor support 3, shortness
# 2), so every arm now spells both flags out: 14 cards of support and 13 of
# their suit never bar, and a rerun measures the same pairs.
#
# Why.  docs/ml-opt-out.md §5, two unqueued leads.
#   m3: with the four-level minor raise off (default since 2026-12-10), 3,316
#   hands of 3,276,800 that used to raise partner's minor double their
#   three-level bid instead (pueue 37), all on 15+ HCP: -1.76 plain / -5.06
#   PD a board, -5,847 plain IMPs, losing at every strength and every length
#   in their suit.  The gate passes with three cards in a minor partner has
#   bid (reading: natural).  Predicted about +0.0018 plain IMPs/board if all
#   of them pass at par.
#   s2 / s1: above the floor of 15 (pueue 28), the doubles on 16+ HCP with a
#   doubleton or longer in their suit were 15,070 boards of 3,276,800 for
#   -11,670 plain IMPs (singleton +0.19 plain a board, doubleton +1.35 for
#   the pass, three cards +2.19).  The shape double is already short, so the
#   gate binds the 17-point double.  s2 cuts three or more, s1 the doubleton
#   too.
# The two gates overlap (a hand with partner's minor and length in theirs),
# so each is read against base and they are not summed.
#
# PRE-REGISTERED (2026-12-11, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
#   - m3 wins plain in all four cells -> proposed to jdh8 as the default.
#   - Of s2 and s1, the tighter arm that wins plain in all four cells and is
#     not beaten on plain by the other in any cell beyond delta is proposed.
#   - A PD loss against BBA is recorded, not a veto.  Each flip is jdh8's
#     and owes `scripts/smoke-identity.sh … default`.
#   - An arm that does not win plain 4/4 stays off; trace its worst boards
#     by class before calling it dead.
# Read first: fired per cell, and that every divergent board parts at base's
# double of their live three-level bid where the arm passes.  Break down by
# the doubler's HCP, length in their suit, length in partner's minor, who
# has acted (first action, second, partner bid), their bid, and our
# vulnerability; for m3 also by whether the minor was ours first.
#
# MEASURED 2026-12-11 at 9d51c7a6 (pueue `three-level-double-shape`, the
# tree of 6a2132b4, SEED_BASE=1796921681949242298, 819200 bd/arm/vul): m3
# WINS plain 4/4 and PD 4/4 and is proposed to jdh8 as the default.  s2 WINS
# plain 4/4 and PD 4/4; s1 is non-inferior at none, so it stays off, but it
# beats s2 beyond delta at ns and both, so the rule's second clause fails
# and neither shortness arm is proposed by its letter.  s2 is recommended
# (safe in every cell); the doubleton is a vulnerable-only lead owing its
# own knob and seed.  IMPs/board, 95% CI, plain / PD:
#   m3-base  none  +0.0008 +-0.0005 / +0.0096 +-0.0008    1370 fired
#            ns    +0.0028 +-0.0006 / +0.0083 +-0.0008     956 fired
#            ew    +0.0021 +-0.0005 / +0.0113 +-0.0009    1316 fired
#            both  +0.0032 +-0.0006 / +0.0089 +-0.0008     923 fired
#   s2-base  none  +0.0022 +-0.0007 / +0.0195 +-0.0012    2814 fired
#            ns    +0.0044 +-0.0008 / +0.0142 +-0.0011    1743 fired
#            ew    +0.0061 +-0.0008 / +0.0233 +-0.0013    2844 fired
#            both  +0.0065 +-0.0008 / +0.0170 +-0.0012    1802 fired
#   s1-base  none  +0.0005 +-0.0011 / +0.0390 +-0.0017    6594 fired
#            ns    +0.0078 +-0.0012 / +0.0308 +-0.0017    4186 fired
#            ew    +0.0072 +-0.0012 / +0.0454 +-0.0019    6665 fired
#            both  +0.0120 +-0.0012 / +0.0369 +-0.0018    4341 fired
#   s1-s2    none  -0.0018 +-0.0008 / +0.0195 +-0.0013    3815 fired
#            ns    +0.0035 +-0.0009 / +0.0166 +-0.0013    2466 fired
#            ew    +0.0012 +-0.0009 / +0.0221 +-0.0014    3860 fired
#            both  +0.0055 +-0.0010 / +0.0199 +-0.0013    2565 fired
# All 4565 m3, 9203 s2 and 21786 s1 boards part at base's double of their
# three-level bid where the arm passes.  Classes, pooled, plain per board
# (positive = the pass gains): m3 loses only at 15 HCP (768, -0.20), as the
# doubler's first action (404, -2.04) and over their 3D/3C (565, -0.34);
# s2 is positive in every class; the doubleton (s1-s2) loses at none
# (-0.38), as the first action with partner silent (2908, -0.93), on 20+
# HCP (1206, -0.97) and over their 3C/3D (4903, -0.42).  m3 and s2 share
# 1174 boards; their union, by arithmetic and not measured, is +0.0026 /
# +0.0065 / +0.0074 / +0.0089 plain.  docs/ml-opt-out.md section 5 has
# the full breakdown.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-three-level-double-shape.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== three-level-double-shape A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct \
        --ns-three-level-double-minor-support 14 --ns-three-level-double-shortness 13
    arm m3 "$vul" --our-floor american-instinct \
        --ns-three-level-double-minor-support 3 --ns-three-level-double-shortness 13
    arm s2 "$vul" --our-floor american-instinct \
        --ns-three-level-double-minor-support 14 --ns-three-level-double-shortness 2
    arm s1 "$vul" --our-floor american-instinct \
        --ns-three-level-double-minor-support 14 --ns-three-level-double-shortness 1
    diffpair m3 base "$vul"
    diffpair s2 base "$vul"
    diffpair s1 base "$vul"
    diffpair s1 s2 "$vul"
done
log "=== three-level-double-shape A/B done"
