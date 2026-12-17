#!/bin/sh
# ab-responder-preference.sh — responder's preference to opener's first
# suit over opener's live two-level second suit in a contested auction
# (`decision.instinct.responder_preference`, default off), on the ladder
# arm, vs BBA, four cells, plain DD + perfect defense from one solve.  Arms
# are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh responder-preference \
#       scripts/ab-responder-preference.sh ab-results/responder-preference
#
#   base  … (the knob off, the default: the ladder has no preference)
#   p1    … --ns-responder-preference 1   (the first suit longer)
#   p0    … --ns-responder-preference 0   (equal length goes back too)
#
# Why.  `1♦ (1♠) X - 2♣ - 2♦`, `1♠ (1NT) 2♦ - 2♥ - 2♠`.  At the anchor
# `b8a0adab` (net minus ladder, 409,600 boards, none and both) the net
# returns to two of opener's first suit over opener's live two-level
# second suit where the ladder passes on 122 boards, +336 plain / +442 PD
# IMPs.  By responder's lengths in the two suits: the first longer 49
# boards +233 / +306, equal 35 +44 / +66, the second longer 32 +21 / +21.
# RHO passed the second suit on 100 (+207 / +292) and doubled it on 22
# (+129 / +150).  After a negative double with a major second suit
# (`1♠ (2♣) X - 2♥ - 2♠`) it is 16 boards, -6 / -10: the double asked for
# that suit, and the rule leaves it alone.
# docs/ml-opt-out/responder-preference.md.
#
# Prediction, an upper bound (a trace of the net's preferences where the
# ladder passes; the rule also bids where the net passes, untraced, and the
# ns and ew cells were not traced): p1 at most +0.0006 plain / +0.0007 PD
# IMPs a board on 0.012% of boards, p0 at most +0.0007 / +0.0009 on 0.02%.
# A cell holds about a hundred traced boards per arm, so a cell will more
# likely read non-inferior than a win.
#
# PRE-REGISTERED (2026-12-17, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  Each arm is read against base, and
# the step `p0 - p1`.  A scorer's verdict is its worst cell.
#   - The wider arm p0 is proposed to jdh8 as the default if it is a plain
#     win, or plain non-inferior with a PD win, and the step `p0 - p1` is
#     not a plain loss in any cell.  Else p1 on the same test against base.
#     The flip is his and owes `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior in every cell without a win on either scorer: the
#     knob stays `None`, and the naturalness tiebreak (a preference is the
#     textbook call) is jdh8's.
#   - A plain loss in any cell owes a trace of the worst boards by class
#     first (the usual culprits: opener's second suit was the longer one,
#     opener bidding on over a preference it reads as a raise, the
#     preference into their double).
# Read first: fired per cell, and that every divergent board parts where
# the arm bids two of opener's first suit and base passes, at responder's
# turn over opener's two-level second suit.  Break down by cell, by the
# two suits, by responder's lengths in them, by responder's first call
# (double / suit / notrump), by RHO (pass / double), by HCP, and by the
# final contract (two of the first suit, ours higher, theirs).
#
# MEASURED 2026-12-17 at 01d8b804 (pueue 7 `responder-preference`,
# SEED_BASE=1797478711611869771, 819200 bd/arm/vul).  IMPs/board +- 95%.
# Every divergent board is in the rule's shape (740 / 453 / 287 for p0 /
# p1 / p0 - p1; +1,895 / +1,580 / +315 plain IMPs).
#   cell  fired  plain DD          PD                verdicts
#   p0 - base
#   none  179    +0.0005 +-0.0002  +0.0006 +-0.0002  win / win
#   ns    196    +0.0007 +-0.0002  +0.0009 +-0.0003  win / win
#   ew    176    +0.0004 +-0.0002  +0.0006 +-0.0002  win / win
#   both  189    +0.0007 +-0.0002  +0.0008 +-0.0003  win / win
#   p1 - base
#   none  108    +0.0003 +-0.0001  +0.0005 +-0.0002  win / win
#   ns    123    +0.0007 +-0.0002  +0.0008 +-0.0002  win / win
#   ew    107    +0.0003 +-0.0001  +0.0004 +-0.0002  win / win
#   both  115    +0.0006 +-0.0002  +0.0008 +-0.0002  win / win
#   p0 - p1
#   none  71     +0.0001 +-0.0001  +0.0001 +-0.0001  win / win
#   ns    73     +0.0001 +-0.0001  +0.0000 +-0.0001  non-inferior / non-inferior
#   ew    69     +0.0001 +-0.0001  +0.0001 +-0.0001  win / win
#   both  74     +0.0001 +-0.0001  +0.0000 +-0.0001  non-inferior / non-inferior
# VERDICT.  p0 and p1 win plain and PD 4/4; the step p0 - p1 is a plain win
# at none and ew and non-inferior at ns and both.  By the rule
# `responder_preference = Some(0)` is proposed.  The flip is jdh8's.
# Breakdown: docs/ml-opt-out/responder-preference.md.
# FLIPPED 2026-12-17 (jdh8): `Some(0)` is the crate default now, so this
# runner's `base` arm is no longer the off arm at HEAD; rerun it from a
# checkout before the flip.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-responder-preference.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== responder-preference A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm p1 "$vul" --our-floor american-instinct --ns-responder-preference 1
    arm p0 "$vul" --our-floor american-instinct --ns-responder-preference 0
    diffpair p1 base "$vul"
    diffpair p0 base "$vul"
    diffpair p0 p1 "$vul"
done
log "=== responder-preference A/B done"
