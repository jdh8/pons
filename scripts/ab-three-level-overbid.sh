#!/bin/sh
# ab-three-level-overbid.sh — two gates on the ladder's three-level overbids
# (`decision.instinct.silent_rebid_length`, `decision.instinct.reraise_fit`)
# on the ladder arm, vs BBA, four cells, plain DD + perfect defense from one
# solve.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh three-level-overbid \
#       scripts/ab-three-level-overbid.sh ab-results/three-level-overbid
#
# Why.  Worklist item 2 of docs/ml-opt-out.md §5 (traced 2026-12-03, re-read
# on the `9285a501` anchor 2026-12-05): the net passes where the ladder bids
# `3♠`, `3♥` or `3♦`, 9,927 boards of 409,600 (none + both), +15,043 plain
# IMPs for the net.  Two rules carry it (probed with `probe-decision`):
#
#   rebid    the competitive rebid's three-level rule (seven cards or a good
#            six).  First call at the two level, partner silent, six cards:
#            1,863 boards, +4,291 plain / +7,839 PD (+2.30 plain a board);
#            seven cards 145 boards, +186.  First call at the one level is
#            +0.48 a board and stays out of the gate.
#   reraise  the raise ladder's three-level rung (three-card support, 10
#            points) reading partner's raise of OUR suit as a suit to raise:
#            4,671 boards, +7,623 plain / +17,154 PD.  Five trumps facing a
#            single raise is most of it.
#
#   base     … (both knobs off, the default)
#   r7       … --ns-silent-rebid-length 7  (a seventh card)
#   rnever   … --ns-silent-rebid-length 14 (no such rebid at all)
#   law      … --ns-reraise-fit 9          (known nine trumps, or 17 points)
#   fnever   … --ns-reraise-fit 14         (17 points only)
#
# `silent_rebid_length` binds when our first non-pass call was a two-level
# bid of the suit and partner has only passed.  `reraise_fit` binds on the
# three-level raise rung when we have personally bid the suit and an opponent
# has acted; it counts our length plus the minimum partner has SHOWN (the
# reading, so a sandwich overcall read as four cards counts four).
#
# Read each arm against base: fired per cell.  Check that every divergent
# board parts at our pass where base bids the three-level suit.  The arms
# nest (r7 inside rnever, law inside fnever), so:
#   rebid    rnever minus r7 is the seven-card band; band rnever by suit
#            length, by whether RHO bid in front of the rebid, by weak two
#            versus two-level overcall.
#   reraise  fnever minus law is the known nine-card fit; band fnever by the
#            bidder's own length, by RHO's call (pass = nobody pushed us,
#            bid, double), by who opened, by opener/overcaller versus the
#            raiser bidding again, and by the bidder's points (10-12, 13-14,
#            15-16: is 17 the right escape?).
# Verdict per docs/measurement.md and docs/ml-opt-out.md §4: plain DD is the
# verdict, PD the guard; delta = 0.002 IMPs/board.  Both knobs are ladder
# rules in contested auctions; `american()` is checked by the seeded
# `smoke-default` identity (`scripts/smoke-identity.sh`) if a default flips.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-three-level-overbid.sh RESULTS_DIR}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence'
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== three-level-overbid A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm r7 "$vul" --our-floor american-instinct --ns-silent-rebid-length 7
    diffpair r7 base "$vul"
    arm rnever "$vul" --our-floor american-instinct --ns-silent-rebid-length 14
    diffpair rnever base "$vul"
    arm law "$vul" --our-floor american-instinct --ns-reraise-fit 9
    diffpair law base "$vul"
    arm fnever "$vul" --our-floor american-instinct --ns-reraise-fit 14
    diffpair fnever base "$vul"
done
log "=== three-level-overbid A/B done"
