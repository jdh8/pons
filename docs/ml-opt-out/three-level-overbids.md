# Worklist item 2: three-level overbids

This file holds the trace, authoring, and A/B read for worklist item 2,
covering `silent_rebid_length` and `reraise_fit`. It is part of [the
deterministic campaign](../ml-opt-out.md), and any "§N" reference inside it
points to that plan's sections.

## Worklist item 2 traced: the ladder's three-level overbids (2026-12-03)

**Scope and method.** Boards of the `bc64fc7a` net-versus-ladder diff
(409,600 boards, vulnerabilities none and both) whose first divergent call is
the net's pass against the ladder's `3♠`, `3♥`, or `3♦`: 9,860 boards,
+15,368 plain / +34,389 PD for the net. By call: `3♠` 5,214 (+8,019 /
+19,033), `3♥` 2,914 (+4,659 / +9,486), `3♦` 1,732 (+2,690 / +5,870).
Vulnerable 5,185 boards, +10,445 plain (+2.01/board); non-vulnerable 4,675,
+4,923 (+1.05). Read off `diff.floor.{none,both}.jsonl` with an ad hoc
script, classed by who had bid the suit before. A trace, not a measurement;
the firing rules are inferred from the shape, not probed.

| Class | Boards | Plain | PD | Plain/board |
| --- | ---: | ---: | ---: | ---: |
| Reraise: bidder named, partner raised | 4,755 | +7,704 | +17,291 | +1.62 |
| Rebid: bidder named, partner did not | 3,005 | +5,206 | +11,060 | +1.73 |
| Raise: partner named, bidder had not | 1,740 | +2,052 | +4,783 | +1.18 |
| New suit | 360 | +406 | +1,255 | +1.13 |

**Reraise.** The bidder holds exactly five on 3,717 boards (+6,092 plain):
five facing a single raise. By true combined fit: eight trumps 3,172, +6,442
(+2.03/board); nine 1,367, +1,293 (+0.95); ten 202, −88. Law of Total Tricks
reading: the three level on eight trumps loses, nine is marginal, ten is
right. RHO passed on 2,533 boards (+4,722; net wins 1,473, loses 475): nobody
pushed us, e.g. `(1♦) 1♠ - 2♠ - 3♠`, overcaller `QJ852.J2.KQJ.982`, partner
raises to `4♠`. Of these, 1,557 are passed out in three (+2,763) and on 673
our side bids on (+1,248). RHO bid on 1,619 (+1,854, +1.15/board); RHO
doubled on 603 (+1,128). Largest cells: RHO passed, they opened, bidder 10 to
11 HCP (overcaller reraising) 937 boards, +2,092; RHO passed, we opened, 12
to 14 HCP 518, +1,236; RHO bid, we opened, 12 to 14 HCP 453, +1,182.

**Rebid.** Partner was silent on 2,819 of the 3,005 boards (+5,081 plain).
The bidder holds six on 2,627 (+4,963), seven on 378 (+243). By true combined
fit: six trumps 51 boards, +385 (+7.55/board); seven 554, +2,300 (+4.15);
eight 1,494, +2,711 (+1.81); nine 843, −99; ten 63, −91. The bidder's first
call was at the two level (a weak two or two-level overcall, rebid at three)
on 1,960 boards, +4,504 plain; with RHO bidding in front of the rebid 1,289,
+3,391 (+2.63/board). First call at the one level: 1,044 boards, +693. When
RHO had bid and the opponents then double or bid on: 1,168 boards, +3,025.
Example: `2♥ (X) - (2♠) 3♥`, opener `8.AQT765.K92.842`. The ladder already
demands seven cards or a good six (two of the top three honors) for this
rebid (`instinct.competitive_rebid`); the trace says a good six facing a
silent partner is still not enough.

**Raise and new suits.** Raise with three-card support: 1,605 boards, +1,964;
with 10 to 12 HCP 1,178, +1,138 (+0.97/board). No sharp shape; leave until
the first two are read.

**Proposed order of work.** Each a knob with an A/B on the ladder arm; none
authored yet (items 1 and 2 authored 2026-12-05, below).

