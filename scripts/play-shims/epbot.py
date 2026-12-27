#!/usr/bin/env python3
"""Play-arena shim for EPBot, the engine inside Bridge Bidding Analyser.

Seat it with `play-arena --x scripts/play-shims/epbot.py`; the protocol is the
module doc of examples/play-arena/shim.rs.  EPBot plays all three roles
(opening lead, declarer with dummy, defence) and never declines.

Licence: libEPBot.so is Edward Piwowar's closed binary, used under his emailed
grant of 2026-06-14/15 (free non-commercial use and redistribution, see
docs/ai-bidder/plan.md).  Bridge Calculator's `bcalconsole` (Piotr Beling) is
freeware for private and non-commercial use.  Dev-only: neither is ever linked
into pons.

Setup, as done on zoo on 2026-12-27 (`bcalconsole` lives outside the repo):

    mkdir -p ~/play-engines/bcalc && cd ~/play-engines/bcalc
    curl -o bcalc19080_linux_x86-64.tar.gz \
        http://bcalc.w8.pl/download/bcalc19080_linux_x86-64.tar.gz
    sha256sum bcalc19080_linux_x86-64.tar.gz
    # 05577d759ef0dea19e2268eef516bdc81e336fe890b0f9354c65265917801a92
    tar --no-same-owner -xzf bcalc19080_linux_x86-64.tar.gz

EPBot reaches `bcalconsole` through Windows `kernel32.dll` calls; epbot/k32.c
is the POSIX stand-in, built here on first use (or when k32.c is newer) into
$EPBOT_CACHE with plain `cc`.

Environment, all optional:

    EPBOT_LIB    libEPBot.so      (default: vendor/bba/Native-libraries/linux/x64/)
    BCALCONSOLE  bcalconsole      (default: ~/play-engines/bcalc/bcalconsole)
    EPBOT_CARD   the .bbsa card both partnerships play
                                  (default: cards/American.bbsa, what pons's
                                  default `american()` discloses to BBA)
    EPBOT_CACHE  where kernel32.dll is built (default: ~/play-engines/epbot)

One EPBot instance per (table, deciding seat), holding only that seat's hand
plus dummy once the opening lead is out.  Each hears the auction replayed
under the card, then every played card.  EPBot's FFI is not thread-safe: this
process is single-threaded, and the arena runs one process per table side.
"""

import ctypes as C
import json
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.realpath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
LIB = os.environ.get("EPBOT_LIB") or os.path.join(
    ROOT, "vendor/bba/Native-libraries/linux/x64/libEPBot.so"
)
BCALC = os.environ.get("BCALCONSOLE") or os.path.expanduser(
    "~/play-engines/bcalc/bcalconsole"
)
CARD = os.environ.get("EPBOT_CARD") or os.path.join(ROOT, "cards/American.bbsa")
CACHE = os.environ.get("EPBOT_CACHE") or os.path.expanduser("~/play-engines/epbot")
K32_SOURCE = os.path.join(HERE, "epbot/k32.c")
TIMEOUT = 120.0  # seconds one card may take before the shim gives up
SEATS = "NESW"  # EPBot positions 0..3; side = position % 2
VULNERABILITY = {"none": 0, "ns": 1, "ew": 2, "both": 3}


def die(message):
    print(f"epbot shim: {message}", file=sys.stderr, flush=True)
    sys.exit(1)


def build_k32():
    """The stand-in's path, compiled when missing or stale"""
    target = os.path.join(CACHE, "kernel32.dll")
    if (
        not os.path.exists(target)
        or os.path.getmtime(target) < os.path.getmtime(K32_SOURCE)
    ):
        os.makedirs(CACHE, exist_ok=True)
        partial = f"{target}.{os.getpid()}"
        command = ["cc", "-O1", "-shared", "-fPIC", "-Wl,-soname,kernel32.dll",
                   "-o", partial, K32_SOURCE]
        try:
            subprocess.run(command, check=True, stdout=sys.stderr)
        except (OSError, subprocess.CalledProcessError) as error:
            die(f"building {K32_SOURCE} failed: {error}")
        os.replace(partial, target)  # atomic: both table sides may build at once
    return target


def read_card(path):
    """A `.bbsa` card as (system type, [(convention name, value)])"""
    system, rows = None, []
    with open(path, encoding="utf-8") as file:
        for line in file:
            if not line.strip():
                continue
            name, value = line.strip().rsplit(" = ", 1)
            if name == "System type" and system is None:
                system = int(value)
            else:
                rows.append((name.encode(), int(value)))
    if system is None:
        die(f"{path}: no `System type = N` row")
    return system, rows


for path, what in ((LIB, "EPBOT_LIB"), (BCALC, "BCALCONSOLE"), (CARD, "EPBOT_CARD")):
    if not os.path.isfile(path):
        die(f"{path} is missing (set {what}; setup is in this file's header)")
if not os.access(BCALC, os.X_OK):
    die(f"{BCALC} is not executable")

# Answers go to a private copy of stdout; fd 1 itself becomes stderr, so
# nothing the native library or its children print can reach the arena.
ANSWERS = os.fdopen(os.dup(1), "w")
os.dup2(2, 1)

