#!/usr/bin/env python3
"""Seat BEN as a card player in the pons play arena.

BEN (lorserker/ben, neural nets, GPL-3.0) stays a separate process behind its
HTTP API: a dev-only yardstick, never linked into or vendored by pons.

Start a server first (this shim neither starts nor stops it):

    scripts/play-shims/ben-serve.sh [PORT]      # default 8137, foreground

then seat the shim with

    target/debug/examples/play-arena --x scripts/play-shims/ben.py --y first

BEN_URL overrides the server URL (default http://localhost:8137).  The
protocol is in examples/play-arena/shim.rs.  BEN's `/lead` and `/play` are
stateless, so every request is answered from itself.
"""

import json
import os
import sys
import urllib.error
import urllib.parse
import urllib.request

BASE = os.environ.get("BEN_URL", "http://localhost:8137").rstrip("/")
TIMEOUT = 120  # seconds per request

# BEN's two-characters-per-call auction; "--" also selects that parser.
CALLS = {"P": "--", "X": "Db", "XX": "Rd"}
VULNERABILITY = {"none": "", "ns": "NS", "ew": "EW", "both": "Both"}


def get(route, query):
    url = f"{BASE}/{route}?{urllib.parse.urlencode(query)}"
    try:
        with urllib.request.urlopen(url, timeout=TIMEOUT) as response:
            body = response.read()
    except urllib.error.HTTPError as error:
        sys.exit(f"ben.py: HTTP {error.code} from {url}: {error.read()[:500]!r}")
    except OSError as error:  # refused, reset or timed out
        sys.exit(
            f"ben.py: no answer from {url} ({error}); is the server up?  "
            "Start one with: scripts/play-shims/ben-serve.sh [PORT]"
        )
    try:
        return json.loads(body)["card"]
    except (ValueError, KeyError, TypeError):  # BEN reports some errors as 200
        sys.exit(f"ben.py: no card from {url}: {body[:500]!r}")


def choose(request):
    if len(request["legal"]) == 1:
        return request["legal"][0]
    # `seat` is the decider: declarer, with declarer's hand, on dummy's turn.
    # A call is "P", "X", "XX" or a bid such as "1NT", which BEN spells "1N".
    query = {
        "hand": request["hand"],
        "seat": request["seat"],
        "dealer": request["dealer"],
        "vul": VULNERABILITY[request["vulnerability"]],
        "ctx": "".join(CALLS.get(call, call[:2]) for call in request["auction"]),
    }
    if request["dummy"] is None:  # dummy not yet faced: the opening lead
        return get("lead", query)
    tricks = [*request["tricks"], request["trick"]]
    query["dummy"] = request["dummy"]
    query["played"] = "".join(card for trick in tricks for card in trick["cards"])
    return get("play", query)


def main():
    for line in sys.stdin:
        print(json.dumps({"card": choose(json.loads(line))}), flush=True)


if __name__ == "__main__":
    main()
