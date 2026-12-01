# The AI instinct bidder

> **Frozen 2026-12-02.** pons has opted out of ML
> ([../ml-opt-out.md](../ml-opt-out.md)). The nets described here still ship
> but will not be developed further: no retraining and no new milestones. This
> directory records how they were built and how to read them; it is not a plan.

> Originally (2026-06) a design effort; much of it has since shipped. The
> crate's default floor **is** a learned net — the BBA-distilled configured
> v6 net retrained on honest authored readings since 2026-08-18
> ([`../authored-reading-handoff.md`](../authored-reading-handoff.md)) — and the
> sampler, evaluator net, and DSL compiler are live. The M32 rollout-relabelled
> weights shipped on 2026-09-13 ([`logit-calibration.md`](logit-calibration.md#6-ledger)).
> Milestone status is in
> [`plan.md`](plan.md); this file and `01`–`04` keep the original design and
> the ML glossary. Where execution diverged from the plan (notably the
> distillation teacher — see the glossary row), the shipped record wins.

## The dream

Replace the deterministic [instinct floor](../../src/bidding/instinct.rs) — the
hand-built `Rules` ladder that answers every off-book auction — with a learned
model, in two cooperating halves:

1. **A description language model (Component A).** Each call in a system has a
   *meaning* in words ("15–17 balanced", "natural game-forcing, 5+ hearts",
   "takeout"). This half turns those meanings into something the machine can
   use — first as a *compiler* (English meaning → `Constraint`), later as a
   *runtime encoder* (the meaning of each prior call becomes context the policy
   reads, so one model can bid any system from its written notes).

2. **A hand→call policy net (Component B).** Given a hand and an auction, emit
   `Logits` over all 38 calls — exactly the floor's current job, exactly the
   floor's current output type. Learned, not hand-written.

## Why this codebase is unusually ready for it

- **The output is already an ML interface.** [`Logits`](../../src/bidding/array.rs)
  is "log odds … useful for machine learning" with `softmax` built in. A learned
  policy is a drop-in [`Classifier`](../../src/bidding/trie.rs) / `Bidder` — same
  signature, same 38-way output. The seam exists today.
- **The self-improvement engine is half-built.**
  [`Inferences`](../../src/bidding/inference.rs) (per-player shown shape and
  strength, read from the calls) is explicit groundwork for *constrained
  sampling*: deal layouts consistent with an auction. Sampling + double-dummy
  cardplay → expected value is the training signal that lets a policy *exceed*
  the books rather than merely copy them.
- **The descriptions don't exist as data yet.** They live as Rust doc comments
  and constraint code. [`Rules::explain`](../../src/bidding/rules.rs) (the
  winning rule per call) is the hook toward generating them; the corpus is
  Component A's prerequisite.

## Decisions taken (2026-06-13)

| Fork | Choice | Consequence |
|------|--------|-------------|
| Policy training signal | **Distill, then search** | Phase 1 clones the current 2/1 system for a fast, measurable drop-in floor; Phase 2 adds constrained-sampling + double-dummy search to beat the teacher. |
| Description LM role | **Both, sequenced** | An *authoring compiler* (English → `Constraint`) first; a *runtime meaning-encoder* later. |
| Where the model runs | **Offline train, distill to Rust** | Training happens off-crate with a real toolchain; only a distilled artifact (small weights, or an expanded table) ships, evaluated by a dependency-light forward pass. `pons` stays lean. |

## The one fact that makes "distill to Rust" the right call

**Training is hard; inference is arithmetic.** Finding the weights needs autodiff
and a real toolchain (PyTorch / JAX / `burn` / `candle`), which stays **outside**
the crate; *using* them is a few matmuls and one nonlinearity (`σ(W·x + b)`) —
hand-writable in Rust, no heavy dependency — so only a small weights artifact and
a forward pass ship **inside**, returning the same 38-entry `Logits` the floor
does now. (Glossary below: *Training*, *Forward pass*.)

## ML, in terms you already own

You are strong in **bridge, math, and low-level programming** and new to ML.
This glossary maps each ML idea to one of those. Every design doc here uses
these framings.

| ML term | What it actually is |
|---------|---------------------|
| Neural network | A parameterized function `f_θ : ℝⁿ → ℝᵐ`. A function with numeric knobs `θ`. Nothing more mysterious. |
| Layer | An affine map then an elementwise nonlinearity: `x ↦ σ(W·x + b)`. `W` a matrix, `b` a vector, `σ` e.g. `ReLU(t)=max(0,t)`. |
| Weights / parameters | The numbers in the `W`s and `b`s. Found by training, frozen at inference. |
| Forward pass / inference | Evaluate `f_θ`: matmuls + `σ`. Pure arithmetic; hand-writable in Rust. |
| Training | Pick `θ` to minimize a scalar loss `L(θ)` by gradient descent: `θ ← θ − η·∇L`. Needs autodiff to get `∇L`. The only part needing a toolchain. |
| Loss | A scalar "how wrong". For classification, cross-entropy. |
| Softmax | `pᵢ = e^{zᵢ} / Σⱼ e^{zⱼ}`. Logits → probabilities. **You already have this** (`Logits::softmax`). |
| Cross-entropy / KL | A distance between two distributions: `H(p,q) = −Σ pᵢ log qᵢ`; `KL(p‖q)=Σ pᵢ log(pᵢ/qᵢ)`. Distillation minimizes it. |
| Logits | Pre-softmax log-odds scores. **Exactly your `Logits` type.** |
| Embedding | A lookup table: discrete token → trainable vector in `ℝᵈ`. Like `encode_call` in `array.rs`, but the cell holds a learned vector, not a count. |
| Tokenization | Splitting text into discrete units that index the embedding table. |
| Attention (transformer) | For each position, a weighted average of all positions' vectors; the weights are `softmax` of learned dot-products. A differentiable, content-addressable lookup. |
| Deep Sets / equivariance | If the input is a set (the 4 suits are exchangeable), apply one shared per-element function, then pool (sum/mean). Bakes the symmetry into the architecture. |
| CNN | A small filter slid across positions; assumes *translation invariance*. Bad fit for card ranks (an Ace is not "a Two shifted up"). |
| Distillation | Train a fast "student" to copy a "teacher"'s output distribution. As designed the teacher was `american_instinct()` (never the net-floored `american()`, which would be circular). Shipped floors began using the external **BBA/EPBot oracle**'s one-hot labels on 2026-07-19 (`dump-teacher --teacher bba`; see [`bba-floor.md`](bba-floor.md)); M32 replaces 460,341 of those labels with rollout-selected calls ([logit-calibration.md §6](logit-calibration.md#6-ledger)). |
| Policy | A function: state → distribution over actions. **Your floor is already a (deterministic) policy.** The net is a learned one. |
| Policy improvement / search | Use a slow accurate evaluator (DD over sampled layouts) to score each candidate call, then nudge the policy toward the higher-EV one. Iterate. Run it **at training time** (to make targets) *and* **at play time** (net+search beats the raw net). |
| Prior policy | The cheap policy (the net's softmax) used to *propose* which calls are worth evaluating — search only the top-`k`. "Net proposes, search disposes." |
| Rollout | Play the auction out to a contract under the current policy, then score that contract double-dummy on one sampled layout. Average rollouts → a call's EV. |
| Test-time / inference-time search | Running the policy-improvement operator *at the table*, not only during training. The reason a slow, gated "thinking" bidder beats the fast one-matmul floor. |
| Self-play | The system generates its own training auctions by bidding against itself, scored by the evaluator. |
| Temperature / calibration | Divide logits by one scalar `T` before softmax. A book rung is *precedence*, not odds (adjacent rungs sit 0.05-0.5 nat apart; the "~3-nat gap" is three sites). M32's `T = 1.0914695` is fitted on held-out **unmasked** logits and remains diagnostic; a legal-set fit and temperature consumption are deferred. See [logit-calibration.md](logit-calibration.md). |
| Overfitting / generalization | Memorizing noise vs learning signal. Held-out boards measure the difference. |

## Document map

- [`01-foundations.md`](01-foundations.md) — invariants the model must honor, the
  success metric, and how a hand + auction + the descriptions become numbers
  (the representation).
- [`02-policy-net.md`](02-policy-net.md) — Component B: an ML primer, the network
  architecture, and the distill-then-search training plan.
- [`03-description-lm.md`](03-description-lm.md) — Component A: the corpus, the
  authoring compiler, and the later runtime meaning-encoder.
- [`04-integration-and-eval.md`](04-integration-and-eval.md) — how the distilled
  model runs inside `pons`, and how every milestone is measured on the existing
  A/B IMPs harness.
- [`plan.md`](plan.md) — the phased roadmap: small, well-specified, individually
  measurable chunks.

The ledgers that grew alongside the design (the shipped reality lives there):
[`bba-floor.md`](bba-floor.md), [`configured-net.md`](configured-net.md),
[`card-manifold.md`](card-manifold.md) (the compact-config v5 history),
[`evaluator-net.md`](evaluator-net.md),
[`competitive-accountant.md`](competitive-accountant.md) (the contested 5-level
gate; evidence in [`doubling-calibration.md`](doubling-calibration.md)),
[`new-suit-veto.md`](new-suit-veto.md) (the phantom-suit rail — the shell's
second demotion-only stage, measured and refuted),
[`logit-calibration.md`](logit-calibration.md) (what a book logit is, where
the odds come from; its next step is argued in
[`logit-calibration-session4-handoff.md`](logit-calibration-session4-handoff.md)),
[`sampled-projection.md`](sampled-projection.md),
[`dsl-spec.md`](dsl-spec.md), [`21gf-ledger.md`](21gf-ledger.md), plus the
BBA reverse-engineering notes (`bba-*.md`). Closed campaigns are in
[`archive/`](archive/).
</content>
</invoke>

### Routing by task

Moved here from the `CLAUDE.md` routing table on 2026-11-11.

| Task | Read first |
| --- | --- |
| Retraining the floor after a feature bump, or reusing the M32 labels | [features-v8.md](features-v8.md), [features-v9.md](features-v9.md) — the zero-layout re-walk, the splice key, `scripts/feature-retrain.sh` |
| Any retrain that must ship — why the M32 K = 8 beat every reseed of its recipe, and the BBA-relabel K = 8 that replaced it | [../reseed-gap-handoff.md](../reseed-gap-handoff.md) — the unshuffled stem order, the 2 × 2 over data order and seeds |
| Retraining without a dump or relabel — seeds, ensembles, trainer flags | [../archive/floor-sweep.md](../archive/floor-sweep.md) — **closed 2026-09-30**; its closed axes are not retried. Parked big ideas: [../next-steps.md](../next-steps.md#parked-big-ideas) |
| A knob A/B moves the floor's regime input, or a floor swap needs its siblings moved | [card-manifold.md](card-manifold.md) — the regime input reads `Agreements`, not card rows; the sibling-factory rule |
| The contested 5-level decision (P(double), q) | [competitive-accountant.md](competitive-accountant.md), calibration in [doubling-calibration.md](doubling-calibration.md) |
| Whether the chooser (net, accountants, collar) ports to another book; a second or third compiled domain | [../portable-judgement.md](../portable-judgement.md) — channel census, the train × serve table, phases 0–4 |
