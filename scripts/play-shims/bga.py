#!/usr/bin/env python3
"""play-arena shim for bgadll-cpp (BGA's perfect-information Monte Carlo).

Engine: https://github.com/randalburns/bgadll-cpp at commit c1a1c2cf
(Apache-2.0 OR MIT).  Build, as done for this shim (g++, x86-64 AVX2; the sed
drops the static libstdc++/libgcc flags):

    git clone https://github.com/randalburns/bgadll-cpp ~/play-engines/bgadll-cpp
    cd ~/play-engines/bgadll-cpp && git checkout c1a1c2cf
    sed 's/ -static-libstdc++ -static-libgcc//' build.sh | sh   # bin/BGADLL.so

Seat it (the protocol is in examples/play-arena/shim.rs):

    target/debug/examples/play-arena --x scripts/play-shims/bga.py --y first

Environment:
    BGADLL_SO     the library (~/play-engines/bgadll-cpp/bin/BGADLL.so)
    BGA_DDS_LIB   Haglund's libdds.so, read by the library itself; defaults
                  to BEN's ~/ben/bin/libdds.so, else the loader's search
                  (LD_LIBRARY_PATH).  A libddfast.so it can load wins unless
                  BGA_DDS_BACKEND=haglund.
    BGA_PLAYOUTS  samples per decision (200)

Stateless and single-threaded.  Each card's value is its mean tricks over the
samples, in the engine's own weights for declarer and unweighted for defence
(PIMCDef returns the trick count as the weight).  The engine seeds its sampler
from the two visible hands, so a match reproduces.

Known limits: the auction is not read; hidden hands are constrained only by
the cards (shown-out suits).  No opening lead.
"""

import ctypes
import json
import os
import sys
from ctypes import c_char_p, c_double, c_int, c_void_p

SEATS = "NESW"
SUITS = "CDHS"  # BGADLL's suit and trump order; NT is 4


def die(message):
    sys.exit(f"bga.py: {message}")


def load():
    path = os.path.expanduser(
        os.environ.get("BGADLL_SO", "~/play-engines/bgadll-cpp/bin/BGADLL.so")
    )
    dds = os.path.expanduser("~/ben/bin/libdds.so")
    if os.path.exists(dds):
        os.environ.setdefault("BGA_DDS_LIB", dds)
    try:
        lib = ctypes.CDLL(path)
    except OSError as error:
        die(f"cannot load {path} ({error}); build it or set BGADLL_SO")

    def declare(name, restype, *argtypes):
        function = getattr(lib, "bga_" + name)
        function.restype, function.argtypes = restype, argtypes

    declare("dds_backend", c_void_p)
    declare("free_string", None, c_void_p)
    declare("hand_parse", c_void_p, c_char_p)
    declare("hand_destroy", None, c_void_p)
    declare("card_create", c_void_p, c_char_p)
    declare("card_destroy", None, c_void_p)
    declare("play_create", c_void_p)
    declare("play_add", None, c_void_p, c_void_p)
    declare("play_destroy", None, c_void_p)
    declare("constraints_create", c_void_p, *[c_int] * 10)
    declare("constraints_destroy", None, c_void_p)
    for engine in ("pimc", "pimcdef"):
        declare(engine + "_create", c_void_p, c_int, c_int)
        declare(engine + "_destroy", None, c_void_p)
        declare(
            engine + "_setup",
            c_int,
            *[c_void_p, ctypes.POINTER(c_void_p), c_int] + [c_void_p] * 5 + [c_int] * 4,
        )
        declare(engine + "_evaluate", c_int, c_void_p, c_int)
        declare(engine + "_await", c_int, c_void_p, c_int)
        declare(
            engine + "_output_get_tricks",
            c_int,
            c_void_p,
            c_char_p,
            ctypes.POINTER(c_int),
            ctypes.POINTER(c_double),
            c_int,
        )

    pointer = lib.bga_dds_backend()
    backend = ctypes.string_at(pointer).decode()
    lib.bga_free_string(pointer)
    if backend == "none":
        die("no double-dummy solver: set BGA_DDS_LIB to a libdds.so")
    return lib


def pbn(cards):
    """Protocol cards ("SA") as the engine's "S.H.D.C" """
    return ".".join("".join(c[1] for c in cards if c[0] == suit) for suit in "SHDC")


def unpbn(hand):
    return [suit + rank for suit, ranks in zip("SHDC", hand.split(".")) for rank in ranks]


