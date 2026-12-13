# Worklist item 3: bids over their game

This file holds the trace, authoring, restriction, and A/B reads for
`game_level_fit`, which competes at the four or five level on known trumps
over their suit game or higher. It is part of [the deterministic
campaign](../ml-opt-out.md), and any "§N" reference inside it points to that
plan's sections.

## Worklist item 3 traced: bids over their game (2026-12-08)

**Scope and method.** Read `diff.floor.{none,both}.jsonl` from the BBA anchor
`9285a501` (409,600 boards, vulnerabilities none and both) with an ad hoc
script for the net-minus-ladder diff. This is a trace, not a measurement:
boards where both floors pass are not in the diff. The anchor predates the
three-level gates and the two double floors, which only add ladder passes
where the net also passes.

The "net acts, ladder passes" move is 41,045 boards, +77,715 plain / +31,666
PD, 57% of the plain worth. Its largest pairs by net call (`X` is not worth
copying, with no PD worth; reversed on 2026-12-11, see "The ladder's
high-level pass" below):

| Net call | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| `X` | 8,919 | +16,312 | +57 |
| `4♠` | 2,386 | +8,744 | +6,396 |
| `3♥` | 3,832 | +6,166 | +2,608 |
| `2♠` | 2,952 | +5,635 | +3,367 |
| `3♦` | 3,067 | +4,791 | +2,352 |
| `3♣` | 2,612 | +3,951 | +2,419 |
| `4♥` | 1,602 | +3,746 | +1,916 |
| `3♠` | 2,065 | +3,741 | +1,159 |
| `3NT` | 1,088 | +3,469 | +2,360 |
| `5♥` | 1,050 | +3,376 | +1,560 |

Cut by whose bid is live and at what level, the sharpest slice per board is
the net bidding four or five of a suit over their undoubled four- or
five-level suit bid: 3,469 boards, +13,904 plain / +8,274 PD (+0.034 / +0.020
IMPs/board over all 409,600), about +4.0 plain per board fired, and positive
on PD, unlike most of the move.

**The slice.** Breakdown of the 3,469 boards (true combined trumps counts
both hands, which the bidder cannot see):

| Cut | Boards | Plain | PD | Plain per board |
| --- | ---: | ---: | ---: | ---: |
| Our level: 4 | 1,642 | +7,170 | +4,644 | +4.37 |
| Our level: 5 | 1,827 | +6,734 | +3,630 | +3.69 |
| Their bid: `4♥` | 1,413 | +6,100 | +4,616 | +4.32 |
| Their bid: `4♠` | 1,282 | +4,662 | +2,609 | +3.64 |
| Their bid: `4♣` | 301 | +1,231 | +405 | +4.09 |
| Their bid: `4♦` | 244 | +1,268 | +651 | +5.20 |
| Their bid: `5♣` | 95 | +288 | +6 | +3.03 |
| Their bid: `5♦` | 88 | +314 | +57 | +3.57 |
| Their bid: `5♥` | 46 | +41 | −70 | +0.89 |
| Suit named: partner only | 1,014 | +4,502 | +3,004 | +4.44 |
| Suit named: both | 1,117 | +3,387 | +1,615 | +3.03 |
| Suit named: bidder only | 574 | +2,619 | +1,537 | +4.56 |
| Suit named: a new suit | 764 | +3,396 | +2,118 | +4.45 |
| True trumps: 7 or fewer | 89 | −71 | −388 | −0.80 |
| True trumps: 8 | 369 | +1,523 | +783 | +4.13 |
| True trumps: 9 | 985 | +4,360 | +2,503 | +4.43 |
| True trumps: 10 | 1,281 | +5,384 | +3,590 | +4.20 |
| True trumps: 11 or more | 745 | +2,708 | +1,786 | +3.63 |

The largest pairs are `4♠` over `4♥` (1,116 boards, +4,775 plain / +3,628 PD)
and `5♥` over `4♠` (914 boards, +3,034 / +1,607). At the five level, a true
eight-card fit is 70 boards, +147 plain / −18 PD; nine is 411, +1,438 / +549.
By vulnerability: none is 2,024 boards, +7,664 (+3.79 a board); both is 1,445
boards, +6,240 (+4.32). Example: `1♠ (3♥) - (4♥)`, opener `AQJT842..A984.K9`
passes on the ladder; the net bids `4♠` (+14).

**Why the ladder passes.** The raise ladder's top rung is the four-level
raise on three-card support and 13 points, the preemptive jump to game needs
five-card support and under 6 HCP, the competitive rebid stops at the three
level, and nothing bids at the five level. There is no rule that counts
trumps over their game.

**Authored (default off).** `decision.instinct.game_level_fit: Option<u8>` on
`InstinctProfile`, default `None` (byte-identical), CLI
`bba-gen --ns-game-level-fit TRUMPS`, no web toggle. Under `Some(n)`, when
their live undoubled bid is a suit bid at the four level or higher, the rule
bids the cheapest four-level bid of a suit they have not bid on `n` known
trumps (our length plus the minimum length partner has shown, from
`Inferences`), and the cheapest five-level bid on `n + 1`; never a slam,
never over their notrump, never over a doubled bid (that is partner's or our
penalty double). Weight is 125, above the raise ladder (120) and below the
preemptive game raise (130). `Some(10)` is the Law of Total Tricks.

Examples at `Some(10)`: `1♠ (3♥) 3♠ (4♥)` with `AQJT842.4.984.K9` bids `4♠`
(seven plus three shown); `AQJT8.42.984.K93` passes (eight known).
`1♥ (1♠) 2♥ (4♠)` with `4.AQJT842.984.K9` passes (ten known, the five level
asks eleven) and bids `5♥` at `Some(9)`. Test:
`game_level_fit_bids_the_known_fit_over_their_game`. Out of scope: the
new-suit class with partner silent (471 boards, +1,831 plain), where no fit
is known; first-action overcalls at the four level are a different rule. This
is a ladder rule the net arm never runs, so §4's first row applies: A/B on
the ladder arm, `smoke-default` identity of `american()` as the guard.

**The A/B.** `scripts/ab-game-level-fit.sh`, queued 2026-12-08 as
`game-level-fit`: ladder (`--our-floor american-instinct`) vs BBA, 819,200
boards per arm per cell, four vulnerability cells, one fresh seed, arms
`base`, `f10`, `f9`, `f8`, results in `ab-results/game-level-fit`. No
prediction: the trace sees only boards the net chose to bid, and the rule
also bids where the net passes. Pre-registered in the runner header: the
widest arm that wins plain in all four cells and is not beaten on plain by a
narrower arm beyond delta (0.002) is proposed as the default; a PD loss
against BBA is recorded, not a veto.

**Measured (2026-12-09): no arm wins, the knob stays `None`.** Pueue 23
`game-level-fit` (`scripts/ab-game-level-fit.sh`, snapshot `700da77f`,
`SEED_BASE=1796672608770864267`) tested `base`, `f10`, `f9`, and `f8` on the
ladder arm (`--our-floor american-instinct`) against BBA at 819,200 boards
per arm per cell across four vulnerability cells (none / ns / ew / both; we
sit N/S, delta = 0.002 IMPs/board, plain DD verdict scorer, PD guard). Under
the pre-registered rule (propose the widest arm winning plain 4/4, otherwise
leave off and trace before calling it dead), `f10` wins plain in three cells
and is non-inferior at ns while losing PD there (`f10` minus `base`, in
IMPs/board with 95% CI half-width):

| cell | plain | PD | fired | plain verdict / PD verdict |
| --- | ---: | ---: | ---: | --- |
| none | +0.0085 (0.0011) | +0.0031 (0.0011) | 4,183 | win / win |
| ns | +0.0005 (0.0011) | -0.0049 (0.0011) | 3,301 | non-inferior / loss |
| ew | +0.0121 (0.0012) | +0.0064 (0.0013) | 4,240 | win / win |
| both | +0.0037 (0.0012) | -0.0010 (0.0012) | 3,445 | win / inconclusive |

`f9` minus `base` scores +0.0004 / -0.0329 / +0.0218 / -0.0161 plain (none /
ns / ew / both) and loses PD in all four cells (-0.0275 / -0.0538 / -0.0118
/ -0.0375) across 13,543 to 18,141 fired boards per cell. `f8` minus `base`
loses everywhere: -0.0697 / -0.1387 / -0.0271 / -0.1073 plain and -0.1355 /
-0.1810 / -0.1151 / -0.1572 PD. On the marginal trump, `f9` minus `f10` is
-0.0076 / -0.0333 / +0.0099 / -0.0196 plain (PD loss 4/4) and `f8` minus `f9`
is -0.0687 / -0.1048 / -0.0478 / -0.0903 plain, so the ninth trump pays only
at favourable vulnerability (ew) and only on plain, and the eighth never
pays. The read-first check passed: all 15,169 divergent `f10` boards (four
cells pooled) part at our four- or five-level suit bid where `base` passes
over their live undoubled four-level or higher suit bid. Splitting `f10`
minus `base` by their bid (four cells pooled):

| their bid | boards | plain/bd | PD/bd | plain IMPs (none/ns/ew/both) |
| --- | ---: | ---: | ---: | --- |
| `4♥` or `4♠` (game) | 7,013 | +3.11 | +2.33 | +5,793 / +2,414 / +8,818 / +4,758 |
| `4♣` or `4♦` (not game) | 6,257 | -0.55 | -1.81 | +256 / -1,330 / -505 / -1,884 |
| five-level | 1,899 | +1.06 | -1.08 | +886 / -645 / +1,628 / +148 |

Over their `4♥` or `4♠`, PD IMPs by cell are +4,492 / +839 / +7,365 / +3,611,
so the rule pays in every cell on both scorers over their major game. The
loss is the bid over their four of a minor, which is not a game: they were
not committed to game, and our bid pushes them into one or goes down itself.
Because the major-game slice was chosen after reading the data, it is a lead,
not a verdict; confirmation requires a fresh-seed A/B of the rule restricted
to their game.

**Restricted and re-queued (2026-12-09).** `decision.instinct.game_level_fit`
(`Option<u8>`, default `None`, unchanged) previously fired on `Some(n)` over
their live undoubled suit bid at the four level or higher; it now fires only
over their suit game or higher (`4♥`, `4♠`, or any suit bid from the five
level), so their `4♣` / `4♦` no longer trigger it. In pueue 23
(`scripts/ab-game-level-fit.sh`), no arm won plain 4/4, and the trace put the
loss on the bid over their four of a minor (6,257 boards, -0.55 plain / -1.81
PD IMPs a board) while over their `4♥` / `4♠` the 10-trump arm was positive in
all four cells on both scorers (7,013 boards, +3.11 / +2.33). Because the
slice was chosen after the read, the restriction is a lead until confirmed.
Confirmation is queued as `scripts/ab-game-level-fit-game.sh` (pueue label
`game-level-fit-game`, arms `base` / `g10`, ladder
`--our-floor american-instinct` vs BBA, 1,638,400 boards per arm per cell
across four vulnerability cells, fresh seed); the runner header pre-registers
proposing `g10` as the default if it wins plain in all four cells, and
anything else stays off. Predicted plain IMPs/board from pueue 23's slices
(none / ns / ew / both) are +0.0082 / +0.0022 / +0.0128 / +0.0060.
`scripts/ab-game-level-fit.sh` no longer reproduces pueue 23's numbers (check
out `700da77f` for that), and default `None` is byte-identical.

