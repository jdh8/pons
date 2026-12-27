#!/bin/sh
# pueue-resume.sh — put the queue back to work after pueued restarts.
#
# When pueued starts with tasks still queued (a reboot, a crash), it marks
# the task that was running Killed and PAUSES the group, so an unattended
# queue stops there.  This restarts in place every Killed task whose
# worktree is one of ours (${AB_WORKTREES:-~/ab}/; the runners are resumable)
# and starts the groups again.  Another project's killed task is left alone.
#
# Run it by hand after a reboot, or let systemd run it whenever pueued
# starts:
#
#   scripts/pueue-resume.sh --install     write and enable the user unit
#   systemctl --user disable --now pueue-resume.service     undo
set -eu
if [ "${1:-}" = --install ]; then
    unit=$HOME/.config/systemd/user/pueue-resume.service
    mkdir -p "${unit%/*}"
    cat > "$unit" <<UNIT
[Unit]
Description=Resume the pueue queue after pueued restarts
After=pueued.service
Requires=pueued.service

[Service]
Type=oneshot
ExecStart=$(cd "$(dirname "$0")" && pwd)/pueue-resume.sh
Environment=PATH=$HOME/.cargo/bin:/usr/local/bin:/usr/bin

[Install]
WantedBy=pueued.service
UNIT
    systemctl --user daemon-reload
    systemctl --user enable pueue-resume.service
    exit
fi

# The daemon's socket takes a moment after the unit starts.
for _ in $(seq 30); do
    pueue status >/dev/null 2>&1 && break
    sleep 2
done
ours=${AB_WORKTREES:-$HOME/ab}/
ids=$(pueue status --json | python3 -c '
import json, sys
from datetime import datetime, timezone
ours = sys.argv[1]
for task in json.load(sys.stdin)["tasks"].values():
    done = task["status"].get("Done") if isinstance(task["status"], dict) else None
    if not (done and done.get("result") == "Killed" and task["path"].startswith(ours)):
        continue
    # pueued stamps the tasks it finds running with its own start time; an
    # older Killed task was killed by hand and stays dead.
    age = datetime.now(timezone.utc) - datetime.fromisoformat(done["end"])
    if age.total_seconds() < 900:
        print(task["id"])
' "$ours")
# shellcheck disable=SC2086
[ -z "$ids" ] || pueue restart --in-place $ids
pueue start --all
