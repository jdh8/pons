#!/bin/sh
# ab-overcall-raise-to-five.sh — the raise of partner's overcall to five
# over RHO's four-level bid, on our own length
# (`decision.instinct.overcall_raise_to_five`, default off), on the ladder
# arm, vs BBA, four cells, plain DD + perfect defense from one solve.  Arms
# are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh overcall-raise-to-five \
#       scripts/ab-overcall-raise-to-five.sh \
#       ab-results/overcall-raise-to-five
#
#   base  … (the default: eleven known trumps, ten with a singleton in
#           their major, nine with the count of the high-level double)
#   s4    … --ns-overcall-raise-to-five 4
#   s5    … --ns-overcall-raise-to-five 5
#
# Why.  `(1♠) 2♣ (4♠) 5♣` on `93.J6.KT65.KQJ83` as a passed hand, `(1♥) 2♦
# (4♥) 5♦` on `A98542..A985.864`.  The ladder bids five there only through
# `game_level_fit`.  At the anchor `4b21316e` (snapshot
# `ab-results/anchor/2026-12-25-d2bd5801`, 409,600 boards, cells none and
# both) the net bids five of partner's suit where the ladder passes, with
# partner's single bid below the four level and our hand silent, on 66
# boards, +189 plain / +153 PD IMPs for the net: a minor 38 (+172 / +156),
# a major 28 (+17 / -3); four cards 44 (+128 / +79), five or more 20 (+61 /
# +75), three 2; 0 to 6 HCP 8 (-27 / -16), 7 to 9 41 (+175 / +156), 10 or
# more 17 (+41 / +13); partner's bid at the two level 39 (+177 / +141), the
# three level 24 (+36 / +42); none 45 (+102 / +88), both 21 (+87 / +65).
# The net picks its hands; the knob raises every hand of the length on 7
# HCP (`overcall_raise_over_four_hcp`), so the trace is an upper bound, and
# `game_level_fit`'s own A/B priced the five level below eleven known
# trumps as a loss (docs/ml-opt-out/bids-over-their-game.md).
#
# Prediction (upper bound): s4 +0.0004 plain / +0.0003 PD IMPs/board, s5
# +0.0001 / +0.0002; the plain half-width is about 0.0002.
#
# PRE-REGISTERED (2026-12-26, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - s4 wins plain 4/4 and the step s4 - s5 loses plain in no cell ->
#     `Some(4)` is proposed to jdh8.
#   - Otherwise, s5 wins plain 4/4 -> `Some(5)` is proposed.
#   - A win in the minors with a loss in the majors (read from the jsonl,
#     a post-hoc slice) -> a minor-only form is offered as a follow-up on a
#     fresh seed, the knob stays `None`.
#   - Otherwise the knob stays `None`, a recorded opt-in; a plain loss in
#     any cell owes a trace of the worst boards by class first.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts where
# the arm bids five of partner's suit and base passes (check `off_call !=
# '-'`; a board where base doubles or bids is a shadowing bug, the raise
# sits at 118, above the penalty double).  Break down by cell, by major or
# minor, by our length (4 / 5+), by HCP (7-9 / 10+), by our shortest suit,
# by RHO's bid (`4♥` / `4♠` / four of a minor), by the level of partner's
# bid, and by how the arm's auction ended (ours undoubled, ours doubled,
# theirs at the five level doubled or not).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-overcall-raise-to-five.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== overcall-raise-to-five A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm s4 "$vul" --our-floor american-instinct --ns-overcall-raise-to-five 4
    arm s5 "$vul" --our-floor american-instinct --ns-overcall-raise-to-five 5
    diffpair s4 base "$vul"
    diffpair s5 base "$vul"
    diffpair s4 s5 "$vul"
done
log "=== overcall-raise-to-five A/B done"
