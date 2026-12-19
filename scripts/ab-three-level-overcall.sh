#!/bin/sh
# ab-three-level-overcall.sh — two three-level overcalls over RHO's
# two-level response, each against the default, on the ladder arm, vs BBA,
# four cells, plain DD + perfect defense from one solve:
# `decision.instinct.three_level_overcall_six` (the simple overcall on six
# cards) and `decision.instinct.three_level_jump_overcall` (the weak jump).
# Both default off.  Arms are sequential and share one persistent fresh
# seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh three-level-overcall \
#       scripts/ab-three-level-overcall.sh ab-results/three-level-overcall
#
#   base  … (both knobs off, the default)
#   s9    … --ns-three-level-overcall-six 9     (six cards and 9 HCP)
#   j7    … --ns-three-level-jump-overcall 7    (seven cards, under 10 points)
#   j6    … --ns-three-level-jump-overcall 6    (six cards, under 10 points)
#
# Why.  `(1♠) - (2♠) 3♦`, `(1♦) - (2♣) 3♥`.  In fourth seat over RHO's
# two-level response the ladder has the overcall rule alone: five cards
# and 13-16 points at the three level, 10-16 at the two level, no jump.  At
# the anchor `3b7459de` the net bids three of a new suit there where the
# ladder passes on 355 boards of 409,600, +612 plain / +573 PD IMPs, both
# scorers.  Simple overcalls are 209 of them, +330 / +324: six cards or
# more on 9-12 HCP 130 boards +224 / +211, five cards on 9-12 HCP 55 +85 /
# +89.  Jumps are 146, +282 / +249: seven cards or more 101 +157 / +141,
# six cards 44 +139 / +123, nearly all on 8 HCP or fewer.  The trace
# includes their weak two in the direct seat (74 of the 355) and longer
# auctions (30), which neither rule touches: both ask for RHO's two-level
# suit response to a one-level opening with our side silent.
#
# Prediction (upper bounds: the trace counts the net's choices): s9 fires
# on about 0.03% of boards, +0.0005 plain / +0.0005 PD IMPs a board; j7 on
# about 0.025%, +0.0004 / +0.0003; j6 on about 0.035%, +0.0007 / +0.0006.
# Each is near the resolution of a cell at 819,200 boards, hence 1,638,400.
# Double dummy does not see what a jump does to their auction beyond the
# contract they reach.
#
# PRE-REGISTERED (2026-12-18, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
# The two knobs are read separately, each against base.
#   - s9 is a plain win in all four cells, or plain non-inferior in all
#     four with a PD win in all four -> `Some(9)` is proposed to jdh8.
#   - The jump: j6 on the same test, if the step `j6 - j7` is not a plain
#     loss in any cell; else j7 on the same test -> its value is proposed.
#   - An arm that is plain non-inferior without meeting the test leaves
#     its knob `None`, a recorded opt-in.
#   - A plain loss in any cell leaves the knob `None` and owes a trace of
#     the worst boards by class first.
#   - A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts where
# the arm bids three of a new suit and base passes, in fourth seat after
# `(1x) - (2y)`.  Break down by cell, by RHO's response (a raise, a new
# suit, Stayman or a transfer over their `1NT`), by suit length and HCP, by
# partner's answer and by the final contract (ours undoubled / doubled,
# theirs lower, the same or higher than base's).
#
# MEASURED 2026-12-19 at d5ac9016 (pueue 4 `three-level-overcall`,
# SEED_BASE=1797608921453741970, 1638400 bd/arm/vul).  IMPs/board +- 95%.
#   cell  fired  plain DD          PD                verdicts
#   s9 - base
#   none  1098   +0.0009 +-0.0002  +0.0006 +-0.0002  win / win
#   ns    1141   +0.0008 +-0.0002  +0.0000 +-0.0003  win / non-inferior
#   ew    1144   +0.0012 +-0.0003  +0.0009 +-0.0003  win / win
#   both  1159   +0.0008 +-0.0003  +0.0000 +-0.0003  win / non-inferior
#   j7 - base
#   none   254   +0.0002 +-0.0001  +0.0002 +-0.0002  win / win
#   ns     255   +0.0002 +-0.0002  +0.0001 +-0.0002  win / non-inferior
#   ew     260   +0.0003 +-0.0002  +0.0003 +-0.0002  win / win
#   both   259   +0.0002 +-0.0002  +0.0002 +-0.0002  win / non-inferior
#   j6 - base
#   none  1795   +0.0003 +-0.0004  -0.0002 +-0.0004  non-inferior / non-inferior
#   ns    1790   -0.0003 +-0.0004  -0.0010 +-0.0004  non-inferior / loss
#   ew    1824   +0.0009 +-0.0005  +0.0004 +-0.0005  win / non-inferior
#   both  1805   +0.0001 +-0.0005  -0.0006 +-0.0005  non-inferior / loss
#   j6 - j7 (the six-card jump)
#   none  1541   +0.0001 +-0.0004  -0.0004 +-0.0004  non-inferior / non-inferior
#   ns    1535   -0.0005 +-0.0004  -0.0011 +-0.0004  loss / loss
#   ew    1564   +0.0006 +-0.0004  +0.0001 +-0.0004  win / non-inferior
#   both  1546   -0.0001 +-0.0004  -0.0007 +-0.0005  non-inferior / loss
# READ FIRST, corrected: on 136 of s9's 4,542 divergent boards base doubles
# and the three-level bid outranks the double (+526 / +328 IMPs).
# By class, boards, plain / PD IMPs.  The six-card jump (j6 - j7): over
# their `1NT` opening 1,765 -2,639 / -4,190 (ours doubled 675 -3,508 /
# -4,020), over a suit opening 4,421 +2,740 / +806.  s9: after a raise 2,851
# +4,712 / +3,545, after a new suit 674 +277 / +81, over their `1NT` 881
# +355 / -1,388.
# VERDICT.  s9 wins plain 4/4: `three_level_overcall_six = Some(9)` is
# proposed to jdh8.  The step j6 - j7 loses plain at ns, so j6 is out; j7
# wins plain 4/4: `three_level_jump_overcall = Some(7)` is proposed.  A
# jump gated off their `1NT` opening is offered, not authored.
# Breakdown: docs/ml-opt-out/fourth-seat-overcalls.md.
# FLIPPED 2026-12-19 (jdh8): `Some(9)` and `Some(7)` are the crate defaults,
# so this runner's `base` arm is no longer the off arm at HEAD; rerun it from
# a checkout before the flip.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-three-level-overcall.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== three-level-overcall A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm s9 "$vul" --our-floor american-instinct --ns-three-level-overcall-six 9
    arm j7 "$vul" --our-floor american-instinct --ns-three-level-jump-overcall 7
    arm j6 "$vul" --our-floor american-instinct --ns-three-level-jump-overcall 6
    diffpair s9 base "$vul"
    diffpair j7 base "$vul"
    diffpair j6 base "$vul"
    diffpair j6 j7 "$vul"
done
log "=== three-level-overcall A/B done"
