#!/bin/sh
# ab-one-nt-runout-sd.sh — the single-dummy bracket (plain SD + SD-PD, blind
# lead, 16 worlds) over the two doubled-1NT runout rail runs already on disk.
# No arm is generated: it re-scores the dumps of pueue 17 and pueue 21.
#
#   BOARDS=819200 scripts/queue-ab.sh one-nt-runout-sd \
#       scripts/ab-one-nt-runout-sd.sh
#
#   ab-results/one-nt-runout-rails   rails - base   (xx from 7, the ladder's)
#   ab-results/one-nt-runout-xx9     xx9 - base     (xx from 9)
#
# Why (jdh8, 2026-12-08).  Both runs are a plain-DD win 4/4 with a PD loss
# (4/4 at 7; ew / both at 9).  PD is pessimistic around 1NT: its defenders
# find the killing lead (about +0.3 tricks against 1NT declarers) and every
# failing contract is doubled.  The sd-lead bracket removes the lead half
# (docs/measurement.md, "Plain SD is not an arbiter"): plain SD is the SD
# verdict, SD-PD the guard, quoted together.  The two halves of the rail read
# differently.  The escapes (`1NT (X) 2x` against sitting) reach different
# partscores, so SD-PD is a real guard there.  The business XX ends in the
# same strain and level, and both PD scorers erase the table's X / XX, so
# they are blind to what the redouble earns: on that half plain SD is the
# informative number.
#
# PRE-REGISTERED (2026-12-08, before any number is read).  delta = 0.002
# IMPs/board, each pair read on its own.
#   - plain SD win or non-inferior and SD-PD non-inferior (lower bound above
#     -delta) in all four cells -> the DD PD loss is the lead; say so beside
#     the PD column.  For `rails` that supports the flip at 7, which is
#     still jdh8's; for `xx9` nothing moves (7 stands by his ruling).
#   - SD-PD loss in any cell -> the PD loss survives a blind lead; recorded
#     beside it (against BBA a PD loss is not a veto).
#   - plain SD loss in any cell -> the plain-DD win is lead-dependent; the
#     rail stays off and the worst boards are traced.
# Read first: fired per cell equals the DD diff's (1671 / 1724 / 1648 / 1687
# and 1492 / 1526 / 1483 / 1504), and the sampling fallback rate of both
# arms.
#
# Caveats.  The dumps were generated at 9a8926c4 and fec42f86 and are read
# with this build's system; the first predates the lead-directing double of
# their Stayman (0d61b0d0), which the scorer cannot turn off for the ON arm.
# Every divergent board parts after our own 1NT, so that reading is not on
# the path.  The scorer learns the ON arm's rail through the two flags
# below, added with this runner.
#
# MEASURED 2026-12-09 at 709fb307 (pueue 26; dumps of pueue 17 and 21):
# plain SD WIN 4/4 on both pairs; SD-PD LOSS ew / both at 7 and both at 9.
# Second branch: the PD loss survives a blind lead in those cells, recorded
# beside the PD column, not a veto against BBA.  IMPs/board, 95% CI, plain
# SD / SD-PD:
#   rails-base  none  +0.0045 +-0.0006 / -0.0001 +-0.0007   1920 fired
#               ns    +0.0055 +-0.0008 / -0.0004 +-0.0008   1968 fired
#               ew    +0.0040 +-0.0007 / -0.0013 +-0.0007   1877 fired
#               both  +0.0047 +-0.0008 / -0.0015 +-0.0008   1919 fired
#   xx9-base    none  +0.0020 +-0.0005 / +0.0001 +-0.0006   1667 fired
#               ns    +0.0020 +-0.0006 / -0.0003 +-0.0007   1704 fired
#               ew    +0.0014 +-0.0005 / -0.0006 +-0.0007   1643 fired
#               both  +0.0014 +-0.0006 / -0.0008 +-0.0008   1673 fired
# SD-PD non-inferior in the other five cells (density 0.2527, so delta per
# drawn board is 0.0079).  Against DD the blind lead moves plain by +0.0000
# to +0.0009 and PD by +0.0003 to +0.0011: about half of the DD PD loss at 7
# was the lead, and the not-vulnerable cells clear.
# Read first, corrected: fired does NOT equal the DD diff's and was never
# going to.  `ab-dump-sd` fires on every auction-divergent board (a
# different auction is a different blind lead), `ab-dump-diff` only where
# the contract differs.  Counted over the dumps, the contract-divergent
# boards are exactly the DD figures in all eight cells (1671 / 1724 / 1648 /
# 1687 and 1492 / 1526 / 1483 / 1504); the other 229 to 249 (rails) and 160
# to 178 (xx9) per cell reach the same contract by another route.  Sampling
# fallback: 1.2% to 2.3% of worlds, 2.5% to 4.2% of boards, both arms alike.
#
# FLIPPED 2026-12-10 (jdh8): the rail is on by default.  The arms below are
# spelled out so a rerun still measures it: the off arm reads with --off-ns-no-one-nt-runout-rails.
#
# Resumable: a scored cell is skipped.  Iron rule: do NOT rebuild binaries
# while this runs.
BUILD_EXTRA='--example ab-dump-sd'
R=ab-results/one-nt-runout-rails
. "$(dirname "$0")/ab-lib.sh"

log "=== one-nt-runout-sd start, sha=$SHA"
for pair in one-nt-runout-rails:rails:7 one-nt-runout-xx9:xx9:9; do
    R=ab-results/${pair%%:*}
    rest=${pair#*:}
    for vul in none ns ew both; do
        DENSITY=$(density_of "$R/base-$vul")
        sddiff "${rest%%:*}" base "$vul" --off-ns-no-one-nt-runout-rails \
            --on-ns-runout-xx-min "${rest##*:}"
    done
    log "=== one-nt-runout-sd: $R done"
done
