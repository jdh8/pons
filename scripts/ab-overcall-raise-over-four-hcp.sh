#!/bin/sh
# ab-overcall-raise-over-four-hcp.sh — the four-card raise of partner's
# major-suit overcall to four over RHO's four-level bid, with and without
# a 7 HCP floor (`decision.instinct.overcall_raise_over_four = Some(4)`,
# `overcall_raise_over_four_hcp` 0 or 7; both default off), on the ladder
# arm, vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh overcall-raise-over-four-hcp \
#       scripts/ab-overcall-raise-over-four-hcp.sh \
#       ab-results/overcall-raise-over-four-hcp
#
#   base  … (the default: 13 points, or ten known trumps over their game)
#   s4    … --ns-overcall-raise-over-four 4
#   h7    … --ns-overcall-raise-over-four 4 --ns-overcall-raise-over-four-hcp 7
#
# Why.  `(1♥) 1♠ (4♥) 4♠` on `QT42.732.3.AQ942` and not on
# `J642.Q63.Q42.984`.  A/B `overcall-raise-over-four` (read 2026-12-25,
# scripts/ab-overcall-raise-over-four.sh) took the rule's third branch:
# `s4` won plain only where we are not vulnerable (+0.00080 / -0.00111 /
# +0.00179 / -0.00011 at none / ns / ew / both).  The loss was the raise
# on 0 to 6 HCP that ends in four of the major doubled (1,422 boards,
# -6,371 / -7,042 plain / PD); 7 HCP or more was 2,610 boards, +6,349 /
# +3,872, positive on plain in every cell (none +1,770, ns +598, ew
# +2,497, both +1,484).  That slice is post hoc, so it is measured here on
# a fresh seed.  jdh8 (2026-12-26, "All decisions as suggested") took the
# offered follow-up; of its two forms this run measures the floor (`h7`)
# directly and the not-vulnerable form as `s4`'s none and ew cells, a
# replication of the first run's.
#
# Prediction (the post-hoc slice): h7 +0.0011 / +0.0004 / +0.0015 /
# +0.0009 plain at none / ns / ew / both, +0.0010 plain / +0.0006 PD
# pooled; s4 as in the first run; the plain half-width is about 0.0003, so
# ns is the cell in doubt.
#
# PRE-REGISTERED (2026-12-26, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - h7 wins plain 4/4 -> `Some(4)` with the floor at 7 is proposed to
#     jdh8.
#   - Otherwise, s4 wins plain at none and at ew again -> the
#     not-vulnerable form is proposed: a vulnerability gate is owed
#     authoring (no A/B of its own: off it is `base`, on it is these two
#     cells, measured twice), with the floor at 7 under it if h7 - s4 wins
#     plain at none and ew, and at 0 otherwise.
#   - Otherwise both knobs stay off, recorded opt-ins, and the lane closes.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts where
# the arm bids four of partner's major, at advancer's first turn over
# RHO's four-level suit bid; in h7 - s4 every divergent board is s4's
# raise on 0 to 6 HCP (check `off_call`: base may double there, 95 boards
# of 5,489 in the first run).  Break down by cell, by HCP band (7-9 /
# 10+), by RHO's bid (their major game / four of a minor), by the level
# of partner's bid (1 / 2 / 3), and by how the arm's auction ended.
#
# MEASURED (read 2026-12-26; pueue 44, SEED_BASE=1798225309424811168,
# 1,638,400 boards a cell; docs/ml-opt-out/overcall-raise-fit.md).  Plain /
# PD IMPs/board at none / ns / ew / both:
#   h7 - base  +0.0011 / +0.0003 / +0.0017 / +0.0010   (plain)
#              +0.0007 / -0.0002 / +0.0010 / +0.0004   (PD)
#   s4 - base  +0.0007 / -0.0012 / +0.0019 / -0.0002   (plain)
#              +0.0001 / -0.0019 / +0.0011 / -0.0009   (PD)
#   h7 - s4    +0.0004 / +0.0014 / -0.0002 / +0.0011   (plain)
#              +0.0006 / +0.0017 / -0.0000 / +0.0013   (PD)
# Pooled h7 - base +6,509 +-1,568 / +3,178 +-1,505 IMPs.  Verdict: second
# branch.  h7 wins plain at none, ew and both, non-inferior at ns; s4 wins
# at none and ew again; h7 - s4 does not win at ew, so the not-vulnerable
# form with the floor at 0 is proposed (gate unauthored).  Both knobs stay
# off; the pick is jdh8's.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-overcall-raise-over-four-hcp.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== overcall-raise-over-four-hcp A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm s4 "$vul" --our-floor american-instinct --ns-overcall-raise-over-four 4
    arm h7 "$vul" --our-floor american-instinct --ns-overcall-raise-over-four 4 --ns-overcall-raise-over-four-hcp 7
    diffpair s4 base "$vul"
    diffpair h7 base "$vul"
    diffpair h7 s4 "$vul"
done
log "=== overcall-raise-over-four-hcp A/B done"
