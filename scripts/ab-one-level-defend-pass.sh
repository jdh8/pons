#!/bin/sh
# ab-one-level-defend-pass.sh — what advancer's four-card pass of partner's
# takeout double asks when their doubled bid is at the one level
# (`decision.instinct.one_level_defend_pass`, default `Length`), on the
# ladder arm, vs BBA, four cells, plain DD + perfect defense from one solve.
# Arms are sequential and share one persistent fresh seed.
#
#   BOARDS=1638400 scripts/queue-ab.sh one-level-defend-pass \
#       scripts/ab-one-level-defend-pass.sh ab-results/one-level-defend-pass
#
#   base     … (the default: four cards in their suit, any quality, pass)
#   quality  … --ns-one-level-defend-pass quality       two of the top five
#                                                       honors, or a fifth card
#   stack    … --ns-one-level-defend-pass stack         only the trump stack
#   major    … --ns-one-level-defend-pass major         no four-card major
#                                                       they have not bid
#   better   … --ns-one-level-defend-pass better-major  no such major with
#                                                       more HCP than their suit
#   fit      … --ns-one-level-defend-pass fit           no five-card suit they
#                                                       have not bid
#
# Why.  In A/B `balancing-double-over-response-american` (read 2026-12-28)
# the give-back took the game jump (weight 145) from advancer's 10 and 11
# HCP hands with four cards in each major, and they fell to the settle
# floor's defend pass (135) before the cheapest bid: `AQJ9.6542.J9.KT9`
# passes `(1♦) - (1♥) - - X` on four small trumps.  That pass was 56 boards
# on 15 deals, +176 +-269 / +278 +-282 against the old jump, and unpriced
# against a bid.  jdh8, 2026-12-28: theory does not reach this deep, author
# arms and let them compete; suit quality may matter; his own rule is to bid
# a sure eight-card fit at an acceptable level rather than defend (`fit`).
# The rule binds facing any takeout double of a one-level bid, the direct
# seat's included, so the footprint is wider than the trace.  The ladder's
# double reads as no length, so `fit` assumes the three cards in each unbid
# suit the double is authored on.
#
# No prediction: the footprint is unmeasured.
#
# PRE-REGISTERED (2026-12-28, before any number is read; the agent's
# proposal, jdh8 may replace it before the read).  delta = 0.002 IMPs/board;
# plain DD is the verdict, PD the guard (docs/measurement.md); against BBA a
# PD loss is recorded and is no veto.
#   - An arm qualifies if it loses plain in no cell and its plain sum
#     pooled by deal over the four cells has a 95% interval above 0.
#   - No arm qualifies -> the knob stays `Length`, the variants recorded
#     opt-ins, and the lane is closed.
#   - Otherwise the qualifying arm with the largest pooled plain sum is
#     proposed to jdh8.  Each other qualifying arm is compared with it by
#     deal (the arms share `base`, so the pair is the difference of their
#     diffs); one whose pair interval reaches 0 is reported beside it as
#     not separated, and the pick is jdh8's.
# A flip is jdh8's and owes `scripts/smoke-identity.sh … default`.
# Read first: fired per cell and arm, and that every divergent board parts
# at advancer's call over partner's double of a one-level bid, base
# passing.  Break down by the double (direct seat, pass-out seat of
# `P* (1x) - -`, of `P* (1x) - (1y) - -`), by trump length (4 / 5+) and
# trump honors, by what the arm bids instead (a major, a minor, notrump)
# and at which level, by who buys it, and by cell.
#
# MEASURED 2026-12-28 at 6c3186d6 (the queue snapshot, a freeze of the
# authoring commit 2c6baa3a; pueue 3 `one-level-defend-pass`,
# SEED_BASE=1798414806360187407, 1638400 bd/arm/vul).  IMPs/board +- 95%:
#   pair            cell  fired  plain DD          PD                verdicts
#   quality - base  none  1449   +0.0009 +-0.0002  -0.0009 +-0.0003  win / loss
#   quality - base  ns    1574   +0.0007 +-0.0003  -0.0017 +-0.0003  win / loss
#   quality - base  ew    1450   +0.0000 +-0.0003  -0.0021 +-0.0003  non-inferior / loss
#   quality - base  both  1566   -0.0003 +-0.0003  -0.0029 +-0.0004  non-inferior / loss
#   stack - base    none  2497   +0.0002 +-0.0003  -0.0024 +-0.0004  non-inferior / loss
#   stack - base    ns    2700   +0.0001 +-0.0004  -0.0032 +-0.0004  non-inferior / loss
#   stack - base    ew    2493   -0.0019 +-0.0004  -0.0049 +-0.0004  loss / loss
#   stack - base    both  2684   -0.0022 +-0.0004  -0.0059 +-0.0005  loss / loss
#   major - base    none  865    +0.0004 +-0.0002  -0.0005 +-0.0002  win / loss
#   major - base    ns    939    +0.0005 +-0.0002  -0.0008 +-0.0003  win / loss
#   major - base    ew    865    -0.0002 +-0.0002  -0.0013 +-0.0003  non-inferior / loss
#   major - base    both  931    -0.0003 +-0.0003  -0.0017 +-0.0003  loss / loss
#   better - base   none  403    +0.0003 +-0.0001  -0.0001 +-0.0001  win / loss
#   better - base   ns    443    +0.0003 +-0.0002  -0.0003 +-0.0002  win / loss
#   better - base   ew    401    -0.0001 +-0.0002  -0.0005 +-0.0002  non-inferior / loss
#   better - base   both  440    -0.0001 +-0.0002  -0.0007 +-0.0002  non-inferior / loss
#   fit - base      none  381    +0.0001 +-0.0001  -0.0001 +-0.0001  win / non-inferior
#   fit - base      ns    434    +0.0002 +-0.0002  -0.0001 +-0.0002  win / non-inferior
#   fit - base      ew    380    -0.0002 +-0.0002  -0.0004 +-0.0002  non-inferior / loss
#   fit - base      both  427    -0.0001 +-0.0002  -0.0005 +-0.0002  non-inferior / loss
# Read first held on every board of every pair.  Pooled by deal, plain /
# PD: quality +2165 +-1794 / -12605 +-1951 on 6039 boards; stack -6240
# +-2412 / -26864 +-2633 on 10374; major +568 +-1422 / -7194 +-1506 on
# 3600; better +632 +-965 / -2787 +-1008 on 1687; fit +139 +-991 / -1855
# +-971 on 1622.  Only `quality` qualifies: `Quality` is proposed to jdh8,
# the PD loss 4/4 recorded.  The sign follows their vulnerability (quality,
# plain: +2569 +-808 at none + ns, -404 +-1018 at ew + both), and the gain
# is where they bid on over our advance (1063 boards, +3650 / +2832); where
# we play it, 4976 boards, -1485 / -15437.  No trump honor 1698, +1790
# +-965 / -2541 +-1020; one honor 4341, +375 +-1512 / -10064 +-1663.
# Read block: docs/ml-opt-out/balancing-double.md.
#
# Resumable; SEED_BASE persists in $R/seed (a NEW dir -> a new seed).
# Iron rule: do NOT rebuild binaries while this runs.
R=${1:?usage: ab-one-level-defend-pass.sh RESULTS_DIR}
SHOW=${SHOW:-50}
VULS=${VULS:-none ns ew both}
. "$(dirname "$0")/ab-lib.sh"
SEED_BASE=$(seed_for)

log "=== one-level-defend-pass A/B start, sha=$SHA, SEED_BASE=$SEED_BASE, ${SHARDS}x${PER_SHARD} bd/arm/vul vuls=$VULS"
DIFF_JSONL=${DIFF_JSONL-1}
for vul in $VULS; do
    arm base "$vul" --our-floor american-instinct
    for style in quality stack major better fit; do
        flag=$style
        [ "$style" = better ] && flag=better-major
        arm "$style" "$vul" --our-floor american-instinct --ns-one-level-defend-pass "$flag"
        diffpair "$style" base "$vul"
    done
done
log "=== one-level-defend-pass A/B done"
