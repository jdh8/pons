#!/bin/sh
# ab-play-make.sh — the Monte-Carlo declarer playing to make the contract
# (`DeclarerObjective::Make(6 + level)`) against the same player on mean
# tricks (the default), in the play arena: a duplicate card-play match on
# `american()` self-play contracts, paired IMPs, plain scoring.
#
#   COUNT=8192 scripts/queue-ab.sh play-make \
#       scripts/ab-play-make.sh ab-results/play-make
#
#   X … --x monte-carlo-make   (declares at table 1, defends at table 2)
#   Y … --y monte-carlo        (the reverse)
#
# Both engines defend alike and sampling is keyed on (seed, board, role), so
# a board swings only where the two declarers part.  One seed for both cells
# (the same deals, bid and scored at none and at both).
#
# Why.  Run `play-all-four-make` (read 2026-12-26, docs/play-engine-plan.md,
# phase 0 progress): the make objective lifted `all mk%` by 3.6 / 1.6 / 3.2 /
# 2.6 points at levels 3 to 6 and left levels 1 and 2 flat, on a calibration
# that counts contracts made and not IMPs.  It gives overtricks up for
# safety, so its worth is an IMP question.  jdh8 (2026-12-26) asked for the
# arena A/B before `Make` is proposed as the Monte-Carlo declarer's default
# (rung R1 of the plan, declarer's half).
#
# PRE-REGISTERED (2026-12-26, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  The verdict is X − Y in
# IMPs/board with its 95% interval, per cell.
#   - Lower bound above 0 at none and at both -> `Make` is proposed to jdh8
#     as the Monte-Carlo declarer's default.
#   - Upper bound below 0 in either cell -> stays opt-in, R1's declarer half
#     is recorded as a loss at IMPs.
#   - Otherwise inconclusive: stays opt-in; say what COUNT would resolve it.
# Read first: X's and Y's `defence` and `lead` regret rows agree to noise
# (they are one defender), and table 2 of every board is the mean-tricks
# declarer in both engines' reports.  Break down by contract level (1-2 /
# 3 / 4 / 5 / 6-7) and by strain class (NT / major / minor) from the `play`
# lines: boards where the declarers' tricks differ, made-vs-down flips each
# way, and IMPs.
#
# MEASURED (pueue 49, read 2026-12-27; seed 1798266373, 8,111 contracts of
# 8,192 boards, 16 worlds).  X − Y, IMPs/board, 95%:
#   none  +0.034 ± 0.043      both  +0.016 ± 0.052
# INCONCLUSIVE in both cells (third branch): `Make` stays opt-in.  Read-first
# checks hold (lead regret 0.250 both engines; defence 0.414 / 0.426 at none,
# 0.426 / 0.436 at both).  By level, none / both: 1-2 −0.046 ± 0.061 /
# −0.064 ± 0.071; 3 +0.055 ± 0.082 / +0.071 ± 0.100; 4 +0.075 ± 0.083 /
# +0.026 ± 0.104; 5 +0.037 ± 0.136 / +0.000 ± 0.175; 6-7 +0.099 ± 0.302 /
# +0.118 ± 0.368.  By strain: NT +0.096 ± 0.116 / +0.098 ± 0.137; major
# +0.015 ± 0.055 / −0.011 ± 0.066; minor +0.013 ± 0.063 / −0.008 ± 0.073.
# Levels 3 and up pooled (a post-hoc slice): +0.065 ± 0.055 / +0.052 ± 0.068.
# At the observed means about 13,000 boards would resolve none and about
# 86,000 both.  Full read: docs/play-engine-plan.md, phase 0 progress.
#
# Resumable per cell; the seed persists in $R/seed (a NEW dir -> a new seed).
set -eu
R=${1:?usage: ab-play-make.sh RESULTS_DIR}
COUNT=${COUNT:-8192}
WORLDS=${WORLDS:-16}
VULS=${VULS:-none both}
cd "$(dirname "$0")/.."
mkdir -p "$R"
[ -s "$R/seed" ] || date +%s > "$R/seed"
SEED=$(cat "$R/seed")
echo "=== play-make start, sha=$(git rev-parse --short HEAD), seed=$SEED, count=$COUNT, worlds=$WORLDS, vuls=$VULS"
cargo build --release --features serde --example play-arena
for vul in $VULS; do
    out=$R/$vul.txt
    if [ -s "$out" ] && grep -q '^X − Y' "$out"; then
        echo "$vul: done, skipped"
        continue
    fi
    target/release/examples/play-arena --x monte-carlo-make --y monte-carlo \
        --count "$COUNT" --seed "$SEED" --worlds "$WORLDS" -v "$vul" > "$out.tmp"
    mv "$out.tmp" "$out"
    grep -A1 '^=== play arena' "$out"; grep '^X − Y' "$out"
done
echo "=== play-make done"
