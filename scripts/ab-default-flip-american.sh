#!/bin/sh
# ab-default-flip-american.sh — one `InstinctProfile` default flip on the
# SHIPPED system (`american()`, the net floor) vs BBA, as a TWO-BUILD pair,
# four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh SLUG scripts/ab-default-flip-american.sh \
#       ab-results/SLUG KNOB VALUE
#
#   base    … the checkout as queued (the control binary)
#   flip    … the same checkout with `KNOB: VALUE` in
#             `impl Default for InstinctProfile` (the candidate binary)
#
# Neither arm passes a flag.  Why two builds: pueue 34
# (`scripts/ab-three-level-double-floor-american.sh`) ran this pair with
# `--ns-three-level-double-floor 15` and fired 0 boards in every cell.
# `american()` honours that knob only when the `Agreements` value equals the
# crate default (probed 2026-12-09: `KQ32.AJ53.2.A942` over `(3♦)` passes
# only with both at `Some(15)`), so a CLI arm cannot stand in for the flip.
# The candidate here is the flip itself.
#
# Queued 2026-12-09 for the two held flips jdh8 decided that day:
#   three_level_double_floor 'Some(15)'   ladder pair pueue 28, 4/4 plain + PD
#   three_level_fit 'Some(10)'            ladder pair pueue 29, 4/4 plain;
#                                         identity MOVED 7 of 400,000 (pueue 32)
#
# PRE-REGISTERED (2026-12-09, before any number is read), the rule of pueue
# 34 unchanged.  delta = 0.002 IMPs/board; plain DD is the verdict, PD the
# guard (docs/measurement.md, ship rules).
#   - 0 boards fired in any cell -> VOID, not non-inferior; nothing is read.
#   - flip wins plain 4/4, or is plain non-inferior 4/4 with a PD win 4/4 ->
#     the flip goes ahead as jdh8 decided.
#   - Anything else -> the default stays; the value is a ladder win that
#     ships opt-in with a row in the flip ledger (docs/ml-opt-out.md §6).
#     A PD loss against BBA is recorded, not a veto.
# Read first: fired per cell, and that every divergent board parts at the
# call the knob governs (three_level_double_floor: base doubles their
# three-level bid where flip passes; three_level_fit: flip bids three of our
# suit where base passes).  Break down by who has acted and by seat: this
# names the positions where the ladder floors `american()`.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).  The
# two binaries are built once into $R/bin and reused on a resume.  Run it
# only in a queue worktree: it edits and restores src/bidding/instinct.rs.
R=${1:?usage: ab-default-flip-american.sh RESULTS_DIR KNOB VALUE}
KNOB=${2:?usage: ab-default-flip-american.sh RESULTS_DIR KNOB VALUE}
VALUE=${3:?usage: ab-default-flip-american.sh RESULTS_DIR KNOB VALUE}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
SRC=src/bidding/instinct.rs
# A resume after a crash mid-build must not take the flipped tree as control.
(cd "$(dirname "$0")/.." && git checkout --quiet -- "$SRC")
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

# Rewrite `KNOB: ...,` inside `impl Default for InstinctProfile`; exactly one
# line must change or the build is not the experiment.
flip_default() {
    awk -v k="$KNOB" -v v="$VALUE" '
        /^impl Default for InstinctProfile/ { inside = 1 }
        inside && $0 ~ "^ +" k ": " { sub(k ": .*,", k ": " v ","); n++ }
        inside && /^}/ { inside = 0 }
        { print }
        END { if (n != 1) exit 1 }' "$SRC" >"$SRC.flip" && mv "$SRC.flip" "$SRC"
}

bins=$(cd "$R" && pwd)/bin
if [ ! -x "$bins/bba-gen-base" ] || [ ! -x "$bins/bba-gen-flip" ]; then
    mkdir -p "$bins"
    cp target/release/examples/bba-gen "$bins/bba-gen-base"
    flip_default || { echo "ab-default-flip-american: no single default line for $KNOB" >&2; exit 2; }
    git diff -- "$SRC" >"$R/flip.diff"
    cargo build --release --features serde --example bba-gen
    cp target/release/examples/bba-gen "$bins/bba-gen-flip"
    git checkout --quiet -- "$SRC"
fi
if cmp -s "$bins/bba-gen-base" "$bins/bba-gen-flip"; then
    echo "ab-default-flip-american: the two binaries are identical" >&2
    exit 2
fi

log "=== default-flip-american A/B start, sha=$SHA, flip=$KNOB: $VALUE, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    BBA_GEN=$bins/bba-gen-base; export BBA_GEN
    arm base "$vul"
    BBA_GEN=$bins/bba-gen-flip; export BBA_GEN
    arm flip "$vul"
    diffpair flip base "$vul"
    if grep -q ': 0 fired' "$R/diff.flip.vs.base.$vul.plain.txt"; then
        log "VOID: 0 boards fired at $vul; the flip does not move american() here"
    fi
done
log "=== default-flip-american A/B done"
