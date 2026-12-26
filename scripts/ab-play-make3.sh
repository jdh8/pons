#!/bin/sh
# ab-play-make3.sh — the Monte-Carlo declarer playing to make the contract
# from the three level up and for mean tricks below (`monte-carlo-make3`),
# against the same player on mean tricks at every level (the default), in
# the play arena: a duplicate card-play match on `american()` self-play
# contracts, paired IMPs, plain scoring.
#
#   COUNT=16384 scripts/queue-ab.sh play-make3 \
#       scripts/ab-play-make3.sh ab-results/play-make3
#
#   X … --x monte-carlo-make3  (declares at table 1, defends at table 2)
#   Y … --y monte-carlo        (the reverse)
#
# Both engines defend alike and sampling is keyed on (seed, board, role), so
# a board swings only where the two declarers part: never below the three
# level.  One seed for both cells (the same deals, bid and scored at none
# and at both), a fresh one, not `play-make`'s.
#
# Why.  Run `play-make` (read 2026-12-27, scripts/ab-play-make.sh,
# docs/play-engine-plan.md, phase 0 progress) read the make objective at
# every level as inconclusive, +0.034 ± 0.043 at none and +0.016 ± 0.052 at
# both.  By level it lost at 1-2 (−0.046 ± 0.061 / −0.064 ± 0.071) and
# gained from 3 up (+0.065 ± 0.055 / +0.052 ± 0.068 a level-3+ contract).
# That slice was chosen after the data, so it is a hypothesis; this run is
# its test on a new seed.  jdh8 took the follow-up 2026-12-27.
#
# Prediction: about +0.047 at none and +0.036 at both IMPs/board (the
# slice's gain over all contracts, 72% and 69% of them at level 3 or
# higher), probably less (a post-hoc slice regresses).  At COUNT=16384 the
# half-width should be near 0.028 / 0.033.
#
# PRE-REGISTERED (2026-12-27, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  The verdict is X − Y in
# IMPs/board with its 95% interval, per cell.
#   - Lower bound above 0 at none and at both -> the level-gated objective
#     is proposed to jdh8 as the Monte-Carlo declarer's default.
#   - Upper bound below 0 in either cell -> stays an arena engine only,
#     recorded as a loss at IMPs.
#   - Otherwise inconclusive: stays an arena engine only; say what COUNT
#     would resolve it, and do not slice again for a third run.
# Read first: every contract below the three level has equal tricks at the
# two tables (the gate), X's and Y's `lead` regret rows agree, and table 2
# of every board is the mean-tricks declarer.  Break down by contract level
# (3 / 4 / 5 / 6-7) and by strain class (NT / major / minor) from the `play`
# lines: boards where the declarers' tricks differ, made-vs-down flips each
# way, and IMPs.
#
# Resumable per cell; the seed persists in $R/seed (a NEW dir -> a new seed).
set -eu
R=${1:?usage: ab-play-make3.sh RESULTS_DIR}
COUNT=${COUNT:-16384}
WORLDS=${WORLDS:-16}
VULS=${VULS:-none both}
cd "$(dirname "$0")/.."
mkdir -p "$R"
[ -s "$R/seed" ] || date +%s > "$R/seed"
SEED=$(cat "$R/seed")
echo "=== play-make3 start, sha=$(git rev-parse --short HEAD), seed=$SEED, count=$COUNT, worlds=$WORLDS, vuls=$VULS"
cargo build --release --features serde --example play-arena
for vul in $VULS; do
    out=$R/$vul.txt
    if [ -s "$out" ] && grep -q '^X − Y' "$out"; then
        echo "$vul: done, skipped"
        continue
    fi
    target/release/examples/play-arena --x monte-carlo-make3 --y monte-carlo \
        --count "$COUNT" --seed "$SEED" --worlds "$WORLDS" -v "$vul" > "$out.tmp"
    mv "$out.tmp" "$out"
    grep -A1 '^=== play arena' "$out"; grep '^X − Y' "$out"
done
echo "=== play-make3 done"
