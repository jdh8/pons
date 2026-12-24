#!/bin/sh
# ab-overcall-raise-over-cue-three.sh — the raise of partner's direct
# overcall over RHO's cue-bid of it, narrowed by level: four cards for three
# of the suit over a one-level overcall, five for four of it over a
# two-level one (`decision.instinct.overcall_raise_over_cue = Some(4)` with
# `overcall_raise_over_cue_four` at its default `Some(5)`), on the ladder
# arm, vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh overcall-raise-over-cue-three \
#       scripts/ab-overcall-raise-over-cue-three.sh \
#       ab-results/overcall-raise-over-cue-three
#
#   base  … (the default: `overcall_raise_over_cue = None`)
#   c45   … --ns-overcall-raise-over-cue 4
#
# Why.  A/B `overcall-raise-over-cue` (2026-12-24, 1,638,400 boards a cell,
# seed 1798036812396188605) read `Some(4)` at both levels as a plain loss at
# none, ns and both.  Split post hoc, the loss is the four-card raise to
# four over a two-level overcall (4,439 boards, -8,949 plain / -11,524 PD
# IMPs: doubled where base left them in a partscore or 3NT).  The
# three-level raise over a one-level overcall was 1,462 boards, +1,298 /
# +729 (plain per cell +0.00019 +-0.00016 none, +0.00001 +-0.00018 ns,
# +0.00041 +-0.00020 ew, +0.00019 +-0.00021 both), and the four-level raise
# on five or more 632 boards, +380 / +35.  The split was chosen after
# seeing the numbers, so it is measured again here on a fresh seed.
#
# Prediction (from that split, so regressed toward zero): c45 +0.0002 plain
# / +0.0001 PD IMPs/board, fired about 500 a cell; the plain half-width is
# about 0.0002, so a win in every cell is not expected at this size.
#
# PRE-REGISTERED (2026-12-24, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - c45 wins plain 4/4 -> `Some(4)` is proposed to jdh8.  The flip is his
#     and owes `scripts/smoke-identity.sh … default`.
#   - c45 is plain non-inferior 4/4 and the four cells pooled by deal with
#     the first run's same split (two seeds, 3,276,800 boards a cell) win
#     plain in every cell -> `Some(4)` is offered to jdh8 as a recorded
#     trade-off, with both runs' numbers side by side.
#   - Otherwise the knob stays `None` and the lane closes; a plain loss in
#     any cell owes a trace of the worst boards by class first.
# Read first: fired per cell, and that every divergent board parts where
# the arm raises and base passes, at advancer's first turn after
# `P* (open) overcall (cue)` (check `off_call != '-'`: in the first run
# the raise outranked a new suit of base's on 94 boards).  Break down by
# cell, by level (three / four: the four-level boards price
# `overcall_raise_over_cue_four = Some(5)` against `None` with no further
# arm), by our length, by HCP band, by major or minor, and by how the arm's
# auction ended.
#
# MEASURED 2026-12-24 at 718d9ea1 (the queue snapshot, unsigned twin of the
# authoring commit d790c6ef; pueue 28 `overcall-raise-over-cue-three`,
# SEED_BASE=1798095704710122724, 1638400 bd/arm/vul).  IMPs/board +- 95%:
#   pair        cell  fired  plain DD            PD                  verdicts
#   c45 - base  none  503    +0.00034 +-0.00019  +0.00025 +-0.00019  win / win
#   c45 - base  ns    506    +0.00006 +-0.00020  -0.00017 +-0.00020  non-inf / non-inf
#   c45 - base  ew    514    +0.00055 +-0.00023  +0.00045 +-0.00024  win / win
#   c45 - base  both  506    +0.00024 +-0.00023  +0.00004 +-0.00024  win / non-inf
# Read first held but for 26 boards where base bid a new suit (-23 / -20).
# Pooled with the first run's same split, plain: none +0.00030 +-0.00014,
# ns +0.00005 +-0.00015, ew +0.00054 +-0.00017, both +0.00022 +-0.00017.
# Third branch: no 4/4 plain win and ns does not win pooled, so the knob
# stays `None`.  Three level 1,333 boards +1,753 / +1,221; four level 670,
# +209 / -267.  Read block: docs/ml-opt-out/overcall-raise-fit.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-overcall-raise-over-cue-three.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== overcall-raise-over-cue-three A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm c45 "$vul" --our-floor american-instinct --ns-overcall-raise-over-cue 4
    diffpair c45 base "$vul"
done
log "=== overcall-raise-over-cue-three A/B done"
