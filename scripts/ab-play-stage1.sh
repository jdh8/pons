#!/bin/sh
# ab-play-stage1.sh — stage 1 of the card-play tournament
# (docs/play-engine-plan.md, phase 1): a round robin of the five entrants in
# the play arena, duplicate card play on `american()` self-play contracts,
# paired IMPs, plain scoring, nobody vulnerable.
#
#   scripts/queue-ab.sh play-stage1 scripts/ab-play-stage1.sh ab-results/play-stage1
#
#   mc       monte-carlo                    pons PIMC, WORLDS per decision
#   rulebot  scripts/play-shims/rulebot.sh  bridge-rulebot 10f5b6bd
#   bga      scripts/play-shims/bga.py      bgadll-cpp c1a1c2cf, WORLDS playouts
#   epbot    scripts/play-shims/epbot.py    EPBot, its defaults
#   ben      scripts/play-shims/ben.py      BEN v0.8.8.4, stock BEN-21GF.conf
#
# Ten pairings on one fresh seed, so every pairing plays the same boards.
# In `A-B.txt`, A is X (declares at table 1) and B is Y.  The six pairings
# without BEN run first (an estimated two to three hours), then the four with
# BEN through one server this runner starts and stops (about 75 s a board,
# so about 5 hours a pairing): BEN's card play is clock-limited, and with
# one pueue slot the box is otherwise idle.  The outside engines live in
# ~/play-engines (setup in each shim's header) and BEN in ~/ben.
#
# PRE-REGISTERED (the plan's decision rule, 2026-12-25; nothing is read
# before the run).  Each pairing's verdict is X − Y in IMPs/board with its
# 95% interval (about ±0.47 at 256 boards).
#   - Rank the entrants by round-robin IMPs; the top three go to stage 2
#     (1,024 boards).  Two engines tie when the interval of their own
#     pairing contains 0; a tie goes to the easier engine to seat: mc,
#     rulebot, bga, epbot, ben.
#   - rulebot or bga beating mc with its lower bound above 0 -> read the
#     regret table to name the mechanism, then port it (jdh8, decision 3).
#     Neither -> "make": phase 2.
#   - The stronger of epbot and ben is the north star; epbot within reach
#     of ben is the everyday anchor.
# Read first: every file ends in a summary (an illegal card or a dead shim
# aborts its pairing and leaves none), each engine's `lead` regret row is
# the same in all its pairings as X and as Y (the lead is blind to the
# opponent), and bga's lead row is mc's (it declines the opening lead).
# Not in this run: the calibration readout (one engine in all four seats
# against Pavlicek), which the arena cannot do yet.
#
# A failed pairing is skipped and the run exits 1 at the end.  Resumable
# per pairing; the seed persists in $R/seed (a NEW dir -> a new
# seed).  ARENA= overrides the binary (a dev build for a dry run).
set -eu
R=${1:?usage: ab-play-stage1.sh RESULTS_DIR}
COUNT=${COUNT:-256}
WORLDS=${WORLDS:-16}
ENTRANTS=${ENTRANTS:-mc rulebot bga epbot ben}
BEN_PORT=${BEN_PORT:-8137}
cd "$(dirname "$0")/.."
mkdir -p "$R"
[ -s "$R/seed" ] || date +%s > "$R/seed"
SEED=$(cat "$R/seed")
echo "=== play-stage1 start, sha=$(git rev-parse --short HEAD), seed=$SEED, count=$COUNT, worlds=$WORLDS, entrants=$ENTRANTS"
if [ -z "${ARENA:-}" ]; then
    cargo build --release --features serde --example play-arena
    ARENA=target/release/examples/play-arena
fi
# The two PIMC entrants run at one world count; a queued worktree has no
# vendored EPBot, so take the main checkout's (queue-ab.sh exports BBA_LIB).
export BGA_PLAYOUTS="$WORLDS" BEN_URL="http://localhost:$BEN_PORT"
[ -z "${BBA_LIB:-}" ] || export EPBOT_LIB="$BBA_LIB"

engine() {
    case $1 in
    mc) echo monte-carlo ;;
    rulebot) echo scripts/play-shims/rulebot.sh ;;
    bga | epbot | ben) echo "scripts/play-shims/$1.py" ;;
    *) echo "unknown entrant $1" >&2; exit 2 ;;
    esac
}

server=
stop_server() { [ -z "$server" ] || kill "$server" 2>/dev/null || true; }
trap stop_server EXIT
trap 'exit 130' INT TERM
# Start one BEN server unless one already answers; stop only our own.
ben_up() {
    curl -s -o /dev/null -m 5 "$BEN_URL/" && return 0
    [ -z "$server" ] || { echo "the BEN server died; see $R/ben-server.log" >&2; exit 1; }
    scripts/play-shims/ben-serve.sh "$BEN_PORT" >> "$R/ben-server.log" 2>&1 &
    server=$!
    for _ in $(seq 120); do
        sleep 5
        curl -s -o /dev/null -m 5 "$BEN_URL/" && return 0
        kill -0 "$server" 2>/dev/null || break
    done
    echo "the BEN server did not come up; see $R/ben-server.log" >&2
    exit 1
}

# Pairings without BEN first, then BEN's.
failed=0
for with_ben in no yes; do
    set -- $ENTRANTS
    while [ $# -gt 1 ]; do
        x=$1
        shift
        for y in "$@"; do
            case "$x $y" in *ben*) has=yes ;; *) has=no ;; esac
            [ "$has" = "$with_ben" ] || continue
            out=$R/$x-$y.txt
            if [ -s "$out" ] && grep -q '^X − Y' "$out"; then
                echo "$x-$y: done, skipped"
                continue
            fi
            [ "$has" = no ] || ben_up
            # A pairing that aborts (an illegal card, a dead shim) must
            # not take the rest of an unattended run with it.
            if ! "$ARENA" --x "$(engine "$x")" --y "$(engine "$y")" \
                --count "$COUNT" --seed "$SEED" --worlds "$WORLDS" > "$out.tmp"; then
                echo "$x-$y: FAILED"
                failed=1
                continue
            fi
            mv "$out.tmp" "$out"
            echo "$x-$y: $(grep '^X − Y' "$out")"
        done
    done
done
echo "=== play-stage1 done"
exit "$failed"
