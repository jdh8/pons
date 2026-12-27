#!/bin/sh
# ab-default-flip-american.sh — one `InstinctProfile` default flip on the
# SHIPPED system (`american()`, the net floor) vs BBA, four cells, plain DD
# + perfect defense from one solve.  Arms are sequential and share one fresh
# seed.
#
#   BOARDS=819200 scripts/queue-ab.sh SLUG scripts/ab-default-flip-american.sh \
#       ab-results/SLUG FLAG...
#
#   base    … american() as queued
#   flip    … FLAG...  (the `--ns-*` spelling of the candidate default)
#
# CLI arms since 2026-12-10.  The first version built two binaries (control
# and a default-flipped candidate) and passed no flag; that pair is inert,
# because `bba-gen` assigns these knobs from their flags whether given or
# not (see MEASURED below).  A `--ns-*` arm does reach `american()`.
#
# Queued 2026-12-09 for the held flip jdh8 decided that day:
#   three_level_fit 'Some(10)'            ladder pair pueue 29, 4/4 plain;
#                                         identity MOVED 7 of 400,000 (pueue 32)
# Queued 2026-12-10 with CLI arms:
#   --ns-three-level-fit 10               the same flip, re-queued
#   --ns-no-four-level-minor-raise        ladder pair pueue 37, 4/4 plain and
#                                         PD; identity MOVED 969 of 400,000
#                                         (pueue 42)
# Queued 2026-12-11 (pueue `three-level-fit-split-american`, 1638400
# bd/arm/vul):
#   --ns-three-level-fit 10 --ns-three-level-fit-not-vulnerable 9
#                                         ladder pair pueue
#                                         `three-level-fit-split`: plain win
#                                         against t10 at none and ew, PD
#                                         loss.  At ns and both this is
#                                         pueue 46's flip again (expect its
#                                         12 fired); the ninth trump can
#                                         only move none and ew.
# Queued 2026-12-12 (pueue `three-level-double-shape-american`, 1638400
# bd/arm/vul):
#   --ns-three-level-double-minor-support 14
#   --ns-three-level-double-shortness 13   the OLD defaults: both gates were
#                                         flipped on 2026-12-11 (5b1c6f39)
#                                         and the identity MOVED 244 of
#                                         400,000 (`smoke-double-shape`), so
#                                         `flip` is the control here and the
#                                         flip made is read as base - flip.
#                                         Expect the notrump opener's double
#                                         of their three-level overcall
#                                         (flip) against a pass (base).
# Queued 2026-12-12 (pueue `high-level-double-american`, 1638400
# bd/arm/vul):
#   --ns-double-over-our-game 0 --ns-high-level-double 0
#                                         flipped to 14 and 19 on 2026-12-12
#                                         (jdh8) and the identity MOVED 84
#                                         of 400,000
#                                         (`smoke-high-level-double`), so
#                                         `flip` is the control here and the
#                                         flip made is read as base - flip.
#                                         Expect the opening side's double
#                                         of their four- or five-level suit
#                                         bid after our 1NT or strong 2C
#                                         (base) against a pass (flip); 62
#                                         of the 84 kept their contract.
# Queued 2026-12-13 (pueue `balancing-double-american`, 819200
# bd/arm/vul):
#   --ns-balancing-double 0               flipped to 8 on 2026-12-12 (jdh8,
#                                         a8225c79) and the identity MOVED
#                                         1051 of 400,000
#                                         (`smoke-balancing-double`), so
#                                         `flip` is the control here and the
#                                         flip made is read as base - flip.
#                                         The net's balancing double is in
#                                         both arms; expect the advancer
#                                         bidding lower (base) on the
#                                         8-point reading, 355 of the 1051
#                                         a game no longer reached, and the
#                                         doubler acting again.
# Queued 2026-12-13 (pueue `own-suit-jump-american`, 1638400
# bd/arm/vul):
#   --ns-own-suit-preemptive-jump         flipped off on 2026-12-13 (jdh8,
#                                         5b186b68) and the identity MOVED
#                                         136 of 400,000
#                                         (`smoke-own-suit-jump`), so
#                                         `flip` is the control here and the
#                                         flip made is read as base - flip.
#                                         Expect flip's four-level leap by a
#                                         hand under 6 HCP in its own raised
#                                         suit against a pass (base): 98 of
#                                         the 136 a weak-two opener over
#                                         partner's raise, 38 after our
#                                         one-level opening.  BBA may bid
#                                         over the pass; break down by our
#                                         opening and by what BBA did.
# Queued 2026-12-14 (pueue `high-level-double-fit-american`, 1638400
# bd/arm/vul):
#   --ns-no-high-level-double-fit         flipped to 8 on 2026-12-14 (jdh8,
#                                         01ac423b) and the identity MOVED
#                                         11 of 400,000
#                                         (`smoke-high-level-double-fit`), so
#                                         `flip` is the control here and the
#                                         flip made is read as base - flip.
#                                         Expect the notrump opener's suit
#                                         bid over their `4H` / `4S` (base)
#                                         against a double (flip) after our
#                                         1NT and their overcall; a few
#                                         dozen fired a cell, so
#                                         non-inferiority at best.  Break
#                                         down by their overcall, by our
#                                         level and by who bought it.
# Queued 2026-12-23 (pueue `balancing-double-over-raise-american`, 1638400
# bd/arm/vul):
#   --ns-balancing-double-over-raise 0    flipped to 11 on 2026-12-23 (jdh8,
#                                         6d2416cf) and the identity MOVED
#                                         23 of 400,000
#                                         (`smoke-balancing-flips`), so
#                                         `flip` is the control here and the
#                                         flip made is read as base - flip.
#                                         The net's double of `(1M) - (2M)
#                                         - -` is in both arms; expect the
#                                         advancer's first call to part:
#                                         four of the other major (flip)
#                                         against three of it, a three-level
#                                         minor, `2S` or a pass (base).
#                                         About 90 fired a cell, so
#                                         non-inferiority at best.  Break
#                                         down by their major, by base's
#                                         call and by who bought it; report
#                                         any board that parts elsewhere.
# Queued 2026-12-24 (pueue `balancing-double-over-weak-two-american`,
# 1638400 bd/arm/vul):
#   --ns-balancing-double-over-weak-two 0 flipped to 10 on 2026-12-24 (jdh8,
#                                         b4ee66cb) and the identity MOVED
#                                         168 of 400,000
#                                         (`smoke-preempt-flips`), so
#                                         `flip` is the control here and the
#                                         flip made is read as base - flip.
#                                         The net's double of `(2x) - -` is
#                                         in both arms; expect the
#                                         advancer's first call to part:
#                                         four of a major or `3NT` (flip)
#                                         against two or three of the
#                                         major, a pass of the double, or a
#                                         three-level minor (base).  About
#                                         650 fired a cell.  Break down by
#                                         their suit, by base's call (the
#                                         leave-in apart: it was the gaining
#                                         part on the ladder, 146 boards,
#                                         +679 / +845), by our
#                                         vulnerability and by who bought
#                                         it; report any board that parts
#                                         elsewhere.
# Queued 2026-12-27 (pueue `balancing-double-over-response-american`,
# 1638400 bd/arm/vul):
#   --ns-balancing-double-over-response 0 flipped to 9 on 2026-12-27 (jdh8,
#                                         fdd918cb) and the identity MOVED
#                                         11 of 400,000
#                                         (`smoke-balancing-flips`), so
#                                         `flip` is the control here and the
#                                         flip made is read as base - flip.
#                                         The net's double of `(1m) - (1M)
#                                         - -` is in both arms; expect the
#                                         advancer's first call to part:
#                                         four of the other major (flip)
#                                         against a pass of the double (9
#                                         of the 11) or the other major at
#                                         the cheapest level (base).  About
#                                         45 fired a cell, so
#                                         non-inferiority at best.  Break
#                                         out the leave-in and trace its
#                                         hands (why a game jump becomes a
#                                         one-level penalty pass; the
#                                         flagged `AKJ3.KT93.T87.86`), then
#                                         by their suits and by who bought
#                                         it; report any board that parts
#                                         elsewhere.
#
# PRE-REGISTERED (2026-12-09, before any number is read), the rule of
# `scripts/ab-three-level-double-floor-american.sh` unchanged.  delta = 0.002 IMPs/board; plain DD is the verdict, PD the
# guard (docs/measurement.md, ship rules).
#   - 0 boards fired in any cell -> VOID for a flip whose identity moved
#     (the cell is too thin to read); for one never shown to move it is
#     the identity itself.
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
# MEASURED 2026-12-10 at 48df6a5a (pueue 40, three_level_fit 'Some(10)',
# SEED_BASE=1796846023783851018, 1638400 bd/arm/vul): INERT, not a verdict.
# 0 boards fired in every cell and all 6553600 board records are identical
# between the arms.  `bba-gen` (`arm_knobs`) assigns `three_level_fit` from
# `--ns-three-level-fit` unconditionally, so with no flag both builds ran
# `None`; the candidate's flipped default never reached the bidder.  The same
# holds for `game_level_fit`, `partner_notrump_stops` and
# `three_level_double_floor`.  `smoke-default` reads the crate default (7 of
# 400,000 moved, pueue 32).  The flip stays held; the pair is owed with a
# CLI arm.
#
# MEASURED 2026-12-10 at a4b32ce8 (pueue 45, --ns-no-four-level-minor-raise,
# SEED_BASE=1796888002591216836, 819200 bd/arm/vul), flip - base, IMPs/board:
#   vul    fired   plain DD            PD
#   none   1047    +0.0011 +-0.0002    +0.0017 +-0.0003
#   ns     1059    +0.0017 +-0.0003    +0.0026 +-0.0003
#   ew     1039    +0.0011 +-0.0002    +0.0017 +-0.0003
#   both   1054    +0.0015 +-0.0003    +0.0025 +-0.0004
# Plain win 4/4 and PD win 4/4, no cell void: the flip branch is met.  All
# 4199 divergent boards part at the knob's call, by NS: base bids 4C/4D
# where flip passes (4179), bids 3NT (17) or 4D for 4C (3).  The gain is the
# uncontested re-raise of partner's minor rebid (1m - 2m - 2NT - 3m: 1770
# boards, +1.64 plain / +2.49 PD per fired); the raise of partner's 3m
# preempt is a plain wash (1428 boards, +0.17 / +0.46; ew -23 IMPs plain);
# contested is 26 boards.  Positive in every seat in every cell.  The
# default is unchanged here; the flip awaits jdh8 (docs/ml-opt-out.md).
# FLIPPED 2026-12-10 (jdh8): the default is off and the flag is now
# --ns-four-level-minor-raise (on); a rerun of this pair reads base - flip.
#
# MEASURED 2026-12-10 at 2ff841c6 (pueue 46, --ns-three-level-fit 10,
# SEED_BASE=1796895226678138130, 1638400 bd/arm/vul), flip - base, total
# IMPs (IMPs/board +- 95%):
#   vul    fired   plain DD                    PD
#   none   17      +10 (+0.000006 +-0.000029)  -2  (-0.000001 +-0.000031)
#   ns     12      -6  (-0.000004 +-0.000023)  -20 (-0.000012 +-0.000029)
#   ew     17      +14 (+0.000009 +-0.000033)  -5  (-0.000003 +-0.000034)
#   both   12      -5  (-0.000003 +-0.000025)  -16 (-0.000010 +-0.000030)
# Non-inferior plain 4/4 and PD 4/4, no cell void, but no plain win and no
# PD win in any cell: the "anything else" branch.  The default stays None;
# the ladder win (pueue 29) ships opt-in with a row in the flip ledger.
# All 58 divergent boards (17 deals) part at the knob's call: 1NT opener,
# first seat, bids three of responder's transfer suit over their overcall
# where base passes (46) or doubles (12).  Over (2S) 24 boards -44 plain /
# -39 PD, over a three-level overcall 34 boards +57 / -4.  Too thin to
# read a class.
#
# MEASURED 2026-12-12 at 6a9f49c1 (pueue `three-level-fit-split-american`,
# --ns-three-level-fit 10 --ns-three-level-fit-not-vulnerable 9,
# SEED_BASE=1797000515839628704, 1638400 bd/arm/vul), flip - base, total
# IMPs (IMPs/board +- 95%):
#   vul    fired   plain DD                    PD
#   none   119     +79 (+0.000048 +-0.000077)  +79 (+0.000048 +-0.000083)
#   ns     10      +25 (+0.000015 +-0.000025)  -3  (-0.000002 +-0.000023)
#   ew     110     +2  (+0.000001 +-0.000089)  -4  (-0.000002 +-0.000099)
#   both   10      +63 (+0.000038 +-0.000028)  +37 (+0.000023 +-0.000026)
# Non-inferior plain 4/4 (a win only at both) and PD 4/4, no cell void: the
# "anything else" branch.  Both knobs stay None; the split ships opt-in with
# a row in the flip ledger.  All 249 divergent boards part at the knob's
# call: 1NT opener (first seat 247, second 2) bids three of responder's
# transfer suit over their overcall where base passes (116) or doubles
# (133).  Pooled none + ew: over a three-level bid replacing a pass 84
# boards +81 plain / -50 PD, replacing a double 67 boards -86 / -41; over a
# two-level bid replacing a double 66 boards +80 / +165.
#
# MEASURED 2026-12-12 at 2c757fe2 (queued as 6b793418 before signing; pueue
# `three-level-double-shape-american`, --ns-three-level-double-minor-support
# 14 --ns-three-level-double-shortness 13, SEED_BASE=1797022623115334032,
# 1638400 bd/arm/vul).  `flip` is the OLD default, so this is base - flip,
# total IMPs (IMPs/board +- 95%):
#   vul    fired   plain DD                     PD
#   none   148     +260 (+0.000159 +-0.000092)  +863 (+0.000527 +-0.000136)
#   ns     95      +454 (+0.000277 +-0.000089)  +868 (+0.000530 +-0.000131)
#   ew     153     +203 (+0.000124 +-0.000113)  +796 (+0.000486 +-0.000154)
#   both   98      +478 (+0.000292 +-0.000101)  +874 (+0.000533 +-0.000140)
# Plain win 4/4 and PD win 4/4, no cell void: the flip made on 2026-12-11
# stands on `american()`.  All 494 divergent boards part at the opener's
# takeout double of their three-level overcall after responder has acted
# (flip) against a pass (base): 490 after our 1NT, 4 after 2C - 2D (3C).
# The doubler holds 3+ cards in their suit on every board (3: 438, 4: 48,
# 5: 8), so the shortness gate alone accounts for them; responder's calls
# are transfers and give the minor-support gate nothing to count.  By their
# bid, plain / PD per fired: 3C 216 boards +1.61 / +6.46, 3D 174 +3.63 /
# +7.32, 3H 54 +3.57 / +6.44, 3S 50 +4.46 / +7.68.
#
# MEASURED 2026-12-12 at c1ebb12b + 4ea002b0's flip (pueue
# `high-level-double-american`, --ns-double-over-our-game 0
# --ns-high-level-double 0, SEED_BASE=1797064054889678338, 1638400
# bd/arm/vul).  `flip` is the OLD default, so this is base - flip, total
# IMPs (IMPs/board +- 95%):
#   vul    fired   plain DD                    PD
#   none   64      +95  (+0.000058 +-0.000069) -56 (-0.000034 +-0.000044)
#   ns     38      -19  (-0.000012 +-0.000059) -23 (-0.000014 +-0.000039)
#   ew     86      +330 (+0.000201 +-0.000104) +44 (+0.000027 +-0.000073)
#   both   44      +53  (+0.000032 +-0.000070) -42 (-0.000026 +-0.000037)
# Plain non-inferior 4/4 (a win only at ew), PD a wash, no cell void: by
# the rule's letter the "anything else" branch.  jdh8 kept 14 and 19 on
# 2026-12-12 as a recorded trade-off (thin flat pair, large ladder wins).
# All 232 divergent boards part at base's double of their live four- or
# five-level suit bid: 207 against a pass, 25 against our slam (6H 17, 6D
# 5, 6C 3) after our 4NT and their five-level sacrifice (+44 / +105).  On
# the 207 by our opening, plain / PD per board: strong 2C 131 +4.76 /
# -0.59, 1NT 58 -4.19 / -1.50, 2NT 17 +2.71 / -0.41, 1S 1.
#
# MEASURED 2026-12-13 at 729b2339 (8aa2dd6f plus the then-uncommitted,
# default-on own_suit_preemptive_jump knob; pueue 0
# `balancing-double-american`, --ns-balancing-double 0,
# SEED_BASE=1797111972337374373, 819200 bd/arm/vul).  `flip` is the OLD
# default, so this is base - flip, total IMPs (IMPs/board +- 95%):
#   vul    fired   plain DD                     PD
#   none   1232    +117 (+0.000143 +-0.000434)  +792 (+0.000967 +-0.000523)
#   ns     1117    +64  (+0.000078 +-0.000509)  +897 (+0.001095 +-0.000629)
#   ew     1155    -61  (-0.000074 +-0.000495)  +715 (+0.000873 +-0.000618)
#   both   1073    +5   (+0.000006 +-0.000551)  +995 (+0.001215 +-0.000674)
# Plain non-inferior 4/4 (a wash) with a PD win 4/4, no cell void: the
# rule's second branch, the flip made on 2026-12-12 stands on `american()`.
# All 4577 divergent boards follow our balancing double, which both arms
# make; they part on the 8-point reading.  By who parts first, plain / PD:
# advancer 3225 -528 / +5229 (first call lower 1580 +694 / +3938, a pass
# where flip doubles or redoubles 379 -483 / +776, higher 147 +32 / -312,
# later 1119 -771 / +827), doubler 1352 +653 / -1830 (second call higher
# 565 +361 / -1083).  flip reached our game where base did not on 1597
# boards (+751 / +5017 for base), the reverse on 305 (-20 / -878).  By
# their opening: 1S 1439 +862 / +2163, 1D 1170 -470 / +490, 1H 1155 -187 /
# +504, 1C 813 -80 / +242.
#
# MEASURED 2026-12-13 at 16f22882 (unsigned twin of a924a39e; pueue 2
# `own-suit-jump-american`, --ns-own-suit-preemptive-jump,
# SEED_BASE=1797149008281743407, 1638400 bd/arm/vul).  `flip` is the OLD
# default, so this is base - flip, total IMPs (IMPs/board +- 95%):
#   vul    fired   plain DD                     PD
#   none   149     +330 (+0.000201 +-0.000060)  +675  (+0.000412 +-0.000089)
#   ns     243     +669 (+0.000408 +-0.000100)  +1451 (+0.000886 +-0.000152)
#   ew     168     +431 (+0.000263 +-0.000065)  +825  (+0.000504 +-0.000096)
#   both   248     +682 (+0.000416 +-0.000101)  +1485 (+0.000906 +-0.000153)
# Plain win 4/4 and PD win 4/4, no cell void: the rule's first branch, the
# flip made on 2026-12-13 stands on `american()`.  798 of the 808 divergent
# boards part at flip's four-level leap in its own raised suit against a
# pass (base); the other 10 (5 deals, the cells share the seed) are the
# advancer of our double bidding four of its raised minor where base bids
# 3NT, -56 / -81 for base.  On the 798 by our opening, plain / PD: weak two
# 573 +1459 / +3157 (BBA passed it out on 565, acted on 8 for -23 / -6),
# one-level 225 +709 / +1360 (passed out 182 +564 / +1076, BBA reopened on
# 43 for +145 / +284).  By leap suit: 4S 341 +896 / +1839, 4H 312 +868 /
# +1815, 4D 148 +403 / +852, 4C 7 -55 / -70.
#
# MEASURED 2026-12-14 at 267d3b2b (unsigned twin of 9e12a664; pueue 0
# `high-level-double-fit-american`, --ns-no-high-level-double-fit,
# SEED_BASE=1797182950875456448, 1638400 bd/arm/vul).  `flip` is the OLD
# default, so this is base - flip, total IMPs (IMPs/board +- 95%):
#   vul    fired   plain DD                    PD
#   none   5       +0  (+0.000000 +-0.000026)  -9 (-0.000005 +-0.000024)
#   ns     2       +16 (+0.000010 +-0.000014)  +4 (+0.000002 +-0.000008)
#   ew     4       +7  (+0.000004 +-0.000028)  +0 (+0.000000 +-0.000025)
#   both   2       +14 (+0.000009 +-0.000013)  +4 (+0.000002 +-0.000005)
# Plain non-inferior 4/4 and PD non-inferior 4/4, no cell void, but no
# plain win and no PD win in any cell: by the rule's letter the "anything
# else" branch, on 13 boards (5 deals, the cells share the seed) where a
# few dozen a cell were expected.  Keep or revert is jdh8's.  All 13 part
# at the opener's suit bid over their `4H` / `4S` (base) against a double
# (flip), after responder's two- or three-level call: 11 after our 1NT and
# their overcall (4 deals), 2 after 2NT - 3H (4H) with no overcall (1
# deal), which the smoke identity did not show.  Plain / PD, pooled: over
# 4S 4 boards +39 / +25, over 4H 9 boards -2 / -26; our five-level bid 11
# boards (5D 9, 5C 2) +66 / +30, 4S over 4H after 2NT 2 boards -29 / -31;
# we played it doubled (5DX) 6 boards +60 / +33, undoubled 6 boards -27 /
# -34, they bid on to 5S doubled 1 board +4 / +0.  Too thin to read a
# class.
#
# MEASURED 2026-12-23 at 5b365957 (a worktree snapshot on 39231d9f; pueue 20
# `balancing-double-over-raise-american`, --ns-balancing-double-over-raise 0,
# SEED_BASE=1798018026226655295, 1638400 bd/arm/vul).  `flip` is the OLD
# default, so this is base - flip, total IMPs (IMPs/board +- 95%):
#   vul    fired   plain DD                     PD
#   none   57      -54  (-0.000033 +-0.000056)  +39 (+0.000024 +-0.000069)
#   ns     45      -165 (-0.000101 +-0.000074)  -90 (-0.000055 +-0.000081)
#   ew     32      -99  (-0.000060 +-0.000046)  -92 (-0.000056 +-0.000059)
#   both   14      -67  (-0.000041 +-0.000042)  -61 (-0.000037 +-0.000047)
# Plain non-inferior 4/4 but below zero at ns and ew, PD flat 4/4, no cell
# void: the "anything else" branch.  Keep or revert is jdh8's.  All 148
# boards (70 deals) part at the advancer's first call over the net's double,
# where flip bids game and base gives a king back.  By their major, plain /
# PD: 1H 88 -161 / +15, 1S 60 -224 / -219.  Flip bought it and base did not
# on 75 (-267 / -41).  The leak is the give-back, not the double.
# Breakdowns: docs/ml-opt-out/balancing-double.md.
#
# MEASURED 2026-12-26 at a3b75ffe (the queue snapshot; pueue 36
# `balancing-double-over-weak-two-american`,
# --ns-balancing-double-over-weak-two 0, SEED_BASE=1798182309945885194,
# 1638400 bd/arm/vul).  `flip` is the OLD default, so this is base - flip,
# total IMPs (IMPs/board +- 95%):
#   vul    fired   plain DD                     PD
#   none   314     +384 (+0.000234 +-0.000134)  +928 (+0.000566 +-0.000153)
#   ns     489     -697 (-0.000425 +-0.000223)  +55  (+0.000034 +-0.000248)
#   ew     245     +442 (+0.000270 +-0.000147)  +794 (+0.000485 +-0.000157)
#   both   382     -319 (-0.000195 +-0.000202)  +110 (+0.000067 +-0.000220)
# Plain a win at none and ew, a loss at ns, non-inferior at both; no cell
# void: the "anything else" branch.  Keep or revert is jdh8's.  Pooled by
# deal (703): -190 +-910 plain, +1887 +-1004 PD.  All 1430 boards part at
# the advancer's first call over the net's double of `P* (2x) - -`.  The
# plain loss is `3NT` given up for a three-level minor (207 boards,
# -769 / -658, a loss at either vulnerability); the leave-in is the gain
# (418, +789 / +1547); the major game given up for a bid is -210 / +998 on
# 805.  We not vulnerable 559 (+826 / +1722), vulnerable 871
# (-1016 / +165).  Breakdowns: docs/ml-opt-out/balancing-double.md.
#
# MEASURED 2026-12-28 at f73f29bf (the queue snapshot, a freeze of
# 5572ec21; pueue 64 `balancing-double-over-response-american`,
# --ns-balancing-double-over-response 0, SEED_BASE=1798388174386420549,
# 1638400 bd/arm/vul).  `flip` is the OLD default, so this is base - flip,
# total IMPs (IMPs/board +- 95%):
#   vul    fired   plain DD                     PD
#   none   39      +154 (+0.000094 +-0.000057)  +211 (+0.000129 +-0.000062)
#   ns     31      +170 (+0.000104 +-0.000067)  +209 (+0.000128 +-0.000071)
#   ew     33      +148 (+0.000090 +-0.000056)  +188 (+0.000115 +-0.000059)
#   both   23      +91  (+0.000056 +-0.000060)  +117 (+0.000071 +-0.000062)
# Plain a win at none, ns and ew, non-inferior at both; PD a win 4/4; no
# cell void: the rule's first branch, the flip made on 2026-12-27 stands
# on `american()`.  Pooled by deal (40): +563 +-373 plain, +725 +-394 PD.
# All 126 boards part at the advancer's first call over the net's double
# of `P* (1m) - (1M) - -`, flip jumping to four of the other major.  base
# passes the double on 56 (+176 / +278), bids at the two level on 42
# (+229 / +250), `1S` on 28 (+158 / +197).  The leave-in is the settle
# floor's defend pass (weight 135, four cards in the doubled suit), the
# next rule under the jump (145) the give-back took away; all 15 deals
# hold four cards in each major.  Breakdowns:
# docs/ml-opt-out/balancing-double.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-default-flip-american.sh RESULTS_DIR FLAG...}
shift
[ $# -gt 0 ] || { echo "usage: ab-default-flip-american.sh RESULTS_DIR FLAG..." >&2; exit 2; }
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== default-flip-american A/B start, sha=$SHA, flip=$*, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul"
    arm flip "$vul" "$@"
    diffpair flip base "$vul"
    if grep -q ': 0 fired' "$R/diff.flip.vs.base.$vul.plain.txt"; then
        log "VOID: 0 boards fired at $vul; the flip does not move american() here"
    fi
done
log "=== default-flip-american A/B done"
