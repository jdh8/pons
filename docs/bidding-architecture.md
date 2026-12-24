# The bidding architecture

Orientation for `src/bidding`: the layers, the resolution order, and the
invariants that keep the system sound. Symbols are named so you can `grep` them;
line numbers drift, names don't. The end-to-end procedure for adding a
convention is the `author-convention` skill; measurement is
[measurement.md](measurement.md).

## The layer cake

```text
auction + hand
  → Partnership          (book.rs — one seat's view; routes by Phase to a book)
  → book Trie       (trie.rs — authored nodes keyed by auction suffix)
  →   Rules         (rules.rs — weighted, constraint-gated rule tables)
  → floor chain     (fallback.rs — when no node claims the hand)
  →   instinct()    (instinct.rs — keyless natural-action ladder)
  →   learned floor  (neural_floor.rs — the configured BBA-distilled net,
                       which reads both partnerships' convention cards)
```

- **The learned floor is frozen and scheduled for removal** (2026-12-02,
  [ml-opt-out.md](ml-opt-out.md)). It remains in use until the deterministic
  ladder reaches non-inferiority; do not build on it.
- **Books** (`book.rs`): `Constructive`, `Competitive`, `Defensive` tries per
  side, bundled into `System`; `Partnership` is one seat's runtime view
  (`classify_with_provenance`, `infer`). `Phase::of` is the single routing
  point deciding which book an auction belongs to. `System::bind` binds the
  books into a `Partnership`. There is no whole-system identity label (`Family`
  was deleted in 0.11): a system announces itself through its calls' own
  alerts and readings, and defense dispatch against a future non-natural
  book belongs in reading-gated rules, not a label argument.
- **System factories** (`american.rs`): `american()` is the shipped 2/1
  system. The other three vary exactly one axis: `american_book()` is the
  authored books with no floor, `american_floor()` the floor with no book, and
  `american_instinct()` the books over the deterministic ladder instead of the
  net. The private `with_floor` is where floors attach.
- **What the authored book is worth**: `american` − `american_floor`, 204800
  boards/vul vs the BBA reference (2026-08-06, `scripts/ab-book-value.sh`, seed
  base 1785947357, both arms on the configured v4 floor), is **+0.3049 ±0.0174
  plain / +0.5470 ±0.0212 PD** NV and **+0.4509 ±0.0224 plain / +0.7994 ±0.0271
  PD** vul. Auctions diverge on 49% of boards, so the book earns ≈+0.6 plain /
  ≈+1.4 PD IMPs per board it actually touches. Read it as the book's *total*
  contribution: an empty book also stops projecting into `Inferences`, so the
  net's `features_v4` inference block collapses to unknown, and the gap is the
  book as authored calls **and** as disclosure.

  **The gap grew where a stronger floor was predicted to shrink it**, and
  entirely in PD: against the v3-floor run (2026-07-20, `7b0b51d`) plain moved
  +0.29 → +0.30 NV and +0.37 → +0.45 vul, while PD moved +0.23 → **+0.55** and
  +0.27 → **+0.80**. So the floor swap's PD gain — gate 1's +0.53/+0.54 — is
  roughly the *same size* as the growth in this gap, which is what you would see
  if the configured net's PD gain accrues **only where an authored book sits
  above it**. Two co-explanations are not separated by this run: the fortnight of
  conventions shipped in between were themselves mostly plain-wash/PD-win, and
  `american_floor` now hands the net a card describing agreements it has no book
  to play, which can only widen the gap. Separating them needs an
  instinct-floored no-book arm, which is not currently a factory — the shipped
  reading is "the book is worth more under the configured floor, mechanism
  unattributed."

## Resolution and shadowing — the invariants

