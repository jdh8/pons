# Doubled minor rebid runout

This file holds the trace, authoring, and A/B read for `doubled_rebid_runout`,
which adds natural runouts over `1M - 1NT - 2m (X)`. It is part of [the
deterministic campaign](../ml-opt-out.md), and any "§N" reference inside it
points to that plan's sections.

## First lane: the doubled minor rebid (traced 2026-12-02)

Since `b7aec33a` disclosed a semiforcing `1NT`, BBA doubles the minor rebid in
`1M - 1NT - 2m (X)` for penalty. With no preference rule, `american_instinct()`
passed every hand, including voids; at `bc64fc7a` (2026-11-29, 204,800 boards
per vulnerability) it was passed out in the doubled rebid on 65 non-vulnerable
and 66 vulnerable table-boards (10 / 5 at `4592d0a3`; net arm 14 / 12, +40 /
+38 plain), losing −444 / −594 plain IMPs (−469 / −587 perfect-defense). The
doubler held 5–6 in the minor on 118 of the 131 boards and opener three on 45,
explaining the untraced −163 / −212 plain IMP ladder-arm paired-window loss.

On the 120 minor-rebid pass-outs, `2m` doubled took 5.99 double-dummy tricks
versus 7.62 in `2M`: `2M` on 2+ cards beat pass by about 8 IMPs a board, and
responder's own 6-card suit with a major singleton or void gained about as
much. Selected on ladder pass-outs, this is a design input, not a verdict.

`instinct.doubled_rebid_runout` in `src/bidding/instinct.rs`
(`set_doubled_rebid_runout`, `bba-gen --no-ns-doubled-rebid-runout`) adds natural
runouts (`2M` preference, `3M` limit raise, own 5–7-card suits; opener passes
or bids `4M` over `3M` on 14+ points; `2NT`, redouble, and strong-opener moves
omitted). Under §4 this is the first kind of change—a ladder rule the net arm
never runs (`doubled_rebid_runout_is_inert_under_the_net_floor`). The queued
runner `scripts/ab-doubled-rebid-runout.sh` runs four 819,200-board cells
against BBA (both arms `--our-floor american-instinct`, plain double-dummy
verdict, perfect-defense guard; queued 2026-12-02).

**Measured 2026-12-02: won 4/4.** At `6f19265c` (819,200/cell vs BBA, seed
1796174861692141965, `--our-floor american-instinct`), plain/PD IMPs/board (95%
CI): none/ew +0.0008 ±0.0002 / +0.0009 ±0.0002 (118 each; +5.65, +5.75
plain/fired); ns/both +0.0010 ±0.0003 / +0.0011 ±0.0003 (116 +7.39, 115 +7.37);
isolation 4/4. Pooled: 467/3,276,800 fired, +3,050 plain / +3,252 PD
(367W/72L). First call vs pass (plain): `2♠` 182/+1,204, `2♥` 96/+635, `2♦`
42/+363, `3♣` 30/+244, `3♠` 16/+144, `3♥` 11/+120 (limit raises never lost); 72
lower runouts +298. Only negative lane: third-seat `1♠` (28, −28 plain / −54
PD, noise). ~1/3 of `bc64fc7a` pass-out loss (−0.0022 none / −0.0029 both,
other seed); rest is omitted lines (`2NT`, redouble, strong opener moving) plus
unavoidable losses. Default on since 2026-12-02 (jdh8's call); ladder-only, so
`american()` is untouched: the seeded `smoke-default` byte-identity passed
(`scripts/smoke-identity.sh`, control `c7774e35`, 400,000 boards, seed 1:
identical; the candidate tree also carries the class A knob, default off).