**Measured (2026-12-09): `g10` wins plain 4/4; `Some(10)` proposed as the
default.** Run pueue 35 (`game-level-fit-game`, snapshot `5372b053`,
`scripts/ab-game-level-fit-game.sh`, `SEED_BASE=1796776834605868071`) is the
fresh-seed confirmation of the `ad1baa54` restriction chosen after pueue 23
(since `ad1baa54`, `Some(n)` bids our suit only over their live undoubled
suit game or higher, `4♥`, `4♠`, or any five-level suit bid: the cheapest
four-level bid on `n` known trumps, the cheapest five-level bid on `n + 1`).
It compared `base` and `g10` (`--ns-game-level-fit 10`) on the ladder arm
(`--our-floor american-instinct`) against BBA over 1,638,400 boards per arm
per vulnerability cell (none, ns, ew, both; we sit N/S, so ns and both are
vulnerable for us). Plain DD is the verdict scorer and PD (perfect defense)
is the guard, with delta = 0.002 IMPs/board. `g10` minus `base` in IMPs/board
(95% CI half-width):

| Arm | Cell | Plain (95% CI) | PD (95% CI) | Fired | Plain / PD verdict |
| --- | --- | --- | --- | --- | --- |
| `g10` | none | +0.0085 (0.0006) | +0.0053 (0.0006) | 5,118 | win / win |
| `g10` | ns | +0.0021 (0.0006) | -0.0007 (0.0006) | 4,121 | win / loss |
| `g10` | ew | +0.0136 (0.0007) | +0.0096 (0.0008) | 5,265 | win / win |
| `g10` | both | +0.0067 (0.0007) | +0.0038 (0.0007) | 4,452 | win / win |