- `Trie::classify_floored` consults the exact node first and falls through to
  the fallback chain (ultimately the floor) only when the node yields **no
  mass** for the hand (all rules score −∞). A node that gives the hand any
  finite logit — including a `Pass, 0.0, hcp(0..)` catch-all — **shadows the
  floor completely** for every deeper auction resolving to it.  Only a
  *legal* call counts: `rows.rs` drops, while lowering an exact table, every
  rule its auction forbids (`Rules::legal_after`) and every key no legal
  auction reaches, and an emptied table is not inserted.  Before 2026-11-18 an
  illegal finite rule kept the node and the driver passed for want of a legal
  call (`1♠ - 2♥ - 3♥`, a passed game force).  Guarded tables and rebases
  answer auctions other than their key, so the filter cannot see them; the
  census says nothing is left there (2026-11-18: no answer without a legal
  call in 400,000 self-play deals, nor on 409,600 BBA anchor boards at
  `b13dd9fe` in either arm; `probe-illegal-mass`, `bba-decompose
  --illegal-mass`).  What a rebase still does is answer with no mass at all,
  which reads as Pass: 1,043 decisions per 400,000 self-play deals and 163 on
  the BBA boards, nearly all after a Stayman answer or a transfer completion
  with the opponents in (`1NT (2♣) 2♦ - 2♥ -`, `1NT - 2♣ (X) 2♦ -`).  The
  hand sampled at each auction is a weak one that should pass, and skipping
  the rebase measured no better (the note in `Trie::resolve_at`).
- Therefore: to let the floor own a position, **delete the node** (leaving it
  rule-less is not enough if any catch-all matches). Adding a smart floor rule
  under a live book node is dead code. Verify a floor rule fires through the
  full `Partnership`, not bare `instinct()` — the `ab-instinct-floor` telemetry
  shows activations. Corollary: a node whose catch-all is finite for every
  hand (`Pass, 0.0, hcp(0..)`, as `defense_to_suit` at `[1X]`) shadows the
  floor for *every* deeper auction resolving back to it, so stripping its
  other rules does not make it floor-transparent — **delete the node**. Rubens
  advances paid for this seam in commit `792710c`, which removed the
  finite-catch-all `advances()` nodes from both defenses so the floor could
  own those calls; re-adding a book `advances()` node would shadow them again.
