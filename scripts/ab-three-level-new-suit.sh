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
# MEASURED 2026-12-16 at c4997937 (the tree of main cc88aa08; pueue 14
# `three-level-new-suit`, SEED_BASE=1797372431829344356, 819200
# bd/arm/vul).  IMPs/board +- 95%, every divergent board in the rule's
# shape (3,119 / 4,571 / 1,969 / 2,446 boards for p9 / p6 / d17 / d15 over
# four cells):
#   p9 - base   fired   plain DD          PD
#   none        1157    +0.0012 +-0.0004  +0.0005 +-0.0005
#   ns          356     +0.0011 +-0.0003  +0.0008 +-0.0004
#   ew          1211    +0.0014 +-0.0004  +0.0007 +-0.0006
#   both        395     +0.0012 +-0.0004  +0.0008 +-0.0004
#   p6 - base
#   none        1608    +0.0008 +-0.0005  -0.0006 +-0.0007
#   ns          577     +0.0009 +-0.0004  +0.0001 +-0.0005
#   ew          1732    +0.0010 +-0.0005  -0.0005 +-0.0007
#   both        654     +0.0010 +-0.0005  +0.0000 +-0.0006
#   p6 - p9
#   none        451     -0.0004 +-0.0003  -0.0011 +-0.0004
#   ns          221     -0.0002 +-0.0003  -0.0007 +-0.0003
#   ew          521     -0.0004 +-0.0003  -0.0012 +-0.0004
#   both        259     -0.0002 +-0.0003  -0.0008 +-0.0004
#   d17 - base
#   none        507     +0.0012 +-0.0003  +0.0013 +-0.0003
#   ns          486     +0.0015 +-0.0004  +0.0014 +-0.0004
#   ew          498     +0.0012 +-0.0003  +0.0014 +-0.0004
#   both        478     +0.0015 +-0.0004  +0.0015 +-0.0004
#   d15 - base
#   none        625     +0.0013 +-0.0003  +0.0015 +-0.0004
#   ns          611     +0.0018 +-0.0004  +0.0017 +-0.0005
#   ew          614     +0.0014 +-0.0003  +0.0016 +-0.0004
#   both        596     +0.0018 +-0.0004  +0.0018 +-0.0005
#   d15 - d17
#   none        118     +0.0002 +-0.0001  +0.0002 +-0.0002
#   ns          125     +0.0003 +-0.0002  +0.0002 +-0.0002
#   ew          116     +0.0002 +-0.0001  +0.0002 +-0.0002
#   both        118     +0.0003 +-0.0002  +0.0003 +-0.0002
# VERDICT.  p9 and p6 win plain 4/4, but the step p6 - p9 loses plain at
# none and ew (and PD in all four): `preempt_advance_new_suit = Some(9)` is
# proposed.  d15 wins plain and PD 4/4 and its step from d17 wins plain
# 4/4: `doubler_new_suit = Some(15)` is proposed.  The flips are jdh8's.
# FLIPPED 2026-12-16 (jdh8): both are the crate defaults now, so this
# runner's `base` arm is no longer the off arm at HEAD; rerun it from a
# checkout before the flip.
# Partner passes the advance on 53% of p9's boards and that class loses
# (-965 plain / -2,013 PD IMPs on 1,656); the overcaller's answer is not
# authored.  The d15 step is earned at 16 HCP; 15 is flat (+28 / -50 on
# 156).  docs/ml-opt-out/three-level-new-suit.md.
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
