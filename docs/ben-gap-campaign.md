# The BEN gap campaign — closing pons↔BEN, with BBA as the exploit guard

**Status: Phase 1 complete; latest Tier-S reanchor at `3eea7fdd`
(2026-12-19): pons is −0.687 plain / −0.418 PD IMPs/board behind BEN Tier S**
(20k boards, historical seeds; BEN v0.8.8.4 + PASS-level patch; natural-walk
reading, on zoo). Paired on the same deals against `bc64fc7a`, the gap closed
**+0.0323 ±0.0191 plain / +0.0150 ±0.0212 PD** (567 plain / 556 PD boards
changed): a plain win in both cells with an inconclusive PD guard (positive
in every cell, brackets straddle zero). The 297-commit window (2026-11-29 →
12-18) mixes `american()` ships and the declared-opponents rewrite (unsplit;
no control arm). Both arms replay at 100.00%; the bucket ranking is below.
Phase 0 is complete: the EPBot-vs-BEN calibration
exit gate PASSED (plain DD −0.568 pooled from EPBot's side vs BBA's
published −0.38 DD / −0.51 SD; details in
[ben-gen-design.md](ben-gen-design.md), validation step 4). Phase 1's
same-deal Tier-F calibration and fresh-seed exact 102.4k decomposition are now
complete; the latter scores pooled **−0.276 plain / −0.330 PD** with zero replay
mismatches and selects the first shared book residual below. The
[survey](archive/open-source-bidder-survey.md) refuted "pons is the strongest
open-source bidder": BEN (GPL-3.0, code + weights in-repo) beats EPBot by
0.35–0.38 IMPs/deal DD in BBA's own cross-engine tables, and pons trails
that same EPBot by ≈1.7–1.9. Chained estimate: **pons ≈2.1 IMPs/board behind
BEN**. This campaign re-aims the north star from BBA at BEN — the measured
open-source front-runner among human-system bidders — and demotes BBA from
target to **reference**: a cheap, precise, independent yardstick whose job
is to catch us exploiting BEN's quirks instead of getting better at bridge.

The harness engineering lives in [ben-gen-design.md](ben-gen-design.md).
Ship rules stay in [measurement.md](measurement.md); the BBA anchor runbook,
ranking and headline trail stay in [bba-gap-campaign.md](bba-gap-campaign.md)
(its narrative history in [archive/bba-gap-anchor-history.md](archive/bba-gap-anchor-history.md)) —
that loop is not retired, it is re-subordinated.

## Know the enemy

The full source-verified mechanism — input encoding, net shapes, the
decision pipeline, how competition resolves, and Tier F vs Tier S — is
mapped in [ben-architecture.md](ben-architecture.md). Summary below.

BEN is instructive, not just strong. Its current nets are **trained on deals
bid by BBA 8730** (model names carry the BBA build), it vendors BBA and can
consult it during bidding (`consult_bba`, a score nudge + RKCB answers), and
on top of that distilled policy it runs threshold-gated Monte-Carlo
sampling + double-dummy rollouts before committing to a call. The student
beat the teacher by adding **search over sampled worlds** to a policy
distilled from the teacher. That is the same architecture pons is
independently building toward (constrained sampling, DD search at leaves,
`american_neural_v3` distillation) — so the gap decomposition below is also
a referendum on which of our roadmap items to accelerate.

Consequences:

- Where BBA and BEN agree, the old campaign's verdicts transfer.
- Where BEN diverges from BBA, the delta is (mostly) *search-based
  judgment*: thin games, competitive decisions, slam accuracy priced by DD
  over samples. Expect new buckets to implicate judgment (game/slam COGs,
  competitive pricing) more than convention coverage.
- BEN's system (BEN-21GF card) is GIB-flavored 2/1 GF — close kin to
  `american()`. Disclosure asymmetry is mild and symmetric: our floor reads
  BEN through `Family::NATURAL` (as it reads BBA), BEN models opponents
  through its own nets. This mirrors BBA's published protocol, where
  external engines bid their own systems.

## BEN's declared system (source-extracted)

BEN's *policy* lives entirely in Keras weights — there is no symbolic book
in its source to extract. What the source does ship is BEN's **declared**
system: `BBA/CC/BEN-21GF.bbsa`, a 258-line BBA convention card that BEN
itself consults at runtime (`consult_bba = True`: a score nudge plus RKCB /
keycard answers). We vendor it byte-identical as
[vendor/ben/BEN-21GF.bbsa](../vendor/ben/BEN-21GF.bbsa) (the `.bbsa` format
has no comment syntax, so provenance lives here: lorserker/ben v0.8.8.4,
sha256 `28e2d15f5f2761355b5d01c47b5c738e155533d212dd2953895c82da6584717a`).

The card is stock BBA 2/1 (`System type = 0`) with exactly **10 toggle
lines** changed — 7 treatments:

| Treatment | Stock BBA 2/1 | BEN-21GF |
| --- | --- | --- |
| Keycard responses | Blackwood 0314 | **Blackwood 1430** |
| Checkback after 1x‑1y‑1NT | New Minor Forcing | **Two‑Way NMF** (2♣ invitational relay, 2♦ GF) |
| Major-raise structure | Shape Bergen | **Strength Lawrence** |
| Leaping Michaels (4m over their weak two = 5‑5 strong) | off | **on** |
| 1NT‑3♥/3♠ splinter ([probed](ai-bidder/bba-1nt-splinter.md): 0–1 in the bid major, *exactly 4* in the other, rest minors, 9+ HCP, GF) | off | **on** |
| Gerber | any 4♣ per card | **NT openings only** |
| Extended Stayman continuations | on | **off** |

Provenance and its limits:

- BEN's training data is GIB-bid hands, so its *learned* book is
  GIB‑2/1‑shaped; the card above is its *declared* system. The two mostly
  agree — kin to `american()` either way.
- **⚠ Unresolved provenance discrepancy (carried forward 2026-08-16).**
  [ben-architecture.md](ben-architecture.md) identifies the bidder as trained
  on **BBA-8730** auctions from the `-8730-` model names, while this campaign
  records **GIB-bid hands**. The available vendored/inference-only material
  does not settle which statement is authoritative; retain both until the
  upstream training provenance is verified.
- **Weights-vs-card caveat**: EPBot loaded with BEN's card is BEN's
  *skeleton*, not BEN — EPBot measures ≈0.35 IMPs/bd behind BEN, and that
  edge lives in the weights (search over sampled worlds), not the card.
- **Owed — reading BEN's splinter.** We now author a `1NT - 3M` splinter of our
  own and read it off the alert, but in the *Bridge World / Polish Club* form
  (2–3 in the other major) rather than BEN's **GIB** form (exactly 4). Against
  BEN the box is therefore wrong on one axis. Deferred rather than guessed,
  because it is unmeasurable today: BBA's *engine* default for the toggle is
  off, so no anchor run ever produces a `1NT - 3M`, and there is no BEN harness
  yet. Land it with `ben-gen` — a per-opponent reading, not a change to ours.
- Rule-level query surface: `~/ben/src/bba/BBA.py` wraps EPBot with the BEN
  card loaded and exposes `interpret_bid`, `get_info_meaning`,
  `get_info_min/max_length`, `get_info_strength` — a queryable book with
  meanings, for spot-checking what BEN's declared system says a call shows.

Harness hook: `bba-gen --our-card/--their-card <file.bbsa>` loads a full
card (system id from its `System type` header; explicit `--*-conv` singles
still apply on top).

### Probing EPBot as a cheap oracle for BEN's book (2026-08-13, **provisional**)

The section above opens "there is no symbolic book in its source to extract".
That is true of the *weights*, and it made the card the only lever. There is a
third route, and it is cheap:

> **BEN is a distilled BBA-8730, so probing EPBot with BEN's card rows forced on
> is a legitimate oracle for BEN's book — validated against BEN auctions already
> on disk.**

Method, as applied to the European 1NT minor scheme
([bba-1nt-minors.md](ai-bidder/bba-1nt-minors.md)):

1. **Probe EPBot** at the node with the whole convention family pinned
   (`probe-bba-constraints --conv ... --trim 0.0`). `--conv` *replaces* the
   default set, so a partial list silently reverts the scheme. Hard min/max, not
   percentiles — a class question wants the support, not the quantiles.
2. **Validate against BEN shards** already in `ab-results/ben-anchor/`. Mining
   auctions that reach the node costs nothing; probing BEN itself at ~9 bd/s
   costs a day.
3. **Ship on fidelity**, not IMPs, and only where the artefact is an *opponent
   model*. No A/B gates such a change; a soundness argument does not outrank the
   probe.

It worked: EPBot's `1NT - 2♠ - 3♣ -` node has no `3♦`/`3♥`/`3♠` bucket at any
share over 9929 hands, and BEN independently made **0 splinters in 6
splinter-eligible hands** and **0 three-level calls other than `3NT`** in 23
hands at the node. Both lanes of the scheme now match the probe.

**Provisional until a second node confirms it.** BEN is BBA *plus search*, and
search is exactly what would make it deviate — one node agreeing is one node. The
natural second is the `1NT - 3M` splinter already flagged as owed above.

**And the first crack is already visible.** The mining also priced where our new
book still disagrees with BEN, and the residual is not noise-shaped: **four of
four** hands at exactly **8 HCP** are passed by BEN where EPBot's probe puts a
hard `3NT` minimum. The diamond node showed the same at n=4. Two independent
lanes now say **BEN's Pass/`3NT` boundary is 9, not its teacher's 8** — a genuine
distillation drift, and exactly the failure mode this method is provisional for.
Not acted on: fidelity to the probe is `european.rs`'s charter, and moving the
boundary wants a probe of *BEN* at the node, not more EPBot.

One further signal from the same mining, recorded only — under-powered, and
distillation smooths 0.4–2.3% tails: BEN passed 2 hands sitting inside the probed
`4♠`/`5♣` void-show constraints (n=2).

Also settled here, and consequential beyond this study: **EPBot's compiled-in
system-0 defaults are already European** (`1N-2S transfer to clubs = 1`,
`1N-3C transfer to diamonds = 1`, `1N-3C Puppet Stayman = 0`), confirmed by
`probe-bba-conventions --all` against the engine, not the card. Every
unconfigured BBA opponent in every A/B we have run has been playing that scheme.

Anchors from commit-of-this-change forward include the `ben-gen` opponent
declaration (`with_opponents`, `notrump_minors = EUROPEAN`, default-on and
confined to that one axis). The change is invisible to double-dummy scoring by
construction — the affected boards are uncontested, so the cash-out is the
opening lead and defence — so an anchor that *moves* materially is evidence the
confinement failed, not evidence of a gain.

### The Info-net probe (weights-side extraction)

The card is BEN's *declared* book; its Info net (auction → predicted HCP +
shape of the three hidden hands) is a queryable slice of the *learned* one —
usable as a reference for our `Inferences::read`. Pipeline (one forward pass
per row, no sampling/DD — minutes on CPU):

1. `cargo run --features serde --example probe-ben-info` — self-plays our
   default system, emits one jsonl row per (board, auction prefix): actor's
   hand, our reading of the three hidden seats, and ground truth (HCP,
   upgraded `point_count`, suit lengths).
2. `scripts/ben-info-dump.py` (run with `~/ben/.venv/bin/python`) — appends
   BEN's Info-net prediction per hidden seat. Deterministic; batched.
3. `scripts/ben-info-compare.py` — ranks (a) truth violations = the actual
   hand breaks our shown band (self-play is honest, so every one is a
   reading bug), (b) BEN outside our band, (c) vagueness = we show nothing
   where BEN commits.

Reading the reports: **truth + BEN against us** = our reading bug;
**truth with us, BEN against** = BEN misreading *our* conventions through
its GIB/BBA-shaped prior (disclosure asymmetry — exploit-guard material,
not a bug); vagueness is inflated by BEN conditioning on the actor's own
hand (residual-strength inference ours deliberately leaves to the sampler),
so trust auction-level aggregates, not single rows.

