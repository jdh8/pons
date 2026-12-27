#!/bin/sh
# Play-arena shim for bridge-rulebot (sources in rulebot/); seat it with
# `play-arena --x scripts/play-shims/rulebot.sh`.  Builds on first use only:
# delete rulebot/target after editing the sources.
set -eu
dir=$(cd "$(dirname "$0")/rulebot" && pwd)
bin=$dir/target/debug/rulebot-shim
# CARGO_TARGET_DIR would move the binary away from $bin.
[ -x "$bin" ] || env -u CARGO_TARGET_DIR \
    cargo build --manifest-path "$dir/Cargo.toml" </dev/null >&2
exec "$bin"
