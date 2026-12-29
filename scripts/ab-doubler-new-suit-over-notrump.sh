#!/bin/sh
# ab-doubler-new-suit-over-notrump.sh — the takeout doubler's own suit over
# partner's notrump advance, with its reading and the advancer's answer
# (`decision.instinct.doubler_new_suit_over_notrump`, default off), and the
# reading of the doubler's suit in the two sibling shapes
# (`decision.reading.doubler_suit`, default off), on the ladder arm, vs BBA,
# four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh doubler-new-suit-over-notrump \
#       scripts/ab-doubler-new-suit-over-notrump.sh \
#       ab-results/doubler-new-suit-over-notrump
#
#   base  … --our-floor american-instinct
#   t17   … --ns-doubler-new-suit-over-notrump 17
#   r     … --ns-doubler-suit-reading
#   t17r  … --ns-doubler-new-suit-over-notrump 17 --ns-doubler-suit-reading
#
# Why.  A table report (jdh8, 2026-12-30): over `- (1♣) X - 1NT - 2♠ -` the
# advancer passed holding `653.J92.QJ85.A98`, on both arms.  The walk read
# the doubler's `2♠` as the double's own count and four spades, and
# `doubler_new_suit` needs a suit advance, so the ladder's doubler has no
# rule over `1NT` and passes it on `QJT84.KQ6.AKT7.Q`.  jdh8's rulings the
# same day: the doubler's suit is non-forcing only over a negative advance
# (the cheapest suit bid, which may be a bust), so over `1NT` or `2NT` it
# forces to game; the reading is every seat's; the siblings get a reading
# too.  The instinct knob gives the doubler the suit at the cheapest level
# over `X - 1NT -` (five cards, the knob's HCP; over `2NT` the ladder
# already names it), reads it as five cards on that count, and answers it:
# `4M` on three cards, else `3NT`.  The reading knob reads the doubler's
# non-jump suit over a suit advance and in the contested tail as five cards
# on the count of `doubler_new_suit` (15) or `doubler_new_suit_contested`
# (17 while that rule is off).  docs/ml-opt-out/fourth-seat-overcalls.md.
#
# No prediction: the notrump lane is thin (the book's `1NT` advance is 8-10
# with a stopper) and no trace priced either knob.  The reading knob is
# every seat's, so it also reads BBA's doubler on our rule's count.
#
# PRE-REGISTERED (2026-12-30, before any number of this run is read; the
# agent's proposal, jdh8 may replace it before the read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md);
# against BBA a PD loss is recorded and is no veto.  A scorer's verdict is
# its worst cell.  The two knobs are read apart.
#   - `t17 - base`: if it wins plain 4/4, `Some(17)` is proposed.
#   - `r - base`: if it wins plain 4/4, `doubler_suit = true` is proposed.
#     `t17r - t17` is its replication under the other knob and is
#     reported; the reading is supported only if that diff loses plain in
#     no cell.
#   - Non-inferior without a win: that knob stays off, a recorded opt-in
#     (the table report is the instinct knob's use).  A plain loss in any
#     cell owes a trace by class first: for `t17 - base`, the doubler's
#     bid against base's pass of `1NT`, the advancer's `4M` against `3NT`,
#     a major against a minor, the `2NT` advance; for `r - base`, our
#     doubler against theirs, the suit advance against the contested tail.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`: the
# walk's readings are not confined to the ladder, so `american()` may move
# under either flip and then owes its own A/B.
# Read first: fired per cell; that every board of `t17 - base` parts at or
# after a doubler's suit over `X - NT -`, and every board of `r - base`
# after a doubler's suit in one of the two sibling shapes.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-doubler-new-suit-over-notrump.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== doubler-new-suit-over-notrump A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
T="--our-floor american-instinct --ns-doubler-new-suit-over-notrump 17"
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm t17 "$vul" $T
    arm r "$vul" --our-floor american-instinct --ns-doubler-suit-reading
    arm t17r "$vul" $T --ns-doubler-suit-reading
    diffpair t17 base "$vul"
    diffpair r base "$vul"
    diffpair t17r t17 "$vul"
    diffpair t17r base "$vul"
done
log "=== doubler-new-suit-over-notrump A/B done"
