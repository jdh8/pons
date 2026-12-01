#!/bin/sh
# floor-lanes.sh — the net floor's paired worth and its lane ranking, from one
# anchor snapshot (docs/ml-opt-out.md §4).
#
#   scripts/floor-lanes.sh SNAP BOARDS
#   scripts/queue-ab.sh floor-lanes scripts/floor-lanes.sh \
#       ab-results/anchor/2026-11-29-bc64fc7a 204800
#
# SNAP holds the anchor's four arms (american-$vul = the net floor, $vul = the
# ladder); BOARDS is boards per arm per vul.  Writes, per vul, the direct A/B
# net − ladder (diff.floor.$vul.{plain,pd}.txt) and one record per divergent
# board (diff.floor.$vul.jsonl), then lanes.floor.txt: those boards bucketed
# by the first divergent call.  ON is the net, so the lanes at the bottom of
# each table are where the net beats the ladder: the campaign's worklist.
set -eu
cd "$(dirname "$0")/.."
SNAP=$1
BOARDS=$2
VULS=${VULS:-none both}

cargo build --release --features serde --example ab-dump-diff

jsonl=
for vul in $VULS; do
    target/release/examples/ab-dump-diff "$SNAP/american-$vul" "$SNAP/$vul" \
        --score both \
        --out-plain "$SNAP/diff.floor.$vul.plain.txt" \
        --out-pd "$SNAP/diff.floor.$vul.pd.txt" \
        --jsonl "$SNAP/diff.floor.$vul.jsonl"
    jsonl="$jsonl $SNAP/diff.floor.$vul.jsonl"
done
# shellcheck disable=SC2086  # $jsonl is a list of paths without spaces
python3 scripts/floor-divergence.py $jsonl --boards "$BOARDS" --show 40 \
    >"$SNAP/lanes.floor.txt"
