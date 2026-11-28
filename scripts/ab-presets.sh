#!/bin/sh
# ab-presets.sh — re-price the two named presets against today's default,
# each on its own generated card (docs/bws-2017.md §5, docs/system-variants.md
# §5a).  Three arms per cell, identical deals, all vs BBA on its 2/1 card:
#
#   advanced  the shipped default, no flag
#   bws       `--ns-preset bws`: Bridge World Standard 2017 where authored
#   basic     `--ns-preset basic`: the beginner card
#
#   BOARDS=819200 scripts/queue-ab.sh presets scripts/ab-presets.sh ab-results/presets
#
# Why.  Both recorded prices predate two changes.  The default took the
# semiforcing `1NT` on 2026-11-27 (ab-bws.sh's control still pins it off), and
# the cards' "after double" rows were mis-keyed until 2026-11-28: `basic` and
# `bws` play plain lebensohl advances of `(2x) X` and now tell BBA so
# (`Lebensohl after double = 1`).  The declared EPBot book also pins the
# `1NT` super-accept off since 2026-11-28, which `bws` turns on.  `basic` was
# last priced on 2026-10-14 at 204,800 boards over two cells.
#
# Expected: both lose, as before; the question is whether the price moved.
#
# MEASURED 2026-11-28 (pueue 49, snapshot 29c2df31 = code of d6552f49; seed
# 1795842035396158113; 819,200 bd/cell).  IMPs/board none / ns / ew / both:
#
#   bws   vs advanced  plain -0.0224 / -0.0284 / -0.0069 / -0.0174  (loss 4/4)
#                      PD    -0.0993 / -0.1042 / -0.0902 / -0.0951  (loss 4/4)
#                      fired 10.8-12.3%
#   basic vs advanced  plain -0.0225 / -0.0341 / -0.0120 / -0.0240  (loss 4/4)
#                      PD    -0.1003 / -0.1110 / -0.0959 / -0.1023  (loss 4/4)
#                      fired 9.7-11.1%
#
# bws: the 2026-11-27 price (ab-bws.sh) holds within CI.  basic: the price
# moved, from a plain wash and -0.05 PD on 2026-10-14 to a plain loss and
# -0.10 PD, as the default gained the gadgets shipped since.  The worst
# boards of both are BBA sitting for its own redouble of `(4♦) X` over our
# weak two (the disclosure effect of docs/bws-2017.md §5).  Prices in
# docs/bws-2017.md §5 and docs/system-variants.md §5a.
# A preset's number is a price, not a ship gate, so there is no isolation
# gate: a preset moves both sides of the table by design.
#
# Read plain DD as the verdict and PD as the guard (docs/measurement.md).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-presets.sh RESULTS_DIR}
SHOW=${SHOW:-40}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== presets start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
for vul in $VULS; do
    arm advanced "$vul"
    arm bws "$vul" --ns-preset bws
    diffpair bws advanced "$vul"
    arm basic "$vul" --ns-preset basic
    diffpair basic advanced "$vul"
done
log "=== presets done"
