#!/bin/sh
# smoke-identity.sh — is the default system byte-identical across a change?
#
#   scripts/queue-ab.sh SLUG scripts/smoke-identity.sh CONTROL_REV OUT_DIR [COUNT]
#
# Dumps `smoke-default` (the shipped `american()`, seed 1) at the checkout it
# runs in, then at CONTROL_REV, and compares.  Exit 0 and `IDENTICAL` is the
# non-inferiority proof of docs/measurement.md; exit 1 prints the moved count.
# It checks out CONTROL_REV in place, so run it only in a queue worktree.
set -eu
cd "$(dirname "$0")/.."
CONTROL=$1
OUT=$2
COUNT=${3:-400000}
mkdir -p "$OUT"
dump() {
    cargo build --release --example smoke-default
    target/release/examples/smoke-default --count "$COUNT" --seed 1 >"$OUT/$1.txt"
}
dump candidate
git checkout --quiet --detach "$CONTROL"
dump control
if cmp -s "$OUT/control.txt" "$OUT/candidate.txt"; then
    echo "IDENTICAL: $COUNT boards, seed 1, control $CONTROL"
else
    echo "MOVED: $(diff "$OUT/control.txt" "$OUT/candidate.txt" | grep -c '^>') lines, control $CONTROL"
    exit 1
fi
