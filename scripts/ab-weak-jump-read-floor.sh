#!/bin/sh
# ab-weak-jump-read-floor.sh — two follow-ups to the weak-jump floor-4 wash
# (`scripts/ab-weak-jump-floor4.sh`, pueue 68), vs BBA, four cells, plain DD
# + perfect defense from one solve.  Arms are sequential and share one
# persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh weak-jump-read-floor \
#       scripts/ab-weak-jump-read-floor.sh ab-results/weak-jump-read-floor
#
# Why.  Floor 4 washed: its new six-card jumps on 0-4 HCP won +388 to +653
# plain a cell, and advancer, reading the lower floor, passed where it had
# raised (-172 to -625).  At six cards the jump's own gain does not fall
# with HCP (+1.06 / +1.53 / +0.48 IMPs a board at 2 / 3 / 4 HCP), while the
# anchor's seven-card 0-4 HCP rows cost three times the six-card rows a row
# (lead 6: 123 rows, -521 / -405).
#
#   base  the default (floor 5, read 5, no seven-card single jump)
#   r5    floor 4, read as 5: --ns-weak-jump-overcall-points 4
#         --ns-weak-jump-overcall-read-points 5
#   s7    seven cards on 0-4 HCP jump to 2M (before the flip,
#         --ns-weak-jump-seven-card)
#
# Read each against base: fired per cell, then for r5 the jumper's slice vs
# advancer's (the first divergent call: our 2-level bid vs an NS pass), and
# for s7 by HCP.  The gate is `theirs`.  Verdict per docs/measurement.md:
# plain DD is the verdict, PD the guard (against BBA a PD loss is recorded,
# not a veto); delta = 0.002 IMPs/board.  DD is blind to obstruction.
#
# MEASURED 2026-12-01 (pueue 75, worktree at 7938f724; seed
# 1796108103210490710; 819,200 bd/cell; gate PASSED 8/8).  IMPs/board
# none / ns / ew / both, vs base:
#
#   r5 plain  +0.0003 / +0.0002 / +0.0007 / +0.0005  (CI +-0.0003..0.0004)
#      PD     +0.0000 / -0.0002 / +0.0004 / +0.0001  all non-inferior
#      fired  0.05% in every cell
#   s7 plain  -0.0010 / -0.0005 / -0.0008 / -0.0003  (CI +-0.0005..0.0006)
#      PD     -0.0001 / +0.0006 / +0.0002 / +0.0008
#      fired  0.14%..0.16%
#
# r5: a plain win (ew and both CI-clear, none and ns positive inside the
# CI), PD non-inferior.
# Every divergent board is the jumper's new jump (our 2M vs base's pass):
# reading 5 removed floor 4's advancer slice entirely.
#
# s7: a plain loss (none and ew CI-clear).  The jumper's new seven-card 2M
# wins +346 / +370 / +456 / +496 plain (~250 bd/cell; by HCP 0/1/2/3/4,
# summed over cells: -65 / -45 / +371 / +581 / +826), but advancer,
# reading 2M as 6-7 cards on 0+ HCP, stops competing where base raised
# (the rest: first divergence an NS call after an unchanged six-card jump, ~950
# bd/cell): -1125 / -746 / -1076 / -749.  Same mechanism as floor 4.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-weak-jump-read-floor.sh RESULTS_DIR}
SHOW=${SHOW:-50}
BUILD_EXTRA='--example probe-divergence'
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== weak-jump-read-floor A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    # The defaults before b4756521 and the seven-card flip.
    arm base "$vul" --ns-weak-jump-overcall-points 5 --ns-weak-jump-overcall-read-points 5 --no-ns-weak-jump-seven-card
    arm r5 "$vul" --ns-weak-jump-overcall-points 4 --ns-weak-jump-overcall-read-points 5 --no-ns-weak-jump-seven-card
    arm s7 "$vul" --ns-weak-jump-overcall-points 5 --ns-weak-jump-overcall-read-points 5
    for a in r5 s7; do
        gatepair $a base "$vul" theirs \
            || log "isolation gate $a vs base ($vul) FAILED, scoring anyway"
        diffpair $a base "$vul"
    done
done
log "=== weak-jump-read-floor A/B done"
