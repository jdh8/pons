#!/bin/sh
# ab-strawberry-outlets.sh — Strawberry round 11: sweep the floors of
# responder's weak outlets under `1♣ (2♦♥♠)` opposite the 17+ opener
# (docs/strawberry.md §6), vs BBA on its 2/1 card, none and both.
#
# The lane is the house Transfer Lebensohl grafted from `1NT (2x)` (round 6),
# with round 7's 17+ drive and round 10's sit; rounds 8 (the three-point
# dial) and 9 (Rubinsohl) are on `park/strawberry-rubinsohl`.  Its weak
# outlets are the natural two-level suit (5 HCP) and the `2NT` relay (6 HCP),
# floored for a 15-17 `1NT`, not for an 11-14 or 17+ `1♣`.  `WEAK_OUTLETS`
# in src/bidding/strawberry.rs re-floors only those two, as `(hcp, points)`
# pairs.  Strawberry takes no knob, so each arm is a snapshot of this
# checkout with the constant set, built in a worktree under $R:
#
#   base   this checkout (`None`: natural 5 HCP, relay 6 HCP)
#   h67    natural (6, 0), relay (7, 0)   HCP floors one up
#   h78    natural (7, 0), relay (8, 0)   two up
#   p67    natural (0, 6), relay (0, 7)   the same numbers in points
#   p78    natural (0, 7), relay (0, 8)
#
#   ARMS="h67:SHA p67:SHA h78:SHA p78:SHA" BOARDS=409600 \
#       scripts/queue-ab.sh strawberry-outlets \
#       scripts/ab-strawberry-outlets.sh ab-results/strawberry-outlets
#
# Read each arm against base: the headline, then `bucket.node.ARM.VUL.txt`
# at responder's first call over the overcall (which outlet moved, and
# opener's answer), then the HCP-vs-points pair at each step.  Points >= HCP
# on every hand, so a points floor keeps more of the long-suit hands.  Verdict
# per docs/measurement.md: plain DD is the verdict, PD the guard; delta =
# 0.002 IMPs/board.  Strawberry is not the default, so nothing ships here:
# the winning floors become the constant.
#
# MEASURED 2026-12-02 (pueue 79, snapshot 70628cae; seed
# 1796154330902793103; 409,600 bd/cell).  IMPs/board none / both vs base,
# every arm non-inferior:
#
#   h67  plain -0.0002 / -0.0001  PD +0.0001 / +0.0002  fired 146 / 141
#   p67  plain +0.0002 / +0.0001  PD +0.0003 / +0.0002  fired  80 /  74
#   h78  plain -0.0004 / -0.0004  PD +0.0003 / +0.0005  fired 311 / 301
#   p78  plain -0.0003 / -0.0004  PD +0.0002 / +0.0002  fired 197 / 181
#
# A wash.  The HCP arms and p78 only pass where base bid; the lost natural
# escapes cost plain in each.  p67 alone adds outlets (long suits below the
# HCP floor): natural +31 / +14, relay +38 / +61 plain where base passed.
# p67 became WEAK_OUTLETS (jdh8, 2026-12-02).
#
# Round 12 (the Multi `2♦`, docs/strawberry.md §6) reuses the runner for
# the `2NT` ask table, the first question of docs/book-lab.md §5.  `base`
# is the checkout: the page's table (`PAGE_ASK` true in
# src/bidding/strawberry/two_diamonds.rs).  One arm, `champion`, is a
# snapshot with that constant false: the grafted house table, maximum
# first.  The runner prints `champion vs base`, so a positive figure is the
# house table gaining and the page's verdict is its negative.  Only boards
# reaching `2♦ - 2NT` can move, about one in 600: read
# `bucket.node.champion.VUL.txt` there before the headline.
#
#   ARMS="champion:SHA" BOARDS=1638400 scripts/queue-ab.sh \
#       strawberry-multi-ask \
#       scripts/ab-strawberry-outlets.sh ab-results/strawberry-multi-ask
#
# MEASURED 2026-12-12 (pueue `strawberry-multi-ask`, snapshot 31223c5e, the
# tree of 048078c1; champion 0516a319; seed 1796985605289020906; 1,638,400
# bd/cell).  champion vs base, IMPs/board none / both:
#
#   plain +0.0000 +-0.0002 / -0.0000 +-0.0003  (non-inferior both)
#   PD    -0.0003 +-0.0003 / -0.0004 +-0.0004  (loss / non-inferior)
#   contract-divergent 3275 / 3591, all under `2D - 2NT`
#
# A wash on plain, PD leaning to the page's table: the house table's
# responder bids 3NT over the 3C/3D reply where the page's signs off in 3M
# (-537 PD IMPs at none, -524 at both).  PAGE_ASK stays true; the book is
# told "no change".
#
# Round 13 (the Multi against a natural weak two, docs/strawberry.md §6)
# reuses it again.  `base` is the checkout: the Multi `2♦` and the page's
# tables.  One arm, `weak2`, is snapshot 7b4c3d6b: the same hands (4-10
# HCP, exactly six cards in a major, seats one to three) opened as a natural
# `2♥`/`2♠` over the house weak-two structure with Ogust, `2♦` unused.  The
# runner prints `weak2 vs base`, so a positive figure is the weak two gaining
# and the book's verdict is its negative.  Every divergent board parts at the
# opening: read `bucket.node.weak2.VUL.txt` by seat and major.
#
#   ARMS="weak2:7b4c3d6b0392396e42ca7e487860eaf58ed92ceb" BOARDS=1638400 \
#       scripts/queue-ab.sh strawberry-multi-ogust \
#       scripts/ab-strawberry-outlets.sh ab-results/strawberry-multi-ogust
#
# MEASURED 2026-12-14 (pueue `strawberry-multi-ogust`, base snapshot
# 5bbeff45, the tree of 83dd820e; arm 7b4c3d6b; seed 1797219316210460507;
# 1,638,400 bd/cell).  weak2 vs base, IMPs/board none / both:
#
#   plain +0.0040 +-0.0012 / +0.0060 +-0.0015  (win both)
#   PD    +0.0139 +-0.0014 / +0.0176 +-0.0018  (win both)
#   contract-divergent 34916 / 35278, all at the opening
#
# By seat and major, fired: plain / PD IMPs, none | both:
#   first  2H  11210: +1123 / +5656   | 11236: +1865 / +7653
#   first  2S  11835: +2695 / +10188  | 11956: +4430 / +12519
#   second 2H   4789: +1831 / +3139   |  4851: +1789 / +3472
#   second 2S   4977: +1471 / +3226   |  5088: +1832 / +4067
#   third  2H   1242:  -424 / +158    |  1245:   +21 / +738
#   third  2S    863:   -76 / +371    |   902:  -110 / +423
#
# The weak two beats the Multi in first and second seat on both scores;
# third seat is a wash on plain.  The bar for a book proposal (book-lab
# B4, a plain win in every cell) is met: proposed to jdh8, with the freed
# calls unpriced and the net floor's weak-two training a confound in the
# contested auctions (docs/strawberry.md §6, round 13).
#
# The split, reread the same day with DIFF_JSONL=1 (rule fixed with jdh8
# before the records were opened: a plain win in both cells where E/W pass
# throughout in both arms, seats one and two, and the proposal stands).
# IMPs/board none / both, fired:
#   uncontested, seats 1-2   plain +0.0016 +-0.0004 / +0.0025 +-0.0005
#                            PD    +0.0028 +-0.0005 / +0.0042 +-0.0007
#                            9817 / 11659: a win in both, it stands
#   contested in both arms   plain +0.0039 / +0.0033   18754 / 16048
#   BBA bids over 2D only    plain +0.0009 / +0.0010   2270 / 2926
#   BBA bids over 2M only    plain -0.0025 / -0.0009   3883 / 4403
#
# Round 14 (Muiderberg beside the Multi, docs/strawberry.md §6) reuses it
# once more.  `base` is the checkout: the Multi `2♦` plus Muiderberg
# `2♥`/`2♠` (`strawberry::muiderberg`).  Two arms: `multi` is cc2154cf, main
# just before Muiderberg (those hands pass), and `weak2` is 5a1d74e9, round
# 13's snapshot rebased onto it (natural weak twos with Ogust, no
# Muiderberg).  `multi vs base` negated is Muiderberg's worth; `weak2 vs
# base` decides round 13's proposal: it stands on a plain win in both cells,
# is withdrawn on a plain loss in both, else inconclusive (fixed with jdh8,
# 2026-12-14).  Read `bucket.node.ARM.VUL.txt` at the opening first.
#
#   ARMS="multi:cc2154cf weak2:5a1d74e9" BOARDS=1638400 \
#       scripts/queue-ab.sh strawberry-muiderberg \
#       scripts/ab-strawberry-outlets.sh ab-results/strawberry-muiderberg
#
# MEASURED 2026-12-15 (pueue `strawberry-muiderberg`, base snapshot
# 8827ac13, the unsigned twin of 75bfcf1b; seed 1797256757500884859;
# 1,638,400 bd/cell).  IMPs/board none / both:
#
#   multi vs base  plain -0.0271 +-0.0015 / -0.0257 +-0.0020  (loss both)
#                  PD    -0.0104 +-0.0018 / +0.0059 +-0.0023  (loss / win)
#                  contract-divergent 51739 / 52415
#   weak2 vs base  plain -0.0201 +-0.0020 / -0.0196 +-0.0025  (loss both)
#                  PD    +0.0050 +-0.0023 / +0.0225 +-0.0029  (win both)
#                  contract-divergent 86488 / 87600
#
# Muiderberg's worth (multi vs base negated) by seat and major, fired:
# plain / PD IMPs, none | both:
#   first  2H  16924: +16252 / +5907  | 17030: +15331 / -2510
#   first  2S  17342: +16055 / +5232  | 17621: +15097 / -6173
#   second 2H   7041:  +4442 / +1452  |  7164:  +3913 / -1486
#   second 2S   7179:  +4440 / +1439  |  7319:  +4468 / -1582
#   third  2H   1875:  +1969 / +1882  |  1903:  +1917 / +1292
#   third  2S   1190:  +1222 / +1119  |  1188:  +1227 / +768
#
# Muiderberg wins plain in every seat, major and cell; its vulnerable PD
# loss sits in seats one and two.  base beats weak2 on plain in both cells:
# round 13's weak-two proposal is withdrawn.  The six-card hands inside
# weak2 still favour the weak two (+11459 / +9987 plain), a quarter of what
# Muiderberg is worth.  Limit: the card was unchanged (WJ header), BBA's
# reading of our 2M unchecked.
#
# Round 14b (Muiderberg disclosed, docs/strawberry.md §6) reruns round 14
# with one change.  A probe found BBA reads our `2♥`/`2♠` as `Not defined`
# (0-37 points, any shape) under Strawberry's card, and doubles it far less
# than a natural weak two.  Arm `told` is 38fbc410
# (`park/strawberry-muiderberg-told`): round 14's base with the card row
# `Polish two suiters` on, which BBA reads as 5-10 with 5+ in the major.
# `BASE_ARM=told` makes it the control in place of the checkout, which is not
# generated; `multi` and `weak2` are round 14's arms.  `multi vs told` negated
# is Muiderberg's worth once disclosed; `weak2 vs told` is read by round 14's
# rule.  Fresh seed, so the six-card slice inside `weak2` is also a third
# estimate beside rounds 13 and 14 (+0.0040 and +0.0070 plain at none).
#
#   ARMS="told:38fbc410 multi:cc2154cf weak2:5a1d74e9" BASE_ARM=told \
#       DIFF_JSONL=1 BOARDS=1638400 \
#       scripts/queue-ab.sh strawberry-muiderberg-told \
#       scripts/ab-strawberry-outlets.sh ab-results/strawberry-muiderberg-told
#
# MEASURED 2026-12-15 (pueue `strawberry-muiderberg-told`, control `told`
# 38fbc410; seed 1797307782841678783; 1,638,400 bd/cell).  IMPs/board
# none / both:
#
#   multi vs told  plain -0.0147 +-0.0015 / -0.0114 +-0.0020  (loss both)
#                  PD    +0.0001 +-0.0018 / +0.0151 +-0.0023  (non-inf / win)
#                  contract-divergent 52107 / 52800
#   weak2 vs told  plain -0.0096 +-0.0020 / -0.0049 +-0.0025  (loss both)
#                  PD    +0.0148 +-0.0023 / +0.0330 +-0.0029  (win both)
#                  contract-divergent 87196 / 88388
#
# Muiderberg's disclosed worth (multi vs told negated) by seat and major,
# fired: plain / PD IMPs, none | both:
#   first  2H  17065: +7716 / -668   | 17211: +5823 / -8615
#   first  2S  17173: +9034 / +2     | 17400: +6447 / -10785
#   second 2H   7242: +2238 / -1023  |  7301: +1414 / -3522
#   second 2S   7308: +2290 / -552   |  7535: +1799 / -3596
#   third  2H   1931: +1603 / +1142  |  1965: +1657 / +729
#   third  2S   1168: +1036 / +816   |  1178: +1124 / +725
#
# Disclosed, Muiderberg keeps 54% / 44% of round 14's plain gain and still
# wins plain in every seat, major and cell; BBA's direct double is back
# (12.6% / 13.3% at none, 16.1 HCP).  told beats weak2 on plain in both
# cells: the withdrawal of round 13's proposal is confirmed and this read
# replaces round 14's.  Six-card slice inside weak2, per board dealt:
# plain +0.0051 +-0.0012 / +0.0063 +-0.0016 (35096 / 35593 boards), the
# third estimate between round 13's +0.0040 and round 14's +0.0070.  The
# card row is not on main: jdh8's decision.
#
# Round 15 (the club invitation over the Polish `1♣`, docs/strawberry.md §6)
# reuses it once more.  `base` is the checkout: the page's `1♣ - 3♣`
# invitation (`ClubInvite::Direct` in src/bidding/strawberry/one_club.rs),
# with opener's answers to `3♣`, `2♠!` and `1♦ - 2♣ - 2♦` authored.  Four
# arms: `prior` is 8827ac13 (signed since as 75bfcf1b), main before the
# round, so `prior vs base` negated is the worth of those answers; `negative`, `twospades` and `minors`
# are the checkout with `CLUB_INVITE` set to `Negative` (`3♣` constructive,
# the invitation through `1♦!`), to `TwoSpades` (`3♣` constructive, `2♠!`
# either minor) and to `BothMinors` (`3♣` constructive, `2♠!` both minors,
# each one-minor invitation through `1♦!`).  A positive `ARM vs base` is the
# alternative gaining on the page.  About one board in 500 can move, more
# under `minors`: read `bucket.node.ARM.VUL.txt` at responder's first call
# before the headline.
#
#   ARMS="prior:8827ac13 negative:2d4989a9 twospades:9735049e minors:09c483cc" \
#       BOARDS=1638400 \
#       scripts/queue-ab.sh strawberry-club-invite \
#       scripts/ab-strawberry-outlets.sh ab-results/strawberry-club-invite
#
# MEASURED 2026-12-15 (pueue `strawberry-club-invite`, base snapshot
# a1c99277, the tree of 59a261f7; seed 1797290617227823909; 1,638,400
# bd/cell).  ARM vs base, IMPs/board none / both:
#
#   prior      plain +0.0001 +-0.0002 / +0.0002 +-0.0003  (non-inferior both)
#              PD    +0.0007 +-0.0003 / +0.0008 +-0.0004  (win both)
#              contract-divergent 1393 / 1439
#   negative   plain +0.0001 +-0.0002 / +0.0002 +-0.0002  (non-inferior both)
#              PD    +0.0002 +-0.0002 / +0.0002 +-0.0003  (win / non-inferior)
#              contract-divergent 623 / 631
#   twospades  plain +0.0001 +-0.0001 / +0.0002 +-0.0002  (non-inferior both)
#              PD    +0.0002 +-0.0002 / +0.0001 +-0.0002  (non-inferior both)
#              contract-divergent 839 / 863
#   minors     plain +0.0003 +-0.0003 / +0.0004 +-0.0004  (win both)
#              PD    +0.0003 +-0.0004 / +0.0002 +-0.0005  (non-inferior both)
#              contract-divergent 2581 / 2639
#
# Only `minors` wins plain in both cells (B4 met, thinly; the change is
# jdh8's to take).  Where prior signs off and base bids the new `3NT`
# (23 combined HCP, no stopper check), prior gains +517 / +1497 plain / PD
# IMPs on 482 boards at none and +690 / +1849 on 495 at both: the shared
# accept rule is too light, and opener passing `3♣` instead of bidding that
# `3NT` is the whole plain gain of `negative` and `twospades` (+212 of +210,
# +282 of +291) and a quarter of `minors`'.  Split by hand class:
# docs/strawberry.md §6, round 15.
#
# Round 16 (opener's accept threshold over a six-card-minor invitation,
# docs/strawberry.md §6) reuses it.  `base` is the checkout, `ACCEPT = 23`
# in src/bidding/strawberry/one_club.rs; `a24` and `a25` are the checkout
# with only that constant changed.  STEPS adds the diff `a25 vs a24`.
# PRE-REGISTERED (jdh8, 2026-12-15): an arm replaces 23 only on a plain win
# in both cells; `a24` unless `a25 vs a24` also wins plain in both, then 25;
# neither -> 23 stays and a stopper check is the next proposal.  Read
# `bucket.node.ARM.VUL.txt` at opener's answer to `1♣ - 3♣` and `1♣ - 2♠`
# before the headline.
#
#   ARMS="a24:SHA a25:SHA" STEPS="a25:a24" BOARDS=1638400 \
#       scripts/queue-ab.sh strawberry-accept \
#       scripts/ab-strawberry-outlets.sh ab-results/strawberry-accept
#
# MEASURED 2026-12-15 (pueue `strawberry-accept`, base snapshot 24d80eaf,
# a24 26acbe6b, a25 ee949b29; seed 1797329462930818499; 1,638,400
# bd/cell).  IMPs/board none / both:
#
#   a24 vs base  plain +0.0003 +-0.0001 / +0.0003 +-0.0002  (win both)
#                PD    +0.0007 +-0.0002 / +0.0008 +-0.0002  (win both)
#                contract-divergent 350 / 366
#   a25 vs base  plain +0.0003 +-0.0002 / +0.0002 +-0.0003  (win / non-inf)
#                PD    +0.0010 +-0.0002 / +0.0010 +-0.0003  (win both)
#                contract-divergent 609 / 633
#   a25 vs a24   plain -0.0000 +-0.0001 / -0.0001 +-0.0002  (non-inf both)
#                PD    +0.0003 +-0.0002 / +0.0002 +-0.0002  (win both)
#                contract-divergent 259 / 267
#
# a24 wins plain in both cells and a25 vs a24 in neither: by the rule 24
# replaces 23.  Every a24 board is a `3NT` base bid and a24 does not (pass
# over `3C`, `3D` over `2S`), all four nodes up on both scores.  a25 also
# drops the forcing `3M` at 23-24 combined: -112 / -156 plain on 42 / 44
# boards.  PD prefers 25 by +0.0003 / +0.0002, recorded.
#
# Round 17 (round 15's rerun and the floor of the constructive `1♣ - 3♣`,
# docs/strawberry.md §6) reuses it.  `base` is the checkout at cb93446b:
# the page (`CLUB_INVITE = Direct`) over round 16's `ACCEPT = 24`.  Five
# arms, each that tree with only constants in
# src/bidding/strawberry/one_club.rs changed (refs/ab/strawberry-club-floor-*):
# `negative` and `minors` are round 15's (`CLUB_INVITE` = `Negative`,
# `BothMinors`; `CONSTRUCTIVE = 7`); `m5`, `m6`, `m8` are `BothMinors` with
# `CONSTRUCTIVE` = 5, 6, 8, in points.  STEPS adds the adjacent floor diffs.
# `ARM vs base` is read by book-lab B4.  The floor rule is the agent's
# proposal, for jdh8 to confirm before the read: the floor moves a step only
# when that step wins plain in both cells (6 on `m6 vs minors`, 5 only if
# `m5 vs m6` wins too, 8 on `m8 vs minors`, else 7 stays).  Read
# `bucket.node.ARM.VUL.txt` at responder's first call before the headline;
# for a step, run `ab-dump-bucket` on its two arm directories by hand.
#
#   ARMS="negative:a904a0ea minors:3223f7ac m5:3cf62eb0 m6:1c98e56a m8:33ada823" \
#       STEPS="m6:minors m5:m6 m8:minors" DIFF_JSONL=1 BOARDS=1638400 \
#       scripts/queue-ab.sh strawberry-club-floor \
#       scripts/ab-strawberry-outlets.sh ab-results/strawberry-club-floor
#
# MEASURED 2026-12-16 (pueue `strawberry-club-floor`, snapshot fce647b5,
# base the tree of cb93446b; seed 1797347132278792545; 1,638,400 bd/cell).
# IMPs/board none / both:
#
#   negative vs base  plain -0.0001 +-0.0002 / -0.0000 +-0.0002  (non-inf both)
#                     PD    -0.0001 +-0.0002 / -0.0001 +-0.0003  (non-inf both)
#                     contract-divergent 583 / 622
#   minors vs base    plain +0.0002 +-0.0003 / +0.0002 +-0.0004  (non-inf both)
#                     PD    +0.0002 +-0.0003 / +0.0001 +-0.0004  (non-inf both)
#                     contract-divergent 2746 / 2852
#   m5 vs base        plain +0.0002 +-0.0003 / -0.0000 +-0.0004  (non-inf both)
#   m6 vs base        plain +0.0003 +-0.0003 / +0.0002 +-0.0004  (non-inf both)
#   m8 vs base        plain +0.0003 +-0.0003 / +0.0003 +-0.0004  (win / non-inf)
#   m6 vs minors      plain +0.0000 +-0.0001 / -0.0000 +-0.0001  (non-inf both)
#                     PD    +0.0001 +-0.0001 / +0.0000 +-0.0002  (non-inf both)
#   m5 vs m6          plain -0.0001 +-0.0001 / -0.0002 +-0.0001  (non-inf / loss)
#                     PD    -0.0000 +-0.0001 / -0.0001 +-0.0002  (non-inf both)
#   m8 vs minors      plain +0.0001 +-0.0001 / +0.0001 +-0.0001  (win / non-inf)
#                     PD    +0.0002 +-0.0001 / +0.0002 +-0.0001  (win both)
#
# No arm wins plain in both cells over `ACCEPT = 24`: B4 is not met and
# round 15's `minors` proposal is withdrawn (+347 / +299 plain IMPs, down
# from +506 / +648).  No floor step wins plain in both cells either: by the
# proposed rule (never confirmed by jdh8) 7 stays.  The steps are confounded:
# opener counts responder at the floor, so each step also moves the forcing
# `3M` by one HCP on every `3C` hand, and that is most of `m8 vs minors`
# (+118 / +165 plain on 28 boards) and of the `m5`, `m6` losses.  Split by
# class: docs/strawberry.md section 6, round 17.
#
# Round 18 (opener's forcing `3M` over the constructive `1♣ - 3♣`,
# docs/strawberry.md §6) reuses it.  `base` is the checkout, the page.  Four
# arms, snapshots with only constants in src/bidding/strawberry/one_club.rs
# changed (refs/ab/strawberry-major-force-*): `minors` is round 17's
# (`BothMinors`, `CONSTRUCTIVE = 7`); `any` adds `ANY_MAJOR_FORCES = true`
# (the `3M` on any five-card major: every such opener is in the strong leg);
# `m6any` and `m8any` are `any` with `CONSTRUCTIVE` = 6 and 8, the floor
# steps with the `3M` held fixed.  The rule (version 2, docs/strawberry.md
# §6, round 18) is PRE-REGISTERED (jdh8 confirmed it 2026-12-16, before the
# read); the cells share deals, so "both cells" is one test read twice.  The
# constant flips unless `any vs minors` loses plain (a wash flips it, as the
# simpler rule); the floor moves a step only when the mean plain IMPs per
# first-call board, averaged over the cells, excludes 0 for that step; then
# the arm those two pick is read against `base` by book-lab B4.  `any vs minors`
# should move about 30 boards a cell, all at opener's answer to `3♣`: check
# the node split of the jsonl before the headline.
#
#   ARMS="minors:SHA any:SHA m6any:SHA m8any:SHA" \
#       STEPS="any:minors m6any:any m8any:any" DIFF_JSONL=1 BOARDS=1638400 \
#       scripts/queue-ab.sh strawberry-major-force \
#       scripts/ab-strawberry-outlets.sh ab-results/strawberry-major-force
#
# MEASURED 2026-12-16 (pueue `strawberry-major-force`, snapshot 1430d155,
# base the checkout; seed 1797386697631271898; 1,638,400 bd/cell).
# IMPs/board none / both:
#
#   any vs minors     plain +0.0000 +-0.0001 / +0.0000 +-0.0001  (non-inf both)
#                     PD    -0.0000 +-0.0001 / -0.0000 +-0.0001  (non-inf both)
#                     contract-divergent 52 / 53, +45 / +43 plain IMPs
#   m6any vs any      plain +0.0000 +-0.0001 / +0.0001 +-0.0001  (non-inf both)
#                     PD    -0.0001 +-0.0001 / -0.0000 +-0.0001  (non-inf both)
#   m8any vs any      plain -0.0001 +-0.0001 / -0.0001 +-0.0001  (loss both)
#                     PD    -0.0000 +-0.0001 / -0.0001 +-0.0001  (non-inf both)
#   minors vs base    plain +0.0002 +-0.0003 / +0.0001 +-0.0004  (non-inf both)
#   any vs base       plain +0.0002 +-0.0003 / +0.0002 +-0.0004  (non-inf both)
#                     PD    +0.0002 +-0.0003 / +0.0000 +-0.0004  (non-inf both)
#
# Read-first check passes: all 52 / 53 boards of `any vs minors` part at
# opener's answer to `3C`, five-card major, 15 or 16 HCP.  (1) A wash with a
# positive estimate (+0.83 plain IMPs a deal, t = 0.75): by the rule
# `ANY_MAJOR_FORCES` becomes `true`, jdh8's flip.  (2) Per first-call deal,
# cells averaged: 7 to 6 +0.44 (95% -0.58 to +1.46), 7 to 8 -1.20 (-2.20 to
# -0.19).  7 stays; DD rejects 8 and cannot separate 6 from 7.  (3) `any` at
# floor 7 does not win plain vs `base`: B4 not met, the page unchanged.
# `minors vs base` pooled with round 17 (3,276,800 bd/cell): plain
# +0.00020 +-0.00021 / +0.00016 +-0.00027.  docs/strawberry.md section 6,
# round 18.
#
# Round 19 (the club-led `1♣ - 2♠!`, docs/strawberry.md §6) reuses it.
# `base` is the checkout, the page.  Two arms, snapshots with only
# `CLUB_INVITE` changed (refs/ab/strawberry-club-led-*): `clubled` is
# `ClubLed` (constructive `3♣` 7-10; `2♠!` the invitation with six clubs or
# with five and a short suit, declined by `3♣` on three clubs and `2NT` on
# fewer; the diamond-led invitations through `1♦!`); `minors` is
# `BothMinors`, round 18's `any`.  `clubled vs base` is read by book-lab B4;
# `clubled vs minors` (STEPS) is an estimate, not a verdict; the rule is
# PRE-REGISTERED (jdh8 confirmed it 2026-12-18, before the read).  Read
# `bucket.node.clubled.VUL.txt` at responder's first call before the
# headline.
#
#   ARMS="clubled:SHA minors:SHA" STEPS="clubled:minors" DIFF_JSONL=1 \
#       BOARDS=1638400 scripts/queue-ab.sh strawberry-club-led \
#       scripts/ab-strawberry-outlets.sh ab-results/strawberry-club-led
#
# MEASURED 2026-12-18 (pueue 14 `strawberry-club-led`, snapshot 87357997;
# clubled bc9a75ed, minors 571be301; seed 1797560096261334325; 1,638,400
# bd/cell).  IMPs/board none / both, +- 95%:
#
#   clubled vs base    plain +0.00024 +-0.00026 / +0.00037 +-0.00032
#                      (non-inferior / win)   PD +0.00018 / +0.00031
#   clubled vs minors  plain -0.00001 +-0.00020 / +0.00011 +-0.00026
#   minors vs base     plain +0.00027 +-0.00030 / +0.00029 +-0.00038
#                      pooled with round 18: +0.00024 +-0.00021 /
#                      +0.00022 +-0.00026
#
# B4 needs a plain win in both cells: not met, the page is told "no
# change", the configuration is unproven.  No class is separated from zero;
# the six-diamond route is flat on plain, the club classes carry the gain.
#
# Round 19b replicates `clubled vs base` alone on a fresh seed, to pool with
# round 19 (docs/strawberry.md §6; the rule is the agent's proposal, jdh8
# may replace it before the read).
#
#   ARMS="clubled:SHA" DIFF_JSONL=1 BOARDS=1638400 scripts/queue-ab.sh \
#       strawberry-club-led-2 \
#       scripts/ab-strawberry-outlets.sh ab-results/strawberry-club-led-2
#
# MEASURED 2026-12-19 (pueue 1 `strawberry-club-led-2`, snapshot 0965d3b0;
# clubled 939692ac; seed 1797586523890253573; 1,638,400 bd/cell).
# IMPs/board none / both, +- 95%:
#
#   clubled vs base    plain +0.00000 +-0.00025 / +0.00002 +-0.00031
#                      (non-inferior / non-inferior)
#                      PD -0.00004 / -0.00002
#   pooled with round 19 (3,276,800 bd/cell, 0 shared deals):
#                      plain +0.00012 +-0.00018 / +0.00020 +-0.00022
#                      PD +0.00007 / +0.00015
#
# Round 19's win at both did not replicate; the pool wins in neither cell,
# so B4 is not met, the page is told "no change", the configuration is
# unproven.
#
# Resumable; SEED_BASE persists in $R/seed.  Iron rule: do NOT rebuild
# binaries while this runs.
R=${1:?usage: ab-strawberry-outlets.sh RESULTS_DIR}
: "${ARMS:?ARMS=\"name:sha ...\"}"
SHOW=${SHOW:-40}
BUILD_EXTRA='--example ab-dump-bucket'
VULS=${VULS:-none both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

mkdir -p "$R/bin"
for a in $ARMS; do
    name=${a%%:*}; sha=${a#*:}
    out="$R/bin/$name"
    [ -x "$out" ] && continue
    wt="$R/wt-$name"
    [ -d "$wt" ] || git worktree add --detach "$wt" "$sha" >>"$R/log" 2>&1
    log "build arm $name from $sha in $wt"
    (cd "$wt" && cargo build --release --features serde --example bba-gen) >>"$R/log" 2>&1 \
        || { log "FAILED to build arm $name"; exit 1; }
    cp "$wt/target/release/examples/bba-gen" "$out"
done

log "=== strawberry-outlets start, sha=$SHA, arms=$ARMS, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
# BASE_ARM names the control among ARMS (list it first); unset, the control
# is `base`, this checkout.
BASE=${BASE_ARM:-base}
for vul in $VULS; do
    [ -n "${BASE_ARM:-}" ] || arm base "$vul" --our-floor strawberry
    for a in $ARMS; do
        name=${a%%:*}
        # Subshell: bash-as-sh keeps a prefix assignment past a function call.
        (BBA_GEN=$(realpath "$R/bin/$name") arm "$name" "$vul" --our-floor strawberry)
        [ "$name" = "$BASE" ] && continue
        diffpair "$name" "$BASE" "$vul"
        target/release/examples/ab-dump-bucket "$R/$name-$vul" "$R/$BASE-$vul" \
            --by node --top 200 >"$R/bucket.node.$name.$vul.txt"
    done
    # STEPS="on:off ..." also diffs one arm against another.
    for s in ${STEPS:-}; do
        diffpair "${s%%:*}" "${s#*:}" "$vul"
    done
done
log "=== strawberry-outlets done"
