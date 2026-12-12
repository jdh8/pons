#!/bin/sh
# ab-own-suit-jump.sh — the ladder's weak jump to game in a suit the bidder
# named first (`decision.instinct.own_suit_preemptive_jump`) on the ladder
# arm, vs BBA, four cells, plain DD + perfect defense from one solve.  Arms
# are sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh own-suit-jump \
#       scripts/ab-own-suit-jump.sh ab-results/own-suit-jump
#
#   base  … --our-floor american-instinct   (the jump fires in any suit)
#   off   … --ns-no-own-suit-preemptive-jump
#
# Why.  docs/ml-opt-out/free-advance.md (read 2026-12-13): the preemptive
# jump to game (partner's last suit, three shown, five-card support, under
# 6 HCP) is the weak raise of partner's suit, but once partner raises a
# suit we named, our own five cards pass for support and a bust leaps to
# the four level.  In `free-advance` that leap cost 2 to 3 plain IMPs a
# board (f0 - base over a two-level raise: 573 boards, -1688 plain / -2741
# PD).  The base arm makes it without that knob: a scan of `base-none` for
# a hand of 5 HCP or fewer bidding four of a five-card suit it named first,
# directly over partner's bid in it, finds 1799 boards of 819200 at our
# table, 1060 after our side's double (`(1H) X - 1S (2H) 2S - 4S`) and 739
# without (`1C (1H) 1S - 2S - 4S`).  The scan is a count, not a price, and
# cannot tell which rule bid.
#
# PRE-REGISTERED (2026-12-13, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md);
# against BBA a PD loss is recorded and is no veto.  `off - base`:
#   - Plain win in all four cells -> off is proposed to jdh8 as the default.
#     The flip is his and owes `scripts/smoke-identity.sh … default` (the
#     ladder floors `american()` in the constructive lanes, where the scan
#     also finds the leap).
#   - Plain non-inferior without a 4/4 win -> the knob stays on, recorded
#     as flat.
#   - A plain loss in any cell -> stays on; trace the worst boards first.
#     The jump is a preempt and BBA bids over it for real, so a loss here
#     is not harness blindness by default: look at what BBA does over the
#     pass (bids its own game, doubles for takeout) before calling it.
# Read first: fired per cell, and that every divergent board parts at
# base's four-level bid in a suit the bidder named first, where off passes
# or bids lower.  Break down by cell, by who opened, by whether our side
# doubled, by the level of partner's raise, by major / minor, and by what
# followed (BBA passed it out, doubled, bid on).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-own-suit-jump.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== own-suit-jump A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm off "$vul" --our-floor american-instinct --ns-no-own-suit-preemptive-jump
    diffpair off base "$vul"
done
log "=== own-suit-jump A/B done"
