

**Follow-up authored (2026-12-13): the jump in our own suit.** Part of the
loss (`f0` minus `base`, leap over a two-level raise: 573 boards, -1,688
plain / -2,741 PD IMPs) came from the weight-130 preemptive jump firing on a
suit the bidder named first. Scanning `base-none` counts 1,799 boards of
819,200 where 5 HCP or fewer makes this leap (1,060 after our double, 739
without; count only); the 6+ HCP weight-150 rule is untouched.
`decision.instinct.own_suit_preemptive_jump` (default `true`;
`--ns-no-own-suit-preemptive-jump`) requires partner to have named the suit
first. `scripts/ab-own-suit-jump.sh` (pueue `own-suit-jump`, `--our-floor
american-instinct` against BBA, four cells, 819,200 boards/arm/cell, fresh
seed) prices obstruction because BBA bids over the preempt; only play is
double-dummy. Pre-registered: 4/4 plain DD win proposes off (jdh8's flip,
owing `scripts/smoke-identity.sh` with `default`); otherwise stays on, with
worst boards traced on any plain loss.
