#!/bin/sh
# ab-ladder-overbids.sh — two of the ladder's bids the net passes: the
# four-level raise of partner's minor
# (`decision.instinct.four_level_minor_raise`) and the notrump overcall over
# their notrump (`decision.instinct.notrump_overcall_over_notrump`), each
# turned off against the base on the ladder arm, vs BBA, four cells, plain
# DD + perfect defense from one solve.  Arms are sequential and share one
# persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh ladder-overbids \
#       scripts/ab-ladder-overbids.sh ab-results/ladder-overbids
#
#   base    … (the default: both rules on)
#   no4m    … --ns-no-four-level-minor-raise
#   no2nt   … --ns-no-notrump-overcall-over-notrump
#
# Why.  docs/ml-opt-out.md §5, "Two overbids".  At the BBA anchor a8db8257
# (net minus ladder, 409,600 boards, none + both):
#   - The ladder bids `4♣` or `4♦` where the net passes on 1,778 boards,
#     +3,481 plain / +7,750 PD IMPs for the net, every one in a suit our
#     side had named.  Partner's own three-level bid is live on 1,102 of
#     them: undoubled 977 / +1,770 / +3,863, doubled 125 / +649 / +834; they
#     had bid over it on 674 / +1,062 / +3,053.  The largest auctions are
#     opener's raise of a jump raise: `1♣ (1♦) 3♣ (-)` then `4♣` 115 boards
#     +277 plain / +611 PD, `1♣ (1♥) 3♣ (-)` 119 / +221 / +586,
#     `1♦ (1♠) 3♦ (-)` 116 / +195 / +433.  The raise ladder's top rung is
#     three-card support and 13 points in any suit; in a minor it is not
#     game.
#   - The ladder bids `2NT` where the net passes on 337 boards, +1,114 plain
#     / +2,642 PD, with 15 to 17 HCP on 318 of them.  Their live bid is `1NT`
#     on 217 (+850 / +1,899, +3.9 plain a board): `(1NT) - (-)` 94 boards,
#     `(1♠) - (1NT)` 48.  The natural notrump overcall (15 to 18, balanced,
#     their suits stopped) bids at the cheapest level whatever they bid.
# Both are ladder rules the net arm never runs (docs/ml-opt-out.md §4,
# first row).  The two lanes share no auction, so each arm is read against
# base on its own.
#
# The trace sees only boards where the net passes; each knob also removes
# bids the net makes, so no prediction is made.
#
# PRE-REGISTERED (2026-12-08, before any number is read).  delta = 0.002
# IMPs/board; plain DD is the verdict, PD the guard (docs/measurement.md).
# For each arm separately:
#   - Plain win in all four cells -> the knob is proposed to jdh8 as
#     default off.  PD is expected to win with it; a PD loss against BBA is
#     recorded, not a veto.  The flip is his and owes
#     `scripts/smoke-identity.sh`.
#   - Plain non-inferior 4/4 (every lower bound above -delta) with a PD win
#     4/4 -> also proposed, as a recorded PD-led change.
#   - Otherwise it stays on; read the classes below before calling it dead.
# Read first: fired per cell, and that every divergent board parts at
# base's `4m` raise (no4m) or base's notrump overcall over their notrump
# (no2nt).  no4m: break down by whether partner's bid or theirs is live, by
# what the arm does instead (pass, `3NT`, `5m`, double), by the raiser's
# points and trumps.  no2nt: by their live bid (`1NT`, a two-level response
# to it), by seat, by what the arm does instead (pass, double, a suit), by
# HCP.  Both by our vulnerability.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-ladder-overbids.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== ladder-overbids A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm no4m "$vul" --our-floor american-instinct --ns-no-four-level-minor-raise
    arm no2nt "$vul" --our-floor american-instinct --ns-no-notrump-overcall-over-notrump
    diffpair no4m base "$vul"
    diffpair no2nt base "$vul"
done
log "=== ladder-overbids A/B done"
