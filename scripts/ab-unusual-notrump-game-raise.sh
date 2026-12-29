#!/bin/sh
# ab-unusual-notrump-game-raise.sh — four of the major partner preferred
# after our unusual `2NT`
# (`decision.instinct.unusual_notrump_game_raise`, default off when this
# ran, `Some(12)` since the flip of 2026-12-29), on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one
# solve.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh unusual-notrump-game-raise \
#       scripts/ab-unusual-notrump-game-raise.sh \
#       ab-results/unusual-notrump-game-raise
#
#   base  … --ns-unusual-notrump-game-raise 0   (pass the preference)
#   h14   … --ns-unusual-notrump-game-raise 14
#   h12   … --ns-unusual-notrump-game-raise 12
#
# Why.  `(1♦) 2NT - 3♥ - 4♥` on `9.AQJT3.8.KQT985`.  Our `2NT` showed the
# two lowest unbid suits and partner took a preference at the three
# level; the ladder passes it whatever our strength.  At the anchor
# `4f8f485a` (409,600 boards, cells none and both) the net raises the
# major to four where the ladder passes on 49 boards, +211 plain / +217
# PD IMPs for the net (none 23, +74 / +80; both 26, +137 / +137).  By
# HCP: 12 or 13 is 12 boards (+48 / +38), 14 or 15 is 24 (+114 / +136),
# 16 or more 12 (+42 / +36).  5-5 shapes 30 (+60 / +66), 6-5 and wilder
# 19 (+151 / +151).  The net picks its hands; the knob raises on every
# 5-5 hand with the HCP, so the trace is an upper bound.
# docs/ml-opt-out/high-level-pass.md.
#
# Prediction (upper bound): h12 +0.0005 plain / +0.0005 PD IMPs/board,
# the step h12 - h14 +0.0001; the plain half-width is about 0.0001.
#
# PRE-REGISTERED (2026-12-28, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - h12 wins plain 4/4 and the step h12 - h14 loses plain in no cell ->
#     `Some(12)` is proposed to jdh8.
#   - Otherwise, h14 wins plain 4/4 -> `Some(14)` is proposed.
#   - Otherwise the knob stays `None`, a recorded opt-in; a plain loss in
#     any cell owes a trace of the worst boards by class first.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts where
# the arm bids four of a major and base passes after `(1x) 2NT - 3M -`
# (check `off_call != '-'`).  Break down by cell, by HCP (12-13 / 14-15 /
# 16+), by shape (5-5 / 6-5 and wilder), by the major, by their opening
# suit, and by how the arm's auction ended (game made, game down, doubled,
# they bid on).
#
# MEASURED 2026-12-29 at 968a0989 (the queue snapshot, a freeze of the
# authoring commit 2da8a73e; pueue 6 `unusual-notrump-game-raise`,
# SEED_BASE=1798467701986276230, 1638400 bd/arm/vul).  IMPs/board +- 95%:
#   pair        cell  fired  plain DD          PD                verdicts
#   h14 - base  none  142    +0.0003 +-0.0001  +0.0002 +-0.0001  win / win
#   h14 - base  ns    163    +0.0006 +-0.0001  +0.0005 +-0.0001  win / win
#   h14 - base  ew    143    +0.0003 +-0.0001  +0.0002 +-0.0001  win / win
#   h14 - base  both  164    +0.0005 +-0.0001  +0.0005 +-0.0001  win / win
#   h12 - base  none  265    +0.0004 +-0.0001  +0.0003 +-0.0001  win / win
#   h12 - base  ns    301    +0.0009 +-0.0002  +0.0007 +-0.0002  win / win
#   h12 - base  ew    269    +0.0005 +-0.0001  +0.0004 +-0.0001  win / win
#   h12 - base  both  305    +0.0009 +-0.0002  +0.0007 +-0.0002  win / win
#   h12 - h14   none  123    +0.0001 +-0.0001  +0.0001 +-0.0001  win / win
#   h12 - h14   ns    138    +0.0003 +-0.0001  +0.0002 +-0.0001  win / win
#   h12 - h14   ew    126    +0.0002 +-0.0001  +0.0001 +-0.0001  win / win
#   h12 - h14   both  141    +0.0003 +-0.0001  +0.0002 +-0.0001  win / win
# VERDICT: the rule's first branch, `Some(12)` is proposed to jdh8.  The
# read-first check held: all 1,140 divergent board-cells of h12 - base
# part where the arm bids 4H and base passes after `(1m) 2NT - 3H -`
# (+4,304 plain / +3,443 PD IMPs; the major is always hearts).  12-13
# HCP 528 (+1,541 / +1,085), 14-15 378 (+1,507 / +1,215), 16+ 234
# (+1,256 / +1,143); 5-5 979 (+3,406 / +2,433), 6-5 and wilder 161
# (+898 / +1,010); over 1C 518 (+1,548 / +1,002), over 1D 622 (+2,756 /
# +2,441).  Where both arms are passed out (1,040) the game makes on 710
# (+5,764 / +5,764) and fails on 330 (-1,482 / -2,232); BBA never doubles
# it.  Read: docs/ml-opt-out/high-level-pass.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-unusual-notrump-game-raise.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== unusual-notrump-game-raise A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --ns-unusual-notrump-game-raise 0
    arm h14 "$vul" --our-floor american-instinct --ns-unusual-notrump-game-raise 14
    arm h12 "$vul" --our-floor american-instinct --ns-unusual-notrump-game-raise 12
    diffpair h14 base "$vul"
    diffpair h12 base "$vul"
    diffpair h12 h14 "$vul"
done
log "=== unusual-notrump-game-raise A/B done"