First 1000-board run (2026-07-17, NV, seed 1784259000): real reading bugs —
preemptive `1C - 3C` jump raise read as 10+ limit (3/3), cue/two-suiter
calls read as their *natural* suit (phantom-suit class: `- (2D) 4D` on a
void, `- (1C) 2C` Michaels on a club void, `- - 1H (2D) 3D` cue-raise read
as 4+ diamonds 4/4), opener's `1D - 1S - 2D` rebid shown 6+ but bid on
5 (5/8), and `1S (1N) X` read as 15+ on a 9-count. BEN-misreads-us: our
natural 2D/2C over 1NT (BEN's prior says Multi/Landy), our South-African
Texas 4D. Vagueness: **passes narrow nothing** in our reading — BEN reads a
passed hand at ~6.3 mean HCP.

#### Fix ledger

- **Phantom suits — FIXED 2026-07-17** (probe re-run, same seed: every
  phantom-length bucket drained; `--sound-reading` runs the fixed reading).
  Mechanism: our own pair's conventions decode via alert + projection (clean
  — the cue-bidder's *partner* was never flagged), but **opponents'** calls
  read through the natural walk, which had no cue concept. Two knobs in
  `inference.rs`, both **SHIPPED default-on** (length-soundness 2026-07-18
  by its dual-reference A/B; cue-reading 2026-07-18 as bid-inert reading
  soundness — see the inertness-probe entry):
  - `set_cue_reading` — a bid of a suit only the opponents have naturally
    shown is a cue, never a holding; records Michaels/Leaping Michaels over
    a minor opening (both majors 5-5) and the non-jump cue-raise (3+
    support, 10+ points, mirroring the Rubens floors).
  - `set_length_soundness` — opener's immediate 2-level rebid of the opened
    suit reads 5+ not 6+ (the floor routinely rebids a good five, 5/8 +
    3/4); an agreed-suit re-raise adds no length (`1M - 2M - 3M` game tries read
    a phantom sixth); a doubler's later jump is never a weak six-card jump
    (made on three, 2/2).
- **Table-wide alert reading — BUILT 2026-07-17** (jdh8: "Alerting in bridge
  is for opponents. We should make it available to the other 3 players on
  the table, not just the partner."). The projection pass decoded an alerted
  call only when the *reader's own* book authored it, so the opponents'
  alerted conventions (their splinter, their checkback, their Michaels) fell
  to the natural walk. `set_table_alert_reading` (**SHIPPED default-on 2026-07-18** as bid-inert
  reading soundness — see the inertness-probe entry; `--no-ns-table-alert-reading`
  is the off-switch)
  resolves each opponent call in *their* phase-routed book — the partnership
  models them as playing our own books, exact in self-play, an approximation
  vs BBA/BEN — under their at-the-time context, and decodes it when the rule
  alerts it; their natural calls keep the walk. Same-seed probe: seat-suit
  length violations **552 → 324 (−41%), 228 drained, 0 introduced**.
- **Pass reading — BUILT 2026-07-17** (jdh8: "The general reading of a pass
  is to exclude all the other calls" — negative inference; each pass carries
  −log p bits, few but never zero, on the most frequent call in bridge). In
  a well-authored table the complement is the Pass rule's own gate (the
  opening table passes on `points(..12)` *because* the bids cover 12+), so
  `set_pass_reading` (**SHIPPED default-on 2026-07-18** as bid-inert reading
  soundness — see the inertness-probe entry; `--no-ns-pass-reading` is the
  off-switch) decodes each pass off the
  union of its table's Pass gates, both bounds (`Constraint::project_band` —
  the ceilings `project` drops return here, an `hcp` ceiling widened by the
  scale's max upgrade), resolved in the trie of the pass's *own turn*
  (slice-relative `trie_for`); own side always, opponents under table-wide
  disclosure. Falls out: no-open ≤ 11 points, silent responder ≤ 10,
  their-suit direct seat ≤ 17 HCP (`defense_to_suit`'s pass gate authored as
  the strong tier's byte-identical complement), 1NT signoff ≤ 13 with no
  six-card major; trap-pass advances (trivial gates) and floor passes
  correctly read nothing. Replay sampling un-short-circuits Pass too
  (`set_rule_accept`): the sample-level authored complement (within
  `MARGIN`) rejects would-have-opened/preempted candidates — the disjunctive half the
  envelope can't hold. Same-seed probe (BEN annotations grafted from
  `probe-nv-ben.jsonl`, 9,130/9,160 rows; the on-arm auction stream is
  row-identical to `probe-nv-table.jsonl`): truth violations **97 → 97
  points / 324 → 324 lengths, 0 introduced** (compare script now checks
  ceilings — floor-only before, so a cap-only change was unfalsifiable);
  full-band hidden seats **15,101 → 7,279 (−52 %)**; acted-seat vagueness
  deviation **24,417 → 9,740 (−60 %**, vs −3 % from the three prior knobs
  combined) — the `-`, `- -`, `1x -` passer buckets all drain
  (arm: `probe-nv-pass.jsonl`). Remaining pass-family vagueness: *unacted*
  seats (deal conservation — joint, envelope-inexpressible; the layout
  sampler applies it when dealing full deals) and the deferred gates —
  `(1N) -` their-1NT direct seat, advance/balancing seats, later-round
  passes — author those tables' gates the same way once their complements
  are checked.
- **Reading-knob bid-inertness probe — MEASURED 2026-07-17** (same-seed
  bba-gen divergence vs the off arm, 6400 boards/knob at seed 1784294370
  plus 211,200 board-pairs for pass from the guard cells): `cue_reading`
  **0** divergent, `table_alert_reading` **0**, `pass_reading` **1/211,200**
  (a deep contested floor decision, 3NT ↔ 4♠), `length_soundness` **23/6400
  (0.36%)** — and the all-four composite's divergence is entirely
  length-soundness's. Consequence for the queued A/B: three of the four
  knobs are reading/instrument-side — their plain/PD IMPs verdict is a
  **wash by construction** (the guard cells for pass are the on-disk
  witness, `ab-results/reading-knobs/2026-07-17/`), so their ship gate is
  probe soundness (0 new violations, vagueness −60%) plus the surfaces that
  consume readings: sd-lead pricing, search-mode sampling, disclosure.
  Only **length-soundness** has a priceable bidding delta — its
  dual-reference A/B (off arm shared, `scripts/ab-reading-knobs.sh length`)
  is the one that runs to a numeric verdict.
- **Length-soundness A/B MEASURED + SHIPPED default-on 2026-07-18**
  (SEED_BASE 1784294370, sha 74d783d arms; a mid-experiment lib rebuild by a
  parallel session was certified bid-inert — 0/6400 off-flag re-bid drift).
  Plain-wash + PD-win on **both** references: guard vs BBA (204.8k
  boards/cell) plain +0.0010/+0.0006 wash, PD **+0.0022 ±0.0011 /
  +0.0023 ±0.0016** clear wins; primary vs BEN Tier F (51.2k/cell) plain
  +0.0008/−0.0001 wash, PD +0.0020 ±0.0022 / +0.0015 ±0.0030 directionally
  consistent; +0.4–1.1 IMPs/fired. `--no-ns-length-soundness` is the
  off-switch. The same run banked the **first Tier-F gap** (fresh seeds):
  plain −0.879 (none) / −1.092 (both), PD −1.122 / −1.519, divergence 71% —
  vs the Tier-S anchor −1.640/−2.172 plain: **BEN's search ≈ 0.8–1.1
  IMPs/board** at this distance. Ops: Tier-F throughput measured 0.27 s/bid
  under an 8-instance fleet (≈2× the uncontended design figure — the
  per-instance bid lock makes instance count the throughput knob); fleet
  scaled to 32 instances (~1 GB RSS each, Tier-F arenas grow ~30 KB/board)
  after the run's port discovery completed.
- **Still open, by ranked margin**: (1) preemptive minor jump raises
  (`1C - 3C`, `- - (1D) - (3D)`) read as 10+ limit while the floor bids
  them on 3–6 — decide the raise's meaning, then align floor and reader;
  (2) the XYZ complex after `1m - 1M - 1S/1NT` **over-claims in the projection
  itself** (12 violation rows survive table-wide decode — same-pair and
  defender views now share the one buggy projection; fixing it fixes both) —
  audit the XYZ rules' alerts/projection; (3) `1S (1N) X` shows 15+ on the
  wrong seat (1/1, attribution suspect); (4) ~~passes narrow nothing~~ —
  **BUILT**, see the pass-reading entry above; what remains of the pass
  family is the deferred gates (their-1NT direct seat, advances,
  later-round) and the unacted-seat conservation class, which is a sampler
  property, not a reading bug.

### The bitmap-ablation probe (does honor *location* matter?)

The Info-net probe reads the *auction*; this one reads the *hand feature*. BEN's
bidder input (`model_version 3`, `n_cards_bidding 24`, 193 floats/timestep) feeds
total HCP and all four suit lengths as **explicit named scalars** — and they are
exact linear read-outs of the 24-cell hand bitmap (`get_hcp` = 4/3/2/1 dot
product, `get_shape` = per-suit sum), fed only "so the net won't build neurons
for this." So the answer to *"can BEN's hand parameters distill to strength +
each suit's length?"* is **yes, by construction** — the only residual the bitmap
carries beyond `(HCP, shape)` is **which suit each honor sits in** (honor
location; spot cards ≤9 collapse into one counter, so `KJ986 ≡ KJ432` and that
blindness is un-probeable). `scripts/ben-bitmap-ablation.py` (run with
`~/ben/.venv/bin/python`, `--selftest` for the no-TF packer/KL check) holds the
auction fixed, swaps the true hand for canonical hands of **identical HCP and
identical four lengths** with honors repacked into the long suits vs the short
suits, and measures how far the raw policy softmax moves — `pred_fun_seq`, no
`/bid` search (Tier-S DD override is a separate question). Positive control: a
random legal hand of different HCP/shape (the hand-sensitivity normalizer).

Run 2026-07-17 (`bidder BEN-21GF-8730`, NV corpus reused from the Info-net probe,
8,995/9,152 rows scored, 157 extreme-shape pack skips logged;
`ab-results/ben-info-probe/2026-07-17/bitmap-ablation.json`, seed 1784309099):
**honor location is mostly irrelevant, decisive in a thin bridge-meaningful
tail.** Median `KL_honor / KL_rand` = **0.4%** (of everything BEN reads from the
hand at a juncture, honor placement beyond HCP+shape is 0.4% at the median);
sensitivity control healthy (`KL_rand` median 1.08, p95 16.4 — the net reads the
hand hard). Material-flip rate (argmax changes *and* `KL_honor > 0.1` nats,
i.e. not a near-tie tie-break) = **3.4%**, concentrated exactly where a bridge
player expects: **opening decisions** (auction-length 1: 5.7%; strain not-yet-set:
7.9%) and **light hands** (8–11 HCP: 4.6%), near-zero for strong/constructive
hands (16+ HCP: 2%, 20+: 0%). The top tail is two clean patterns:
- **Preempt suit quality** — 5–6 HCP, `2♥`/`2♠` weak-two/preempt: honors packed
  *into* the 6-card suit keep the preempt (`KL≈0`), the same HCP scattered *out*
  of it → **PASS** (`KL 3.6–4.9`). BEN preempts only with a good suit.
- **Slam-zone control placement** — 8-to-14-call NT auctions where honor
  relocation flips `5♣ ↔ 5♥ ↔ 5♦` (`KL 4–5`): which suit to cue / where to place it.

Consequence for the floor: our authoring vocabulary (`points`,
`support_points`, `fit_sum`, `hcp`, length constraints) **is** `(HCP, shape)` and
so is a near-sufficient statistic of the *hand* for BEN's policy — the −1.9 IMP
gap lives in **search over sampled worlds + auction-state memory**, not a missing
hand feature. The one structural blind spot worth a feature is **suit quality /
honor concentration**, and only for **preempt discipline and slam cue placement**
— not a global floor term. (Ties into the `length_soundness` A/B: length alone,
without honor location, is what our reader currently trades in.)

## The reference pair

| Engine | Role | Cost | What it's for |
| --- | --- | --- | --- |
| **BEN v0.8.8.4** (BEN-21GF, stock "Tier S" / policy-only "Tier F") | **Target.** The campaign metric is pons-vs-BEN IMPs/board. | Slow (HTTP + NN + DD rollouts): 20k-board anchor ≈ overnight; 102.4k Tier-F A/B arm ≈ 5–6 h | Headline anchor (Tier S); per-fix primary A/B (Tier F); decompose |
| **BBA/EPBot** (vendored FFI) | **Guard + microscope.** | Fast: 409.6k-board arm in ~1–2 h | Exploit guard on every ship; big-sample forensics; the existing anchor series continues as a secondary metric |

**The ship rule — inverted 2026-07-18** (jdh8: *BEN is too slow for
development* — measured 0.27 s/bid; a 102.4k Tier-F arm-pair costs ~16 h
where the same A/B vs BBA is ~15 min end-to-end, generation ~90 s per
204.8k cell plus fired-boards-only diffs. Extends, never overrides,
[measurement.md](measurement.md)'s decision table — all iron rules stand):

1. **Per-fix gate**: fresh-seed A/B **vs BBA**, both brackets (plain DD +
   PD; sd-lead where the treatment is competitive/lead-shaped). Verdict
   from the standard decision table. This is the development loop.
2. **Per-batch validation**: a **vs-BEN Tier-F** A/B per milestone/batch of
   shipped fixes, arms **sized to the fired rate** (a 0.2%-firing knob
   needs 100k+ boards; a 1–5%-firing convention change reads fine at
   25.6k), plus the **periodic Tier-S anchor** as the truth metric. A batch
   that wins vs BBA but regresses vs BEN triggers forensics on the worst
   divergent boards before the next batch ships.
3. The existing self-play/advertised exploitation guard for sd verdicts
   stays as-is.

Rationale: the original primary/guard split guarded against tuning to
BEN's quirks — but gating per-fix on BBA makes BEN-overfitting impossible
by construction, and the per-batch BEN run catches the converse
(BBA-overfitting) at the same cadence the old chained-anchor discipline
did. BBA is rule-based and independent of BEN's training lineage in its
*decisions* (even though BEN trained on its output) — a genuine bridge
improvement wins or washes against both. Fleet ops: 32 Tier-F instances
(ports 8085+, ~1 GB RSS each, arenas grow ~30 KB/board; each instance ≈
one busy thread behind its bid lock, so instance count is the throughput
knob) make a sized Tier-F arm a ~1–4 h batch job.

**Tier-transfer caveat**: Tier F (policy-only) is weaker than Tier S (the
engine BBA measured). Per-fix verdicts read at Tier F; the periodic Tier-S
anchor is the truth. If shipped Tier-F wins stop moving the Tier-S anchor,
stop and re-examine the tier gap (Phase 1 measures it once, same seeds).

## M32 floor milestone validation — qualified and promoted 2026-09-13

The rollout-relabelled M32 floor passed its per-fix BBA gate, then completed the
BEN Tier-F milestone in all four American/Dutch × none/both cells. This is a
milestone check, not a new per-fix BEN requirement. The full training and BBA
record is [logit-calibration.md §6](ai-bidder/logit-calibration.md#6-ledger).

The fixed run used **25,600 paired boards per system/vulnerability cell**
(16 fixed servers on ports 8085–8100 × 1,600), eight sequential generation
arms, and seeds **1789283437..1789283452** shared across every cell. It ran on
dl02 from **15:29:55 to 21:31:36 Taipei** under
`pons-ab-m32-ben-20260913.service` and exited 0 with `SUCCESS`; artifacts,
source, runtime configuration, process identities and preflight are pinned in
`~/pons-data/pons-ab-results/relabel-m32-ben-20260913/manifest.json`.
Positive means candidate minus the previous shared v6 on `table_a`; plain DD
and PD score the same changed contracts. Intervals are 95% CI half-widths
(`1.96·SE`). Do not pool the cells as independent deal sets; the sample was
not extended to obtain a favorable verdict.

| system / vulnerability | changed contracts | plain DD IMPs/board | PD IMPs/board | DD / PD per changed | verdict |
| --- | ---: | ---: | ---: | ---: | --- |
| American / none | 5,222 (20.40%) | +0.0028 ±0.0311 | +0.0816 ±0.0383 | +0.014 / +0.400 | wash / win |
| American / both | 4,778 (18.66%) | +0.0249 ±0.0388 | +0.1014 ±0.0469 | +0.133 / +0.544 | wash / win |
| Dutch / none | 5,282 (20.63%) | +0.0349 ±0.0309 | +0.0983 ±0.0382 | +0.169 / +0.476 | win / win |
| Dutch / both | 4,821 (18.83%) | +0.0635 ±0.0387 | +0.1148 ±0.0472 | +0.337 / +0.610 | win / win |

All four cells pass the decision table: American is a plain-DD wash with a PD
win at each vulnerability, and Dutch wins both scorers at each vulnerability.
The American plain-DD confidence intervals straddle zero; **wash is not
equivalence** and does not establish that the policies are identical. All
paired deals and dealers, shard metadata and report hashes were checked. Every
first auction divergence was made by our NS pair, with no observed
BEN-initiated divergence.

The exact M32 `american_bba_v6.{f32,json,fixture.json}` trio is now the shared v6
artifact used by the American and Dutch siblings. Two old-model continuation
goldens were updated to M32's choices, retaining their floor-provenance checks;
they now pass. Post-promotion formatting, the full all-features test suite,
nightly Clippy with `-D warnings`, and strict rustdoc passed at **21:42:45
Taipei**. The 20k seed-1 default smoke replay exactly reproduces the qualified
M32 hash `7b854b38…`; the embedded trio matches the frozen candidate hashes.
Public Rust APIs remain unchanged. Verification logs are retained in the
run directory's `post-promotion/` subtree.

## Phases

### Phase 0 — harness (`ben-gen`) + validation

Build per [ben-gen-design.md](ben-gen-design.md). Exit criteria: the five
validation steps pass, most importantly the **EPBot-vs-BEN calibration** —
our harness reruns BBA's own published match (Table 1: EPBot −0.51 SD /
−0.38 DD vs BEN-21GF) with zero pons code in the loop. Sign + rough
magnitude agreement validates the harness *and* bounds our vendored EPBot's
vintage. Estimated effort: ~2–3 days code + 2–3 nights compute.

### Phase 1 — first BEN anchor + decompose

- **Headline**: Tier S, 20k boards (8×1,250 × {vul none, both}), fresh
  `SEED_BASE`, persisted as a new anchor series (`ab-results/ben-anchor/`),
  scored plain + PD (+ sd spot-checks). This number replaces the survey's
  chained ≈2.1 estimate. Do **not** expect it to equal the chain — different
  deal stream and protocol; sign and ballpark are the check.
- **Tier gap, once — COMPLETE 2026-08-11**: same 20k seeds at Tier F. The
  delta (Tier F is expected to be weaker, so our number is less negative)
  calibrates how to read future Tier-F A/Bs; it is not attribution. Results
  and the historical different-seed row are in the anchor trail below.
- **Decompose — COMPLETE 2026-08-11**: Tier F, 102.4k boards, through
  `bba-decompose --our-floor american` — shipped v5 cannot be replayed through the decomposer's
  `american-instinct` BBA-anchor default. `explain_call` still attributes
  authored calls exactly; learned-floor calls have provenance `floor` and no
  synthetic rule number. The raw `16×3,200×{none,both}` corpus is complete at
  `ab-results/ben-decompose/2026-08-10-42454d2/` (seed `1786405693`, BEN
  `v0.8.8.4`/`6097935`, Tier-F config SHA-256 `b48c0845…`). At clean checkpoint
  `7af286d`, both cells replayed exactly: **0/533,520** and **0/530,024**
  mismatched calls. None scored plain **−0.2639 [−0.3013, −0.2266]** and PD
  **−0.3151 [−0.3602, −0.2699]**; both scored plain **−0.2882
  [−0.3363, −0.2402]** and PD **−0.3442 [−0.4017, −0.2867]**. Equal-weight
  pooled = **−0.276 plain / −0.330 PD**; contract divergence = 64%/63%.
  The complete report has 64,756 divergent-board rows and 35,180 cached DD
  tables. Leading authored buckets:

  | bucket | boards | plain | plain/div ±95% CI | PD | PD/div ±95% CI |
  | --- | ---: | ---: | ---: | ---: | ---: |
  | Constructive / book / round-2 | 9,026 | −6,956 | −0.77 ±0.14 | −6,809 | −0.75 ±0.15 |
  | Defensive / book / round-1 | 12,508 | −5,479 | −0.44 ±0.11 | −8,748 | −0.70 ±0.13 |
  | Constructive / book / round-1 | 5,937 | −3,238 | −0.55 ±0.18 | −3,120 | −0.53 ±0.20 |
  | Competitive / book / round-1 | 3,058 | −2,553 | −0.83 ±0.20 | −4,228 | −1.38 ±0.25 |
  | Constructive / book / opening | 12,495 | −1,961 | −0.16 ±0.11 | +902 | +0.07 ±0.13 |

  Raw report/JSONL/cache remain ignored in the corpus directory. Buckets where
  BEN outbids us but BBA does not are the search-judgment frontier; shared
  buckets are book/floor work with a second price tag.

#### First shared residual — direct weak jump overcall

The raw leader, `Constructive/book/round-2`, is not actionable: the BBA ledger
already worked its opener-extras ladder, major jump rebid, balanced 1NT rebid,
and second-suit agreement, then marked the bucket mined to residuals. The next
eligible bucket is `Defensive/book/round-1`: BEN **−0.44 ±0.11 plain / −0.70
±0.13 PD** per divergent board and exact BBA **−1.61 ±0.06 / −1.94 ±0.07**,
with both plain CIs below zero and PD agreeing.

Aggregation by our call, winning rule, vulnerability, and loss direction plus
the 50 worst plain boards and 50 largest PD-over-plain penalties isolates one
unworked initial-action slice: pons `1♥`/`1♠` while the reference chooses the
single jump `2♥`/`2♠`. BEN has 1,348 such boards at **−1.102 ±0.345 plain /
−0.976 ±0.416 PD**; BBA has 4,895 at **−2.454 ±0.194 / −2.785 ±0.228**. The
sign and CI gates also hold separately at both vulnerabilities. Exactly
six-card majors account for 1,343/1,348 BEN and 4,822/4,895 BBA boards, and
every hand is 6–11 HCP. The first divergence is the defensive action; the tails
do not share a missing continuation or downstream floor leak.

The previously queued `set_two_level_minor_overcall_tight` is therefore not
the candidate: pons's combined `2♣`/`2♦` slice is **+369 plain / −3,645 PD**
against BEN, failing the required plain sign. The new minimal treatment is
`direct_weak_jump_overcall`: exactly six cards, 8+ points, ≤11 HCP
routes from `1M` to the natural weak `2M`; five-card, 12+ HCP, and seven-card
paths stay byte-identical. Its exact disclosed box feeds the existing natural
preempt continuation. The fresh 204.8k/arm/vulnerability BBA gate passed at
seed `1786431801`: plain DD **+0.0002 ±0.0028 / +0.0031 ±0.0035**, PD
**+0.0026 ±0.0032 / +0.0051 ±0.0040**, and SD-PD **+0.0032 ±0.0033 /
+0.0057 ±0.0040** for none/both. Because it fired 1.16%/1.11%, the same seed
advanced to the fixed 16-server, 16×800×{none,both} Tier-F gate (25,600 boards
per arm total). All 64 shards validated with exact four-way deal streams,
correct labels/seeds/config notes, and zero runner failures. It fired 145/143
boards none/both: plain **+0.0098 ±0.0099 / +0.0013 ±0.0128**, PD
**+0.0101 ±0.0120 / −0.0020 ±0.0154**, plain SD **+0.0073 ±0.0104 /
−0.0041 ±0.0129**, and SD-PD **+0.0058 ±0.0120 / −0.0087 ±0.0147**.
Every BEN cell is a wash, pooled point estimates are +0.0055 plain / +0.0040
PD, and SD-PD does not refute it. The BBA-pass + BEN-wash rule therefore ships
the treatment default-on; `false` / `--no-ns-direct-weak-jump-overcall`
restore the historical simple `1M` overcall. No Tier-S run is added.
The required post-ship BBA anchor at `782f09e` is exact on both 204.8k cells:
pooled **−1.059 plain / −1.200 PD**, +0.010/+0.006 over the pre-fix anchor;
the targeted defensive round-1 book bucket improves by +10,282 plain /
+11,418 PD IMPs. The retained Tier-S anchor remains untouched.

### Phase 2 — the loop

**Entry point (2026-09-16): `Defensive / book / round-1`.**  The BEN top-8 is
almost the same bucket set as the BBA shipping arm's, in almost the same
order, and BEN's whole gap is ~2× BBA's (−1.031 vs −0.537), so absolute totals
alone do not discriminate.  Per divergent board, against the BBA shipping arm:

| bucket | BEN plain / PD | BBA ship plain / PD | ratio |
| --- | --- | --- | --- |
| Constructive / book / opening | −1.41 / −0.85 | −0.73 / −0.26 | 1.9× / 3.3× |
| **Defensive / book / round-1** | **−1.46 / −1.35** | **−0.59 / −0.67** | **2.5× / 2.0×** |
| Constructive / book / round-2 | −1.58 / −1.75 | −1.03 / −1.22 | 1.5× / 1.4× |
| Defensive / floor / round-1 | −2.03 / −1.20 | −0.74 / −0.34 | 2.7× / 3.5× |

Trace `Defensive / book / round-1` first: it is #2 by absolute total on **both**
scorers, the only top bucket that leads on both, and it is 2.0–2.5× worse per
board than the same bucket against BBA — above the uniform ~2× BEN strength
gap on plain DD, and with no PD softening.  Constructive/opening is larger on
plain DD but its PD ratio (3.3×) sits on a small PD base (−0.26/div vs BBA), and
BBA-side mining there has already refuted the light-open and weak-two levers.
`Defensive / floor / round-1` has the worst ratio but only 759 boards; it is the
floor-side follow-on, and the lane docs for the book side
([defensive-overcalls.md](defensive-overcalls.md) →
[takeout-double-layers.md](takeout-double-layers.md)) already exist.

**First trace landed 2026-09-25.**  The bucket decomposes by triggering
rule into two dual families: *we act where BEN passes* (two-level suit
overcalls −305 plain / −1,144 PD over 572 divergences, the vulnerable
5-card slice worst, **BBA agreeing with BEN's pass on all 572**; the 1♠
overcall and the 1NT-overcall-vs-double slices next), and *we pass where
BEN acts* (mostly plain-only with PD softening — doubling artifacts plus
the known preempt blindness).  The fix is vocabulary item 1 as predicted:
the O4 wall re-priced.  Full trace numbers, the refutation re-read, and
the built arm (`defense.two_level_minor_overcall_vul_tight`) in
[defensive-overcalls.md](defensive-overcalls.md) §O4-vul.  Measured
2026-09-25 (both runs, `SEED_BASE=1790348603`): vs BEN shippable by the
decision table (vul-both DD-PD **+0.0277 ±0.0169**, plain +0.0080 ±0.0130
wash, SD-PD +0.0117 ±0.0172; non-vul 0 fired), BBA guard PD-win/SD-PD-wash
but plain-DD −0.0046 ±0.0038.  **NOT shipped (jdh8, 2026-09-25): in the
current meta a direct double of a two-level overcall is takeout by
default, so BBA's no-direct-penalty behavior is field-representative and
its plain-DD loss is real; BEN's direct penalty doubles overprice the
lane.**  Knob stays opt-in; cells and the full reasoning in §O4-vul.  The
guard thus caught its first inverse exploit — a fix that only beats BEN's
non-standard doubling style — and the lesson generalizes: doubling-sensitive
vs-BEN PD wins need the meta check.

**Second trace (2026-09-27): `Constructive / book / round-2`.**  Split by
prefix, the bucket is diffuse: the worst cell is ≈ 0.006 IMPs/board. About
half of it is opener's rebid after a one-level response. Classified by rebid
type rather than by exact call, one cell was coherent at both references:
**we rebid our own suit where the reference bids a new lower suit** (170 bd
−17.5 PD per 1 000 vs BEN; 3 290 bd −10.7 vs BBA). It traced to two book
holes. (1) Over the forcing `1NT` a 5-3-3-2 rebid its five-card major, not
its three-card minor. This **shipped default-on**
(`forcing_nt_three_card_minor`, a win on every scorer vs BBA, CHANGELOG).
(2) `1♦ - 1M - 2♣` was never authored. It is now built with responder's
`2♦` preference and measures a wash, so it stays opt-in
(`one_diamond_two_clubs`). The anchor's apparent gain was the misread `2♦`
(read as six diamonds) buying diamond slams on DD. No Tier-F run was done:
the shipped change is a standard natural treatment that both references
play.

Same steady-state loop as the BBA campaign, re-aimed:

```text
BEN anchor report → worst bucket → trace boards → fix (book / floor / search)
→ Tier-F A/B vs BEN + BBA plain-DD guard → ship by decision table
→ re-anchor Tier S (periodic, not per-fix) → next bucket
```

Anticipated fix vocabulary, in order of prior:

1. **Book/floor fixes shared with the BBA buckets** — the mined-to-residual
   BBA table (defensive round-1 wall, constructive opening/rebids, RKCB
   accuracy) re-prices against a stronger reference; some "residuals" may be
   first-order vs BEN.
2. **DD-search-at-leaves** — BEN's edge is DD-priced judgment; our
   counterweight already exists in embryo (leaf DD search, sd-declarer
   playout, M6.4 floor slam tools). Buckets that scream "judgment, not
   convention" route here rather than to node authoring.
3. **Learned-floor round 3+** (Pillar B of the BBA campaign) — a BEN-shaped
   routing gate (does the floor candidate win *vs BEN*, not just vs BBA)
   slots into the existing acceptance protocol.

Per-treatment history goes to the existing ledgers; this doc gets the anchor
headline trail, as bba-gap-campaign.md does today.

### Phase 3 — horizon (explicitly deferred)

If Phase 1 shows the gap dominated by search-judgment buckets, the strategic
answer converges with the AI-bidder roadmap: distil + search (BEN's own
recipe). **The plan was drawn, then its machinery was deleted:**
[ai-bidder/archive/sound-search.md](ai-bidder/archive/sound-search.md)
(= AI-bidder Milestone 8) planned to refine the then-built search
(`american_search` / `american_neural_search`), but the variant tidy-up
removed that line — only the BBA-distilled floor survives, so re-deriving
the search machinery is now a prerequisite for any M8 phase. The plan's
substance stands: fix the sampler (uniform-reject → importance-weighted,
reading-tightened), fix the scorer (single-dummy slam pricing in the
offline teacher), re-distill; ordered by leverage with a do-not-retry
list. It stays gated behind Phase 1's decompose,
which decides whether the gap is search-judgment (→ Milestone 8) or shared
book/floor buckets. Also deferred: a Rust Blue Chip
table manager (unlocks WBridge5/GIB/BBA-as-member under one harness — the
full Table 1 yardstick set), and BEN-disclosure-aware inference. None of
these starts before the first anchor says the cheap fixes are exhausted.

## Operations

- Compute realities: see the throughput table in
  [ben-gen-design.md](ben-gen-design.md). Tier-S anchors are overnight jobs;
  Tier-F A/Bs are afternoon jobs; BBA guards are hours. All heavy runs under
  `scripts/idle-run.sh` conventions, arms sequential, BEN servers
  nice/SCHED_IDLE ([shared-machine-data-gen.md](shared-machine-data-gen.md)
  governs — the servers are the real load).
- **Never** restart/upgrade the BEN servers mid-experiment (the no-rebuild
  rule's analog); one `SEED_BASE` per experiment shared across arms; the
  anchor series keeps its persistent seed (same sanctioned exception as the
  BBA series).
- BEN-vs-EPBot exploit-guard runs seat the guard with
  `--their-card vendor/ben/BEN-21GF.bbsa`, so EPBot plays BEN's *declared*
  system (see the source-extracted section above) rather than stock BBA
  defaults.
- Version discipline: BEN pinned at v0.8.8.4 + config hash recorded in
  `gen_args`. BEN is actively developed; re-pinning is a deliberate
  campaign decision (it moves the target), taken at most per-milestone and
  re-anchored immediately.
- GPL boundary: BEN runs as a separate process over HTTP. Never link, embed,
  or vendor BEN code/weights into pons.

## Anchor trail (the campaign metric)

Tier S, 20k boards (8×1,250 × {none, both}), persistent
`SEED_BASE=1784237746`, series `ab-results/ben-anchor/`. Pooled = both arms.

| date | pons | plain | PD | notes |
| --- | --- | --- | --- | --- |
| 2026-07-17 | `119675f` | **−1.906** (none −1.640 [−1.736, −1.545], both −2.172 [−2.293, −2.050]) | **−1.860** (none −1.510, both −2.209) | First anchor; retires the chained ≈2.1. Divergence 71%/70% (vs 49%/46% for EPBot-vs-BEN). Reading knobs at committed defaults (off). Pre-floor-swap (deterministic floor). |
| 2026-08-10 | `0d8b755` | **−1.163** (none −0.998 [−1.088, −0.909], both −1.328 [−1.442, −1.214]) | **−1.032** (none −0.837 [−0.941, −0.733], both −1.226 [−1.358, −1.094]) | **+0.743 plain / +0.829 PD** vs the first row. Covers three floor generations (v3 distilled → v4 configured → **v5, `american()`'s default since 2026-08-08**) plus the reading-drift and competitive-book tails. Divergence 65%/64%, down from 71%/70%. BEN pinned v0.8.8.4, conf sha256 `503b026a…`. |
| 2026-09-14 | M32 `daa8bf4a` | **−1.031** (none −0.8528 [−0.946, −0.760], both −1.2087 [−1.328, −1.090]) | **−0.755** (none −0.5297 [−0.638, −0.422], both −0.9800 [−1.117, −0.843]) | 20k original boards completed; divergence 66.23%/65.07%. BEN v0.8.8.4 + PASS-level compatibility patch for the two recovered vulnerable shards; config unchanged. +0.13255 plain / +0.27675 PD since August, a batch comparison. Direct scores valid; decomposer replay failed, so no new bucket ranking. |
| 2026-10-11 | `c72dd03e` | **−0.830** (none −0.7210 [−0.810, −0.632], both −0.9397 [−1.056, −0.824]) | **−0.480** (none −0.3495 [−0.453, −0.246], both −0.6102 [−0.744, −0.477]) | Divergence 63.92%/63.30%. Same BEN runtime and conf sha as M32 (PASS-level patch from the start, no recovery needed). Paired to M32 on the same deals: **+0.200 ±0.054 plain / +0.343 ±0.063 PD** pooled (none +0.132 / +0.239, both +0.269 / +0.448; 4,536 boards changed). Covers the floor rails, the K = 8 ensemble, and every constructive ship 2026-09-14 → 10-10. Replay 100.00% both arms; ranking below. |
| 2026-11-13 | `f43436de` | **−0.741** (none −0.6135 [−0.702, −0.525], both −0.8685 [−0.981, −0.756]) | **−0.452** (none −0.2836 [−0.385, −0.182], both −0.6206 [−0.749, −0.492]) | Divergence 61.92%/60.55%. **Reading series break**: first row on `declared_natural_walk`; the declared-all control on the same deals (2026-11-14) scores −0.751 / −0.450 (none −0.628 / −0.279, both −0.874 / −0.621), so the reading is worth **+0.010 ±0.023 plain / −0.002 ±0.026 PD** and the ships **+0.079 ±0.049 / +0.030 ±0.056** (note below). **Host change**: BEN reinstalled on zoo, replay-checked 60/60 against `c72dd03e`'s binary; conf / `gameapi.py` / `bidding.py` sha identical. Paired to `c72dd03e` on the same deals: **+0.089 ±0.050 plain / +0.028 ±0.056 PD** pooled (none +0.108 ±0.062 / +0.066 ±0.071, both +0.071 ±0.077 / −0.010 ±0.087; 4,168 boards changed). Covers every ship 2026-10-11 → 11-13 and the reading change. Replay 100.00% both arms; ranking below. |
| 2026-11-19 | `fef03d38` | **−0.742** (none −0.6117 [−0.700, −0.523], both −0.8727 [−0.985, −0.761]) | **−0.458** (none −0.2858 [−0.387, −0.185], both −0.6295 [−0.758, −0.501]) | Divergence 61.91%/60.48%. Same BEN runtime, conf sha, host and reading as `f43436de`. Paired to `f43436de` on the same deals: **−0.001 ±0.010 plain / −0.006 ±0.011 PD** pooled (none +0.002 ±0.012 / −0.002 ±0.013, both −0.004 ±0.016 / −0.009 ±0.018; 153 boards changed), a wash whose brackets reach past −δ. Window: the Law-raise rail, the illegal-rule filter, `their_2nt_short_bid_veto`, the heart-raise keycard opt-in. Replay 100.00% both arms; ranking below. |
| 2026-11-29 | `bc64fc7a` | **−0.719** (none −0.5912 [−0.679, −0.503], both −0.8476 [−0.959, −0.736]) | **−0.433** (none −0.2630 [−0.364, −0.162], both −0.6038 [−0.732, −0.476]) | Divergence 61.72%/60.25%. Same BEN runtime, conf sha, host and reading as `fef03d38`. Paired to `fef03d38` on the same deals: **+0.023 ±0.010 plain / +0.024 ±0.010 PD** pooled (none +0.021 ±0.012 / +0.023 ±0.013, both +0.025 ±0.015 / +0.026 ±0.017; 132 boards changed), a win in both cells on both scorers. Window: eleven constructive ships, 2026-11-20 → 11-27 (minor-raise keycard to the semiforcing `1NT`). Replay 100.00% both arms; ranking below. |
| 2026-12-19 | `3eea7fdd` | **−0.687** (none −0.5648 [−0.653, −0.477], both −0.8095 [−0.921, −0.699]) | **−0.418** (none −0.2483 [−0.349, −0.147], both −0.5885 [−0.716, −0.461]) | Divergence 61.51%/60.06% (12,157 total). Same BEN runtime, conf sha, host and reading as `bc64fc7a`. Paired to `bc64fc7a` on the same deals: **+0.0323 ±0.0191 plain / +0.0150 ±0.0212 PD** pooled (none +0.0264 ±0.0239 / +0.0147 ±0.0267, both +0.0381 ±0.0299 / +0.0153 ±0.0330; 567 plain / 556 PD boards changed), a plain win in both cells with an inconclusive PD guard (positive in every cell, brackets straddle zero). Window: 297 commits (2026-11-29 → 12-18) carrying defensive-overcall, Stayman/jump/XYZ, and net-floor ladder ships on `american()` plus the shared declared-opponents rewrite; the declared-pre control (2026-12-21) splits it: rewrite **−0.0011 ±0.0012 / +0.0006 ±0.0020**, ships **+0.0333 ±0.0191 / +0.0143 ±0.0211** (section below). Replay 100.00% both arms; ranking below. |

> **Reading series break (owed 2026-10-27, taken at `f43436de`).** Every row
> through `c72dd03e` read BEN's
> declared book under `ReadingScope::All` — their natural calls decoded in
> it, their `1♥` opener as `9..21`. `reading.declared_natural_walk` is the
> library default since 2026-10-27 (BBA anchor: declared-all cost −0.0168 /
> −0.0115 plain on the same deals; the walk reads +0.0157 / +0.0160 plain on
> a fresh seed, [bba-gap-campaign.md](bba-gap-campaign.md) rule 10), so the
> `f43436de` row reads BEN's unalerted calls on the walk and its delta to
> `c72dd03e` carries the reading change as well as the ships. Its
> declared-all control, `ben-gen --ns-declared-natural-walk false` on the
> same deals and binaries, ran 2026-11-14
> (`ab-results/ben-anchor/2026-11-13-f43436de-declared-all/`) and splits the
> window exactly (reference-relative gain, IMPs/board, plain / PD):
>
> | Leg | none | both | pooled |
> | --- | --- | --- | --- |
> | Reading: natural walk − declared-all at `f43436de` | +0.014 ±0.029 / −0.004 ±0.032 | +0.006 ±0.036 / +0.000 ±0.041 | **+0.010 ±0.023 / −0.002 ±0.026** |
> | Ships: declared-all `f43436de` − `c72dd03e` | +0.093 ±0.062 / +0.070 ±0.070 | +0.065 ±0.076 / −0.011 ±0.086 | **+0.079 ±0.049 / +0.030 ±0.056** |
> | Window | +0.108 ±0.062 / +0.066 ±0.071 | +0.071 ±0.077 / −0.010 ±0.087 | +0.089 ±0.050 / +0.028 ±0.056 |
>
> The ships carry the window; the reading is a wash against BEN (inconclusive
> in every cell, plain and PD), the same sign as but short of its BBA
> +0.016. The walk changes our contract on 4.02% / 3.40% of boards (direct
> A/B +0.008 ±0.022 / +0.014 ±0.026 plain, −0.006 ±0.024 / +0.010 ±0.029 PD)
> and either table's on 7.53% / 6.36%. The control has no decomposition
> (`bba-decompose` at `f43436de` cannot replay declared-all), so the legs are
> not bucketed. To continue the pre-break series, compare a later row's
> declared-all arm to −0.751 / −0.450.
>
> **Reading the deltas.** Rows share *deals* (`SEED_BASE`), while BEN re-bids
> each auction and its replies can change. Each window bundles intervening
> ships; isolated attribution requires the per-fix A/B. The per-vulnerability
> CIs below are not combined as independent samples: both arms reuse deals.

### `3eea7fdd` Tier-S reanchor (2026-12-19)

Re-anchor of shipping `american()` at `3eea7fdd` (2026-12-19) via
`ab-results/reanchor-3eea7fdd-ben.sh` (a copy of the `bc64fc7a` runner);
artifacts in `ab-results/ben-anchor/2026-12-18-3eea7fdd/` (`report.md`,
`boards.jsonl`, `score-{none,both}-{plain,pd}.txt`). Same BEN runtime
(v0.8.8.4 + PASS-level patch), conf sha, host (zoo), and reading (natural
walk) as `bc64fc7a`. Seeds `1784237746` + 0..7 (20,000 boards), deals and
dealers asserted identical to `bc64fc7a`; Pueue 9, exit 0, generation
07:13–16:32 UTC. Replay 100.00% (0 of 106,337 our calls none, 0 of 104,473
both); contract-divergent boards 6,151 (61.51%) none, 6,006 (60.06%) both,
12,157 total.

**The question it answers:** whether the 297-commit window (2026-11-29 →
12-18) moves `american()` against BEN Tier S. Changes that move `american()`
are the defensive-overcall ships of 11-29 → 12-02 (the responsive double
after an overcall, the weak-jump floor and its reading, the seven-card weak
jump, the double jump overcall, and the third-seat gate on the forced Sohl
advance), the strong `1♥ - 2♠` jump shift at 15 (11-29), the club-lead
double of their Stayman (12-07), the systems-on answer over their double of
our overcall's Stayman (12-18), the XYZ `6m` placement (12-18), and the
ladder defaults that move `american()` under the net floor (doubled-1NT
runout rail, minor re-raise off, and others; most ladder flips held smoke
identity on `american()` and do not count). The window also carries the
declared-opponents rewrite in the harness `ben-gen` shares with `bba-gen`
(see below), so this run measures their combined delta.

| vulnerability | contract-divergent | plain IMPs/board [95% CI] | PD IMPs/board [95% CI] | paired plain vs `bc64fc7a` | paired PD |
| --- | --- | --- | --- | --- | --- |
| none | 6,151 (61.51%) | −0.5648 [−0.653, −0.477] | −0.2483 [−0.349, −0.147] | +0.0264 ±0.0239 | +0.0147 ±0.0267 |
| both | 6,006 (60.06%) | −0.8095 [−0.921, −0.699] | −0.5885 [−0.716, −0.461] | +0.0381 ±0.0299 | +0.0153 ±0.0330 |
| pooled | 12,157 | **−0.6872** | **−0.4184** | **+0.0323 ±0.0191** | **+0.0150 ±0.0212** |

Paired to `bc64fc7a` on the same deals using the same per-board swing method
(which reproduces the `bc64fc7a` row's +0.0228 exactly): plain gains +0.0264
±0.0239 none, +0.0381 ±0.0299 both, and +0.0323 ±0.0191 pooled; PD moves
+0.0147 ±0.0267 none, +0.0153 ±0.0330 both, and +0.0150 ±0.0212 pooled.
Plain swing changed on 567 boards (287 none, 280 both), PD on 556.

**Verdict: plain win in both cells; PD guard inconclusive.** Every plain
lower bound is above zero (pooled −0.687, +0.0323 ±0.0191). PD is positive
in every cell (pooled −0.418, +0.0150 ±0.0212), but every PD bracket
straddles zero, so PD is inconclusive, not a loss. Against BEN, PD is the
guard; a plain win with an inconclusive PD guard is recorded as such.

**Declared-opponents rewrite (split 2026-12-21).** The 297-commit
`3eea7fdd` window carried this `ben-gen`/`bba-gen` harness rewrite
(`c0d29e91`, `b17ca6d8`, `3ca1dfb8`, `471048e5`, two 2026-12-18
pins), declaring BEN's book from shipped defaults with EPBot-specific
pins. Control `ab-results/reanchor-3eea7fdd-declared-pre-ben.sh`
(Pueue 17, exit 0, 2026-12-20 11:08-20:20 UTC;
`ab-results/ben-anchor/2026-12-18-3eea7fdd-declared-pre/`) reverts
`3eea7fdd`'s `european_minors_opponents`: `decision.their` copied from
arm (undoing `3ca1dfb8`), no `lebensohl_style = Plain` (`471048e5`), no
`nt_overcall_stayman_doubled`/`xyz_minor_slam` pins (`c0d29e91`, `b17ca6d8`
equal on default arm, kept). Same seed, deals, dealers (asserted), BEN
pin, conf; 100.00% replay (0/106,339 our calls none, 0/104,473 both),
own decomposition. Headline: plain −0.5633 [−0.651, −0.475] none,
−0.8088 [−0.920, −0.698] both; PD −0.2484 [−0.350, −0.147]
none, −0.5897 [−0.718, −0.462] both; contract-divergent 6,153 none,
6,007 both. Reference-relative gain (IMPs/board, plain/PD, same pairing):

| Leg | none | both | pooled |
| --- | --- | --- | --- |
| Rewrite: `3eea7fdd` − declared-pre | −0.0015 ±0.0022 / +0.0001 ±0.0032 | −0.0007 ±0.0010 / +0.0012 ±0.0024 | **−0.0011 ±0.0012 / +0.0006 ±0.0020** |
| Ships: declared-pre − `bc64fc7a` | +0.0279 ±0.0238 / +0.0146 ±0.0265 | +0.0388 ±0.0298 / +0.0141 ±0.0329 | **+0.0333 ±0.0191 / +0.0143 ±0.0211** |
| Window | +0.0264 ±0.0239 / +0.0147 ±0.0267 | +0.0381 ±0.0299 / +0.0153 ±0.0330 | +0.0323 ±0.0191 / +0.0150 ±0.0212 |

Ships carry the whole window. The rewrite changes 4/20,000 boards plain
(2 none, 2 both) and 3 PD: three are a round-1 `2♥` overcall (rule
"5+ ♥, and 8–14 points") dropped under the new declaration, ending
contract divergence (old swings plain/PD: +10/+11, +5/−12, +4/−12;
last two same deal, both vulnerabilities); fourth is a round-2 `2♠`
(3 IMPs plain). Not traced further.

Against BEN the rewrite is a four-board wash: negative plain estimate
and none-cell lower bound (−0.0037) past −δ (δ = 0.002), house-rule
inconclusive rather than proven harmless, but the bracket rests on four
boards. The window verdict (plain win both cells, PD guard inconclusive)
belongs to the ships alone: both plain lower bounds stay above zero.

**Top 8 buckets** (both arms, 12,197 → 12,157 divergent boards; Δ = change in
total since `bc64fc7a`):

| bucket | boards | plain total (Δ) | plain /div | PD total (Δ) | PD /div |
| --- | --- | --- | --- | --- | --- |
| Constructive / book / opening | 2287 | −2202 (−94) | −0.96 | −453 (−144) | −0.20 |
| Defensive / book / round-1 | 2109 | −1708 (+562) | −0.81 | −1465 (+196) | −0.69 |
| Constructive / book / round-2 | 1493 | −1523 (+55) | −1.02 | −1458 (+64) | −0.98 |
| Defensive / floor / round-2 | 794 | −1367 (+81) | −1.72 | −903 (+104) | −1.14 |
| Competitive / book / round-1 | 692 | −1226 (+44) | −1.77 | −750 (+87) | −1.08 |
| Competitive / floor / round-2 | 506 | −938 (−219) | −1.85 | −450 (−142) | −0.89 |
| Constructive / book / round-1 | 1044 | −932 (−92) | −0.89 | −752 (−118) | −0.72 |
| Defensive / floor / round-1 | 523 | −667 (+74) | −1.28 | −144 (+34) | −0.28 |

Defensive / book / round-1 keeps #1 on PD but drops behind Constructive /
book / opening on plain; Competitive / floor / round-2 lost −219 plain and
moved up from #8 to #6. By phase and first divergence of changed boards:
Defensive +733 plain / +245 PD total (94 fewer divergent boards), with
Defensive round-1 changed boards contributing +443 plain across 199 boards
(the defensive-overcall ships); Competitive +10 / +207 (99 more divergent
boards); Constructive −98 / −152, where Constructive / book / opening lost
−94 / −144, 40 of whose changed boards keep our pass on both runs (−70 /
−103: our call did not change, the later auction did; unattributed). Across
all phases, 134 boards are no longer divergent (+251 plain) and 102 are newly
divergent (+18). By provenance: book +484 / −9, floor +120 / +266, fallback
+41 / +43.

### `bc64fc7a` Tier-S reanchor (2026-11-29)

Runner `ab-results/reanchor-bc64fc7a-ben.sh` (a copy of the `fef03d38`
runner), artifacts in `ab-results/ben-anchor/2026-11-29-bc64fc7a/`
(`report.md`, `boards.jsonl`, `score-{none,both}-{plain,pd}.txt`). Seeds
`1784237746` + 0..7, deals and dealers asserted identical to `fef03d38`;
replay 100.00% (0 of 106,463 none, 0 of 104,614 both). Pueue 57, exit 0;
generation 01:12–10:21 UTC.

The question it answers: do the constructive knobs shipped on BBA wins
since 2026-11-19 transfer to BEN? The window is eleven defaults: 4NT RKCB
after opener raises responder's minor (`0772f1c4`), the balanced 18–19
`2NT` after `1♣ - 1♦` (`6602b8ee`), `6NT` on a certain 32 HCP (`69eed3af`),
the `4M` jump over a `2NT` transfer (`919537f8`), the Drury and
choice-of-games keycards (`730e7e94`, `c52b3383`), the three `1♥ - 1♠ - 2x`
responder fixes (`81215ad1`), the checkback shape keycard (`f5ef8210`), the
spade rebids over `1♥ - 1♠ - 2♥` (`4592d0a3`), `1♥` on five spades under
six hearts (`fdd51bfa`) and the semiforcing `1NT` (`b7aec33a`).

| vulnerability | contract-divergent | plain IMPs/board [95% CI] | PD IMPs/board [95% CI] | paired plain vs `fef03d38` | paired PD |
| --- | --- | --- | --- | --- | --- |
| none | 6,172 (61.72%) | −0.5912 [−0.679, −0.503] | −0.2630 [−0.364, −0.162] | +0.0205 ±0.0118 | +0.0228 ±0.0126 |
| both | 6,025 (60.25%) | −0.8476 [−0.959, −0.736] | −0.6038 [−0.732, −0.476] | +0.0251 ±0.0150 | +0.0257 ±0.0167 |
| pooled | 12,197 | **−0.7194** | **−0.4334** | **+0.0228 ±0.0096** | **+0.0243 ±0.0104** |

Paired by the same per-board swing method as the rows before (each board's
swing in `boards.jsonl`, 0 when not divergent, differenced on `(vul, seed,
board)`). The plain swing changed on 132 boards (63 none, 69 both), the PD
swing on 131.

**Verdict: the window transfers.** Every lower bound clears zero, so a win
in both cells on both scorers, not merely non-inferior. The gain is broad:
54 of the 132 boards are no longer divergent at all, where we now bid what
BEN bids (+403 plain; the old call was often `4NT`), and the four best deals
carry +97 of the +456. By first divergence the rest is Constructive / deep
+57, round-1 +17 and opening +12, against round-2 −30 and Defensive /
round-2 −10.

**Top 8 buckets** (both arms, 12,197 divergent boards; Δ = change in total
since `fef03d38`):

| bucket | boards | plain total (Δ) | plain /div | PD total (Δ) | PD /div |
| --- | --- | --- | --- | --- | --- |
| Defensive / book / round-1 | 2200 | −2270 (+30) | −1.03 | −1661 (+29) | −0.76 |
| Constructive / book / opening | 2286 | −2108 (+75) | −0.92 | −309 (+90) | −0.14 |
| Constructive / book / round-2 | 1517 | −1578 (+160) | −1.04 | −1522 (+169) | −1.00 |
| Defensive / floor / round-2 | 819 | −1448 (−1) | −1.77 | −1007 (+2) | −1.23 |
| Competitive / book / round-1 | 666 | −1270 (+0) | −1.91 | −837 (+0) | −1.26 |
| Constructive / book / round-1 | 1042 | −840 (+113) | −0.81 | −634 (+114) | −0.61 |
| Defensive / floor / round-1 | 522 | −741 (−3) | −1.42 | −178 (−2) | −0.34 |
| Competitive / floor / round-2 | 462 | −719 (+9) | −1.56 | −308 (+13) | −0.67 |

The order is `fef03d38`'s. On PD, Defensive / book / round-1 (−1661) takes #1
from Constructive / book / round-2 (−1522). By phase: Constructive −5411
(5610 boards, +408), Defensive −5167 (4228, +50), Competitive −3810 (2359,
−2). Provenance: book −9066 (8620, +473), floor −4012 (2658, +5). The
window touched only the book, as it should.

### `fef03d38` Tier-S reanchor (2026-11-19)

Runner `ab-results/reanchor-fef03d38-ben.sh`, artifacts in
`ab-results/ben-anchor/2026-11-18-fef03d38/` (`report.md`, `boards.jsonl`,
`score-{none,both}-{plain,pd}.txt`). Seeds `1784237746` + 0..7, deals and
dealers asserted identical to `f43436de`; replay 100.00% (0 of 106,502 none,
0 of 104,670 both). Launched 2026-11-18 23:05 CST, exit 0 at 08:01.

| vulnerability | contract-divergent | plain IMPs/board [95% CI] | PD IMPs/board [95% CI] | paired plain vs `f43436de` | paired PD |
| --- | --- | --- | --- | --- | --- |
| none | 6,191 (61.91%) | −0.6117 [−0.700, −0.523] | −0.2858 [−0.387, −0.185] | +0.0018 ±0.0116 | −0.0022 ±0.0126 |
| both | 6,048 (60.48%) | −0.8727 [−0.985, −0.761] | −0.6295 [−0.758, −0.501] | −0.0042 ±0.0156 | −0.0089 ±0.0177 |
| pooled | 12,239 | **−0.7422** | **−0.4577** | **−0.0012 ±0.0097** | **−0.0056 ±0.0109** |

Paired by the same per-board swing method as the `f43436de` row. The plain
swing changed on 153 boards (68 none, 85 both), the PD swing on 152.

**Verdict.** A wash in both cells and pooled, on both scorers; every lower
bound is below −δ, so it is inconclusive, not "no loss". The window's ships
were measured against BBA and are too small or too rare to register on
20,000 BEN boards: the Law-raise rail's own BEN Tier-F read was +0.001 to
+0.007 plain on 102,400 boards per cell.

**Top 8 buckets** (both arms, 12,239 divergent boards; Δ = change in total
since `f43436de`):

| bucket | boards | plain total (Δ) | plain /div | PD total (Δ) | PD /div |
| --- | --- | --- | --- | --- | --- |
| Defensive / book / round-1 | 2202 | −2300 (−83) | −1.04 | −1690 (−101) | −0.77 |
| Constructive / book / opening | 2308 | −2183 (−4) | −0.95 | −399 (−3) | −0.17 |
| Constructive / book / round-2 | 1541 | −1738 (+0) | −1.13 | −1691 (+0) | −1.10 |
| Defensive / floor / round-2 | 814 | −1447 (+44) | −1.78 | −1009 (+15) | −1.24 |
| Competitive / book / round-1 | 666 | −1270 (+29) | −1.91 | −837 (+27) | −1.26 |
| Constructive / book / round-1 | 1048 | −953 (+43) | −0.91 | −748 (+48) | −0.71 |
| Defensive / floor / round-1 | 519 | −738 (+36) | −1.42 | −176 (+4) | −0.34 |
| Competitive / floor / round-2 | 460 | −728 (−24) | −1.58 | −321 (−17) | −0.70 |

`Constructive / book / round-1` and `Defensive / floor / round-1` swap #6
and #7; otherwise the order is `f43436de`'s. By phase: Constructive −5819
(5663 boards, +39), Defensive −5217 (4220, −39), Competitive −3808 (2356,
−24); on PD −3897 (+45), −2992 (−129), −2264 (−27). Provenance: book −9539
(8671, −40), floor −4017 (2648, −7). `Defensive / book / round-1` stays #1
plain and #2 PD; `Constructive / book / round-2`, #1 PD, did not move by a
single board.

The one row that moved the wrong way is `Defensive / book / round-1`.
`scripts/anchor-diff.py` puts −66 plain / −72 PD of its −83 / −101 on the 31
stayed boards whose own table moved, the rest on churn (9 entered, 4 left).
**Traced 2026-11-19: the Law-raise rail, and noise.** No round-1 defensive
book call moved. The bucket is named for the first divergence, our overcall
where BEN passed the same hand; the call that changed is advancer's, one
round later. `anchor-diff.py --bucket 'Defensive / book / round-1' --show
5000` lists 60 boards whose auction moved at the bucket's table (47 stayed,
31 of them with a changed swing; 9 entered; 4 left), and on all 60 the first
differing call is advancer's `Pass` turning into a raise of the overcalled
suit on four or more trumps (59 to the three level or higher, one `2♥`).
`probe-decision` on three of them puts the raise one logit over `Pass`, and
`PROBE_LAW_RAISE=off` restores the pass on all three. This is the complement
of the slice below, which counts only boards where the pass itself was the
first divergence.

| cut of the 60 | n | plain | PD |
| --- | --- | --- | --- |
| all | 60 | −83 ±100 | −101 ±117 |
| deals `…749`/15 and `…747`/1003, both cells | 4 | −72 | −75 |
| the other 56 | 56 | −11 ±69 | −26 ±90 |
| partner overcalled their 1NT | 39 | −47 ±83 | −57 ±99 |
| partner overcalled a suit opening | 21 | −36 ±58 | −44 ±63 |
| advancer 0–4 HCP | 12 | −86 ±67 | −89 ±72 |
| advancer 5–7 HCP | 37 | +0 ±48 | −16 ±69 |
| advancer 8+ HCP | 11 | +3 ±41 | +4 ±48 |

Intervals are per board; the two cells share deals, so they are too narrow.
Two deals carry the loss. On `…749`/15, `(1NT) 2♦ (3♣)`, advancer
`T95432.3.9862.92` raises to `3♦` and BEN, in `3NT` before, bids `6♣`. On
`…747`/1003, `(1♥) 2♦ (2♠)`, advancer `J2.9543.6543.754` raises and BEN
finds `6♠` where it stopped in `4♥`. The 0–4 HCP row is the only one whose
bracket excludes zero; it is a post-hoc cut, 4 of its 12 boards are those two
deals, and DD prices a slam BEN bid, not one the raise gave away. The rail's
own Tier-F read (102,400 boards per cell, plain +0.001 to +0.007) already
contains these fires. **Lead closed; no action.** A strength floor on the
raise is the only hypothesis left in it, and 12 boards do not earn an A/B.

**`Constructive / book / round-2`, cut by call pair (2026-11-19).** The one
pair past −100 is our `2♦` where BEN bids `2♣`: 112 boards, −202 plain /
−215 PD; next is `3♣` vs `2NT` at 37 / −83 / −87, then a thin tail. Joined
to the shard auctions it is two things.

| our `2♦`, BEN's `2♣` | n | plain | PD |
| --- | --- | --- | --- |
| `1♦ - 1M -`, opener's rebid | 96 | −139 | −152 |
| … 5♦4♣ | 66 | −115 | −139 |
| … 5♦5♣ | 23 | −34 | −32 |
| … 6♦ with 4–5♣ | 7 | +10 | +19 |
| `1♦ - 1♥ - 1♠ -`, responder's XYZ `2♦` vs BEN's fourth suit | 16 | −63 | −63 |

The first is the known wash (`rebid.one_diamond_two_clubs`, opt-in): no new
lead. The second is 8 deals in both cells; three carry −78, each a slam BEN
bid after responder's game force where ours rebid `3NT` on 16–18 HCP
(`A6.A5432.A.KQ976`, `QJ9.AK32.AK8752.`, `A.A964.J8763.AK2`, the last two
holding five-plus cards in opener's diamonds), and one deal gives +13 back.
Three deals do not earn an A/B; the lead is responder's uncapped `3NT` after
the XYZ game force.

**Censused the same day on the BBA anchor `b13dd9fe`: dry, lead closed.** Of
819,200 tables (409,600 boards, each bid twice), 1,059 of our auctions reach
an uncontested `1♦ - 1♥ - 1♠ - 2♦`, and 565 end `{2♥, 2NT, 3♦} - 3NT`. The
anchor's DD cache prices 467 of them (a scratch script; the 98 it lacks are
boards where BBA also played `3NT`). Slam columns take the better of the two
partners as declarer, so they flatter the slam.

| responder, in the 467 | n | `3NT` makes | 12+ in NT | 12+ in ♦ | always `6NT` | always `6♦` | BBA bid slam |
| --- | --- | --- | --- | --- | --- | --- | --- |
| all | 467 | 84% | 10% | 16% | −4,078 | −3,347 | 25 |
| ≤14 HCP | 333 | 79% | 2% | 13% | −3,449 | −2,481 | 3 |
| 15 HCP | 61 | 100% | 13% | 20% | −545 | −453 | 8 |
| 16+ HCP | 73 | 95% | 44% | 26% | −84 | −413 | 14 |
| 16+ HCP, 4+ ♦ | 23 | 91% | 52% | 57% | +24 | +45 | 8 |
| 16+ HCP, ≤3 ♦ | 50 | 96% | 40% | 12% | −108 | −458 | 6 |
| 15+ HCP, 5+ ♦ | 12 | 100% | 67% | 83% | +47 | +88 | 10 |
| combined 31–32 HCP | 22 | 100% | 73% | 45% | +120 | −37 | 8 |

The best gate a row could state, 15+ HCP with five diamonds, is 12 boards
(six deals) worth +88 IMPs: +0.0002 IMPs/board, a tenth of δ. Perfect slam
choice over the whole pool is +1,131 on 100 boards (+0.003/board), and no
HCP or fit cut reaches a fifth of it; 16+ without a diamond fit loses.
The sign-off is right as written.

**The Law-raise slice, re-cut.** Floor decisions in the Defensive phase
where we pass and BEN raises partner's suit, partner having made our side's
only bid (one suit). The slicer joins each `boards.jsonl` row to its shard
auction; it reproduces the `f43436de` section's BEN column to within two or
three boards (53 / −134 / −61 against the 55 / −131 / −57 written there), so
read the `f43436de` column below as this slicer's, not that table's.

| we pass, BEN raises partner's suit | `f43436de` n / plain / PD | `fef03d38` n / plain / PD |
| --- | --- | --- |
| four or more trumps | 53 / −134 ±103 / −61 ±114 | 11 / −59 ±51 / −44 ±56 |
| three trumps | 96 / −81 ±112 / +28 ±135 | 96 / −81 ±112 / +28 ±135 |
| any action by BEN (raise or not) | 224 / −344 ±191 / −34 ±224 | 178 / −263 ±170 / −25 ±200 |

The rail does what it was built to do: 42 of the 53 four-trump passes are
gone, none entered, and the three-trump row is untouched to the board. It
does not show as IMPs here: those 42 boards scored −75 plain / −17 PD before
and −63 / −35 now (31 are still contract-divergent), a change of +12 ±84 /
−18 ±89. The raise lands in BEN's contract on 11 of the 42; the other 31
were not traced (overcaller's continuation over the raise is still the
floor's).

**Throughput on zoo**: none 4 h 34 min, both 4 h 16 min, scoring and
decomposition 6 min (5 new DD tables).

### `f43436de` Tier-S reanchor (2026-11-13)

Runner `ab-results/reanchor-f43436de-ben.sh`, artifacts in
`ab-results/ben-anchor/2026-11-13-f43436de/` (`report.md`, `boards.jsonl`,
`score-{none,both}-{plain,pd}.txt`). Seeds `1784237746` + 0..7, deals and
dealers asserted identical to `c72dd03e`; replay 100.00% (0 of 106,536 none,
0 of 104,732 both). Exit 0 at 12:08 CST; the box lost power at 14:01, after
every artifact was on disk.

| vulnerability | contract-divergent | plain IMPs/board [95% CI] | PD IMPs/board [95% CI] | paired plain vs `c72dd03e` | paired PD |
| --- | --- | --- | --- | --- | --- |
| none | 6,192 (61.92%) | −0.6135 [−0.702, −0.525] | −0.2836 [−0.385, −0.182] | +0.1075 ±0.0624 | +0.0659 ±0.0710 |
| both | 6,055 (60.55%) | −0.8685 [−0.981, −0.756] | −0.6206 [−0.749, −0.492] | +0.0712 ±0.0768 | −0.0104 ±0.0873 |
| pooled | 12,247 | **−0.7410** | **−0.4521** | **+0.0893 ±0.0495** | **+0.0278 ±0.0563** |

The paired figures are per-board swing differences on the same deals (a
board absent from `boards.jsonl` scores 0), the method that reproduces the
`c72dd03e` row's +0.2004 ±0.0536 / +0.3432 ±0.0626. The plain swing changed
on 4,168 boards, the PD swing on 3,929; an auction changed on 7,169 (4,062
at the table where we sit N/S, 4,026 at the other).

**Verdict.** A plain win pooled and at none; at both the plain bracket
reaches −0.006, a wash by itself. PD is a wash in both cells and pooled.
This is a batch window with the reading change inside it (trail note above),
so it prices no single ship.

**Top 8 buckets** (both arms, 12,247 divergent boards; Δ = change in total
since `c72dd03e`):

| bucket | boards | plain total (Δ) | plain /div | PD total (Δ) | PD /div |
| --- | --- | --- | --- | --- | --- |
| Defensive / book / round-1 | 2197 | −2217 (+366) | −1.01 | −1589 (+173) | −0.72 |
| Constructive / book / opening | 2312 | −2179 (−27) | −0.94 | −396 (−301) | −0.17 |
| Constructive / book / round-2 | 1541 | −1738 (+145) | −1.13 | −1691 (+294) | −1.10 |
| Defensive / floor / round-2 | 828 | −1491 (+152) | −1.80 | −1024 (−170) | −1.24 |
| Competitive / book / round-1 | 667 | −1299 (+282) | −1.95 | −864 (+168) | −1.30 |
| Constructive / book / round-1 | 1047 | −996 (−21) | −0.95 | −796 (−54) | −0.76 |
| Defensive / floor / round-1 | 519 | −774 (+306) | −1.49 | −180 (+127) | −0.35 |
| Competitive / floor / round-2 | 447 | −704 (+22) | −1.57 | −304 (−25) | −0.68 |

The order is unchanged from `c72dd03e`. By phase: Constructive −5858 (5666
boards, +118) leads again, since Defensive improved to −5178 (4228, +1022)
and Competitive to −3784 (2353, +647). On PD the phases are Constructive
−3942 (+8), Defensive −2863 (+375), Competitive −2237 (+172). Provenance:
book −9499 (8673, +742), floor −4010 (2653, +692). The window's plain gain
is therefore defensive and competitive; the constructive ships of the window
(the raise ladders, splinters, forcing-NT heart game, 2/1 quantitative) net
to nothing against BEN at this sample size. `Defensive / book / round-1`
stays #1 plain and #2 PD; `Constructive / book / round-2` stays #1 PD.

Two PD rows moved the wrong way: `Constructive / book / opening` (−301) and
`Defensive / floor / round-2` (−170, on 200 fewer boards, so partly churn).
**Traced 2026-11-14: both are noise.** `scripts/anchor-diff.py` splits the
floor row's −170 PD into −102 on the 100 boards whose own table moved, −69 of
net churn (285 entered, 485 left) and +1 at the other table; opening's −301
is −152 here, −86 at the other table and −63 of churn. On the stayed boards
whose PD swing changed, the sums are −101 ±190 (126 boards) and −238 ±388
(444 boards): neither bracket excludes zero.

**`Defensive / floor / round-2` cut by node (2026-11-14)**, 828 boards,
−1,491 plain / −1,024 PD, each row joined to its shard auction. No auction
shape carries more than −48 plain, so there is no node to author. The one
slice with a bracket clear of zero is a tendency: partner made our side's
first bid after we had passed, and we pass again where BEN bids.

| slice | boards | plain | PD |
| --- | --- | --- | --- |
| partner bid first, we pass, BEN bids | 150 | −362 ±147 | −261 |
| — BEN raises partner's suit | 99 | −226 ±123 | −147 |
| — — a major, to the three or four level | 42 | −169 | −189 |
| — BEN bids a new suit / cues / bids notrump | 25 / 9 / 17 | −79 / −38 / −19 | −84 / −19 / −11 |
| the reverse: we bid, BEN passes | 59 | −23 | −10 |

That is −0.018 plain IMPs/board over the 20,000 boards. We hold three or
four trumps on 93 of the 99 raises, and they spread over some 25 shapes
(`(1m) 2M (-)` is the largest at six boards; then the sandwich seat,
`(1x) - (1y) 2M (3x)`, and `4♠` over their `4♥`). It is a floor pass-bias
with support, not a missing book row. The overcaller passing a raise of his
own suit with extras (`(1♣) 1♠ (-) 2♠ (-) -` on 14 HCP) is real but small:
14 boards, −79 / −71.

**The same slice on the BBA anchor, and the trigger (2026-11-14).** Cut on
the `b3ffe8ee` shipping arm (409.6k boards) the tendency is there too, and it
is a four-trump tendency, not a support one. Rows are floor decisions in the
Defensive phase where we pass and the reference acts, partner having made
our side's only bid (one suit); it does not need our earlier pass, so the
first-round advance `(1♣) 1♠ (-)` is in it.

| we pass, reference raises partner's suit | BBA n / plain / PD | BEN n / plain / PD |
| --- | --- | --- |
| four or more trumps | 514 / −1,195 / −903 | 55 / −131 ±105 / −57 ±116 |
| three trumps | 826 / −337 ±315 / +781 ±368 | 99 / −91 ±115 / +31 ±137 |
| — by our HCP, any support: 0–5 / 6–8 / 9–11 | −772 / −909 / +42 plain | −30 / −110 / −62 plain |

The gate built on it: four or more trumps and the cheapest raise at or under
the Law level (partner's promised length + ours − 6). On the boards where the
reference acts at all (raise or otherwise):

| gate (Defensive, 4+ trumps, raise within the Law) | BBA n / plain / PD | BEN n / plain / PD |
| --- | --- | --- |
| fires | 572 / −972 ±301 / −502 ±337 | 50 / −130 ±91 / −60 ±107 |
| — raise exactly at the Law level | 330 / −464 ±214 / −68 ±237 | 30 / −26 ±59 / +34 ±75 |
| — one level inside it | 229 / −477 ±205 / −429 ±227 | 18 / −82 ±62 / −70 ±62 |
| same hand, but we opened (Competitive) | 222 / −121 ±213 / +68 ±225 | 20 / −13 ±53 / +33 ±51 |

Every advance of an overcall is on the learned floor (no book node), and the
net is nearly indifferent there: `(1♦) 2♠ (-)` on `KJ98.T98.853.KJ5` reads
`Pass` 8.90, `3♠` 8.81. Built as the rail
`InstinctProfile::advance_law_raise` (`Some(slack)`), which
drops `Pass` under the net's best Law-covered raise. The census is blind to
boards where both pass and the rail would raise alone; the A/B
(`scripts/ab-law-raise.sh`, arms slack 1 and slack 0, four cells) prices
them. Overcaller's continuation over the raise is still the floor's.

**Read 2026-11-14: shipped default `Some(0)`.** Vs BBA slack 0 wins plain DD
in all four cells (+0.0021 to +0.0073 IMPs/board) with a PD loss when we are
vulnerable (−0.0039 ns, −0.0037 both); slack 1 wins three cells and is
non-inferior at ns. Numbers in
[floor-rail-campaign.md](floor-rail-campaign.md) row R9.

**BEN confirmed 2026-11-16** (Tier F, `scripts/ab-ben-law-raise.sh`,
102,400 boards per cell, slack 0 vs the rail off, plain | PD): none
+0.0038 | −0.0004, ns +0.0008 | −0.0050, ew +0.0072 | +0.0008, both
+0.0043 | −0.0038. Plain wins three cells and is non-inferior at ns, so the
BBA ship stands; the PD loss when we are vulnerable recurs and is recorded,
not a veto. The two R9-trace leads do not replicate on these boards (R9
trace, BEN re-read).

**Next-steps items 3/4 re-priced on this row** (same slicer; it reproduces
the `c72dd03e` column of the table below exactly):

| slice (Defensive / book / round-1) | `c72dd03e` n / plain / PD | `f43436de` n / plain / PD |
| --- | --- | --- |
| O1 cell: we overcall `1NT` with a 5+ major, 15–17 HCP | 41 / −68 / −137 | 42 / −112 / −189 (BEN bids the major on 40) |
| — the whole `1NT`-overcall node | 109 / −196 / −243 | 109 / −268 / −338 |
| O6: `P → 3x` | 19 / −14 / −39 | 20 / −16 / −34 |
| accountant pool: `P → 2x` suit overcall | 570 / −174 / −995 | 625 / −107 / −887 |
| — of which vul both | 308 / −177 / −686 | 338 / −208 / −699 |

O1 still leaks and is no smaller; O6 stays negligible; the accountant pool
is still PD-dominated and a plain wash, so its O4-vul verdict stands.

**Throughput on zoo** (Ryzen 7 8700F, 16 threads, 8 Tier-S servers under
`idle-run`): none 4 h 45 min, both 4 h 17 min for 10,000 boards each, about
0.6 boards/s; scoring and decomposition 6.5 min (181 new DD tables).

### `c72dd03e` Tier-S reanchor (2026-10-11)

Runner `ab-results/reanchor-c72dd03e-ben.sh`, artifacts in
`ab-results/ben-anchor/2026-10-11-c72dd03e/` (`report.md`, `boards.jsonl`,
`score-{none,both}-{plain,pd}.txt`). Seeds `1784237746` + 0..7, deals and
dealers asserted identical to M32; replay 100.00% (0 of 105,496 none, 0 of
103,827 both). Paired window, above. **Top 8 buckets** (both arms, 12,722
divergent boards; Δ = change in total since M32):

| bucket | boards | plain total (Δ) | plain /div | PD total (Δ) | PD /div |
| --- | --- | --- | --- | --- | --- |
| Defensive / book / round-1 | 2169 | −2583 (+635) | −1.19 | −1762 (+1201) | −0.81 |
| Constructive / book / opening | 2378 | −2152 (+1205) | −0.90 | −95 (+1930) | −0.04 |
| Constructive / book / round-2 | 1546 | −1883 (+605) | −1.22 | −1985 (+764) | −1.28 |
| Defensive / floor / round-2 | 1028 | −1643 (+158) | −1.60 | −854 (+513) | −0.83 |
| Competitive / book / round-1 | 703 | −1581 (−130) | −2.25 | −1032 (−63) | −1.47 |
| Defensive / floor / round-1 | 687 | −1080 (+462) | −1.57 | −307 (+602) | −0.45 |
| Constructive / book / round-1 | 1099 | −975 (+189) | −0.89 | −742 (+250) | −0.68 |
| Competitive / floor / round-2 | 435 | −726 (+474) | −1.67 | −279 (+705) | −0.64 |

By phase: Defensive −6200 (4610 boards) now leads Constructive −5976 (5726)
and Competitive −4431 (2386). Provenance: book −10241 (8752), floor −4702
(3051). Every top-8 bucket improved except `Competitive / book / round-1`
(−130 / −63, inside its ±323-IMP bucket CI). Opening's PD loss is gone
(−0.04/div): what is left there is plain-only. `Defensive / book / round-1`
is #1 plain, #2 PD; `Constructive / book / round-2` is #1 PD.

**Next-steps items 3/4 re-priced on Tier-S rows** (slicer validated by
reproducing the 2026-09-25 trace's 572 / −305 / −1,144 on the M32 rows):

| slice (Defensive / book / round-1) | M32 n / plain / PD | `c72dd03e` n / plain / PD |
| --- | --- | --- |
| O1 cell: we overcall `1NT` with a 5+ major, 15–17 HCP | 40 / −72 / −150 | 41 / −68 / −137 (BEN bids the major on 39) |
| — the whole `1NT`-overcall node | 107 / −230 / −291 | 109 / −196 / −243 |
| O6: `P → 3x` | 20 / −17 / −36 | 19 / −14 / −39 |
| accountant pool: `P → 2x` suit overcall | 572 / −305 / −1144 | 570 / −174 / −995 |
| — of which vul both | 308 / −272 / −793 | 308 / −177 / −686 |

The O1 cell is unchanged (ceiling ≈ +0.0034 plain / +0.0069 PD per board);
O6 is negligible at Tier S (its −875 came from the 102.4k Tier-F
decomposition). The accountant pool is 7× O1's PD but PD-dominated, so the
O4-vul meta caution (BEN's doubles overprice the lane) still governs it.

**Meta check run 2026-10-12 — the accountant pool is re-filed.** Rescored
from the dumps (`scripts/accountant-pool-meta.py`, both anchors): its PD is
the scorer's synthetic double on our failing 2–3-level partscores (BEN and
BBA both double them at the table ~12%) plus our own constructive overbids
at the other table that first-divergence attribution books to the overcall;
on plain DD the slice is a BBA win and a BEN wash (both −0.0177 ±0.0218),
and the accountant's four-plus trigger never sees its loss. Verdict and
numbers in
[ai-bidder/competitive-accountant.md](ai-bidder/competitive-accountant.md)
§"Session D arm 2"; the slice belongs to §O4-vul, closed.

### M32 Tier-S reanchor: complete (2026-09-14)

The frozen `daa8bf4a` run used the retained seed `1784237746`, eight shards of
1,250 boards per vulnerability, BEN `v0.8.8.4` (`60979359`), and unchanged
stock config SHA-256 `503b026a21bc59a98fbdd6622a3c69152c0b76121e0d0967ed88ee77cf7f92e4`.
Artifacts are in `ab-results/ben-anchor/2026-09-13-daa8bf4a/` (UTC snapshot
date). Completion: **2026-09-14 18:12:41 Taipei** (`10:12:41Z`),
`parallel-exit-status = 0`; all 16 shards' seeds, deals and dealers match the
historical anchor. All 14 initially completed dumps retain their original
SHA-256 hashes (`parallel-preserved.sha256`).

| vulnerability | boards | contract-divergent | plain total IMPs | plain IMPs/board [95% CI] | PD total IMPs | PD IMPs/board [95% CI] |
| --- | --- | --- | --- | --- | --- | --- |
| none | 10,000 | 6,623 (66.23%) | −8,528 | −0.8528 [−0.946, −0.760] | −5,297 | −0.5297 [−0.638, −0.422] |
| both | 10,000 | 6,507 (65.07%) | −12,087 | −1.2087 [−1.328, −1.090] | −9,800 | −0.9800 [−1.117, −0.843] |

Pooled: **−20,615/20,000 = −1.03075 plain** and
**−15,097/20,000 = −0.75485 PD** IMPs/board. Reports:
`score-{none,both}-{plain,pd}.txt`. These are complete direct DD scores of the
stored contracts; the movement since August is a batch result, not an isolated
M32 A/B or a new ship verdict.

**Failure and recovery provenance.** The original runner exited 1 after all
eight nonvulnerable shards and six vulnerable shards. The two missing shards
(`both/shard-0`, seed `1784237746`; `both/shard-6`, seed `1784237752`) both hit
BEN's `PASS` parsing exception after a `5NT -` continuation:
`botbidder.py::get_bid_candidates` applies its existing grand-slam filter to
canonical `PASS`, but `bidding.py::get_level` tried `int("P")`. HTTP 400
aborted generation before either whole-shard dump was written.

The reversible compatibility repair extends the helper's guard to
`if bid in ("P", "PASS", "X", "XX"):`. It preserves all 35 contract-level
results and existing zero-level calls; previously exceptional `PASS` now gets
zero. The actual candidate method failed on both contexts before the repair
and passed afterward, retaining the six-level candidate and suppressing the
grand slam. Both original HTTP requests then returned `6NT`
(`resume-probes.txt`). The run retains `pass-level.patch`, `bidding.py.before`,
`pass-level-repro.py`, and red/green outputs; patched `bidding.py` SHA-256:
`e1df3090df83f4b7cdd7129981f254e8fc73321295098d1312089c642ef49bf6`.
Thus the recovered reference is **BEN v0.8.8.4 + PASS-level compatibility
patch**, with the same config, weights and previously recorded runtime setup.
The original failure record remains intact.

Eight workers completed the two missing seeds with `ben-gen --start-board`:
windows 0/313/626/938, counts 313/313/312/312 per seed. Live checks against a
completed M32 shard matched the old binary, split binary and retained auctions,
including offset 313. `parallel-harness.patch` records this generator-only
change; `parallel-meta.txt` pins both binaries and the BEN runtime. Chunks
were validated and reassembled into full shards in offset order, preserving
seed/index identities; raw chunks remain outside scorer inputs. The final
runner log confirms full historical deal/dealer identity, the 14 preserved
hashes, and frozen binary/config/model checks.

### The first Tier-S bucket ranking (2026-09-16)

The gate failure recorded above — **2,457/105,922 nonvulnerable our-side calls
mismatched (2.32%)**, kept in `decompose.log` — was exactly the suspected
configuration discrepancy: `ben-gen` declares BEN's European minor-transfer
reading through `with_opponents`, while `bba-decompose` bound plain defaults
for any non-BBA label. `bba-decompose` now takes `--european-minors`, derived
from the dump's opponent label (`BEN` → on) and passable as `false` for the
pre-2026-08-13 Tier-F corpus. **Both arms now replay at 100.00%** (0 of 105,922
none, 0 of 104,330 both). No BEN regeneration was needed; the 16 shards under
`ab-results/ben-anchor/2026-09-13-daa8bf4a/{none,both}/` were reused and 7,334
DD tables solved fresh into `dd-cache.json`.

Divergence: **87% auction-divergent / 66% contract-divergent** (none),
**86% / 65%** (both); 4,224 of the contract-divergent boards are
right-siding-only (same contract, different auction).

**Top 8 buckets** (both arms pooled, 13,130 divergent boards):

| bucket | boards | plain total | plain /board | PD total | PD /board |
| --- | --- | --- | --- | --- | --- |
| Constructive / book / opening | 2384 | −3357 | −1.41 | −2025 | −0.85 |
| Defensive / book / round-1 | 2199 | −3218 | −1.46 | −2963 | −1.35 |
| Constructive / book / round-2 | 1574 | −2488 | −1.58 | −2749 | −1.75 |
| Defensive / floor / round-2 | 1076 | −1801 | −1.67 | −1367 | −1.27 |
| Defensive / floor / round-1 | 759 | −1542 | −2.03 | −909 | −1.20 |
| Competitive / book / round-1 | 710 | −1451 | −2.04 | −969 | −1.36 |
| Competitive / floor / round-2 | 586 | −1200 | −2.05 | −984 | −1.68 |
| Constructive / book / round-1 | 1182 | −1164 | −0.98 | −992 | −0.84 |

By phase: Constructive −8192 (5814 boards), Defensive −7604 (4782),
Competitive −4819 (2534).  By provenance: book −13244 (8890), floor −5689
(3369), everything else under −350 each.  By family: round-2 −7971, round-1
−7835, opening −3357, deep −761, balancing −691.

**This is the first Tier-S ranking.** It is not comparable to the Tier-F
2026-08-10 table: different tier, and the bucket columns there were produced
from a different corpus. Full report and rows:
`ab-results/ben-anchor/2026-09-13-daa8bf4a/{report.md,boards.jsonl}`.

**The two PD scorers disagreed — resolved 2026-09-27: `ns_score_bid` ships,
`ns_score_pd` is retired.** `bba-score --score pd` priced PD with
[`ns_score_bid`][], which re-derives the penalty from the double-dummy outcome
(a failing contract doubled, a making one undoubled, whatever `X`/`XX` the
table carried); `bba-decompose` and the A/B harnesses used `ns_score_pd`,
which kept a real double and only upgraded an undoubled failure. Plain DD
agreed to the IMP (−8528 none / −12087 both), so the contracts were identical;
PD did not: **−5297/−9800 (`ns_score_bid`, pooled −0.755) vs −5884/−10578
(`ns_score_pd`, pooled −0.823)**, ≈0.07 IMPs/board — the boards where a
doubled contract made or a redoubled one failed.

*Survey.* The two definitions answer different questions. `ns_score_bid` is
double-dummy **bidding**: both sides double exactly the contracts that fail,
and never the ones that make, so a real double on a making contract is an
opponent's error a double-dummy opponent would never have made and is erased —
the per-deal analogue of `average_ns_par`'s `min(undoubled, doubled)`.
`ns_score_pd` was "the auction as played, plus a perfect doubler's axe on
undoubled failures": a pointwise-severer transform of plain DD, so [PD, plain]
was a strict per-board bracket and the two columns differed by exactly one
thing. jdh8's decision: PD means double-dummy bidding, so **`ns_score_bid`**
— the purer model, and the one `bba-score` had used since the BEN campaign
began. The SD arbiter `ns_score_pd_tricks` now applies the same rule (a table
double on a making contract is erased there too).

*Consequences.* Every BEN Tier-S and Tier-F row in this document was scored
with `bba-score`, so the trail above is already on the shipped definition and
**no number here moves**. The BBA campaign's PD column comes from
`bba-decompose` and so carried `ns_score_pd`; it re-reads at the next
`scripts/anchor.sh` run (expect ≈0.05–0.1 IMPs/board rosier, more where
doubled contracts make). Every A/B PD or SD-PD column dated before 2026-09-27
is on the retired definition; the shift is confined to boards where a doubled
contract made or a redoubled one failed. Under the new rule a knob whose
mechanism is *doubling more* is invisible to PD on both rows, not one-way
([measurement.md](measurement.md) addendum updated); it is still arbitrated on
plain DD. Cross-check on this corpus: `ns_score_pd`'s −5884/−10578 was
reproduced by a rewired `bba-score` before the retirement, so the whole gap is
definitional.

[`ns_score_bid`]: ../src/scoring.rs

**Tier-F calibration trail:**

| date | pons | deals | plain | PD | notes |
| --- | --- | --- | --- | --- | --- |
| 2026-07-17 | `74d783d` | fresh seed `1784294370`, 102.4k/arm | −0.879 none / −1.092 both | −1.122 / −1.519 | Historical first Tier-F result; different deals and a pre-v5 system, so preserve it but do not subtract it from the current Tier-S anchor. |
| 2026-08-11 | `42454d2` | anchor seed `1784237746`, 10k/vul | **−0.295** [−0.379, −0.212] none / **−0.330** [−0.438, −0.222] both; pooled **−0.313** | **−0.292** [−0.392, −0.192] / **−0.367** [−0.495, −0.238]; pooled **−0.329** | Current shipped-v5 same-deal calibration, exactly eight unchanged `21GF/F` servers; divergence 63%/62%. Raw shards and scorer reports: `ab-results/ben-anchor/2026-08-10-tier-f-42454d2/`. |

Against the historical `0d8b755` Tier-S row on the same deals, Tier F minus
Tier S is **+0.703/+0.998 plain** and **+0.545/+0.859 PD** for none/both
(equal-weight pooled **+0.850/+0.702**). This quantifies how much easier the
policy-only reference is at this checkpoint; it does not attribute the delta
to search because the two BEN configurations are separately bid engines, not
paired ON/OFF calls. Tier-F A/B deltas remain directional and Tier S remains
the truth metric.

Cross-checks: the same-era BBA anchor reads −1.68/−1.73 plain, so BEN
measures ≈0.2 harder than BBA — same sign, smaller than the naive chain
(pons−BBA −1.68 plus EPBot−BEN −0.568 ≈ −2.25) predicts; IMP transitivity
is nonlinear across deal streams, which the design doc anticipated. The
vul-both arm is ~0.5 worse than vul-none, the same skew the BBA series
shows.

**Historical spread warning (2026-08-10).** Both anchors compare like with like
(2026-07-17: deterministic floor on both series; 2026-08-10: v5 on both),
and between those dates the BBA gap closed by **1.05** (−1.68 → −0.627
plain) while the BEN gap closed by **0.74**. BEN went from ≈0.2 to ≈0.54
harder than BBA. That is the shape the exploit guard exists to detect: our
floors are distilled from BBA, so "better at BBA" comes cheaper than
"better at bridge", and a widening spread is the price. It is not yet proof
of overfitting — the two series use different deals and different scoring
pipelines, and 0.3 is within what deal-stream nonlinearity has already been
seen to do. Treat it as a live hypothesis for the next re-anchor: if the
spread widens again while BBA keeps improving, the BBA metric has stopped
being a proxy for bridge.

At M32 the plain Tier-S gap is approximately 0.494 IMPs/board larger than the
BBA gap (−1.031 versus −0.537), compared with approximately 0.536 in August.
The spread did not widen in this window; the differing deal streams and
reference runtime caveat still preclude an isolated attribution.

At `c72dd03e` the spread is approximately 0.549 (−0.830 versus the BBA
shipping arm's −0.281 at `7838d8c2`): BBA closed +0.256 in the window, BEN
+0.200 ±0.054 paired. A 0.055 widening is at the edge of the BEN CI and the
deal streams still differ — not yet a signal, but the hypothesis stays live.

## Tier-F distillation probe — how ruly is BEN's policy? (2026-07-18)

The "how many rules to pair BEN" question, measured. Corpus: 30k deals ×
4 vuls = **120k boards / 1.28M decisions** of BEN Tier-F **self-play**
(`ben-gen --self-play`, fleet-sharded, `--first-deal` offsets), fitted with
`probe-brl-book --depth 3`. Per node: box-fit fidelity (what one axis-aligned
(hcp, shape, balanced) box per call reproduces) vs the **expressiveness
ceiling** (exact-tuple majority — the *best possible* such rule).

| node | actor | box-fit | non-Pass | **ceiling** (seen%) | vul-flip |
| --- | --- | --- | --- | --- | --- |
| `(root)` | dealer open | 77.1% | 60.8% | **96.7%** (93.6) | 0.7% |
| `P` | LHO / 2nd | 74.9% | 61.1% | **97.1%** (90.0) | — |
| `- -` | 3rd-seat open | 67.7% | 60.9% | **91.2%** (79.5) | **8.4% [VUL]** |
| `1D` | LHO overcall | 67.3% | 43.2% | **98.1%** (70.7) | — |
| `1C` | LHO overcall | 61.5% | 28.9% | **96.9%** (70.4) | — |
| `1H` | LHO overcall | 70.5% | 49.3% | **96.4%** (62.5) | — |
| `1S` | LHO overcall | 71.9% | 15.4% | **97.2%** (59.9) | — |
| `1NT` | LHO overcall | 84.3% | 19.2% | **98.7%** (55.9) | — |
| `1D -` | responder | 87.3% | 89.3% | **100%** (60.1) | — |
| `1C -` | responder | 88.6% | 88.9% | **99.2%** (56.1) | — |

**Verdict — the policy is ~95%+ rule-expressible; the gap to BEN is search,
not rules.**

1. **Every high-mass node's ceiling is 91–100%.** BEN's Tier-F call is a
   function of (HCP, suit lengths, vul) — the info a rule table already
   carries. This confirms Open Question #2 for the *policy*: BEN's constructive
   + competitive-**entry** decisions are ruly, not search-judgment. The
   search-judgment residual lives in Tier S (below), which this corpus omits
   by design (Tier F has no DD).
2. **The box-fit lagging the ceiling (61–88% vs 91–100%) is fitter weakness,
   not non-ruliness.** One axis-aligned box per call under-fits overlapping /
   relative calls (root 1NT/2NT boxes lose to suit boxes → recall 0%). pons's
   real `Rules` (weighted, ordered, relative constraints) sit strictly above
   this fitter, so the floor can approach the ceiling with an authoring budget
   on the order of what it already spends.
3. **BEN is a human 2/1, the opposite of brl.** Opening rate is **monotone**
   in HCP (0.8 / 10.3 / 30 / 100 / 100% by band; brl was *anti*-monotone) and
   constructive vul-flip is **0.7%** (brl root 16.6%). Vul-conditioning shows
   up only where humans do it — 3rd-seat opens (`- -` 8.4%), balancing,
   preempts — and even there it is *the vul feature itself*: `- -`'s ceiling
   rises 91.2% → **96.1% once vul joins the tuple**. A rule with a vul term
   captures it.
4. **`--first-deal` shard flag** added to `ben-gen` so fleet shards keep
   globally-unique `deal` ids (the probe pairs vul-flips and splits
   train/test by `deal`). Corpus schema is `probe-brl-book`'s exact JSONL —
   zero fitter changes.

**Self-play under-samples deep competition** — BEN-vs-BEN plays the same sound
2/1, so random deals are mostly *uncontested* (one side has the values, the
other passes). Competitive **entry** (LHO's first call over an opening) is
well-sampled and ruly; deep **contested continuations** fall below the fit
floor. Fixed with a second, **contested-biased** corpus (below), *not* the
pons-vs-BEN corpus first mooted here — the under-sampling is a *deal* problem
(lopsided hands), not a system-pairing one, and biasing deals keeps every call
pure BEN (faithful to BEN's own competitive system, zero fitter change). A
pons-vs-BEN corpus would instead measure how BEN *reacts to a foreign system*
(an exploit question) and confound ruliness with BEN mis-modelling us.

### Contested extension — does ruliness hold in competition? (2026-07-19)

Second corpus: 36k deals ×4 vul = **144k boards** of BEN Tier-F self-play with
`ben-gen --self-play --contested` (keeps only two-way-competitive deals —
both sides an 8+ fit and ≥14 HCP; ~65% accept). This ~doubled the overcall
rate (East contests **40.6%** of North's openings, 20.1% of boards, vs ~10%
random) and the two-sided-contested decision mass to **691,859** (47% of all
decisions).

**Verdict: yes — the ceiling stays 92–100% into genuinely contested nodes.**

| contested node | actor | rows | ceiling (seen%) |
| --- | --- | --- | --- |
| `1C 1D` | advancer | 1907 | **97.5%** (33) |
| `1D 1S` | advancer | 1897 | **97.1%** (28) |
| `1C 1S` | advancer | 1746 | **100%** (28) |
| `1D 1H` | advancer | 1657 | **95.7%** (25) |
| `- 1D 1S` | advancer | 1335 | **100%** (26) |
| `1S (X)` | advancer | 1023 | **100%** (18) |

All 12 fitted two-sided nodes: ceiling **median 100%, min 92.3%** — the same
ruliness the constructive + entry nodes showed. So **the −1.9 gap to BEN is
search, not competitive rules** — confirmed now *inside* the auction, not just
at the openings.

Two honest caveats: (1) coverage is thin (seen ~25% at these depths, down from
55–74% at entry) — the exact-tuple ceiling proves ruliness on *seen* shapes,
but the tail needs a **generalizing** rule (pons's parametric floor), not a
lookup. (2) Even contested-biased self-play spreads the deep tree across
**101,776** distinct nodes (top node only 1907 rows), so distilling the *full*
competitive tree by frequency is impractical past depth ~3 — but the ruliness
*verdict* is established and holds. Probes:
`ab-results` scratch → `probe-contested-d4{,-m1000}.md`.

## Re-audit the book against the stronger floor (opened 2026-07-20)

The floor got better; the book never got re-examined. Where a node is cruder
than the floor it shadows, it is now a *net negative* — the iron rule says a
node with finite mass shadows the floor, so the book keeps winning arguments it
should be losing.

**Which floor got better depends on the book, and this splits the audit in two.**
`with_floor` ([american.rs](../src/bidding/american.rs)) attaches the
BBA-distilled net to the `competitive` and `defensive` books only; the
`constructive` book is floored by the deterministic `instinct()` ladder, by
design — the learned floors are trained on contested auctions, so the natural
milestone bidder is the right answer for uncontested sequences. So:

- **Constructive pass (this one).** The relevant improvement is *not* the net
  swap — it is that `instinct()` itself has gained heavily since these nodes were
  authored: the settle floor, M6.4 slam RKCB and control reading, the fit-sum
  game gate, `points` as rule-of-N+8, and now `set_two_over_one_force`. Nodes
  written against the *old* ladder are the suspects.
- **Contested pass (separate, later).** `competition.rs` / `defense.rs` nodes are
  the ones that genuinely now shadow the distilled net (+0.11/+0.25 vs BBA).
  Different premise, different candidate list; do it after the constructive pass
  lands.

**First data point — the 2/1 game backstop, retired.** Three rules (4♥/4♠ with
support, else an unconditional 3NT) answering every game-forcing continuation
the authored rounds miss. Deleting it, paired with the new
`set_two_over_one_force`, measures **plain +0.0117/+0.0142, PD +0.0132/+0.0160**
IMPs/board NV/vul vs BBA (409,600×2, all CI>0, fires 0.57%,
`scripts/ab-game-backstop.sh`). One node, comparable to a headline engine knob.

**Two lessons for the sweep.**

1. *Deleting a node also deletes whatever invariant it held by omission.* The
   backstop was the only thing enforcing "a 2/1 auction cannot die below game"
   off-book. Deletion alone measured just +0.005 because the floor then
   abandoned partner's 2/1 on **24%** of the boards it touched; restoring the
   force as a floor *rule* took that to 0% and more than doubled the gain. So:
   trace the divergent boards even on a win, and ask what property the node was
   quietly maintaining.
2. *Crude nodes can also break the sampler.* A deliberately **partial** table
   leaves every unnamed call at −∞ while its unconditional rule keeps the node's
   best finite, so the replay gate's all-−∞ escape hatch cannot fire and it
   rejects **every** hand. `probe-replay-yield` reports that as a flat 0% fill.
   Any node found that way is a deletion candidate on sight — *after* the
   reachability check below.

**A flat 0% has two causes, and only one is a bug** (learned running the sweep,
2026-07-20). The gate replays partner's *earlier* calls, so a 0% says "no hand
we could hold bids this auction". That is a defect only when our own system can
in fact produce the auction:

- **Infeasible** — the auction is reachable and some node still pins the call at
  −∞ (the game backstop). Real bug, delete the node.
- **Unreachable** — our system simply never makes that call, so the −∞ is
  correct and the auction never arises in play. Screen artifact, change nothing.

Worked example of the second: `1♦ - 1♠ - 1NT - 2NT` and `1♦ - 1♠ - 1NT - 2♣ - 3♠` both read
0%, but `xyz_responder` ([xyz.rs](../src/bidding/american/xyz.rs)) names only
2♣/2♦/2M/Pass — under XYZ every invite goes through the relay, so responder's
natural 2NT and the 3M jump are deliberately unbid. Both keys belong to NMF
(`set_new_minor_forcing`, default off), which is not registered. So: before
acting on a 0%, ask whether *our side* bids that call at that node. `probe-replay-yield`
carries both auctions as the standing example.

**Method.** Rank shadowing nodes by fired-rate, A/B-delete the crudest. Fast
no-DD-heavy pre-check: `ab-major-continuations` (solves only the divergent
subset — 200k boards in seconds); real-routing verdict via `bba-gen`. Candidate
sources: other `Fallback::classify` backstops, and any auction
`probe-replay-yield` reports at 0%.

**Constructive candidate list (2026-07-20).** The signature is the backstop's:
few rules, at least one unconditional `hcp(0..)` / `points(0..)`, no shape / fit /
keycard term, depth ≥ 3. Ranked crudest-first.

| # | Node | Depth | Shape | Knob |
| --- | --- | --- | --- | --- |
| 1 | `game_force.rs` `opener_third_agree` | 4 | 4NT on `points(15..)`, else unconditional 3NT + 5x | `set_second_suit_agreement` (on; shipped on only **+0.0012/+0.0014** vs the *old* floor) |
| 2 | `game_force.rs` `opener_third` | 4 | 4NT on `points(15..)`, else unconditional 4M | none |
| 3 | `xyz.rs` + `nmf.rs` `accept_or_decline` (two independent copies) | 4–6 | `points(14..)` else unconditional `Pass`, registered 4–6× per prefix | none |
| 4 | `nmf.rs` `placement_over_support` / `placement_no_fit`, `maxed` branches | 5 | a *single* unconditional rule — every other call −∞ | none |
| 5 | `weak_twos.rs` `asker_after_max_major` | 3 | one unconditional 4M; no slam path after a maximum Ogust answer | none |
| 6 | `strong_two.rs` `opener_after_*_raise` | 4 | bare `hcp(27..)` / `hcp(28..)` trigger, else unconditional 4M / 5m | none |
| 7 | `notrump/minor_transfers.rs` `pass_out` | 4 | one unconditional `Pass`; the docstring self-declares it exists only to override the floor. **Phase 0b census 2026-08-16**: it is a genuine floor workaround, but the corrected predicate could not retire it under the then-shipped `Alerted` scope — its `hcp(..8)` sits on an *unalerted* rule, so nothing projected. **Settled 2026-08-17, after `ReadingScope::All` shipped: both sites stay.** Probed with the two `rows_of(… pass_out())` sites removed, `1NT - 2NT - 3♣ - 3♦ -` falls to the root fallback and the floor offers `P` alone (that node is redundant), but `1NT - 2♠ - 2NT - 3♣ -` blasts `4♣` 1.200 over `P` 0.000 on every hand — its support-raise never reads the `points 0..9` cap. Deleting the redundant one alone is queued as **N8** in [one-notrump-competitive.md](one-notrump-competitive.md#package-queue--open-work-ranked-by-the-census); the twin's repair is the floor-side settle rail | none |

*Excluded deliberately:* `slam.rs`'s asker continuations and the relay
completions (`xyz_completion`, `complete_texas`, …). Their unconditional rules
are convention correctness — `slam.rs` documents that they exist so no node's
only finite logits are *illegal* calls — so there is no bidding-quality upside,
even though each is a replay-starvation site for any off-convention call.

*Exhausted:* `Fallback::classify` backstops. Of the ~20 `fallback_all_seats`
sites in the American book exactly two carried an open-ended `Undisturbed`
guard, and both were the retired backstop. Every remaining candidate is an
authored node, not a fallback.

**Screen result (`probe-replay-yield`, 2026-07-20): no free deletion.** Every
*reachable* candidate fills its replay gate — #1 100%, #2 100%, #3 (the XYZ
copy) 100%, #5 80%, #6 100%, #7 100%. The only two 0% fills are the unreachable
NMF keys above. So no candidate repeats the backstop's sampler pathology; the
remaining case against them is bidding quality alone.

### Reach first: measure how often a node is *entered* (2026-07-20)

`probe-node-reach` (new) bids uncontested self-play deals and counts auctions
passing through each candidate key. 400,000 deals, seed 1784484329:

| Key | Reach |
| --- | --- |
| yardstick — `1♠ - 2♣`, the retired backstop's anchor | **0.5975%** |
| #3 `xyz accept_or_decline` | **0.1143%** |
| #5 `asker_after_max_major` | 0.0560% |
| #2 `opener_third` | 0.0488% |
| #7 `pass_out` | 0.0385% |
| #6 `opener_after_spades_raise` | 0.0367% |
| #1 `opener_third_agree` | 0.0192% |

This is the ranking key, and it does **not** correlate with crudeness: the
single crudest table (#1, two rules on a raw point count) is the *least*
reached, and the most-reached (#3) turned out to be the most valuable node in
the set. Run this before ranking anything by how the rules look.

### Verdict: nothing ships, all three nodes stand (2026-07-20)

`ab-major-continuations`, **2,000,000 boards per arm per vulnerability**, seed
1784484826, both scorers. (The first pass ran 200k and read all three as
washes — at 0.05% fire that is ~90 divergent boards against a CI of ±1.5
IMPs/div, i.e. no information. Ten times the sample separated them; the extra
cost is near-zero because this harness DD-solves only the divergent subset.)

| Candidate | Divergent | plain /div NV/vul | PD /div NV/vul | Verdict |
| --- | --- | --- | --- | --- |
| #3 `xyz_invite_judgment` deleted | 15,041 (**0.75%**) | **−1.145 / −2.333** | **−0.466 / −1.406** | **keep**, decisively |
| #1 `second_suit_agreement` deleted | 704 (0.04%) | **−2.777 / −3.351** | **−2.749 / −3.328** | **keep** |
| #2 `opener_third` deleted | 971 (0.05%) | **+0.437 / +0.527** | **+0.524 / +0.637** | measures positive, **not shipped** — see below, the gain was a starved reading |

**#2 measures positive and is still rejected.** +0.0002/+0.0003 plain and
+0.0003/+0.0003 IMPs/board NV/vul, the same sign on all four arms; polarity
re-verified by running the restore arm, which reproduces the mirror image
exactly (−424 IMPs, −0.437/div, the same 971 divergent boards). The default was
flipped to off — and then flipped back, because two integration tests
(`opener_third_keycard_ask`) failed and pointed at a capability the measurement
does not price:

```text
1♠ - 2♣ - 2♦ - 3♠ -, opener holds:
  AQJ52.A2.KQJ4.92   (17 HCP)  ->  4♠
  AKQJ2.AKQ.AQJ4.9   (26 HCP)  ->  4♠
```

With the node deleted the floor **never asks keycards at this node at all** — it
signs off in `4M` on a 26-count opposite a game-forcing two-over-one, so slam is
unreachable there. That is the backstop lesson repeating: deleting a node
deletes the invariant it held by omission, and the invariant here is "opener can
still try for slam". A +0.0003 IMPs/board gain does not buy a total capability
loss, however consistent its sign.

### #2 resolved: the node was innocent, the *reading* was starved (2026-07-20)

The resumable design above — delete the node and teach `instinct()` a
controls-based ask — rested on a diagnosis that turned out to be wrong. The
floor is not incapable of asking here: bare `instinct()` bids 4NT on a 17-count
and jumps to 7♠ on 26. What fails is one link upstream, and every link in it is
individually correct:

```text
the 2/1 response carries .alert(GAME_FORCE)
  -> the inference walk suppresses its natural reading (suppressed = 0b100)
  -> and defers to the authoring rule's projection
  -> the rule gates on points(13..), the rule-of-N+8 scale
  -> which soundly projects to NO high-card floor
     (a 13-point hand can be an eight-count with a six-card suit)
  -> partner reads as ZERO points through an established game force
  -> slam entry needs 29; opener's 26 + 0 never reaches it -> sign off in game
```

The projection *should* refuse to invent high cards from a shape-inflated scale.
The defect is that alert-suppression removed a reading and nothing replaced it —
the iron rule about unread artificial calls, in a form worth naming: the call
*has* a reading, it is just vacuous on the axis the gate needs.

The fix is `set_two_over_one_slam_strength` (~15 lines,
[instinct.rs](../src/bidding/instinct.rs)): floor partner's shown minimum at the
promised 13 when *partner* made the two-over-one. Crucially it is **not
node-local** — it unblocks slam entry on every 2/1 auction the floor reaches.

`scripts/two-over-one-slam-strength-ab.sh`, three arms, 409,600 boards per arm
per vulnerability, seed base 1784487161, vs BBA:

| Comparison | plain /bd NV/vul | PD /bd NV/vul | fired |
| --- | --- | --- | --- |
| strength vs base | **+0.0032 / +0.0042** | **+0.0031 / +0.0041** | 0.08% / 0.09% |
| rail (strength + #2 deleted) vs strength | +0.0003 / +0.0004 | +0.0003 / +0.0005 | 0.03% |

All four `strength` cells clear their CI (±0.0009 to ±0.0011) at +3.8/+4.8
IMPs/fired; **shipped default-on**. The rail column closes #2: once the floor
can *see*, deleting the node adds nothing distinguishable from zero. The node
stands, and its earlier +0.437/div is explained — the deletion was accidentally
routing around a starved gate, at a fraction of the value of unstarving it.

**Two lessons, both about harnesses rather than bridge.**

1. *`ab-major-continuations` measures against a stripped baseline.* Its
   `set_knobs` drives every knob to off on **both** arms, including shipped-on
   ones, so arm 0 is not the shipped system. This knob read **0 divergent in 2M
   boards** there and +0.003/+0.004 IMPs/board against real routing. Use
   `bba-gen` whenever a treatment interacts with a shipped-on knob; the header
   of that example now says so.
2. *A knob whose arms agree to the last IMP is dead, not neutral.* Four 2M-board
   runs were spent before noticing — the knob is read at *classify* time and was
   set only on the main thread, so the rayon workers never saw it. The tell was
   there at run one: an identical IMP total, not a small one.

**#1 and #3 are vindicated** — both nodes beat the floor, #3 by a wide margin at
15× the fire rate of anything else in the sweep. #5–#7 stay unmeasured but are
now *lower*-reach than #2, whose entire measured effect is +0.0003 IMPs/board;
they cannot pay for a run either way.

**The transferable lessons.**

1. *Rank by reach, not by crudeness.* The backstop paid because it was an
   open-ended `Fallback` standing in for a whole subtree; crudeness of the rules
   predicted nothing. This sweep was ordered by crudeness and got its ranking
   backwards — #3, dismissed on appearance, was the highest-reach node and the
   most valuable. `probe-node-reach` costs seconds; run it first.
2. *A wash at 90 divergent boards is not a wash, it is an absence of data.*
   Three candidates read "no effect" at 200k and separated cleanly into a win, a
   loss and a rout at 2M. Where the harness only solves divergent boards, buy
   the sample before drawing the conclusion.
3. *Crude-but-rare is worth nothing, but crude-and-common can still be right.*
   #3 is two rules on a raw point count — exactly the signature this sweep was
   hunting — and deleting it costs 0.0175 IMPs/board vulnerable. A simple rule
   at a common node can beat a general floor; the signature is a search hint,
   never a verdict.
4. *Run the unit tests before believing a positive A/B.* #2's deletion measured
   positive on all four arms and was briefly shipped; the integration tests
   caught that the floor cannot ask keycards there at all. The A/B answers "is
   the average better", never "what capability did I just remove" — that is what
   the pinned auctions in `tests/` are for, and a failing one after a deletion
   is evidence, not a chore.

## Success criteria

1. **Phase 0/1 (near-term)**: the calibration reproduces BBA's Table 1 in
   sign and ballpark; a measured pons-vs-BEN anchor exists with CI, retiring
   the chained estimate; a ranked BEN bucket table exists next to the BBA
   one.
2. **Campaign metric**: pooled plain/PD IMPs/board vs BEN Tier S, tracked in
   this doc per re-anchor exactly as bba-gap-campaign.md tracks its metric.
3. **The claim**: "pons is the strongest open-source bidder" is re-evaluated
   when the anchor reaches parity vs BEN — with the honest footnote that brl
   (+1.24 vs WBridge5, non-human system) sits above BEN on the public
   ladder, and a Blue Chip TM would let us measure against the rest of
   Table 1 directly.

## Open questions at design time

1. All five ben-gen validation unknowns (tag dialect, RSS, 21GF config
   contents, Linux BBA-consult path, EPBot vintage) — resolved in Phase 0.
2. Does the BBA bucket ranking transfer to BEN, or does search-judgment
   dominate? — Phase 1's decompose answers this; it decides whether Phase 2
   leans book-authoring or search.
3. How big is the Tier F↔S gap, and is it stable enough to trust Tier-F
   ship verdicts? — Phase 1 measures it once, re-checked whenever Tier-F
   ships stop moving the Tier-S anchor.
4. ~~Where does the measured anchor land vs the chained ≈2.1?~~ —
   ANSWERED (first anchor): −1.906 plain pooled, slightly inside the chain
   (≈2.1 from the survey; ≈2.25 chaining our own calibration onto the BBA
   anchor). Sign and ballpark agree; the shortfall is ordinary IMP
   nonlinearity across protocols, not a transitivity anomaly.