- **Every rule table ends in a finite catch-all on a legal call** — a table that can reject
  every hand once produced a degenerate best-call (the 7NT bug). The flip
  side: rejecting is *how* a node hands a position to the floor, so an
  intentional rejection must have the floor behind it.  Exact nodes and
  guarded (`P*`) tables both fall through (guarded since 2026-10-03); a table
  reached through a **rebase** does not — its rejection reads as Pass, so a
  rebased table must stay total over the calls legal at the *real* auction,
  which the lowering filter (keyed on the table's own auction) cannot check
  (docs/archive/next-steps-done.md, "A rejecting table does not fall through
  under a rebase").  A partial table whose key a rebase
  *can* land on (the reverse responses, 2026-10-07: their double stripped,
  the rejection read as a pass of the forcing reverse, −59 IMPs on three
  boards) is made safe by a `Pattern::guarded` row admitting only
  `context.undisturbed()` — under a rebase the guard refuses, so the rebase
  never reaches the partial table.  Every deliberately partial table is
  listed in `KNOWN_PARTIAL_TABLES` (`rows.rs`), and that guard is the idiom
  for any book node that means to leave hands to the floor
  (docs/fourth-suit.md).
- **The floor partition**: learned floors (neural, live search) wrap the
  competitive and defensive books **only**; the constructive book is floored
  by deterministic `instinct()`. Measured, not just triage: the net on
  constructive play loses 0.8 IMPs/board to `instinct()`. The 2026-06
  `constructive-abc` run used 2 000 none-vulnerable boards: live `SearchFloor`
  tied at +0.002 but was about 1 000× slower; only ~28% of the old corpus was
  constructive, and its teacher used `instinct()` there. Keep the partition.
- `instinct()` is keyless except for reading **our own strong notrump**: it
  completes Jacoby/Texas transfers and refuses to pass out a forced game.
  Deep conventional continuations that run off-book should be caught by a
  *smarter floor*, not by authoring a node per artificial bid (whack-a-mole;
  one attempt authored 42 nodes and still missed a family).
- **An artificial forcing call is not finished until its interfered tails are
  authored.** Registration is suffix-exact: a table registered on `{call} -`
  covers only the clean continuation, so the moment an opponent doubles or
  overcalls, the auction drops to a floor whose `Inferences` carry no forcing
  channel — it passes out the doubled ask, or bids a phantom suit off the bare
  envelope. This is distinct from the smarter-floor rule above: deep *clean*
  continuations belong to the floor, but the `(X)` and cheap-overcall tails of
  a forcing gadget are part of the convention itself. A
  `systems_on_over_double` rebase often covers the whole `(X)` tail for free;
  registration blocks whose every suffix ends in `-` are the tell. Priced
  twice in one campaign (N1b's doubled ask passed out in `3♥x`; N1c's
  interference hole, −4.68 PD/fired vul —
  [closed N1 history](archive/one-notrump-competitive-closed.md#n1--the-landy-2-counter-shipped-default-on-2026-08-14)).
- **Tombstones — the fourth state, one step *below* unauthored.** Absence and
  prohibition are the same value inside a rule table (`-∞` is the identity of
  the max-fold), and fall-through is whole-node × whole-hand: once a node
  yields no mass the floor sees every legal call unmasked. `Trie::tombstone`
  is the way to say "the floor owns this node, except never call X". It is
  **node metadata, not a rule** — it must survive the very table rejection that
  hands the position to the floor — keyed at the **exact** node with no subtree
  propagation, and applied as a post-hoc `-∞` mask *after* the fall-through
  decision, so a veto never changes which classifier answers.

  | state | `authored_at` | `tombstoned_at` | selection | reading |
  | --- | --- | --- | --- | --- |
  | authored, finite mass | true | false | book argmax | authored projection |
  | authored, hand rejected | true | false | floor, unmasked | rule projection |
  | unauthored | false | false | floor, unmasked | natural walk / blanket |
  | **tombstoned** | false | **true** | **floor, call masked to −∞** | same as unauthored |

  Invariants: the pass can never be tombstoned (registration assert), and
  vetoed ∩ authored = ∅ at the exact node (registration assert against the
  node's own `Rules`; a computed table or a `Pattern::table` re-authoring
  fallback is opaque to it). ⚠ Known sharp edge, unreachable while zero
  tombstones are authored: because the mask is applied to whatever answers,
  vetoing a call that an *inherited* guarded table authors would suppress the
  call while `authored_effect` still reads that table's meaning for it — a
  prohibition with an agreement behind it, which is the one thing the state is
  not. The assert cannot see that case (guards need a classify-time `Context`
  the builder does not have). If a seed batch ever wants it, the reversible
  default is to widen the assert by probing the node's resolution under a
  neutral context at build time, not to change the mask. The two `resolve_floored` twins — bare `Trie` and
  `BoundBook` — mask identically; `book/tests.rs` holds the parity test.
  Because a tombstoned call carries no rule, `authored_effect` returns `None`
  and the reading is the natural walk: we hold **no agreement** about it, so
  there is nothing to alert, read, or disclose on the card. The replay sampler
  abstains on one (`made_plausibly`) — our policy masks it to `-∞`, so a
  foreign engine that makes it anyway would otherwise reject every candidate
  hand and burn the sampler to its dry limit.

### Settle floor and the rejected TTL

The shipped settle floor (`set_settle_floor`, default on, commit `9badc15`)
treats Pass as playing the current contract with its real X/XX, permits a
penalty pass of partner's takeout double, and requires values for a voluntary
four-level free bid. Its 200 000-board Stage-1 verdict and plain-DD recheck are
recorded in `CHANGELOG.md` under “Pass = play the top bid.” Because this is a
deterministic-floor change, changing its scorer alone does not imply retraining;
only feeding that scorer into the search teacher would.

⚠ Two PD figures exist for that shipped run: a later plain-DD recheck quotes
the same **+0.178/+0.294** plain result against **+0.270/+0.379 PD**, while
`CHANGELOG.md` records **+0.264/+0.372 PD** (200 000 boards). No second seed
was recorded, so both stand until their provenance is identified.

The proposed Stage 2 “the floor buys the contract once” TTL was built and
reverted. It used off-book bid count, excluding authored bids through
`Context::prefixes()` book depth. Bare TTL measured **+0.851 PD but −0.401
plain DD IMPs/board**; a level-≥4 gate still measured **−0.018 plain**, and
level ≥5 was inert (**0.00**). The PD win came from the PD scorer synthetically
doubling the competitive contracts TTL declined to bid. A hop limit keyed on
climb distance damps makeable and failing jumps alike, so it is orthogonal to
double-dummy make-ness; its obstruction/judgement thesis needs single-dummy
evidence. The design was therefore judged unsound, not deferred.

## The Constraint DSL (`constraint.rs`)

A `Constraint` folds three ways, and every authored rule should support all
three:

| Fold | Returns | Consumer |
| --- | --- | --- |
| `eval` | logit for a hand | classification (bidding) |
| `describe` | `Description` tree | disclosure, corpus, `render-book` |
| `project` | forward `EnvelopeUnion` (floors) | decoding a call back into shape/strength |
| `project_band` | two-sided `EnvelopeUnion` (ceilings return) | the pass reading — a *declined* call reads by what its gate would have allowed (`set_pass_reading`) |

Builders: `hcp`, `points`, `fifths`, `len`, `balanced`, `support`,
`stopper_in_their_suits`, `they_bid`, combined with `&`/`|`/`!`. The suit-set
combinators state multi-suit shapes so they read like the spec *and* project:
`and(suits, range)` = every suit in range; `or(suits, range)` = some suit in
range (projects the union — sound but loose).

- Two-suiter minimums are convention-specific — DONT 4-4
  (`and([♥,♠],4..)`), Landy 5-4 (`and(4..) & or(5..)`), Michaels 5-5
  (`and(5..)`); Multi's unknown 6-card major is `or([♠,♥],6..)`. Don't merge
  their shape functions.
- Avoid the opaque escape hatches `pred`/`described` in new rules: they don't
  project, so the call can't be decoded (`verify::compare` guards a rewrite
  from opaque to DSL).
- Overlapping rules resolve by **weight**; structures that depend on disjoint
  meanings (Woolsey) must keep their shapes disjoint or equal-weight rules tie
  unpredictably. A cheaper overlapping rule (a transfer) can swallow the hands
  a new rule was written for — check who wins the weight race.
- Weights are **centinats** — integer hundredths of a nat, so `155` is the old
  `1.55` and a near-deterministic gap is about `300`. Integral on purpose: two
  rules either share a rung exactly or they do not. Under `f32` they could not,
  because several tables build a declining ladder by repeated subtraction and
  the rounding drifted a rung off the literal it was meant to match at some
  sites but not others.
- **Two rules for one call at one weight is a claim, and the build checks it**
  (`rows::weight_tie_report`, asserted by `assert_package_invariants`). Such a
  pair is redundant: the logit is the max and constraints are crisp, so it
  evaluates to `w + crisp(C₁ ∨ C₂)`, and the reader already disjoins every
  matching rule's projection. It is also lossy — `Rules::explain` breaks the tie
  with a strict `>` and names only the first rule, so which alert and which
  label describe the call falls to authoring order. Prefer one rule with an
  authored `EnvelopeUnion`. Differing weights are the opposite and are fine:
  an authored precedence, the lower rule speaking only for hands the higher
  one rejects.

### Trie × envelope unions (assessed 2026-07-28: the union stays a fold, not the storage)

The trie stores *rules*; `EnvelopeUnion` is the compiled union of `Envelope`
boxes — mathematically a DNF — and is the reading produced by the
`project*`/`announce` folds of the constraint, not its
replacement. Storing the book as a trie of envelope unions was considered and declined:

- Boxes carry only membership. The other folds do the bidding: `eval`'s
  weighted logits are how overlapping rules resolve, and gates like
  `points_or_net` or the RKCB answers accept hands no box contains — ⊤ is
  their only *sound* projection. `describe`/`announce` carry disclosure.
- **The wrong-seat trap** bars static box storage outright for
  context-relative legs (`support`, `stopper_in_their_suits`): they
  re-project under the *reader's* context, so no box list fixed at authoring
  time reproduces them ([dnf-migration.md](dnf-migration.md), the F2b′
  Jacoby family). Where a node's boxes *are* static, `envelope_union_upgrade(legacy,
  boxes)` pins them on the node — `EnvelopeUnion` incorporated into the trie exactly
  where it is sound, and only there.
- The measured record prices representation churn negative even when
  information-preserving: chop C1 (−0.037 plain), the F flip (lost until the
  evaluator was retrained), MARG/MASS (refused at the NLL gate).

A rule whose meaning genuinely is a box union can be authored as one — 
`Envelope`/`EnvelopeUnion` implement `Constraint` with identity projection
(chop C).
The live sequel is retiring the hand-written disjunction readers in favor of
the authored projections: [reader-retirement.md](reader-retirement.md).

The corollary (assessed 2026-07-28): **no opaque-predicate field on
`Envelope`/`EnvelopeUnion`** — `boxes & pred(...)` already merges the two with the box
half projecting exactly, `sample_layouts_replay` already gives every pred
membership teeth under the correct authoring-seat context, and a stored
closure would make `subset_of` undecidable (breaking `tidy`'s dedup) while
replaying under the *reader's* context — the wrong-seat trap. The long-run
convergence is scoped instead: **own-hand** preds may become axes/boxes
on-demand ([dnf-migration.md](dnf-migration.md) §Irreducible tail is the
worklist and its triggers); pair-level gates (`combined_points`,
`fit_sum_game`, …) and net gates stay fold-side permanently — an `Envelope`
describes one hand, and a net's accept region is no box union — read via a
seat-carrying `project` or the sampled projection.

## Disclosure: `Alert` and readings

- `Alert("kebab-slug")` (`rules.rs`) marks a call artificial. The system-wide
  identity: **a rule that floors a suit its bid didn't name is artificial, and
  every artificial bid must be alerted** — enforced by the unit invariant test
  `artificial_calls_are_alerted` (`src/bidding/inference/tests.rs`). Passes and
  doubles are natural-by-default (they defend the contract on the table);
  artificiality is bid-only. A pass still *reads*: its general meaning is
  negative inference — excluding every other call its table offered — decoded
  from the table's own Pass gate via `project_band` (`set_pass_reading`,
  default on), each pass resolved in the trie of its own turn.
- **Gate a rule on colour with `except_at(vul, c)`, never with a
  `& vulnerable()` term.** A context atom projects to ⊤ both ways, so
  `c & (!vulnerable() | they_vulnerable())` evaluates the same off the gated
  cell but complements to ⊤, and every call priced below it stops denying
  `c`'s hands at *every* vulnerability. `except_at` keeps all of `c`'s folds
  off its cell. Found 2026-10-17, when the N3 leave-in gate's preflight moved
  responder's later calls at cells the gate could not touch (CHANGELOG).
  Older `vulnerable()` terms in the book carry the same leak and are part
  of the shipped readings; converting one is a reading change, so it needs
  an A/B.
- Alerted calls are decoded by **rule projection** (`project_authored` in
  `inference/projection.rs`, master switch `set_alert_reading`, default on): the reader
  replays the authoring rule's `project` fold. Unalerted = natural =
  floor-safe.
- Projection reaches only calls the reader's own book authored — the
  opponents' calls read through the natural walk. **Table-wide alert
  reading** (`set_table_alert_reading`, default on) extends
  disclosure to the whole table, as at a real one: each opponent call is
  resolved in *their* phase-routed book (`Partnership::trie_for` on the auction
  cut at their turn — `Phase::of` is slice-relative, so their side's phase
  falls out) under their at-the-time context, and decoded when alerted. The
  partnership models the opponents as playing our own books: exact in self-play,
  an approximation against other natural-family engines. Our opt-in Watermelon
  overlays (5542, wide `1♣`, the Multi, Odwrotka) are the exception: the mirror
  book resets them, so an undeclared opponent is read as house `american()`.
- `Inferences::read` (`inference/read.rs`) accumulates per-player `Envelope`
  (per-suit length ranges + points) from the auction — design law **soundness
  over tightness** (never claim more than the calls promise). Convention
  readings suppress the literal natural reading at the artificial bid's index
  and post-walk narrow the real shape; the per-suit ranges can't express
  disjunctions, so pin the *other* suits and let the sampler deal the residual
  into the long suit. That set is **shrinking**: with envelope unions the projection
  carries the disjunction itself, so the hand-written readers are being retired
  one measured chop at a time — see
  [reader-retirement.md](reader-retirement.md).
- `Rules::gated` takes an **explicit slug set** (2026-08-14; `gated_out` is
  its complement for "everything except the dormant scheme").  The old
  closure form silently dropped a rule whose slug wasn't active; now a stale
  slug in the set panics at build, and two variants surviving onto one call
  panic instead of shipping into one trie.
- The completeness limit of the artificial-call invariant — a vacuous
  (`hcp(0..)`) forced completion derives as natural, which is why derivation
  left the decode gate — is covered behaviourally:
  `completion_readings_admit_the_bidder` replays the bidder through the
  completion lanes under `reading.completion_alerts` (the family knob that
  alerts every completion/answer uniformly; shipped default-on 2026-08-14) and
  requires every reading to admit its own bidder.  The verdict history and
  the whole alert-vs-derivation question live in
  [reader-retirement.md](reader-retirement.md) §The alert question.

## Samplers (`sampler.rs`)

"The inverse of `Inferences`": deal layouts inside an auction's readings.
Neither sampler is the posterior given the auction: range sampling conditions
on the readings only, replay on the authored rules relaxed by `MARGIN`
([logit-calibration.md](ai-bidder/logit-calibration.md) §4e).

- `sample_layouts` — rejection-sample within the `Inferences` ranges.
- `sample_layouts_replay` — additionally re-runs the policy at every authored
  node, accepting hands whose made call ranks within `MARGIN` nats of best
  (knob `set_rule_accept`, default on since M8.1b `74d783d`). Passes replay like
  any call — the
  sample-level negative inference (rejects a candidate whose best authored
  alternative beats the pass by more than `MARGIN`, e.g. one that would have
  opened), the disjunctive half the interval envelope can't hold. A call at
  an unauthored or tombstoned node abstains.
- Budget philosophy: a deal costs ~0.3 µs, a DD solve dwarfs it — when the
  sampler starves, **draw more deals** (cap `REPLAY_DRAW_CAP` ≈ 50M), never
  loosen the reading. A consecutive-reject dry-limit distinguishes
  budget-starved (keep drawing) from infeasible (bail to ranges).

## Search, EV, single-dummy

- `ev.rs` — a call's worth by rollout, scored `ns_score_bid` (perfect
  defense; evaluating a *call*, not a result).
- Authored rules are the **fast-floor prior**, and every convention still
  needs its inference reading — an unreadable convention strands anything that
  reasons over the auction. (The gated live-search bidder that made this acute
  was retired with the M1–M3 neural line; see the CHANGELOG.)
- `single_dummy.rs` — MC-DD trick estimation; `single_dummy_leads` prices the
  blind opening lead (the known DD bias at 1NT); `Partnership::infer` attaches the
  trie so alerted conventions decode in the leader's sampling.
- `play.rs` — the card-play table: `Table` drives, `View` is what a seat may
  see, `Strategy` decides. No solver. The playout of `single_dummy.rs` runs on
  it; plan in [play-engine-plan.md](play-engine-plan.md).

## Serving one decision: `Bidder`, `Context`, `DecisionCache`

`Bidder` (`bidding.rs`) is the adapter interface — one method, "here is a hand
and an auction, give me logits". `Partnership` implements it, and so do the
foreign engines we measure against: BBA/EPBot, BEN, and the bench `Legacy`
implementor. `Table<B, B>` is generic over it, which is what lets a pons seat
play a BBA seat with no special case.

`Context` (`context.rs`) is what that call may consult besides the hand, and it
is **three strata in one struct**:

| Stratum | What it is | Bare context |
| --- | --- | --- |
| Mechanical facts | vulnerability, the auction, and eleven facts derived from it | always present |
| Attachments | borrows of what the caller already built: the serving `Partnership` and the one it models for them, both convention cards, the authored projection, the trie prefixes, and the `DecisionProfile` | all absent; the profile falls back to `DecisionProfile::default()` |
| Per-decision memo | `DecisionCache`, plus a `revision` counter that invalidates it | absent — a bare context recomputes, by design |

Nothing in stratum 2 is *discovered*; it is handed over. Since 0.11 that is
literally true — no bidding knob lives on a thread, so `Context::reading_profile`
is one field read rather than the four-arm cascade (cache, attached system,
explicit pin, thread-local) it was through 0.10.

The facts are derived **twice, by two different algorithms**: `ContextCursor`
maintains them incrementally as the reading walk advances one turn at a time,
while `Context::new` rescans. Nothing makes them agree by construction, so
`incremental_and_rescanned_facts_agree_on_the_frozen_corpus` holds them to the
same answer at every prefix of all 512 frozen positions. A drift there is a
silent wrong-bidding bug.

`DecisionCache` memoizes one classification's readings, features and pure gate
results, keyed by hand, thread and profile so it cannot answer a question it
was not built for. It and the compiled rule path are ~690 lines that landed on
2026-08-05 in two commits with empty bodies (`42a35cc`, `6a109be`) and no
CHANGELOG entry; their design record is
[bidding-performance-handoff.md](bidding-performance-handoff.md). **Read that
before changing either.**

## Knobs

Every knob is a public field of `Agreements` or one of its area/profile
structs. Conventions:

- The default encodes the measured verdict ([measurement.md](measurement.md)
  ship rules); the non-default state of a shipped knob keeps an off-switch in
  `bba-gen` (`--no-ns-*` for default-on knobs).
- **The `Agreements` value is the input, not the thread.** A system factory
  takes `&Agreements`, bakes the books from it, and the `System` keeps it;
  `System::bind` pins its classify-time half (`agreements.decision`) into the
  `Partnership` and bakes the compiled-rule sidecar under the same value. One value,
  one build — the rules, the sidecar, the readings and the floor cannot come
  from different reads. `Partnership::agreements()` asks a built partnership what it
  plays.
- A harness starts with `Agreements::default()`, writes every field that defines
  the arm, and builds from that same value. A built partnership is a pure value: hand
  it to workers directly. An A/B arm is one agreements value and one partnership.
- Which half a setting belongs to is decided by *where it is read*, and a
  setting read at both times lives in the classify half alone, with the book
  reading it from there (`no_knob_lives_in_two_homes` enforces this across all
  eight build-time areas).
- Set-after-build is inert until the next build. To move a setting on a partnership
  already built, edit its own pin with `Partnership::profile_mut`, which does not
  rebuild the book — the hook for an eval-time-only arm, and for the two
  settings (`probed`, `probed_vacuous`) that are only knowable around a
  `probe` run.
- A context with no partnership attached (a bare `Context::new` — tests,
  diagnostics) falls back to `DecisionProfile::default()`; a context *derived*
  from a reader's (the per-turn walk in `project_authored`) inherits the
  reader's pin via `Context::with_profile`.
- A knob's off-state must leave the default system byte-identical while the
  treatment is unshipped.

## Reference systems

- **BBA/EPBot** (vendored `vendor/bba` submodule, driven natively via
  `libloading`) is the reference opponent — `examples/bba-gen` (bid + dump) and
  `bba-score` (score), sharded by `scripts/bba-gen-parallel.sh`, diffed by
  `ab-dump-diff`. Per-seat conventions toggle via `--our-conv`/`--their-conv`.
- `tests/demo_system.rs` is a thin living-documentation system; `render-book`
  prints any book as prose.

## Narrower design docs

Moved here from the `CLAUDE.md` routing table on 2026-11-11; read the one that
matches the task before working on it.

| Task | Read first |
| --- | --- |
| The decision cache, the compiled rule path, or `Context` beyond the mechanical facts | [bidding-performance-handoff.md](bidding-performance-handoff.md) — the only design record of those commits |
| Retiring a hand-written reader (`inference/readers.rs`) | [reader-retirement.md](reader-retirement.md) |
| Envelope-union readings (the historical DNF campaign) | [dnf-migration.md](dnf-migration.md) |
| Exact probabilities over a hidden hand; how other engines infer hands | [exact-posterior.md](exact-posterior.md) — what is closed, the survey, the phased plan |
| Kickback / Redwood | [ai-bidder/bba-kickback.md](ai-bidder/bba-kickback.md) §7 |
| Raw bidding-theory notes | [bidding-theorems.md](bidding-theorems.md) |
