#!/bin/sh
# ab-ben-one-nt-runout-rails.sh — the BEN tie-break of the doubled-1NT runout
# rail (`decision.instinct.one_nt_runout_rails`, default off): `american()`
# with the rail against without, vs BEN Tier F, four cells, plain DD +
# perfect defense, and the single-dummy pair.
#
#   base    american() as shipped (the net answers `1NT (X) ?`)
#   rails   --ns-one-nt-runout-rails (the ladder answers; XX from 7 HCP)
#
#   BOARDS=51200 scripts/queue-ab.sh ben-one-nt-runout-rails \
#       scripts/ab-ben-one-nt-runout-rails.sh ab-results/ben-one-nt-runout-rails
#
# Unlike the older BEN runners this one starts its own fleet (SERVERS,
# default 16, Tier F) and stops it on exit, so it can sit in the queue.  It
# refuses to start beside a fleet it did not launch.  JOBS is the server
# count, so BOARDS alone sets the sample.
#
# Why (jdh8, 2026-12-09: "tie-break against BEN").  Against BBA the rail is
# a plain-DD win 4/4 and a plain-SD win 4/4 with a PD loss 4/4 and an SD-PD
# loss where they are vulnerable (pueue 17 and 26,
# docs/floor-rail-campaign.md).  A PD loss against BBA is not a veto, and the
# guard against learning one engine's non-doubles is the second opponent
# (docs/measurement.md, "Which end is the verdict"): BEN's real doubles and
# its own defense to `1NT (X) XX` are in its plain column.
#
# Sizing.  `--filter-1nt --wide-1nt`, as against BBA (density about 0.25, so
# delta per measured board is about 0.008).  The rail fired on 0.20% of
# measured boards there: 51,200 per cell is about 105 contract-divergent
# boards and a 95% interval near +-0.003 IMPs/board against a BBA plain
# estimate of +0.003 to +0.005.  Enough to see a loss or clear the margin,
# thin for a win in every cell.  About 15 hours on zoo.  Cells run they-
# vulnerable first (ew, both: the two SD-PD losses), so a run stopped early
# has read the cells that matter.
#
# PRE-REGISTERED 2026-12-09, before any number exists.  rails - base per
# cell, IMPs/board, delta = 0.002 scaled by the measured density:
#   1. Plain DD win or non-inferior in every cell, and the per-deal pooled
#      plain mean above zero (its 95% interval excluding zero) -> the tie
#      breaks FOR the rail: propose the flip at 7 to jdh8 (it owes
#      `scripts/smoke-identity.sh … default`).  PD and the SD pair are recorded
#      beside it, never a veto against BEN.
#   2. A plain LOSS in any cell (upper bound below 0) -> the tie breaks
#      AGAINST: the rail stays off; trace the worst boards by first
#      divergent call (XX / escape / pass) before closing it.
#   3. Anything else (a cell inconclusive, or the pooled interval reaching
#      zero) -> no tie-break; recorded as inconclusive, the rail stays off,
#      and the pre-declared extension is the same run again on a fresh seed
#      (a new results dir), pooled per deal with this one.
# Read first: fired per cell, and that every divergent board parts at a
# railed node (after our 1NT opening or overcall, their double).  Break down
# by first divergent call and XX by responder HCP, as in pueue 17, and count
# how often BEN sits for our XX against how often BBA did.  No isolation
# gate: the rail also fires after our 1NT overcall, on boards they open.
#
# MEASURED 2026-12-10 at 1d5b9b46 (pueue 38, SEED_BASE=1796794721006169951,
# 51200 bd/arm/vul, density 0.2530): branch 1, the tie breaks FOR the rail.
# Plain DD WIN 4/4; PD win none, non-inferior ns / ew / both.  The flip at 7
# is jdh8's.  rails-base, IMPs/board, 95% CI, plain / PD, fired:
#   none  +0.0075 +-0.0028 / +0.0049 +-0.0034   184
#   ns    +0.0077 +-0.0034 / +0.0038 +-0.0040   182
#   ew    +0.0055 +-0.0029 / +0.0020 +-0.0035   184
#   both  +0.0068 +-0.0037 / +0.0021 +-0.0043   186
#   pooled per deal (212 deals fired)  +0.0069 +-0.0030 / +0.0032 +-0.0035
# Single dummy (blind lead, 16 worlds), plain SD / SD-PD, auction-divergent:
#   none  +0.0065 +-0.0029 / +0.0046 +-0.0034   300
#   ns    +0.0067 +-0.0035 / +0.0038 +-0.0040   298
#   ew    +0.0055 +-0.0030 / +0.0031 +-0.0035   305
#   both  +0.0064 +-0.0036 / +0.0025 +-0.0043   306
# All 736 divergent boards part at a railed node, none after our overcall.
# By first divergent call, pooled, boards / plain per board / PD per board:
#   responder escape    546  +2.05  +1.22
#   opener balancing    135  +2.61  -1.95   (117 the SOS redouble)
#   responder XX         51  -0.71  +4.92   (7 HCP 34 +0.26 +5.15, 8 HCP 9
#                                            +3.33 +8.89, 9 HCP 8 -9.38 -0.50)
#   opener over 2S        4  -7.75  -0.50
# BEN sat for `1NT (X) XX` on 0 of 51; BBA passed it out on 989 of 1967
# (pueue 17).  The PD loss against BBA was BBA sitting; here the redouble is
# rare (7% of divergent boards against 29%) and a plain wash, and the win is
# the escapes.
#
# FLIPPED 2026-12-10 (jdh8): the rail is on by default.  The arms below are
# spelled out so a rerun still measures it: base = --ns-no-one-nt-runout-rails.
#
# Resumable while the fleet manifest is unchanged; SEED_BASE persists in
# $R/ben-one-nt-runout-rails.seed.  Iron rule: do NOT rebuild binaries or
# restart the BEN fleet while this runs.
R=${1:?usage: ab-ben-one-nt-runout-rails.sh RESULTS_DIR}
SERVERS=${SERVERS:-16}
here=$(dirname "$0")
if curl -s -m 5 "http://localhost:8085/bid?hand=AK97543.K.T3.AK7&seat=N&dealer=N&vul=&ctx=" | grep -q '"bid"'; then
    echo "a BEN fleet is already serving on 8085; stop it or run the arms by hand" >&2
    exit 1
fi
trap '"$here/ben-servers.sh" stop' EXIT
"$here/ben-servers.sh" start "$SERVERS" f || exit 1
GENERATOR=ben-gen
JOBS=$SERVERS
VULS=${VULS:-ew both none ns}
BUILD_EXTRA='--example ab-dump-sd'
. "$here/ab-lib.sh"
NOTE=$(ben_note)
SEED_BASE=$(seed_for ben-one-nt-runout-rails)

log "=== ben-one-nt-runout-rails start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS, $NOTE"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" -t f --note "$NOTE" --our-floor american --filter-1nt --wide-1nt --ns-no-one-nt-runout-rails
    arm rails "$vul" -t f --note "$NOTE" --our-floor american --filter-1nt --wide-1nt
    DENSITY=$(density_of "$R/base-$vul")
    diffpair rails base "$vul"
    sddiff rails base "$vul" --off-ns-no-one-nt-runout-rails --on-ns-runout-xx-min 7
done
log "=== ben-one-nt-runout-rails done"
