#!/bin/sh
# ab-strawberry-lanes.sh — price one round of authoring under the Polish 1♣
# (docs/strawberry.md §6).  No knob (Strawberry takes none), so the round is
# two binaries on one seed, vs BBA on its 2/1 card, each arm's own card
# generated from its system:
#
#   advanced    the shipped default, `american` (this checkout)
#   before      `--our-floor strawberry` built at BEFORE_SHA, in a worktree
#               under $R and copied to $R/bin before any arm
#   strawberry  `--our-floor strawberry`, this checkout
#
# `strawberry vs before` prices the round and `--by node` files each board at
# the lane that moved it; `strawberry vs advanced` says where the system
# stands.  `american` is byte-identical across the round (`smoke-default`),
# so the `advanced` arm serves both.
#
# Round 2 (BEFORE_SHA d6552f49): the house XYZ borrowed under `1♣ - 1M - 1NT`,
# the `2♣!` puppet over `1♣ - 1♥ - 1♠`, the house 2NT structure under
# `1♣ - 1♦ - 2♦!`, responder's placement over `1♣ - 1♦ - 2M`, and opener's
# rebid over `1♣ - 3♦!` (a passed hand's `3♦` no longer forced to `3NT`).
# The five lanes cost −2,184 plain IMPs of −13,117 in the none cell of the
# first run (pueue 43, re-sliced by Strawberry's own auction).
#
#   BOARDS=409600 scripts/queue-ab.sh strawberry-lanes \
#       scripts/ab-strawberry-lanes.sh ab-results/strawberry-lanes
#
# MEASURED 2026-11-28 (pueue 50, snapshot 5b735e33 = tree of 409cbeb6; seed
# 1795863219272875748; 409,600 bd/cell).  IMPs/board none / both:
#
#   strawberry vs before    plain +0.0109 / +0.0146  PD +0.0110 / +0.0151  (win)
#                           fired 1.07% / 1.13%; every lane wins both cells
#   strawberry vs advanced  plain -0.0475 / -0.0661  PD -0.0739 / -0.0828
#
# Lane split and what now leads the loss: docs/strawberry.md §6.
#
# Round 3 (BEFORE_SHA 9d2b7122): the contested 1♣ (`strawberry::competition`,
# docs/strawberry.md §5 item 3) — the Cachalot transfers over their double
# and one-level overcall with opener's rebids and the tails below them, and
# systems on over their natural 2♣.  Of 138,964 1♣ openings in round 2's
# none cell they double or overcall at the one level on 28.5% and bid 2♣ on
# 2.3%.
#
#   BOARDS=409600 scripts/queue-ab.sh strawberry-competition \
#       scripts/ab-strawberry-lanes.sh ab-results/strawberry-competition
#
# MEASURED 2026-11-29 (pueue 54, snapshot ac009d0f on 9d2b7122; seed
# 1795893445672956072; 409,600 bd/cell).  IMPs/board none / both:
#
#   strawberry vs before    plain +0.0168 / +0.0172  PD +0.0188 / +0.0156  (win)
#                           fired 2.92% / 2.91%
#   strawberry vs advanced  plain -0.0339 / -0.0530  PD -0.0570 / -0.0695
#
# By lane (`--by lane`, plain none / both): (1♦) +2,765 / +2,621, (1♥)
# +1,902 / +2,016, (1♠) +861 / +1,618, (2♣) +1,316 / +778 (PD -133 both),
# (X) +46 / +18, a wash (PD -46 / -150): its weak responder passes where
# the floor bid a natural 1M, and 1♣ (X) is passed out on 146 / 154 boards
# against 102 / 107 before; opener's escape there is the floor's.
#
# Round 4 (BEFORE_SHA 7c97d0e5): systems on over the 18–20 `1NT` rebid
# (`1♣ - 1♦ - 1NT`, docs/strawberry.md S7), a table of Strawberry's own:
# Stayman and the major transfers for the 0–6 hand, `3NT` from 6 with no
# major, `6NT` on the balanced 16+, and both hands' calls below them.  One
# lane, about 0.5% of boards: read `bucket.node.*.txt`, not the headline.
#
#   BOARDS=409600 scripts/queue-ab.sh strawberry-strong-notrump \
#       scripts/ab-strawberry-lanes.sh ab-results/strawberry-strong-notrump
#
# MEASURED 2026-11-30 (pueue 58, snapshot 11976500 = tree of 26cea56e; seed
# 1795947758612247320; 409,600 bd/cell).  IMPs/board none / both:
#
#   strawberry vs before    plain +0.0013 / +0.0025  PD +0.0003 / +0.0015  (win)
#                           fired 0.23% / 0.23%, all at 1♣ - 1♦ - 1NT
#   strawberry vs advanced  plain -0.0324 / -0.0435  PD -0.0570 / -0.0595
#
# Round 5 (BEFORE_SHA 99129424): opener's escape over `1♣ (X) - -` (R40,
# `escape_over_double`), from round 3's trace of the (X) lane.  About 150
# boards a cell: read `bucket.node.*.txt` at `1♣ X - -`.
#
#   BEFORE_SHA=99129424 BOARDS=409600 scripts/queue-ab.sh strawberry-double-escape \
#       scripts/ab-strawberry-lanes.sh ab-results/strawberry-double-escape
#
# MEASURED 2026-11-30 (pueue 60, commit f1039578; seed 1795976308001029704;
# 409,600 bd/cell).  IMPs/board none / both:
#
#   strawberry vs before    plain +0.0009 / +0.0012  PD +0.0008 / +0.0011  (win)
#                           fired 60 / 62 boards; 1♦ on three over the
#                           floor's pass +259 / +349 plain
#   strawberry vs advanced  plain -0.0259 / -0.0321  PD -0.0514 / -0.0503
#
# Round 6 (BEFORE_SHA a4edfb89): their weak jump over our `1♣` (`(2♦)`,
# `(2♥)`, `(2♠)`, R41), the house Transfer Lebensohl grafted from `1NT (2x)`
# as it stands, its gates figured for 15–17.  The `(2♦)` leg is the natural
# one although BBA's `1NT (2♦)` is read as a Multi.  About 6% of our `1♣`
# openings: read `bucket.node.*.txt` by overcall before the headline.
#
#   BOARDS=409600 scripts/queue-ab.sh strawberry-weak-jumps \
#       scripts/ab-strawberry-lanes.sh ab-results/strawberry-weak-jumps
#
# MEASURED 2026-11-30 (pueue 66, 0f9f1654; seed 1796029233381165479;
# 409,600 bd/cell).  IMPs/board none / both:
#
#   strawberry vs before    plain +0.0013 / +0.0027  PD +0.0006 / +0.0012
#                           (non-inferior / win); fired 0.62% / 0.58%;
#                           responder's X +346 / +637 plain, the 2NT relay
#                           -221 / -575
#   strawberry vs advanced  plain -0.0293 / -0.0461  PD -0.0554 / -0.0633
#
# Round 7 (BEFORE_SHA 0f9f1654): the strong opener's game drive over the
# same weak jumps (R42).  A 17+ opener no longer passes responder's natural
# `2M`, the relay's forced `3♣` or a partscore run from the double.  A small
# surface: read the three overcall nodes per fired board.
#
#   BEFORE_SHA=0f9f1654 BOARDS=409600 scripts/queue-ab.sh \
#       strawberry-weak-jump-drive \
#       scripts/ab-strawberry-lanes.sh ab-results/strawberry-weak-jump-drive
#
# MEASURED 2026-12-01 (pueue 67, snapshot b2ca68c6 = tree of 3bcb015e; seed
# 1796036952440903603; 409,600 bd/cell).  IMPs/board none / both:
#
#   strawberry vs before    plain +0.0005 / +0.0008  PD +0.0003 / +0.0005
#                           (non-inferior / win); fired 0.07% / 0.07%;
#                           the relay break +262 / +386 plain, 3NT over
#                           (2♥/2♠) X where before sat -144 / -212
#   strawberry vs advanced  plain -0.0257 / -0.0357  PD -0.0535 / -0.0587
#
# Round 8 (BEFORE_SHA fbb10dd9): the borrowed lane three points up.  The
# house `1NT (2x)` tables are grafted with the strength dial at 3 (opener's
# points measure three more, responder's three fewer), so the transfers ask
# 12+, the weak outlets reach 11, and the natural floor is 8 HCP.  Round 7's
# 17+ nodes are Strawberry's own and stay as they were.  Same surface as
# round 6: read `bucket.node.*.txt` by overcall and by responder's call.
#
#   BEFORE_SHA=fbb10dd9 BOARDS=409600 scripts/queue-ab.sh \
#       strawberry-weak-jump-shift \
#       scripts/ab-strawberry-lanes.sh ab-results/strawberry-weak-jump-shift
#
# MEASURED 2026-12-01 (pueue 72, snapshot 4efd7dac on fbb10dd9; seed
# 1796086467136472242; 409,600 bd/cell).  IMPs/board none / both:
#
#   strawberry vs before    plain -0.0006 / -0.0002  PD +0.0017 / +0.0027
#                           (non-inferior / non-inferior; PD win); fired
#                           0.43% / 0.41%; the 2NT relay -183 / -253 plain,
#                           responder's extra passes -134 / +258
#   strawberry vs advanced  plain -0.0281 / -0.0407  PD -0.0552 / -0.0603
#
# Round 9 (BEFORE_SHA fbb10dd9): Rubinsohl (R41, polish.club `1NT (2x)`) as
# exact nodes over round 8's graft, two arms on one seed: `weak` (the any-
# strength transfers on a six-card suit from 6 HCP) and `strong` (11+ only).
# Pre-seed both result dirs with one SEED_BASE, then:
#
#   BEFORE_SHA=fbb10dd9 BOARDS=409600 scripts/queue-ab.sh \
#       strawberry-rubinsohl-weak \
#       scripts/ab-strawberry-lanes.sh ab-results/strawberry-rubinsohl-weak
#   (and `strong` from a snapshot with `WEAK_TRANSFER_HCP = None`)
#
# MEASURED 2026-12-01 (pueue 73 weak, snapshot a325d797; seed
# 1796056224728854153; 409,600 bd/cell).  IMPs/board none / both:
#
#   weak vs before          plain -0.0020 / -0.0016  PD +0.0021 / +0.0034
#                           (loss / loss; PD win); fired 0.35% / 0.33%
#   weak vs advanced        plain -0.0245 / -0.0369  PD -0.0471 / -0.0538
#
# MEASURED 2026-12-01 (pueue 74 strong, snapshot 00d82e6a; same seed):
#
#   strong vs before        plain -0.0020 / -0.0012  PD +0.0025 / +0.0043
#                           (loss / inconclusive; PD win); fired 0.35% / 0.34%
#   strong vs advanced      plain -0.0245 / -0.0365  PD -0.0467 / -0.0529
#
# Paired, strong - weak: +14 / +177 plain IMPs.  Both lose to round 6 on
# the floor's pass after opener's completion (1♣ (2♠) 3♦! - 3♥).
#
# Round 10 (BEFORE_SHA 2f8b7fac): round 7's drive over the double, the sit.
# Over `1♣ (2♥/2♠) X -` the 17+ opener sits on two or more of their major
# and bids `3NT` only shorter (with a stopper); `(2♦)` is unchanged.  Round 7
# lost -144 / -212 plain on exactly these `3NT`s.  About 120 boards in two
# cells: read `bucket.node.*.txt` at `1♣ (2M) X -`.
#
#   BEFORE_SHA=2f8b7fac BOARDS=409600 scripts/queue-ab.sh \
#       strawberry-double-sit \
#       scripts/ab-strawberry-lanes.sh ab-results/strawberry-double-sit
#
# MEASURED 2026-12-01 (pueue 76, snapshot e333a4a3; seed
# 1796118312632016540; 409,600 bd/cell).  IMPs/board none / both:
#
#   strawberry vs before    plain +0.0002 / +0.0003  PD +0.0005 / +0.0005
#                           (non-inferior / win; PD win); fired 0.03% / 0.02%
#   strawberry vs advanced  plain -0.0277 / -0.0354  PD -0.0502 / -0.0549
#
# Every divergent board is opener's sit at 1♣ (2♥/2♠) X -: vs round 7's
# 3NT +47 / +40 over (2♥), +53 / +93 over (2♠).
#
# Round 12 (BEFORE_SHA 059db8d2): the Multi `2♦` in seats one to three, the
# house champion structure grafted under it and the page's `2NT` table over
# that (docs/strawberry.md §7.4b).  `before` passes these hands or opens
# `1M`.  An opening preempt: double dummy prices the overbid in full and
# the obstruction only in part (docs/book-lab.md §4), so a loss here is not
# a veto.  About 1.4% of boards: read `bucket.node.*.txt` under `2♦`.
#
#   BEFORE_SHA=059db8d2 BOARDS=409600 scripts/queue-ab.sh strawberry-multi \
#       scripts/ab-strawberry-lanes.sh ab-results/strawberry-multi
#
# MEASURED 2026-12-12 (pueue `strawberry-multi`, snapshot 6c43eb11, the tree
# of 048078c1; seed 1796992487328068927; 409,600 bd/cell).  IMPs/board
# none / both:
#
#   strawberry vs before    plain +0.0094 / +0.0119  PD -0.0007 / -0.0055
#                           (win / win; PD inconclusive / loss);
#                           fired 2.29% / 2.29%
#   strawberry vs advanced  plain -0.0181 / -0.0312  PD -0.0551 / -0.0709
#
# Every divergent board parts at the opening.  Plain by seat: first +2640 /
# +3499 (6148 bd), second +479 / +421 (2602 / 2610), third +778 / +938
# (598 / 600, PD positive too).  The opening stays; the PD loss against BBA
# is recorded and is no veto.
#
# Verdict per docs/measurement.md: plain DD is the verdict, PD the guard;
# delta = 0.002 IMPs/board.  Strawberry is not the default, so nothing ships
# on this run: a lane that loses is traced and re-authored.
#
# Resumable; SEED_BASE persists in $R/seed.  Iron rule: do NOT rebuild
# binaries while this runs.
R=${1:?usage: ab-strawberry-lanes.sh RESULTS_DIR}
BEFORE_SHA=${BEFORE_SHA:-a4edfb89}
SHOW=${SHOW:-40}
BUILD_EXTRA='--example probe-divergence --example ab-dump-bucket'
VULS=${VULS:-none both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

out="$R/bin/before"
if [ ! -x "$out" ]; then
    wt="$R/wt-$BEFORE_SHA"
    [ -d "$wt" ] || git worktree add --detach "$wt" "$BEFORE_SHA" >>"$R/log" 2>&1
    log "build the before arm from $BEFORE_SHA in $wt"
    (cd "$wt" && cargo build --release --features serde --example bba-gen) >>"$R/log" 2>&1
    mkdir -p "$R/bin"
    cp "$wt/target/release/examples/bba-gen" "$out"
fi
BEFORE_BIN=$(realpath "$out")

log "=== strawberry-lanes start, sha=$SHA vs before=$BEFORE_SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
for vul in $VULS; do
    arm advanced "$vul"
    # Subshell: bash-as-sh keeps a prefix assignment past a function call.
    (BBA_GEN=$BEFORE_BIN arm before "$vul" --our-floor strawberry)
    arm strawberry "$vul" --our-floor strawberry
    diffpair strawberry before "$vul"
    diffpair strawberry advanced "$vul"
    target/release/examples/ab-dump-bucket "$R/strawberry-$vul" "$R/before-$vul" \
        --by node --top 200 >"$R/bucket.node.$vul.txt"
    # Where the system stands, by its own lane under each opening.
    target/release/examples/ab-dump-bucket "$R/strawberry-$vul" "$R/advanced-$vul" \
        --by prefix --top 80 >"$R/bucket.prefix.$vul.txt"
done
log "=== strawberry-lanes done"
