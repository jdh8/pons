#!/bin/sh
# ab-cue-raise-game-over-four.sh — opener's four of the major over RHO's
# four-level bid, facing partner's cue raise
# (`decision.instinct.cue_raise_game_over_four`, default off when this
# ran, on since 2026-12-27), on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one
# solve.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh cue-raise-game-over-four \
#       scripts/ab-cue-raise-game-over-four.sh \
#       ab-results/cue-raise-game-over-four
#
#   base  … --ns-no-cue-raise-game-over-four (the default when this ran:
#           the penalty double on the combined count)
#   game  … --ns-cue-raise-game-over-four
#
# Why.  `1♠ (2♣) 3♣ (4♣) 4♠` on `KQJ53.A8632.652.`, and the same over
# their Michaels cue-bid (`1♠ (2♠) 3♥ (4♥)`) and their unusual notrump
# (`1♥ (2NT) 3♣ (4♣)`).  Partner's cue shows the fit and invitational
# values, which is most of the count the ladder's penalty double of a
# four-level bid asks for (`high_level_double`), so opener doubles a
# minimum on a nine-card fit.  At the anchor `4b21316e` (409,600 boards,
# cells none and both) the net bids four of the major where the ladder
# doubles on 98 boards, +493 plain / +360 PD IMPs for the net (none 44,
# +175 / +121; both 54, +318 / +239), positive in every HCP class from 10
# to 17.  The knob bids on every hand in the auction, so the trace is
# close to the arm.
#
# Prediction: game +0.0012 plain / +0.0009 PD IMPs/board, more at both
# than at none; the plain half-width is about 0.0003.
#
# PRE-REGISTERED (2026-12-26, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - game wins plain 4/4 -> `true` is proposed to jdh8.
#   - A win only where we are vulnerable or only where we are not -> the
#     split by vulnerability is offered as a follow-up, the knob stays
#     `false`.
#   - Otherwise the knob stays `false`, a recorded opt-in; a plain loss in
#     any cell owes a trace of the worst boards by class first.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts at
# opener's second call over RHO's four-level bid, the arm four of the
# major (check `off_call`: base doubles or passes).  Break down by cell,
# by base's call (double / pass), by their action (simple overcall /
# Michaels / unusual notrump), by opener's HCP (10-12 / 13-15 / 16+), by
# opener's length in the major (5 / 6+), and by how the arm's auction
# ended (four of the major undoubled or doubled, they bid five, we bid
# on).
#
# MEASURED 2026-12-27 at 01018e4c (the queue snapshot, a freeze of the
# authoring commit 47209931; pueue 53 `cue-raise-game-over-four`,
# SEED_BASE=1798281841307749574, 1638400 bd/arm/vul).  IMPs/board +- 95%:
#   pair         cell  fired  plain DD          PD                verdicts
#   game - base  none  346    +0.0010 +-0.0002  +0.0007 +-0.0002  win / win
#   game - base  ns    207    +0.0010 +-0.0002  +0.0006 +-0.0002  win / win
#   game - base  ew    515    +0.0021 +-0.0003  +0.0016 +-0.0002  win / win
#   game - base  both  394    +0.0015 +-0.0002  +0.0010 +-0.0002  win / win
# Read first held (1,462 boards on 669 deals, all opener's four of the
# major; base doubles on 1,410, passes on 52).  Pooled by deal: +9083
# +-1092 plain, +6616 +-929 PD.  First branch: `true` is proposed to jdh8.
# They bid on and are doubled 1,028, +6677 / +4910; four of the major
# undoubled 280, +1777 / +1226; we bid on 132, +451 / +343; four of the
# major doubled 11, +111 / +32; they bid six undoubled 11, +67 / +105.
# Read block: docs/ml-opt-out/high-level-pass.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-cue-raise-game-over-four.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== cue-raise-game-over-four A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --ns-no-cue-raise-game-over-four
    arm game "$vul" --our-floor american-instinct --ns-cue-raise-game-over-four
    diffpair game base "$vul"
done
log "=== cue-raise-game-over-four A/B done"
