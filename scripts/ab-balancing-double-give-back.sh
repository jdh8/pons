#!/bin/sh
# ab-balancing-double-give-back.sh — the advancer's give-back facing the
# pass-out double of their major raise
# (`decision.instinct.balancing_double_over_raise_give_back`, default on),
# on the ladder arm, vs BBA, four cells, plain DD + perfect defense from one
# solve.  Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh balancing-double-give-back \
#       scripts/ab-balancing-double-give-back.sh \
#       ab-results/balancing-double-give-back
#
#   base  … (the default: the double on 11 HCP, a king given back)
#   nogb  … --ns-no-balancing-double-over-raise-give-back
#
# Why.  After `P* (1M) - (2M) - - X -` the advancer jumps to four of the
# other major on 14 points instead of 11 and bids `3NT` on 16 HCP instead
# of 13: `AQ93.842.K93.Q84` answers `(1H) - (2H) - - X -` with `2S`, not
# `4S`.  The rule was built for the balancing double on 8 HCP, which borrows
# a king; this double starts at 11, one under the shape double's 12.  On
# `american()`, where the knob moves nothing but the give-back over the
# net's own double, the give-back lost 385 plain / 204 PD IMPs on 148 boards
# of 6,553,600 (pueue 20 `balancing-double-over-raise-american`).  On the
# ladder it is priced only over the old 12-HCP doubles: 58 boards,
# -99 +-112 / -5 +-128.  Facing the new doubles (11 HCP, or 4333) it has
# never been priced apart, and those are the weaker ones.
#
# Prediction: nogb plain-positive over the 12-HCP shape doubles, the sign
# open over the 11-HCP and the 4333 ones; about 50 to 150 fired a cell, so
# single cells may not resolve and the pooled sum decides.
#
# PRE-REGISTERED (2026-12-23, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  Plain DD is the verdict,
# PD the guard (docs/measurement.md); against BBA a PD loss is recorded and
# is no veto.  delta = 0.002 IMPs/board is far wider than any effect this
# thin class can have, so the 95% interval against 0 is read as well:
#   - nogb is plain non-inferior 4/4, no cell's plain interval lies wholly
#     below 0, and the four cells' pooled plain sum is above 0 -> `false` is
#     proposed to jdh8: it also undoes the loss on `american()`.
#   - The pooled plain sum is not above 0, or a cell loses plain -> the
#     give-back stays on the ladder, and jdh8 chooses between keeping
#     `Some(11)` with the recorded `american()` loss and `None`.
# A flip is jdh8's and owes `scripts/smoke-identity.sh` with `default`:
# `american()` moves by design, back to its auctions before `6d2416cf`,
# which a run with the double off as control should read IDENTICAL.
# Read first: fired per cell, and that every divergent board parts at the
# advancer's first call over our double of `P* (1M) - (2M) - -`, base low and
# nogb in game.  Break down by cell, by their major, by the doubler's HCP
# and shape (11 HCP / 4333 / the old shape double), by advancer's HCP, and by
# who bought it.  Pool the interval by deal: the cells share the seed.
#
# MEASURED 2026-12-24 at 229999f9 (the queue snapshot, unsigned twin of the
# authoring commit 233d0cf0; pueue 27 `balancing-double-give-back`,
# SEED_BASE=1798083066368958790, 1638400 bd/arm/vul).  IMPs/board +- 95%:
#   pair         cell  fired  plain DD              PD                    verdicts
#   nogb - base  none  84     -0.000044 +-0.000061  -0.000161 +-0.000084  non-inf / loss
#   nogb - base  ns    87     -0.000085 +-0.000087  -0.000219 +-0.000109  non-inf / loss
#   nogb - base  ew    82     -0.000048 +-0.000061  -0.000184 +-0.000095  non-inf / loss
#   nogb - base  both  86     -0.000065 +-0.000081  -0.000178 +-0.000109  non-inf / loss
# Read first held (339 boards on 87 deals, all at advancer's first call).
# Pooled by deal: -397 +-446 plain, -1217 +-598 PD.  Second branch: the
# pooled plain sum is not above 0, so the give-back stays on the ladder.  The
# loss sits on the doubles the knob added (291 boards, -391 plain); over the
# old 12-HCP shape doubles it is flat (48 boards, -6).  Read block:
# docs/ml-opt-out/balancing-double.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-balancing-double-give-back.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== balancing-double-give-back A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm nogb "$vul" --our-floor american-instinct --ns-no-balancing-double-over-raise-give-back
    diffpair nogb base "$vul"
done
log "=== balancing-double-give-back A/B done"
