#!/bin/sh
# ab-overcall-ceiling-over-preempt.sh — a raised overcall ceiling kept to
# their one-level openings (`decision.instinct.overcall_ceiling` above 16
# with `overcall_ceiling_over_preempt = Some(16)`), on the ladder arm, vs
# BBA, four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh overcall-ceiling-over-preempt \
#       scripts/ab-overcall-ceiling-over-preempt.sh \
#       ab-results/overcall-ceiling-over-preempt
#
#   base    … --ns-overcall-ceiling 16   (the default)
#   c18p16  … --ns-overcall-ceiling 18 --ns-overcall-ceiling-over-preempt 16
#   c20p16  … --ns-overcall-ceiling 20 --ns-overcall-ceiling-over-preempt 16
#
# Why.  A/B `overcall-ceiling` (read 2026-12-29, scripts/ab-overcall-ceiling.sh)
# left the ceiling at 16: c18 was only non-inferior at ew and c20 lost
# there.  Its trace by their opening's level: where the arm bids a suit and
# base doubles, c20 gains over their one-level openings in every cell
# (10,534 boards, +11,095 plain / +10,119 PD IMPs) and loses over their
# two- and three-level openings (2,325, -5,206 / -4,413; 2,777, -4,096 /
# -2,916).  The knob caps the ceiling when their opening was not a
# one-level bid.  docs/ml-opt-out/fourth-seat-overcalls.md.
#
# Prediction (in-sample: every divergent board of that run whose auction
# they opened at the one level; the split was chosen after the read, so
# expect less).  IMPs/board, plain / PD, cells none, ns, ew, both:
#   c18p16 - base    +0.0021 / +0.0011, +0.0026 / +0.0017, +0.0014 / +0.0002,
#                    +0.0019 / +0.0008
#   c20p16 - base    +0.0029 / +0.0013, +0.0036 / +0.0020, +0.0018 / -0.0001,
#                    +0.0024 / +0.0005
#   c20p16 - c18p16  +0.0009 / +0.0002, +0.0010 / +0.0003, +0.0004 / -0.0002,
#                    +0.0005 / -0.0003
# The plain half-width is about 0.0006.
#
# PRE-REGISTERED (2026-12-29, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
#   - c20p16 wins plain 4/4 and the step c20p16 - c18p16 loses plain in no
#     cell -> ceiling 20 with the cap at 16 is proposed to jdh8.
#   - Otherwise, c18p16 wins plain 4/4 -> ceiling 18 with the cap at 16 is
#     proposed.
#   - Otherwise both knobs stay as they are, recorded opt-ins; a plain loss
#     in any cell owes a trace of the worst boards by class first (by level
#     of the overcall, by seat, by suit length).
# A proposal here is conditional on `overcall-notrump-advance` and
# `doubler-new-suit-contested` (pueue 8 and 10): if the doubler's tail wins
# there, the ceiling owes its diff against that completed control before a
# flip.  A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell, and that no divergent board has their
# opening above the one level (the cap must make those boards identical to
# base).  Class the first divergent call (arm suit / base double; base
# pass; base notrump; a later turn).  Break down by cell, by the
# overcall's level, by suit length (5 / 6+), by seat (over RHO's response
# / pass-out / other), and by how the arm's auction ended.
#
# MEASURED 2026-12-30 at 334382e4 (the queue snapshot, a freeze of the
# authoring commit db8e1a53; pueue 12 `overcall-ceiling-over-preempt`,
# SEED_BASE=1798560159957352908, 1638400 bd/arm/vul).  IMPs/board +- 95%:
#   pair             cell  fired  plain DD          PD                verdicts
#   c18p16 - base    none  3155   +0.0021 +-0.0004  +0.0012 +-0.0005  win / win
#   c18p16 - base    ns    3114   +0.0025 +-0.0005  +0.0017 +-0.0005  win / win
#   c18p16 - base    ew    3166   +0.0016 +-0.0005  +0.0004 +-0.0005  win / non-inferior
#   c18p16 - base    both  3105   +0.0020 +-0.0005  +0.0010 +-0.0006  win / win
#   c20p16 - base    none  4744   +0.0027 +-0.0005  +0.0006 +-0.0006  win / win
#   c20p16 - base    ns    4711   +0.0032 +-0.0006  +0.0015 +-0.0007  win / win
#   c20p16 - base    ew    4747   +0.0017 +-0.0006  -0.0008 +-0.0007  win / loss
#   c20p16 - base    both  4687   +0.0022 +-0.0007  +0.0002 +-0.0007  win / non-inferior
#   c20p16 - c18p16  none  1589   +0.0006 +-0.0003  -0.0006 +-0.0003  win / loss
#   c20p16 - c18p16  ns    1597   +0.0007 +-0.0003  -0.0002 +-0.0004  win / non-inferior
#   c20p16 - c18p16  ew    1581   +0.0001 +-0.0003  -0.0012 +-0.0004  non-inferior / loss
#   c20p16 - c18p16  both  1582   +0.0002 +-0.0004  -0.0008 +-0.0004  non-inferior / loss
# VERDICT: the rule's first branch (c20p16 wins plain 4/4, the step loses
# plain in no cell), so ceiling 20 with the cap at 16 is what the rule
# proposes; c18p16 wins plain 4/4 too.  The read-first check held: every
# divergent board of all three diffs has their opening at the one level.
# The proposal is CONDITIONAL under docs/measurement.md item 10 (a win
# against the mainstream double-then-bid line): of the 10,410 boards
# where c20p16 bids a suit and base doubles (+10,544 plain / +10,121 PD
# IMPs), 4,134 (+5,668 / +5,939) are boards where they bid again, partner
# passed and base's doubler could only double a second time, the tail
# `doubler_new_suit_contested` authors and base lacks; where base's
# doubler names its suit next turn the overcall gains nothing on plain
# (2,330 boards, -480 / +967).  No flip is proposed until the capped
# ceiling is measured against a control with that tail.
# Read: docs/ml-opt-out/fourth-seat-overcalls.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-overcall-ceiling-over-preempt.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== overcall-ceiling-over-preempt A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct --ns-overcall-ceiling 16
    arm c18p16 "$vul" --our-floor american-instinct --ns-overcall-ceiling 18 --ns-overcall-ceiling-over-preempt 16
    arm c20p16 "$vul" --our-floor american-instinct --ns-overcall-ceiling 20 --ns-overcall-ceiling-over-preempt 16
    diffpair c18p16 base "$vul"
    diffpair c20p16 base "$vul"
    diffpair c20p16 c18p16 "$vul"
done
log "=== overcall-ceiling-over-preempt A/B done"
