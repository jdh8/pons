#!/bin/sh
# ab-overcall-ceiling.sh — the most points for a simple overcall
# (`decision.instinct.overcall_ceiling`, default 16), on the ladder arm, vs
# BBA, four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh overcall-ceiling \
#       scripts/ab-overcall-ceiling.sh ab-results/overcall-ceiling
#
#   base  … --ns-overcall-ceiling 16   (the default: 17 points double first)
#   c18   … --ns-overcall-ceiling 18
#   c20   … --ns-overcall-ceiling 20
#
# Why.  `(1♦) - (1♠) 2♥` on `K6.AKQJ65.9.Q854`.  The ladder's overcall
# rule stops at 16 points and length counts toward points, so 15 HCP and
# a six-card suit doubles first on the strong double (17 points, any
# shape).  At the anchor `4f8f485a` (409,600 boards, cells none and both)
# the net bids a new suit as our side's first action where the ladder
# doubles on 688 boards, +1,213 plain / +1,281 PD IMPs for the net (none
# 388, +496 / +529; both 300, +717 / +752).  By HCP: 15 is 126 boards
# (+187 / +190), 16 is 230 (+559 / +564), 17 is 171 (+316 / +345), 18 is
# 64 (+69 / +130), 19 is 32 (+90 / +72).  Five cards 342 (+680 / +758),
# six 276 (+367 / +433).  By seat: `(1x) - (1y)` 164 (+517 / +425), over
# their three-level opening 154 (+120 / +267), `(1x) - (2y)` 73 (+205 /
# +165), the pass-out seat over one of a suit 73 (+91 / +171).  The
# rule's three levels at the cheapest level are 486 of the 688 (+998 /
# +916): one 107 (+344 / +273), two 192 (+504 / +473), three 187 (+150 /
# +170); the rest are four-level bids and 18 jumps, which the rule does
# not make.  The net picks its hands; the knob overcalls on every hand
# of the band, so the trace is an upper bound.
# docs/ml-opt-out/fourth-seat-overcalls.md.
#
# Prediction (upper bound): c20 +0.0024 plain / +0.0022 PD IMPs/board,
# most of it by c18; the plain half-width is about 0.0003.
#
# PRE-REGISTERED (2026-12-28, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - c20 wins plain 4/4 and the step c20 - c18 loses plain in no cell ->
#     `20` is proposed to jdh8.
#   - Otherwise, c18 wins plain 4/4 -> `18` is proposed.
#   - Otherwise the knob stays `16`, a recorded opt-in; a plain loss in any
#     cell owes a trace of the worst boards by class first (by level of the
#     overcall, by seat, by suit length).
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`
# (`american()` runs the ladder only in the constructive book, so
# IDENTICAL is expected).
# Read first: fired per cell, and that every divergent board parts where
# the arm bids a suit and base doubles, as our side's first action (check
# `off_call != '-'`).  Break down by cell, by the overcall's level (1 / 2
# / 3), by suit length (5 / 6+), by points band (17-18 / 19-20), by seat
# (direct / over RHO's response / pass-out), and by how the arm's auction
# ended (the overcall passed out, our partscore, our game, they bid on).
#
# MEASURED 2026-12-29 at c25e93d1 (the queue snapshot, a freeze of the
# authoring commit 2da8a73e; pueue 5 `overcall-ceiling`,
# SEED_BASE=1798449768213836436, 1638400 bd/arm/vul).  IMPs/board +- 95%:
#   pair        cell  fired  plain DD          PD                verdicts
#   c18 - base  none  4579   +0.0016 +-0.0005  +0.0006 +-0.0006  win / win
#   c18 - base  ns    4092   +0.0025 +-0.0006  +0.0017 +-0.0006  win / win
#   c18 - base  ew    4566   -0.0003 +-0.0006  -0.0015 +-0.0007  non-inferior / loss
#   c18 - base  both  4144   +0.0012 +-0.0006  +0.0001 +-0.0007  win / non-inferior
#   c20 - base  none  6767   +0.0020 +-0.0006  +0.0004 +-0.0007  win / non-inferior
#   c20 - base  ns    6078   +0.0033 +-0.0007  +0.0017 +-0.0008  win / win
#   c20 - base  ew    6757   -0.0008 +-0.0007  -0.0028 +-0.0008  loss / loss
#   c20 - base  both  6143   +0.0012 +-0.0008  -0.0007 +-0.0008  win / non-inferior
#   c20 - c18   none  2188   +0.0004 +-0.0003  -0.0003 +-0.0004  win / non-inferior
#   c20 - c18   ns    1986   +0.0007 +-0.0004  +0.0000 +-0.0004  win / non-inferior
#   c20 - c18   ew    2191   -0.0005 +-0.0004  -0.0012 +-0.0005  loss / loss
#   c20 - c18   both  1999   -0.0000 +-0.0004  -0.0008 +-0.0005  non-inferior / loss
# VERDICT: the rule's third branch, the knob stays `16`, a recorded
# opt-in.  c20 loses plain at ew; c18 wins plain at none, ns and both and
# is only non-inferior at ew.  The read-first check did not fully hold:
# of c18 - base's 17,381 divergent boards, 11,477 part where the arm
# bids a suit and base doubles as our side's first action (+3,485 plain /
# +4,249 PD IMPs); on 2,300 base passes, on 758 base bids notrump, and
# 2,846 part at a later turn.  The owed trace (that class, c20 - base):
# over their one-level opening 10,534 boards, +11,095 / +10,119, positive
# in every cell; over their two-level opening 2,325, -5,206 / -4,413;
# over their three-level opening 2,777, -4,096 / -2,916.  The overcall
# passed out is the losing ending in every cell (5,248, -10,172 /
# -11,882).  Read: docs/ml-opt-out/fourth-seat-overcalls.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-overcall-ceiling.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== overcall-ceiling A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --ns-overcall-ceiling 16
    arm c18 "$vul" --our-floor american-instinct --ns-overcall-ceiling 18
    arm c20 "$vul" --our-floor american-instinct --ns-overcall-ceiling 20
    diffpair c18 base "$vul"
    diffpair c20 base "$vul"
    diffpair c20 c18 "$vul"
done
log "=== overcall-ceiling A/B done"