1. Rebid: a hand whose first call was at the two level does not rebid its
   suit at the three level facing a silent partner without a seventh card.
   Largest per-board loss, narrowest trigger.
2. Reraise: bidding three over partner's single raise needs a sixth trump
   (a nine-card fit in expectation); with five it passes, or doubles if it
   has the values. Split the uncontested step (RHO passed), where `3M` may be
   meant as a game try, from the contested one, and probe which ladder rule
   fires before authoring.
3. Raise and new suits only if 1 and 2 hold.

## Worklist item 2 authored and shipped: two gates (2026-12-05)

Probing (`probe-decision`, `PROBE_FLOOR=instinct`) found the rules in
`american_instinct()`: the rebid is `instinct.competitive_rebid` (3-level on 7
cards or a good 6 with two top-three honors), and the reraise is not a special
rule but the generic 3-level raise rung (partner's last suit, 3-card support,
10 points, weight 120), which reads partner's raise of our suit as a suit to
raise (5-trump minimums bid `3M` over a raise; 3-trump raisers bid again).

Trace re-read on the `9285a501` BBA anchor (409,600 boards, none/both; net
minus ladder, plain DD / PD; trace only) for net pass vs ladder `3♦`/`3♥`/`3♠`:

| Class | Boards | Plain DD | PD |
| --- | ---: | ---: | ---: |
| Reraise (bidder and partner bid suit) | 4,671 | +7,623 | +17,154 |
| Rebid (bidder bid it, partner did not) | 2,949 | +4,885 | +10,377 |
| Raise (partner bid it, bidder did not) | 1,961 | +2,245 | +5,301 |
| New suit | 346 | +290 | +1,028 |
| Total | 9,927 | +15,043 | +33,860 |

Rebid, silent partner, 2-level first call: 6 cards 1,863 (+4,291/+7,839, +2.30
plain/bd), 7: 145 (+186/+364), 8: 13 (-42/-7); 1-level: 6: 654 (+317/+1,452,
+0.48), 7: 76 (+70/+200), scoping the gate to 2-level calls. Reraise by own
length (plain): 5 cards 3,646 (+6,033: RHO pass 1,939/+3,722, bid 1,328/+1,383,
X 379/+928), 6: 245 (+68), 4: 474 (+940), 3 (raiser): 296 (+580), 7+: 10 (+2).

Both knobs (`Option<u8>`, defaults `Some(7)` / `Some(9)`, `0` restores no
demand, contested only, no web toggle) are on `InstinctProfile`
(`decision.instinct.*`); `src/bidding/instinct.rs` shares `seat_calls`
(second-double floor) and one rein/reraise 3+-level raise predicate.

- `silent_rebid_length` (`--ns-silent-rebid-length CARDS`): `Some(n)` demands
  `n` cards for `instinct.competitive_rebid` after a 2-level first non-pass bid
  of that suit (weak two/overcall) with partner silent (`Some(7)` = 7th card,
  `Some(14)` = never; 1-level/active partner unaffected). `2♥ (X) - (2♠)` at
  `Some(7)`: `8.AQT765.K92.842` passes (`3♥` off); `8.AQT7652.K92.84` bids `3♥`.
- `reraise_fit` (`--ns-reraise-fit TRUMPS`): `Some(n)` demands own length plus
  partner's shown minimum (`Inferences`) reach `n` on the 3-level raise rung
  when the bidder personally bid the suit and an opponent made a non-pass call;
  17 points still bid (same escape as `rein_advance_raise`). `Some(9)` = Law of
  Total Tricks, `Some(14)` = 17+ only; first raises, 2-/4-level rungs, and
  uncontested auctions unaffected (sandwich `1♠` reading 4+ counts as 4).
  `1♥ (2♣) 2♥ -` at `Some(9)`: `JT.AK843.T4.AT73` passes (`3♥` off),
  `K4.AKJ432.Q94.73` (6 trumps) and `A4.AKJ43.KQ4.T73` (17 HCP) bid `3♥`;
  `(1♥) 1♠ (X) 2♠ (3♥) - -` `A52.QT84.A9.8532` passes (`3♠` off),
  `A852.QT8.A9.8532` (4 spades) bids `3♠`.

