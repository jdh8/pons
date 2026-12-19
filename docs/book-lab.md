# The book lab: pricing a book's agreements

**Status (2026-12-11):** objective set by jdh8 ("gradually base my bidding
methods on pons; at least run A/B experiments"). The loop below is how
Strawberry's rounds 2 to 11 were measured; nothing new is built. Four
decisions are owed ([§6](#6-decisions-owed-to-jdh8)); defaults are in place.

Until now direction was one-way: the book was the spec and pons conformed
([strawberry.md](strawberry.md)). This doc adds the reverse: pons prices a
book question, and the verdict is evidence jdh8 uses to revise the book.

## 1. The books

| Book | Source | In pons | Ledger |
| --- | --- | --- | --- |
| Strawberry Polish Club, <https://polish.club/> | `~/src/polish.club` | `strawberry()`, its own factory and modules | [strawberry.md](strawberry.md) |
| Watermelon Dutch Doubleton, <https://jdh8.github.io/watermelon-dutch/> | `~/src/watermelon-dutch` | knobs on `american()`, all default off | [system-variants.md](system-variants.md#the-watermelon-dutch-doubleton-knobs) |
| Muscat Walsh, <https://jdh8.github.io/muscat-walsh/> | `~/src/muscat-walsh` | nothing yet | none |
| Blueberry Precision Club, <https://jdh8.github.io/blueberry-precision/> | `~/src/blueberry-precision` | nothing yet | none |
| Cranberry Moscito | `~/src/cranberry-moscito` | nothing yet | none |

A book with nothing in pons cannot be priced until its system exists. Author
a new system the way Strawberry was: its own factory, with unauthored
chapters grafted from the house book so each comparison prices only what is
authored ([strawberry.md §2](strawberry.md#2-assembly)).

## 2. The loop

1. **State the question in the book's terms.** Name the page, auction, book
   treatment, alternative, and book commit. Candidates come from the book
   repo's `research/` notes, `TODO.md`, and the system doc's discrepancy list
   ([strawberry.md §7.5](strawberry.md#75-discrepancies-met)).
2. **Classify it** ([§4](#4-what-a-verdict-can-and-cannot-say)). If double
   dummy can see none of its edge, record that in the ledger and do not run
   it.
3. **Author both treatments whole.** Include both sides' continuations and
   interfered tails, as for any convention (the `author-convention` skill);
   a half-authored treatment measures its holes, not its merit.
4. **Run the A/B** ([§3](#3-the-ab)) via
   [queue-ab.sh](../scripts/queue-ab.sh).
5. **Read the verdict** on the decision table in
   [measurement.md](measurement.md#the-decision-table): plain DD is the
   verdict, PD the guard, δ = 0.002 IMPs/board. Trace the worst divergent
   boards before calling a loss.
6. **Record it twice.** Put the numbers (snapshot, seed, boards, cells,
   CIs) in the system's doc in pons. Write `research/<question>.md` in the
   book repo with the verdict in the book's terms, citing the pons commit
   and doc anchor (`research/bba-opener-after-redouble.md` in polish.club
   is the precedent for citing pons by commit), and end with the proposed
   change to the book's page, or with "no change" on a wash or a loss.
7. **jdh8 edits the book** (or declines to). An agent writes under the book
   repo's `research/` and never touches its pages (`src/`). Until the book
   changes, `main` keeps the book's treatment and a winning alternative
   stays on its branch, named in the note (B3). When the book changes,
   record the new book commit its census was read at in the system's doc,
   and update the code to follow the book again.

## 3. The A/B

- **Control arm.** A system with its own factory is its own control, never
  `american()`; both arms run that system (`--our-floor strawberry`) on one
  seed vs BBA.
- **Snapshot arms.** Strawberry takes no knob, so each arm is a binary built
  from a snapshot and passed via `BBA_GEN`:
  [ab-strawberry-lanes.sh](../scripts/ab-strawberry-lanes.sh) prices an
  authoring round against the prior commit, and
  [ab-strawberry-outlets.sh](../scripts/ab-strawberry-outlets.sh) prices
  several settings of one constant against the checkout. Where the book is
  silent (a floor, a weight), the winner becomes the constant; where the
  book speaks, step 7 applies.
- **Shared chapters.** A question in a chapter the system shares with the
  house book is a house knob. For Strawberry that is `1NT`, borrowed for
  good, the slam tools, and the defensive book, which is the house's whole:
  the book's `Defense/` pages are not ported and the defensive system is not
  coupled to the constructive one
  ([strawberry.md §7.1](strawberry.md#71-taken-by-jdh8-2026-11-26)).
  Measure treatments there as `Agreements` knobs on `american()` under the
  ordinary KR1 rules; their rows in
  [bidding-options.md](bidding-options.md) are already the evidence.
- **Placeholder chapters.** `1♦`, `1♥` and `1♠` are borrowed too, but not
  with the book's meaning (`1M - 2♣` is a natural game force in the house
  book, a relay in Strawberry's). A question there waits until the chapter
  is authored in `src/bidding/strawberry/` and leaves `BORROWED`.
- **Books authored as house knobs.** Every Watermelon question is a knob on
  `american()` and takes the same KR1 route as a shared chapter.
- **KR1 guard.** Changes confined to `src/bidding/strawberry/` owe KR1 only
  the byte identity of both house arms
  ([smoke-identity.sh](../scripts/smoke-identity.sh)).

## 4. What a verdict can and cannot say

A verdict measures the treatment as pons bids it, against BBA, scored double
dummy. Each of those three limits what the book can draw from it.

| Class of question | Can DD price it? | Win | Loss |
| --- | --- | --- | --- |
| Accuracy: better strain or level, range split, continuation table, constructive value under interference | yes | evidence for the book | evidence, after tracing worst boards |
| Right-siding | only when declarer moves: DD prices lead direction, not concealment | evidence, understated | evidence only if declarer moved |
| Concealment: nebulous opening, relay hiding the strong hand | no: measures about 0 | not expected | not a veto |
| Obstruction: preempts, weak jumps, transfer preempts | in part: the overbid cost is counted in full and what the call does to BBA's auction is in the score, but the guess it forces on lead and in the play is not | evidence, understated | not a veto; single-dummy candidate |
| Slam entry | optimistic: DD declarer never misguesses | discount it | evidence |

See [measurement.md, Known biases](measurement.md#known-biases) for details
and precedents. Three more limits lie outside double dummy:

- **Opponent is BBA, not a human field.** BBA defends a WJ card that
  misstates Strawberry's `1♦` and `1M` ranges
  ([strawberry.md §6](strawberry.md#6-measurement)).
- **Bidder is pons.** The reader and learned floor are tuned on `american()`,
  and the net was never trained on a Polish `1♣`. A treatment requiring
  judgement the floor lacks measures the floor.
- **System is half built.** A treatment whose continuation is unauthored
  measures as a loss until both sides exist.

## 5. Ledger

One row per question, newest last; per-run numbers stay in the system's doc.

| Question | Book, page | Class | State | Record |
| --- | --- | --- | --- | --- |
| Opener's replies to the Multi `2♦ - 2NT` ask: the page's minimum-first table (`3♣!`/`3♦!` minimum, `3♥!`/`3♠!` game-forcing in the other major) vs the house champion's maximum-first table | polish.club, `2D.md` | accuracy, with a right-siding part | authored 2026-12-11 at book commit `53f9317` (`strawberry::two_diamonds`; the house table is the same tree with `PAGE_ASK = false`). **Read 2026-12-12 (`strawberry-multi-ask`): a wash on plain (page minus house 0.0000 ±0.0002 none, +0.0000 ±0.0003 both), PD +0.0003 / +0.0004 for the page; right-siding not visible to double dummy. No change proposed** (`research/multi-2nt-replies.md`) | [strawberry.md §6](strawberry.md#6-measurement), round 12, and [§7.4b](strawberry.md#74b-the-multi-2) |
| Open the Multi `2♦` (4–10, six cards in a major, seats one to three) or pass those hands, as Strawberry did until round 12 | polish.club, `Openings.md`, `2D.md` | obstruction | authored 2026-12-11 with the row above. **Read 2026-12-12 (`strawberry-multi`): opening wins plain, +0.0094 ±0.0027 none and +0.0119 ±0.0034 both; PD −0.0007 ±0.0031 and −0.0055 ±0.0040, recorded, no veto. Evidence for the page, understated. No change proposed** (`research/multi-opening.md`) | [strawberry.md §6](strawberry.md#6-measurement), round 12 |
| Open 4–10 with six cards in a major as the Multi `2♦`, or as a natural weak `2♥`/`2♠` with Ogust (`2♦` unused) | polish.club, `Openings.md`, `2D.md` | accuracy and obstruction | alternative authored 2026-12-14 as snapshot `7b4c3d6b`, parked on `park/strawberry-weak-twos` (book commit `53f9317`). **Read 2026-12-14 (`strawberry-multi-ogust`): the weak two wins plain, +0.0040 ±0.0012 none and +0.0060 ±0.0015 both; PD +0.0139 ±0.0014 and +0.0176 ±0.0018. First and second seat carry it; third seat is a wash on plain. The freed calls (Muiderberg `2♥`/`2♠`) are not priced. With the opponents silent in both arms, seats one and two, it still wins plain (+0.0016 ±0.0004 and +0.0025 ±0.0005), the rule fixed before that read. B4 is met: a change is proposed, jdh8's to take; Muiderberg is the next round on his word** (`research/multi-vs-weak-twos.md`) | [strawberry.md §6](strawberry.md#6-measurement), round 13 |
| Beside the Multi `2♦`, open Muiderberg `2♥`/`2♠` (4-10, five in the major and a 4+ minor, seats one to three) or pass those hands; and does the Multi with Muiderberg beat natural weak twos with Ogust | polish.club, `Openings.md`, `2M.md` | obstruction and accuracy | authored 2026-12-14 at book commit `53f9317` (`strawberry::muiderberg`; the page is silent on bars, continuations and interference, defaults taken by jdh8); run as `strawberry-muiderberg`, arms `multi` (`cc2154cf`) and `weak2` (`5a1d74e9`); rule fixed beforehand: round 13's weak-two proposal stands if `weak2` beats the Multi-plus-Muiderberg checkout on plain in both cells, is withdrawn if it loses both, else inconclusive. **Read 2026-12-15: Muiderberg beside the Multi wins plain, +0.0271 ±0.0015 none and +0.0257 ±0.0020 both, in every seat and major; PD +0.0104 ±0.0018 and -0.0059 ±0.0023 (the vulnerable loss in seats one and two, recorded). The Multi with Muiderberg beats the weak twos on plain, +0.0201 ±0.0020 and +0.0196 ±0.0025 (PD -0.0050 ±0.0023 and -0.0225 ±0.0029): round 13's proposal is withdrawn, the book is told "no change". The six-card hands alone still favour the weak two (+0.0070 and +0.0061 plain). The card was not changed and BBA's reading of our `2M` was not checked** (`research/muiderberg-beside-multi.md`). **Probed 2026-12-15: BBA read our `2M` as `Not defined` (0-37 points, any shape) and doubled it three fifths as often as a weak two, so this read is provisional; rerun queued as `strawberry-muiderberg-told` with the card row `Polish two suiters` on (snapshot `38fbc410`), same rule**. **Read disclosed 2026-12-15 (`strawberry-muiderberg-told`): with `Polish two suiters` on, Muiderberg's worth is +0.0147 ±0.0015 (none) and +0.0114 ±0.0020 (both) plain, -0.0001 ±0.0018 and -0.0151 ±0.0023 PD, keeping 54% and 44% of round 14's plain gain, so about half of round 14's gain was BBA defending blind. `told` beats `weak2` on plain in both cells at +0.0096 ±0.0020 (none) and +0.0049 ±0.0025 (both), confirming the withdrawal of round 13's weak-two proposal and replacing the provisional read. The six-card slice gives +0.0051 ±0.0012 (none) and +0.0063 ±0.0016 (both), between round 13 and round 14 at none. Whether `Polish two suiters` becomes Strawberry's standing card is jdh8's decision.** | [strawberry.md §6](strawberry.md#6-measurement), round 14 |
| Over `1♣` with six clubs and no four-card major, play `1♣ - 3♣` as 9–11 invitational, or as 7–10 constructive with the invitation in `1♦!` or `1♣ - 2♠!` | polish.club, `1C.md`, `research/1c-3c-swedish-club.md` | accuracy and obstruction | alternatives authored 2026-12-15 at book commit `230c272`, run as `strawberry-club-invite`. **Read 2026-12-15: plain IMPs/board vs `base` (none, both; 1,638,400/cell): `prior` +0.0001 ±0.0002, +0.0002 ±0.0003; `negative` +0.0001 ±0.0002, +0.0002 ±0.0002; `twospades` +0.0001 ±0.0001, +0.0002 ±0.0002; `minors` +0.0003 ±0.0003, +0.0004 ±0.0004. Only `minors` meets B4 (plain win both cells, PD non-inferior); `negative` and `twospades` do not (plain non-inferior), with the shared 23-HCP no-stopper `3NT` accept rule overbidding (PD loss 0.0007, 0.0008 vs `prior`) and driving all plain gain in `negative` and `twospades` plus a quarter in `minors` (128 of 506, 163 of 648; rerun after tightening proposed). `BothMinors` (constructive `3♣`, `2♠!` both minors, one-minor INV via `1♦!`) is proposed and is jdh8's to take.** **Rerun 2026-12-16 over `ACCEPT = 24` (`strawberry-club-floor`, 1,638,400/cell): `minors` +0.0002 ±0.0003, +0.0002 ±0.0004; `negative` -0.0001 ±0.0002, -0.0000 ±0.0002. No arm meets B4, so the `BothMinors` proposal is withdrawn (unproven, not refuted) and the book is told "no change". The constructive floor (5, 6, 7, 8 under `BothMinors`) has no step winning plain in both cells; 7 stays.** **Round 18, 2026-12-16 (`strawberry-major-force`, 1,638,400/cell): opener's forcing `3M` over the constructive `3♣` on any five-card major is a wash (+45, +43 plain IMPs on 52, 53 boards), so the robot's gate goes by the pre-registered rule; with the `3M` fixed, floor 8 loses (-1.20 plain IMPs per first-call deal, 95% -2.20 to -0.19) and floor 6 is +0.44 (-0.58 to +1.46), so 7 stays; the ungated arm vs `base` is +0.0002 ±0.0003, +0.0002 ±0.0004, B4 not met. `minors` vs `base` pooled over rounds 17 and 18 (3,276,800/cell): +0.00020 ±0.00021, +0.00016 ±0.00027. The page is told "no change"; the proposal is unproven.** **Round 19, 2026-12-18 (`strawberry-club-led`, 1,638,400/cell): `clubled` (constructive `1♣ - 3♣` 7-10, `1♣ - 2♠!` club invitation with six clubs or five clubs and a singleton/void, diamond invitations through `1♦!`) scored plain +0.00024 ± 0.00026 at none (NI) and +0.00037 ± 0.00032 at both (win) against the page, missing B4 by winning at both only; flat against `minors` (-0.00001 ± 0.00020 at none, +0.00011 ± 0.00026 at both); `minors` pooled over rounds 18 and 19 (3,276,800/cell) is plain +0.00024 ± 0.00021 at none and +0.00022 ± 0.00026 at both. The page is told "no change"; the configuration is unproven.** **Round 19b, 2026-12-19 (`strawberry-club-led-2`, 1,638,400/cell): `clubled` vs `base` on a fresh seed is a wash in both cells (plain +0.00000 ± 0.00025 at none, +0.00002 ± 0.00031 at both), so round 19's win at both vulnerable did not replicate; pooled with round 19 (3,276,800/cell, 0 shared deals), plain is +0.00012 ± 0.00018 at none and +0.00020 ± 0.00022 at both (non-inferior in both, no win in either), so B4 is not met. The page is told "no change"; the configuration is unproven.** (`research/1c-3c-swedish-club.md`) | [strawberry.md §6](strawberry.md#6-measurement), rounds 15, 17, 18, 19 and 19b |

## 6. Decisions owed to jdh8

Each default is active and reversible.

| # | Question | Default | Alternative |
| --- | --- | --- | --- |
| B1 | Which floor judges a book question? | shipped factory (`--our-floor strawberry`, on the net), as in rounds 2 to 11; the ladder twin (`strawberry-instinct`) replaces it after the ML flip | both arms now, as KR1 is read |
| B2 | Queue priority vs KR1 (pueue runs one task at a time) | KR1 tasks run ahead of waiting book tasks | fixed share for book tasks |
| B3 | Keep an alternative to the book's treatment as a knob? (House rule keeps rejected interesting treatments as opt-in `set_*` knobs; Strawberry takes no knob) | snapshot arms: a winner waits on its branch for the book, a loser is dropped, or parked on a `park/` branch if a follow-up could flip it | add knobs to book systems so alternatives stay configurable on `main` |
| B4 | Bar for proposing a book change | plain DD `win` in every cell run, PD recorded beside it (against BBA a PD loss is not a veto); a wash leaves the book unchanged | propose on non-inferiority when the alternative is simpler |