`g10` wins plain in all four cells; PD wins three cells (none, ew, both) and
loses at ns (upper bound below 0, lower bound -0.0013 inside delta). The
prediction from pueue 23's slices was +0.0082 / +0.0022 / +0.0128 / +0.0060
plain (none / ns / ew / both); the fresh seed reads +0.0085 / +0.0021 /
+0.0136 / +0.0067.

Read-first check passes on all 18,956 divergent boards (four cells pooled):
each parts at our four- or five-level suit bid where `base` passes over their
live undoubled `4♥`, `4♠`, or five-level suit bid; none over `4♣` / `4♦`.
Pooled total is +50,562 plain / +29,675 PD IMPs (+2.67 / +1.57 per board).

Pooled breakdowns on those 18,956 boards (count, plain / PD IMPs per board):
their bid `4♥` 10,358 (+3.18 / +2.45), `4♠` 4,502 (+2.84 / +1.90), `5♣` 1,883
(+0.83 / -1.23), `5♦` 1,596 (+1.40 / -0.65), `5♥` 617 (+1.72 / -1.40); class
major game 14,860 (+3.08 / +2.28), five level 4,096 (+1.19 / -1.03); major
game by cell none 3,998 (+3.07 / +2.37), ns 3,366 (+1.26 / +0.28), ew 4,018
(+4.79 / +4.01), both 3,478 (+2.85 / +2.12); five level by cell none 1,120
(+1.49 / -0.67), ns 755 (-1.10 / -2.73), ew 1,247 (+2.40 / -0.28), both 974
(+1.05 / -1.11); level we bid four 8,131 (+3.30 / +2.56), five 10,825 (+2.19
/ +0.82), with five-level bid at ns 2,282 (+0.21 / -0.91); suit previously
named by partner only 8,721 (+2.43 / +1.59), both 9,372 (+2.66 / +1.35),
bidder only 497 (+5.21 / +3.11), nobody 366 (+4.91 / +4.61); our
vulnerability not vulnerable 10,383 (+3.49 / +2.36), vulnerable 8,573 (+1.67
/ +0.61); who bought (candidate arm) we 13,308 (+2.65 / +0.71), they 5,648
(+2.71 / +3.58), with we buy, vulnerable 6,110 (+1.33 / -0.46).

