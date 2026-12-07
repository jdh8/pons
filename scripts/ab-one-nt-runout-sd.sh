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
        sddiff "${rest%%:*}" base "$vul" --on-ns-one-nt-runout-rails \
            --on-ns-runout-xx-min "${rest##*:}"
    done
    log "=== one-nt-runout-sd: $R done"
done
