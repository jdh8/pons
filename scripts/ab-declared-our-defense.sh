#!/bin/sh
# ab-declared-our-defense.sh — should the declared EPBot book be told what
# *we* overcall its `1NT` with?  `common::european_minors_opponents` copied
# the arm's `decision.their` into it, and bba-gen arms that as Landy `2♣` +
# Multi `2♦` on every run (EPBot's defense to OUR `1NT`), so EPBot's calls
# after our natural `(1NT) 2♣` / `(1NT) 2♦` were read as answers to a Landy
# and a Multi.  The working tree derives the two fields from our own
# `notrump_defense` instead: both off under the shipped natural defense.
#
# A harness change with no knob, so the arms differ by BINARY, on paired
# deals, both floors, the house four cells, plain DD + perfect defense:
#
#   base-<floor>   $R/bin/bba-gen-base, built at 0e1eb065: reads Landy/Multi
#   truth-<floor>  this checkout: reads the natural overcall
#
# Preparation (done 2026-12-16): copy 0e1eb065's release bba-gen (from the
# anchor worktree `~/ab/pons-anchor-b8a0adab`) to $R/bin/bba-gen-base and its
# sha to $R/bin/base.sha.
#
#   BOARDS=204800 scripts/queue-ab.sh declared-our-defense \
#       scripts/ab-declared-our-defense.sh ab-results/declared-our-defense
#
# PRE-REGISTERED: a soundness correction of the harness, not a treatment.  It
# ships on plain non-inferiority (lower bound above −0.002 IMPs/board) in all
# four cells on both floors; PD is reported beside it.  A loss gets its worst
# divergent boards traced before any conclusion (the truthful reading leans
# on our continuations over a natural overcall, which may be thin).  Shipping
# it is an anchor series break (docs/bba-gap-campaign.md, "Rules the series
# taught"); the contaminated `2026-12-16-91533ec3` anchor is this change on
# the series seed (american: −0.0004 / −0.0005 plain, 57 / 44 boards).
#
# MEASURED 2026-12-16 at da7840e6 (0e1eb065 plus the stashed harness change;
# control b8a0adab = 0e1eb065; pueue 3 `declared-our-defense`,
# SEED_BASE=1797423604020483602, 204800 bd/arm/vul).  IMPs/board +- 95%:
#   truth - base, american   fired  plain DD          PD
#   none                     50     +0.0002 +-0.0004  -0.0001 +-0.0004
#   ns                       42     -0.0001 +-0.0004  -0.0003 +-0.0005
#   ew                       46     +0.0002 +-0.0004  -0.0003 +-0.0005
#   both                     40     +0.0002 +-0.0004  -0.0002 +-0.0005
#   truth - base, american-instinct
#   none / ns / ew / both    1      -0.0000 / -0.0001 / -0.0000 / -0.0001
#                                   (+-0.0001; PD the same to 0.0001)
# Non-inferior 16/16: the pre-registered rule is met on both floors.
# `american()` moves 178 boards, all `(1NT) 2♣` (90) or `(1NT) 2♦` (88), for
# +101 plain / -184 PD IMPs; the ladder arm moves one deal (index 180791,
# `(1NT) 2♣ (3♣) - (3♦) - - 4♥`, -8 to -12 IMPs a cell).  Shipped
# 2026-12-16 on jdh8's word, as series break 11 of
# docs/bba-gap-campaign.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir → a new seed).
set -eu
R=${1:?usage: ab-declared-our-defense.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)
BIN=$PWD/$R/bin
[ -x "$BIN/bba-gen-base" ] || { echo "ab-declared-our-defense: $BIN/bba-gen-base missing" >&2; exit 1; }

log "=== declared-our-defense A/B start, sha=$SHA, control=$(cat "$BIN/base.sha"), SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    for floor in american american-instinct; do
        (BBA_GEN=$BIN/bba-gen-base; export BBA_GEN; arm "base-$floor" "$vul" --our-floor "$floor") || exit 1
        (unset BBA_GEN; arm "truth-$floor" "$vul" --our-floor "$floor") || exit 1
        diffpair "truth-$floor" "base-$floor" "$vul"
    done
done
log "=== declared-our-defense A/B done"
