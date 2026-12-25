#!/bin/sh
# ab-overcall-raise-over-four.sh — the raise of partner's major-suit
# overcall to four over RHO's four-level bid, on our own length
# (`decision.instinct.overcall_raise_over_four`, default off), on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one
# solve.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh overcall-raise-over-four \
#       scripts/ab-overcall-raise-over-four.sh \
#       ab-results/overcall-raise-over-four
#
#   base  … (the default: 13 points, or ten known trumps over their game)
#   s4    … --ns-overcall-raise-over-four 4
#   s3    … --ns-overcall-raise-over-four 3
#
# Why.  `(1♥) 1♠ (4♥) 4♠` on `QT4.732.3.AKQ942`.  The ladder's raise to
# four asks 13 points, `game_level_fit` (default 10) ten known trumps and
# only over their game.  At the anchor `1a11529b` (409,600 boards, cells
# none and both) the net bids four of partner's major there where the
# ladder passes on 126 boards, +630 plain / +477 PD IMPs for the net: three
# cards 35 (+253 / +220), four 66 (+293 / +219), five or more 23 (+94 /
# +59), two 2; RHO's `4♥` 65 (+348 / +295), his four of a minor 61 (+282 /
# +182); partner's bid at the one level 35 (+152 / +114), the two level 49
# (+320 / +298), the three level 42 (+158 / +65); none 75 (+357 / +273),
# both 51 (+273 / +204); 0 to 6 HCP 20 (+130 / +131), 7 to 9 63 (+295 /
# +217), 10 or more 43 (+205 / +129).  The net picks its hands; the knob
# raises on every hand of the length, so the trace is an upper bound.
# `game_level_fit`'s own A/B lost the ninth known trump and the bid over
# their four of a minor on the Law alone; this rule is narrower (a major,
# partner's one bid, our first turn) and is not that verdict re-run, but
# the minor slice is the one to read first.
#
# Prediction (upper bound): s4 +0.0009 plain / +0.0007 PD IMPs/board, the
# step s3 - s4 +0.0006 / +0.0005; the arms fire well above the net's 0.03%
# of boards; the plain half-width is about 0.0003.
#
# PRE-REGISTERED (2026-12-24, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - s3 wins plain 4/4 and the step s3 - s4 loses plain in no cell ->
#     `Some(3)` is proposed to jdh8.
#   - Otherwise, s4 wins plain 4/4 -> `Some(4)` is proposed.
#   - A win only where we are vulnerable or only where we are not -> the
#     split by vulnerability is offered as a follow-up, the knob stays
#     `None`.
#   - Otherwise the knob stays `None`, a recorded opt-in; a plain loss in
#     any cell owes a trace of the worst boards by class first.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that every divergent board parts where
# the arm bids four of partner's major and base passes, at advancer's
# first turn over RHO's four-level suit bid (check `off_call != '-'`).
# Break down by cell, by our length (3 / 4 / 5+), by HCP band, by RHO's
# bid (their major game / four of a minor), by the level of partner's bid
# (1 / 2 / 3), and by how the arm's auction ended (four of the major
# undoubled / doubled, theirs at the five level undoubled / doubled, ours
# higher).
#
# MEASURED 2026-12-25 at d193998a (the queue snapshot, unsigned twin of the
# authoring commit 3f48f274; pueue 33 `overcall-raise-over-four`,
# SEED_BASE=1798127309243419677, 1638400 bd/arm/vul).  IMPs/board +- 95%:
#   pair        cell  fired  plain DD           PD                 verdicts
#   s4 - base   none  1347   +0.00080 +-0.0003  +0.00033 +-0.0003  win / win
#   s4 - base   ns    1334   -0.00111 +-0.0004  -0.00175 +-0.0004  loss / loss
#   s4 - base   ew    1381   +0.00179 +-0.0004  +0.00105 +-0.0004  win / win
#   s4 - base   both  1427   -0.00011 +-0.0004  -0.00084 +-0.0004  non-inf / loss
#   s3 - base   none  4014   -0.00246 +-0.0006  -0.00390 +-0.0006  loss / loss
#   s3 - base   ns    3739   -0.00687 +-0.0007  -0.00857 +-0.0007  loss / loss
#   s3 - base   ew    4176   +0.00036 +-0.0007  -0.00164 +-0.0007  non-inf / loss
#   s3 - base   both  3898   -0.00503 +-0.0007  -0.00672 +-0.0007  loss / loss
#   s3 - s4     none  2667   -0.00326 +-0.0005  -0.00423 +-0.0005  loss / loss
#   s3 - s4     ns    2405   -0.00577 +-0.0006  -0.00682 +-0.0006  loss / loss
#   s3 - s4     ew    2795   -0.00143 +-0.0006  -0.00270 +-0.0006  loss / loss
#   s3 - s4     both  2471   -0.00492 +-0.0006  -0.00588 +-0.0006  loss / loss
# Read first held but for 95 `s4` boards where base doubled (+511 / +220).
# Third branch: `s4` wins plain only where we are not vulnerable, so the
# knob stays `None` and the vulnerability split is offered.  The loss is
# 0 to 6 HCP ending in four of the major doubled (1,422 boards, -6,371 /
# -7,042); 7 HCP or more is +6,349 / +3,872 on 2,610 (post hoc).  Read
# block: docs/ml-opt-out/overcall-raise-fit.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-overcall-raise-over-four.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== overcall-raise-over-four A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm s4 "$vul" --our-floor american-instinct --ns-overcall-raise-over-four 4
    arm s3 "$vul" --our-floor american-instinct --ns-overcall-raise-over-four 3
    diffpair s4 base "$vul"
    diffpair s3 base "$vul"
    diffpair s3 s4 "$vul"
done
log "=== overcall-raise-over-four A/B done"