def decide(lib, request, playouts):
    tricks, current = request["tricks"], request["trick"]
    if not tricks and not current["cards"]:
        return None  # no opening lead
    legal = request["legal"]
    if len(legal) == 1:
        return legal[0]

    declarer = SEATS.index(request["declarer"])
    seat = SEATS.index(request["seat"])
    declaring = seat == declarer

    def relative(compass):
        """The engine's frame: declarer is South (2), dummy North (0)"""
        return (SEATS.index(compass) - declarer + 2) % 4

    played = set()
    voids = [set() for _ in SEATS]  # by relative seat
    for trick in [*tricks, current]:
        cards = trick["cards"]
        for i, card in enumerate(cards):
            played.add(card)
            if card[0] != cards[0][0]:
                voids[(relative(trick["leader"]) + i) % 4].add(cards[0][0])

    dummy = [c for c in unpbn(request["dummy"]) if c not in played]
    own = [c for c in unpbn(request["hand"]) if c not in played]
    # The engine adds the current trick back to the hands itself
    gone = played | set(dummy) | set(own)
    hidden = [s + r for s in "SHDC" for r in "AKQJT98765432" if s + r not in gone]

    # PIMC takes [RHO (East), LHO (West)]; PIMCDef takes [declarer, partner]
    me = relative(request["seat"])
    unseen = (1, 3) if declaring else (2, (me + 2) % 4)

    allocated = []

    def new(kind, *args):
        handle = getattr(lib, f"bga_{kind}")(*args)
        if not handle:
            die(f"bga_{kind}{args} failed")
        allocated.append((kind.split("_")[0], handle))
        return handle

    def play(cards):
        handle = new("play_create")
        for c in cards:
            card = new("card_create", (c[1] + c[0]).encode())
            lib.bga_play_add(handle, card)
        return handle

    def hand(cards):
        return new("hand_parse", pbn(cards).encode())

    constraints = []
    for other in unseen:
        limits = []
        for suit in SUITS:
            limits += [0, 0 if suit in voids[other] else 13]
        constraints.append(new("constraints_create", *limits, 0, 37))

    name = "pimc" if declaring else "pimcdef"
    engine = new(name + "_create", 1, 0)  # one thread, quiet
    ours = (c_void_p * 2)(hand(dummy), hand(own))
    to_play = relative(request["turn"])
    # last flag: PIMC's fusion strategy (off, as in BEN) / PIMCDef's
    # "over dummy", i.e. we are declarer's RHO
    flag = 0 if declaring else int(me == 1)
    status = getattr(lib, f"bga_{name}_setup")(
        engine,
        ours,
        2,
        hand(hidden),
        play(current["cards"]),
        play([c for trick in tricks for c in trick["cards"]]),
        *constraints,
        to_play,
        playouts,
        0,  # no autoplay of singletons
        flag,
    )
    contract = request["contract"].rstrip("x")[1:]
    trump = 4 if contract == "NT" else SUITS.index(contract)
    if (
        status != 0
        or getattr(lib, f"bga_{name}_evaluate")(engine, trump) != 0
        or getattr(lib, f"bga_{name}_await")(engine, 2**31 - 1) != 0
    ):
        die(f"the engine failed on {json.dumps(request)}")

    size = 2 * playouts + 2  # PIMC records two entries per sample
    counts, weights = (c_int * size)(), (c_double * size)()

    def mean(card):
        n = getattr(lib, f"bga_{name}_output_get_tricks")(
            engine, (card[1] + card[0]).encode(), counts, weights, size
        )
        if n == 0:
            die(f"no samples for {card} on {json.dumps(request)}")
        w = weights[:n] if declaring else [1.0] * n
        return sum(t * x for t, x in zip(counts[:n], w)) / sum(w)

    best = max(legal, key=mean)  # ties: the first in `legal`
    for kind, handle in reversed(allocated):
        getattr(lib, f"bga_{kind}_destroy")(handle)
    return best


def main():
    # The library printf()s its complaints: keep them off the protocol
    out = os.fdopen(os.dup(1), "w")
    os.dup2(2, 1)
    lib = load()
    playouts = int(os.environ.get("BGA_PLAYOUTS", "200"))
    for line in sys.stdin:
        card = decide(lib, json.loads(line), playouts)
        print(json.dumps({"card": card}), file=out, flush=True)


if __name__ == "__main__":
    main()