Pre-registered next cut: the five-level slice (bids over their five-level
suit bid) alone carries a loss at ns, 755 boards totaling -827 plain / -2,058
PD IMPs (-1.10 / -2.73 per board). It is recorded as the next cut and not
applied here; the ns cell wins plain with it included. Without it, the ns
cell would read about +0.0026 plain (4,246 IMPs over 1,638,400 boards).

Status: under the pre-registered rule's first branch, `g10` wins plain in all
four cells and is proposed to jdh8 as the default (`Some(10)`). A PD loss
against BBA is recorded, not a veto. Default remains `None`; the flip is
jdh8's and owes `scripts/smoke-identity.sh`, plus an `american()` pair if
that identity moves.

**Identity read (2026-12-10).** Pueue 44 `smoke-game-fit`
(`scripts/smoke-identity.sh`, 400,000 boards, seed 1, control e9c57310,
candidate `game_level_fit: Some(10)`) MOVED 2 of 400,000 (exit 1 verdict). On
`- 1NT (2♥) 3♣ (4♥)` opener bids `5♦` passed out (control: pass, then
`5♣ 5♥ X`); on `1NT - 4♣ (4♠)` opener bids `5♥` passed out (control: pass,
pass, double). Both are the knob working as stated: 1NT opener bidding the
known ten-card fit of responder's transfer suit over their game. Pueue 35
(`scripts/ab-game-level-fit-game.sh`, ladder vs BBA) had `g10` win plain 4/4
(+0.0085 / +0.0021 / +0.0136 / +0.0067). Gate rules hold
`decision.instinct.game_level_fit` = `Some(10)` for an `american()` pair, but
at one board in 200,000 a 1,638,400 boards/cell pair would fire on about four
boards per cell and cannot be read. Precedent: the three-level overbid flip
moved 2 of 400,000 and jdh8 accepted it on 2026-12-07. Put to jdh8 (accept
and flip, or leave `None`); no run queued.

**Flipped (2026-12-10, jdh8).** `decision.instinct.game_level_fit` defaults to
`Some(10)`, with jdh8 accepting the identity move. Over their live undoubled
suit game or higher (`4♥`, `4♠`, any suit bid from the five level), the ladder
bids our suit cheaply when combined length reaches 10 at level four or 11 at
level five, never slam. Pueue 35 (`scripts/ab-game-level-fit-game.sh`,
`5372b053`, ladder vs BBA, 1,638,400/arm/cell), `g10` minus `base` (none / ns
/ ew / both): plain +0.0085 / +0.0021 / +0.0136 / +0.0067 (4/4), PD +0.0053 /
-0.0007 / +0.0096 / +0.0038 (win none / ew / both; ns loss by rule, lower
bound -0.0013, inside delta; recorded, not a veto). Pueue 44 `smoke-game-fit`
MOVED 2/400,000 `smoke-default` `american()` auctions (1NT opener bidding
transfer fit: `- 1NT (2♥) 3♣ (4♥) 5♦`, `1NT - 4♣ (4♠) 5♥`); no byte identity
or `american()` pair (~4 boards/cell), recorded trade-off, not a proof (cf.
2026-12-07 three-level overbid). CLI: `--ns-game-level-fit TRUMPS` overrides
only when given; `14` never bids and spells the two runners' `base` arms.

## Shortness is worth a trump: traced and authored (2026-12-13)

