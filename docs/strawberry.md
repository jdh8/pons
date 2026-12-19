# Strawberry Polish Club: the `strawberry` system

**Status: first cut measured 2026-11-27, a loss on plan; round 2 measured
2026-11-28, a win in every lane; round 3 (the contested `1♣`) measured
2026-11-29, a win with `(X)` a wash; round 4 (systems on over the 18–20
`1NT` rebid) and round 5 (opener's escape over `1♣ (X) - -`) measured
2026-11-30, both small wins; round 6 (the house Transfer Lebensohl over
their weak jump) measured 2026-11-30, non-inferior / a win, the double
carrying it and the `2NT` relay losing; round 7 (the strong opener's game
drive over it) and round 8 (the same lane three points up) authored
2026-11-30, their measurements queued ([§6](#6-measurement)); round 12 (the
Multi `2♦` with the page's `2NT` table) authored 2026-12-11, both of its
A/Bs owed.**
`pons::strawberry()`, `strawberry_instinct()` and
`strawberry_book()`, the seat names `strawberry` / `strawberry-instinct` /
`strawberry-book` in `bba-gen`, `render-book --system strawberry`,
`card::strawberry_card` and `scripts/ab-strawberry.sh` are on `main`.
Authored: the opening table, the Polish `1♣` through opener's rebid, five
lanes below it (round 2), the `1♣` contested by their double, one-level
overcall or `2♣` (round 3), and Stayman and the major transfers over
`1♣ - 1♦ - 1NT` (round 4), and opener's escape when `1♣ (X)` is passed
round (round 5); over their weak jump to `2♦`/`2♥`/`2♠` the house Transfer
Lebensohl is borrowed (round 6), with a 17+ opener driving to game over
any action of responder's (round 7); the Multi `2♦` in the first three
seats, its continuations the house champion structure with the page's own
`2NT` table over it (round 12).  Everything else is borrowed from the house
book or owed
([§3](#3-chapter-ledger)). `american()` is untouched: its two visibility
changes move no rule.

The spec is jdh8's book, <https://polish.club/> (source in
`~/src/polish.club/src`, one page per agreement; page names below are its
files). The census was read at its commit `cde7a81`; `2D.md` and
`Openings.md` were read again at `53f9317` for round 12.

## 1. What it is

A second system, not a variant. [system-variants.md §2](system-variants.md#2-mechanism--a-variant-is-an-agreements-value-not-a-factory)
rules that a variant of `american()` is an `Agreements` value and never a
factory, and that still holds for variants. Strawberry is not one (jdh8,
2026-11-26: "it's on its own"; BWS 2017 is 2/1, this is a Polish club): nearly
every opening differs, so it has its own factory and its own modules under
`src/bidding/strawberry/`, one per chapter of the book.

This re-opens the "Add Polish Club" entry parked in
[next-steps.md](next-steps.md). The three earlier attempts are in the record:
`polish_club()` and `american_strawberry()` (dropped, CHANGELOG) and `dutch()`
([archive/dutch-system.md](archive/dutch-system.md)). What they paid for
applies here unchanged: the reader and the learned floor are american-tuned,
and a half-built system measures as a loss until both sides of each
convention are authored.

## 2. Assembly

`strawberry(&Agreements)` builds a `System` from four parts:

| Book | Source |
| --- | --- |
| Constructive | `strawberry::openings` and `strawberry::one_club`, then the house subtrees under each opening in `BORROWED` |
| Competitive | the house subtrees under each opening in `BORROWED`; under `1♣` `strawberry::competition`, and what the house keys below `1♣ - 1M - 1NT` |
| Defensive | the house book, whole (jdh8, 2026-11-26: the defensive system is not coupled to the constructive one) |
| Mirror (how we read *their* calls) | the house book: an undeclared opponent does not play a Polish club |

- **Borrowed chapters.** `BORROWED` is `1♦`, `1♥`, `1♠`, `1NT`. Each is a
  `Trie::graft` of the house book's subtree in all four seats, so a chapter
  not yet authored is bid as `american()` bids it and a comparison with
  `american()` prices exactly the authored chapters. It is not the book's
  meaning (`1M - 2♣` is a natural game force there, a relay in the book), so
  a chapter leaves the list in the commit that authors it. `1NT` stays: the
  book's notrump structure is the house's ([§4](#4-census)). The test
  `the_house_book_keys_every_fallback_under_an_opening` guards the graft: a
  house fallback keyed above an opening call would not follow it.
- **One borrowed lane under `1♣`.** The house tables under `1♣` read the
  opening as natural clubs, so nothing there is grafted, with one exception
  (2026-11-28): `1♣ - 1M - 1NT` is the same 12–14 balanced rebid in both
  books, so the house subtree below it (XYZ) is grafted in all four seats.
  It leaves with the Checkback Gladiator tables for those two auctions.
  Since 2026-11-29 the same subtree is also grafted under each contested
  `1NT` rebid that follows a shown major (`1♣ (1♦) X - 1NT`, …, six
  prefixes, `competition::notrump_rebids`).
- **Floors.** `strawberry()` stands on the shipped v6 net under the same
  convention card as `american()`; `strawberry_instinct()` on the
  deterministic ladder. No card slot expresses a Polish club (slot 0 is the
  Watermelon wide `1♣`), so the net is told nothing and reads our `1♣` from
  the opening rule's projection. A board they open is therefore bid exactly
  as `american()` bids it (test
  `borrowed_chapters_and_the_defense_are_the_house_book`).
- **Readings.** `ReadingScope::All` is the default, so every authored call
  reads off its rule: the `1♣` as the union of its three hand types, `1♦` as
  11–20, `1M` as 11–16. Only calls that show a suit they do not name are
  alerted (`strawberry:*` slugs); `strawberry_artificial_calls_are_alerted`
  walks both books.
- **Disclosure to BBA.** `strawberry_card` is the house card under the WJ
  header (EPBot system 2), the only channel that says our `1♣` is forcing and
  may be short. What it gets wrong: WJ's `1♦` and `1M` run to 17, ours to 20
  and 16; WJ opens a Precision `2♣`, a call we do not make yet, and a
  two-suited `2M`, where ours is Muiderberg since round 14 (five and a
  four-card minor). Since round 12 the card's `Multi` row is on and the natural weak
  twos are off, whatever `opening.multi_two_diamonds` says. No row can
  describe the continuations: BBA reads a pass-or-correct `3♥` as hearts,
  and our replies to `2NT` through its own Multi book.
- **The Multi `2♦`.** The opening is Strawberry's rule. Everything below it
  is grafted from a house book built with `opening.multi_two_diamonds` and
  its champion variant on (that structure was authored from the book's
  page), and `strawberry::two_diamonds` then re-owns the `2NT` ask with the
  page's table ([§7.4b](#74b-the-multi-2)).

## 3. Chapter ledger

| Chapter (page) | State | Notes |
| --- | --- | --- |
| Openings (`Openings.md`) | **authored**, one level and the Multi | `1♣!`, `1♦`, `1M`, `1NT`, `2♦!`, `2M!`, `3x`. Late-seat majors from 9. No Ekren `2♣`, minors `2NT`, fourth-seat `2♦!`, gambling `3NT`, Namyats, `4M` or `4NT`: those hands pass or open `3x` |
| `1♣` responses (`1C.md`) | **authored** | both tables; the `4♣!`/`4♦!` Namyats responses are owed. Opener over the balanced `3♦!` bids notrump by points (`3NT`, `4NT` on 18–19, `6NT` on 20+) |
| Negative `1♦` (`1C/1D.md`) | **authored**, two rounds | opener's rebid, responder over `1M` / `2♣` / `2♦!` / `2M`, opener over `1M - 1NT`. Over `2♦!` the house 2NT structure (`two_notrump_rows`, every band one point lower) stands in for the Muppet tree; over `2M` responder places game and opener passes it. Over the 18–20 `1NT` (round 4, [S7](#72-structure)) a table of its own: `2♣!` Stayman on 5–6 with a four-card major, `2♦!`/`2♥!` transfers, `3NT` from 6 with no major, `6NT` on the balanced 16+, and both hands' calls below them (game on 6 or on opener's 19–20). Owed: `3♥!`, `3♠!`, `3NT!` two-suiters, Muppet proper, over the `1NT` rebid `2♠!`, `2NT!`, Puppet, the 5-5 `3♦!`, the splinters, Texas and every contested tail, opener's pass of a passed hand's `1♦` |
| Positive `1M` (`1C/1M.md`) | **authored**, opener's rebid | owed: opener's splinters, the solid-club `3NT` |
| Odwrotka (`1C/1M/2D.md`) | **authored**, reverse 445566 | the page's recommended strong-`2♥` relay structure is owed; opener places game only |
| Checkback Gladiator (`1C/1M/CheckbackGladiator.md`) | **partly authored** | `1♣ - 1♥ - 1♠`: the natural rows, the game-forcing `2♦!` with its answers, the `2♣!` puppet (a minimum with four spades, long hearts or six diamonds; the balanced invitation) with its completion, and opener's rebid over `1NT`. Owed there: the puppet's shaped invitations and 15–17 `3NT`, five of opener's seven game-forcing answers, the `2NT!` club transfer, the direct slam tries. The `1♣ - 1M - 1NT` tables are the house XYZ, **borrowed** |
| Inviting `2M` (`1C/1M/2M.md`) | floor | |
| `1♣ - 1NT`, `2NT` (`1C/1NT.md`) | **authored**, natural rows | the `2♦!` relay and `3♦!` slam try wait for their answers |
| Swapped `2♣`/`2♦` (`1C/2CD.md`) | **authored** | responder places a flat game (capped at 15 points; stronger hands bid on with the floor); opener's splinters over `2♦!` owed |
| Reverse Flannery (`1C/2H.md`) | **interim** | opener bids game directly; `2NT!` lebensohl and the `3♣!`/`3♦!` asks are owed |
| `1♣` competition (`1C/Competition.md`, `Opener.md`) | **partly authored** | over `(X)`, `(1♦)`, `(1♥)`, `(1♠)`: responder's table, opener's rebid over each call, the tables below it and fourth hand's interference over a major transfer. Over `(2♣)`: systems on (Stayman double, major transfers), three points up. Over `(2♦)`/`(2♥)`/`(2♠)`: the house Transfer Lebensohl, **borrowed** from `1NT (2x)` as it stands ([R41](#74a-the-contested-1)), under the strong opener's game drive (R42). Owed: opener's reopening over `(2♦♥♠) - -` and the floor sweep of responder's weak outlets, the structure after `XX`, the transfer preempts and gambling calls, opener's cues and the `2♦!` ask, Landik over `(1NT)`, `(2NT)` and above, their overcall in fourth seat, opener's reopening at the one level |
| `1♦` (`1D*.md`) | borrowed | |
| `1♥`, `1♠` (`1H*.md`, `1S*.md`) | borrowed | |
| `1NT` (`1NT*.md`) | borrowed for good | |
| Multi `2♦` (`2D.md`, read at `53f9317`) | **authored** (round 12), A/Bs owed | the opening in seats one to three; responder's table, the pass-or-correct ladder, `4♣!`/`4♦!` and the `(X)` and `(2M)` tails **borrowed** from the house champion structure; the `2NT` ask as the page has it (`strawberry::two_diamonds`). Owed: the fourth-seat 9–12 form, responder's `3NT` sign-off |
| Muiderberg `2M` (`2M.md`, read at `53f9317`) | **authored** (round 14), A/B queued | the opening in seats one to three; the page's responses and its `2NT` replies; the bars, continuations and `(X)` tails the page leaves out are jdh8's defaults of 2026-12-14 (`strawberry::muiderberg`). Owed: the fourth-seat 9–12 form, tables over their overcall |
| Other preempts (`2C.md`, `2M.md`, `2NT.md`, `4x.md`) | owed | |
| Slam, cuebids, BTU vs Unusual | the house's | |
| Defense (`Defense/*.md`) | out of scope | a separate defensive book if ported, never part of this factory |

**Closing tables.** An artificial call is never left unanswered: where the
page gives no continuation, or the continuation is owed, `one_club.rs`
answers with two rows, to play (`closing_entries`, `place_game`,
`after_odwrotka_step`). Before they existed the floor passed `1♣ - 3♦!`,
`1♣ - 2♠!` and the forcing `1♣ - 1♥ - 1♠` (the last with 21 opposite 9).
They are not the book; each is replaced with its chapter.  One was wrong
until 2026-11-28: the `1♣ - 3♦` table fanned over every seat, so a passed
hand's natural `3♦` invitation was forced to `3NT` (and a 20-count opposite
the real 12–15 game force stopped there).

## 4. Census

Four readers, 2026-11-26, over `render-book` and the source at `f61d3699`,
one per group of pages; classes as in [bws-2017.md §3](bws-2017.md#3-conformance-census).
Rows were not re-checked one by one: treat each as a lead until its prefix is
rendered.

| Pages | Against the house book | Reading |
| --- | --- | --- |
| `1NT.md`, `1NT/2C.md`, `1NT/2R.md` | mostly SAME | Stayman, Jacoby, `2♠` clubs-or-size, `2NT` diamonds, Puppet `3♣`, `3♦` both majors, South African Texas, the quantitative `4NT`, the 5♥-4♠ invitation through `2♦ - 2♥ - 2NT`. PARTIAL: Puppet and garbage/crawling Stayman are narrower, the `3M` splinters only the 3=1=4=5 family. DIFFERS: direct `4M` (a slam try, the book's sign-off), `2♠ - 3♣ - 3♦`, `2♥ - 2♠ - 3♥`/`4♥`. HOLE: `5NT`, the graded super-accepts, opener's `4♣`/`4♦` over `3♦` |
| `1NT/Competition.md` | PARTIAL | `(2♦)`/`(2♠)` Transfer Lebensohl and `(2NT)` match; `(2♥)` has `3♦`/`3♥` transposed; the runouts over `(X)` and the Landy counter differ |
| `1D*.md` | mostly DIFFERS | SAME: `1M`, `3NT`, opener's raises, jump shifts and splinters. The house plays inverted raises (the book: standard with mixed), weak jump shifts (Reverse Flannery `2♥!`, `2♠!` clubs), a natural strong `3♣` (the artificial reverse) |
| `1H*.md`, `1S*.md` | mostly DIFFERS | SAME: `1♠` over `1♥`, splinters, `3NT` choice of games, Reverse Drury with the `2♦` relay, Truscott `2NT` over their double. The house plays a forcing `1NT`, natural 2/1s (the `2♣!` relay, the transfer raise, `1♠ - 2♦!`), Jacoby (Stenberg), limit `3M` (preemptive) |
| `2D.md` | KNOB, drifted | `opening.multi_two_diamonds` with the champion table. Its `2NT` answers no longer match the page ([§7](#7-decisions-owed-to-jdh8)). Since round 12 Strawberry bids the page's table itself ([§7.4b](#74b-the-multi-2)); the house knob is unchanged |
| `2C.md`, `2M.md`, `2NT.md`, `4x.md` | DIFFERS / HOLE | the house `2♣` and `2NT` are strong; Muiderberg `2M` is authored (round 14); no gambling `3NT`, Namyats, `4M` or `4NT` opening |
| `Slam*.md`, `Cuebids.md`, `BTUvsUnusual.md` | PARTIAL | 1430 and the queen ask match; Kickback only for hearts (`rkcb_variant`), no Turbo, no control bids bid; unusual-vs-unusual cues are the other way round |
| `CheckbackGladiator.md` | PARTIAL | XYZ covers the same slots with `2♦` game forcing; its `2♣` puppet and direct `2x` are the classic meanings the page swaps; no `2NT` club transfer |
| `Defense/*.md` | out of scope | recorded for a future defensive book: SAME for overcalls, the takeout double and its advances, Michaels, the unusual `2NT`, Leaping Michaels; KNOB for Rubens advances, Gladiator over `(1M) 1NT`, Landy, Woolsey; HOLE for the reopening and passed-hand tables and everything over their Multi |

Knob states the readers found closer to the book than the default, none
moved here (the borrowed chapters stay byte-identical to the house's):
`rebid.semiforcing_notrump`, `rebid.one_diamond_two_clubs`,
`notrump.stayman_both_majors` and `stayman_5card_max` off,
`competition.nt_3c_transfers`, `competition.uvu_natural_floor` 5,
`opening.multi_two_diamonds`.

## 5. Holes, ranked

By measured cost (§6 attribution, 2026-11-28), most expensive first; the
pre-measurement order was by frequency (1, 2, … 8 below in their old
numbering: 6, 2, 1, 5, 3, 4, 7, 8). Each is one chapter authored whole: both
sides, and the tails where they double or overcall.

1. **Strong hands**: the Muppet tree over `2♦!`, systems on over the 18–20
   `1NT`, the two-suited jumps, slam tries after Odwrotka and the minor game
   forces. In the smoke the floor leapt to a grand slam opposite readings
   with no ceiling (`1♣ - 1♠ - 2NT - 7NT`: responder, with 16, opposite a
   17+ rebid). **Measured**: hands `american` opens `1♥`/`1♠`/`2♣`/`2NT`
   that we open `1♣` cost −4,556 / −5,479 plain (none / both), a third of
   the loss; −0.95 to −1.4 a fired board on the `1♠` and `2♣` hands.
2. **Checkback Gladiator** under `1♣`: the `2♣!` lane, then the three
   `1♣ - 1M - 1NT` tables; `1D/1M/CheckbackGladiator.md` shares the scheme. With 3, the minimum `1♣` (`american` opens `1♦`):
   −2,544 / −3,085 plain, −0.5 to −0.6 a fired board; the node buckets
   cannot split it between this chapter, 3 and 7.
3. **Competition over `1♣`** (`1C/Competition.md`, `Opener.md`): the transfer
   responses over `(X)` and the one-level overcalls, Landik over `(1NT)`,
   opener's rebids. Today the net answers a `1♣` it was trained to read as
   clubs; in the smoke a 13-count passed `1♣ (1♠)`.
   `competition.cachalot_contested_x` is the nearest house code. **Measured** where both arms opened `1♣`:
   −856 / −1,726 plain, −1,971 / −3,097 PD; more sits inside 1 and 2.
   **Authored 2026-11-29 (round 3)** for `(X)`, the one-level overcalls and
   `(2♣)`; the weak jumps to `2♦`/`2♥`/`2♠` borrow the house Transfer
   Lebensohl (round 6); Landik and `(2NT)` and above are still the
   floor's.
4. **The two level**: Ekren, the Multi re-read against the page, Muiderberg,
   the minors `2NT`, their fourth-seat forms. Double-dummy is blind to what a
   preempt obstructs ([measurement.md](measurement.md)). **Measured**:
   passing hands `american` opens `2♦`/`2♥`/`2♠` costs −2,809 / −1,520
   plain even so (21 / 9% of the loss). **The Multi authored 2026-12-11
   (round 12)**, **Muiderberg 2026-12-14 (round 14)**; Ekren and the minors
   `2NT` are still owed.
5. **`1♥` and `1♠`**: the non-forcing `1NT`, the `2♣!` relay, the transfer
   raise, Stenberg, opener's limited rebids; then their competition. **Measured**: the light `1M` openings that
   `american` passes *win* plain (+1,176 / +500) and lose PD (−1,922 /
   −4,134), the doubling bracket; against BBA that is recorded, not a veto.
6. **`1♦`**: standard and mixed raises, Reverse Flannery, the artificial
   `3♣` reverse, the wide range's rebids.
7. **The asks withheld**: `1♣ - 1NT - 2♦!`, `1♣ - 2NT - 3♦!`, the Flannery
   asks, the strong-`2♥` Odwrotka structure, opener's splinters.
8. **Gambling `3NT`, Namyats, `4M`, `4NT`**, and Namyats over `1♣`.

### By lane (2026-11-28)

The node buckets book a board to its opening.  Split instead by the
`strawberry` arm's own auction from the opening through five calls (what
`ab-dump-bucket --by prefix` now prints; here over the boards both arms
opened in the same seat), the first run's none cell reads as below.  These
are the losing lanes among the 45 most frequent, which together carry
−4,628 plain of the cell's −13,117; the rest is a long tail, mostly
contested.  The both cell was not sliced.

| Lane | Boards | Fired | Plain | PD | Plain / fired | What it is |
| --- | --- | --- | --- | --- | --- | --- |
| `1♣ (2♣) - - -` | 387 | 333 | −620 | +176 | −1.86 | item 3: we pass out their `2♣` with game on (46 boards `2♣` against `4♥`) |
| `1♣ - 1♠ - 1NT` | 1,323 | 892 | −605 | −641 | −0.68 | item 2: no checkback; **borrowed XYZ, round 2** |
| `1♣ - 1♥ - 1♠` | 1,594 | 1,102 | −603 | −667 | −0.55 | item 2: `1NT` on the invitation, passed (119 boards against `3NT`); **puppet, round 2** |
| `1♣ - 1♠ - 2♦` | 941 | 523 | −352 | −385 | −0.67 | item 1: Odwrotka slam judgement, both ways (`4♠` against `6♠` 44, `6♠` against `4♠` 26); over `1♥` it washes (+9) |
| `1♣ - 1♦ - 2♠` | 224 | 153 | −271 | −332 | −1.77 | item 1: responder raises, opener bids six over the raise (36 boards); **round 2**, with `2♥` (−37) |
| `1♣ - 3♦ - 3NT` | 172 | 106 | −243 | −316 | −2.29 | the closing table: slams missed, and the passed-hand bug; **round 2** |
| `1♣ - 1♦ - 2♦` | 584 | 509 | −234 | −335 | −0.46 | item 1: no Stayman or transfer (`3NT` against `4M` 59); **round 2** |
| `1♣ - 1♥ - 1NT` | 712 | 468 | −191 | −151 | −0.41 | item 2: **borrowed XYZ, round 2** |
| `1♣ - 2♠ - 3NT` | 170 | 123 | −174 | −224 | −1.41 | the closing table: `3NT` on 15 opposite a diamond invitation |
| `1♣ - 1♦ - 1NT` | 993 | 907 | −170 | +73 | −0.19 | item 1, [S7](#72-structure): the floor passes on 5 and 6 HCP (415 boards) and never looks for a major; **round 4** |
| `1♣ - 1NT - 2NT` | 202 | 201 | −164 | −318 | −0.82 | the invitation on 14–15 |
| `1♣ - 2♣ - 2NT`, `1♣ - 2♦ - 2NT` | 544 | 299 | −262 | −364 | −0.88 | item 1: the minor game forces, flat game only |
| `1♣ - 1♠ - 2NT` | 214 | 91 | −117 | −125 | −1.29 | item 1: the 17+ notrump rebid, the floor's |
| `1♣ - 1♦ - 1♠` | 538 | 414 | −113 | −623 | −0.27 | the wide `1M` rebid |
| `1♣ - 1♦ - 1♥` | 805 | 657 | +0 | −1,055 | +0.00 | the same, PD only |

Read with the ranking above: items 1 and 2 are each about −1,400 plain in
this cell, spread over five or six lanes apiece, and the single worst lane
is competition.  The closing tables are a chapter of their own, about −580.

Beyond the book: the floor was never trained on these auctions (the
`strawberry-instinct` arm prices it), and a Strawberry corpus is retrain work,
deferred with the rest ([next-steps.md](next-steps.md)).

## 6. Measurement

`scripts/ab-strawberry.sh`, three arms on one seed, vs BBA 2/1, two cells:

| Arm | Flags | Reads |
| --- | --- | --- |
| `advanced` | none | the control, `american()` |
| `strawberry` | `--our-floor strawberry` | the system, `diffpair strawberry advanced` |
| `strawberry-instinct` | `--our-floor strawberry-instinct` | the floor under it, `diffpair strawberry-instinct strawberry` |

Plain DD is the verdict and PD the guard ([measurement.md](measurement.md)).
A loss is expected and on plan for a half-built system; what the run is for
is `ab-dump-bucket --by node`, which re-ranks §5 by measured cost. Because
the borrowed chapters and the defense are the house's, every divergent board
starts at an opening call or under `1♣`. Two things the run cannot say: BBA
defends a WJ card that misstates our `1♦` and `1M` ranges, and double-dummy
is blind to what the nebulous `1♣` concealed.

**Read 2026-11-27** (pueue task 43, snapshot `fae1bb9a` on `f61d3699`,
seed 1795771032426658059, 204,800 boards per arm per cell, results in
`ab-results/strawberry/`). IMPs a board, 95% CI in brackets:

| Pair | Fired | Plain none | Plain both | PD none | PD both |
| --- | --- | --- | --- | --- | --- |
| `strawberry` vs `advanced` | 18.3% / 18.5% | −0.0640 [±0.0103] | −0.0835 [±0.0132] | −0.0870 [±0.0118] | −0.0995 [±0.0153] |
| `strawberry-instinct` vs `strawberry` | 27.7% / 26.0% | −0.3371 [±0.0133] | −0.4133 [±0.0168] | −0.3424 [±0.0152] | −0.4941 [±0.0191] |

- **The system: a loss, on plan** for a first cut with half its chapters
  borrowed. About 0.07 IMPs a board plain, −0.35 to −0.45 per fired board;
  plain carries most of it, so this is bidding, not the doubling bracket.
- **The floor under it is worth more than under `american`**: the learned
  floor beats the ladder by +0.337 / +0.413 plain and +0.342 / +0.494 PD,
  where on `american` the M32 v6 floor's paired worth is about +0.265 plain
  and +0.392 PD ([bba-gap-campaign.md](bba-gap-campaign.md)). Never trained
  on a Polish `1♣`, it still covers the unauthored ground better than the
  ladder does; that is no reason to leave the holes to it.
- **Attribution** (pueue task 44, `ab-results/strawberry/bucket.*.txt`,
  read 2026-11-28). By side, our openings carry 71 / 74% of the plain loss
  (none / both) and the openings where we pass and they open 28 / 23%; BBA's
  own divergences over our card are −46 / −536 plain. The top 60 nodes
  carry 77 / 70% of plain, almost all of it at the opening call itself: a
  node bucket files a board at its first divergence, so whatever follows a
  Polish `1♣` is booked to that opening. §5 is re-ranked from it.
- **The floor's worth is diffuse**: 25 thousand nodes, the top 40 carry 8%
  of PD. They-open auctions, the house defense, carry 57 / 59% of the
  `strawberry-instinct` plain loss, so most of what the learned floor is
  worth here is not under the Polish `1♣`.

**Round 2, queued 2026-11-28** (`scripts/ab-strawberry-lanes.sh`,
`ab-results/strawberry-lanes/`, 409,600 boards per arm per cell).  Five
lanes of the table in [§5](#by-lane-2026-11-28), −2,184 plain in the first
run's none cell: the house XYZ borrowed under `1♣ - 1M - 1NT`, the `2♣!`
puppet over `1♣ - 1♥ - 1♠`, the house 2NT structure under `1♣ - 1♦ - 2♦!`,
responder's placement over `1♣ - 1♦ - 2M`, and opener's rebid over
`1♣ - 3♦!`.  Strawberry takes no knob, so the arms are two binaries on one
seed: `before` (`d6552f49`) and `strawberry` (the snapshot), with `advanced`
as before.  `strawberry` against `before` prices the round, and `--by node`
files each board at the lane that moved it.  `american` is byte-identical
across the round (`smoke-default --count 20000 --seed 1`, dev profile, both
dumps `558a7fe7…`).

**Read 2026-11-28** (pueue task 50, snapshot `5b735e33` (the tree of `409cbeb6`),
seed 1795863219272875748, 409,600 boards per arm per cell). IMPs a board,
95% CI in brackets:

| Pair | Fired | Plain none | Plain both | PD none | PD both |
| --- | --- | --- | --- | --- | --- |
| `strawberry` vs `before` | 1.07% / 1.13% | +0.0109 [±0.0017] | +0.0146 [±0.0022] | +0.0110 [±0.0019] | +0.0151 [±0.0025] |
| `strawberry` vs `advanced` | 17.6% / 17.8% | −0.0475 [±0.0072] | −0.0661 [±0.0092] | −0.0739 [±0.0083] | −0.0828 [±0.0107] |

- **The round wins, both cells, both scorers**, +1.0 to +1.3 IMPs a fired
  board. Every lane wins in both cells (`--by node`, all buckets, plain
  none / both): borrowed XYZ under `1♣ - 1M - 1NT` +1,864 / +2,290, the
  `2♣!` puppet over `1♣ - 1♥ - 1♠` +1,127 / +1,729, responder's placement
  over `1♣ - 1♦ - 2M` +664 / +948, the 2NT structure under `1♣ - 1♦ - 2♦!`
  +638 / +755, opener over `1♣ - 3♦!` +187 / +264. The worst single nodes
  are slam judgement inside those lanes (`1♣ - 1♦ - 2♠ - ⟨3NT vs -⟩`,
  `1♣ - 1♥ - 1NT - ⟨2♦ vs 3NT⟩`), −25 to −40 apiece; nothing to trace.
- **Where the system stands**: about 0.05 / 0.07 plain behind `advanced`,
  narrower than the first run's 0.064 / 0.084 (other deals, and the house
  default took the semiforcing `1NT` between). By lane (`--by prefix`) the
  worst are now the wide `1M` rebid (`1♣ - 1♦ - 1♥` −339 / −1,164 plain,
  −2,402 / −3,403 PD; `1♣ - 1♦ - 1♠` +15 / −610), opener's jumps over our
  negative double of their overcall (`1♣ (1♥) X - 4♠`, `1♣ (1♠) X - 3NT`,
  −1.6 to −3.4 a fired board), and the invitation `1♣ - 1NT - 2NT` (−352 /
  −633). `1♣ - 1♠ - 1NT` still trails `advanced` (−157 / −431) after its
  win over `before`.

**Round 3, queued 2026-11-29** (`scripts/ab-strawberry-lanes.sh`,
`BEFORE_SHA` `9d2b7122`, `ab-results/strawberry-competition/`, 409,600
boards per arm per cell).  The contested `1♣`, `strawberry::competition`.
What they do over our `1♣` (round 2's none cell, 138,964 openings at both
tables): nothing 58.2%, `(1♠)` 8.9%, `(1♦)` 8.4%, `(1♥)` 8.3%, `(X)` 2.9%,
`(2♣)` 2.3%, `(1NT)` 2.2%, a weak jump to `2♦`/`2♥`/`2♠` 6.1%, higher 2.6%.
BBA's overcalls are natural, its `2♣` included (5.5 clubs and 13.4 HCP on
average), and its double is strong (16.5 HCP on average, never under 12).
The round authors `(X)`, the three one-level overcalls and `(2♣)`: 30.8 of
the 41.8 points.  Before it the floor passed `(2♣)` on 72% of hands; in six
shards 100 of those 875 passes held 9+ HCP, and of the 529 times `2♣` was
passed out opener held 15+ on 125.

Three things this run cannot say.  BBA is told nothing about the transfers:
the WJ card has no row for them, so it reads our `1♥` over `(1♦)` as hearts
and our double as negative.  Double-dummy does not see who leads, which is
half of what a transfer to `1NT` or a one-level completion is for.  And a
call the floor makes at a node whose table rejects the hand is read by the
table below it, which is why every table a transfer leads to is total.

The borrowed `1♥`/`1♠` chapters took the semiforcing `1NT` with the house
default on 2026-11-27, after this run; the book's own `1M - 1NT` is
non-forcing (§5 item 5), so that moves toward it.

**Read 2026-11-29** (pueue task 54, snapshot `ac009d0f` on `9d2b7122`,
seed 1795893445672956072, 409,600 boards per arm per cell). IMPs a board,
95% CI in brackets:

| Pair | Fired | Plain none | Plain both | PD none | PD both |
| --- | --- | --- | --- | --- | --- |
| `strawberry` vs `before` | 2.92% / 2.91% | +0.0168 [±0.0026] | +0.0172 [±0.0034] | +0.0188 [±0.0031] | +0.0156 [±0.0041] |
| `strawberry` vs `advanced` | 17.7% / 17.8% | −0.0339 [±0.0071] | −0.0530 [±0.0091] | −0.0570 [±0.0082] | −0.0695 [±0.0105] |

- **The round wins, both cells, both scorers**, +0.58 to +0.65 IMPs a
  fired board. By lane (`ab-dump-bucket --by lane`, plain none / both, PD
  in brackets): `(1♦)` +2,765 / +2,621 (+2,643 / +1,856), `(1♥)` +1,902 /
  +2,016 (+2,396 / +2,161), `(1♠)` +861 / +1,618 (+2,107 / +2,637), `(2♣)`
  +1,316 / +778 (+603 / −133), `(X)` +46 / +18 (−46 / −150).
- **`(X)` is a wash, traced.** The transfers win; the leak is responder's
  pass on the weak hand with a major, where the floor bid a natural `1M`
  (`1♣ (X) ⟨- vs 1♥⟩` and `⟨- vs 1♠⟩`, −1.2 to −2.6 a fired board, about
  −420 plain in the none cell). `1♣ (X)` is passed out on 146 / 154 boards
  against 102 / 107 before, and against `advanced` that prefix alone is
  −567 plain on 82 boards at none, −6.9 a board: opener's escape over
  `1♣ (X) - (-)` is the floor's (R30's forcing-pass structure is
  unauthored), and a Polish `1♣` may hold two clubs. Opener's escape is
  authored as round 5 (R40), measured alone.
- **Where the system stands**: about 0.034 / 0.053 plain behind
  `advanced`, against round 2's 0.048 / 0.066 on other deals. The worst
  prefixes are still the wide `1M` rebid (`1♣ - 1♦ - 1♥` −324 plain,
  −2,011 PD at none), `1♣ - 1♠ - 2♥` (−510), `1♣ (X) - - -` (−567), and
  the invitation `1♣ - 1NT - 2NT` (−296).

**Round 4, queued 2026-11-29** (same runner, `BEFORE_SHA` `7c97d0e5`,
`ab-results/strawberry-strong-notrump/`, 409,600 boards per arm per cell).
One lane, [S7](#72-structure): systems on over `1♣ - 1♦ - 1NT`, as a table
of Strawberry's own (`after_strong_notrump` in `one_club.rs`).  After the
negative `1♦` responder holds 0–6 any, 7–11 with no major, or a balanced
16+, so only the weak hand can hold a major and the house `1NT` tree's two
dozen packages reduce to Stayman and the two transfers on bands three
points lower: 3NT breaks even near 24 HCP
([notrump-game-threshold.md](notrump-game-threshold.md)), so 6 bids game, 5
invites and opener accepts on 19–20.  The lane was −170 plain / +73 PD on
993 boards in the first run's none cell, so expect about 2,000 boards a
cell here and a small number.  Not authored, the floor's: the page's
`2♠!`, `2NT!`, Puppet, the 5-5 `3♦!`, the splinters and Texas, and every
tail where they double or overcall.  `american` is untouched (the change is
in `strawberry/one_club.rs` alone); `smoke-default` was not re-run.

**Read 2026-11-30** (pueue task 58, snapshot `11976500` = tree of
`26cea56e`, seed 1795947758612247320, 409,600 boards per arm per cell).
IMPs a board, 95% CI in brackets:

| Pair | Fired | Plain none | Plain both | PD none | PD both |
| --- | --- | --- | --- | --- | --- |
| `strawberry` vs `before` | 0.23% / 0.23% | +0.0013 [±0.0007] | +0.0025 [±0.0009] | +0.0003 [±0.0008] | +0.0015 [±0.0011] |
| `strawberry` vs `advanced` | 17.7% / 17.8% | −0.0324 [±0.0071] | −0.0435 [±0.0091] | −0.0570 [±0.0082] | −0.0595 [±0.0105] |

- **The round wins plain in both cells** (+523 / +1,023 IMPs on 925 / 926
  boards, +0.57 / +1.11 a fired board); PD is non-inferior at none and a
  win at both. Every divergence is at `1♣ - 1♦ - 1NT` (`--by node`), about
  half the 2,000 boards guessed.
- **What wins**: the transfers over the pass (`⟨2♥ vs -⟩` +98 / +87 in
  first seat, `⟨2♦ vs -⟩` +28 to +86 a seat), and `3NT` over the pass in
  second to fourth seat (+30 to +100).
- **What gives back, mostly PD**: Stayman over the pass in first seat
  (`⟨2♣ vs -⟩` −37 / +32 plain, −111 / −72 PD on about 100 boards), `3NT`
  over the pass in first seat (−10 / −16 plain, −66 / −75 PD), and the
  transfer with five hearts that ends in `4♥` where the floor's `3NT` took
  more tricks (`⟨2♦ vs 4♥⟩`, −6 to −29 a seat). `6NT` on the balanced 16+
  loses 11–13 IMPs on the two boards where `7NT` makes.
- **Where the system stands**: −0.032 / −0.044 plain behind `advanced`,
  against round 3's −0.034 / −0.053 on other deals.

**Round 5, queued 2026-11-29** (same runner, `BEFORE_SHA` 99129424,
`ab-results/strawberry-double-escape/`, 409,600 boards per arm per cell).
One node, R40: opener's escape over `1♣ (X) - -`, from round 3's trace.
About 150 boards a cell reach it, so read `bucket.node.*.txt` at
`1♣ X - -` and its leading-pass twins, not the headline. The control is
the commit before, which already carries the default-on responsive double
after an overcall in the borrowed house defense, so only the escape
differs between `before` and `strawberry`.

**Read 2026-11-30** (pueue task 60, commit `f1039578`, seed
1795976308001029704, 409,600 boards per arm per cell). IMPs a board, 95%
CI in brackets:

| Pair | Fired | Plain none | Plain both | PD none | PD both |
| --- | --- | --- | --- | --- | --- |
| `strawberry` vs `before` | 60 / 62 boards | +0.0009 [±0.0003] | +0.0012 [±0.0004] | +0.0008 [±0.0003] | +0.0011 [±0.0004] |
| `strawberry` vs `advanced` | 17.7% / 17.8% | −0.0259 [±0.0071] | −0.0321 [±0.0091] | −0.0514 [±0.0082] | −0.0503 [±0.0105] |

- **The escape wins, both cells, both scorers**: +362 / +476 plain on 60 /
  62 boards, +6.0 / +7.7 a fired board. Fewer boards diverge than reach
  the node, because on five clubs opener still passes, as the floor did.
- **`1♦` on three over the floor's pass carries it**: `⟨1♦ vs -⟩` +259 /
  +349 plain on 33 / 36 boards across the three seats. The major escapes
  and `1NT` over the pass add +80 / +123. The losses are single boards: an
  escape at the one level where the floor jumped (`⟨1♠ vs 2♠⟩` −17 once at
  both) and `1♦` where the floor bid `1♥` (−2 / −3).
- **Where the system stands**: −0.026 / −0.032 plain behind `advanced`
  (other deals than round 4's −0.032 / −0.044).

**Round 6, queued 2026-11-30** (same runner, `BEFORE_SHA` `a4edfb89`,
`ab-results/strawberry-weak-jumps/`, 409,600 boards per arm per cell).
Their weak jump over our `1♣`, [R41](#74a-the-contested-1): "treat
`1♣ (2♣+)` like `1NT (2♣+)`", whose page plays Rubinsohl.  The MVP is the
house Transfer Lebensohl under `1NT (2♦)`, `(2♥)`, `(2♠)`, grafted as it
stands: the subtree below the overcall and the overcall's guarded sections
on the `1NT` node (`Trie::graft_fallbacks`).  Rubinsohl, or a structure
with the strength shifted, replaces it only by beating it.  What this
leaves alone: every gate is figured opposite 15–17, three points above
our `1♣`, so responder invites and bids game light opposite the 11–14
balanced hand, and opener's rebids treat a strong or unbalanced `1♣` as a
notrump; BBA's `1NT (2♦)` is read as a Multi, so the `(2♦)` leg comes from
a house book with that disclosure off; and the lane ends where the house
lane ends (responder's second call after a transfer is mostly the floor's).
The weak jumps were 6.1% of our `1♣` openings in round 2's none cell.

**Read 2026-11-30** (pueue task 66, commit `0f9f1654`, seed
1796029233381165479, 409,600 boards per arm per cell). IMPs a board, 95%
CI in brackets:

| Pair | Fired | Plain none | Plain both | PD none | PD both |
| --- | --- | --- | --- | --- | --- |
| `strawberry` vs `before` | 0.62% / 0.58% | +0.0013 [±0.0016] | +0.0027 [±0.0019] | +0.0006 [±0.0017] | +0.0012 [±0.0020] |
| `strawberry` vs `advanced` | 17.9% / 18.0% | −0.0293 [±0.0071] | −0.0461 [±0.0091] | −0.0554 [±0.0082] | −0.0633 [±0.0105] |

- **Non-inferior at none, a win at both; PD non-inferior in both.** Every
  overcall is plain-positive in both cells (`--by lane`, none / both):
  `(2♦)` +132 / +687, `(2♥)` +172 / +288, `(2♠)` +237 / +146. PD dips
  below zero only on `(2♦)` at none (−53) and `(2♠)` at both (−20).
- **The optional double carries it**: responder's `X` where the floor did
  something else, +346 / +637 plain and +793 / +1,102 PD on 569 / 549
  boards (direct node, all seats). The invitational-plus `3♥` adds
  +203 / +372 plain. `3♦` (+159 / +243) and `3♣` (+2 / +182) win plain
  but lose PD (−161 / −156, −124 / −62).
- **The `2NT` relay loses**: −221 / −575 plain and −493 / −919 PD on
  225 / 228 boards, mostly where the floor passed. By prefix,
  `1♣ (2♠) 2NT - 3♣` costs −230 plain at both. The worst boards traced
  are the strong opener's forced `3♣` passed out where the floor's
  pass let opener reopen in its own suit. Round 7 breaks the relay for
  17+, so it re-prices this bucket.
- **Responder's second call onwards** (the floor's): −169 / −39 plain,
  +293 / +465 PD.
- **Where the system stands**: −0.029 / −0.046 plain behind `advanced`
  (other deals than round 5's −0.026 / −0.032).

**Round 7, queued 2026-11-30** (same runner, `BEFORE_SHA` `0f9f1654`,
`ab-results/strawberry-weak-jump-drive/`, 409,600 boards per arm per cell).
jdh8's hypothesis: whichever Lebensohl we play, any action of responder's
over their weak jump is worth game opposite the strong leg, and a
responder too weak for that passes.  Round 6's graft breaks it on opener's
side: over the natural `2M` a 17+ opener passes without three trumps, the
forced `3♣` over the relay can be passed out, and the run from the
optional double is a partscore.  Round 7 authors opener's half
([R42](#74a-the-contested-1)) as exact nodes over the grafted sections; an
opener short of 17 points leaves them without mass and the borrowed table
answers.  Not in this round, each its own arm: the floor of responder's
weak outlets (5 HCP on the natural `2M`, 6 on the relay today; jdh8: it
needs its own sweep against the 17+ opener), opener's reopening over
`1♣ (2x) - -` (the seat is the floor's; `(2♣)` has R39), and the three-point
shift of the upper bands opposite the weak notrump.  The surface is small
(a strong `1♣`, a weak jump and an acting responder): read it per fired
board in the three overcall nodes, not as a headline.

**Read 2026-12-01** (pueue task 67, snapshot `b2ca68c6` = tree of
`3bcb015e`, seed 1796036952440903603, 409,600 boards per arm per cell).
IMPs a board, 95% CI in brackets:

| Pair | Fired | Plain none | Plain both | PD none | PD both |
| --- | --- | --- | --- | --- | --- |
| `strawberry` vs `before` | 0.07% / 0.07% | +0.0005 [±0.0005] | +0.0008 [±0.0007] | +0.0003 [±0.0006] | +0.0005 [±0.0008] |
| `strawberry` vs `advanced` | 17.8% / 17.9% | −0.0257 [±0.0071] | −0.0357 [±0.0091] | −0.0535 [±0.0082] | −0.0587 [±0.0105] |

- **Non-inferior at none, a win at both; PD non-inferior in both.** By
  overcall (plain none / both): `(2♦)` +93 / +175, `(2♥)` +86 / +46,
  `(2♠)` +40 / +119.  By responder's call: the `2NT` relay +262 / +386
  plain (+235 / +349 PD) on 89 / 101 boards, so breaking the relay for
  17+ repairs most of round 6's relay loss; the natural `2♥`/`2♠`
  +80 / +156.
- **The drive over the double loses**: responder's `X` −123 / −202 plain,
  −131 / −212 PD.  It is all one bucket: over `(2♥) X` or `(2♠) X` the
  17+ opener bids `3NT` where the before arm sat (−144 / −212 plain on
  66 / 54 boards); the double's other answers are flat (+1 / +0) and
  `(2♦) X` gains (+20 / +10).  On the worst boards sitting beat `3NT`
  by 8–14 IMPs, so opener's sit over the double should be widened.
- **Probe 2026-12-01** (jdh8: the sit should depend on opener's defense in
  their suit, length and HCP).  Re-diffed with `--jsonl`, the 120 boards
  of that bucket (none + both) by opener's holding in their suit: two
  cards 17 boards, −3.1 IMPs a board; three cards 103 boards, −2.9.  By
  honour HCP in the suit there is no gradient (−0.8 to −7.5 a board,
  noisy, every bucket negative); the boards are 15–23 HCP and all lose.
  So the double is worth sitting on any two or three cards in their suit,
  whatever the stopper: the `3NT` gate's `len(their, ..=3)` in
  `drive_over_double` would become `..=1`.

**Round 10, queued 2026-12-01** (same runner, `BEFORE_SHA` `2f8b7fac`,
`ab-results/strawberry-double-sit/`, 409,600 boards per arm per cell).
The probe above, authored (jdh8): over `1♣ (2♥) X -` and `1♣ (2♠) X -`
the 17+ opener passes with two or more of their major, and bids `3NT` on
a stopper only with a singleton or void; game in the other major on five
and at most two trumps stays first.  `(2♦) X` keeps round 7's `3NT` (it
gained there).  Read at `1♣ (2M) X -` in `bucket.node.*.txt`.

**Read 2026-12-01** (pueue task 76, snapshot `e333a4a3`, seed
1796118312632016540, 409,600 boards per arm per cell). IMPs a board, 95%
CI in brackets:

| Pair | Fired | Plain none | Plain both | PD none | PD both |
| --- | --- | --- | --- | --- | --- |
| `strawberry` vs `before` | 0.03% / 0.02% | +0.0002 [±0.0003] | +0.0003 [±0.0003] | +0.0005 [±0.0003] | +0.0005 [±0.0003] |
| `strawberry` vs `advanced` | 17.8% / 17.9% | −0.0277 [±0.0071] | −0.0354 [±0.0091] | −0.0502 [±0.0081] | −0.0549 [±0.0105] |

- **Non-inferior at none, a plain win at both; PD a win in both.** All
  105 / 82 divergent boards are opener's call over `1♣ (2♥) X -` or
  `1♣ (2♠) X -`, so the scope held. The sit against round 7's `3NT`:
  over `(2♥)` +47 / +40 plain on 48 / 38 boards (+74 / +78 PD), over
  `(2♠)` +53 / +93 on 52 / 40 (+102 / +140). The sit against a `3♣`
  rebid, 5 / 4 boards, is flat (+1 / +2).
- Smaller a board than round 7's loss suggested: there `3NT` cost
  −2.2 / −3.9 a board (−144 / −212 on 66 / 54 boards); here the sit gains
  +1.0 / +1.7 a board (+100 / +133 on 100 / 78). Different seeds, so not
  paired.
- **Where the system stands:** −0.028 / −0.035 plain behind `advanced`.
- Full bucket list: `ab-results/strawberry-weak-jump-drive/bucket.node.full.*.txt`
  (the runner's `--top 60` cuts the winners).
- **Where the system stands**: −0.026 / −0.036 plain behind `advanced`.

**Round 8, queued 2026-11-30** (same runner, `BEFORE_SHA` `fbb10dd9`,
`ab-results/strawberry-weak-jump-shift/`, 409,600 boards per arm per cell).
The first challenger to round 6's MVP ([R41](#74a-the-contested-1)): the
same house tables, three points up.  The graft dials them
(`Rules::with_strength_dial`, the deviation panel's antisymmetric dial
scoped to one table): opener's points measure three more and responder's
three fewer, which is the gap between the house's 15–17 and the balanced
`1♣`.  So the transfers and the cue ask 12–13+, the weak outlets reach
11, and the natural `2M` and the relay start at 8 and 9 HCP.  The
readings stay the authored ones: the calls disclose the house ranges, so
the floor behind a dialled call reads it three points light.  Round 7's
17+ nodes are Strawberry's own and are not dialled.  Read as round 6:
`bucket.node.*.txt` by overcall and by responder's call, the relay and
the double first.  Rubinsohl, the book's structure, is still owed as a
challenger.

**Read 2026-12-01** (pueue task 72, snapshot `4efd7dac` on `fbb10dd9`,
seed 1796086467136472242 — a different seed from round 9's — 409,600
boards per arm per cell). IMPs a board, 95% CI in brackets:

| Pair | Fired | Plain none | Plain both | PD none | PD both |
| --- | --- | --- | --- | --- | --- |
| `strawberry` vs `before` | 0.43% / 0.41% | −0.0006 [±0.0012] | −0.0002 [±0.0015] | +0.0017 [±0.0013] | +0.0027 [±0.0016] |
| `strawberry` vs `advanced` | 17.8% / 17.8% | −0.0281 [±0.0071] | −0.0407 [±0.0091] | −0.0552 [±0.0082] | −0.0603 [±0.0105] |

- **Plain non-inferior in both cells, PD a win in both.** Plain lower
  bounds are −0.0018 / −0.0017 (above −δ = −0.002); not a plain win, so
  it ties round 6 (`fbb10dd9`) on the verdict scorer rather than beating
  it. By overcall, plain none / both (PD none / both): `(2♦)` +87 / −77
  (+356 / +404); `(2♥)` −48 / −24 (+273 / +274); `(2♠)` −305 / +30
  (+60 / +433).
- **Extra passes where round 6 acted** (924 / 879 boards): −134 / +258
  plain, +443 / +1,015 PD. Every divergence is on responder's first call
  over the overcall (the call the dial moves); the dial makes responder
  pass more (the natural floor is 8 HCP), and PD likes it much more than
  plain. Across both cells together, the extra passes cost −213 plain
  over `(2♦)` and are +16 over `(2♠)`.
- **The `2NT` relay is the loss** (364 / 349 boards): −183 / −253 plain,
  −168 / −277 PD — across both cells together, −249 plain over `(2♥)`
  and −168 over `(2♠)`. The dialled relay starts at 9 HCP, and the relay
  answers' readings are not dialled.
- **Other first-call movers:** double (143 / 131 boards) is −108 / −46
  plain, +200 / +270 PD; natural `2♥`/`2♠` is +169 / +16 plain,
  +243 / +174 PD.
- **Where the system stands:** −0.028 / −0.041 plain behind `advanced`
  on this seed. Full bucket lists:
  `ab-results/strawberry-weak-jump-shift/bucket.node.full.*.txt` and
  `bucket.lane.*.txt`.

**Round 9, queued 2026-12-01** (same runner, `BEFORE_SHA` `fbb10dd9`, two
challengers on one seed: `ab-results/strawberry-rubinsohl-weak/` and
`ab-results/strawberry-rubinsohl-strong/`, 409,600 boards per arm per
cell).  Rubinsohl, the book's own structure for R41, as exact nodes over
round 8's dialled graft (`rubinsohl_entries`).  Over `(2♦)`: `2M` natural
5–10 points, `2NT!` to clubs, `3♣!` Stayman, `3♦!`/`3♥!` to the majors
from 11, `3♠!` the club game force.  Over `(2♥)`: `2♠` natural, `2NT!`
and `3♣!` to the minors, `3♦!` Stayman for spades, `3♥!` to spades from
11, `3♠!` the club game force.  Over `(2♠)`: `2NT!`, `3♣!`, `3♦!` to
clubs, diamonds, hearts, `3♥!` the club game force, the cue Stayman for
hearts.  Stayman and the club force are game forces from 13; `3NT` from
13 on a stopper; the double as the borrowed one (2–3 in their suit, 8+
HCP).  Opener completes, or with 17+ drives: game in a major on three,
`3NT` on a stopper, else the cue (round 7's `over_drive_cue` answers it);
opposite an invitational major transfer the game raise and `3NT` start at
13.  Over Stayman: the asked major, `3NT` on a stopper, else the cue
(over `(2♠)`, the longer minor at four).  Over the club force: `3NT` on a
stopper, else `4♣`.  Round 7's relay nodes go with the relay.

The two arms differ only in the transfers the page leaves at any strength
(`2NT!`, `3♣!` to diamonds, `3♦!` to hearts over `(2♠)`; jdh8: "maybe
6+, FG against 17+"): **weak** takes them on a six-card suit from 6 HCP
(`WEAK_TRANSFER_HCP = Some(6)`, the committed default), **strong** keeps
them to 11+ and the weak six-card hand passes (`None`, a snapshot of the
one-line change).  Both measure against round 6 as round 8 does; the best
of rounds 6, 8 and 9 takes the lane (jdh8, 2026-12-01).  Read each as
round 6, by overcall and by responder's call, and compare the arms paired
on the shared seed.

**Read 2026-12-01** (pueue tasks 73 (`weak`, snapshot `a325d797`) and 74
(`strong`, snapshot `00d82e6a`), each against `before` = round 6
`fbb10dd9`, shared seed 1796056224728854153, 409,600 boards per arm per
cell; both share the same `before` binary on the same deals, so the arms
pair directly). IMPs a board, 95% CI in brackets:

| Pair | Fired | Plain none | Plain both | PD none | PD both |
| --- | --- | --- | --- | --- | --- |
| `weak` vs `before` | 0.35% / 0.33% | −0.0020 [±0.0012] | −0.0016 [±0.0015] | +0.0021 [±0.0013] | +0.0034 [±0.0016] |
| `strong` vs `before` | 0.35% / 0.34% | −0.0020 [±0.0012] | −0.0012 [±0.0015] | +0.0025 [±0.0014] | +0.0043 [±0.0017] |
| `weak` vs `advanced` | 17.8% / 17.9% | −0.0245 [±0.0072] | −0.0369 [±0.0091] | −0.0471 [±0.0081] | −0.0538 [±0.0105] |
| `strong` vs `advanced` | 17.8% / 17.9% | −0.0245 [±0.0072] | −0.0365 [±0.0091] | −0.0467 [±0.0081] | −0.0529 [±0.0105] |

- **Both arms lose plain to round 6 and win PD.** `weak` loses plain in
  both cells; `strong` loses at none and is inconclusive at both. Against
  BBA the real doubles are already in plain, so the PD win is recorded, not
  a rescue; Rubinsohl as authored does not take the lane from round 6 (or
  round 8, which tied round 6). Paired on the same deals, `strong` minus
  `weak` is +14 / +177 plain IMPs and +149 / +362 PD: the weak six-card
  transfers from 6 HCP cost a little, so keeping them to 11+ is the better
  arm, still a loss.
- **By overcall** (plain none / both): `weak` `(2♦)` −128 / −171, `(2♥)`
  −338 / −313, `(2♠)` −354 / −187; `strong` `(2♦)` −124 / −140, `(2♥)`
  −242 / −244, `(2♠)` −440 / −110. PD is positive on every overcall in both
  arms.
- **By responder's first call** (`strong` arm, plain none / both): the
  transfer into spades `3♥` (over `(2♦)` and `(2♥)`) −93 / −191; `2NT`
  −126 / −173; the double −174 / −10 plain (+717 / +1,050 PD); `3NT`
  +48 / +73. Calls after the first (opener's completion onwards) are
  −234 / −237 plain.
- **Largest single bucket, traced:** opener's completion
  `1♣ (2♠) 3♦! - 3♥` (the transfer to hearts) costs −336 (`weak`) / −381
  (`strong`) plain on about 190 boards across both cells together. Traced
  on the both-vul boards (`strong` arm): of 81 divergent boards, 29 play
  `3♥` where round 6 bid `4♥` and 6 play `3♥` where it bid `3NT`. Example:
  `- 1♣ (2♠) 3♦! - 3♥ - - -` on 13 HCP and four trumps opposite 11 HCP and
  five hearts, where round 6 reached `4♥`. The mechanism: responder's call
  after the completion is the floor's, which passes invitational values
  opposite the completed transfer, and opener's completion has no
  super-accept. That is an unauthored continuation rather than Rubinsohl's
  structure itself: a re-measure would author responder's rebid after the
  completion (invite / game) and opener's super-accept first.
- **Where the system stands:** −0.025 / −0.037 plain behind `advanced` on
  this seed (other deals than round 8's). Full bucket lists:
  `ab-results/strawberry-rubinsohl-{weak,strong}/bucket.node.full.*.txt`.

Checked before queueing round 3: `american` is byte-identical to `f61d3699`
(`smoke-default --count 20000 --seed 1`, dev profile, both dumps
`a7c90606…`); 3,000 self-play boards against the house system pass no
forcing call; 64 boards against BBA run with the generated card.

**Round 11, queued 2026-12-01** (`scripts/ab-strawberry-outlets.sh`,
`ab-results/strawberry-outlets/`, 409,600 boards per arm per cell).  jdh8
parked rounds 8 and 9 on `park/strawberry-rubinsohl` (the dial tied round 6,
Rubinsohl lost to it; the flip plans are in that branch's last commit), so
the lane is round 6's graft again, with round 7's drive and round 10's sit.
The sweep re-floors only responder's two weak outlets, the natural `2M`
(5 HCP) and the `2NT` relay (6 HCP, now the house knob
`competition.relay_floor`), through `WEAK_OUTLETS`: one step up (6 / 7) and
two (7 / 8), each in HCP and in points (jdh8 left the gauge open).  One
task, five arms on one seed: `base` and one snapshot per arm.  Read each arm
against `base` in `bucket.node.ARM.VUL.txt`, by responder's first call.

*Read 2026-12-02* (pueue 79, snapshot `70628cae`, seed
1796154330902793103).  Every arm is a wash, non-inferior in both cells;
IMPs/board none / both:

| Arm | Floors (natural, relay) | Fired | Plain | PD |
| --- | --- | --- | --- | --- |
| h67 | 6, 7 HCP | 146 / 141 | −0.0002 / −0.0001 | +0.0001 / +0.0002 |
| **p67** | **6, 7 points** | 80 / 74 | **+0.0002 / +0.0001** | **+0.0003 / +0.0002** |
| h78 | 7, 8 HCP | 311 / 301 | −0.0004 / −0.0004 | +0.0003 / +0.0005 |
| p78 | 7, 8 points | 197 / 181 | −0.0003 / −0.0004 | +0.0002 / +0.0002 |

By responder's first call (plain / PD IMPs, none then both): the HCP arms
and p78 only take outlets away.  A pass where `base` made the natural
escape costs plain in every one (h67 −39 / −79, h78 −81 / −138, p78 −33 /
−102), and a pass over the relay is plain-flat to negative but PD-positive
(h78 −85 / −21 plain, +167 / +256 PD): the doubling artifact the PD column
always shows when we stop bidding.  p67 moves both ways.  A points floor
keeps the long-suit hands below 5 or 6 HCP, so it adds outlets where `base`
passed: natural +31 / +14, relay +38 / +61 plain.  The hands it drops cost
little (−8 / −21).  **p67 becomes `WEAK_OUTLETS` (jdh8, 2026-12-02)**, on
a wash: the lane's floors in points, the gauge the book uses elsewhere.

**Round 12, authored and queued 2026-12-11** (the Multi `2♦`,
[§7.4b](#74b-the-multi-2); the first question of
[book-lab.md §5](book-lab.md#5-ledger)).  Strawberry opened no Multi before
this round, so it asks two questions and owes two runs, both
`--our-floor strawberry` vs BBA, cells none and both.  The KR1 guard holds:
`scripts/smoke-identity.sh 059db8d2` (pueue `smoke-multi-double`, snapshot
`d7f7f0a9`, read 2026-12-12) is IDENTICAL on `default` and on `instinct`
over 400,000 boards, seed 1, so neither house arm moved across the round.

1. **The table** (the ledger question; accuracy, with a right-siding part).
   `scripts/ab-strawberry-outlets.sh` with one arm, `champion`: a snapshot
   of this tree with `PAGE_ASK = false` in
   `src/bidding/strawberry/two_diamonds.rs`, so the grafted house table
   answers `2NT`.  `base` is the checkout, the page's table.  The runner
   prints `champion vs base`: a positive figure is the house table gaining,
   so the page's verdict is its negative.  Only boards that reach
   `2♦ - 2NT` can move, roughly one board in 600: read
   `bucket.node.champion.*.txt` at `2♦ - 2NT -` and below before the
   headline, and run enough boards for it (1,638,400 a cell).  Queued as
   `strawberry-multi-ask`, control snapshot `0516a319`.

   **Read 2026-12-12: a wash on plain, PD leans to the page; the page's
   table stays.**  Pueue `strawberry-multi-ask`, checkout snapshot
   `31223c5e` (the tree of `048078c1`), `SEED_BASE=1796985605289020906`,
   1,638,400 boards a cell.  `champion vs base`, IMPs/board (95% CI):

   | Cell | Plain | PD | Contract-divergent |
   | --- | --- | --- | ---: |
   | none | +0.0000 ±0.0002 (non-inferior) | −0.0003 ±0.0003 (loss) | 3,275 |
   | both | −0.0000 ±0.0003 (non-inferior) | −0.0004 ±0.0004 (non-inferior) | 3,591 |

   Plain is +9 and −46 IMPs with both bounds inside ±δ, so the two tables
   are equivalent on the verdict score in either direction.  In the page's
   terms: plain 0, PD +0.0003 / +0.0004 for the page.  Every divergent
   board is under `2♦ - 2NT` (5,135 / 5,659 boards differ in a call).  The
   PD lean is one place: after opener's `3♣`/`3♦` reply the house table's
   responder bids `3NT` where the page's signs off in `3♥`/`3♠`
   (first seat: `3♣` then `3NT` vs `3♥` on 139 / 139 boards, −63 / −28
   plain, −308 / −302 PD IMPs; `3♦` then `3NT` vs `3♠` on 119 / 121,
   −42 / −18 plain, −229 / −222 PD), which is the whole PD figure at none
   (−537 of −476; −524 of −632 at both).  The same two buckets after a pass (`- 2♦ - 2NT`) are
   +84 / +146 and +67 / +107 plain, so position does not carry it.  The
   reply itself (`3♥` vs `3♣`, `3♠` vs `3♦`, the two tables naming the
   same hand) moves the contract on 2,043 / 2,266 boards for −143 / −547
   plain: a quarter of an IMP a board at most.  The right-siding part of the question is not visible:
   double dummy prices it only when declarer moves
   ([book-lab.md §4](book-lab.md#4-what-a-verdict-can-and-cannot-say)).
   Nothing changes: `PAGE_ASK` stays `true`, and the book is told "no
   change" (`research/multi-2nt-replies.md` in polish.club).
2. **The chapter** (does opening the Multi beat passing those hands;
   obstruction, which double dummy prices only in part,
   [book-lab.md §4](book-lab.md#4-what-a-verdict-can-and-cannot-say)).
   `scripts/ab-strawberry-lanes.sh` with `BEFORE_SHA` at the last commit
   before the round (`059db8d2`).  `strawberry vs before` prices the opening
   with everything under it; about 1.4% of boards.  Queued as
   `strawberry-multi` (409,600 a cell).

   **Read 2026-12-12: opening the Multi wins plain in both cells; PD is
   inconclusive at none and a loss at both.**  Pueue `strawberry-multi`,
   checkout snapshot `6c43eb11` (the tree of `048078c1`), `before` =
   `059db8d2`, `SEED_BASE=1796992487328068927`, 409,600 boards a cell.
   `strawberry vs before`, IMPs/board (95% CI):

   | Cell | Plain | PD | Contract-divergent |
   | --- | --- | --- | ---: |
   | none | +0.0094 ±0.0027 (win) | −0.0007 ±0.0031 (inconclusive) | 9,371 |
   | both | +0.0119 ±0.0034 (win) | −0.0055 ±0.0040 (loss) | 9,382 |

   It fires on 2.29% of boards, not the 1.4% expected.  Every divergent
   board parts at the opening: `2♦` where `before` passes on all but 23 /
   24 boards (there it opened `1♥`, `3♥` or `4♥`).  By seat, boards and
   plain / PD IMPs:

   | Seat | none | both |
   | --- | --- | --- |
   | first | 6,148: +2,640 / −522 | 6,148: +3,499 / −1,972 |
   | second | 2,602: +479 / −408 | 2,610: +421 / −1,002 |
   | third | 598: +778 / +687 | 600: +938 / +705 |

   Positive on plain in every seat and both cells; third seat is worth
   most a board (+1.30 / +1.56) and wins on PD too.  The PD loss is first
   and second seat vulnerable.  Against BBA a PD loss is recorded and is no
   veto, and this is an obstruction question, where double dummy counts
   the overbid in full and the guess it forces only in part
   ([book-lab.md §4](book-lab.md#4-what-a-verdict-can-and-cannot-say)): a
   plain win is evidence for the page, understated.  Nothing changes; the
   book is told "no change" (`research/multi-opening.md` in polish.club).

   The same run's `strawberry vs advanced` (the whole system against
   `american()`, context only) is −0.0181 ±0.0071 / −0.0312 ±0.0090 plain
   and −0.0551 ±0.0081 / −0.0709 ±0.0104 PD.  Of the Multi's own prefixes
   there, the worst are `2♦ - 2NT - 3♦` (375 / 393 boards, −565 / −835
   plain) and `2♦ - 2NT - 3♣` (363 / 380, −519 / −837): against the house
   weak two and its Ogust, the minimum replies lose about 1.4 to 2.2 IMPs
   a board.  Item 1 found the two Multi tables equal, so this is the Multi
   ask against the weak-two ask, not the page's table; it is the lead for
   the next round.

**Round 13, queued 2026-12-14** (the Multi `2♦` against a natural weak two
with Ogust; the third question of [book-lab.md §5](book-lab.md#5-ledger)).
Round 12's lead compared two whole systems, so it could not say whether the
Multi or the rest of Strawberry lost those boards.  This run changes the
opening alone.

- **Arms**, both `--our-floor strawberry` vs BBA, each with its own card,
  cells none and both, 1,638,400 boards a cell.  `base` is this checkout.
  `weak2` is snapshot `7b4c3d6b`, built on `042ca95c`: the Multi's own hands
  (4–10 HCP, exactly six cards in a major, seats one to three) open a
  natural `2♥`/`2♠`, the house weak-two subtree is grafted under it, and
  `2♦` is unused.  The house leaves a contested weak two to the floor (its
  authored tables measured a loss), and so does the arm.
- **One node differs from the house.**  The house Ogust answers stop at ten
  points, and a 9-count with 6-4 counts eleven; they would have answered
  `3♣`, "minimum, bad suit".  The arm's two bands are open-ended (to 7, from
  8).
- **Smoke, 2026-12-14**: 4,000 deals, seed 7.  218 of 8,000 tables differ,
  all of them `2♦` against `2♥` (116) or `2♠` (102) on the same hand.
- **Reading it.**  Queued as `strawberry-multi-ogust`, through
  `scripts/ab-strawberry-outlets.sh`, which prints `weak2 vs base`: a
  positive figure is the weak two gaining.  Plain is the verdict, PD the
  guard, δ = 0.002.  A change to the book is proposed only if `weak2` wins
  plain in both cells (book-lab B4); otherwise "no change".
- **Not priced.**  What the freed calls are worth: the Multi frees `2♥`/`2♠`
  for Muiderberg, the weak two frees `2♦`, and neither is authored.  The
  net floor was trained on a system with natural weak twos, which favors
  `weak2` in the contested auctions.  The guess a Multi forces on the
  opening lead is invisible to double dummy, which also favors `weak2`.  The
  asks differ in their bars too (`2NT` from 14 points with two trumps over
  the weak two, from 13 HCP over the Multi).

**Round 13, read 2026-12-14: the natural weak two wins plain and PD in both
cells; a change is proposed to the book.** Pueue `strawberry-multi-ogust`
(`scripts/ab-strawberry-outlets.sh`, `SEED_BASE=1797219316210460507`)
scored `weak2` (`7b4c3d6b`) against `base` (`5bbeff45`, tree of `83dd820e`),
1,638,400 double-dummy boards per cell against BBA 2/1 on one seed (delta
0.002 IMPs/board; plain verdict, PD guard), `weak2 vs base`:

| Cell | Plain | PD | Contract-divergent |
| --- | --- | --- | --- |
| none | +0.0040 ±0.0012 (win; +6,620) | +0.0139 ±0.0014 (win; +22,738) | 34,916 (2.13%) |
| both | +0.0060 ±0.0015 (win; +9,827) | +0.0176 ±0.0018 (win; +28,872) | 35,278 (2.15%) |

| Seat, major | none | both |
| --- | --- | --- |
| 1st, ♥ | 11,210: +1,123 / +5,656 | 11,236: +1,865 / +7,653 |
| 1st, ♠ | 11,835: +2,695 / +10,188 | 11,956: +4,430 / +12,519 |
| 2nd, ♥ | 4,789: +1,831 / +3,139 | 4,851: +1,789 / +3,472 |
| 2nd, ♠ | 4,977: +1,471 / +3,226 | 5,088: +1,832 / +4,067 |
| 3rd, ♥ | 1,242: -424 / +158 | 1,245: +21 / +738 |
| 3rd, ♠ | 863: -76 / +371 | 902: -110 / +423 |

Every divergent board parts at the opening (`2♥` or `2♠` against
`2♦`). Per differing board, `weak2` gains +0.19/+0.28 plain and
+0.65/+0.82 PD (none/both), leading first and second seat in both majors,
cells, and scores (+0.17/+0.27 plain first, +0.34/+0.36 second). Third seat
is where the Multi holds its own on plain (-500 over 2,105 boards at none,
-0.24; -89 over 2,147 at both, -0.04), matching Round 12 where opening
the Multi against passing paid most, though `weak2` leads on PD. PD moves
further the same way because Multi auctions end in more failing contracts.

Six pre-stated limits favour `weak2` or go unpriced: (1) freed calls
(`2♥`/`2♠` for Muiderberg, `2♦` under `weak2`) are unauthored and
unpriced; (2) competitive judgement in contested auctions uses a neural
floor trained on natural weak twos, favouring `weak2` once opponents enter,
and contested/uncontested auctions are not yet split (split read below); (3) double dummy misses opening-lead and
play guesses forced by the Multi, so a double-dummy loss is no veto on
an obstructive or concealing call; (4) `2NT` asks differ (14 points with
two trumps over `weak2`, 13 HCP over the Multi); (5) BBA is one opponent
with one defence each; (6) the fourth-seat 9-12 Multi is unauthored
and unmeasured.

Rule B4 (`docs/book-lab.md`) is met by plain wins in every cell. Proposed to
jdh8: consider natural weak `2♥`/`2♠` with Ogust in seats one and two,
leaving third seat unchanged, conditional on Muiderberg `2♥`/`2♠`
repaying the Multi's 0.004 to 0.006 IMPs/board cost (about a fifth
to a quarter of an IMP per differing board). Nothing in pons changes;
`strawberry()` still opens the Multi.

**Round 13, the contested split (read 2026-12-14): the proposal stands.**
Fixed with jdh8 before opening the records (delta 0.002 IMPs/board,
1,638,400 boards), uncontested seats one and two decide: plain wins in
both cells keep the proposal, non-inferiority alone gives "evidence about
pons, no change proposed", a loss means no change. That slice won both
cells on plain and PD: none 9,817 (+0.0016 ±0.0004, +0.0028 ±0.0005)
and both 11,659 (+0.0025 ±0.0005, +0.0042 ±0.0007).

| Slice | none | both |
| --- | --- | --- |
| Uncontested in both arms | 10,009: +0.0017 ±0.0004 / +0.0029 | 11,901: +0.0026 ±0.0005 / +0.0044 |
| Contested in both arms | 18,754: +0.0039 ±0.0011 / +0.0090 | 16,048: +0.0033 ±0.0013 / +0.0078 |
| BBA bids only over the Multi | 2,270: +0.0009 ±0.0003 / -0.0016 | 2,926: +0.0010 ±0.0004 / -0.0026 |
| BBA bids only over the weak two | 3,883: -0.0025 ±0.0004 / +0.0036 | 4,403: -0.0009 ±0.0006 / +0.0081 |
| All | 34,916: +0.0040 ±0.0012 / +0.0139 | 35,278: +0.0060 ±0.0015 / +0.0176 |

Across all seats (above), uncontested auctions, untouched by the net
floor, carry about two fifths of the plain gain: Ogust and the known suit
over Multi `2♦`'s `2NT` ask and pass-or-correct. Auctions contested
in both arms carry the rest and more, leaving the net-floor confound
unseparated. The one class that loses on plain is where BBA enters over
`2♥`/`2♠` alone (-1.04, -0.34 IMPs per differing board), showing Multi
obstruction double dummy. Third seat stays a wash when contested in both
arms (-425 on 1,756 at none, -303 on 1,675 at both). The proposal stands,
conditional on Muiderberg on the freed `2♥`/`2♠`, next on jdh8's word.

**Round 14, queued 2026-12-14** (Muiderberg `2♥`/`2♠` beside the Multi `2♦`,
against the natural weak two; the fourth question of
[book-lab.md §5](book-lab.md#5-ledger)). Round 13 found the natural weak two
with Ogust beats the Multi (+0.0040 none, +0.0060 both plain) but left the
freed calls unpriced; the Multi frees `2♥`/`2♠` for Muiderberg. This round
prices them.

- **Authored on `main`** in `strawberry::muiderberg` from polish.club `2M.md`
  (book commit `53f9317`). Opens 4-10 HCP with exactly five cards in the
  major and a 4+ minor, seats one to three (weighted below the Multi; a hand
  worth `1M` opens it). Includes hands with five in the major, four in the
  other major and a four-card minor, since Ekren is unauthored. No
  suit-quality or vulnerability gate; the fourth-seat 9-12 form is unauthored.
- **Page tables as authored.** `2♥ - 2♠` natural, non-forcing; `2NT!`
  invitational-plus ask; `3♣!` pass or correct; `2♥ - 3♦!` and `2♠ - 3♥!`
  invitational-plus raises with three trumps; `2♠ - 3♦!` transfer (five
  hearts game-forcing, or six invitational). Replies to `2NT!`: `3♣`/`3♦`
  minimum with that minor, `3♥!` maximum with exactly four clubs, `3♠!`
  maximum with exactly four diamonds, `3NT!` maximum with five diamonds,
  `4♣` maximum with five clubs.
- **Defaults taken by jdh8 (2026-12-14)** where the page is silent. Ask from
  13 HCP short of three trumps (the Multi's bar); raise from 13 points with
  three trumps; transfer invites on 13-16 HCP with six hearts and forces game
  from 17 with five; `3♣!` on at most a singleton in the major and three
  cards in each minor below 13 HCP; `2♥ - 2♠` on six spades or five with at
  most a singleton heart below 13 HCP; `3M` preemptive on four trumps under
  13 points; `4M` to play on five trumps or on 18 points with three. Opener's
  minimum is 4-7, maximum 8-10. Over a minimum reply the asker bids `3NT` on
  17, passes the minor on three cards, else `3M` on a doubleton. The four
  maximum replies force game: `4M` on an unbalanced doubleton, else `3NT`
  (over `4♣`: `5♣` on three clubs short of a doubleton major, else `4M`).
  Opener takes the raise to game on a maximum; the raiser bids game over the
  sign-off on 17 points. Over the transfer opener bids `4♥` on a maximum with
  two hearts, else completes; the game force then bids `4♥` on six or `3NT`,
  which opener corrects on three hearts.
- **Interference.** Their double of the opening or of any artificial call
  leaves the system on (rebase), except that `2M (X) XX` is 13+ HCP short of
  three trumps in place of the ask and opener passes it. Their overcall is
  left to the floor; every artificial call is alerted and reads off its rule.
- **Arms**, all `--our-floor strawberry` vs BBA, each with its own card,
  cells none and both, 1,638,400 boards a cell, one seed, runner
  `scripts/ab-strawberry-outlets.sh`, pueue label `strawberry-muiderberg`.
  `base` is this checkout (Multi plus Muiderberg). `multi` is `cc2154cf`,
  `main` just before this commit: the Multi alone, Muiderberg's hands pass
  (identical in effect to `muiderberg::OPENED = false`). `weak2` is
  `5a1d74e9`, round 13's snapshot rebased onto `cc2154cf` (local
  `park/strawberry-weak-twos`): natural weak `2♥`/`2♠` with Ogust, `2♦`
  unused, no Muiderberg.
- **Reading it.** The runner prints `ARM vs base`, so `multi vs base` negated
  is Muiderberg's worth beside the Multi, and `weak2 vs base` is the decisive
  comparison. Plain is the verdict, PD the guard, delta = 0.002 IMPs/board.
  Rule fixed with jdh8 before the run: the weak-two proposal of round 13
  stands if `weak2` beats `base` on plain in both cells; it is withdrawn if
  `base` beats `weak2` on plain in both cells; anything else is inconclusive.
  Double dummy underprices an obstructive opening, so a Muiderberg loss to
  `multi` alone is no veto. Read `bucket.node.ARM.VUL.txt` at the opening by
  seat and major before the headline.
- **Limits stated beforehand.** (1) Disclosure: the card is unchanged; it
  carries the WJ header, under which BBA expects WJ's own two-suited `2M`,
  not exactly Muiderberg (five-four), and BBA's schema row "Polish two
  suiters" stays 0; how BBA actually defends the call was not checked.
  (2) The bars and continuations above are a first cut, untuned. (3) The net
  floor handles all contested auctions after an overcall and was never
  trained on Muiderberg. (4) Double dummy is blind to the obstruction and the
  lead problem. (5) One opponent, BBA. (6) `weak2` leaves `2♦` unused, still
  unpriced.

**Round 14, read 2026-12-15: Muiderberg wins plain in both cells; round 13's
weak-two proposal is withdrawn.**

Run: pueue 1 `strawberry-muiderberg`, `scripts/ab-strawberry-outlets.sh`,
`SEED_BASE=1797256757500884859`, 1,638,400 boards per cell (`none` and `both`)
against BBA 2/1, `delta = 0.002` IMPs/board. `base` is snapshot `8827ac13`
(the unsigned twin of `75bfcf1b`): Multi `2♦` plus Muiderberg `2♥`/`2♠`
(five-card major and a 4+ minor, 4-10 HCP, seats one to three). Arm `multi`
(`cc2154cf`) plays the Multi alone, passing Muiderberg hands; arm `weak2`
(`5a1d74e9`) plays natural weak twos with Ogust, leaving `2♦` unused with no
Muiderberg. Headlines below are `ARM vs base` as the runner prints them.

| Comparison | Cell | Plain | PD | Contract-divergent |
| --- | --- | --- | --- | --- |
| multi vs base | none | -0.0271 ±0.0015 | -0.0104 ±0.0018 | 51,739 (3.16%) |
| multi vs base | both | -0.0257 ±0.0020 | +0.0059 ±0.0023 | 52,415 (3.20%) |
| weak2 vs base | none | -0.0201 ±0.0020 | +0.0050 ±0.0023 | 86,488 (5.28%) |
| weak2 vs base | both | -0.0196 ±0.0025 | +0.0225 ±0.0029 | 87,600 (5.35%) |

Muiderberg's worth by seat and major (`bucket.node.multi.VUL.txt`, sign
flipped to Muiderberg's side; boards fired: plain / PD IMPs):

| Seat, major | none | both |
| --- | --- | --- |
| 1st 2♥ | 16,924: +16,252 / +5,907 | 17,030: +15,331 / -2,510 |
| 1st 2♠ | 17,342: +16,055 / +5,232 | 17,621: +15,097 / -6,173 |
| 2nd 2♥ | 7,041: +4,442 / +1,452 | 7,164: +3,913 / -1,486 |
| 2nd 2♠ | 7,179: +4,440 / +1,439 | 7,319: +4,468 / -1,582 |
| 3rd 2♥ | 1,875: +1,969 / +1,882 | 1,903: +1,917 / +1,292 |
| 3rd 2♠ | 1,190: +1,222 / +1,119 | 1,188: +1,227 / +768 |

Totals for `multi vs base` are -44,467 plain / -17,117 PD IMPs at none (loss /
loss) and -42,055 / +9,667 at both (loss / win); for `weak2 vs base`, -32,997
/ +8,136 at none (loss / win) and -32,070 / +36,804 at both (loss / win).
Negating `multi vs base`, Muiderberg beside the Multi is worth +0.0271 /
+0.0257 plain (wins in both cells, about +0.86 / +0.80 IMPs per differing
board), and on PD +0.0104 at none (win) and -0.0059 at both (loss, recorded,
not a veto against BBA). Every seat and major wins plain in both cells; the
vulnerable PD loss is in first and second seat only, while third seat wins
both scores in both cells. The rest is small: about 230 boards a cell where a
hand that used to open `3♣`/`3♦` or a light third-seat `1♥` now opens `2M`
(under 100 IMPs either way in total). By the rule fixed with jdh8 before the
run (`weak2` stands if it beats `base` on plain in both cells; withdrawn if
`base` beats `weak2` on plain in both; else inconclusive), `base` beats
`weak2` on plain in both cells and round 13's weak-two proposal is withdrawn.

Inside `weak2 vs base`, the six-card major hands (weak two against Multi `2♦`)
still favour the weak two: +11,459 plain / +25,139 PD over 34,779 boards at
none (+0.0070 / +0.0153 per board dealt) and +9,987 / +26,983 over 35,214 at
both (+0.0061 / +0.0165). Round 13's finding replicates on a fresh seed: the
weak two remains the better opening for the six-card hand, but taking it gives
up Muiderberg, worth about four times as much on plain. One flag: the
none-vulnerable six-card plain figure (+0.0070) exceeds round 13's +0.0040
±0.0012 by more than seed noise should allow and is unexplained (both cell:
+0.0061 against +0.0060).

Limits, stated before the run and still standing: (1) Disclosure: our
convention card to BBA was unchanged and carries the WJ header, under which
BBA expects WJ's own two-suited `2M` rather than Muiderberg, and BBA's defense
was not checked, so part of the gain may be BBA misdefending a call it
misreads. (2) Bars and continuations are a first cut, untuned. (3) The neural
floor handles contested auctions after an overcall and was never trained on
Muiderberg. (4) Double dummy is blind to the obstruction and the lead problem,
understating Muiderberg. (5) One opponent, BBA. (6) Under `weak2`, `2♦` is
unused and still unpriced, so a `weak2` system putting something worth more
than about 0.020 IMPs/board on `2♦`, or keeping a Muiderberg-like two-suiter
on another call, is not ruled out. Consequence: nothing changes in pons
(`strawberry()` keeps the Multi and Muiderberg as the book has them); to the
book, "no change", and round 13's proposal is withdrawn.

**Round 14b, queued 2026-12-15: BBA read our `2M` as undefined, so round 14
is provisional; rerun disclosed.**

Round 14's limit (1) guessed that under Strawberry's convention card (WJ
header) BBA "expects WJ's own two-suited 2M". That is wrong.
`probe-bba-book` (EPBot's hand-free reading of a call) on Strawberry's card
(WJ header, `Multi = 1`, `Weak natural 2M = 0`, `Polish two suiters = 0`)
reads our opening `2♥` and `2♠` as `Not defined`: 0 to 37 points, 0 to 13
cards in every suit. BBA is told nothing about the call. On the same card,
`2♦` reads `Multi`, 4 to 10 points. Turning on `Polish two suiters = 1`
changes the reading to 5 to 10 points with 5+ cards in the major, and for
`2♠` at most three hearts: WJ's 5-5 two-suiter, the nearest row EPBot has to
Muiderberg, wrong only in promising nothing about a four-card minor and in
capping hearts under `2♠`. Under the American card a weak `2M` reads
`Weak natural 2M`, 4 to 10 points, 6 to 7 cards. BBA's actual defence shows
the blank reading. Direct-seat action over our first-seat opening, none
vulnerable, first four shards of round 14 (409,600 boards):

| Opening | Boards | Pass | Double (avg HCP) | 2NT | Suit |
| --- | ---: | ---: | ---: | ---: | ---: |
| Muiderberg `2♥` | 5,269 | 60.7% | 8.8% (17.5) | 5.4% | 25.0% |
| Muiderberg `2♠` | 5,294 | 61.4% | 8.5% (17.5) | 4.7% | 25.4% |
| `weak2` natural `2♥` | 3,738 | 55.6% | 14.6% (16.0) | 3.9% | 25.9% |
| `weak2` natural `2♠` | 3,774 | 55.7% | 13.7% (15.8) | 3.8% | 26.7% |

BBA doubles the undefined call about three fifths as often and only on
stronger hands: its takeout double is largely gone. Opener's hands differ
between the two rows (five-four against a six-card suit), so the comparison
is indicative, not a measurement. Still, an unknown part of Muiderberg's
+0.027 (+0.0271 / +0.0257 plain double-dummy IMPs/board at none / both
vulnerable in round 14) is BBA defending a call it cannot read. Round 14's
verdict, including the withdrawal of round 13's weak-two proposal, is
therefore provisional until the disclosed rerun is read.

A second check traced round 14's six-card slice (weak two against Multi),
which read +0.0070 plain at none where round 13 read +0.0040 ±0.0012 (IMP
sums +11,459 against +6,620). (a) Round 13's interval is honest: from its
per-board records the standard error of the sum is 1,028 IMPs, and the
dispersion of its 16 per-shard sums gives 935; the gap of 4,839 IMPs is
about 3.3 standard errors of the difference. (b) No code cause: round 13's
and round 14's `weak2` binaries (`7b4c3d6b` and `5a1d74e9`) bid 12,000
shared deals identically at both tables, and `cc2154cf` (the Multi alone)
reproduces round 13's base on its first 12,000 deals exactly; the only
source change between the rounds is the ladder default `advance_new_suit`,
which Strawberry's net floor never consults. (c) Muiderberg in round 14's
base touches no six-card board: of 46,073 boards at none where we open the
Multi, base and the Multi-alone arm differ on 313, all of them boards where
partner opened Muiderberg first. The gap is deal sampling as far as can be
found, an unlikely draw at 3.3 standard errors with no mechanism; a third
seed arbitrates.

Round 14b is queued (2026-12-15) as pueue `strawberry-muiderberg-told`. Arm
`told` is snapshot `38fbc410` on local branch
`park/strawberry-muiderberg-told`: round 14's base (`8827ac13`) with the
card row `Polish two suiters` on, nothing else. It is the control
(`BASE_ARM=told` in `scripts/ab-strawberry-outlets.sh`); `multi`
(`cc2154cf`) and `weak2` (`5a1d74e9`) are round 14's arms unchanged. Each
cell runs 1,638,400 boards, none and both vulnerable, on one fresh seed,
with per-board records kept (`DIFF_JSONL=1`). Reading, fixed before the run:
`multi vs told` negated is Muiderberg's disclosed worth; `weak2 vs told` is
read by round 14's rule (the weak-two proposal is withdrawn if `told` beats
`weak2` on plain in both cells, stands again if `weak2` wins plain in both,
else inconclusive), and this disclosed read replaces round 14's as the
verdict. The six-card slice inside `weak2 vs told` is the third estimate for
the six-card gap, to be read with its interval from the per-board records.
Limits: the row says 5-5 where we are 5-4, and BBA will read our
continuations (`2NT` ask and replies) by WJ's two-suiter structure, not
ours; whether the row should become Strawberry's standing card is jdh8's
decision after the read (the snapshot is not on `main`).

**Round 14b, read 2026-12-15: disclosed, Muiderberg keeps about half its
plain gain and still beats the weak twos; the withdrawal stands.**

**Standing card since 2026-12-16 (jdh8):** the `Polish two suiters` row is on
in `strawberry_card` on `main`, so every later round is controlled against the
disclosed opening; rounds 15 to 18 ran before it, with the row off.

Round 14 was provisional because a probe showed BBA read Strawberry's
Muiderberg `2♥`/`2♠` (five-card major plus a 4+ minor, 4-10 HCP, seats one
to three) as `Not defined`, doubling it in direct seat only 8.8% / 8.5% of
the time (average 17.5 HCP) against 14.6% / 13.7% (16.0 / 15.8 HCP) over a
natural weak two. Round 14b reran the comparison with the convention-card
row `Polish two suiters` on, which BBA reads as 5-10 points with 5+ cards in
the major. Run: pueue `strawberry-muiderberg-told`,
`scripts/ab-strawberry-outlets.sh`, `SEED_BASE=1797307782841678783`,
1,638,400 boards per cell (none and both vulnerable) against BBA 2/1,
delta = 0.002 IMPs/board, read 2026-12-15. Control arm `told` is snapshot
`38fbc410` (branch `park/strawberry-muiderberg-told`, not on `main`), adding
the card row to round 14's base `8827ac13`. Arm `multi` (`cc2154cf`) plays
the Multi `2♦` alone with Muiderberg hands passing; arm `weak2` (`5a1d74e9`)
plays natural weak twos with Ogust, `2♦` unused, and no Muiderberg.

Headlines, ARM vs `told` as the runner prints them (plain double dummy is
the verdict; PD = perfect defense is the guard, where against BBA a PD loss
is recorded and never a veto):

| Comparison | Cell | Plain | PD | Contract-divergent |
| --- | --- | --- | --- | --- |
| `multi` vs `told` | none | -0.0147 ±0.0015 (loss) | +0.0001 ±0.0018 (non-inferior) | 52,107 (3.18%) |
| `multi` vs `told` | both | -0.0114 ±0.0020 (loss) | +0.0151 ±0.0023 (win) | 52,800 (3.22%) |
| `weak2` vs `told` | none | -0.0096 ±0.0020 (loss) | +0.0148 ±0.0023 (win) | 87,196 (5.32%) |
| `weak2` vs `told` | both | -0.0049 ±0.0025 (loss) | +0.0330 ±0.0029 (win) | 88,388 (5.39%) |

Total IMPs (plain / PD) for those four rows are -24,113 / +188 (`multi` vs
`told`, none), -18,630 / +24,746 (`multi` vs `told`, both), -15,728 /
+24,226 (`weak2` vs `told`, none), and -8,088 / +54,003 (`weak2` vs `told`,
both). Negating `multi` vs `told` gives Muiderberg's disclosed worth: plain
+0.0147 ±0.0015 at none and +0.0114 ±0.0020 at both (a win in both cells,
about +0.46 / +0.35 IMPs per differing board), and PD -0.0001 ±0.0018 (a
wash) at none and -0.0151 ±0.0023 (loss, recorded) at both. Disclosed plain
worth is 54% of round 14's +0.0271 ±0.0015 at none and 44% of its +0.0257
±0.0020 at both: about half of round 14's gain was BBA defending a call it
could not read.

By seat and major, from Muiderberg's side (boards fired: plain / PD IMPs):

| Seat, major | None | Both |
| --- | --- | --- |
| 1st `2♥` | 17,065: +7,716 / -668 | 17,211: +5,823 / -8,615 |
| 1st `2♠` | 17,173: +9,034 / +2 | 17,400: +6,447 / -10,785 |
| 2nd `2♥` | 7,242: +2,238 / -1,023 | 7,301: +1,414 / -3,522 |
| 2nd `2♠` | 7,308: +2,290 / -552 | 7,535: +1,799 / -3,596 |
| 3rd `2♥` | 1,931: +1,603 / +1,142 | 1,965: +1,657 / +729 |
| 3rd `2♠` | 1,168: +1,036 / +816 | 1,178: +1,124 / +725 |

Every seat and major still wins plain in both cells. On PD, seats one and
two lose or wash (heavily when vulnerable), while third seat wins both
scores in both cells. Third seat's plain gain is nearly unchanged from round
14 (+1,969 / +1,222 at none then), while first seat's roughly halved (was
+16,252 / +16,055 at none).

BBA's direct-seat action over our first-seat opening, none vulnerable, first
four shards, both tables, comparing `told` against `weak2`'s natural weak
two on the same deals (round 14's table counted one table, so board counts
here are about double):

| Opening | Boards | Pass | Double (avg HCP) | 2NT | Suit |
| --- | --- | --- | --- | --- | --- |
| `told` `2♥` | 10,621 | 59.3% | 12.6% (16.1) | 4.3% | 23.8% |
| `told` `2♠` | 10,757 | 58.8% | 13.3% (16.1) | 4.1% | 23.8% |
| `weak2` `2♥` | 7,664 | 56.7% | 13.9% (16.0) | 4.2% | 25.2% |
| `weak2` `2♠` | 7,657 | 56.3% | 14.2% (15.8) | 4.0% | 25.5% |

The takeout double is back, at about the weak-two rate and strength.

By the rule fixed before the run (withdraw round 13's weak-two proposal if
`told` beats `weak2` on plain in both cells, let it stand if `weak2` wins
plain in both, else inconclusive; this read replaces round 14's), `told`
beats `weak2` on plain in both cells: +0.0096 ±0.0020 at none and +0.0049
±0.0025 at both, with both lower bounds above zero (the vulnerable lower
bound is +0.0024). The withdrawal of round 13's weak-two proposal is
confirmed, on a margin about a half (none) to a quarter (both) of round 14's
+0.0201 / +0.0196. PD favours the weak twos more than before (+0.0148
±0.0023 at none, +0.0330 ±0.0029 at both).

Inside `weak2` vs `told`, the six-card slice (weak two `2♥`/`2♠` against
Multi `2♦`, from per-board records, per board dealt) gives +8,297 plain
(+0.0051 ±0.0012) and +23,976 PD (+0.0146 ±0.0014) over 35,096 boards at
none, and +10,332 plain (+0.0063 ±0.0016) and +29,105 PD (+0.0178 ±0.0018)
over 35,593 boards at both. At none this is a third estimate beside +0.0040
±0.0012 (round 13) and +0.0070 (round 14); it lands between them, so the
three are consistent with one true value near +0.005 and round 14's gap was
deal sampling. At both the three estimates are +0.0060, +0.0061, and
+0.0063. The weak two remains the better opening for the six-card hand;
disclosed Muiderberg is worth about three times that at none and about twice
at both on plain.

Limits still standing: the `Polish two suiters` card row says 5-5 where we
are 5-4 (it promises nothing about a four-card minor and caps hearts at
three under `2♠`), and BBA reads our continuations (`2NT` ask and replies)
by WJ's two-suiter structure rather than ours. Bars and continuations are
untuned, and the neural floor in contested auctions was never trained on
Muiderberg. Double dummy is blind to obstruction and the lead problem, which
understates Muiderberg, while the vulnerable PD loss says doubled sets are
the real risk at the table. Every board was played against one opponent.
Under `weak2`, the `2♦` opening is unused and unpriced, so a weak-two system
that put something worth more than about 0.010 (none) / 0.005 (both)
IMPs/board on `2♦` is not ruled out (the bar dropped from round 14's 0.020).

Consequence: nothing changes in pons code; to the book, "no change". Open
decision for jdh8: whether `Polish two suiters` becomes Strawberry's
standing card. Right now it lives only on `park/strawberry-muiderberg-told`;
with it on, BBA is told the truth as nearly as EPBot allows and our measured
score against it is lower.

**Round 15, queued 2026-12-15** (where a hand worth an invitation with six
clubs goes over the Polish `1♣`; the fifth question of
[book-lab.md §5](book-lab.md#5-ledger)). The book (`1C.md`, read at book
commit `230c272`) plays `1♣ - 3♣` as "INV, 9-11, 6+♣" by an unpassed hand.
jdh8's proposal (polish.club `research/1c-3c-swedish-club.md`, modelled on
Ahlesved-Axelsson's Zebra 2000, a Swedish club) weakens `1♣ - 3♣` to
constructive, about 7-10 with six clubs, not forcing, and moves the invitation
either into the negative `1♦!` or into `1♣ - 2♠!` (today the invitation with
six diamonds). On 2026-12-15 jdh8 asked for both alternatives to be authored
and queued; the page gives no continuation over `1♣ - 3♣` or `1♣ - 2♠!`, and
the second alternative's table was proposed the same day and taken ("yes,
author both arms").

- **Authored on `main`** in `src/bidding/strawberry/one_club.rs`, commit
  `959c69a8`. The enum `ClubInvite`
  names three treatments and the constant `CLUB_INVITE` picks the one the
  build plays; `main` plays `ClubInvite::Direct`, the page's.
  `package_for(route)` builds any of the three, and the tests build all three.
  Strawberry takes no knob, so each alternative arm is a snapshot of the
  checkout with only that constant changed. Passed-hand tables are untouched
  in every treatment. Nine new tests in `src/bidding/strawberry/tests.rs`
  build each treatment through `book_with` and check responder's routing,
  opener's answers, the `TwoSpades` table with its doubled and overcalled
  tails, the `Negative` jump, and that `2♠!` never reads as spades (under
  `TwoSpades` it promises neither minor by itself).
  `cargo test --all-features` passes.
- **The three treatments.** Unpassed responder with no four-card major (all
  ranges in pons `points`, as rule R4 already has it). `Direct` (the page):
  `3♣` = 9-11 with six clubs; `2♠!` = 9-11 with six diamonds. `Negative`: `3♣`
  = 7-10 with six clubs, excluding the invitation. The invitation bids `1♦!`
  and jumps to `3♣` over opener's `1M` rebid (new row, 9-11 with six clubs; no
  other 9-11 six-club hand is in the negative); over opener's `2♣` rebid the
  existing rows apply (`3♣` invitational raise on 10-11, `2NT!` mixed raise on
  7-9), over the 18-20 `1NT` rebid the existing `3NT`, and other rebids are
  unchanged; `2♠!` as on the page. `TwoSpades`: `3♣` constructive as in
  `Negative`; `2♠!` = 9-11 with six diamonds, or the club invitation (new
  alert `strawberry:minor-invite`). "The invitation" is defined in one place
  (`club_invitation`): within 9-11 points and six clubs, either 11 points, or
  two of the top three club honors (A, K, Q). Every other 7-10 with six clubs
  is constructive, a first cut of the proposal's "the 9-10 band splits by
  judgement".
- **Opener's answer.** One rule shared by all three treatments
  (`game_opposite`, `over_minor_invite`) answers a six-card minor: `3NT` when
  opener's HCP plus the floor of the range shown reach 23, or 22 with three
  cards in the minor; `6m` on 22+ HCP with at least a doubleton in the minor;
  otherwise the sign-off (pass of a natural `3♣`, `3♦` over the diamond
  `2♠!`). Opposite the 9-11 invitation opener therefore bids `3NT` on 14, or
  on 13 with three-card support; opposite the constructive 7-10 on 16, or 15
  with three clubs, so the 12-14 weak notrump always passes it. With five
  cards in a major and those 23 HCP opener bids a forcing `3M` instead, which
  responder raises on three and otherwise converts to `3NT`. No stopper
  check in any treatment. The contract-placing calls below are pinned to a
  pass.
- **The `TwoSpades` table.** Over `1♣ - 2♠!`: `2NT!` = 22+ HCP with a
  doubleton in a minor, asks the minor (responder bids `3♣` or `3♦`, opener
  then bids `6m` on a doubleton there, else `3NT`); `3♣!` = pass or correct,
  no game opposite clubs; `3♦!` = pass or correct, game opposite clubs but not
  opposite diamonds; `3♥`/`3♠` = forcing, five cards, 14+ HCP; `3NT` = game
  opposite either. Over `3♣!` responder passes
  with clubs or corrects to `3♦`, and opener then bids `3NT` if the hand
  accepts diamonds. Over `3♦!` responder passes with diamonds or bids `3NT`
  with clubs. With 6-6 responder is treated as holding diamonds.
- **Interference.** Their double of `2♠!` leaves the system on in every
  treatment (a rebase); under `TwoSpades` so does their double of `2NT!`,
  `3♣!` or `3♦!`. Under `TwoSpades` only, over their `(3♥)` or `(3♠)` overcall
  of `2♠!`: opener bids `3NT` with a stopper and a hand accepting both minors,
  `4♣!` (pass or correct) with three cards in each minor, else passes;
  responder corrects `4♣!` to `4♦` with diamonds and otherwise passes, and
  passes after `(3M) - -`. Every other contested auction is the floor's,
  including the fourth-seat overcall after `1♣ - 1♦!`, where the `Negative`
  treatment hides its invitation.
- **Prerequisites on `main`.** Added to `main`'s own treatment (`Direct`) so
  the comparison prices the treatments and not holes; these change how `main`
  bids and are priced by the `prior` arm. (1) Opener over an unpassed hand's
  `1♣ - 3♣` had no table (the floor bid it) and now has the shared rule.
  (2) Opener over an unpassed hand's `1♣ - 2♠!` was a closing table (`3NT` on
  15+ HCP else `3♦`, so the weak notrump never accepted) and now has the
  shared rule; a passed hand's `2♠!` (both minors) keeps the old closing
  table. (3) Their double of `1♣ - 2♠!` used to fall to the floor; now systems
  on. (4) Opener over `1♣ - 1♦ - 2♣ - 3♣` (the invitational raise) had no
  table; now `3NT` on 14+ HCP, else pass.
- **A fourth treatment, `BothMinors` (arm `minors`), added 2026-12-15 before
  the run.** Requested by jdh8 (`ClubInvite::BothMinors`) because one suit is
  easy to show after `1♣ - 1♦!` and the bidding becomes more natural. Authored
  in `src/bidding/strawberry/one_club.rs` (the commit after `959c69a8`, which
  holds the first three treatments): `1♣ - 3♣` is constructive,
  7-10 with six clubs, excluding the invitation, as in `Negative` and
  `TwoSpades`. `1♣ - 2♠!` shows 9-11 points, no four-card major, and at least
  four cards in each minor and five in one (5+ 4+; the passed hand's alert
  `strawberry:minors-invite`); it outranks the constructive `3♣` (taking
  six-four hands of 9-10) and the notrump ladder (so a 2=2=5=4 or 2=2=4=5 of
  9-11 leaves `1NT`/`2NT` for it). Over `2♠!`, opener bids `6NT` on 22+ HCP, a
  forcing `3M` on five cards and 14+ HCP (answered as in the other
  treatments), `3NT` on 14+ HCP, else the longer minor (`3♣` on equal length;
  responder corrects `3♣` to `3♦` on six diamonds); their double leaves the
  system on and their overcall is the floor's. Both one-minor invitations bid
  the negative `1♦!`: clubs as in `Negative`, diamonds on any 9-11 with six
  diamonds and fewer than four clubs. Over `1♣ - 1♦ - 1M`, `2NT` stays the
  balanced slam try, each jumps to three of its suit (`3♣` or `3♦`, six cards,
  invitational), and opener answers with the shared rule. This is not
  replicated over `1♣ - 1♦ - 2♣` because opener may hold long clubs: there is
  no jump, the club invitation uses the existing raises, and `2♦` (five
  diamonds, not forcing) widens from 7-9 to 7-11 (taken as the smaller change;
  jdh8's 8-11 option, bidding game with 15+, is left for a follow-up
  experiment). Prerequisite 5, added under every treatment (so `prior` prices
  it with the other four), adds opener's answer to `1♣ - 1♦ - 2♣ - 2♦` (which
  had no table): `3NT` on 16+ HCP (23 counting responder's floor of 7), a
  natural invitational `2NT` on 14-15 (not in jdh8's spec; added so the
  five-point `2♦` range has a way to game opposite 14-15), `3♣` on six clubs
  with at most a singleton diamond, else pass; over `2NT`, responder bids
  `3NT` on 9+ points, else `3♦` on six diamonds, else passes. Eleven tests
  cover the round (two more than before), building all four treatments; the 57
  Strawberry tests, clippy and the doc build pass on the final code. Reading
  `minors vs base`: positive is the alternative gaining on the page; more
  boards move than in the other two arms, in four classes to read apart in
  `bucket.node.minors.VUL.txt`: the constructive `3♣` hands (as in the other
  arms); the club invitation, now through `1♦!`; the diamond invitation, which
  leaves `2♠!` for `1♦!`; and the five-four minor hands of 9-11, which leave
  `1♦!` or the notrump ladder for `2♠!`. Extra limits for this arm: (a) the
  `2♦` range over `2♣` is 7-11 here and 8-11 is unpriced; (b) the diamond
  invitation now shares the `Negative` arm's exposure to a fourth-seat
  overcall of `1♦!`, bid by the net floor; (c) opener's preference over the
  both-minors `2♠!` and the 2=2=5=4 hands taken from the notrump ladder are
  this arm's reading of a one-line spec.
- **Arms**, all `--our-floor strawberry` vs BBA, each with its own card, cells
  none and both, 1,638,400 boards a cell, one seed, runner
  `scripts/ab-strawberry-outlets.sh`, pueue label `strawberry-club-invite`,
  results in `ab-results/strawberry-club-invite`: `base` (the queue snapshot
  `a1c99277`, `Direct` with the five prerequisites); `prior`
  (`8827ac13`, the unsigned twin of `75bfcf1b`, `main` before the round;
  prices the prerequisites); `negative`
  (snapshot `2d4989a9`), `twospades` (snapshot `9735049e`), and `minors`
  (snapshot `09c483cc`), each the base code with only `CLUB_INVITE` changed
  (to `Negative`, `TwoSpades`, `BothMinors`). Requeue: because prerequisite 5
  changes the base, the two queued tasks, which had not started, were removed
  and every arm snapshot was cut again from the new checkout; the earlier
  snapshots `902aae1f` and `bef78b54` were never run.
- **Reading it.** The runner prints `ARM vs base`, so a positive
  `negative vs base` or `twospades vs base` is the alternative gaining on the
  page, and `prior vs base` negated is the worth of the prerequisites. Plain
  double dummy is the verdict, PD the guard, delta = 0.002 IMPs/board. By
  book-lab B4 a book change is proposed only on a plain win in both cells. The
  affected hands (six clubs, no four-card major, 7-11) are about 1% of `1♣`
  openings by a rough first-seat census, so on the order of one board in 500
  can move, the scale of round 12's ask question, whose intervals were ±0.0002
  to ±0.0003 IMPs/board; non-inferiority at delta is therefore nearly
  automatic and says little here. Read `bucket.node.ARM.VUL.txt` first, at
  responder's first call (`1♣ - 3♣`, `1♣ - 1♦`, `1♣ - 2♠`), and IMPs per
  divergent board. Split the read by hand class: the 7-8 hands (negative on
  the page, `3♣` in both arms), the weaker 9-10 (same `3♣`, opener now passes
  more), and the invitation (rerouted). Trace the worst divergent boards
  before calling a loss.
- **Limits stated beforehand.** (1) The constructive `3♣` is partly a preempt:
  double dummy counts the cost of playing `3♣` instead of `2♣` or `1M` in full
  and the obstruction only through what BBA actually bids, so a plain loss on
  the 7-8 hands is no veto. (2) `Negative`'s main cost, the hidden invitation
  when fourth hand overcalls `1♦!`, is bid by the net floor, which was never
  trained on a Polish club; that arm measures the floor's judgement there.
  (3) Disclosure: the card is unchanged and carries the WJ header; how BBA
  reads `1♣ - 3♣` and `1♣ - 2♠` under it was not checked, and it is told
  nothing of the change. (4) The accept rule, the 22-HCP slam row and the
  definition of the invitation are first cuts, untuned, though identical
  across arms. (5) Opener never checks stoppers, in every arm. (6) Under `TwoSpades`, over `(3M)` a
  strong opener with no stopper and no three-three in the minors passes.
  (7) One opponent, BBA.
- **KR1 guard, read 2026-12-15.** `IDENTICAL` on `default` (shipped
  `american()`) and `IDENTICAL` on `instinct` (the ladder arm), 400,000
  boards per arm (`smoke-default`, seed 1). Run as pueue 4
  `smoke-club-invite` via `scripts/smoke-identity.sh 8827ac13` (control:
  `main` before round 15) against candidate snapshot `375db54c`, whose `src/`
  is identical to `main` at `59a261f7` (all four treatments and five
  prerequisites; only docs and a runner comment differ). Round 15's code is
  confined to `src/bidding/strawberry/`, so this is all it owes KR1.

**Round 15, read 2026-12-15** (pueue 5 `strawberry-club-invite`,
`scripts/ab-strawberry-outlets.sh`, base `a1c99277` = `59a261f7`, arms
`prior` `8827ac13`, `negative` `2d4989a9`, `twospades` `9735049e`, `minors`
`09c483cc`; seed `1797290617227823909`; `--our-floor strawberry` vs BBA;
1,638,400 boards/cell, none and both; δ = 0.002 IMPs/board; ARM vs `base`,
positive = arm beats page). Unpassed responder, 6♣ without 4M over Polish
`1♣` (INV within 9-11 = 11 pts or two of top three ♣ honours; other 7-10
CONST): `base` (`Direct`) `3♣` 9-11 INV 6♣, `2♠!` 9-11 6♦; `negative` `3♣`
7-10 CONST NF, ♣ INV via `1♦!` then `3♣` over `1M`, `2♠!` same; `twospades`
`3♣` CONST, `2♠!` either 6-card minor INV; `minors` (`BothMinors`) `3♣`
CONST, `2♠!` 9-11 both minors (5-4+), both one-minor INV via `1♦!` then `3m`
over `1M`; `prior` = pre-round `main` without the five prerequisites.

- **Headline (ARM vs `base`, IMPs/board; NI = non-inferior, W = win).**

  | Arm | Vul | Div | Plain | PD |
  | --- | --- | ---: | --- | --- |
  | `prior` | none | 1,393 | +0.0001 ±0.0002 (NI) | +0.0007 ±0.0003 (W) |
  | `prior` | both | 1,439 | +0.0002 ±0.0003 (NI) | +0.0008 ±0.0004 (W) |
  | `negative` | none | 623 | +0.0001 ±0.0002 (NI) | +0.0002 ±0.0002 (W) |
  | `negative` | both | 631 | +0.0002 ±0.0002 (NI) | +0.0002 ±0.0003 (NI) |
  | `twospades` | none | 839 | +0.0001 ±0.0001 (NI) | +0.0002 ±0.0002 (NI) |
  | `twospades` | both | 863 | +0.0002 ±0.0002 (NI) | +0.0001 ±0.0002 (NI) |
  | `minors` | none | 2,581 | +0.0003 ±0.0003 (W) | +0.0003 ±0.0004 (NI) |
  | `minors` | both | 2,639 | +0.0004 ±0.0004 (W) | +0.0002 ±0.0005 (NI) |

  Total IMPs plain / PD (none; both): `prior` +138 / +1,075; +291 / +1,391.
  `negative` +210 / +389; +291 / +380. `twospades` +196 / +255; +288 / +232.
  `minors` +506 / +413; +648 / +312. About one board in 600 to 2,600 moved,
  so non-inferiority at δ was automatic and says little.

- **Prerequisites (`prior` vs `base`; positive = pre-round `main` better).**
  Five prerequisites (shared accept over `1♣ - 3♣` and `1♣ - 2♠!`, systems
  on over X of `2♠!`, answers to `1♣ - 1♦! - 2♣ - 3♣` and `2♦`): plain wash,
  PD loss 0.0007 (none), 0.0008 (both) for prerequisites. Where `prior`
  signed off (passed `3♣`, or `3♦` over `2♠!`) vs `base` `3NT` (23 combined
  HCP, 22 with 3-card support, no stopper check; 14 HCP or 13 with 3 opposite
  9-11), `prior` gained +517 / +1,497 on 482 boards (none) and +690 / +1,849
  on 495 (both), about +1.1 to +1.4 plain and +3.1 to +3.7 PD/board. The rest
  (forcing `3M`, slam rows, `2♦` answers) was -379 / -422 on 911 (none) and
  -399 / -458 on 944 (both) to `prior` (prerequisite gain). The light `3NT`
  accept loses to signoff; clearest finding, common to every arm.

- **Split by hand class (fired boards, total IMPs plain / PD).**

  | `negative` class | None | Both |
  | --- | --- | --- |
  | 7-8 pts, 3♣ vs 1♦! | 349, +1 / -129 | 361, +71 / -164 |
  | ♣ INV, 1♦! vs 3♣ | 177, +42 / +115 | 177, -3 / +73 |
  | Same 3♣, pass vs 3NT (weaker 9-10) | 84, +212 / +441 | 85, +282 / +532 |
  | Same 3♣, pass vs forcing 3M | 7, -43 / -41 | 7, -56 / -54 |
  | Contested and later | 6, -2 / +3 | 1, -3 / -7 |

  | `twospades` class | None | Both |
  | --- | --- | --- |
  | 7-8 pts, 3♣ vs 1♦! | 349, +1 / -129 | 361, +71 / -164 |
  | ♣ INV, 2♠! vs 3♣ | 42, +17 / +7 | 46, -14 / -34 |
  | Same 3♣, pass vs 3NT | 84, +212 / +441 | 85, +282 / +532 |
  | Same 3♣, pass vs forcing 3M | 7, -43 / -41 | 7, -56 / -54 |
  | Same 2♠! (♦), 3♣! P/C vs 3♦ etc. | 331, -7 / -17 | 342, -11 / -26 |
  | Contested and later | 26, +16 / -6 | 22, +16 / -22 |

  | `minors` class | None | Both |
  | --- | --- | --- |
  | 7-8 pts, 3♣ vs 1♦! | 349, +1 / -129 | 361, +71 / -164 |
  | ♣ INV, 1♦! vs 3♣ | 137, -3 / +39 | 136, -11 / +20 |
  | 6-4 hands, 2♠! vs 3♣ | 37, +37 / +44 | 34, +23 / +31 |
  | ♦ INV, 1♦! vs 2♠! | 777, +91 / +411 | 775, +237 / +573 |
  | 5-4 minors, 2♠! vs 1♦! | 698, +253 / -140 | 733, +187 / -307 |
  | 5-4 minors, 2♠! vs 1NT/2NT | 469, +5 / -148 | 485, -8 / -216 |
  | Same 3♣, pass vs 3NT | 69, +128 / +309 | 69, +163 / +359 |
  | Same 3♣, pass vs forcing 3M | 5, -34 / -34 | 5, -46 / -46 |
  | Same 2♠!, opener's answer | 37, +31 / +61 | 40, +38 / +68 |
  | Contested and later | 3, -3 / +0 | 1, -6 / -6 |

  In `negative` and `twospades`, passing `3♣` vs `base` `3NT` is the whole
  plain gain (+212 of +210 none, +282 of +291 both): the accept rule (opener
  stops bidding thin `3NT` once `3♣` no longer promises 9), not rerouting.
  Rerouting ♣ INV was plain-flat (+42 none, -3 both; +17 none, -14 both);
  7-8 `3♣` jumps were plain-flat (+1, +71) and lost PD (-129, -164); DD does
  not price obstruction. Removing the accept-rule class leaves `minors` +378
  (none) and +485 (both) plain (no CI computed), from ♦ INV via `1♦!` (+91,
  +237), 5-4 minors out of `1♦!` (+253, +187; PD -140, -307), and 6-4 (+37,
  +23); 5-4 out of NT were plain-flat (+5, -8) and lost PD (-148, -216).

- **Verdict (B4).** Rule B4 proposes a book change only on a plain win in
  both cells. `minors` meets it (+0.0003 ±0.0003, +0.0004 ±0.0004; PD
  non-inferior both); `negative` and `twospades` do not (plain non-inferior
  both; no change proposed). Win is thin: lower bounds near zero, totals +506
  and +648 in 1,638,400 boards, a quarter (128 of 506, 163 of 648) from the
  accept-rule class. The note's original `negative` proposal was flat apart
  from the accept rule (neither supported nor refuted).

- **Limits and confounds.** (1) Every arm ran over the light first-cut accept
  rule; tightening it changes 9-11 INV's value in `base`, so rerun `minors`
  vs `base` after raising `3NT` accept to 24 or 25 combined HCP or requiring
  a stopper (proposed follow-up, not queued). (2) DD counts `3♣` overbid in
  full and obstruction only via BBA's calls. (3) `Negative` and `BothMinors`
  hide INV behind `1♦!`; 4th-hand overcalls hit a neural floor never trained
  on Polish club. (4) BBA's card was unchanged; its reading of `1♣ - 3♣` and
  `1♣ - 2♠!` was unchecked. (5) Under `BothMinors`, `2♦` over `1♣ - 1♦! - 2♣`
  is 7-11; jdh8's 8-11 option is unpriced. (6) One opponent (BBA). (7) No
  worst-board trace was made because no arm lost.

- **Proposed.** Both-minors `2♠!` with constructive `3♣` and both one-minor
  invitations via `1♦!` is proposed to jdh8 for the page (his to take or
  decline). `main` keeps `CLUB_INVITE = ClubInvite::Direct` in
  `src/bidding/strawberry/one_club.rs`; switching sets that constant to
  `ClubInvite::BothMinors`, so no branch is needed.

**Round 16, queued 2026-12-15** (whether opener's accept threshold over
six-card-minor invitations belongs at 23, 24, or 25).

- **Why.** Round 15 (read 2026-12-15) found opener's shared accept rule too
  light: opposite a six-card-minor invitation, opener bid 3NT at 23 combined
  HCP (opener's HCP plus the floor of responder's range; 22 with three-card
  support) with no stopper check. Where pre-round main signed off and round
  15's base bid that 3NT, signing off gained +517 / +1,497 total IMPs on 482
  boards at none and +690 / +1,849 on 495 at both (plain / PD). That
  confounds round 15's verdict: the both-minors `2♠!` won plain, and a
  quarter of its gain was opener passing `3♣` instead of bidding that 3NT.
  `docs/notrump-game-threshold.md` puts 3NT's break-even at 23.5 to 23.75
  combined HCP even with a six-card suit (gate 24). On 2026-12-15 jdh8
  decided to hold the polish.club page change, tune the accept rule by
  measurement first, and then rerun round 15's `minors` and `negative` arms
  over the tuned base. The accept rule is Strawberry code, not a book page
  (the page gives no continuation over `1♣ - 3♣` or `1♣ - 2♠!`), so this
  round is not a book-lab ledger question.
- **The change on main.** The threshold is now `ACCEPT = 23` in
  `src/bidding/strawberry/one_club.rs`, behaviour unchanged, used by
  `game_opposite` (3NT on `ACCEPT` combined, `ACCEPT - 1` with three cards in
  the minor) and by opener's forcing `3M` on a five-card major in
  `over_minor_invite` (same total). The same constant also sets opener's
  `3NT` and forcing `3M` over the both-minors `2♠!` and the forcing `3M` of
  the either-minor table, which only the round 15 alternatives play, so the
  rerun measures them over the tuned value. Not swept: the answers after
  `1♣ - 1♦ - 2♣` (`3♣` raise, `2♦`), which keep their own 23.
- **Arms.** Each arm is a snapshot of the checkout with only `ACCEPT`
  changed: `base` (23), `a24` (24, or 23 with three cards), and `a25` (25,
  or 24 with three). The three-card discount is kept; no stopper arm this
  round. Run: `scripts/ab-strawberry-outlets.sh`, pueue `strawberry-accept`,
  results `ab-results/strawberry-accept`, `--our-floor strawberry` vs BBA,
  cells none and both, 1,638,400 boards/cell, one fresh seed; the runner's
  new `STEPS` option also prints `a25 vs a24`. Read `bucket.node.ARM.VUL.txt`
  first, at opener's answer to `1♣ - 3♣` and `1♣ - 2♠!`, and after
  `1♣ - 1♦ - 2♣ - 3♣` if it moves.
- **The rule fixed beforehand.** Plain double-dummy is the verdict, PD the
  guard (jdh8, 2026-12-15): an arm replaces 23 only on a plain win in both
  cells. If `a24` wins plain in both cells it becomes the base, unless
  `a25 vs a24` also wins plain in both, in which case 25 does. If neither
  wins both cells, 23 stays and a stopper check is the next proposal. The
  winner lands on `main` without a second ask (Strawberry's own code; it owes
  only the smoke identity).
- **What follows.** Round 15's `minors` and `negative` arms are rerun against
  the tuned base (B4 unchanged: a book change is proposed only on a plain win
  in both cells), queued when this round is read. `twospades` and `prior` are
  dropped (`twospades` rerouted about 45 boards/cell and measured flat on
  them; the sweep itself prices the accept rule).
- **Limits.** About one board in 1,200 reaches these nodes, so intervals will
  be about ±0.0002 to ±0.0003; double dummy flatters a thin 3NT less than it
  flatters a slam, but the lead is still seen; no stopper check in any arm;
  one opponent, BBA.

**Round 16, read 2026-12-15: 24 wins plain in both cells and 25 adds nothing
on plain; `ACCEPT` goes to 24.**

Run: pueue `strawberry-accept` (`scripts/ab-strawberry-outlets.sh`), `base`
snapshot `24d80eaf` (`ACCEPT` = 23), arms `a24` (`26acbe6b`, 24) and `a25`
(`ee949b29`, 25), `SEED_BASE=1797329462930818499`, 1,638,400 boards per cell
(none and both vulnerable) against BBA 2/1, delta 0.002 IMPs/board. Plain DD
is the verdict; perfect defense (PD) is the guard. Plain and PD are IMPs/board
with 95% intervals; Contract-divergent gives board count and total plain / PD
IMPs.

| Comparison | Cell | Plain | PD | Contract-divergent |
| --- | --- | --- | --- | --- |
| `a24` vs `base` | none | +0.0003 ±0.0001 (win) | +0.0007 ±0.0002 (win) | 350 (+427 / +1,154) |
| `a24` vs `base` | both | +0.0003 ±0.0002 (win) | +0.0008 ±0.0002 (win) | 366 (+479 / +1,339) |
| `a25` vs `base` | none | +0.0003 ±0.0002 (win) | +0.0010 ±0.0002 (win) | 609 (+425 / +1,590) |
| `a25` vs `base` | both | +0.0002 ±0.0003 (non-inferior) | +0.0010 ±0.0003 (win) | 633 (+370 / +1,718) |
| `a25` vs `a24` | none | -0.0000 ±0.0001 (non-inferior) | +0.0003 ±0.0002 (win) | 259 (-2 / +436) |
| `a25` vs `a24` | both | -0.0001 ±0.0002 (non-inferior) | +0.0002 ±0.0002 (win) | 267 (-109 / +379) |

By node for `a24` vs `base` (`boards: plain / PD IMPs`; leading `-` is a
pass). Every divergent board is one where `base` bids `3NT` and `a24` does
not; no forcing-`3M` board moved under `a24`.

| Node, `a24`'s call | none | both |
| --- | --- | --- |
| `1♣ - 3♣ -`, `pass` | 85: +94 / +255 | 90: +79 / +274 |
| `- 1♣ - 3♣ -`, `pass` | 33: +66 / +138 | 34: +66 / +146 |
| `1♣ - 2♠ -`, `3♦` | 160: +217 / +564 | 165: +281 / +688 |
| `- 1♣ - 2♠ -`, `3♦` | 72: +50 / +197 | 77: +53 / +231 |

All four nodes gain on both scores in both cells, about +1.2 / +1.3 plain and
+3.3 / +3.7 PD IMPs per divergent board.

Under `a25` vs `base`, boards where `base` bids `3NT` and `a25` signs off gain
on plain: 567 boards (+537 plain) at none and 589 boards (+526) at both. On
boards where `base` bids the forcing `3♥`/`3♠` on a five-card major and `a25`
does not, `a25` loses on both scores: 42 boards (-112 plain / -84 PD) at none
and 44 boards (-156 / -120) at both, about -2.7 / -3.5 plain IMPs per board.
The forcing `3M` at 23-24 combined HCP is worth keeping, and stepping to 25
gives it up. From 24 to 25 (`a25` vs `a24`), the net is -2 / -109 plain and
+436 / +379 PD: the 24-HCP `3NT`s removed are break-even on plain and go down
doubled often enough to lose on PD.

Verdict under the pre-registered rule: `a24` wins plain in both cells and
`a25` vs `a24` wins plain in neither (non-inferior in both), so 24 replaces 23
for `ACCEPT` in `src/bidding/strawberry/one_club.rs`. PD prefers 25 over 24 by
+0.0003 / +0.0002 IMPs/board; recorded, not the verdict. This agrees with
`docs/notrump-game-threshold.md` (`3NT` break-even 23.5 to 23.75 combined HCP
with a six-card suit, gate 24). The overall effect is tiny: about one board in
4,600 moves. The answers after `1♣ - 1♦ - 2♣` keep their own 23 and did not
move.

Next (per the pre-registered plan, no second ask needed): land `ACCEPT = 24`
on `main` with its smoke identity, then rerun round 15's `minors` and
`negative` arms over the tuned base (book-lab B4 unchanged). Landed the same
day as `ACCEPT = 24`; its smoke identity read IDENTICAL on both house arms
(pueue `smoke-strawberry-accept`, 400,000 boards, control `16dae157`).
Limits: no stopper check in any arm, one opponent (BBA), double dummy.

**Round 17, queued 2026-12-15** (whether the `minors` and `negative`
club-invitation treatments still beat the page over `ACCEPT = 24`, and where
the constructive `1♣ - 3♣` floor belongs among 5, 6, 7, and 8 with the top
fixed at 10).

- **Why.** Two questions share one run so `base` is generated once and every
  arm shares one seed. (a) Round 15's rerun, owed since round 16: round 15
  found only the both-minors `2♠!` (`minors`) winning plain in both cells,
  with a quarter of its gain coming from opener's too-light accept rule; round
  16 tuned that threshold to `ACCEPT = 24` (commit `cb93446b`), so `minors`
  and `negative` must be re-tested against the page. (b) New, asked by jdh8 on
  2026-12-15: round 15's arms all played constructive `1♣ - 3♣` as 7-10 and
  never varied its floor; this tests floors of 5, 6, 7, and 8 with the top
  fixed at 10.
- **Arms.** Each arm is a snapshot of checkout `cb93446b` with only constants
  in `src/bidding/strawberry/one_club.rs` changed, pinned as
  `refs/ab/strawberry-club-floor-NAME`: `base` is the checkout, the page
  (`CLUB_INVITE = Direct`: `3♣` is 9-11 invitational); `negative` is
  `CLUB_INVITE = Negative`, `CONSTRUCTIVE = 7`; `minors` is
  `CLUB_INVITE = BothMinors`, `CONSTRUCTIVE = 7`; `m5`, `m6`, and `m8` are
  `BothMinors` with `CONSTRUCTIVE` = 5, 6, 8. The floor sweep runs under
  `BothMinors` only (the treatment round 15 proposed); `twospades` and `prior`
  stay dropped. Responder with six clubs, no four-card major, and
  `CONSTRUCTIVE` to 10 points that is not the invitation bids `3♣`; hands
  below the floor stay in the negative `1♦!`. The count is the book's upgraded
  points (`constraint::points`: HCP plus a shape upgrade of 0 to 2; a 6-3-2-2
  hand counts one above its HCP), the same gauge round 15's 7-10 used.
  Opener's answers move with the floor automatically: `3NT` on 24 combined HCP
  counting responder at the floor (23 with three clubs), so at floor 5 opener
  needs 19 HCP, or 18 with three clubs. A scratch build of `m5` confirmed
  `32.432.32.A65432` bids `3♣`, `32.432.32.K65432` bids `1♦!`, and opener's
  `3NT` over it needs 19. Queued via `scripts/ab-strawberry-outlets.sh`
  (pueue label `strawberry-club-floor`, results in
  `ab-results/strawberry-club-floor`): `--our-floor strawberry` vs BBA, cells
  none and both, 1,638,400 boards per cell, one fresh seed, `DIFF_JSONL=1`.
  `STEPS` also prints the adjacent floor diffs: `m6 vs minors`, `m5 vs m6`,
  `m8 vs minors`.
- **Reading rule.** For (a): book-lab B4 unchanged; a book change is proposed
  only on a plain double-dummy win in both cells of `ARM vs base`, with PD as
  the guard. For (b) (proposed by the agent, not yet confirmed by jdh8; jdh8
  should confirm or replace it before the read): the floor moves one step only
  when that step's adjacent diff wins plain in both cells. Choose 6 if
  `m6 vs minors` wins; 5 only if `m5 vs m6` also wins; 8 if `m8 vs minors`
  wins; otherwise 7 stays. If both `m6 vs minors` and `m8 vs minors` win, that
  is a contradiction to trace, not a verdict. The floor that wins becomes the
  constructive floor of any proposal to the book; it is not a ledger row of
  its own.
- **Read first.** Check `bucket.node.ARM.VUL.txt` at responder's first call
  before any headline. For the steps, run `ab-dump-bucket` by hand on the two
  arm directories (the runner writes bucket files only against `base`). Split
  each step by the points of the hands that moved (the 5s, the 6s, the 7s) and
  by opener's hand type (12-14 balanced, clubs, strong), and trace the worst
  boards before calling a loss.
- **Limits.** Double dummy prices a weak jump's obstruction only through what
  BBA chose to bid over it, and counts every overbid in full. BBA's card is
  unchanged and its reading of our `1♣ - 3♣` is unchecked. The sweep runs
  under `BothMinors` only, so a floor verdict under `Negative` is an
  inference. Each step moves few boards, so intervals will be near ±0.0002.
  One opponent, BBA.

**Round 17, read 2026-12-16: neither rerun arm wins plain over `ACCEPT = 24`,
so round 15's proposal is withdrawn; no floor step wins plain in both cells, 7
stays, and the floor is confounded with opener's forcing `3M`.**

**Run:** pueue label `strawberry-club-floor`, runner
`scripts/ab-strawberry-outlets.sh`, queue snapshot `fce647b5`, `base` = tree
of `cb93446b` (page: `CLUB_INVITE = Direct`, `1♣ - 3♣` = 9-11 invitational,
over round 16's `ACCEPT = 24`). Arms: `negative` `a904a0ea` (`3♣` 7-10
constructive, club invitation through `1♦!`), `minors` `3223f7ac` (`3♣` 7-10
constructive, `2♠!` = 9-11 both minors, one-minor invitations through `1♦!`),
`m5` `3cf62eb0`, `m6` `1c98e56a`, `m8` `33ada823` (`minors` with floor 5, 6,
8 instead of 7, top 10). `SEED_BASE=1797347132278792545`. Run with
`--our-floor strawberry` vs BBA 2/1, 1,638,400 boards/cell, none and both
vulnerable, delta 0.002 IMPs/board; plain DD verdict, perfect defence guard.

Headline, arm vs `base` (IMPs/board ±95%; NI = non-inferior, W = win,
L = loss; Div = contract-divergent boards; Total = plain / PD IMPs):

| Arm | Vul | Div | Plain | PD | Total |
| --- | --- | --- | --- | --- | --- |
| `negative` | none | 583 | -0.0001 ±0.0002 (NI) | -0.0001 ±0.0002 (NI) | -182 / -172 |
| `negative` | both | 622 | -0.0000 ±0.0002 (NI) | -0.0001 ±0.0003 (NI) | -71 / -137 |
| `minors` | none | 2,746 | +0.0002 ±0.0003 (NI) | +0.0002 ±0.0003 (NI) | +347 / +377 |
| `minors` | both | 2,852 | +0.0002 ±0.0004 (NI) | +0.0001 ±0.0004 (NI) | +299 / +168 |
| `m5` | none | 3,057 | +0.0002 ±0.0003 (NI) | +0.0003 ±0.0004 (NI) | +275 / +458 |
| `m5` | both | 3,179 | -0.0000 ±0.0004 (NI) | +0.0000 ±0.0005 (NI) | -17 / +22 |
| `m6` | none | 2,897 | +0.0003 ±0.0003 (NI) | +0.0003 ±0.0004 (NI) | +424 / +536 |
| `m6` | both | 3,014 | +0.0002 ±0.0004 (NI) | +0.0001 ±0.0005 (NI) | +265 / +232 |
| `m8` | none | 2,588 | +0.0003 ±0.0003 (W) | +0.0004 ±0.0003 (W) | +540 / +668 |
| `m8` | both | 2,680 | +0.0003 ±0.0004 (NI) | +0.0003 ±0.0004 (NI) | +499 / +479 |

Floor steps (one arm vs its neighbour):

| Step | Vul | Div | Plain | PD | Total |
| --- | --- | --- | --- | --- | --- |
| `m6` vs `minors` (floor 7 to 6) | none | 210 | +0.0000 ±0.0001 (NI) | +0.0001 ±0.0001 (NI) | +70 / +155 |
| `m6` vs `minors` | both | 227 | -0.0000 ±0.0001 (NI) | +0.0000 ±0.0002 (NI) | -49 / +47 |
| `m5` vs `m6` (floor 6 to 5) | none | 221 | -0.0001 ±0.0001 (NI) | -0.0000 ±0.0001 (NI) | -149 / -62 |
| `m5` vs `m6` | both | 233 | -0.0002 ±0.0001 (L) | -0.0001 ±0.0002 (NI) | -294 / -219 |
| `m8` vs `minors` (floor 7 to 8) | none | 172 | +0.0001 ±0.0001 (W) | +0.0002 ±0.0001 (W) | +192 / +293 |
| `m8` vs `minors` | both | 187 | +0.0001 ±0.0001 (NI) | +0.0002 ±0.0001 (W) | +196 / +308 |

**(a) Round 15 rerun.** Round 15 (over the old accept of 23) had `minors` at
+0.0003 ±0.0003 and +0.0004 ±0.0004 (win both; totals +506 and +648 plain).
`minors` vs `base` by hand class (seats merged; boards, plain / PD IMPs):

| Class | None | Both |
| --- | --- | --- |
| Diamond invitation, `1♦!` instead of `2♠!` | 887, +126 / +374 | 902, +262 / +539 |
| 5-4 minors, `2♠!` instead of `1♦!` | 713, +386 / +243 | 741, +199 / -73 |
| 5-4 minors, `2♠!` instead of `1NT` | 409, -63 / -168 | 426, -170 / -286 |
| 5-4 minors, `2♠!` instead of `2NT` | 84, -13 / +27 | 86, -29 / +19 |
| 7-8 points, `3♣` instead of `1♦!` | 313, -41 / -239 | 348, +91 / -147 |
| Club invitation, `1♦!` instead of `3♣` | 159, -108 / -61 | 165, -141 / -127 |
| 6-4 hands, `2♠!` instead of `3♣` | 50, +24 / +59 | 50, +30 / +62 |
| Both bid `3♣`, opener passes where `base` bids `3NT` | 28, +39 / +100 | 29, +55 / +134 |
| Both bid `3♣`, opener passes where `base` bids forcing `3M` | 17, -62 / -50 | 17, -92 / -74 |

From round 15: "opener passes where `base` bids `3NT`" shrank from 69 boards
(+128, +163 plain) to 28 and 29 (+39, +55) as round 16 intended; club invite
via `1♦!` went from flat (-3, -11) to a loss (-108, -141); the rest matches.

**`negative` vs `base` (none; both):** 7-8 points `3♣` vs `1♦!`: 313, -41 /
-239; 348, +91 / -147. Club invite `1♦!` vs `3♣`: 203, -138 / -40; 208, -161 /
-114. Pass vs `3NT`: 36, +59 / +136; 37, +79 / +176. Pass vs forcing `3M`: 22,
-65 / -44; 22, -95 / -67.

**Verdict (a):** book-lab B4 requires a plain win in both cells. Over
`ACCEPT = 24` no arm meets B4: `minors` is +347 and +299 (NI both), `negative`
is slightly negative, and `m8` vs `base` wins plain at none only. Round 15's
proposal (both-minors `2♠!`) is withdrawn; the page is told "no change".
`minors` keeps a positive point estimate, so it is not refuted, only unproven.

**(b) Constructive `3♣` floor.** Main finding: a confound. Opener's answers
count responder at the floor (`3NT`, or forcing `3♥`/`3♠` on a five-card
major, needs `ACCEPT` (24) HCP counting responder at the floor). Every
one-point step also moves opener's threshold by one HCP on every `3♣` hand.
Step split (first call vs opener answer to `3♣`; boards, plain / PD):

| Step and class | None | Both |
| --- | --- | --- |
| `m8` vs `minors`: first call (7-point hands back to `1♦!`) | 137, +75 / +200 | 151, +45 / +188 |
| `m8` vs `minors`: opener bids forcing `3M` on 16 where `minors` passes | 28, +118 / +99 | 28, +165 / +141 |
| `m8` vs `minors`: other | 7, -1 / -6 | 8, -14 / -21 |
| `m6` vs `minors`: first call (6-point hands bid `3♣`) | 121, +136 / +108 | 128, +120 / +70 |
| `m6` vs `minors`: opener passes where `minors` bids forcing `3M` on 17 | 62, -75 / +11 | 70, -173 / -68 |
| `m6` vs `minors`: opener bids `3NT` instead of `3M` | 15, -33 / -37 | 16, -40 / -44 |
| `m6` vs `minors`: opener passes instead of `3NT` | 9, +34 / +63 | 9, +43 / +69 |
| `m5` vs `m6`: first call (5-point hands bid `3♣`) | 110, +8 / -24 | 117, -51 / -130 |
| `m5` vs `m6`: opener passes where `m6` bids `3♥` | 29, -133 / -123 | 32, -203 / -190 |
| `m5` vs `m6`: opener passes where `m6` bids `3♠` | 27, -19 / +25 | 29, -45 / +11 |
| `m5` vs `m6`: opener bids `3NT` instead of `3M` | 14, -26 / -28 | 14, -30 / -32 |
| `m5` vs `m6`: opener passes instead of `3NT` | 36, +37 / +94 | 37, +37 / +109 |

Responder's hands are within noise at every step (6-pt `3♣` gains about +1
plain IMP/board, 7-pt loses about half an IMP/board, 5-pt flat to negative;
110 to 150 boards/class, 95% noise roughly ±140 IMPs). The clear signal is
opener's forcing `3M`: bidding one HCP lighter gains about +4 to +6 plain
IMPs/board in `m8` (28 boards), and giving it up costs in `m6` and `m5`. This
agrees with round 16 (dropping forcing `3M` at 23-24 cost -112 / -156 plain
on 42 / 44 boards); the floor verdict is coupled, `m8`'s edge mostly `3M`.

**First call by opener's hand type** (reader's classes: strong = 18+ HCP;
balanced = 12-14, 4333/4432/5332; clubs = rest; boards, plain / PD, none;
both; `m8` vs `minors` positive = `1♦!` beating `3♣`). Weak `3♣` gains vs
weak balanced (obstruction), loses vs strong and clubs at every floor (noise):

| Step | Balanced | Strong | Clubs |
| --- | --- | --- | --- |
| `m6` vs `minors` (6-pt `3♣`) | 42, +109 / +131; 43, +90 / +109 | 57, +52 / +11; 61, +79 / +21 | 22, -25 / -34; 24, -49 / -60 |
| `m5` vs `m6` (5-pt `3♣`) | 27, +60 / +61; 29, +60 / +59 | 58, -40 / -77; 63, -62 / -128 | 25, -12 / -8; 25, -49 / -61 |
| `m8` vs `minors` (7-pt `1♦!`) | 33, -44 / +3; 36, -23 / +55 | 62, +65 / +101; 70, +28 / +60 | 42, +54 / +96; 45, +40 / +73 |

**Loss trace (`m5` vs `m6`, both):** the worst boards are opener jumping
`1♣ - 3♣ - 6♣` opposite a 5-count (3 of the worst 6), and opener passing `3♣`
on 18 with a five-card major. Both are opener's answers, not the jump.

**Verdict (b):** reading rule (agent's proposal, unconfirmed by jdh8): floor
moves only on a plain win in both cells. No step does (`m6` vs `minors`
neither, `m5` vs `m6` L at both, `m8` vs `minors` W at none and NI at both,
W PD in both). So 7 stays; accepting PD or one cell picks 8 (jdh8's choice).

**Proposed (not queued; needs new constant + jdh8's rule):** give forcing `3M`
its own threshold one below `ACCEPT` under `minors` at 7; re-read floor step.

**Limits:** DD prices obstruction only via BBA's calls; BBA's card unchanged
and its reading of `1♣ - 3♣` unchecked; floor sweep under `BothMinors` only;
one opponent; both cells share one seed (same deals, not independent);
opener-type classes are reader's (HCP and shape), not the book's; still
unpriced from round 15: `1♣ - 1♦ - 2♣ - 2♦` as 7-11 vs 8-11. (Dropped by jdh8
2026-12-16: the range exists only under the withdrawn both-minors arm; it
reopens only if that proposal is revived.)

**Round 18, queued 2026-12-16** (whether opener's forcing `3M` over the
constructive `1♣ - 3♣` should need only the five cards, and the floor of that
`3♣` re-read with the `3M` held fixed).

- **Why.** Round 17 found the floor steps confounded: opener's forcing
  `3♥`/`3♠` over `1♣ - 3♣` (five-card major, game-forcing; responder raises on
  three, else `3NT`) was gated on `ACCEPT` (24) HCP combined counting responder
  at the floor, so floor 7 required 17 HCP from opener and floor 8 required 16.
  Bidding it on 16 scored +118 / +165 plain IMPs on 28 boards per cell in
  `m8 vs minors`. jdh8 (2026-12-16) pointed at the selection: in a `1♣`
  opening, the club leg (12-16 points, 5+♣ or 4=4=1=4) excludes a five-card
  major outright and the weak notrump leg is 2-4 in every suit, so every such
  opener sits in the strong leg, 17+ upgraded points (`constraint::points`, HCP
  plus 0 to 2 for shape). The HCP gate therefore only holds back hands upgraded
  for shape: the 16-HCP openers that moved in round 17 all had fewer than five
  clubs (shapes such as 4=5=4=0 and 2=6=5=0). Any HCP gate of 15 or lower is
  vacuous because the upgrade tops out at 2, making "any five-card major" and
  "15 HCP" identical. The page's own `3♣` (floor 9, gate 15) was never gated in
  effect; only the constructive arms were handicapped.
- **Arms.** New constant `ANY_MAJOR_FORCES` in
  `src/bidding/strawberry/one_club.rs`, `false` on main (behaviour unchanged:
  the same constraint is built); `true` drops the HCP gate in
  `over_minor_invite` at every call site (moving no hand at the floor-9 sites).
  Snapshots of this commit with only constants changed, pinned as
  `refs/ab/strawberry-major-force-NAME`: `base` is the checkout, the page
  (`CLUB_INVITE = Direct`); `minors` is `BothMinors`, `CONSTRUCTIVE = 7`, gate
  on (round 17's arm); `any` is `minors` with `ANY_MAJOR_FORCES = true`;
  `m6any` and `m8any` are `any` with `CONSTRUCTIVE` = 6 and 8. Runner
  `scripts/ab-strawberry-outlets.sh`, pueue label `strawberry-major-force`,
  results `ab-results/strawberry-major-force`: `--our-floor strawberry` vs BBA,
  cells none and both, 1,638,400 boards per cell, one fresh seed,
  `DIFF_JSONL=1`, `STEPS="any:minors m6any:any m8any:any"`. About 5 hours.
- **Reading rule.** Version 2 (proposed by the agent 2026-12-16 after jdh8
  asked for it to be worked on; confirmed by jdh8 the same day, before the
  read). Replaces the first proposal, which read all three questions as "plain
  win in both cells". The two cells are the same deals scored twice, and on
  round 17's boards their per-board swings correlate 0.99 on the `3M` class and
  0.91 to 0.93 on the other classes, so "both cells" is one test read twice,
  not a replication; and the three questions are of three different kinds.
  - (1) **The `3M` (`any vs minors`).** Accuracy: a continuation the book is
    silent on, and a gate that was the agent's first cut, not the book's.
    Validity check first: every contract-divergent board must sit at opener's
    answer to `3♣` with a five-card major and 15 or 16 HCP; anything else
    moving voids the read. Rule: `ANY_MAJOR_FORCES` becomes `true` unless `any`
    loses. Precisely, it flips on a plain win in either cell, and also on a
    wash, as the simpler rule (no gate; opener in the strong leg, 17+ points,
    facing 7-10 is game values) with the point estimate recorded as the
    evidence; it stays `false` only if a cell's verdict is a plain loss, or
    both cells' plain point estimates are negative, in which case the worst
    boards are traced before the gate is called right. Non-inferiority at delta
    0.002 is automatic here (about 30 boards cannot move 0.002 IMPs/board) and
    is not cited as proof. PD is recorded, not a veto (against BBA). The flip
    on main is still jdh8's and owes the smoke identity.
  - (2) **The floor (`m6any vs any`, `m8any vs any`).** Obstruction in part
    (book-lab §4): DD counts the weak jump's overbid in full and its effect
    only through BBA's calls, so a DD loss is not a veto and a DD win is
    understated. Read on responder's first call only (the hands that change
    between `3♣` and `1♦!`); boards differing only at opener's answer (the
    `3NT` accept still counts responder at the floor) are reported separately
    and excluded from the floor's statistic. Statistic: mean plain IMPs per
    first-call board, averaged over the two cells per deal, with its 95%
    interval. Rule: the floor moves off 7 only if that interval excludes 0 in
    round 18 alone, in favour of the step; both steps winning is a
    contradiction to trace, not a verdict. Otherwise 7 stays, recorded as "DD
    cannot separate the floors", not as "7 is right", and the floor remains the
    book's judgement. Beside the verdict, report the pooled estimate with round
    17's first-call boards for the same step (`m6 vs minors`, `m8 vs minors`;
    independent deals, same hands, opener's `3M` differing on a few of them):
    an estimate only, because round 17 was read before this rule was written.
  - (3) **The page (book-lab B4).** Candidate fixed by (1) and (2) before it is
    read: `any` if the constant flips, else `minors`; with the floor (2) picks.
    B4 unchanged: a book change is proposed only on a plain win in every cell
    of that arm vs `base`. Round 18's `minors vs base` is an exact replication
    of round 17's (the same two behaviours on fresh deals): report the two
    rounds pooled, 3,276,800 boards per cell, as the best estimate of the
    both-minors treatment under the gated `3M`. A wash leaves the page
    unchanged and the proposal "unproven".
- **Power.** From round 17's per-board spreads (IMPs per contract-divergent
  board, average of the two cells):
  - **`3M` class.** 29 boards, mean +4.60, sd 7.00, t = 3.54. Round 18 expects
    about 30 boards, standard error about 1.3. If the true effect is +4.6, a
    win is about 90% likely; if it is half that (the estimate was found after
    the fact), about 45%. Hence the rule in (1) does not hang on a win.
  - **Floor, first call.** sd about 6.5 on 118 to 153 boards per step, standard
    error about 0.58, so a single round detects (80% power) only effects of
    about 1.6 IMPs per affected board. Round 17 measured +1.00 (t = 1.71) for
    the 6-point `3♣`, +0.39 (t = 0.75) for sending the 7-point hand to `1♦!`,
    and -0.18 (t = -0.31) for the 5-point `3♣`. Pooled over two rounds, the
    standard error is about 0.41. One IMP per affected board is about 0.0001
    IMPs/board overall: whichever floor is right, DD prices the choice at no
    more than that.
  - **The page.** Round 17's `minors vs base` was +0.11 IMPs per divergent
    board, sd 5.15, on 2,899 boards (t = 1.16); overall +0.0002 ±0.0003 (none)
    and +0.0002 ±0.0004 (both). If the true effect is +0.0002 to +0.0003
    IMPs/board, one round wins in both cells well under half the time. A
    decisive B4 read at +0.0002 (80% power in the both cell) needs about eight
    times the boards, roughly 13 million per cell and about 16 hours of queue
    for the two arms and two cells. Not queued; jdh8's call whether the page
    question is worth it, or whether B4's recorded alternative (propose on
    non-inferiority) or bridge judgement decides.
- **Read first.** `any vs minors` should move about 30 contract-divergent
  boards per cell, all at opener's answer to `3♣` with 15 or 16 HCP: check that
  via the jsonl node split before the headline; anything else moving is a bug.
  For the floor steps, split responder's first call from opener's answer as in
  round 17: the `3NT` accept still counts responder at the floor (round 17: 9
  boards per cell at 7 to 6, 1 at 7 to 8), leaving a residual coupling to
  report separately.
- **Limits.** About 30 boards per cell puts the interval near ±0.0001
  IMPs/board, and the two cells share one seed (the same deals), so they are
  not independent replications (the fresh seed makes this run one independent
  replication of round 17's +118 / +165). Double dummy; one opponent, BBA, card
  unchanged. The continuation is the first cut: no slam try over `3M`, and
  responder's `3NT` is not checked for stoppers.

**Round 18, read 2026-12-16: the forcing `3M` on any five-card major is a
wash with a positive estimate, so by the rule `ANY_MAJOR_FORCES` becomes
`true` (jdh8's flip); the floor stays 7, and 8 is the one step DD rejects;
the page proposal stays unproven.**

**Run:** pueue label `strawberry-major-force`, runner
`scripts/ab-strawberry-outlets.sh`, queue snapshot `1430d155`, `base` the
checkout (the page). Arms `minors` `2522306e`, `any` `8b11001a`, `m6any`
`fe8e256d`, `m8any` `b9a7415c`. `SEED_BASE=1797386697631271898`,
`--our-floor strawberry` vs BBA 2/1, 1,638,400 boards/cell, none and both
vulnerable, delta 0.002 IMPs/board; plain DD verdict, perfect defence
recorded. The reading rule is version 2 above, unchanged between its
confirmation and the read.

Headline (IMPs/board ±95%; NI = non-inferior, L = loss; Div =
contract-divergent boards; Total = plain / PD IMPs):

| Pair | Vul | Div | Plain | PD | Total |
| --- | --- | --- | --- | --- | --- |
| `any` vs `minors` | none | 52 | +0.0000 ±0.0001 (NI) | -0.0000 ±0.0001 (NI) | +45 / -29 |
| `any` vs `minors` | both | 53 | +0.0000 ±0.0001 (NI) | -0.0000 ±0.0001 (NI) | +43 / -31 |
| `m6any` vs `any` (floor 7 to 6) | none | 159 | +0.0000 ±0.0001 (NI) | -0.0001 ±0.0001 (NI) | +39 / -90 |
| `m6any` vs `any` | both | 165 | +0.0001 ±0.0001 (NI) | -0.0000 ±0.0001 (NI) | +90 / -73 |
| `m8any` vs `any` (floor 7 to 8) | none | 130 | -0.0001 ±0.0001 (L) | -0.0000 ±0.0001 (NI) | -139 / -76 |
| `m8any` vs `any` | both | 145 | -0.0001 ±0.0001 (L) | -0.0001 ±0.0001 (NI) | -190 / -85 |
| `minors` vs `base` | none | 2,658 | +0.0002 ±0.0003 (NI) | +0.0002 ±0.0003 (NI) | +298 / +303 |
| `minors` vs `base` | both | 2,768 | +0.0001 ±0.0004 (NI) | +0.0000 ±0.0004 (NI) | +210 / +49 |
| `any` vs `base` | none | 2,635 | +0.0002 ±0.0003 (NI) | +0.0002 ±0.0003 (NI) | +348 / +268 |
| `any` vs `base` | both | 2,744 | +0.0002 ±0.0004 (NI) | +0.0000 ±0.0004 (NI) | +265 / +18 |
| `m6any` vs `base` | none | | +0.0002 ±0.0003 (NI) | +0.0001 ±0.0004 (NI) | +387 / +177 |
| `m6any` vs `base` | both | | +0.0002 ±0.0004 (NI) | -0.0000 ±0.0005 (NI) | +351 / -58 |
| `m8any` vs `base` | none | | +0.0001 ±0.0003 (NI) | +0.0001 ±0.0003 (NI) | +208 / +192 |
| `m8any` vs `base` | both | | +0.0000 ±0.0004 (NI) | -0.0000 ±0.0004 (NI) | +79 / -64 |

**Read first: passes.** Every contract-divergent board of `any vs minors`
(52 none, 53 both; 53 deals in the union) parts at opener's answer to `3♣`,
where `any` bids `3♥`/`3♠` and `minors` passes, on a five-card major with 16
HCP (33, 34 boards) or 15 HCP (19, 19). The count is about 50, not the 30 the
queue note expected: round 17's 28 boards were the 16-HCP hands alone, and
the 15-HCP hands are the rest.

**(1) The `3M`.** Per deal, averaged over the two cells: plain +0.83 IMPs
(53 deals, sd 8.07, se 1.11, t = +0.75, 95% -1.34 to +3.00); PD -0.57 (sd
10.19, t = -0.40). Neither cell is a plain loss and both plain point
estimates are positive, so this is the rule's wash: `ANY_MAJOR_FORCES`
becomes `true` as the simpler rule, with +45 / +43 plain IMPs the recorded
evidence. Round 17's +118 / +165 on the 16-HCP hands (+4.6 per board) did
not replicate at that size: the fresh seed prices the ungated `3M` at under
one IMP a board. The flip on main is jdh8's and owes the smoke identity.

Flipped by jdh8 2026-12-16: `ANY_MAJOR_FORCES = true` on main. On the page's
route (`Direct`, floor 9) the dropped gate was 15 HCP, and no hand under it
reached the node in this round's 3.28M boards (every moved hand held 15 or
16), so the page route is taken as unmoved; that is an inference from this
run, not a seeded identity of `strawberry()`.
The page stays as it is, 9-11 invitational (jdh8, 2026-12-16): (3) below is
not a plain win in both cells.

**(2) The floor.** Split by where the auctions part (deals, plain / PD IMPs;
"first call" = responder's `3♣` vs `1♦!`, "answer" = opener's answer to
`3♣`, the residual `3NT` coupling):

| Step and class | None | Both |
| --- | --- | --- |
| `m6any` vs `any`: first call (6-point hands bid `3♣`) | 153, +46 / -85 | 159, +96 / -70 |
| `m6any` vs `any`: answer | 6, -7 / -5 | 6, -6 / -3 |
| `m8any` vs `any`: first call (7-point hands back to `1♦!`) | 127, -140 / -67 | 141, -202 / -91 |
| `m8any` vs `any`: answer | 3, +1 / -9 | 3, +6 / -2 |
| `m8any` vs `any`: later (one deal, parts eight calls after `1♣`) | 0 | 1, +6 / +8 |

The rule's statistic, mean plain IMPs per first-call deal averaged over the
cells, with the pooled estimate beside it (round 17's `m6 vs minors` and
`m8 vs minors` first-call deals; an estimate only):

| Step | Round 18 | Round 17 | Pooled |
| --- | --- | --- | --- |
| 7 to 6 | +0.44 (161 deals, se 0.52, 95% -0.58 to +1.46) | +1.00 (128, se 0.58) | +0.69 (289, se 0.39, 95% -0.07 to +1.45) |
| 7 to 8 | -1.20 (143 deals, se 0.51, 95% -2.20 to -0.19) | +0.39 (153, se 0.52) | -0.38 (296, se 0.37, 95% -1.10 to +0.35) |

No step's interval excludes 0 in its favour, so 7 stays. The step to 8 has an
interval wholly below 0 in round 18 alone: with the `3M` held fixed, DD
rejects sending the 7-point hand through `1♦!`, and round 17's `m8` gain was
the confound (the `3M` one HCP lighter), as round 17 suspected. The step to 6
is positive in both rounds and short of the rule in both: between 6 and 7 DD
cannot separate the floors, and the floor remains the book's judgement. PD
per first-call deal is -0.48 (7 to 6) and -0.55 (7 to 8), both within noise.

**(3) The page.** The candidate is `any` at floor 7. Against `base` it is
+348 / +265 plain IMPs, non-inferior in both cells and a win in neither, so
B4 is not met: the page is told "no change" and the both-minors treatment
stays unproven, not refuted. `minors vs base` replicated round 17 (+298 /
+210 here, +347 / +299 there). Pooled over the two rounds, 3,276,800 boards
per cell: plain +0.00020 ±0.00021 (none, +645 IMPs) and +0.00016 ±0.00027
(both, +509); PD +0.00021 ±0.00024 (+680) and +0.00007 ±0.00031 (+217). The
pooled none cell sits just short of a win. Whether that is "interesting
enough" for the page is jdh8's call; the 13M-board B4 run is not queued.

**Limits.** As queued: double dummy, one opponent (BBA, card unchanged), the
two cells share deals. The `3M` continuation is still the first cut (no slam
try over `3M`, responder's `3NT` unchecked for stoppers), and the PD estimate
of the ungated `3M` is negative (-29 / -31), within noise.

**Round 19, queued 2026-12-18** (whether the club-led configuration jdh8 chose
on 2026-12-18 beats the page: constructive 7-10 `1♣ - 3♣`, `1♣ - 2♠!` as the
invitation with five or more clubs on an unbalanced hand, and the diamond-led
invitations through the negative `1♦!`).

- **Why.** Rounds 15, 17 and 18 left the both-minors treatment (`BothMinors`)
  unproven: positive against the page in every round, never a plain win in both
  cells. Its one component that measured negative was the six-club invitation
  routed through `1♦!` (round 17: -108 / -141 plain IMPs on 159 / 165 deals); in
  round 15 the same invitation through `2♠!` was flat (+17 / -14, under the old
  23-HCP accept). jdh8 (2026-12-18) therefore takes the club hands out of `1♦!`,
  so calls promising a club fit can be bid harder, and splits the minor
  two-suiters at five clubs: four clubs promise no fit (six cards opposite
  opener's doubleton). Design record: `research/1c-3c-swedish-club.md` in the
  book repo, section "Clubs out of 1♦: the configuration to test (2026-12-18)".
- **Arms.** New variant `ClubInvite::ClubLed` in
  `src/bidding/strawberry/one_club.rs`; `CLUB_INVITE` stays `Direct` on main, so
  `strawberry()` bids as before. All calls below are for an unpassed responder
  with no four-card major. Under `ClubLed`: `1♣ - 3♣` is constructive from
  `CONSTRUCTIVE` (7) to 10 on six clubs, every hand that is not the invitation
  (unchanged from `BothMinors`). `1♣ - 2♠!` is 9-11 points with either six or
  more clubs and the round-15 invitation (11 points, or two of the top three
  club honours), or exactly five clubs with a singleton or void in another suit;
  a 2=2=4=5 hand stays in the notrump ladder. Opener over `2♠!` bids slam (`6♣`
  on 22+ HCP and a doubleton), forcing `3♥`/`3♠` on five cards, and `3NT` on
  `ACCEPT` (24) HCP counting the invitation at 9, or 23 with three clubs; this
  is the same `over_minor_invite` rule the page's `3♣` gets, so the six-card
  invitation is answered identically in `base` and in the arm. Declining, opener
  bids `3♣` on three or more clubs and a natural `2NT` on fewer; over `2NT`
  responder bids `3♣` on six clubs, `3♦` on five diamonds, else passes. Through
  `1♦!`, the six-diamond invitation jumps to `3♦` over `1M`
  (`1♣ - 1♦! - 1M - 3♦`, as under `BothMinors`), and five or more diamonds with
  exactly four clubs, 9-11, jumps to `3♣!` over `1M` (`1♣ - 1♦! - 1M - 3♣!`):
  opener bids `6NT` on 22+, forcing `3M` on five cards and 15 HCP, `3NT` on 15
  HCP, else passes with clubs at least two longer than diamonds, else bids `3♦`.
  Over opener's `2♣` rebid, `2♦` widens to 7-11 as under `BothMinors`; the
  two-suiter uses the existing raises. Three arms, each a snapshot of the queue
  checkout with only `CLUB_INVITE` changed, pinned as
  `refs/ab/strawberry-club-led-NAME`: `base` is the checkout, the page
  (`Direct`: `3♣` 9-11 invitational, `2♠!` six diamonds); `clubled` is
  `ClubLed`; `minors` is `BothMinors`, which with `ANY_MAJOR_FORCES = true` on
  main is round 18's `any` arm. Runner `scripts/ab-strawberry-outlets.sh`, pueue
  label `strawberry-club-led`, results `ab-results/strawberry-club-led`:
  `--our-floor strawberry` vs BBA, cells none and both, 1,638,400 boards per
  cell, one fresh seed, `DIFF_JSONL=1`, `STEPS="clubled:minors"`. Unit test
  `the_club_led_invitation` pins who bids `2♠!`, both ways of declining,
  responder's correction over `2NT`, both jumps through the negative, and
  opener's placement over `3♣!`.
- **Reading rule.** Proposed by the agent at queue time and confirmed by jdh8
  the same day (2026-12-18), before the read: pre-registered. (1) The page,
  book-lab B4 unchanged: a book change
  is proposed only on a plain double-dummy win in both cells of
  `clubled vs base`; PD is recorded, not a veto against BBA. A wash leaves the
  page unchanged and the configuration "unproven". (2) `clubled vs minors` is
  reported as an estimate of the three differences together (club invitation in
  `2♠!` instead of `1♦!`; `2♠!` club-led instead of every 5-4; the diamond-led
  two-suiter through `1♦!`); it is not a verdict. (3) `minors vs base` is a
  third replication of the both-minors treatment in its ungated form; report it
  pooled with round 18's `any vs base` (+348 / +265 plain IMPs), the same two
  behaviours on different deals. (4) Class split, descriptive only, on
  responder's first call and where needed the second: mean plain IMPs per
  divergent deal with a 95% interval for (a) the six-club invitation, `2♠!` in
  the arm and `3♣` in `base`; (b) constructive `3♣` hands, which in `base` bid
  `1♦!` (7-8) or the invitational `3♣` (9-10 on a poor suit); (c) five-club
  hands bidding `2♠!`; (d) the six-diamond invitation, `1♦!` then `3♦` in the
  arm and `2♠!` in `base`; (e) the diamond-led two-suiter jumping to `3♣!`. No
  class verdict moves the page by itself.
- **Power.** Rounds 17 and 18 put the both-minors effect near +0.0002 IMPs/board
  with one-round half-widths of about ±0.0003 (none) and ±0.0004 (both). If this
  configuration is worth +0.0002 to +0.0003, one round wins in both cells well
  under half the time. A decisive B4 read at +0.0002 needs roughly 13 million
  boards per cell (round 18's estimate) and is jdh8's call; this round is the
  standard size and can be pooled with a later replication on a fresh seed.
- **Read first.** Check `bucket.node.clubled.VUL.txt` at responder's first call
  before any headline. In class (a) opener's answers are the same rule in both
  arms, so those deals should differ only in the decline (`3♣` declared by
  opener after `2♠! - 3♣`, by responder after `2NT - 3♣` or in `base`) and in
  what BBA bids over `2♠!` instead of `3♣`; a contract difference anywhere else
  in that class is a bug to trace. Trace the worst boards before calling a loss.
- **Limits.** Partly an obstruction question (book-lab section 4): double dummy
  counts the constructive jump's overbid in full and its obstruction only
  through BBA's calls, so a DD loss is not a veto and a DD win is understated.
  No game-interest ask over `2♠!` is authored (`3♦!` is free for one); opener
  decides game without knowing whether responder holds five or six clubs.
  Opener's `6♣` over `2♠!` needs only a doubleton, although responder may hold
  five clubs. Over the `2NT` decline a 5♣-4♦ responder always passes; the `3♦`
  alternative is not priced. The five-club hands use the plain 9-11 point band,
  with no good-suit test. Their `(3M)` over `2♠!` and their overcalls over
  `1♣ - 1♦!` are the floor's in every arm; their double of `2♠!` leaves the
  system on. BBA's card is unchanged and its reading of our `2♠!` is unchecked.
  The two cells share deals. One opponent, BBA.
- **KR1 guard.** The code is confined to `src/bidding/strawberry/` with
  `CLUB_INVITE` unchanged, so it owes only the smoke identity. Queued as pueue
  `smoke-club-led` via `scripts/smoke-identity.sh 3b7459de` (control: main
  before round 19), 400,000 boards per arm. Read 2026-12-18 (pueue 15, queue snapshot `fbc3ec58`,
  the tree of `c5dba350`, seed 1): IDENTICAL on `american()` and on
  `american_instinct()`, so round 19's code owes KR1 nothing more.

**Round 19, read 2026-12-18: `clubled` wins plain IMPs against the page at both
vulnerable (+0.00037 ± 0.00032) and is non-inferior at none (+0.00024 ±
0.00026), so B4 is not met, the page is unchanged, and the configuration is
unproven.**

**Run:** pueue 14, label `strawberry-club-led`, runner
`scripts/ab-strawberry-outlets.sh`, queue snapshot `87357997`, arms `clubled`
(`ClubInvite::ClubLed`, `bc9a75ed`) and `minors` (`BothMinors`, ungated, round
18's `any` arm, `571be301`) against `base` (the page),
`SEED_BASE=1797560096261334325`, `--our-floor strawberry` vs BBA 2/1, 1,638,400
boards per cell (none and both), delta 0.002 IMPs/board. The reading rule was
pre-registered (confirmed by jdh8 2026-12-18 before the read) and is unchanged.
Limits are unchanged from the queue note: DD prices the constructive jump's
obstruction only through BBA's calls, the two cells share deals, BBA is the
only opponent, BBA's reading of our `2♠!` is unchecked, and no `3♦!` game ask
is authored.

| Pair | Vul | Div | Plain | PD | Total |
| --- | --- | ---: | --- | --- | --- |
| `clubled` vs `base` | none | 1,991 | +0.00024 ± 0.00026 (NI) | +0.00018 ± 0.00030 (NI) | +390 / +294 |
| `clubled` vs `base` | both | 2,057 | +0.00037 ± 0.00032 (win) | +0.00031 ± 0.00038 (NI) | +610 / +506 |
| `clubled` vs `minors` | none | 1,180 | -0.00001 ± 0.00020 (NI) | +0.00004 ± 0.00024 (NI) | -13 / +61 |
| `clubled` vs `minors` | both | 1,217 | +0.00011 ± 0.00026 (NI) | +0.00015 ± 0.00030 (NI) | +180 / +239 |
| `minors` vs `base` | none | 2,791 | +0.00027 ± 0.00030 (NI) | +0.00016 ± 0.00035 (NI) | +436 / +258 |
| `minors` vs `base` | both | 2,869 | +0.00029 ± 0.00038 (NI) | +0.00019 ± 0.00044 (NI) | +467 / +315 |

**Read first: passes.** In class (a) (the six-club invitation, `2♠!` in
`clubled` vs `3♣` in `base`; 340 and 209 call-divergent boards at none in the
two seats, of which only 37 change contract in each cell), every uncontested
contract is the same in both arms except for who declares: `4♠` is declared by
responder after `2♠!` and by opener after `3♣` (21 deals at none, 24 at both),
and the `3♣` decline is opener's after `2♠! - 3♣`. The other contract changes
are all contested: BBA cannot overcall `3♠` over `2♠!` the way it does over
`3♣`, and bids `3♥`/`3♦` or doubles instead; our calls there are the floor's,
as the limits said. One deal is worth naming: after `1♣ - 2♠! (3♥)`, opener's
natural `4♠` on five spades was passed by responder holding a singleton (-6 /
-8 plain IMPs, one deal).

**Rule 1, the page (B4).** `clubled` wins plain at both vulnerable only; at
none it is positive (+0.00024 ± 0.00026) but its interval includes zero.
Because B4 requires a plain win in both vulnerability cells, the page is
unchanged and the configuration is unproven, not refuted. This is the best
single-round result of the series and the first arm to win a cell.

**Rule 2, against the both-minors treatment.** Estimate, not a verdict:
`clubled` vs `minors` is flat at none (-0.00001 ± 0.00020) and +0.00011 ±
0.00026 at both. The two treatments are not separated.

**Rule 3, the replication.** `minors` vs `base` replicates a third time. Pooled
with round 18's `any` vs `base` (+348 / +265 plain IMPs; different deals, 0
shared divergent deals) at 3,276,800 boards per cell: plain +0.00024 ± 0.00021
at none (the interval excludes zero) and +0.00022 ± 0.00026 at both (it does
not); PD +0.00016 ± 0.00024 at none and +0.00010 ± 0.00031 at both. This
pooling was pre-registered as a report, not as a verdict.

**Rule 4, the class split.** Descriptive split of `clubled` vs `base`
(contract-divergent deals, total plain / PD IMPs, mean plain IMPs per deal ±
95%):

| Class | Vul | Div | Plain / PD total | Mean plain/deal |
| --- | --- | ---: | --- | --- |
| (a) Six-club invitation (`2♠!` vs `3♣`) | none | 37 | +32 / -8 | +0.86 ± 1.56 |
| (a) Six-club invitation (`2♠!` vs `3♣`) | both | 37 | +27 / +9 | +0.73 ± 1.34 |
| (b1) Constructive `3♣` where `base` bids `1♦!` (7-8) | none | 365 | +179 / -50 | +0.49 ± 0.56 |
| (b1) Constructive `3♣` where `base` bids `1♦!` (7-8) | both | 368 | +131 / -148 | +0.36 ± 0.70 |
| (b2) `3♣` in both; opener passes constructive vs `3NT` over invite (9-10, poor suit) | none | 38 | +62 / +147 | +1.63 ± 1.73 |
| (b2) `3♣` in both; opener passes constructive vs `3NT` over invite (9-10, poor suit) | both | 41 | +76 / +175 | +1.85 ± 2.34 |
| (c) Five clubs and a short suit (`2♠!` vs `1♦!`) | none | 424 | +96 / -86 | +0.23 ± 0.48 |
| (c) Five clubs and a short suit (`2♠!` vs `1♦!`) | both | 445 | +160 / -74 | +0.36 ± 0.60 |
| (d) Six-diamond invitation (`1♦!` then `3♦` vs `2♠!`) | none | 998 | -43 / +194 | -0.04 ± 0.28 |
| (d) Six-diamond invitation (`1♦!` then `3♦` vs `2♠!`) | both | 1,021 | +113 / +394 | +0.11 ± 0.32 |
| (e) Diamond-led two-suiter jumping to `3♣!` (`base` rebids `2♦`) | none | 113 | +58 / +71 | +0.51 ± 0.82 |
| (e) Diamond-led two-suiter jumping to `3♣!` (`base` rebids `2♦`) | both | 130 | +76 / +112 | +0.58 ± 0.96 |
| Rest | none | 16 | +6 / +26 | |
| Rest | both | 15 | +27 / +38 | |

No class is separated from zero on plain; every class but (d) at none is
positive. The largest class, (d), half the divergent deals, is flat on plain
and positive on PD. The plain gain is spread over the club classes (b1), (c),
and (b2), with (b1) and (c) giving some back on PD (three-level contracts on
7-8 points or on a 5-card suit are fragile against perfect defence, as round 15
hinted). The club invitation moved to `2♠!`, the component that measured
negative when routed through `1♦!` in round 17, is now mildly positive on few
deals.

**What is owed.** The book note in `research/1c-3c-swedish-club.md` is written
with this read. The page is told "no change" and `CLUB_INVITE` stays `Direct`.
The queue note put a decisive B4 read at +0.0002 near 13 million boards per
cell, and this round's estimate is +0.0002 to +0.0004; a fresh-seed replication
of `clubled` vs `base`, pooled with this round, is the cheap next step and is
jdh8's call. The smoke identity is read separately.

**Round 19b, queued 2026-12-18** (does round 19's `clubled vs base` replicate
on a fresh seed and clear book-lab B4 when pooled with round 19?)

- **Why.** Requested by jdh8 on 2026-12-18 after round 19's read (plain
  +0.00024 +-0.00026 at none, +0.00037 +-0.00032 at both: a win at both only,
  book-lab B4 not met). Replicates round 19's `clubled vs base` on a fresh seed
  to pool with round 19.
- **Arms.** `base` is the queue checkout (the page, `CLUB_INVITE = Direct`);
  `clubled` is a snapshot of the same checkout with only `CLUB_INVITE =
  ClubLed`, pinned as `refs/ab/strawberry-club-led-2-clubled`. No `minors` arm.
  Runner `scripts/ab-strawberry-outlets.sh`, pueue label
  `strawberry-club-led-2`, results `ab-results/strawberry-club-led-2`,
  `--our-floor strawberry` vs BBA, cells none and both, 1,638,400 boards per
  cell, one fresh seed, `DIFF_JSONL=1`. Both arms sit on main after
  `rebid.xyz_minor_slam` turned on (2026-12-18), which moves Strawberry's
  borrowed `1♦` chapter in both arms alike; round 19's arms sat before it, and
  the `1♣` lane under test does not touch that chapter.
- **Reading rule.** Agent's proposal at queue time; jdh8 may replace it before
  the read. (1) Report round 19b alone, per cell, plain and PD. (2) The page:
  pool round 19 and 19b by board (3,276,800 boards per cell; first confirm with
  `deal-overlap` that the two seeds share no deals) and read book-lab B4 on the
  pool: propose a book change only on a plain win in both cells of the pooled
  `clubled vs base`; PD is recorded, no veto against BBA; otherwise the page
  stays and the configuration stays unproven. (3) Caveat to print beside any
  pooled win: the replication was ordered after seeing round 19, so the pooled
  interval is optimistic (optional stopping); whether a pooled win suffices is
  jdh8's call. (4) Repeat and pool round 19's class split, descriptive only.
- **Power.** If the true effect is round 19's estimate (+0.0002 to +0.0004
  IMPs/board), the pooled half-widths are about +-0.00019 (none) and +-0.00023
  (both), so a pooled win in both cells is plausible but not likely at the low
  end.
- **Limits.** As round 19 (obstruction priced only through BBA's calls; the
  cells share deals; one opponent; BBA's reading of `2♠!` unchecked; no `3♦!`
  ask).
- **KR1 guard.** No code changes on main, so no smoke identity is owed; round
  19's `smoke-club-led` read IDENTICAL on both arms.

**Round 19b, read 2026-12-19: `clubled` is a wash against the page in both
cells (+0.00000 ± 0.00025 at none, +0.00002 ± 0.00031 at both) and the pool
with round 19 is non-inferior in both (+0.00012 ± 0.00018 at none, +0.00020 ±
0.00022 at both), so round 19's win at both does not replicate, B4 is not met,
the page is unchanged, and the configuration stays unproven.**

**Run:** pueue 1, label `strawberry-club-led-2`, runner
`scripts/ab-strawberry-outlets.sh`, queue snapshot `0965d3b0` (the unsigned
twin of `3eea7fdd`), arm `clubled` (`ClubInvite::ClubLed`, `939692ac`) against
`base` (the page), `SEED_BASE=1797586523890253573`, `--our-floor strawberry` vs
BBA 2/1, 1,638,400 boards per cell (none and both), delta 0.002 IMPs/board;
results in `ab-results/strawberry-club-led-2`. The reading rule was
pre-registered (agent's proposal, not replaced). Limits are unchanged from
round 19.

| Round | Vul | Div | Plain | PD | Total |
| --- | --- | ---: | --- | --- | --- |
| 19 | none | 1,991 | +0.00024 ± 0.00026 (NI) | +0.00018 ± 0.00030 (NI) | +390 / +294 |
| 19 | both | 2,057 | +0.00037 ± 0.00032 (win) | +0.00031 ± 0.00038 (NI) | +610 / +506 |
| 19b | none | 1,852 | +0.00000 ± 0.00025 (NI) | -0.00004 ± 0.00029 (NI) | +7 / -66 |
| 19b | both | 1,910 | +0.00002 ± 0.00031 (NI) | -0.00002 ± 0.00036 (NI) | +34 / -26 |
| pooled | none | 3,843 | +0.00012 ± 0.00018 (NI) | +0.00007 ± 0.00021 (NI) | +397 / +228 |
| pooled | both | 3,967 | +0.00020 ± 0.00022 (NI) | +0.00015 ± 0.00026 (NI) | +644 / +480 |

**Read first: passes.** In class (a), the six-club invitation, there are 47
contract-divergent deals at none and 48 at both. Of those, 30 at none and 31 at
both are uncontested, and every one of those is `4♠` in both arms with only the
declarer different; the other 17 at none and 17 at both are contested auctions.

**Rule 1, round 19b alone.** `clubled` vs `base` is a wash in both cells on
both scorers: plain +0.00000 ± 0.00025 (NI) and PD -0.00004 ± 0.00029 (NI) at
none (+7 / -66 across 1,852 divergent deals); plain +0.00002 ± 0.00031 (NI) and
PD -0.00002 ± 0.00036 (NI) at both (+34 / -26 across 1,910 divergent deals).
Round 19's win at both vulnerable did not replicate; 19b's estimate at both
(+0.00002) lies about 1.5 standard errors below round 19's (+0.00037).

**Rule 2, the page (B4) on the pool.** `deal-overlap` confirms the seeds share
no deals:

`0 shared (0.00% of 1638400, 0.00% of 1638400): ab-results/strawberry-club-led/base-none ∩ ab-results/strawberry-club-led-2/base-none`

Pooled by board at 3,276,800 boards per cell, plain is +0.00012 ± 0.00018 (NI)
at none (+397 / +228 across 3,843 divergent deals) and +0.00020 ± 0.00022 (NI)
at both (+644 / +480 across 3,967 divergent deals); PD is +0.00007 ± 0.00021
(NI) at none and +0.00015 ± 0.00026 (NI) at both. The pool has no plain win in
either cell (both intervals include zero), so B4 is not met, the page is
unchanged, `CLUB_INVITE` stays `Direct`, and the configuration stays unproven
(not refuted: every pooled point estimate is positive).

**Rule 3, the caveat.** Since there is no pooled win, the optional-stopping
caveat has nothing to qualify, but it still applies to reading the pool as an
estimate: the replication was ordered after seeing round 19, so round 19's half
of the pool is selected upward. Round 19b alone is the unbiased estimate, and
it is zero. The pooled effect, +0.0001 to +0.0002 IMPs/board, is the same size
the both-minors treatment showed over rounds 17-19.

**Rule 4, the class split.** Descriptive split of `clubled` vs `base` for round
19b and pooled rounds 19 + 19b (contract-divergent deals, total plain / PD
IMPs, mean plain IMPs per divergent deal ± 95%):

| Class | Vul | 19b div | 19b plain / PD | 19b mean plain/deal | Pooled div | Pooled plain / PD | Pooled mean plain/deal |
| --- | --- | ---: | --- | --- | ---: | --- | --- |
| (a) Six-club invitation (`2♠!` vs `3♣`) | none | 47 | -3 / +17 | -0.06 ± 0.84 | 84 | +29 / +9 | +0.35 ± 0.83 |
| (a) Six-club invitation (`2♠!` vs `3♣`) | both | 48 | -12 / -15 | -0.25 ± 1.19 | 85 | +15 / -6 | +0.18 ± 0.89 |
| (b1) Constructive `3♣` where `base` bids `1♦!` (7-8) | none | 309 | +66 / -186 | +0.21 ± 0.68 | 674 | +245 / -236 | +0.36 ± 0.43 |
| (b1) Constructive `3♣` where `base` bids `1♦!` (7-8) | both | 322 | -23 / -348 | -0.07 ± 0.79 | 690 | +108 / -496 | +0.16 ± 0.52 |
| (b2) `3♣` in both; opener passes constructive vs `3NT` over invite (9-10, poor suit) | none | 42 | +28 / +102 | +0.67 ± 1.79 | 80 | +90 / +249 | +1.12 ± 1.25 |
| (b2) `3♣` in both; opener passes constructive vs `3NT` over invite (9-10, poor suit) | both | 42 | +14 / +101 | +0.33 ± 2.58 | 83 | +90 / +276 | +1.08 ± 1.74 |
| (c) Five clubs and a short suit (`2♠!` vs `1♦!`) | none | 366 | +137 / -32 | +0.37 ± 0.49 | 790 | +233 / -118 | +0.29 ± 0.35 |
| (c) Five clubs and a short suit (`2♠!` vs `1♦!`) | both | 389 | +35 / -137 | +0.09 ± 0.59 | 834 | +195 / -211 | +0.23 ± 0.42 |
| (d) Six-diamond invitation (`1♦!` then `3♦` vs `2♠!`) | none | 962 | -172 / +84 | -0.18 ± 0.28 | 1,960 | -215 / +278 | -0.11 ± 0.20 |
| (d) Six-diamond invitation (`1♦!` then `3♦` vs `2♠!`) | both | 979 | +110 / +468 | +0.11 ± 0.33 | 2,000 | +223 / +862 | +0.11 ± 0.23 |
| (e) Diamond-led two-suiter jumping to `3♣!` (`base` rebids `2♦`) | none | 112 | -41 / -56 | -0.37 ± 0.72 | 225 | +17 / +15 | +0.08 ± 0.55 |
| (e) Diamond-led two-suiter jumping to `3♣!` (`base` rebids `2♦`) | both | 121 | -72 / -87 | -0.60 ± 0.81 | 251 | +4 / +25 | +0.02 ± 0.63 |
| Rest | none | 14 | -8 / +5 | | 30 | -2 / +31 | |
| Rest | both | 9 | -18 / -8 | | 24 | +9 / +30 | |

Descriptive only; no class verdict moves the page. No class is separated from
zero on plain in 19b or in the pool. What repeated across both rounds: (c) five
clubs and a short suit is positive on plain in all four round-cells and gives
some back on PD in all four; (b2) is positive on plain and more so on PD in all
four; (b1) the constructive `3♣` on 7-8 loses PD in all four round-cells
(pooled -236 / -496 PD), with plain positive in three of four. What did not
repeat: (e) the diamond-led two-suiter's jump to `3♣!` was +58 / +76 plain in
round 19 and -41 / -72 in 19b, flat pooled; (a) the six-club invitation was
mildly positive and is now flat. (d), half the divergent deals, is flat on
plain and positive on PD again at both, and negative on plain at none in both
rounds (-43, -172; pooled -0.11 ± 0.20 per deal).

Correction to round 19's record: round 19's class table printed the Rest row at
none as `+6 / +16`; the PD figure is `+26` (with `+16` the PD column sums to
`+284` against the cell total of `+294`; re-derived from the same jsonl, the
class sums now match the totals). Corrected in place with this read.

**What is owed.** The book note in `research/1c-3c-swedish-club.md` is written
with this read. The page is told "no change" and `CLUB_INVITE` stays `Direct`.
A decisive B4 read at +0.0001 to +0.0002 IMPs/board needs on the order of 13
million boards per cell (round 18's estimate); whether to spend that on a
larger replication is jdh8's call and is not proposed.

## 7. Decisions owed to jdh8

Every choice the first cut made that the book does not make for it. The
defaults are in place and each is reversible where the last column says;
functions are named, since line numbers drift. "Points" is the book's
upgraded count (`constraint::points`).

### 7.1 Taken by jdh8, 2026-11-26

| Decision | Consequence |
| --- | --- |
| Strawberry is its own system, not packages or a preset on `american` | its own factory and module tree; `Agreements` stays the house's knob vector, read by the borrowed and shared parts |
| The defensive system is not coupled to the constructive one | the house `Defensive` book, whole; `Defense/*.md` is not ported into this factory |
| The name `strawberry` (offered with a question mark) | used for the factory, the module, the seat names and the card; renaming is mechanical |

### 7.2 Structure

| # | Question | In place | Alternative | Reverse at |
| --- | --- | --- | --- | --- |
| S1 | What bids an unauthored chapter? | the house book, grafted (`1♦`, `1♥`, `1♠`) | the floor alone: purer, weaker, and the A/B would then price the floor's responses, not the authored chapters | `BORROWED` in `strawberry.rs` |
| S2 | Which floor does `strawberry()` ship on? | the v6 net, as `american()` | the instinct ladder (`strawberry_instinct()`); the A/B's third arm decides | `strawberry()` |
| S3 | Is the net told about the Polish `1♣`? | no: the house card, slot 0 off | set slot 0 (the Watermelon wide `1♣`, the nearest regime); it also moves boards they open | `strawberry()`, the `ConventionCard` |
| S4 | What card does BBA get? | the WJ header over the house rows | the 2/1 header, which says `1♣` is natural; or a hand-written `.bbsa` | `card::strawberry_card` |
| S5 | An artificial call the book leaves unanswered, or whose answers are owed | answered by a two-row closing table, to play | leave it to the floor, which passed `1♣ - 3♦!` and `1♣ - 2♠!` in the smoke | `close`, `closing_entries` |
| S6 | An artificial ask whose answers are not authored | withheld; its hands stay in the natural rows | bid it and let the floor answer | the module doc of `one_club.rs` lists them |
| S7 | Systems on over the 18–20 `1NT` rebid | a table of its own since 2026-11-29 (round 4): Stayman and the major transfers for the 0–6 hand, `3NT` from 6 with no major, `6NT` on the balanced 16+. Before it the floor, natural: of 993 boards (2026-11-28) it passed 415 on 5 or 6 HCP, bid `3NT` from 7 and never bid a major | the floor again. Or graft the house `1NT` tree verbatim: right conventions, every strength gate three points off. Or give the house structure a `shift`, as its 2NT structure has: the whole page (minors, Puppet, splinters, Texas), a refactor of two dozen packages | `strong_notrump_entries` in `one_club.rs` |
| S10 | `1♣ - 1M - 1NT` until Checkback Gladiator is authored there | the house XYZ, grafted (2026-11-28): the rebid means the same in both books | the floor, as before (−796 plain in the first run's none cell) | the second graft loop in `strawberry::book` |
| S8 | Ekren and the minors `2NT` are not authored: what do those hands do? (The Multi is, since round 12; Muiderberg since round 14.) | pass, or `3x` on seven cards | borrow the house weak twos until they exist | `strawberry::openings` |
| S9 | The measurement | 204,800 boards per arm per cell, cells none and both, vs BBA on its 2/1 card | four cells, or more boards, once a chapter is close enough for δ to matter | `scripts/ab-strawberry.sh`, `BOARDS`, `VULS` |

### 7.3 The opening table

| # | The book | In place | Alternative | Reverse at |
| --- | --- | --- | --- | --- |
| O1 | `1♥♠` "11–16 points" | upgraded points, floor 10 HCP: a shapely 10 opens, and a 16-HCP unbalanced hand counts 17 and opens `1♣` (in the smoke, ♠832 ♥AKJ963 ♦A8 ♣A3) | read 11–16 as HCP | the `1M` rules in `openings` |
| O2 | `1♦` "11–20"; balanced hands need 12, an 11 needs playing strength | 12–20 points, floor 10 HCP, so an unbalanced 11 HCP opens and a balanced 11 passes | an explicit playing-strength test | the `1♦` rule |
| O3 | 17–20 with a five-card major and diamonds: `1♦` or `1♣`? | five or more diamonds (six beside a six-card major): `1♦`; only four: `1♣` | every 17+ five-card major opens `1♣` | `long` and `canape` in `openings` |
| O4 | 18–20 balanced with five diamonds: `1♦` ("5+♦") or `1♣` then `1NT` (the notrump ladder)? | `1♦`, also on 5♦422 and 6♦322 | `1♣`, as 2=2=4=5 does | `long` |
| O5 | Late seats: `1M` 9–16; light openings are for balanced and wasted hands, shapely ones open at the two level | every five-card major from 9 HCP in third and fourth seat (a 9–10 `1♥` needs three spades), since no two-level opening exists | hold the light opening to balanced hands once the two level is authored | the late-seat rules |
| O6 | `1NT` 15–17 with a five-card major | opens `1NT` ahead of `1M` in every seat (the house prefers `1M` in late seats) | the house order | weights 200 against 165/155 |
| O7 | `3x` "PRE, 7+" | the house rule: seven cards, under 12 points, not in fourth seat | the book's own bands, unstated | the `3x` loop |

### 7.4 Over the Polish `1♣`

| # | The book | In place | Alternative | Reverse at |
| --- | --- | --- | --- | --- |
| R1 | `2♣!`/`2♦!` "FG, 5+ minor"; the passed-hand rows deny a major, these do not | 12+ points; a five-card minor is bid ahead of a four-card major | deny a four-card major, as the passed hand does | `responses` |
| R2 | both minors, game forcing | `2♣!` (diamonds) on 5-5 and on 5♦6♣ | split by length | the `ponytail:` note in `responses` |
| R3 | `1NT` 8–10, `2NT` 10–11 | a 10 bids `1NT` | a 10 bids `2NT`, or split by quality | weights in `shared` |
| R4 | invitations `2♠!`, `3♣` "9–11" | points, and no four-card major | HCP; allow a major | `responses`, `shared` |
| R5 | opener's raise: "INV, 15–17" (`1C/1M.md`) against "INV 15–16, FG 17+" (`Competition/Opener.md`) | invitation 15–16, game force 17+ | 15–17, with Odwrotka from 18 | `after_positive` |
| R6 | Odwrotka "FG, 3+" | every 17+ with three or more, four-card support included; no splinter, no solid-club `3NT` | author the splinters and send four-card support there | `after_positive` |
| R7 | two Odwrotka structures; the page recommends the strong-`2♥` relay | reverse 445566: one table closes the convention; opener places game, capped at 19 | the strong-`2♥` relay and its three follow-up tables | `odwrotka_steps`, `after_odwrotka_step` |
| R8 | `1♣ - 1♦ - 1M` "11–19", `2♦!` "21+" | `1M` runs to 20 for 4M-5♣ and 4=4=1=4 | `2♦!` from 20 | `after_negative` |
| R9 | `1♣ - 1♦ - 1NT` "18–20, 2–5♠, 2–5♥" against `1M` "17–19: 5+" | `1NT` on every hand of that shape, a five-card major included | `1M` first on five | weights 260 against 155 in `after_negative` |
| R10 | the two-suited `3♥!`, `3♠!`, `3NT!` | not authored: those hands rebid `2♦!` or `2M` | author them with their continuations | `after_negative` |
| R11 | `1♣ - 1♦ - 2♦!`: "force to game as over `2NT`, else sign off" | 0–3 HCP signs off (`2♥`, `2♠`, `2NT`); 4+ is the floor's until Muppet is authored | another game-force line | `after_strong_rebid` |
| R12 | `1♣ - 1♠ - 1NT` "2–3♥" | the weak notrump with four hearts rebids `1NT` too, so the call reads 2–4 hearts | none on the page: `2♥` is game forcing there | `after_positive` |
| R13 | `1♣ - 1NT`: `2NT` "INV, 14–15", `3NT` "S/O, 16+" | as written, with no ceiling on `3NT`, so a slam hand signs off; the `2♦!` relay is withheld | cap `3NT` and leave the rest to the floor | `after_notrump` |
| R14 | `1♣ - 2NT - 3NT` "S/O", no figure | 14+ HCP | 13+ | `after_jump_notrump` |
| R15 | swapped minors: "11–14 or 18+" cheap, 15–17 jumps | as written; responder then bids a flat game, capped at 15 points | natural continuations and slam tries | `after_swapped_minor`, `place_game` |
| R16 | Reverse Flannery: game through the `3♣!`/`3♦!` asks | game bid directly on 17+ with a fit, `3NT` on 18+ HCP without one; invitations 15–16; pass on four hearts, else `2♠` | the asks and the `2NT!` lebensohl with their answers | `after_flannery` |
| R17 | `1♣ - 1♥ - 1♠`: the `2♣!` puppet carries "to play 2x", the shaped invitations, the balanced invitation and a 15–17 slam try | four variants: a minimum (to 10) with four spades, with six hearts or an unbalanced five, or with six diamonds; and every 11–12 the direct `2♥`/`2♠` invitations do not take. 13+ still bids `3♠`, `3♥` or `2♦!` | the shaped invitations and the slam try; pass the completion on five diamonds | `after_one_spade`, `after_completion` |
| R18 | opener over the puppet: `2♦!` "P/C, 11–16", `2♥` "INV, 3=♥", and seven game-forcing answers | `2♦!` on 11–16; 17+ bids `2♠` on five spades, else `2NT`; responder then places game (`4♠` on a fit, `4♥` on six, else `3NT`) | the page's answers, each with its continuation | `after_puppet`, `place_after_puppet` |
| R19 | `1♣ - 1♥ - 1♠ - 1NT`: `2♠` "FG, 5+♠", `2NT` "BAL FG", `2♣` "NF, 11–16, 5+♣" | `2♠` as written; `3NT` on every other 17+ (for `2NT` and the minor jumps); `2♣` unbalanced only; no `2♦!` fourth suit, no `2♥` invitation | the page's table | `after_one_spade_notrump` |
| R20 | `1♣ - 1♦ - 2♦!`: "bid as if partner opened a natural 2NT", then Muppet | the house 2NT structure, one point lower (Stayman from 4 HCP, transfers, `3NT` on 4–9, the quantitative `4NT` accepted on 22+). Opener answers as a balanced hand even on 24+ unbalanced | the Muppet tree; a second lane for the unbalanced game force | `two_notrump_rows` in `package` |
| R21 | `1♣ - 1♦ - 2M` "20–23, 5+" with no table | `4M` on three trumps and 4–9 points, `3NT` on 4–9 HCP without them, pass to 3 HCP; opener passes `4M`, corrects `3NT` on six. Stronger hands are the floor's | forcing, with a second negative | `after_strong_major` |
| R22 | `1♣ - 3♦!` with no table | `3NT`; `4NT` on 18–19 (accepted on 14+); `6NT` on 20+ | suits, a five-card major | `after_balanced_force` |
| R23 | a passed hand's `3♦`: "STR INV, 10–11, 6+" | opener bids `3NT` on 14+ HCP, else passes | a fit or stopper test | `closing_entries` |
| R24 | no table over `1♣ - 3♣` or `1♣ - 2♠!` | shared answer rule (`3NT` when opener HCP + range floor reach 23, or 22 with three cards in the minor: 14/13 opposite 9–11, 16/15 opposite 7–10; `6m` on 22+ HCP with at least a doubleton; a forcing `3M` on five cards (no HCP gate since 2026-12-16, round 18), raised on three; else sign-off); round-15 club invitation: within 9–11 points and six clubs, 11 points or two of A, K, Q | other bars; a stopper check | `game_opposite`, `over_minor_invite`, `club_invitation` |

### 7.4a The contested `1♣`

| # | The book | In place | Alternative | Reverse at |
| --- | --- | --- | --- | --- |
| R24 | `2♦!`/`2♥!` over `(1♦)`, `2♥!` over `(1♥)`: "TRF, 6+" with no strength | to 10 points, the negative free bid's ceiling; 11+ transfers at the one level and bids on. Opener completes, invites on 17–19 and bids game on 20 with two trumps | any strength, responder bidding again on values | `over_overcall`, `after_weak_transfer` |
| R25 | "3=M: `1M`" against the uncontested `1♠` on four spades | with three hearts and four spades opener bids `1♠`: the completion denies four spades, and Checkback Gladiator answers as uncontested | complete first, and give responder a `1♠` over it | `after_major_transfer` |
| R26 | the completion "limited to 11–17", the table sends 17+ to Odwrotka | 11–16, not forcing | 11–17 | `after_major_transfer` |
| R27 | no table over the completion | game on 13 (`4M` on five, else `3NT`), `3M`/`2NT` on 11–12, `2M` on five, `1NT` on 8–10 with their suit stopped, else pass; opener accepts on 14 | forcing, with a relay | `after_completion` |
| R28 | the transfer preempts `2NT!`–`3♥!` and the gambling `3♠!`/`3NT!` | withheld: a game force with six goes through the one-level transfer, a weak seven-card suit through the two-level one or passes | author them with opener's completions | module doc of `competition.rs` |
| R29 | opener's cue (`2♥!` over `(1♥) X`, `2♠!` over `(1♠) X`: game force, 0–2 cards, asks for a stopper) | withheld; a game force with no fit and no natural row bids `2NT` | the cue and its answers | `after_major_transfer`, `after_negative_double` |
| R30 | `XX` "PEN, 9+", then a forcing pass and penalty doubles | `XX` on 9+ HCP with no four-card major; the transfers outrank it. Everything after it is the floor's | the two opener tables of `Opener.md` and responder's reopening | `over_double` |
| R31 | `1♠!` "TRF to 1NT, 8+" with no table | no four-card major to show; opener bids `1NT` with or without a stopper, `2♣` on unbalanced clubs, `2M` or `3NT` on 17+. Responder: `2NT` on 11–12, `3NT` on 13 | `1NT` only with a stopper; the `2♦!` ask | `after_notrump_transfer`, `ladder` |
| R32 | `1NT` "NAT, 8–10", `2NT` "NAT INV, 10–11" | balanced with their suit stopped and no unbid four-card major; a 10 bids `1NT` (as R3). Opener answers as uncontested | no stopper promise | `over_overcall` |
| R33 | the 10+ transfers `2♣!`, `2♦!`, `2♠!` with no table | opener completes, bids `3NT` on 15 with their suit stopped, raises hearts on three (`3♥` to 14, `4♥` from 15); responder then `2NT` on 11–12, `3NT` on 13 | natural rebids, a cue | `after_minor_transfer`, `after_heart_transfer` |
| R34 | the negative free bid and the preempts with no table | opener passes to 16 (17 over a preempt); `4♥` on 17 with two, `3NT` on 18 with a stopper over a minor | invitations | `overcall_entries` |
| R35 | `1♣ (1♠) X` "NEG, 7+, 4–5♥ or BAL FG" | 7+ points with four or five hearts, or 12+ HCP balanced. Opener bids as over a heart transfer, with `2♥` on three for the one-level completion; a responder without four hearts answers Odwrotka `3NT` | a narrower balanced hand | `over_overcall`, `after_negative_double` |
| R36 | `1♣ (X) 1♠!`/`1NT!` and opener's rebids | as the page; 17+ bids a five-card major or `3NT`; the `2♦!` unbalanced game force is withheld | the `2♦!` ask | `after_diamond_transfer`, `after_club_transfer` |
| R37 | fourth hand acts over a major transfer: no table | opener raises the major at the level left: game on 17 with four, a jump on 15–16, the cheapest bid on a minimum with four, or with three no higher than the two level; else passes to 16 | a support double; the uncontested table on their double | `raise_over` |
| R38 | "Treat `1♣ (2♣+)` like `1NT (2♣+)`", and that page: a `2♣` naming no major is ignored | Stayman double (10+ points with a major, or 11+ HCP), `2♦!`/`2♥!` transfers from 6 points, `2NT` 11–12 and `3NT` 13–15 with clubs stopped: the notrump figures plus three, since `1♣` starts at 12 where `1NT` starts at 15. No minor-suit structure, Smolen or Texas | the house `1NT` structure with a `shift`, as S7 | `over_two_clubs` |
| R39 | `1♣ (2♣) - -`: no table | opener reopens on 17+: a five-card major, `2NT` on 18–20 with clubs stopped, else double; the answer is the floor's | pass | `reopening` |
| R41 | `1♣ (2♦♥♠)`: "treat like `1NT (2♦♥♠)`", Rubinsohl (transfers from `2NT!` with `3♦!`/`3♥!` invitational-plus, `3♣!` or the cue Stayman, the double optional) | the house Transfer Lebensohl under `1NT (2x)`, grafted as it stands (round 6, the MVP): the `2NT` relay, the cue Stayman, the three-level transfers, its gates opposite 15–17. `(2♦)` takes the natural-diamonds leg even when their `1NT (2♦)` is a declared Multi | Rubinsohl as the page; or the house structure with a `shift` of three points (as S7), queued as round 8 (the graft dialled, `WEAK_JUMP_SHIFT`). Rubinsohl authored as round 9, two arms on the weak transfers. The best of the three takes the lane (jdh8, 2026-11-30, 2026-12-01) | `rubinsohl_entries` over the Lebensohl graft in `strawberry::book` |
| R42 | `1♣ (2♦♥♠)`, opener's rebid on the strong leg: no table | round 7: 17+ points never passes below game. Over the natural `2M`: `4M` on three, `3NT` on a stopper, `4M` on two, else `3NT`. Over the `2NT` relay (round 7; gone with the relay in round 9): `3M` on a five-card major (forcing; jdh8), `3NT` on a stopper, else the cue `3x!`; responder answers the cue `3NT` on a stopper, else `4M`/`5m` on five. Round 9 drives over each Rubinsohl transfer instead. Over the double: `4M` on five with at most two of theirs, `3NT` on a stopper with at most three, else the borrowed answer. Responder corrects `3NT` to a six-card major | sit for penalty on every strong hand; a stopper ask instead of the doubleton raise; slam tries | `weak_jump_entries` |
| R40 | `1♣ (X) - -`: no table (the page has `1♣ (X) XX -` only) | its `XX -` table for a weak responder: pass on 5+♣, `1NT` on a balanced 18+, a five-card major, then `1♦` on three, then the cheaper four-card major; the continuations are the floor's | pass with four good clubs; a redouble for rescue | `escape_over_double` |

### 7.4b The Multi `2♦`

Round 12, from `2D.md` and `Openings.md` at `53f9317`.

| # | The book | In place | Alternative | Reverse at |
| --- | --- | --- | --- | --- |
| M1 | `2♦!` "PRE, 4–10, 6+♠♥" beside `3x` "PRE, 7+" | exactly six cards in one major, 4–10 HCP, any vulnerability, below the one-level rules: a hand worth `1M` opens it (10 HCP and 11 points in the first two seats; any 9 in third, hearts with three spades) | seven-card suits too; a vulnerability or suit-quality test | the `2♦` rule in `openings` |
| M2 | fourth seat: `2♦!` "9–12, 6+♠♥" | not authored: those hands open `1M` from 9, as before round 12 | author it, with every band below it shifted | the same rule (`!nth_seat(4)`) |
| M3 | responder's table, the pass-or-correct ladder, `4♣!`/`4♦!`, `(X)` with the short-major `XX!`; no table over their overcall | the house champion structure, grafted from a house book with `opening.multi_two_diamonds` on. The figures are the house's: `2NT!` from 13 HCP, `4♣!` from 15 with two cards in each major and ranking above it, so the ask is mostly 13–14 or a strong hand short in a major. The page's `3NT` sign-off is not in it | tables of Strawberry's own | the Multi graft in `strawberry::book` |
| M4 | "trisect opener's strength", no figures | 4–6, 7–8, 9–10 HCP: the top is the narrowest third and the most frequent | 4–5, 6–8, 9–10; points for HCP | `TOP`, `MIDDLE` in `two_diamonds` |
| M5 | `3♣ - 3♦!`, `3♦ - 3♥!` "(R), INV+" with no answer | opener bids game on 7–8 and the three level on 4–6, and either is passed. Responder relays on 14–16 with two trumps, bids game on 17, and signs off on 13 or short: the house table's bars (14 facing its maximum, 17 facing its minimum). The "+" (a stronger hand through the relay) is not authored | slam tries through the relay; `3NT` without a fit | `over_minimum`, `over_relay` |
| M6 | `3♥!`/`3♠!` "FG" with no continuation | responder bids `4M` on a doubleton, else `3NT`; opener passes either | a waiting bid and slam tries; opener pulling `3NT` | `over_maximum` |
| M7 | `3NT!` "COG, [♠♥]AKQxxx" with no continuation and the suit not named | bid on the ace, king and queen sixth, ahead of every other reply. Responder passes balanced, else bids `4♥!`, pass or correct | `4♦!` to ask, or transfers so the strong hand declares | `replies`, `over_solid`, `correct` |
| M8 | they overcall the ask: no table | the replies are off, in both `2NT` tables: opener bids his major naturally at the three level on 7+ when it is still there, else passes; the rest is the floor's | the floor from the overcall; a double | `over_overcalled_ask` |
| M9 | they overcall a reply or the relay: no table | the floor's. Every reply is alerted and reads off its rule, so the floor knows the major | a table per overcall | — |
| M10 | they double the ask, a reply, the relay or `4♥!`: no table | systems on (a rebase to the quiet auction) | redoubles, a pass that asks | the rebases in `ask_entries` and the house's |
| M11 | which `2NT` table stands on `main` | the page's (`PAGE_ASK` true). The house champion's is the same tree with the constant false, the control arm of the book-lab A/B | — | `PAGE_ASK` |

### 7.5 Discrepancies met

Not resolved here; each needs your reading.

1. **The book against itself: Namyats.** `Openings.md` has `4♣!` semi-solid
   with 0–1 outside ace or king and `4♦!` solid with none; `4x.md` has
   `4♣` solid and `4♦` semi-solid. Neither is authored. Proposed default:
   follow `4x.md`, the convention's own page.
2. **The book against itself: opener's raise.** R5 above.
3. **Code against the book: the Multi.** `american/multi.rs` (champion)
   answers `2♦ - 2NT` maximum-first: `3♣`/`3♦` 8–10 and `3♥`/`3♠` 4–7, each
   naming the suit held. `2D.md` since 2026-09-13 has `3♣!`/`3♦!` minimum,
   `3♥!`/`3♠!` game forcing in the other major, `3NT!` a solid suit, and
   relays over the minimum answers. Proposed default: leave the measured
   knob alone and author the page's table in Strawberry's two-level module.
   **Done 2026-12-11 (round 12)**, at book commit `53f9317`:
   `strawberry::two_diamonds`, with the defaults of
   [§7.4b](#74b-the-multi-2). Strawberry opened no Multi before, so the
   round authors the opening too and the question splits in two
   ([§6](#6-measurement), round 12). The house knob is untouched; the
   module doc of `american/multi.rs` has recorded the divergence since
   2026-12-14.
4. **A dead row, left in.** The house 2NT table that shares the
   `1♣ - 1♦ - 2♦!` node brings its `Pass` on 0–3 HCP.  The sign-offs above
   it take every such hand, so it never bids, and a pass is never read
   there.  Proposed default: leave it; dropping it means a second variant of
   `two_notrump_responses`.
5. **House code, met by the readers, not touched.** `defense/overcall.rs`
   says seven-card preempts "remain with the floor" under a node whose
   finite pass shadows it; the systems-on graft under `(1♠) 1NT` renders
   `2♥` as a transfer to their suit.
