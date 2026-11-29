#!/bin/sh
# ab-responsive-overcall.sh — advancer's responsive double after partner's
# overcall and their raise (`defense.responsive_overcall_enabled`), vs BBA,
# four cells, plain DD + perfect defense from one solve.  Arms are sequential
# and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh responsive-overcall \
#       scripts/ab-responsive-overcall.sh ab-results/responsive-overcall
#
# Why.  The knob's only record is self-play PD against the floor
# (`ab-responsive --conv overcall`, 400k filtered x 2): NV +0.928
# IMPs/divergent, vul -0.178, about 1% divergent (docs/bidding-options.md).
# That is one scorer, two cells and no reference opponent.  Bridge World
# Standard 2017 plays the double (VI.C, docs/bws-2017.md §2).  This is its
# first run against BBA and its first plain-DD number.
#
#   base the book: `(1t) overcall (2t)` / `(3t)` is the floor's
#   ro   --ns-responsive-overcall: `X` there shows the two suits unbid by
#        opener and partner, 4+ each, 8+ points (defense/responsive.rs); a
#        hand that does not qualify still falls to the floor.  Since round 2
#        overcaller's answer is authored, redoubled or not: four cards in one
#        of doubler's suits bid it (a major fit jumps on 13-15 where the two
#        level was open and bids game on 16+), anything else rebids the
#        overcalled suit at the cheapest level, and there is no penalty pass
#
# Not in this arm: doubler's rebid over the answer (the floor's), a notrump
# or three-card answer, and any disclosure: EPBot has no row for it (its
# `Responsive double` is the takeout-double form, its `Snapdragon Double` is
# over a new suit), so BBA meets the double undescribed.  The declared EPBot
# book keeps the shipped defense, so the arm cannot re-read their calls.
#
# The knob moves only auctions they open: the gate is `theirs`.
#
# Verdict per docs/measurement.md's decision table: plain DD is the verdict,
# PD the guard (against BBA a PD loss is recorded, not a veto); delta = 0.002
# IMPs/board.  Read each cell's `fired` count first.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
#
# MEASURED 2026-11-28, a loss as built, stays off (SEED_BASE
# 1795828526733790909, 1,638,400 boards/arm/vul, 0.26-0.28% fired, gate
# passed).  Plain DD none / ns / ew / both: -0.0011 ±0.0005 / -0.0027 ±0.0006
# / +0.0000 ±0.0006 / -0.0021 ±0.0006 IMPs/board (-0.40 / -1.05 / +0.01 /
# -0.77 per fired): a loss in three cells.  PD -0.0039 ±0.0006 / -0.0064
# ±0.0007 / -0.0029 ±0.0007 / -0.0055 ±0.0007: a loss in all four.
#
# Traced (none / ns): the loss is overcaller's answer, which is the floor's.
# It jumps to game in its own suit on 1,316 / 1,219 of the 4,452 / 4,282
# fires for -2,732 / -3,808 plain IMPs, more than the cell's whole loss
# (-1,795 / -4,492), and passes the double for penalty on 309 / 284 for
# -579 / -542.  It bids one of doubler's suits below game on 2 / 1 boards;
# game in doubler's suit earns +1,253 / +1,127 on 491 / 491.  The double
# itself is too wide: a doubler with at most one card in partner's suit
# loses -1.2 / -2.2 a board, one with three is flat.  Over the raise to
# three the double wins plain (+235 / +179 on 460 / 401).  Not dead: owed an
# authored answer before a re-measure.
#
# ROUND 2, queued 2026-11-28 with the answer authored:
#
#   BOARDS=1638400 scripts/queue-ab.sh responsive-overcall-answer \
#       scripts/ab-responsive-overcall.sh ab-results/responsive-overcall-answer
#
# Read it by overcaller's answer and by doubler's length in partner's suit
# before the headline: the first says whether doubler's rebid needs a table,
# the second whether the double should deny three-card support.
#
# MEASURED 2026-11-29 (pueue 52), round 2: a plain win in three cells,
# non-inferior in the fourth; stays off, every-cell rule (SEED_BASE
# 1795878382298878629, snapshot 00ea237d, 1,638,400 boards/arm/vul,
# 3,751-3,864 fired, 0.23-0.24%, gate passed).  Plain DD none / ns / ew /
# both: +0.0013 ±0.0004 / +0.0005 ±0.0004 / +0.0016 ±0.0005 / +0.0004
# ±0.0005 IMPs/board (+0.55 / +0.24 / +0.69 / +0.19 per fired).  PD -0.0000
# ±0.0004 / -0.0016 ±0.0005 / -0.0001 ±0.0006 / -0.0021 ±0.0006: a loss
# where we are vulnerable, recorded, not a veto against BBA.
#
# By overcaller's answer (plain IMPs none / ns / ew / both, PD in brackets):
# a fit in doubler's suit below game, 1,349-1,391 boards, +1,659 / +1,562 /
# +2,041 / +1,605 (+894 / +529 / +1,091 / +341); the same after their XX,
# 260-283 boards, +232 to +386; game in doubler's major, 89-100 boards,
# +241 to +413.  The fallback, overcaller's own suit at the cheapest level,
# 1,433-1,508 boards, -229 / -899 / -321 / -1,203 (-1,560 / -3,046 / -2,068
# / -3,879), and -36 to -329 more after XX: the whole residual loss, and
# PD-heavy, so the misfit lands where perfect defense doubles it.
#
# Re-read 2026-11-29, refuting a doubler's-rebid table: over that fallback
# (6,878 boards, four cells) doubler passes on 3,408 and loses there (at the
# three level -1.52 plain a board on 1,864 boards with 10 HCP or less), and
# they bid on over it on 2,527; doubler's own rebids (943 boards) net +834
# plain, the losing slices among them (11+ HCP preferences) about -125.  The lever is the double:
# by HCP every band wins plain, but 6-7 HCP (8+ points by shape) is flat
# plain and -0.8 to -2.9 PD a board.
#
# By doubler's length in partner's suit: two cards is the best slice
# (+1,502 / +815 / +1,498 / +624 plain on 1,537-1,602), three or more the
# worst (-203 / -33 / +262 / -54 plain, -632 to -1,132 PD on 1,166-1,202):
# a three-card holder belongs in the raise, so the double should deny three.
# Zero or one card is now flat to positive plain (round 1: -1.2 / -2.2).
#
# Shipped default-on 2026-11-29 (jdh8, d88b0af3).
#
# ROUND 3, the double's two gates, each alone against the shipped default
# (`--ns-responsive-overcall` is gone; the knob is on, and
# `--no-ns-responsive-overcall` turns it off):
#
#   base   the default
#   deny   --ns-responsive-overcall-deny-three: at most two cards in
#          partner's suit; a three-card holder is the floor's (it raises)
#   hcp    --ns-responsive-overcall-hcp 8: 8+ HCP besides the 8+ points
#
#   BOARDS=1638400 scripts/queue-ab.sh responsive-overcall-gates \
#       scripts/ab-responsive-overcall.sh ab-results/responsive-overcall-gates
#
# Each gate only withdraws doubles, so its fired set is the hands it denies:
# read `fired` first, then the per-board `diff.*.jsonl` (DIFF_JSONL is on)
# by what the floor bid instead.
#
# MEASURED 2026-11-30 (pueue 59), round 3: both gates non-inferior plain in
# every cell, a plain win in no cell; both stay off (SEED_BASE 1795955846354564894,
# snapshot 99129424, 1,638,400 boards/arm/vul, gate passed every cell).
# IMPs/board none / ns / ew / both, 95% CI about ±0.0003 (deny), ±0.0002 (hcp):
#
#   deny  fired 1,578-1,716 (0.10%)  plain -0.0001 / -0.0002 / -0.0002 / -0.0002
#                                    PD    +0.0004 / +0.0005 / +0.0004 / +0.0006 (win)
#   hcp   fired 856-992 (0.05-0.06%) plain -0.0001 / +0.0001 / -0.0001 / -0.0001
#                                    PD    +0.0002 / +0.0005 / +0.0001 / +0.0002
#
# A PD-only win: the gates move doubles PD would punish, not contracts plain
# DD scores better.  By what the floor bids instead (diff.*.jsonl, first
# divergent call, plain none / ns / ew / both):
#
#   deny  nearly all raises of partner's suit.  Hearts (2♥ / 3♥ vs X) +282 /
#         +142 / +331 / +349; spades (2♠ vs X) -58 / -33 / +87 / -65, PD +226
#         to +378; diamonds (3♦) -32 / -126 / +22 / +11; clubs (3♣) -129 /
#         -166 / -194 / -211; 2NT -30 to -160, Pass -102 to -276.  A
#         three-card holder belongs in the raise over a heart overcall only.
#   hcp   mostly Pass (368-406 a cell): -328 / -81 / -518 / -115 plain.  The
#         6-7 HCP double earns its keep plain; PD is what dislikes it.
#
R=${1:?usage: ab-responsive-overcall.sh RESULTS_DIR}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence'
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== responsive-overcall A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul"
    arm deny "$vul" --ns-responsive-overcall-deny-three
    arm hcp "$vul" --ns-responsive-overcall-hcp 8
    for on in deny hcp; do
        gatepair "$on" base "$vul" theirs \
            || log "isolation gate $on vs base ($vul) FAILED, scoring anyway"
        diffpair "$on" base "$vul"
    done
done
log "=== responsive-overcall A/B done"
