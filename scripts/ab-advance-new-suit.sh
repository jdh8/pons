#!/bin/sh
# ab-advance-new-suit.sh — advance partner's simple overcall in a new suit
# of our own (`decision.instinct.advance_new_suit`, default off) on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh advance-new-suit \
#       scripts/ab-advance-new-suit.sh ab-results/advance-new-suit
#
#   base  …                           (off, the default: the ladder passes)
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
    arm base "$vul" --our-floor american-instinct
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
