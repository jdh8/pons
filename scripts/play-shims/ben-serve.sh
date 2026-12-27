#!/usr/bin/env bash
# ben-serve.sh [PORT] - one BEN gameapi with the stock BEN-21GF.conf, in the
# foreground, for scripts/play-shims/ben.py (default port 8137).  Stop it with
# Ctrl-C or by sending this script SIGTERM.
#
# BEN is GPL-3.0 and stays a separate process behind HTTP.  The checkout is
# $BEN_DIR (default ~/ben); it is not written to: the server runs in a
# temporary tree of symlinks that takes its logs and model copies, removed on
# exit.  BEN's card play is clock-limited, so its strength depends on load.
#
# Do not use this beside a scripts/ben-servers.sh fleet: that script's `stop`
# kills every gameapi.py, this one included.
set -euo pipefail

port=${1:-8137}
ben=${BEN_DIR:-$HOME/ben}
work=$(mktemp -d -t ben-serve.XXXXXX)
trap 'rm -rf "$work"' EXIT

# gameapi.py finds its models at `getcwd().replace("/src", "")`.
case $work in
*/src*)
	echo "ben-serve: TMPDIR must not contain /src: $work" >&2
	exit 1
	;;
esac
mkdir -p "$work/ben/src/logs" "$work/tmp"
for f in "$ben"/*; do [ "${f##*/}" = src ] || ln -s "$f" "$work/ben/"; done
for f in "$ben"/src/*; do [ "${f##*/}" = logs ] || ln -s "$f" "$work/ben/src/"; done

cd "$work/ben/src"
env TMPDIR="$work/tmp" PYTHONDONTWRITEBYTECODE=1 OMP_NUM_THREADS=4 \
	TF_NUM_INTRAOP_THREADS=4 TF_NUM_INTEROP_THREADS=1 \
	"$ben/.venv/bin/python" "$ben/src/gameapi.py" \
	--config "$ben/src/config/BEN-21GF.conf" --port "$port" \
	--seed 42 --nolimit true --record false &
server=$!
trap 'kill "$server" 2>/dev/null; wait "$server" || true; exit 0' INT TERM
wait "$server"
