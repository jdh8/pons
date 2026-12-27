#!/bin/sh
# away-queue-2027-01.sh — queue the unattended week of 2027-01-01..08
# (docs/away-queue-2027-01.md).  Run it once, on 2026-12-30 or 31, from the
# main checkout, after the queue ahead has been harvested and main is signed
# and pushed.  It only queues: every task is frozen by scripts/queue-ab.sh
# as the checkout stands and runs on pueue, one at a time, in this order.
# Nothing here needs a decision, a signature or a push while it runs.
#
#   scripts/away-queue-2027-01.sh            queue everything
#   scripts/away-queue-2027-01.sh -n         print the commands, queue nothing
#
# Scheduled 2026-12-27 as an `at` job for 2026-12-31 20:00 (job 2: `atq`; `atrm 2`
# cancels it), logging to ab-results/away-queue-launch.log.  It freezes the
# checkout as it stands at that minute.
#
# Order: the BEN preflight first (minutes; look at it before leaving), the
# short BBA runs next, the BEN pair last, so a hang costs the least.  To add
# a lane authored after 2026-12-26, add its `q` line above the flip gate.
set -eu
cd "$(dirname "$0")/.."
dry=
[ "${1:-}" = -n ] && dry=echo

# The commit before the two knobs of this queue, for the smoke identity
# (resolved now, so a signing rebase in between does not stale it).
BASE=${BASE:-$(git rev-parse "$(git rev-parse ':/^instinct: author the five-level raise and the two-level reopening')~1")}

# q BOARDS SLUG RUNNER [ENV=VAL...] — one A/B into ab-results/SLUG
q() {
    boards=$1 slug=$2 runner=$3
    shift 3
    $dry env BOARDS="$boards" "$@" scripts/queue-ab.sh "$slug" "scripts/$runner" "ab-results/$slug"
}

q 64 ben-flip-gate-preflight ab-ben-flip-gate.sh VULS=none
$dry scripts/queue-ab.sh smoke-away-knobs scripts/smoke-identity.sh "$BASE" \
    ab-results/smoke-away-knobs 400000
q 1638400 overcall-raise-to-five ab-overcall-raise-to-five.sh
q 1638400 opener-reopening-double-two ab-opener-reopening-double-two.sh
q 1638400 flip-gate ab-flip-gate.sh
# The card-play tournament's stage 1 (docs/play-engine-plan.md, phase 1):
# about a day, four of its ten pairings through one BEN server of its own.
# The six pairings without BEN ran early (2026-12-28, pueue label
# `play-stage1-early`) in ~/ab/pons-play-stage1: resume there, so BEN's four
# play the same seed and the same frozen book, and the runner skips the six.
# Without that worktree (a harvest removed it), freeze a new one.
if [ -d "$HOME/ab/pons-play-stage1" ]; then
    $dry env BBA_LIB="$PWD/vendor/bba/Native-libraries/linux/x64/libEPBot.so" \
        pueue add --label play-stage1 --working-directory "$HOME/ab/pons-play-stage1" -- \
        "scripts/idle-run.sh scripts/ab-play-stage1.sh ab-results/play-stage1 >>$PWD/ab-results/play-stage1.log 2>&1"
else
    $dry scripts/queue-ab.sh play-stage1 scripts/ab-play-stage1.sh ab-results/play-stage1
fi
q 204800 ben-flip-gate ab-ben-flip-gate.sh
[ -n "$dry" ] || pueue status
