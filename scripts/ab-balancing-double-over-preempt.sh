#!/bin/sh
# ab-balancing-double-over-preempt.sh — the takeout double after their
# weak two or three-level opening is passed round to us
# (`decision.instinct.balancing_double_over_weak_two` and
# `balancing_double_over_three`, both default off), on the ladder arm, vs
# BBA, four cells, plain DD + perfect defense from one solve.  Two knobs,
# one arm each against one base; arms are sequential and share one
# persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh balancing-double-over-preempt \
#       scripts/ab-balancing-double-over-preempt.sh \
#       ab-results/balancing-double-over-preempt
#
#   base  … (the default: 12 HCP over a weak two, 15 over a three-level bid)
#   w10   … --ns-balancing-double-over-weak-two 10
#   t12   … --ns-balancing-double-over-three 12
#
# Why.  `(2♥) - - X` on `KJ84.9.AT83.Q532`; `(3♦) - - X` on
# `AQ84.AJ83.9.Q532`.  Partner passed over the preempt and may hold an
# opening bid with no call; the pass-out seat bids some of his cards.  At
# the anchor `1a11529b` (409,600 boards, cells none and both), net minus
# ladder, plain / PD IMPs:
#   - `(2x) - -`: the net doubles where the ladder passes on 185 boards,
#     +450 / -46.  With w10's shape (at most two cards in their suit, three
#     or more in each other) on 10 or 11 HCP: 134 boards, +330 / -86 (none
#     83, +241 / -52; both 51, +89 / -34; a singleton or void 99, +249 /
#     -42; a doubleton 35, +81 / -44; over `2♠` 61, +209 / -27, `2♥` 41,
#     +109 / -23, `2♦` 32, +12 / -36).  On 9 HCP 18 boards, +44 / +37, not
#     authored.  The reverse pair (ladder doubles, net passes) is 88
#     boards, +63 / +441 for the net: the double is already PD-negative.
#   - `(3x) - -`: the net doubles where the ladder passes on 100 boards,
#     +306 / +43; on 12 to 14 HCP, where only `three_level_double_floor`
#     (15, every seat) stops the ladder, 58 boards, +218 / +34 (none 35,
#     +124 / +10; both 23, +94 / +24; over `3♦` 31, +162 / +94).  The
#     direct seat is not touched: there the same pair is 294 boards,
#     +517 / -447.
# The advancer of w10's double gives the king back as it does facing
# `balancing_double` (four of a major on 14 points, `3NT` on 16 HCP); the
# three-level double is the shape double the ladder made before the floor
# and needs no give-back.  No reading moves: the reader gives every
# defensive double 11 points.  The give-back keys on the auction, so it
# also binds on the net's own double in `american()`: a flip of w10 owes
# the identity run and, if it MOVED, the `american()` pair.
#
# Prediction (upper bound): w10 +0.0008 plain / -0.0002 PD IMPs/board,
# fired above the net's 0.03% of boards; t12 +0.0005 / +0.0001, fired
# above 0.014% (about 230 a cell at 1,638,400).  The plain half-width is
# about 0.0002.
#
# PRE-REGISTERED (2026-12-23, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
# Each arm is judged alone against base:
#   - It wins plain 4/4 -> its value is proposed to jdh8.
#   - It wins plain at none and ew and is plain non-inferior at ns and
#     both -> its value is still proposed, the vulnerable cells recorded.
#   - It wins plain at none and ew and loses at ns or both -> a
#     not-vulnerable form is offered as a follow-up; the knob stays `None`.
#   - Otherwise the knob stays `None`, a recorded opt-in; a plain loss at
#     none or ew owes a trace of the worst boards by class first.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts at the
# double in the pass-out seat after `P* (2x) - -` (w10) or `P* (3x) - -`
# (t12), or for w10 at the advancer's call over a double in that seat (the
# give-back also binds on base's own 12-HCP doubles; report those boards
# apart).  Break down by cell, by their suit, by HCP, by cards in their
# suit, and by how the arm's auction ended (ours at each level, theirs
# higher, their preempt doubled and passed out).
#
# MEASURED 2026-12-24 at 14cd95d2 (the queue snapshot, unsigned twin of the
# authoring commit cd442cda; pueue 26 `balancing-double-over-preempt`,
# SEED_BASE=1798065978566990611, 1638400 bd/arm/vul).  IMPs/board +- 95%:
#   pair        cell  fired  plain DD          PD                verdicts
#   w10 - base  none  1560   +0.0016 +-0.0003  -0.0001 +-0.0002  win / non-inf
#   w10 - base  ns    1805   +0.0011 +-0.0003  +0.0002 +-0.0003  win / non-inf
#   w10 - base  ew    1682   +0.0015 +-0.0003  -0.0006 +-0.0003  win / loss
#   w10 - base  both  1820   +0.0011 +-0.0003  -0.0003 +-0.0003  win / non-inf
#   t12 - base  none   459   +0.0005 +-0.0002  -0.0004 +-0.0002  win / loss
#   t12 - base  ns     410   +0.0002 +-0.0002  -0.0006 +-0.0002  win / loss
#   t12 - base  ew     450   +0.0005 +-0.0002  -0.0006 +-0.0002  win / loss
#   t12 - base  both   379   +0.0001 +-0.0002  -0.0008 +-0.0002  non-inf / loss
# Read first held.  w10: first branch, `Some(10)` is proposed; the double
# is +8,968 / -2,045 IMPs on 6,196 boards, the give-back on base's own
# doubles -283 / +704 on 671 (vulnerable 454, -600 / +18).  t12: second
# branch, `Some(12)` is proposed with the PD loss 4/4 flagged (+2,129 /
# -3,749 on 1,698); its plain gain is the void or singleton hands (591,
# +1,664 / -194).  Read block: docs/ml-opt-out/balancing-double.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-balancing-double-over-preempt.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== balancing-double-over-preempt A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm w10 "$vul" --our-floor american-instinct --ns-balancing-double-over-weak-two 10
    arm t12 "$vul" --our-floor american-instinct --ns-balancing-double-over-three 12
    diffpair w10 base "$vul"
    diffpair t12 base "$vul"
done
log "=== balancing-double-over-preempt A/B done"