**Scope and method.** Traced 2026-12-13 on anchor `a8225c79` (fifth worklist,
net minus ladder, 409,600 boards, vulnerabilities none and both) in
`ab-results/anchor/2026-12-12-a8225c79/diff.floor.{none,both}.jsonl` (trace
only: sees only boards the net chose to bid). Also re-cut pueue 23's on-disk
`ab-results/game-level-fit/diff.f9.vs.f10.*.jsonl` (`700da77f`, ladder vs
BBA, `scripts/ab-game-level-fit.sh`, 819,200/arm/cell, four cells) by length
in their live suit. Chosen after reading pueue 23 (lead, not verdict); base
moved (game restriction, five-level cut, high-level doubles): sizes only.

**The slice.** In `a8225c79`, "net `4♠`, ladder passes" is 1,906 boards,
+6,012 plain / +4,257 PD IMPs (largest pair positive on both scorers):

| Who had named spades | Boards | Plain | PD |
| --- | ---: | ---: | ---: |
| Partner had, bidder silent | 412 | +1,566 | +1,059 |
| Nobody on our side had bid | 271 | +974 | +677 |
| Both had | 234 | +921 | +600 |
| Partner another suit, bidder silent | 228 | +697 | +470 |
| Partner had, bidder another suit | 219 | +595 | +394 |
| Partner another suit, bidder another suit | 144 | +629 | +677 |
| Bidder had, partner silent | 126 | +356 | +260 |
| Bidder had, partner another suit | 241 | +145 | +8 |

The partner-showed-spades slice is 865 boards (+3,082/+2,053): 316 over their
`4♥` (+1,445/+1,034), 445 over a lower bid (+1,307/+877), 96 over another
game-level bid (+275/+90). True combined spades (unseen by bidder): 9 trumps
343 (+1,462/+1,056), 10: 201 (+579/+381), 8: 183 (+397/+124), 11: 96
(+477/+375), 7: 33 (+98/+70). Shortest side suit: void 119 (+789/+627),
singleton 353 (+1,390/+1,039), doubleton 340 (+930/+512), three 53 (-27/-125).
Over `4♥` by support: four 158 (+746/+573), three 77 (+388/+309), two 36
(+66/-14). Typical: `(1♥) 1♠ (4♥)` holding `Q974.85.8.A87543`, net `4♠` (+11).

Pueue 23 (`f9` minus `f10`) had already lost plain in three cells. Re-cutting
`f9` bids / `f10` passes over their `4♥` or `4♠` by length in their suit:

| Their suit | Boards | Scorer | none | ns | ew | both | Pooled |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| <= 1 card | 6,929 | Plain | +5,275 | +2,263 | +8,023 | +4,707 | +20,268 |
| <= 1 card | 6,929 | PD | +3,839 | +1,118 | +6,210 | +3,537 | +14,704 |
| >= 2 cards | 17,882 | Plain | +976 | -9,482 | +10,116 | -2,394 | -784 |
| >= 2 cards | 17,882 | PD | -3,458 | -13,115 | +5,247 | -5,656 | -16,982 |

Shortness (<= 1) is positive in every cell on both scorers; >= 2 loses pooled
on both. Over their major game: `4♠` over `4♥` void 292 (+1,453/+1,463),
singleton 1,905 (+5,657/+4,748), >= 2 7,861 (+2,496/-4,200); our five-level
bid void 858 (+5,110/+4,212), singleton 3,874 (+8,048/+4,281), >= 2 10,021
(-3,280/-12,782). `4♠` over `4♥` by heart length (plain/PD IMPs/board): void
+4.98/+5.01, singleton +2.97/+2.49, doubleton +0.44/-0.23, three +0.36/-0.55,
four +0.15/-0.98. Over their five-level bid: void 907 (+3,662/+1,551),
singleton 3,484 (-5,228/-12,262), >= 2 6,389 (-17,401/-30,812).

