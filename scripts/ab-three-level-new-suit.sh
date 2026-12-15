#!/bin/sh
# ab-three-level-new-suit.sh — two new-suit bids the ladder lacks while
# partner's bid is live: the advance of partner's overcall of their preempt
# (`decision.instinct.preempt_advance_new_suit`) and the takeout doubler's
# own suit over the advance (`decision.instinct.doubler_new_suit`), both
# default off, on the ladder arm, vs BBA, four cells, plain DD + perfect
# defense from one solve.  Arms are sequential and share one persistent
# fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh three-level-new-suit \
#       scripts/ab-three-level-new-suit.sh ab-results/three-level-new-suit
#
#   base  … (both knobs off, the default)
#   p9    … --ns-preempt-advance-new-suit 9
#   p6    … --ns-preempt-advance-new-suit 6
#   d17   … --ns-doubler-new-suit 17
#   d15   … --ns-doubler-new-suit 15
#
# Why.  At the anchor `cc2154cf` (net minus ladder, 409,600 boards) the net
# bids three of a suit where the ladder passes on 14,275 boards; the one
# class positive on both scores is a suit nobody has named, bid while
# partner's bid is live (RHO passed or doubled): 997 boards, +2,166 plain /
# +1,592 PD IMPs.  Its two rule-shaped parts: the advance of partner's
# overcall of their `2♦`/`2♥`/`2♠`/three-level opening, 365 boards, +591 /
# +573 (by HCP: 6-8 90 +114 / +82, 9-11 216 +417 / +360, 12+ 35 +72 / +66);
# the takeout doubler's own suit after partner's advance, 219 boards, +484 /
# +395 (15-16 HCP 26 +48 / +39, 17+ 135 +368 / +371).
# docs/ml-opt-out/three-level-new-suit.md.
#
# Rule-shaped (five cards, a suit overcall or advance, RHO passing, the
# doubler's first rebid): p9 245 boards, +465 / +413; 6-8 HCP add 55, -4 /
# -2; d17 100, +292 / +253; 15-16 HCP add 20, +22 / -4.
#
# Prediction, an upper bound (a trace of the net's three-level choices, not
# of these rules, which also bid at the one and two level, untraced): p9 at
# most +0.0011 plain / +0.0010 PD IMPs a board on 0.06% of boards; d17 at
# most +0.0007 / +0.0006 on 0.02%; p6 and d15 add nothing on plain.
#
# PRE-REGISTERED (2026-12-16, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  Each arm is read against base, and
# the steps `p6 - p9`, `d15 - d17`.  The two knobs are judged separately.
#   - Per knob, the widest arm that wins plain in all four cells, and whose
#     step from the narrower arm is not a plain loss in any cell, is
#     proposed to jdh8 as the default.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - No arm of a knob wins plain 4/4 -> that knob stays `None`; a plain
#     loss in any cell owes a trace of the worst boards by class first (the
#     usual culprits: partner's unauthored answer to the new suit, a pass of
#     a forcing bid, a two-level firing the trace never saw).
# Read first: fired per cell, and that every divergent board parts at the
# arm's new-suit bid where base passes (or doubles), at the advancer's first
# turn after partner's overcall of a preempt (p arms) or at the doubler's
# first turn after the advance (d arms).  Break down by cell, by the level
# of our bid, by major / minor, by length, by HCP, by their opening (p) or
# partner's advance (d), and by the final contract (our new suit, partner's
# suit, notrump, theirs).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-three-level-new-suit.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== three-level-new-suit A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm p9 "$vul" --our-floor american-instinct --ns-preempt-advance-new-suit 9
    arm p6 "$vul" --our-floor american-instinct --ns-preempt-advance-new-suit 6
    arm d17 "$vul" --our-floor american-instinct --ns-doubler-new-suit 17
    arm d15 "$vul" --our-floor american-instinct --ns-doubler-new-suit 15
    diffpair p9 base "$vul"
    diffpair p6 base "$vul"
    diffpair d17 base "$vul"
    diffpair d15 base "$vul"
    diffpair p6 p9 "$vul"
    diffpair d15 d17 "$vul"
done
log "=== three-level-new-suit A/B done"
