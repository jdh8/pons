#!/usr/bin/env python3
"""Bucket an `ab-dump-diff --jsonl` by the section of BWS 2017 Part VI that
owns the first divergent call (docs/defensive-system.md §2).

Only boards the opponents opened are sectioned; the rest are summed as
`we opened`.  The section is read off the prefix both arms share:

  our side has not acted yet  -> A, by seat: direct, sandwich (RHO responded,
                                 our first turn), reopening (opening, two
                                 passes), delayed (any later first action)
  our first action was X      -> B (their one-bid) or F (their preempt)
  ... a suit overcall         -> C (E when it reopened, G when sandwiched)
  ... a 1NT overcall          -> D
  ... a cue or 2NT            -> two-suiter (Part VI is silent on its advances)

  scripts/floor-by-section.py ab-results/anchor/<snapshot>/diff.floor.*.jsonl
"""
import collections
import json
import sys

SEATS = ["North", "East", "South", "West"]


def section(rec):
    on, off = rec["on"].split(), rec["off"].split()
    i = next((k for k, (a, b) in enumerate(zip(on, off)) if a != b), min(len(on), len(off)))
    dealer = SEATS.index(rec["dealer"])
    ours = lambda k: (dealer + k) % 2 == 0
    prefix = on[:i]
    bids = [k for k, c in enumerate(prefix) if c not in ("-", "X", "XX")]
    if not bids or ours(bids[0]):
        return "we opened (or nobody has)"
    o = bids[0]
    opening = prefix[o]
    acts = [(k, c) for k, c in enumerate(prefix) if ours(k) and c != "-"]
    theirs = [k for k, c in enumerate(prefix) if not ours(k) and k > o and c != "-"]
    if opening == "1NT":
        kind = "their 1NT"
    elif opening == "2♣":
        kind = "their 2♣"
    elif opening[0] != "1":
        kind = "their preempt"
    else:
        kind = "their one-bid"

    def seat(k):
        if k == o + 1:
            return "direct"
        if k == o + 3:
            return "sandwich" if theirs and theirs[0] == o + 2 else "reopening"
        return "delayed"

    if not acts:
        return f"A  {kind}: our first action, {seat(i)}"
    k, call = acts[0]
    where = seat(k)
    if kind != "their one-bid":
        return f"{'F ' if kind == 'their preempt' else 'A '} {kind}: after our {'double' if call == 'X' else 'bid'}"
    if call == "X":
        return "B  after our double" if where == "direct" else f"B' after our {where} double"
    if call == "1NT":
        return "D  after our 1NT overcall" if where == "direct" else f"D' after our {where} 1NT"
    if call.endswith("NT") or call[1:] == opening[1:]:
        return "–  after our two-suiter (2NT or the cue)"
    letter = {"direct": "C ", "reopening": "E ", "sandwich": "G ", "delayed": "H "}[where]
    return f"{letter} after our {where} suit overcall"


def main():
    rows = collections.defaultdict(lambda: [0, 0, 0, 0])
    total = 0
    for path in sys.argv[1:]:
        for line in open(path):
            rec = json.loads(line)
            row = rows[section(rec)]
            row[0] += 1
            row[1] += rec["plain"]
            row[2] += rec["pd"]
            on, off = rec["on"].split(), rec["off"].split()
            i = next((k for k, (a, b) in enumerate(zip(on, off)) if a != b), 0)
            row[3] += rec["plain"] if i < len(off) and off[i] == "-" else 0
            total += rec["plain"]
    print(f"{'boards':>7} {'plain':>8} {'PD':>8} {'share':>6} {'OFF passes':>10}  section")
    for key, (n, plain, pd, passes) in sorted(rows.items(), key=lambda kv: -kv[1][1]):
        print(f"{n:>7} {plain:>+8} {pd:>+8} {100 * plain / total:>5.1f}% {passes:>+10}  {key}")


if __name__ == "__main__":
    main()