Measured 2026-12-05 (`scripts/ab-three-level-overbid.sh`, pueue 1, `a50b65e2`,
`SEED_BASE=1796458569661253619`, `ab-results/three-level-overbid`), ladder
(`--our-floor american-instinct`) vs BBA, 819,200 boards/arm/cell vs `base`,
delta 0.002 IMPs/board (95% CI, plain/PD, fired in parens; ns = we vulnerable):

| Arm | none | ns | ew | both | Verdict |
| --- | --- | --- | --- | --- | --- |
| `r7` (`7`) | +0.0013 ±0.0010 / +0.0110 ±0.0013 (6,473) | +0.0073 ±0.0012 / +0.0209 ±0.0015 (6,190) | +0.0036 ±0.0012 / +0.0134 ±0.0015 (6,522) | +0.0102 ±0.0014 / +0.0238 ±0.0017 (6,191) | Won 4/4 plain & PD |
| `rnever` (`14`) | -0.0016 ±0.0012 / +0.0097 ±0.0014 (7,919) | +0.0042 ±0.0014 / +0.0199 ±0.0017 | +0.0009 ±0.0014 / +0.0125 ±0.0017 | +0.0075 ±0.0016 / +0.0236 ±0.0018 | None plain LOSS; ew non-inf |
| `law` (`9`) | +0.0106 ±0.0016 / +0.0509 ±0.0021 (20,463) | +0.0348 ±0.0019 / +0.0834 ±0.0025 (18,185) | +0.0182 ±0.0018 / +0.0586 ±0.0024 (20,392) | +0.0392 ±0.0020 / +0.0869 ±0.0026 (18,022) | Won 4/4 plain & PD |
| `fnever` (`14`) | +0.0054 ±0.0017 / +0.0490 ±0.0022 | +0.0320 ±0.0020 / +0.0851 ±0.0026 | +0.0141 ±0.0019 / +0.0579 ±0.0026 | +0.0376 ±0.0021 / +0.0899 ±0.0027 | Won 4/4, below `law` plain |

Each lighter arm beat its never arm on plain in every cell: the 7th card and
known 9th trump are worth bidding. Pooled first divergent call (plain IMPs):
`r7` passes vs `base` 3-bid on 21,579 boards (+25,573) and doubles vs 3♣/3♦/3♥
on 3,797 (-7,205); `law` passes 73,376 (+79,910) and doubles 3,452 (+4,285).
The `r7` double branch is a leak: blocked minor rebids after `2♦`/`2♣` fall to
the generic takeout double of their 2-level bid, outside `second_double_floor`
(3-level only). Defaults flipped 2026-12-05 (jdh8) to `Some(7)` / `Some(9)`
(updated `minimum_doubler_does_not_over_raise_a_forced_advance` and
`competitive_rebid_shows_the_long_suit`). `smoke-default` of `american()`
(both off) passed `IDENTICAL` over 400,000 boards (seed 1) vs `6df853a5`
(`ab-results/smoke-identity-6df853a5`); post-flip vs `8eba28b3`
(`ab-results/smoke-identity-8eba28b3`, read 2026-12-06) returned
`MOVED: 2 lines` of 400,000 in the redoubled `1♠ (X) XX (2♥) X - 2♠` lane:
board 25623 (`3♠` to `3NT`) and board 281874 (`3♠ - 3NT - 4♦` to `4♦`), both
still ending in `4♠` undoubled by the same declarer (0 results moved). Which
gate moved them is untraced (the pattern fits `reraise_fit`), so `american()`
has no seeded byte-identity proof across the flip. jdh8 accepted this on
2026-12-07: two auctions and no contract or result moved is taken as
sufficient, `american()` is not exempted in that lane, and the two flipped
defaults stand.

The `r7` leak is gated by the next subsection. Left out (as planned): first
raises with 3-card support (1,961 boards, +2,245 plain, no sharp shape) and
new suits.
