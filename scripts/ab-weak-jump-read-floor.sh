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
#   s7    seven cards on 0-4 HCP jump to 2M: --ns-weak-jump-seven-card
#
# Read each against base: fired per cell, then for r5 the jumper's slice vs
# advancer's (the first divergent call: our 2-level bid vs an NS pass), and
# for s7 by HCP.  The gate is `theirs`.  Verdict per docs/measurement.md:
# plain DD is the verdict, PD the guard (against BBA a PD loss is recorded,
# not a veto); delta = 0.002 IMPs/board.  DD is blind to obstruction.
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
    arm base "$vul"
    arm r5 "$vul" --ns-weak-jump-overcall-points 4 --ns-weak-jump-overcall-read-points 5
    arm s7 "$vul" --ns-weak-jump-seven-card
    for a in r5 s7; do
        gatepair $a base "$vul" theirs \
            || log "isolation gate $a vs base ($vul) FAILED, scoring anyway"
        diffpair $a base "$vul"
    done
done
log "=== weak-jump-read-floor A/B done"
