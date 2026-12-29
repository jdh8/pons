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

# smoke SLUG SUBJECT — the identity run of the commit on this branch whose
# subject starts with SUBJECT, against its parent, both arms.  The commit
# is queued as it is (AB_REV), not the checkout: defaults flipped since
# would read MOVED against an old control.  Resolved now, by subject, so
# a signing rebase in between does not stale it.
smoke() {
    # Nobody watches the launch: a subject that no longer resolves skips
    # this smoke and must not stop the tasks queued after it.
    rev=$(git rev-parse --verify --quiet "HEAD^{/^$2}") || {
        echo "smoke $1: no commit with subject '$2', skipped" >&2
        return 0
    }
    $dry env AB_REV="$rev" scripts/queue-ab.sh "$1" scripts/smoke-identity.sh \
        "$(git rev-parse "$rev~1")" "ab-results/$1" 400000
}

# q BOARDS SLUG RUNNER [ENV=VAL...] — one A/B into ab-results/SLUG
q() {
    boards=$1 slug=$2 runner=$3
    shift 3
    $dry env BOARDS="$boards" "$@" scripts/queue-ab.sh "$slug" "scripts/$runner" "ab-results/$slug"
}

q 64 ben-flip-gate-preflight ab-ben-flip-gate.sh VULS=none
smoke smoke-away-knobs 'instinct: author the five-level raise and the two-level reopening'
smoke smoke-week-knobs 'instinct: author two opt-in ladder gates off the anchor 4f8f485a'
# The twenty-second anchor, at the checkout as it stands (about 45 minutes).
$dry scripts/queue-ab.sh anchor-away scripts/anchor.sh
q 1638400 overcall-raise-to-five ab-overcall-raise-to-five.sh
q 1638400 opener-reopening-double-two ab-opener-reopening-double-two.sh
# Authored 2026-12-30 (docs/away-queue-2027-01.md, "Added 2026-12-30").
q 1638400 balancing-over-notrump-rebid ab-balancing-over-notrump-rebid.sh
q 1638400 free-notrump-double ab-free-notrump-double.sh
q 1638400 reading-knobs-ladder ab-reading-knobs-ladder.sh
q 1638400 accountant-floor-ladder ab-accountant-floor-ladder.sh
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
