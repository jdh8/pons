#!/bin/sh
# ab-free-advance.sh — the ladder's free advance of partner's takeout double
# over RHO's one-level bid (`decision.instinct.free_advance`) on the ladder
# arm, vs BBA, four cells, plain DD + perfect defense from one solve.  Arms
# are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh free-advance \
#       scripts/ab-free-advance.sh ab-results/free-advance
#
#   base  … --our-floor american-instinct   (the overcall rule: 8 / 10 points)
#   f6    … --ns-free-advance 6
#   f4    … --ns-free-advance 4
#   f0    … --ns-free-advance 0
#
# Why.  docs/ml-opt-out/free-advance.md (anchor `f5237c0c`): over
# `P* (1x) X (1y)` and `P* (1x) X (1NT)` (also after a balancing double) the
# net bids a suit at the cheapest level where the ladder passes on 584
# boards of 409,600, +884 plain / +810 PD IMPs; 482 of them on five or more
# cards, +719 / +737 (four cards: 101, +164 / +77, left alone).  By the
# bidder's HCP on the 482 (boards, plain / PD): 8+: 78, +140 / +181; 6-7:
# 113, +206 / +203; 4-5: 171, +188 / +129; 0-3: 120, +185 / +224.  By
# vulnerability: none 244, +450 / +454; both 238, +269 / +283.  The trace
# sees only the boards where the net chose to bid and the net's own
# continuations, so it sizes the arms and is no verdict.
#
# PRE-REGISTERED (2026-12-12, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md);
# against BBA a PD loss is recorded and is no veto.  Each arm is read
# against base, and each step against the narrower arm (`f4 - f6`,
# `f0 - f4`).
#   - An arm that wins plain in all four cells is proposed to jdh8 as the
#     default; of several, the widest whose step over the narrower one is
#     not a plain loss in any cell.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.
#   - Plain non-inferior without a 4/4 win -> the knob stays `None`,
#     recorded as flat.
#   - A plain loss in any cell -> stays `None`; trace the worst boards first
#     (the doubler raising a bust on his own count, a strong doubler passing
#     a bid he now reads as weak, our bid pushing them into a making game).
# Read first: fired per cell, and that every divergent board parts at the
# arm's suit bid over `P* (1x) X (1y)` where the other arm passes (or bids
# something else).  Break down by cell, by RHO's bid (suit / 1NT), by our
# level, by the bidder's HCP, and by what followed (the bid stood, the
# doubler raised, they bid on, they doubled).
#
# MEASURED 2026-12-13 at 8b43231f (pueue `free-advance`, the tree of
# 5d45d52d but for docs, SEED_BASE=1797089441133787425, 819200 bd/arm/vul):
# every arm LOSES plain in two or more cells, so the knob stays `None` and
# nothing is proposed.  IMPs/board, 95% CI, plain / PD, the scorer's plain
# verdict:
#   f6-base   none  -0.0000 +-0.0003 / -0.0003 +-0.0003     516 fired  ni
#             ns    -0.0001 +-0.0003 / -0.0002 +-0.0004     537 fired  ni
#             ew    -0.0003 +-0.0003 / -0.0006 +-0.0004     515 fired  loss
#             both  -0.0004 +-0.0003 / -0.0006 +-0.0004     533 fired  loss
#   f4-base   none  -0.0002 +-0.0004 / -0.0010 +-0.0004     839 fired  ni
#             ns    -0.0004 +-0.0004 / -0.0010 +-0.0005     848 fired  ni
#             ew    -0.0008 +-0.0004 / -0.0016 +-0.0005     839 fired  loss
#             both  -0.0008 +-0.0005 / -0.0015 +-0.0006     851 fired  loss
#   f0-base   none  -0.0002 +-0.0005 / -0.0015 +-0.0005    1234 fired  ni
#             ns    -0.0006 +-0.0005 / -0.0019 +-0.0006    1222 fired  loss
#             ew    -0.0010 +-0.0006 / -0.0024 +-0.0007    1237 fired  loss
#             both  -0.0012 +-0.0006 / -0.0026 +-0.0007    1234 fired  loss
#   f4-f6     none  -0.0002 +-0.0002 / -0.0007 +-0.0003     323 fired  ni
#             ns    -0.0003 +-0.0003 / -0.0008 +-0.0003     311 fired  loss
#             ew    -0.0004 +-0.0003 / -0.0010 +-0.0003     324 fired  loss
#             both  -0.0004 +-0.0003 / -0.0010 +-0.0004     318 fired  loss
#   f0-f4     none  +0.0000 +-0.0003 / -0.0005 +-0.0003     395 fired  ni
#             ns    -0.0002 +-0.0003 / -0.0009 +-0.0004     374 fired  ni
#             ew    -0.0002 +-0.0004 / -0.0008 +-0.0004     398 fired  ni
#             both  -0.0004 +-0.0004 / -0.0011 +-0.0004     383 fired  loss
# Every divergent board (2101 f6, 3377 f4, 4927 f0 against base, four cells)
# parts at the arm's suit bid in the seat where the other arm passes.  The
# trace (plain / PD IMPs over the four cells):
#   - RHO's 1NT loses by itself: f6-base 785 boards -813 / -834, RHO's
#     suit 1316 boards +100 / -524.  Base beats 1NT passed out (116 boards,
#     -395 / -686 for bidding) or its doubler doubles again and we push them
#     to the three level (260 boards, -451 / -708).
#   - The free bidder leaps to four of his suit over the doubler's raise, on
#     two rules not written for a suit we named: under 6 HCP the preemptive
#     jump to game (weight 130), on 6+ a point-count game rule (weight 150).
#     f6-base 91 boards -88 / -347; f4-base 584, -1062 / -2527; f0-base
#     1316, -2146 / -5132 (over a two-level raise 573, -1688 / -2741).
#   - The rest of the suit lane: f6 1235 boards +293 / -106; f4 1788, +207 /
#     -517; f0 2413, +578 / -627.  At most +0.0002 IMPs/board plain, under
#     this size's resolution, and PD negative.
# The base arm makes the under-6 leap without the knob (about 1775 boards
# per table of 819200 in `base-none`), so that rule is a lead of its own.
# Lane note: docs/ml-opt-out/free-advance.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-free-advance.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== free-advance A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm f6 "$vul" --our-floor american-instinct --ns-free-advance 6
    arm f4 "$vul" --our-floor american-instinct --ns-free-advance 4
    arm f0 "$vul" --our-floor american-instinct --ns-free-advance 0
    diffpair f6 base "$vul"
    diffpair f4 base "$vul"
    diffpair f0 base "$vul"
    diffpair f4 f6 "$vul"
    diffpair f0 f4 "$vul"
done
log "=== free-advance A/B done"