os.environ["K32_CRLF"] = "1"  # see k32.c: EPBot parses CRLF line ends
# Loaded first and globally: the soname makes EPBot's own
# dlopen("kernel32.dll") resolve to it without LD_LIBRARY_PATH.
K32 = C.CDLL(build_k32(), mode=C.RTLD_GLOBAL)
EPBOT = C.CDLL(LIB)
SYSTEM, CONVENTIONS = read_card(CARD)


def bind(name, restype, *argtypes):
    function = getattr(EPBOT, "epbot_" + name)
    function.restype, function.argtypes = restype, argtypes
    return function


V, I, S = C.c_void_p, C.c_int, C.c_char_p
create = bind("create", V)
destroy = bind("destroy", None, V)
set_bcalconsole_path = bind("set_bcalconsole_path", I, V, S)
set_system_type = bind("set_system_type", I, V, I, I)
set_conventions = bind("set_conventions", I, V, I, S, I)
# (bot, position, "♣\n♦\n♥\n♠", dealer, vulnerability, repeating, playing)
new_hand = bind("new_hand", I, V, I, S, I, I, I, I)
set_bid = bind("set_bid", I, V, I, I, S)
get_lead = bind("get_lead", I, V, I, S, I)  # (bot, force, buffer, bytes)
set_lead = bind("set_lead", I, V, S)
# (bot, dummy's position, "♣\n♦\n♥\n♠", all_data, &without_final_length)
set_dummy = bind("set_dummy", I, V, I, S, I, C.POINTER(I))
get_last_epbot_error = bind("get_last_epbot_error", I, V, S, I)


def last_error(bot):
    buffer = C.create_string_buffer(4096)
    get_last_epbot_error(bot, buffer, len(buffer))
    return buffer.value.decode("utf-8", "replace")


def check(code, bot, what):
    if code < 0:
        die(f"{what} returned {code}: {last_error(bot)}")


def suits(hand):
    """`♠.♥.♦.♣` to EPBot's ♣, ♦, ♥, ♠ lines"""
    return "\n".join(reversed(hand.split("."))).encode()


def call_code(call):
    """0/1/2 = pass/double/redouble; a bid is 5 + 5 (level - 1) + strain, ♣ = 0"""
    if call in ("P", "X", "XX"):
        return ("P", "X", "XX").index(call)
    return 5 + 5 * (int(call[0]) - 1) + ("C", "D", "H", "S", "NT").index(call[1:])


class Instance:
    """One EPBot seat: its own hand, the auction, and the cards told so far"""

    def __init__(self, request):
        self.bot = bot = create()
        if not bot:
            die("epbot_create returned null")
        self.told = 0
        set_bcalconsole_path(bot, BCALC.encode())
        for side in (0, 1):
            set_system_type(bot, side, SYSTEM)
            for name, value in CONVENTIONS:
                set_conventions(bot, side, name, value)  # the code is not a verdict
        dealer = SEATS.index(request["dealer"])
        check(
            new_hand(bot, SEATS.index(request["seat"]), suits(request["hand"]),
                     dealer, VULNERABILITY[request["vulnerability"]], 0, 1),
            bot, "epbot_new_hand",
        )
        for index, call in enumerate(request["auction"]):
            check(set_bid(bot, (dealer + index) % 4, call_code(call), b""),
                  bot, f"epbot_set_bid({call})")

    def hear(self, request):
        """Tell the instance every card played since it was last asked"""
        played = [card for trick in request["tricks"] for card in trick["cards"]]
        played += request["trick"]["cards"]
        for card in played[self.told:]:
            # EPBot writes rank then suit
            check(set_lead(self.bot, (card[1] + card[0]).encode()),
                  self.bot, f"epbot_set_lead({card})")
            if self.told == 0:
                flag = I(0)
                dummy = SEATS.index(request["declarer"]) ^ 2
                check(set_dummy(self.bot, dummy, suits(request["dummy"]), 0,
                                C.byref(flag)), self.bot, "epbot_set_dummy")
            self.told += 1

    def card(self, request):
        """Poll for the card: EPBot answers nothing (error 202) while it thinks"""
        buffer = C.create_string_buffer(64)
        start = time.monotonic()
        while time.monotonic() - start < TIMEOUT:
            code = get_lead(self.bot, 0, buffer, len(buffer))
            check(code, self.bot, "epbot_get_lead")
            answer = buffer.value.decode()
            if answer:
                card = answer[1] + answer[0]
                if card not in request["legal"]:
                    die(f"{request['id']} {request['turn']}: EPBot answered "
                        f"{answer!r}, legal {request['legal']}: "
                        f"{last_error(self.bot)}")
                return card
            error = last_error(self.bot)
            if error and not error.startswith("202"):
                die(f"{request['id']} {request['turn']}: {error}")
            time.sleep(0.002)
        die(f"{request['id']} {request['turn']}: no card in {TIMEOUT:.0f} s "
            f"({last_error(self.bot)})")


def main():
    table, instances = None, {}
    for line in sys.stdin:
        if not line.strip():
            continue
        request = json.loads(line)
        if request["id"] != table:
            for instance in instances.values():
                destroy(instance.bot)
            table, instances = request["id"], {}
        seat = request["seat"]
        if seat not in instances:
            instances[seat] = Instance(request)
        instances[seat].hear(request)
        card = instances[seat].card(request)
        ANSWERS.write(json.dumps({"card": card}) + "\n")
        ANSWERS.flush()


if __name__ == "__main__":
    main()
