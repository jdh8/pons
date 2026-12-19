#!/bin/sh
# ab-passed-opening-double-length.sh — two follow-ups to the passed-opening
# double's high floor, each against the default, on the ladder arm, vs BBA,
# plain DD + perfect defense from one solve:
# `decision.instinct.passed_opening_double_high_length` (a cap on the length
# in their suit, four cells) and
# `decision.instinct.passed_opening_double_high_floor_vulnerable` (the high
# floor while we are vulnerable, the two cells where we are).  Both default
# off.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh passed-opening-double-length \
#       scripts/ab-passed-opening-double-length.sh ab-results/passed-opening-double-length
#
#   base  … (the default: `passed_opening_double_floor = Some(18)` at every level)
#   l3    … --ns-passed-opening-double-high-length 3
#   v20   … --ns-passed-opening-double-high-floor-vulnerable 20   (ns and both only)
#
# Why.  `scripts/ab-passed-opening-double-high.sh` (read 2026-12-18) raised
# the floor to 20 from the two level up and lost plain at none.  Its 3,784
# divergent boards (opener's 18-19 HCP, four cells of 1,638,400) split two
# ways, and each split is one arm here.
#   By opener's length in their last suit: void 110 boards -128 plain / +22
#   PD IMPs for barring the double, singleton 823 -1,373 / +534, doubleton
#   1,259 +21 / +4,193, three 895 +136 / +3,501, four or more 697 +2,205 /
#   +5,787.  `l3` bars the double on four or more cards, at any strength,
#   while partner has stayed silent.
#   By our vulnerability: vulnerable (ns, both) 1,820 boards +1,631 /
#   +8,352, not vulnerable (none, ew) 1,964 -770 / +5,685.  `v20` is that
#   run's `h20` while we are vulnerable only, so none and ew cannot move and
#   are not run for it.
# Both splits were chosen after that read, so this run is their first
# honest test.  The two are not nested: each is read against base.
#
# Prediction.  l3 fires on about 0.011% of boards (about 175 a cell),
# +0.0003 plain / +0.0009 PD IMPs a board; it also bars the 20+ HCP double
# on four cards, which that run never moved.  v20 fires on about 0.056%,
# +0.0003 / +0.0023 at ns and +0.0007 / +0.0028 at both.
#
# PRE-REGISTERED (2026-12-18, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  A scorer's verdict is its worst cell.
# The rule is the high floor's, per arm:
#   - The arm wins plain in every cell it runs (l3 four, v20 two) -> its
#     value is proposed to jdh8 as the default.  The flip is his and owes
#     `scripts/smoke-identity.sh … default`.  If both win, both are
#     proposed, and their joint effect is not measured here.
#   - Plain non-inferior in every cell without winning them all -> the knob
#     stays `None`; the PD column is reported and the lane closes as a
#     recorded opt-in.
#   - A plain loss in any cell -> the knob stays `None`, and the worst
#     boards are traced by class first.
# Read first, l3: fired per cell, and that every divergent board parts
# where base doubles and l3 does not, at the opener's turn after `1x - -`
# with partner silent, their live bid at the two level or higher, opener on
# four or more cards in that suit.  Break down by cell, by opener's HCP
# (18-19 / 20+), by length (four / five or more), by their level, and by
# how base's auction ended (their contract doubled or not, ours).
# Read first, v20: the same check as `h20` (base doubles, v20 does not,
# opener on 18-19 HCP), and the fired rate against that run's 906 / 914.
#
# MEASURED 2026-12-19 at d5ac9016 (unsigned twin 89e43eb0 in the logs; pueue 7
# `passed-opening-double-length`, SEED_BASE=1797643167933994463, 1638400
# bd/arm/vul).  IMPs/board +- 95%.  Every board whose result differs is in
# its arm's shape; no deal is shared with `passed-opening-double-high`.
#   cell  fired  plain DD          PD                verdicts
#   l3 - base    (934 boards, +3,460 plain / +8,435 PD IMPs)
#   none  228    +0.0003 +-0.0001  +0.0011 +-0.0002  win / win
#   ns    237    +0.0005 +-0.0001  +0.0013 +-0.0002  win / win
#   ew    228    +0.0006 +-0.0001  +0.0013 +-0.0002  win / win
#   both  241    +0.0008 +-0.0002  +0.0015 +-0.0002  win / win
#   v20 - base   (1,927 boards, +2,195 / +9,421)
#   ns    959    +0.0005 +-0.0002  +0.0027 +-0.0003  win / win
#   both  968    +0.0008 +-0.0003  +0.0031 +-0.0003  win / win
# Trace.  704 of l3's 934 boards (+2,780 / +6,728) are their bid in the
# suit we opened, 696 of them `1m - - (X) - (2m) - - X`, a takeout double
# of their natural 2m.  408 of v20's boards are l3's and carry +1,729 of
# its +2,195 plain IMPs; net of them v20 is +0.0001 +-0.0002 at ns and
# +0.0002 +-0.0002 at both.
# VERDICT.  Both arms win plain in every cell they ran: `Some(3)` and
# `Some(20)` are both proposed to jdh8.  Their joint effect is unmeasured,
# and the overlap says a joint A/B is owed before v20 flips beside l3.
# Breakdown: docs/ml-opt-out/passed-opening-double.md.
# FLIPPED 2026-12-19 (jdh8): `passed_opening_double_high_length = Some(3)`
# is the crate default, so this runner's `base` and `v20` arms carry the
# cap at HEAD; rerun it from a checkout before the flip.  The vulnerable
# floor stays `None`, held for `scripts/ab-passed-opening-double-joint.sh`.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-passed-opening-double-length.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== passed-opening-double-length A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm l3 "$vul" --our-floor american-instinct --ns-passed-opening-double-high-length 3
    diffpair l3 base "$vul"
    case $vul in
        ns | both)
            arm v20 "$vul" --our-floor american-instinct \
                --ns-passed-opening-double-high-floor-vulnerable 20
            diffpair v20 base "$vul"
            ;;
    esac
done
log "=== passed-opening-double-length A/B done"
