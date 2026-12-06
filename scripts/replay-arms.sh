#!/bin/sh
# replay-arms.sh — one seam of the replay-conditioning comparison
# (docs/ai-bidder/logit-calibration.md §4e): range, relaxed, strict and full
# worlds at M = 64, priced double dummy.
#
#   SEED_BASE=$(date +%s) scripts/queue-ab.sh replay-arms-s1 \
#       scripts/replay-arms.sh s1 ab-results/replay-arms
#
# One fresh SEED_BASE for every seam of the experiment.  Writes
# OUT_DIR/SEAM.txt.  s3 is the proposed replacement of the registered seam,
# whose raise turned out authored (§4e, "S3 swap").
set -eu
cd "$(dirname "$0")/.."
SEAM=$1
OUT=$2
: "${SEED_BASE:?one fresh SEED_BASE shared by every seam}"
case $SEAM in
s1) set -- -c 600000 ;;
s2) set -- -c 1700000 --seam '1NT X' ;;
s3) set -- -c 1200000 --seam '1♦ 1♠ - 2♠' --seam '1♣ 1♠ - 2♠' ;;
*)
    echo "unknown seam $SEAM (s1, s2 or s3)" >&2
    exit 2
    ;;
esac
mkdir -p "$OUT"
cargo build --release --example probe-seam-lookahead
target/release/examples/probe-seam-lookahead "$@" -s "$SEED_BASE" >"$OUT/$SEAM.txt"
