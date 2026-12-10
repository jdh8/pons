# pons

Tools for analyzing and simulating contract bridge hands, the higher-level
layer over [dds-bridge](https://crates.io/crates/dds-bridge). Most development
goes into the `bidding` module: a 2/1 game-forcing system (`american()`), a
deterministic instinct floor, an inference / constrained-sampling engine, and
the AI bidder that learns to replace the floor.

Search online for authoritative bidding sources, and ask me about bidding
theory. For 5-card major systems see my
[Strawberry Polish Club](https://polish.club/).

## Objective

Make `pons` the best open-source bridge engine. Key results, in order:

1. **KR1 — bridge score** (IMPs, per [docs/measurement.md](docs/measurement.md)).
   Until the ML flip it is read on two arms: `american()` is the shipped
   default and `american_instinct()` (the same books over the ladder, the
   default after the flip) is the campaign target. Which arm judges which
   change: [docs/ml-opt-out.md](docs/ml-opt-out.md) §4.
2. **KR2 — clean, legible architecture.** A system is an authored book plus
   knobs, simple enough to read and to configure (knobs × systems), with no
   learned weights.
3. **KR3 — acceptable performance.**

A KR2 or KR3 win ships only with a KR1 **non-inferiority proof** on both
arms: a seeded `smoke-default` byte-identity (`scripts/smoke-identity.sh`),
and for each arm it reports `MOVED`, an A/B on that arm non-inferior on plain
DD (every vulnerability cell's 95% lower bound above −δ, δ = 0.002 IMPs/board;
PD reported beside it). A CI that merely straddles 0 is not a proof. The
ladder arm counts because most of its contested and defensive rules never run
under the net floor: a refactor that leaves `american()` byte-identical can
still move them.

**No new ML (jdh8, 2026-12-02).** KR2's "no learned weights" is a one-way
ratchet: no net is retrained or added, even for a KR1 gain, while removing a
shipped net stays gated on KR1. The policy net floors the contested and
defensive books of `american()` until the flip, which needs the ladder arm
non-inferior to `american()` (an earlier flip is jdh8's call, as a recorded
trade-off). The trick evaluator, which the ladder arm also runs, goes after
the flip, on its own A/B. Plan, freeze list, and flip gate:
[docs/ml-opt-out.md](docs/ml-opt-out.md).

**Second objective: book lab (jdh8, 2026-12-11).** pons also prices
agreements in jdh8's system books ([polish.club](https://polish.club/)
first, its siblings after); a verdict is evidence for the book. This is a
separate objective, not a fourth key result. A book with its own factory
(`strawberry()`) is controlled against itself, never `american()`: a change
confined to its modules does not move KR1 and owes it only the smoke
identity. A question that lives in the house book (a chapter the system
shares with it, or a book authored as house knobs, as Watermelon is) is a
house knob and takes the full KR1 route. Only jdh8 edits a book's pages; an
agent records the verdict and proposes the change. Procedure, double-dummy
limits, and question ledger: [docs/book-lab.md](docs/book-lab.md).

## Read before working

Paths are under `docs/` unless they start with `src/` or `.claude/`.

| Task | Read first |
| --- | --- |
| Choosing bidding work; anything that would train, retrain or add a net | [ml-opt-out.md](docs/ml-opt-out.md): ML is frozen, the ladder arm is the target, the net is the oracle |
| Any change to `src/bidding` | [bidding-architecture.md](docs/bidding-architecture.md); its last section indexes the narrower design docs |
| Measuring or shipping a bidding change | [measurement.md](docs/measurement.md). **No bidding change ships without it.** |
| Tuning a convention's range, or fixing which call leaks | [convention-tuning.md](docs/convention-tuning.md) |
| Long data-gen runs (this box is shared) | [shared-machine-data-gen.md](docs/shared-machine-data-gen.md) |
| Training any net, or drawing a corpus | [pdd-bank-ledger.md](docs/pdd-bank-ledger.md): corpus from `/nfs2/jdh8/pons/`, test on fresh deals |
| **Opponents and campaigns** | |
| Closing the gap vs BBA | [bba-gap-campaign.md](docs/bba-gap-campaign.md); run `scripts/anchor.sh`, work the report's buckets. History in `docs/archive/bba-gap-*.md` |
| What BBA's book says about a call; where its bilans floor takes over | [ai-bidder/bba-book.md](docs/ai-bidder/bba-book.md); `probe-bba-book --render <run> --prefix "1♠ (2♥)"` |
| The `bba` system (`--our-floor bba`, `BBA_BOOK=`): agreements vs judgement | [bba-system.md](docs/bba-system.md); the seam is `Rules::choose_by`, the code `examples/common/bba_book.rs` |
| Closing the gap vs BEN (the north star; BBA = exploit guard) | [ben-gap-campaign.md](docs/ben-gap-campaign.md), [ben-gen-design.md](docs/ben-gen-design.md), [ben-architecture.md](docs/ben-architecture.md) |
| `.bbsa` cards disclosing our system to BBA | [src/bidding/card.rs](src/bidding/card.rs): generated from the knob state; re-bless `cards/*.bbsa` with `cargo run --example bba-card` |
| How BBA and BEN bid defensive auctions | [defensive-auctions-reference.md](docs/defensive-auctions-reference.md) |
| **AI bidder and floor** | |
| Reading the shipped nets and the accountants (frozen 2026-12-02, no retrain: first row) | `.claude/skills/ai-bidder` + [ai-bidder/](docs/ai-bidder/) (`README.md` then `plan.md`); the README's document map routes the rest |
| Reading a rule weight or `Logits` as a probability | [ai-bidder/logit-calibration.md](docs/ai-bidder/logit-calibration.md): a book weight is precedence, not odds |
| **Readings** | |
| A call reads as nothing, or an `Or` projects to `0..=37` | [ai-bidder/sampled-projection.md](docs/ai-bidder/sampled-projection.md): read a call off the bidder, not its rules |
| A rule's constraint and its reading disagree; a "reading-only" change moved calls | [reading-drift-handoff.md](docs/reading-drift-handoff.md): a reading knob is a bidding knob under a neural floor |
| An authored call reads as less than its rule says; `ReadingScope`, `Points::project`, the walk's blankets | [authored-reading-handoff.md](docs/authored-reading-handoff.md): alert is disclosure, not the reading switch |
| **The book** | |
| Porting a book section to rows | [declarative-rows.md](docs/declarative-rows.md); grammar in `rows.rs`'s module doc |
| System variants (`basic` / `advanced`), the Watermelon knobs | [system-variants.md](docs/system-variants.md): a variant is an `Agreements` value, not a factory |
| Bridge World Standard 2017 (`Agreements::bws()`, `--ns-preset bws`); what BWS says about a call | [bws-2017.md](docs/bws-2017.md): the flips, the conformance census, the ranked holes |
| Strawberry Polish Club (`strawberry()`, `--our-floor strawberry`), a system of its own; what polish.club says about a call | [strawberry.md](docs/strawberry.md): the assembly, the chapter ledger, the borrowed chapters, the ranked holes |
| Pricing a book agreement by A/B (polish.club and sibling books); feeding a verdict back to a book | [book-lab.md](docs/book-lab.md): a system with its own factory is its own control; a DD loss on a concealing or obstructive treatment is not a veto; only jdh8 edits a book's pages |
| Our 1NT constructive | [one-notrump-constructive.md](docs/one-notrump-constructive.md) |
| Our 1NT contested (`1NT (2x)`, `1NT - resp (..)`) | [one-notrump-competitive.md](docs/one-notrump-competitive.md): their overcalls are artificial (BBA plays Woolsey Multi-Landy). Verdicts in `docs/archive/one-notrump-competitive-*.md` |
| The `1NT (2♦)` Multi lane | [one-notrump-multi.md](docs/one-notrump-multi.md); `render-book --their-2d-multi --prefix "1NT 2♦"` |
| A minor-suit transfer in any lane, or anything above its completion | [minor-transfer-slam.md](docs/minor-transfer-slam.md): an uncapped minor transfer owes a `4m` rung with an authored answer |
| A fourth-suit call in any lane | [fourth-suit.md](docs/fourth-suit.md): authored in `1♥ - 1♠` only; XYZ owns the one-level prefixes |
| Competitive book (we open, they interfere) | [competitive-book.md](docs/competitive-book.md) |
| Defensive round 1 (they open, we act) | [defensive-overcalls.md](docs/defensive-overcalls.md), then [takeout-double-layers.md](docs/takeout-double-layers.md) |
| Pass/double inversion | [pdi.md](docs/pdi.md); `grep '.penalty()'` is the live trigger inventory |
| **Valuation** (DD censuses over ~102M deals: take numbers from the docs, not from memory) | |
| Hand valuation, point counts, "how uncertain is this hand?" | [binky-points.md](docs/binky-points.md) |
| A game gate (points for 4M, 5m, 3NT; a 9th trump; 5m vs 3NT) | [major-game-threshold.md](docs/major-game-threshold.md), [minor-game-threshold.md](docs/minor-game-threshold.md), [notrump-game-threshold.md](docs/notrump-game-threshold.md) |
| A slam gate (6M, 6m, 6NT, a grand; a keycard check's worth) | [suit-slam.md](docs/suit-slam.md), [notrump-slam.md](docs/notrump-slam.md) |
| NLTC or any losing-trick count; Zar points, wasted values | [nltc.md](docs/nltc.md), [zar.md](docs/zar.md) |

Use the repo skills: `author-convention` (a convention or treatment, end to
end) and `measure-ab` (running and interpreting an A/B).

## Workflow (non-negotiable)

- Develop and commit **directly on `main`**; a shipped win stands even if later
  parts of its plan fail. A feature branch has one use: **parking a whole
  idea** that measured a non-win when a credible follow-up (a retrain,
  unauthored siblings, a redesign) could flip it. Name it `park/<slug>`, push
  it, put the numbers and the flip plan in its last commit plus one row in the
  owning campaign doc; `git branch --list 'park/*'` is the index. Rebase onto
  `main` before re-measuring (control = `main` HEAD, same `SEED_BASE`).
- Only commit or push when asked.
- After updating the codebase:
  1. `cargo fmt`
  2. `cargo test --all-features`
  3. The CI gates on the strictest local toolchain:
     `cargo +nightly clippy --all-targets --all-features -- -D warnings` and
     `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features`.
  4. **If the change touches the public API, `cd web && cargo test`.** `web/`
     is its own workspace that nothing above compiles. It consumes each
     reading knob as a setter/getter pair, so narrowing a `pub` getter that
     `src/` never reads still breaks it.
  5. Update [CHANGELOG.md](CHANGELOG.md) with the change and its user impact
     (measured IMPs where applicable).
  6. Propose a commit message: a one-sentence subject (≤ 72 characters,
     `area: what changed`), blank line, then a body with the auction, the
     knob, the numbers and the verdict.

## Iron rules

Each was paid for with a real regression or a wrong conclusion.

### Measurement ([docs/measurement.md](docs/measurement.md))

- Never ship a bidding change on analysis alone. Run the A/B, score with
  **both** plain DD and perfect-defense: **plain DD is the verdict, PD the
  guard.** A PD-only win is a doubling artifact. A plain win with a PD loss is
  NDNT-suspect: from self-play it needs a BBA plain confirmation; against BBA
  or BEN the real doubles are already in plain, so the PD loss is recorded,
  never a veto. A wash whose lower bound reaches −δ is *inconclusive*, never
  "no loss"; a default kept on one is a recorded trade-off.
- DD is blind to obstruction and concealment: a preemptive idea measuring
  negative is the harness. It sees a right-siding idea only when declarer
  actually moves (it prices the lead direction, not the concealment).
- Before declaring a measured loss dead, trace the worst divergent boards; the
  usual culprits are an unauthored continuation or an over-broad trigger.
- Measure against the real routing, and complete the convention first: both
  sides' continuations **and the interfered tails** (they double it, they
  overcall it).

### Architecture ([docs/bidding-architecture.md](docs/bidding-architecture.md))

- Every artificial call carries an `.alert(...)` and an `Inferences` reading;
  `artificial_calls_are_alerted` enforces only the alert half. An unread
  artificial call is a phantom-suit disaster in competition.
- Learned floors wrap contested/defensive books only; the constructive book is
  floored by deterministic `instinct()`.
- A book node with finite mass shadows the floor. To give the floor a
  position, delete the node; to smarten deep continuations, improve the floor.
- Every rule table needs a finite catch-all on a legal call; an all-−∞ table
  falls through to the floor.  Rows drop rules for illegal calls when they
  lower an exact table, so those never shadow the floor; under a rebase the
  filter cannot see the real auction and a rejection still reads as Pass.

### Operations

- Heavy runs go through the queue: `scripts/queue-ab.sh SLUG COMMAND...`
  freezes the checkout (dirty files included) into a worktree under `~/ab/`
  and queues the command there under `scripts/idle-run.sh`; pueue runs one
  task at a time. `pueue status` is the index of what is in flight. Arms
  **sequential**, one fresh `SEED_BASE=$(date +%s)` per experiment shared
  across its arms. Never launch a heavy run or a release build beside the
  queue, and never rebuild in a worktree whose task is running.
- The ddss `Solver` runs on the main thread only; parallelize bidding with
  rayon, never the solver.

### Conventions of the house

- Auctions are space-delimited: `1NT - 2♣ (X) XX -`. Every pass is `-`,
  only opponents' non-pass calls are parenthesized, implied passes are
  expanded (`1NT - 2♦ - 2♥`). `P*` is the row grammar's leading-pass fan;
  `P`/`(P)` only when quoting legacy or external input. Probe/render binaries
  ignore parentheses; only the row grammar (`rows.rs`) seat-checks them.
- A **shape** is suit-fixed (♠♥♦♣), a **pattern** suit-interchangeable. WBF
  form: shape `5431`, pattern `(5431)`, partial permutation `(54)(31)`.
  Informal form, the only one for a 10+ card suit: shape `5=4=3=1`, pattern
  `5-4-3-1`; never mix `-` and `=`. In either form `x` is any count.
- Never alias `ddss_sys` (`use ddss_sys as dds;` collides with `dds-bridge`).
- The distributed data-gen fleet is the **fleet** (`scripts/fleet/`).
- Rejected-but-interesting treatments stay as opt-in `set_*` knobs with the
  default byte-identical. **Finished code, owed measurement → knob; unfinished
  idea, owed work → `park/` branch.** A knob that exists only to neutralise
  another knob is scaffolding: branch it.
- Visibility: plain `pub` by default; `pub(crate)`/`pub(super)` only for a
  genuine implementation detail. Widening so `web/` can reach an item is the
  expected move.
- Tests live in their own file (`foo/tests.rs` beside `foo.rs`, `mod tests;`),
  never an inline `mod tests { … }`; move one out when met.
- In a `//!` module doc whose `pub mod` line the parent also documents, the
  blocks merge and resolve in the **parent** scope: fully qualify intra-doc
  links or the rustdoc gate fails without a file:line (grep the quoted text).
- The CI `test` matrix pins stable + 1.93 on ubuntu/macos/windows; a proptest
  can fail on one cell by RNG luck.

## Working with me

I am expert in bridge, math, and low-level programming. Divide big tasks into
small well-specified chunks for cheaper subagents; keep design and integration
in the main loop. Repetitive, well-specified edits (the same change across N
files, bulk ledger rows) go to `codex exec`, one invocation per file, every
diff reviewed; Claude subagents are for reasoning, not transcription.

Flag dead code and doc/spec/code discrepancies explicitly, with a proposed
reversible default; never silently resolve or ship them. I may need time to
decide; keep authoring the rest.

Memory discipline: durable facts (verdicts, numbers, mechanisms, rules) belong
in the checked-in docs; Claude's memory holds only transient state (in flight,
owed) plus pointers into the docs.
