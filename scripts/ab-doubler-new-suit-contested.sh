#!/bin/sh
# ab-doubler-new-suit-contested.sh — the takeout doubler's own suit once they
# have bid over the double (`decision.instinct.doubler_new_suit_contested`,
# default off), alone and under each overcall ceiling
# (`decision.instinct.overcall_ceiling`, default 16), on the ladder arm, vs
# BBA, four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh doubler-new-suit-contested \
#       scripts/ab-doubler-new-suit-contested.sh ab-results/doubler-new-suit-contested
#
#   base    … --ns-overcall-ceiling 16
#   t17     … --ns-overcall-ceiling 16 --ns-doubler-new-suit-contested 17
#   c18     … --ns-overcall-ceiling 18
#   c18t17  … --ns-overcall-ceiling 18 --ns-doubler-new-suit-contested 17
#   c20     … --ns-overcall-ceiling 20
#   c20t17  … --ns-overcall-ceiling 20 --ns-doubler-new-suit-contested 17
#
# Why.  A ceiling above 16 departs from "double first, then bid the suit",
# and A/B `overcall-ceiling` priced it against a ladder that cannot play
# that line once they bid again.  `doubler_new_suit` needs both opponents
# silent after the double (`X - advance -`).  With partner silent the
# doubler's suit falls to the overcall rule, which stops at the ceiling, so
# over `(1♠) X (2♠) - -` a 13-point doubler may name its suit and a
# 17-point one may not: it doubles again or passes.  Trace of that run
# (`c18 - base`, four cells, 6,553,600 boards; a trace, not its read):
# where `c18` overcalls a suit and `base` doubles, 13,586 boards, +5,448
# plain IMPs.  By what base's doubler did at its second turn: bids a suit
# 4,074 boards, -4,217; doubles again 3,640, +5,598; passes 3,705, +6,945;
# no second turn 2,167, -2,878.  The ceiling loses where the ladder plays
# the textbook line and gains only where it does not.  This run gives the
# doubler the line and prices each ceiling against it.
# docs/ml-opt-out/fourth-seat-overcalls.md.
#
# The knob at 17: a five-card or longer suit neither side has named, at the
# cheapest level up to three, on 17 points (length included; the first
# hand the 16-point ceiling sends to the double), when our takeout double
# of their suit bid was our side's first action, nobody has doubled since,
# and either LHO bid and partner passed, or partner bid another suit and
# an opponent bid.  Weight 110, above the overcall rule and the second
# double.  Under ceilings 18 and 20 the overcall rule already covers 17
# and 18 (to 20) points while partner is silent, so there the knob adds
# the hands above the ceiling and the tails where partner has bid.
#
# No prediction.  The split above is post hoc and confounded: the
# contested tail is also where naming the suit early should pay.
#
# PRE-REGISTERED (2026-12-28, before any number of this run is read; the
# agent's proposal, jdh8 may replace it before the read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md);
# against BBA a PD loss is recorded and is no veto.  A scorer's verdict is
# its worst cell.
#   - The tail (`t17 - base`): `Some(17)` is proposed if it wins plain 4/4.
#     A plain loss in any cell owes a trace by class first (partner silent
#     against partner having bid; the level of our bid; five cards against
#     six; a four-card unbid major held).  Anything else: the knob stays
#     off, a recorded opt-in.
#   - The ceiling against the completed control (`c18t17 - t17`,
#     `c20t17 - t17`): this is the question the run exists for.  If the
#     tail won, a ceiling is supported only if its diff here wins plain
#     4/4, and 20 only if `c20t17 - c18t17` also loses plain in no cell;
#     a ceiling whose win over `base` does not survive this diff was
#     pricing the ladder's missing rule, and stays at 16.  If the tail did
#     not win, the ceilings are read on `overcall-ceiling` and
#     `overcall-notrump-advance` as registered there, and this run records
#     only that the double-then-bid line is no better in the ladder.
#   - `c18t17 - c18` and `c20t17 - c20` are reported: what the tail is
#     worth under a ceiling that already overcalls most of its hands.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`
# (`american()` runs the ladder only in the constructive book, so
# IDENTICAL is expected).
# Read first: fired per cell, and that every board of `t17 - base` parts
# at the doubler's suit bid at its second turn.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-doubler-new-suit-contested.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== doubler-new-suit-contested A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --ns-overcall-ceiling 16
    arm t17 "$vul" --our-floor american-instinct --ns-overcall-ceiling 16 --ns-doubler-new-suit-contested 17
    arm c18 "$vul" --our-floor american-instinct --ns-overcall-ceiling 18
    arm c18t17 "$vul" --our-floor american-instinct --ns-overcall-ceiling 18 --ns-doubler-new-suit-contested 17
    arm c20 "$vul" --our-floor american-instinct --ns-overcall-ceiling 20
    arm c20t17 "$vul" --our-floor american-instinct --ns-overcall-ceiling 20 --ns-doubler-new-suit-contested 17
    diffpair t17 base "$vul"
    diffpair c18t17 t17 "$vul"
    diffpair c20t17 t17 "$vul"
    diffpair c20t17 c18t17 "$vul"
    diffpair c18t17 c18 "$vul"
    diffpair c20t17 c20 "$vul"
done
log "=== doubler-new-suit-contested A/B done"
