#!/bin/sh
# ab-preempt-advance-rebid.sh — the overcaller's answer to partner's
# new-suit advance of our overcall of their preempt: return to a six-card
# suit on a misfit (`decision.instinct.preempt_advance_rebid`, default off),
# on the ladder arm, vs BBA, four cells, plain DD + perfect defense from one
# solve.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh preempt-advance-rebid \
#       scripts/ab-preempt-advance-rebid.sh ab-results/preempt-advance-rebid
#
#   base  … (the knob off, the default)
#   r2    … --ns-preempt-advance-rebid 2   (six cards, at most a doubleton
#                                           in partner's suit)
#   r1    … --ns-preempt-advance-rebid 1   (at most a singleton)
#
# Why.  The A/B that shipped the advance (`three-level-new-suit`, arm p9,
# 3,119 divergent boards over 3,276,800) lost where the advance was passed
# out: 1,721 boards, -1,075 plain / -1,938 PD IMPs against playing the
# overcall.  By the overcaller's hand the loss is the misfit: support 0-1
# 362 boards -1,273 / -2,197, support 2 910 boards -429 / -759, support 3+
# 449 boards +627 / +1,018.  With six or more cards of our own: support 0-1
# 175 boards -816 / -1,316 (-4.7 / -7.5 a board), support 2 338 boards -520
# / -871 (-1.5 / -2.6).  Five cards with a doubleton are flat (572 boards
# +91 / +112) and five with a singleton or void lose (187, -457 / -881) but
# a five-card rebid would break the six-card reading of a repeated suit:
# not authored.  The ladder's raise (three-card support) and game rules
# already answer the advance and carry its whole gain (+4,965 / +4,257 on
# the continuing auctions).  docs/ml-opt-out/three-level-new-suit.md.
#
# Prediction, an upper bound (it prices the rebid as the overcall itself,
# and the rebid plays one level higher): r2 at most +0.0004 plain / +0.0007
# PD IMPs a board on 0.016% of boards (513 of 3,276,800); r1 at most
# +0.0002 / +0.0004 on 0.005% (175).  Expect about half.  Where we are
# vulnerable the class is about 47 boards a cell (r2, 819,200 boards), an
# upper bound near +0.00015 a board: those two cells will likely read
# non-inferior, not a win, at any affordable board count.
#
# PRE-REGISTERED (2026-12-16, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  Each arm is read against base, and
# the step `r2 - r1`.  A scorer's verdict is its worst cell.
#   - The wider arm r2 is proposed to jdh8 as the default if it is a plain
#     win, or plain non-inferior with a PD win, and the step `r2 - r1` is
#     not a plain loss in any cell.  Else r1 on the same test against base.
#     The flip is his and owes `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior in every cell without a win on either scorer: the
#     knob stays `None`, and the naturalness tiebreak (returning to a
#     six-card suit from a misfit is the natural treatment) is jdh8's call.
#   - A plain loss in any cell owes a trace of the worst boards by class
#     first (the usual culprits: the four-level minor rebid, partner's
#     raise of the rebid on a doubleton, their double of the rebid).
# Read first: fired per cell, and that every divergent board parts where
# the arm rebids its overcall suit and base passes, at the overcaller's
# turn after `(preempt) overcall - advance -`.  Break down by cell, by the
# level of the rebid (three / four), by major / minor, by our length, by
# our support for partner (0-1 / 2), and by the final contract (our suit at
# the rebid's level, our suit higher, notrump, partner's suit, theirs).
#
# MEASURED 2026-12-17 at a9f29b7d (pueue 1 `preempt-advance-rebid`,
# SEED_BASE=1797436963256167655, 819200 bd/arm/vul).  IMPs/board +- 95%,
# every divergent board in the rule's shape (545 / 220 / 325 boards for
# r2 / r1 / r2 - r1 over four cells):
#   r2 - base   fired   plain DD          PD
#   none        220     +0.0003 +-0.0001  +0.0005 +-0.0002
#   ns          49      +0.0001 +-0.0001  +0.0001 +-0.0001
#   ew          227     +0.0004 +-0.0001  +0.0006 +-0.0002
#   both        49      +0.0001 +-0.0001  +0.0001 +-0.0001
#   r1 - base
#   none        90      +0.0003 +-0.0001  +0.0005 +-0.0002
#   ns          18      +0.0001 +-0.0001  +0.0002 +-0.0001
#   ew          94      +0.0003 +-0.0001  +0.0006 +-0.0002
#   both        18      +0.0001 +-0.0001  +0.0002 +-0.0001
#   r2 - r1     (IMPs: plain -3 / +15 / +20 / +13, PD -35 / -15 / -3 / -16)
#   none        130     -0.0000 +-0.0001  -0.0000 +-0.0001
#   ns          31      +0.0000 +-0.0001  -0.0000 +-0.0001
#   ew          133     +0.0000 +-0.0001  -0.0000 +-0.0001
#   both        31      +0.0000 +-0.0001  -0.0000 +-0.0001
# By support for partner: void 35 boards +177 / +342 IMPs, singleton 185
# +523 / +852, doubleton 325 +45 / -69 (three-level rebid 80 +85 / +79,
# four-level 245 -40 / -148).
# VERDICT.  r2 and r1 win plain 4/4 (r2 PD win at none, ns, ew and
# non-inferior at both; r1 PD win 4/4); the step r2 - r1 is non-inferior
# in all eight cells, a win in none.  By the rule
# `preempt_advance_rebid = Some(2)` is proposed; the whole gain is r1's
# (+700 / +1,194 IMPs of r2's +745 / +1,125).  The flip is jdh8's.
# FLIPPED 2026-12-17 (jdh8): `Some(2)` is the crate default now, so this
# runner's `base` arm is no longer the off arm at HEAD; rerun it from a
# checkout before the flip.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-preempt-advance-rebid.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== preempt-advance-rebid A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm r2 "$vul" --our-floor american-instinct --ns-preempt-advance-rebid 2
    arm r1 "$vul" --our-floor american-instinct --ns-preempt-advance-rebid 1
    diffpair r2 base "$vul"
    diffpair r1 base "$vul"
    diffpair r2 r1 "$vul"
done
log "=== preempt-advance-rebid A/B done"
