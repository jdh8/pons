#!/bin/sh
# ab-overcall-raise-fit.sh — the advancer's raise of partner's two-level
# overcall to three on known trumps, whatever the points
# (`decision.instinct.overcall_raise_fit`, default off), on the ladder arm,
# vs BBA, four cells, plain DD + perfect defense from one solve.  Arms are
# sequential and share one persistent fresh seed.
#
#   BOARDS=819200 scripts/queue-ab.sh overcall-raise-fit \
#       scripts/ab-overcall-raise-fit.sh ab-results/overcall-raise-fit
#
#   base  … (the knob off, the default)
#   f10   … --ns-overcall-raise-fit 10   (five cards opposite a simple
#                                         overcall, four opposite a jump)
#   f9    … --ns-overcall-raise-fit 9    (four opposite a simple overcall,
#                                         three opposite a jump: the Law)
#
# Why.  At the anchor `b8a0adab` (net minus ladder, 409,600 boards, none
# and both) the net raises partner's live two-level bid to three where the
# ladder passes on 1,819 boards, +2,080 plain / -232 PD IMPs.  Only one
# role earns: the advancer of partner's two-level overcall of their
# one-level opening, 1,325 boards, +2,238 / +329 (partner opened and
# rebid, partner's doubled weak two, our doubler's partner and our
# opener's partner are 410 boards, -129 / -428; over their weak two 67,
# -28 / -132).  By the trumps the advancer knows (our length plus five for
# an overcall, six for a jump): ten or more 397 boards +808 / +316, nine
# 922 boards +1,413 / +3.  Every HCP band to 9 gains plain; the ladder's
# point raise takes 10+.  docs/ml-opt-out/overcall-raise-fit.md.
#
# Prediction, an upper bound (a trace of the net's raises where the ladder
# passes; the rule also raises where the net passes, untraced, and the ns
# and ew cells were not traced): f10 at most +0.0020 plain / +0.0008 PD
# IMPs a board on 0.10% of boards; f9 at most +0.0054 / +0.0008 on 0.32%.
# In the both cell nine known trumps are PD-negative (454 boards, +523 /
# -315), so the step `f9 - f10` should gain plain everywhere and lose PD
# where we are vulnerable.
#
# PRE-REGISTERED (2026-12-16, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.  Each arm is read against base, and
# the step `f9 - f10`.  A scorer's verdict is its worst cell.
#   - The widest arm that wins plain in all four cells, and whose step from
#     the narrower arm is not a plain loss in any cell, is proposed to jdh8
#     as the default.  The flip is his and owes `scripts/smoke-identity.sh
#     … default`; if `american()` moves there, the `american()` pair
#     decides the default and a ladder-only win goes on the flip ledger
#     (docs/ml-opt-out.md §6), as `three_level_fit` did.
#   - The step `f9 - f10` a plain loss only where we are vulnerable (ns,
#     both) -> f10 is proposed and a not-vulnerable split of nine is the
#     follow-up, as `three_level_fit_not_vulnerable` was.
#   - No arm wins plain 4/4 -> the knob stays `None`; a plain loss in any
#     cell owes a trace of the worst boards by class first (the usual
#     culprits: the overcaller's game over a raise it reads as ten points,
#     their penalty double of three, the raise over their `1NT`).
# Read first: fired per cell, and that every divergent board parts where
# the arm bids three of partner's two-level overcall suit and the other arm
# passes, at the advancer's first turn after RHO's pass or double.  Break
# down by cell, by their opening (a suit / `1NT`), by RHO (pass / double),
# by the overcall (simple / jump / fourth seat), by our length, by HCP, by
# major / minor, and by the final contract (three of the suit, the
# overcaller's game, theirs, doubled).
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-overcall-raise-fit.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== overcall-raise-fit A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    arm f10 "$vul" --our-floor american-instinct --ns-overcall-raise-fit 10
    arm f9 "$vul" --our-floor american-instinct --ns-overcall-raise-fit 9
    diffpair f10 base "$vul"
    diffpair f9 base "$vul"
    diffpair f9 f10 "$vul"
done
log "=== overcall-raise-fit A/B done"