**Why the ladder passes.** `game_level_fit` (default `Some(10)`) needs 10
known trumps (our length plus partner's shown minimum) at the four level and
11 at the five level over their live undoubled suit game or higher. It passes
nine-card (five-level ten) fits with shortness; global nine bleeds on >= 2.

**Authored (default off).** `decision.instinct.game_level_fit_shortness`
(`Option<u8>`) on `InstinctProfile`, default `None` (byte-identical), CLI
`bba-gen --ns-game-level-fit-shortness CARDS`, no web toggle. Under `Some(s)`,
when their live bid is `4♥` or `4♠` and we hold at most `s` cards in it, one
known trump fewer suffices: nine for `4♠` over `4♥`, ten for a five-level bid
over `4♥`/`4♠` (`Some(1)` = singleton or void, `Some(0)` = void); over their
five-level bid it stays plain. `game_level_fit_shortness_is_worth_a_trump`:
over `(1♥) 1♠ (4♥)`, `Q974.5.K872.9853` (four spades, nine known, singleton
heart) bids `4♠` at `Some(1)`, passes at `None`/`Some(0)`; `Q974.52.K87.9853`
(doubleton heart) passes at `Some(1)`. Over `(1♠) 2♥ (4♠)`, `5.Q9742.K87.9853`
bids `5♥` at `Some(1)` (ten known), `5.Q974.K872.9853` passes (nine); over
`(1♥) 1♠ (5♥)`, `Q9742.5.K87.9853` passes.

**The A/B.** Ladder-only rule (net arm never runs it), so `docs/ml-opt-out.md`
section 4 row 1 applies (A/B on ladder arm, `smoke-default` identity of
`american()` as guard). Queued 2026-12-13 as pueue `game-level-fit-shortness`
(`scripts/ab-game-level-fit-shortness.sh`): `--our-floor american-instinct`
vs BBA, 819,200/arm/cell, four cells, one fresh seed; arms `base`, `s1`
(`--ns-game-level-fit-shortness 1`), `s0` (`... 0`). Prediction (plain/PD
IMPs/board): `s1` minus `base` none +0.0064/+0.0047, ns +0.0028/+0.0014, ew
+0.0098/+0.0076, both +0.0057/+0.0043; `s0` minus `base` about +0.0020 plain
per cell (1,150 boards, +6,563/+5,675 pooled). Pre-registered in runner header
(delta 0.002 IMPs/board, plain DD verdict, PD guard, PD loss vs BBA recorded,
no veto): `s1` wins plain 4/4 -> propose `Some(1)` to jdh8 as default; else
`s0` 4/4 -> propose `Some(0)`; neither -> stays `None`, trace worst boards
first. Flip is jdh8's, owing `scripts/smoke-identity.sh` with `default`
(`game_level_fit` moved 2 of 400,000 `american()` auctions). No verdict yet.

**Not authored.** Left as leads, nothing queued: direct `4♠` overcalls when
nobody on our side had bid (271 boards, +974/+677; 200 over `4♥`, +699/+526,
on five to seven spades); raises to `4♠` over a bid below game (445 boards,
+1,307/+877; five-card support 163 +603/+431, four-card 171 +329/+180);
pulling `3NT` to `4♠` after our takeout double (inside the 144-board "another
suit / another suit" slice, +629/+677); the void over their five-level bid.

**Measured (2026-12-13): `s1` wins plain 4/4, `Some(1)` proposed.** Pueue 2
`game-level-fit-shortness` (`scripts/ab-game-level-fit-shortness.sh
ab-results/game-level-fit-shortness`, snapshot `1c3fb169`,
`SEED_BASE=1797124736369638618`) compared `base` (`None`), `s1` (`Some(1)`,
singleton or void), and `s0` (`Some(0)`, void only) on
`decision.instinct.game_level_fit_shortness` on the ladder arm (`--our-floor
american-instinct`, CLI `bba-gen --ns-game-level-fit-shortness CARDS`)
against BBA at 819,200 boards per arm per cell across four vulnerability
cells (none, ns, ew, both; we sit N/S, so ns is us vulnerable against not).
Plain DD is the verdict scorer and PD is the guard (delta = 0.002 IMPs/board;
against BBA a PD loss is recorded and is no veto); pooled over 3,276,800
boards, `s1 - base` fired on 6,664 (+14,315 plain / +10,049 PD IMPs) and
`s0 - base` on 1,072 (+5,366 / +4,692):

| Pair | Cell | Fired | Plain | PD | Plain verdict / PD verdict |
| --- | --- | ---: | ---: | ---: | --- |
| `s1 - base` | none | 1,779 | +0.004786 (0.000741), +3,921 | +0.003510 (0.000701), +2,875 | win / win |
| `s1 - base` | ns | 1,521 | +0.000973 (0.000780), +797 | -0.000254 (0.000758), -208 | win / non-inferior |
| `s1 - base` | ew | 1,784 | +0.007955 (0.000902), +6,517 | +0.006494 (0.000874), +5,320 | win / win |
| `s1 - base` | both | 1,580 | +0.003760 (0.000854), +3,080 | +0.002517 (0.000811), +2,062 | win / win |
| `s0 - base` | none | 293 | +0.001678 (0.000347), +1,375 | +0.001454 (0.000315), +1,191 | win / win |
| `s0 - base` | ns | 233 | +0.001245 (0.000348), +1,020 | +0.001113 (0.000318), +912 | win / win |
| `s0 - base` | ew | 302 | +0.002081 (0.000414), +1,705 | +0.001777 (0.000387), +1,456 | win / win |
| `s0 - base` | both | 244 | +0.001545 (0.000376), +1,266 | +0.001383 (0.000343), +1,133 | win / win |
| `s1 - s0` | none | 1,486 | +0.003108 (0.000655), +2,546 | +0.002056 (0.000627), +1,684 | win / win |
| `s1 - s0` | ns | 1,288 | -0.000272 (0.000698), -223 | -0.001367 (0.000688), -1,120 | non-inferior / loss |
| `s1 - s0` | ew | 1,482 | +0.005874 (0.000802), +4,812 | +0.004717 (0.000784), +3,864 | win / win |
| `s1 - s0` | both | 1,336 | +0.002214 (0.000766), +1,814 | +0.001134 (0.000734), +929 | win / win |

**Against the prediction.** From the runner header's `PREDICTED` block (the
pueue 23 re-cut), `s1 - base` plain / PD IMPs/board were predicted as none
+0.0064 / +0.0047, ns +0.0028 / +0.0014, ew +0.0098 / +0.0076, and both
+0.0057 / +0.0043; measured values are +0.0048 / +0.0035, +0.0010 / -0.0003,
+0.0080 / +0.0065, and +0.0038 / +0.0025. Sign matches everywhere except PD
at ns and cell ordering is preserved, at roughly 0.002 IMPs/board below the
prediction in every cell because `base` now includes the high-level doubles
that were not in pueue 23. For `s0 - base`, about +0.0020 plain was
predicted in every cell; measured values are +0.0017 / +0.0012 / +0.0021 /
+0.0015 (none / ns / ew / both).

- **Read-first check.** On `s1 - base`, all 6,664 divergent boards part at
  our four- or five-level suit bid over their live undoubled `4♥` or `4♠`,
  the bidder holding at most one card in their suit (void 1,068, singleton
  5,596); none parts elsewhere. `base` passes on 5,785 (+11,108 plain /
  +8,274 PD), doubles on 878 (+3,222 / +1,789: the high-level penalty double
  of 2026-12-12, not anticipated by the header's read-first line; replacing
  that double with the fit bid still gains), and bids otherwise on 1. On
  `s0 - base`, all 1,072 are voids (`base` passes 900, +4,426 / +3,939;
  doubles 172, +940 / +753).
- **By shortness (5,785 boards where `base` passes; plain / PD IMPs, per
  board in parentheses).** Void 896, +4,378 / +3,891 (+4.89 / +4.34);
  singleton 4,889, +6,730 / +4,383 (+1.38 / +0.90). Singleton by cell: none
  1,293, +2,001 / +1,406 (+1.55 / +1.09); ns 1,162, -699 / -1,285 (-0.60 /
  -1.11); ew 1,266, +4,250 / +3,603 (+3.36 / +2.85); both 1,168, +1,178 /
  +659 (+1.01 / +0.56). Void by cell: none 245, +1,114 / +975; ns 200, +811 /
  +741; ew 247, +1,420 / +1,229; both 204, +1,033 / +946 (all between +4.0
  and +5.8 plain a board).
- **By our bid and their suit (`base` passes).** `4♠` over `4♥` 2,112,
  +5,877 / +4,333 (+2.78 / +2.05); `5♥` over `4♠` 1,043, +1,266 / +993
  (+1.21 / +0.95); `5♦` over `4♥` 851, +1,651 / +1,023; `5♦` over `4♠` 752,
  +793 / +668; `5♣` over `4♠` 550, +805 / +658; `5♣` over `4♥` 477, +716 /
  +599. Combined: four-level 2,112, +5,877 / +4,333 (+2.78 / +2.05);
  five-level 3,673, +5,231 / +3,941 (+1.42 / +1.07). By their suit: `4♥`
  3,440, +8,244 / +5,955 (+2.40 / +1.73); `4♠` 2,345, +2,864 / +2,319
  (+1.22 / +0.99).
- **By who had named our suit and by seat (`base` passes).** Both 3,216,
  +4,129 / +2,074 (+1.28 / +0.64); partner only 2,387, +6,090 / +5,184
  (+2.55 / +2.17); bidder only 78, +529 / +543; neither 104, +360 / +473.
  By seat: directly over their game 3,298, +8,110 / +6,379 (+2.46 / +1.93);
  in the pass-out seat 2,487, +2,998 / +1,895 (+1.21 / +0.76).
- **By who bought the contract in `s1` (`base` passes).** We 3,823, +5,135
  / -291 (+1.34 / -0.08), of which doubled at the five level 2,293 (+1,445 /
  -625), doubled at the four level 1,028 (+994 / -308), and undoubled 492
  (+2,783 / +740); they 1,962, +5,973 / +8,565 (+3.04 / +4.37): BBA bid on
  over our bid on a third of the boards and those carry more than half the
  plain gain and all of the PD gain.
- **Singleton step (`s1 - s0`, `base` passes).** Five-level bids 3,105,
  +2,338 / +1,332 (+0.75 / +0.43), the thinnest being `5♦` over `4♠` 624
  (+123 / +120); `4♠` over `4♥` 1,780, +4,344 / +3,003 (+2.44 / +1.69).

**Reading.** The void is worth 4 to 6 IMPs a board in every cell and on every
bid. The singleton pays when they are vulnerable (ew) and when nobody is
(none), is thin when both are, and loses when only we are vulnerable (ns:
-0.60 plain / -1.11 PD a board on 1,162 boards), which is why `s1 - s0` is
flat plain and a PD loss at ns. The cell still wins plain for `s1` on the
strength of the void. Much of the gain is BBA taking the push to the five
level, which double-dummy scores as real because BBA actually bids on.
Proposal only, not queued: a vulnerability split that keeps the singleton off
(void only) when we are vulnerable against not would recover about 0.0009
plain and 0.0016 PD IMPs/board at ns. Because it is a cut made after reading
this run, it would need its own fresh-seed A/B and a second knob; the
pre-registered rule does not ask for it.

**Status.** Under the pre-registered rule's first branch, `s1` wins plain
4/4 (thinnest at ns, lower bound +0.00019), with PD winning in three cells
and non-inferior at ns; `s0` also wins 4/4 on both scorers, but the rule
prefers `s1`. Nothing flips on this read; the knob stays `None`. `Some(1)` is
proposed to jdh8 as the default; the flip is his and owes
`scripts/smoke-identity.sh` with `default` (`game_level_fit` itself moved 2
of 400,000 `american()` auctions).

**Flipped (2026-12-13, jdh8).** `decision.instinct.game_level_fit_shortness`
on `InstinctProfile` now defaults to `Some(1)` (was `None`), adopting the
proposal of the measured block above. Over their live undoubled `4♥` or `4♠`,
a singleton or void in their suit makes the ladder's fit bid
(`game_level_fit`, `Some(10)`) on one known trump fewer: nine for `4♠` over
`4♥`, ten for a five-level bid; bids over their five-level calls keep the
plain count (over `(1♥) 1♠ (4♥)`, `Q974.5.K872.9853` now bids `4♠` where it
passed, on nine known spades and a singleton heart, while a doubleton still
passes). Pueue `game-level-fit-shortness`
(`scripts/ab-game-level-fit-shortness.sh`, commit `eba037fb`, read 2026-12-13,
ladder vs BBA, 819,200 boards/arm/cell, 6,664 divergent boards): `s1` won
plain DD 4/4 at +0.0048 / +0.0010 / +0.0080 / +0.0038 IMPs/board (none / ns /
ew / both) and PD +0.0035 / -0.0003 / +0.0065 / +0.0025 (win in three cells,
non-inferior at ns). Recorded with the flip: the singleton alone loses when
only we are vulnerable (1,162 boards, -0.60 plain / -1.11 PD a board); a
void-only split at ns is an unqueued lead. CLI: `bba-gen
--ns-game-level-fit-shortness CARDS` now overrides only when given, and new
`--ns-no-game-level-fit-shortness` sets `None` (`0` means the void, so it
cannot spell off); `scripts/ab-game-level-fit-shortness.sh` spells the new
flag on `base` so a rerun measures the same pairs. Tests:
`game_level_fit_shortness_is_worth_a_trump` asserts default `Some(1)` and
builds its off arm with `None`;
`game_level_fit_bids_the_known_fit_over_their_game` pins `None` to keep
testing the plain count (its singleton hand `4.AQJT842.984.K9` over `1♥ (1♠)
2♥ (4♠)` now bids `5♥` by default). `american_instinct()` moves by design;
`american()` may move where the ladder floors it after our opening
(`game_level_fit` itself moved 2 of 400,000 `american()` auctions). Guard
queued: pueue `smoke-game-level-fit-shortness` (`scripts/smoke-identity.sh
5b186b68 ab-results/smoke-game-level-fit-shortness 400000 default`), control
`5b186b68` being the own-suit jump flip made just before so each guard
isolates one flip; read owed, and `MOVED` owes an `american()` pair
(`scripts/ab-default-flip-american.sh ... --ns-no-game-level-fit-shortness`).

**Identity read (2026-12-13): `american()` identical.** Guard pueue 1
`smoke-game-level-fit-shortness` (`scripts/smoke-identity.sh 5b186b68
ab-results/smoke-game-level-fit-shortness 400000 default`), `9cff1cb2` vs
`5b186b68` (`decision.instinct.game_level_fit_shortness = Some(1)`, seed 1
`american()` self-play): IDENTICAL on all 400,000. Only `american_instinct()`
moves, by design; no `american()` pair or other work owed (`game_level_fit`
moved 2/400,000; net-floored opponents likely miss `4♥`/`4♠` ladder spots).
