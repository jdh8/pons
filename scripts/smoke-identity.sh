#!/bin/sh
# smoke-identity.sh — are the default system and the ladder arm byte-identical
# across a change?
#
#   scripts/queue-ab.sh SLUG scripts/smoke-identity.sh CONTROL_REV OUT_DIR [COUNT [ARMS]]
#
# Dumps `smoke-default` (seed 1) for each arm in ARMS (default: both),
# `default` = `american()` (the shipped system) and `instinct` =
# `american_instinct()` (the ladder arm, the default after the ML flip,
# docs/ml-opt-out.md §6), at the checkout it runs in, then at CONTROL_REV, and
# compares.  Prints `IDENTICAL` or `MOVED` per arm; exits 0 only if every arm
# in ARMS is identical.
#
# - A KR2/KR3 change (refactor, performance) runs both arms: that is the
#   non-inferiority proof of docs/measurement.md.  An arm that MOVED owes its
#   own plain-DD non-inferiority A/B.
# - A ladder rule that is meant to move the ladder arm passes ARMS `default`: the
#   guard is that `american()` did not move.
#
# The `instinct` arm needs a CONTROL_REV with `smoke-default --arm`; an older
# one is rejected before anything is built.  It checks out CONTROL_REV in
# place, so run it only in a queue worktree.
set -eu
cd "$(dirname "$0")/.."
CONTROL=$1
OUT=$2
COUNT=${3:-400000}
ARMS=${4:-default instinct}
CANDIDATE=$(git rev-parse --verify HEAD)
CONTROL_SHA=$(git rev-parse --verify "$CONTROL^{commit}")
if [ "$CANDIDATE" = "$CONTROL_SHA" ]; then
    echo "candidate and control are both $CANDIDATE: nothing to compare" >&2
    exit 2
fi
case " $ARMS " in *" instinct "*)
    if ! git show "$CONTROL_SHA:examples/smoke-default/main.rs" | grep -q 'enum Arm'; then
        echo "control $CONTROL predates smoke-default --arm: pick a newer control or ARMS default" >&2
        exit 2
    fi
esac
trap 'git checkout --quiet --detach "$CANDIDATE"' EXIT
mkdir -p "$OUT"
dump() {
    cargo build --release --example smoke-default
    for arm in $ARMS; do
        # `default` passes no flag, so a control older than `--arm` still dumps it.
        if [ "$arm" = default ]; then flag=; else flag="--arm $arm"; fi
        # shellcheck disable=SC2086
        target/release/examples/smoke-default --count "$COUNT" --seed 1 $flag >"$OUT/$1.$arm.txt"
    done
}
dump candidate
git checkout --quiet --detach "$CONTROL_SHA"
dump control
status=0
for arm in $ARMS; do
    if cmp -s "$OUT/control.$arm.txt" "$OUT/candidate.$arm.txt"; then
        echo "IDENTICAL $arm: $COUNT boards, seed 1, control $CONTROL"
    else
        echo "MOVED $arm: $(diff "$OUT/control.$arm.txt" "$OUT/candidate.$arm.txt" | grep -c '^>') lines, control $CONTROL"
        status=1
    fi
done
exit $status
