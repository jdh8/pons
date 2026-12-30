# Play engine plan: build the arena, let the tournament decide make or use

Adopted 2026-12-25 with jdh8's five decisions (last section); what is built so far is listed under [Progress](#progress) and [Phase 1 progress](#phase-1-progress). This follows the survey [play-engine-research.md](play-engine-research.md), which found that every open engine is perfect-information Monte Carlo (PIMC) over a double-dummy solver, which [src/single_dummy.rs](../src/single_dummy.rs) already is. Everything dated 2026-12-25 below was measured on zoo (16 threads) while the A/B queue ran at a load of about 20, so the timings are upper bounds.

## Short answer

- Build the arena first: an information-hygienic table driver in the crate and a duplicate card-play match harness in `examples/`. Both branches of make-or-use need it, so it is the no-regret step.
- Seat every candidate in it and run a round-robin tournament through the `pueue` queue. Five candidates run on zoo as of 2026-12-25 (table below); EPBot and BEN were each driven through complete 52-card playouts.
- "Use" means three different things:
  - **Ship inside pons**: only `bgadll-cpp` and `bridge-rulebot` qualify.
  - **Dev-only yardstick**: EPBot and BEN, as they already are for bidding (EPBot is loaded by dev-only examples; BEN sits behind HTTP).
  - **First played-out scorer for bidding A/Bs**: nothing ships, so the licence does not bind and any seated engine can hold that role until ours calibrates better.
- The tournament has three readouts: strength (paired IMPs), where each engine gives tricks away (the regret table), and calibration (make-rates against Pavlicek's table with one engine in all four seats). Together they pick the yardstick and the interim scorer, and test whether a shippable outsider beats our own playout. If one does, port its mechanism or link it; if none does, extend our own engine rung by rung, each rung measured in the same arena.
- Prior, not a result: the expected verdict for the shipped engine is "make". The only shippable PIMC library is the same algorithm with a cruder world model, the only shippable rule engine calls itself weak, and neither can price our own disclosures, which the measurement use needs. For the interim scorer, "use" is plausible (EPBot, if it calibrates).

## What the engine is for

Three uses, in this order (decision 1):

1. **Measuring instrument**: a played-out scoring arm beside plain double dummy, perfect defence and the single-dummy brackets of [measurement.md](measurement.md). In the end it must read each arm's own agreements (`Inferences`). An outside engine reads our auction through its own system: EPBot through the `.bbsa` card we disclose to it, BEN through its nets. That is good enough for a first played-out arm, and not for pricing a change in what a call discloses.
2. **Product**: `web/` and `tauri/` practise bidding only today; a player lets them play the hand out. The browser build cannot use the C++ solver, so this use needs pure Rust over `pons-dds`.
3. **Competitor** in robot matches.

Shipping constraints: pons is Apache-2.0, so GPL code and code without an open licence stay out of the crate (BEN behind HTTP, EPBot loaded only by dev-only examples and shims); KR2's "no learned weights" ratchet ([ml-opt-out.md](ml-opt-out.md)) covers card play, so nets stay out while authored tables, censused frequencies and scalar knobs are allowed as they are in bidding (this reading is an assumption; jdh8 may overrule it); and the browser needs pure Rust.

## Candidates, verified 2026-12-25

| Engine | Roles (L/D/F = opening lead / declarer / defence) | Licence and nets | How it is seated on zoo | Cost | Can ship in pons? |
| --- | --- | --- | --- | --- | --- |
| pons PIMC ([src/single_dummy.rs](../src/single_dummy.rs)) | L, D, F (F since phase 0b; the cost column is the declarer-only playout) | Ours, no nets | In process | 0.30 s wall, 0.85 CPU-seconds / board (declarer only, 16 worlds, 4 threads) | Yes |
| `bgadll-cpp` (commit `c1a1c2cf`) | D, F; no opening lead, no signals | Apache-2.0 OR MIT (keep BGA's MIT notice), no nets | Load `BGADLL.so`; builds on zoo once static-libstdc++ flags are dropped from `build.sh` | 2,065 ms / decision (1 thread, 200 playouts, BEN's `libdds.so`) | Natively only; never in the browser |
| `bridge-rulebot` (commit `10f5b6bd`) | L, D, F (deterministic rules) | Unlicense, no nets | Rust dependency pinned by git revision (neither it nor `bridge-types` is on crates.io) | Microseconds | Only if vendored or published; docs say it "does not aim to be strong" |
| EPBot (vendored `libEPBot.so`, upstream `2969bbf9`) | L, D, F | Closed binary under emailed grant, no nets | Bridge Calculator's native Linux `bcalconsole` + POSIX stand-in for `kernel32.dll` pipe and process calls | 2.4 to 2.8 s / board, all 4 seats on 2 CPUs (opening lead 0.04 to 0.29 s) | No |
| BEN v0.8.8.4 (`~/ben`, stock `BEN-21GF.conf`) | L, D, F | GPL-3.0, neural nets | HTTP: `GET /lead` and `GET /play` | 79 s / board, all 4 seats on 4 cores (lead 3.0 s; 40 `/play` calls: 0.20 / 1.50 / 5.79 s min / median / max) | No |

- **pons PIMC**: on `probe-sd-calibration`, 110 declarer playouts at 16 worlds per decision added 33 s of wall time and 93 CPU-seconds on 4 solver threads (2026-11-30 release binary; playout code last changed 2026-10-19).
- **`bgadll-cpp`**: its own `bench_bga` ran 30 random positions (early tricks 3 to 6 s, last four tricks 6 to 63 ms); the README's 19.6 ms on 12 threads with `ddfast` was not reproduced. There is no C header (declarations come from `src/ffi.cpp`, 62 `bga_*` symbols). Hidden hands are constrained only by minimum and maximum suit lengths and HCP; earlier tricks do not inform sampling, and impossible constraints are silently relaxed. It returns one `(tricks, weight)` pair per sample per card, with no make probability and no IMP score. It needs a shared `libddfast.so` or `libdds.so` at run time; the DDS statically linked into `ddss` does not satisfy it.
- **`bridge-rulebot`**: API is `choose_opening_lead(&LeadContext, &SignalConfig)` and `choose_card(&PlayContext, &SignalConfig)` (standard or upside-down attitude and count). Declarer cashes a master on lead, wins cheaply when following, and otherwise plays low: no trump drawing, no finesse.
- **EPBot**: `epbot_get_lead` returns the next card for any trick and is non-blocking (poll while error 202); every instance is told every card with `epbot_set_lead`, and dummy with `epbot_set_dummy` after the opening lead; declarer's instance chooses dummy's cards. Nine boards played 52 legal cards each, and two repeated deals played identically. The stand-in is 41 lines of C and must turn LF into CRLF on reads. `bcalconsole` comes from `bcalc.w8.pl` (plain HTTP only, `bcalc19080_linux_x86-64.tar.gz`, 1.1 MB), "freeware for private and non-commercial use". Caution: logs show about two sampled layouts solved per decision, and setting `playing_skills` and `defensive_skills` to 0, 2 or 5 changed nothing on one board, so its strength is unmeasured and may be modest. EPBot's FFI is not thread-safe ([ai-bidder/plan.md](ai-bidder/plan.md)), so it is one process per table.
- **BEN**: stateless requests (the board is rebuilt from `played`); for dummy's turn send declarer's seat and hand. Every native part loads without `dotnet` (`_dds3.so`, `BGADLL.so` with `libdds.so`, `libEPBot.so`, SuitC). The Tier-F config changes bidding keys only and does not speed up card play. Its PIMC is clock-limited (`pimc_wait = 3` s), so strength depends on box load: BEN servers must run with the queue otherwise idle. `/play` does not validate that a played card was held.
- **Also visible but not pulled**: container image `ghcr.io/lorserker/ben-cardbot` (tags `0.9.0.7` to `0.9.0.10`, 146 MB compressed, GPL-3.0, HTTP on port 8085), BEN's newer learned card player (decision 4).
- **Probe scripts**: kept untracked on zoo under `ab-results/play-feasibility/`.

**Correction to the survey.** [play-engine-research.md](play-engine-research.md) called EPBot unlicensed. [ai-bidder/plan.md](ai-bidder/plan.md) records Edward Piwowar's emailed grant of 2026-06-14/15: free non-commercial use and redistribution, and permission to publish aggregate comparison numbers with credit. That makes EPBot a legitimate yardstick and still not something an Apache-2.0 crate can embed. The survey also said play needs a Windows `bcalconsole`; a native Linux build exists. The survey is corrected in the same change.

## Phase 0: the arena

Mirror the triangle of jdh8's `hearts-engine` crate: a `Strategy` decides for one seat, a `View` is what that seat may legally see, and a `Table` owns the deal, asks the strategies and applies their cards, so information hygiene holds by construction.

| Chunk | What | Gate |
| --- | --- | --- |
| `0a` | `src/play.rs`: `View` (own hand, dummy once exposed, auction, contract, cards played, the seat's own `Inferences`), `Strategy`, `Table`. Move the bookkeeping now private to `Playout` in [src/single_dummy.rs](../src/single_dummy.rs) (remaining and played cards, show-outs, current trick, sequence collapsing) into `Table`. No solver dependency, so it builds without the `dd` feature. | Property test: a `View` never exposes a hidden card. `single_dummy_playout*` and `single_dummy_leads*`, re-expressed over `Table`, return identical results for identical seeds on a fixed corpus, because the single-dummy brackets and sd-blend λ in [measurement.md](measurement.md) were calibrated on today's playout. |
| `0b` | PIMC defender. Generalise `sample_defender_remnants` from (LHO, RHO) to any two hidden seats under show-outs and readings, so a defender samples declarer and partner with dummy in view. With the existing blind lead and declarer, pons PIMC plays all three roles. | `probe-sd-calibration` gains an all-four-fallible column. Today's playout is a pessimist because the defence is perfect: at the six level its make-rate haircut is −0.49 log-odds against Pavlicek's after-lead −0.334 ([measurement.md](measurement.md), "Known biases"); record where the new column lands against Pavlicek's actual make-rates. |
| `0c` | `examples/play-arena`: plays one deal and contract at two tables with lineups swapped (team X declares at one table and defends at the other). Deals are a pure function of `(seed, board)`; boards come from `american()` self-play or an aligned dump's table A. Logs every card and reports paired IMPs per board with a 95% interval, mean tricks and a regret table. | Self-checks: a homogeneous deterministic field prints exactly `0.000 ± 0.000`; one seed twice gives an identical report; an oracle against an oracle reproduces the double-dummy trick count on every board. |

**Regret table.** `Solver::analyse_plays` prices every logged card against double dummy, summing the tricks given up by engine, role (opening lead, declarer, defence) and trick number. This is the figure BBA tracks as "TG vs DD" and turns a ranking into a work list, as anchor-report buckets do for bidding.

**Scoring.** Arms reach the same contract and differ only in cards played, so perfect-defence scoring adds no independent signal ([measurement.md](measurement.md), "Identical contracts"). The arena scores plain only.

**Standing gates.** Phase 0 changes no bidding code and still owes what every `src/` change owes: the `scripts/smoke-identity.sh` identity, which must read identical, and the `web/` tests for the new public API.

### Progress

- **0a (done 2026-12-25).** Added `Table`, `View`, and `Strategy` in
  `src/play.rs`; both gates passed. Gate 1: property test
  `a_view_never_exposes_a_hidden_card` reshuffles a seat's unseen cards into
  another deal where the same play is legal, replays it, and requires every
  `View` accessor to answer the same. Gate 2: byte-identical output on 500
  boards (494 leads, 159 playouts, seed 20261225; saved in
  `ab-results/play-arena-0a/`), plus the existing golden pin
  `mean_tricks_playout_is_pinned`. Two additions beyond the plan: `Table::run`
  takes one strategy per side (declaring, defending), not per seat, since
  declarer plays dummy; a strategy without its seat's reading panics instead
  of sampling unconstrained.
- **0b (done 2026-12-26).** Generalized the mid-play sampler to
  `sample_hidden_remnants` taking two `HiddenHand`s, added post-lead defense
  to `single_dummy::MonteCarlo` (all four seats), and added
  `probe-sd-calibration --all-four`. Tests pass
  (`hidden_remnants_read_each_hand_as_its_own_seat`,
  `monte_carlo_plays_every_seat`, `monte_carlo_defender_cashes_its_winners`);
  old `probe-sd-calibration` columns stayed byte-identical on the 0a corpus.
  Calibration gate (a record, not a threshold) read from
  `play-all-four-calibration` (pueue 41, 2026-12-26; 19,805 self-play
  contracts, nobody vulnerable, up to 500 playouts a cell, 16 worlds, seed
  1798153000, log `ab-results/play-all-four-calibration.log`). Columns:
  `lead mk%` = double-dummy play after the blind lead; `line mk%` = fallible
  declarer against double-dummy defense (the old playout); `all mk%` =
  Monte-Carlo in every seat; `target%` = Pavlicek's after-lead haircut applied
  to our `lead mk%` (the like-for-like target, since his corpus holds
  different hands); cuts are log-odds against `lead mk%`.

  | Level | n | lead mk% | line mk% | all mk% | target% | all - target | line cut | all cut | Pavlicek cut |
  | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
  | 1· | 1,152 | 71.1 | 60.3 | 72.3 | 70.3 | +2.0 | -0.480 | +0.060 | -0.037 |
  | 2· | 1,360 | 68.6 | 61.1 | 69.0 | 66.5 | +2.5 | -0.330 | +0.020 | -0.095 |
  | 3· | 1,500 | 70.2 | 59.1 | 65.9 | 67.3 | -1.4 | -0.492 | -0.199 | -0.135 |
  | 4· | 1,030 | 76.2 | 66.1 | 70.2 | 72.3 | -2.1 | -0.495 | -0.309 | -0.204 |
  | 5· | 741 | 52.0 | 45.1 | 46.7 | 48.9 | -2.2 | -0.276 | -0.211 | -0.121 |
  | 6· | 828 | 77.3 | 63.1 | 64.2 | 70.9 | -6.7 | -0.691 | -0.639 | -0.334 |
  | 7· | 46 | 67.4 | 52.2 | 65.2 | 59.6 | +5.6 | -0.639 | -0.097 | -0.339 |

  Reading: a fallible defense closes most of the old playout's pessimism at
  levels 1 to 5 (line cut -0.28 to -0.50 becomes +0.06 to -0.31, against
  Pavlicek's -0.04 to -0.20), and `all mk%` sits within 2.5 points of target
  there, about the sampling error of one level (95% half-width about 2.5 to
  3.6 points at these n). The sign of the miss turns with the level: at levels
  1 and 2 the defense gives away more than a table does (cut above zero: the
  all-four table makes more often than double dummy after the lead); from
  level 3 up declarer is still the weaker side. At the six level nothing
  closed: 64.2% against 70.9%, cut -0.639 against -0.334 (line -0.691); by
  cell, 6M is 63.4% against 73.0% (500 playouts, all cut -0.788, worse than
  line -0.718), 6m 61.4% against 65.7% (145), 6NT 68.9% against 68.0% (183).
  Level 7 is 46 contracts, too thin to read. Worst game-level cells: 3NT 73.2%
  against 77.8% (500), 4M 71.4% against 73.8% (500). So pons PIMC does not yet
  meet the played-out scorer's bar (within 2 points in the aligned cells) at
  the six level, and sits at its edge below. Limit: the defender maximizes
  mean tricks and ignores the contract level; score-aware choice is rung R1 of
  phase 2. The six-level miss is declarer's (making the defense fallible gave
  declarer almost nothing back there), which points at declarer's slam play, a phase 2
  rung. First step queued 2026-12-26: `probe-sd-calibration --all-four --make`
  (declarer plays `DeclarerObjective::Make`, R1's declarer half) as run
  `play-all-four-make` on the same seed, so its `all mk%` pairs with the table
  above; read below.

  Run `play-all-four-make` (pueue 46, read 2026-12-26;
  `probe-sd-calibration --all-four --make --seed 1798153000`, log
  `ab-results/play-all-four-make.log`) uses the same seed and contracts as
  the table above, with declarer on `DeclarerObjective::Make` (maximizing
  the share of sampled worlds in which the contract makes) instead of mean
  tricks and defenders unchanged, so only `all mk%` and `all cut` move
  (every other column is identical):

  | Level | n | all mk% (mean tricks) | all mk% (Make) | target% | Make - target | all cut (Make) | Pavlicek cut |
  | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
  | 1· | 1,152 | 72.3 | 72.8 | 70.3 | +2.5 | +0.086 | -0.037 |
  | 2· | 1,360 | 69.0 | 68.7 | 66.5 | +2.2 | +0.006 | -0.095 |
  | 3· | 1,500 | 65.9 | 69.5 | 67.3 | +2.2 | -0.033 | -0.135 |
  | 4· | 1,030 | 70.2 | 71.8 | 72.3 | -0.5 | -0.231 | -0.204 |
  | 5· | 741 | 46.7 | 49.9 | 48.9 | +1.0 | -0.081 | -0.121 |
  | 6· | 828 | 64.2 | 66.8 | 70.9 | -4.1 | -0.527 | -0.334 |
  | 7· | 46 | 65.2 | 65.2 | 59.6 | +5.6 | -0.097 | -0.339 |

  `Make` lifts declarer at levels 3-6 (+3.6, +1.6, +3.2, +2.6 points) and
  leaves 1-2 flat (+0.5, -0.3). Levels 1-5 now sit within 2.5 points of
  target; game cells closed: 3NT 78.2% vs. 77.8% (was 73.2%), 4M 73.0% vs.
  73.8% (was 71.4%). Level 6 narrows from 6.7 to 4.1 under target, still
  outside the 2-point bar (cut -0.527 vs. Pavlicek's -0.334): 6M 67.4% vs.
  73.0% (was 63.4%), 6m 58.6% vs. 65.7% (was 61.4%, worse on 145 playouts),
  6NT 71.6% vs. 68.0% (was 68.9%). The contract-aware objective is worth
  having, but the remaining six-level miss is declarer's slam technique,
  still a phase 2 rung. Flipping the Monte-Carlo declarer default to `Make`
  (rung R1's declarer half) is not proposed; it owes an arena A/B first,
  jdh8's call. jdh8 asked for it on 2026-12-26: `play-arena` gained the
  engine `monte-carlo-make`, and run `play-make`
  (`scripts/ab-play-make.sh`, X `monte-carlo-make` against Y `monte-carlo`,
  8,192 boards a cell at none and both on one seed, 16 worlds) was queued
  with the pre-registered rule in the runner's header. A 96-board trial put
  the paired spread near 1.3 IMPs a board, so the half-width should be about
  0.03.

  Run `play-make` (pueue 49, read 2026-12-27; seed 1798266373, 16 worlds,
  8,111 contracts of 8,192 boards, same deals at none and at both; outputs
  `ab-results/play-make/{none,both}.txt`) compared X = `monte-carlo-make`
  against Y = `monte-carlo` (mean tricks) as declarer (paired IMPs, plain
  scoring). X - Y was +0.034 +-0.043 IMPs/board at none and +0.016 +-0.052 at
  both (95%); both intervals straddle 0, so by the pre-registered rule this is
  INCONCLUSIVE, `Make` stays opt-in, and no default flip is proposed. Sanity
  checks passed: lead regret was 0.250 for both engines in both cells, defence
  regret was 0.414 vs 0.426 (none) and 0.426 vs 0.436 (both), and table 2 used
  the mean-tricks declarer on every board. The paired spread was 2.0 (none)
  and 2.4 (both) IMPs a board, not the 1.3 the 96-board trial suggested, hence
  the wider interval than the 0.03 expected. The two declarers took different
  trick counts on 1,036 (none) / 1,031 (both) contracts, with `Make` taking
  more tricks on 441 / 428 and fewer on the rest; mean declarer tricks were
  9.236 vs 9.261 (none) and 9.200 vs 9.228 (both), so `Make` gave up about
  0.03 tricks a board, while contracts only `Make` made were 255 / 242 vs 177
  / 173 for mean-tricks only. By strain class (none / both): NT +0.096 +-0.116
  / +0.098 +-0.137 (n 1,923 / 1,940); major +0.015 +-0.055 / -0.011 +-0.066 (n
  4,624 / 4,666); minor +0.013 +-0.063 / -0.008 +-0.073 (n 1,564 / 1,505);
  doubled contracts (498 / 431) were -0.042 +-0.201 / -0.121 +-0.289. By
  contract level (table below), the sign split at the part-score levels: at
  levels 1-2 `Make` lost overtrick IMPs with little contract to save, while
  from level 3 up it gained, pooling to +0.065 +-0.055 at none (5,855
  contracts) and +0.052 +-0.068 at both (5,605); this slice was chosen after
  seeing the data, so it is a hypothesis and not a verdict. Resolving the
  overall result at the observed means would take about 13,000 boards at none
  and about 86,000 at both (roughly ten times this run, near 18 hours a cell
  at this run's 1.8 hours per cell), and is not queued. Unauthored idea for
  jdh8 to pick: a level-gated objective (`Make` from level 3 up, mean tricks
  below), which would need its own pre-registered A/B on a fresh seed.

  | Level | n (none) | X - Y none     | n (both) | X - Y both     |
  | ----- | -------: | -------------: | -------: | -------------: |
  | 1-2   |    2,256 | -0.046 +-0.061 |    2,506 | -0.064 +-0.071 |
  | 3     |    2,770 | +0.055 +-0.082 |    2,694 | +0.071 +-0.100 |
  | 4     |    2,428 | +0.075 +-0.083 |    2,315 | +0.026 +-0.104 |
  | 5     |      325 | +0.037 +-0.136 |      266 | +0.000 +-0.175 |
  | 6-7   |      332 | +0.099 +-0.302 |      330 | +0.118 +-0.368 |

  jdh8 took the level-gated follow-up on 2026-12-27: `play-arena` gained the
  engine `monte-carlo-make3` (`Make` from the three level up, mean tricks
  below), and run `play-make3` (`scripts/ab-play-make3.sh`, X
  `monte-carlo-make3` against Y `monte-carlo`, 16,384 boards a cell at none
  and both on a fresh seed, 16 worlds) was queued. The
  pre-registered rule is in the runner's header; the predicted gain is at
  most +0.047 / +0.036 IMPs a board against a half-width near 0.028 / 0.033,
  so the both cell may again read inconclusive.

  Run `play-make3` (pueue 59, read 2026-12-27; seed 1798341007, 16 worlds,
  16,231 contracts of 16,384 boards, same deals at none/both;
  `ab-results/play-make3/{none,both}.txt`) puts `monte-carlo-make3` minus
  `monte-carlo` at +0.019 +-0.029 IMPs/board (none) and +0.010 +-0.033 (both;
  95%). Both intervals straddle 0 (INCONCLUSIVE, the rule's third branch);
  `monte-carlo-make3` stays an arena engine only, no default flip proposed.
  Read-first checks hold: below level 3, every contract took equal tricks at
  both tables (4,532 none, 5,031 both, exactly 0 swing), lead regret was
  0.251/0.250 for both engines, and table 2 was the mean-tricks declarer on
  every board. Levels 3+ pooled +0.026 +-0.040 (none, 11,699 contracts) and
  +0.015 +-0.049 (both, 11,200), regressing to under half the earlier post-hoc
  slice (+0.065 +-0.055 / +0.052 +-0.068), as post-selection slices do. The
  mechanism is unchanged: at 3+, the make declarer made contracts mean-tricks
  went down in on 338/315 boards (none/both) vs 231/217 reversed, but gave up
  ~0.02 tricks/board (mean declarer tricks 9.227 vs 9.250 none, 9.191 vs 9.213
  both), overtricks and extra undertricks paying most of it back. By strain at
  3+ (none/both): NT +0.040 +-0.104 / -0.005 +-0.125, major +0.027 +-0.051 /
  +0.033 +-0.062, minor +0.004 +-0.052 / -0.016 +-0.057; level 5 at both was
  -0.108 +-0.164. Resolving none/both at observed means takes ~38,000 and
  ~177,000 boards (not queued); the rule allows no third slice, and the lane
  is closed at IMPs unless jdh8 reopens it.

  | Level | n (none) | X - Y none     | n (both) | X - Y both     |
  | ----- | -------: | -------------: | -------: | -------------: |
  | 1-2   |    4,532 | +0.000 +-0.000 |    5,031 | +0.000 +-0.000 |
  | 3     |    5,528 | +0.011 +-0.053 |    5,351 | -0.002 +-0.067 |
  | 4     |    4,841 | +0.038 +-0.066 |    4,614 | +0.045 +-0.080 |
  | 5     |      618 | +0.010 +-0.126 |      529 | -0.108 +-0.164 |
  | 6-7   |      712 | +0.072 +-0.200 |      706 | +0.047 +-0.223 |
- **0c (done 2026-12-25).** Built `examples/play-arena`. Unit tests
  (`the_arena_checks_itself`) run the three self-checks: a homogeneous
  Monte-Carlo field scores exactly `0.000 ± 0.000` (sampling keyed on `(seed,
  board, role)`, not engine or table), repeating a seed gives an identical
  report, and oracle vs oracle reproduces double-dummy tricks on every board
  with zero regret. A fourth checks X-signed swing and regret and reconciles
  lost tricks with results. Found while building: `Solver::analyse_play`
  returns 49 values, not 53, stopping before the forced thirteenth trick (no
  regret). First reading (not a gate): `monte-carlo` vs `double-dummy` on 255
  contracts from 256 self-play boards (16 worlds, seed 1798160000, dev build)
  yields X minus Y = -2.345 ± 0.449 IMPs/board; Monte-Carlo double-dummy
  regret/board is 0.298 opening lead, 0.286 declarer, 0.227 defence. This
  implies ~3.7 IMPs/board SD for play-only swings vs 3.8 assumed when sizing
  the tournament; output in `ab-results/play-arena-0c/`. `--dump` reads
  auctions via the default book and does not rebuild the dump's floor or
  knobs. The latest anchor dump (`2026-12-24-2e3b172b`) was bid with
  `--our-floor american-instinct`, so phase 1's corpus check must wire the
  generating book in first. Phase 0's smoke
  identity, `smoke-play-phase-0` against control 246be6a2 (400,000 boards,
  seed 1), read 2026-12-26: IDENTICAL on both arms (`default` and
  `instinct`).

## Phase 1: the tournament

**Adapters.** One adapter, not four. A `ShimStrategy` spawns a command and exchanges one JSON line per decision: the request carries what the seat may see, the answer is a card. This is `hearts-engine`'s `CfrShim` pattern, keeping every foreign engine out of the pons process and `Cargo.toml`. `Table` checks every returned card and aborts the match on an illegal one, so rules disagreements cannot skew a result. Shims live under `scripts/play-shims/`: `ben` (HTTP), `epbot` (`ctypes` with the `kernel32` stand-in), `bga` (`ctypes` on `BGADLL.so`, opening leads supplied by the pons blind lead), `rulebot` (a small Rust binary in its own workspace so the git dependency stays out of pons). Each starts from its 2026-12-25 probe. Each shim is one well-specified chunk for a subagent; the seam, the arena and the reading of results stay in the main loop.

**Format.** Duplicate, card play only, fixed auction. Each engine reads the auction in its own way: pons through `TableReader::view`, EPBot by replaying the calls under the card we disclose to BBA, BEN through its nets. The two PIMC entrants run at one world count, 16 per decision (the playout's validated setting), so that pairing compares world models, not budgets. BEN runs its stock config and EPBot its defaults.

- **Stage 1**: a round robin of the five entrants over 256 boards, on `american()` self-play auctions.
- **Stage 2**: the top three over 1,024 boards under the same conditions.
- **Corpus check**: the top pairing replayed over 1,024 boards from table A of the BBA anchor dump, where EPBot bid half the calls. Self-play auctions are pons's home ground, so a ranking flip on the second corpus says reading matters more than play.
- Nobody vulnerable throughout: vulnerability changes the IMP weights, not the card problems.
- **Calibration readout**: each affordable entrant (pons PIMC, EPBot) also plays all four seats of about 3,000 self-play contracts, and its make-rate per level is set against Pavlicek's actual table, as `probe-sd-calibration` does for today's brackets. BEN is too slow for this.

**Size.** Play-only swings have a standard deviation of about 3.8 IMPs per board (derived from BEN's release note: +0.28 IMPs per board at t = 1.49 over 400 boards), giving 95% half-widths of about ±0.47 IMPs per board at 256 boards, ±0.23 at 1,024 and ±0.12 at 4,096. Stage 1 separates engines differing by half an IMP a board; the tournament's own standard deviation then sizes later A/Bs and fixes the non-inferiority margin for play.

**Cost and queueing.** BEN dominates. Its four stage-1 pairings are 2,048 playouts with BEN on one side, about 40 s each on 4 cores, or about 23 server-hours: roughly 8 hours of wall time on three servers of four threads each (estimate). The other six pairings are an estimated two to three hours together. Stage 2 costs about 15 hours more if BEN is in the top three (two pairings, 4,096 playouts), and the corpus check about 8 hours if BEN is in the top pairing (estimates); without BEN both are short. EPBot's calibration run is about two hours. Queue one `pueue` task per stage via `scripts/queue-ab.sh` from a frozen worktree, with one fresh `SEED_BASE` per stage shared across all its pairings; nobody waits on it, and the verdict is read from the queue afterwards.

**Decision rule.**

- Shipping candidates are `bgadll-cpp`, `bridge-rulebot` and pons PIMC. If an outsider beats pons PIMC with its 95% lower bound above zero, read the regret table to name the mechanism. Port it when small (both licences allow it, with notice); otherwise link the library—for `bgadll-cpp`, behind a native-only feature since it cannot reach the browser.
- If neither beats pons PIMC, the answer is "make": go to phase 2.
- The stronger of EPBot and BEN becomes the north star of the play campaign. If EPBot is within reach of BEN, it becomes the everyday anchor because it is at least thirty times cheaper per board.
- Interim scorer: the affordable entrant whose four-seat make-rates sit closest to Pavlicek's becomes the first played-out arm (phase 3). An outside engine may hold that role, dev-only, until pons PIMC calibrates at least as well.
- **Ties**: Engines tie on strength when the 95% interval of their paired IMP difference contains zero at their last shared stage, and on calibration when their distances from Pavlicek's make-rates differ by less than the sampling error of that difference. Across every pick (stage-2 cut, north star, interim scorer), ties favour the easiest engine to seat and run on plain Linux: fewest moving parts, no compatibility layer (Wine, emulator), container, separate server or hand-fetched binary. Order, most ergonomic first: pons PIMC (in process); `bridge-rulebot` (git-pinned Rust dependency); `bgadll-cpp` (shared library we build, runtime `libdds.so`); EPBot (hand-fetched freeware `bcalconsole`, our `kernel32` stand-in, one process per table); BEN (neural-net HTTP servers, 79 s per board, idle queue); then `ben-cardbot` (container image) if added. Wine engines rank below native ones.
- Record the table, seeds and decision in this document.

### Phase 1 progress

- **Seam (done 2026-12-27).** `examples/play-arena/shim.rs` implements `Shim`
  as one long-lived child process per team for a whole match, speaking one
  JSON line per decision out and one back. It lives in the example, not the
  crate, so no public API changed and no smoke identity is owed (no `src/`
  change). Any engine name containing `/` is parsed as a command (for example
  `--x scripts/play-shims/rulebot.sh`); the report names it by the file stem
  of the first word with a `/` (`python3 scripts/play-shims/ben.py` reports
  as `ben`). Each request is built from the acting seat's `View` only and is
  self-contained (the whole play so far), so a stateless shim can answer from
  it alone and a stateful one resets when `id` (`board/table`) changes.
  Fields: `id`, `seat` (who decides), `turn` (whose card is due), `declarer`,
  `dealer`, `vulnerability`, `auction`, `contract`, `hand` and `dummy` as
  dealt, completed tricks, current trick, and `legal` cards (full spec in the
  module doc of `shim.rs`). A reply is `{"card": "DK"}`, or `{"card": null}`
  to decline, in which case the arena plays its own Monte-Carlo card (used by
  `bga` for the opening lead). `Table` checks every card, so an illegal reply
  aborts the match; a shim that dies or answers anything else panics the
  arena. The arena imposes no per-decision timeout (`epbot` and `ben` bound
  their own waits at 120 s). Unix-only test `a_shim_plays_what_its_twin_plays`
  checks that a shell shim declining every card ties `monte-carlo` card for
  card and one returning the first card of `legal` ties `first` card for
  card. Deviation from the plan's wording: one process serves every seat of
  its side (declarer with dummy at one table, both defenders at the other),
  not one per seat; keeping one defender's hand from the other is the shim's
  duty (`epbot` keeps one EPBot instance per seat). The four shims below live
  under `scripts/play-shims/`, each written by a subagent from its 2026-12-25
  probe and reviewed in the main loop; the outside engines live in
  `~/play-engines/`, outside the repository.

- **rulebot shim (done 2026-12-27).** `rulebot.sh` plus `rulebot/`, a Rust
  binary in its own workspace with `bridge-rulebot` pinned at rev `10f5b6bd`
  (builds on first use, debug profile). Plays all three roles, stateless,
  standard signals. `bridge-types` cannot carry a `rev` in `Cargo.toml`
  because it must share the same source as the engine's own dependency;
  `Cargo.lock` holds it at `6159bd7b`. Limit: when declarer plays from dummy,
  the engine's context has no field for declarer's own hand.

- **bga shim (done 2026-12-27).** `bga.py`, ctypes on
  `~/play-engines/bgadll-cpp/bin/BGADLL.so` (built from commit `c1a1c2cf`
  with the static-libstdc++ flags dropped; solver is BEN's
  `~/ben/bin/libdds.so` via `BGA_DDS_LIB`). Plays declarer and defence and
  declines the opening lead. Stateless, one thread, `BGA_PLAYOUTS` default
  200. Hidden hands are constrained only by shown-out suits; the auction is
  not read. Declarer uses the engine's sample weights; defence takes a plain
  mean because `PIMCDef` returns the trick count as the weight. The FFI takes
  no seed: the engine seeds itself from the two visible hands, so runs repeat.

- **epbot shim (done 2026-12-27).** `epbot.py` plus `epbot/k32.c`, ctypes on
  the vendored `libEPBot.so`, with `bcalconsole` from
  `bcalc19080_linux_x86-64.tar.gz` (archive SHA-256
  `05577d759ef0dea19e2268eef516bdc81e336fe890b0f9354c65265917801a92`) unpacked
  in `~/play-engines/bcalc/`; the kernel32 stand-in is built on first use
  into `~/play-engines/epbot/`. Plays all three roles. Keeps one EPBot
  instance per `(table, seat)`, given only that seat's hand plus dummy after
  the lead; the auction is replayed under `cards/American.bbsa` for both
  sides with empty alert strings. Poll loop bounded at 120 s. Unverified
  guesses kept from the probe: `epbot_new_hand(playing = 1)`, absolute seat
  codes with the real dealer, and scoring form left at EPBot's default.

- **ben shim (done 2026-12-27).** `ben.py` plus `ben-serve.sh [PORT]`, HTTP
  `GET /lead` and `GET /play` against a server the caller starts (default
  port 8137, stock `BEN-21GF.conf`, run from a temporary tree of symlinks so
  `~/ben` is not written to). Plays all three roles, stateless.
  `scripts/ben-servers.sh stop` kills this server too. `Db` and `Rd` auction
  spellings were not exercised by the functional runs.

- **Functional runs (2026-12-27).** Dev build, seed 3, 4 worlds, self-play
  boards, with the A/B queue running; these prove legality and wiring, not
  strength. X is the shim.

  | Engine | Boards | vs `first` (X − Y IMPs/board) | vs `monte-carlo` (4 worlds) | vs itself | Cost |
  | --- | ---: | ---: | ---: | ---: | --- |
  | rulebot | 16 | +9.188 ± 2.026 | -3.875 ± 2.212 | 0.000 ± 0.000 | microseconds |
  | bga (200 playouts) | 4 | +8.000 ± 5.186 | +1.250 ± 2.450 | not run | about 1 s a decision, 20 to 28 s a board |
  | epbot | 8 | +10.250 ± 2.790 | -3.000 ± 3.165 | 0.000 ± 0.000 | about 2.4 s a table with EPBot in all four seats |
  | ben | 2 | +10.000 ± 3.920 | +0.500 ± 0.980 | not run | 73 to 80 s a board under load |

  Every run completed with no illegal card. `rulebot`, `bga` and `epbot` gave
  byte-identical output on a repeated command. None of these intervals is a
  strength reading: the boards are too few and `monte-carlo` ran at 4 worlds,
  not the tournament's 16.

- **Findings for the tournament.**
  - The request carries no alerts or call meanings. EPBot reads our calls off
    the disclosed card and BEN by its own 21GF agreements, as the Format
    paragraph already says; the arena's `reading: disclosed` header line
    describes pons's seats only.
  - `bga`'s playout count: the plan's Format says the two PIMC entrants run
    at one world count, 16; the shim defaults to the engine's benchmark 200,
    so stage 1 must set `BGA_PLAYOUTS=16` (or jdh8 picks another pairing
    rule).

- **Stage 1 runner (written 2026-12-27).** `scripts/ab-play-stage1.sh` runs
  all ten pairings of the five entrants on one fresh seed (256 boards, 16
  worlds, `BGA_PLAYOUTS` set to the world count, nobody vulnerable): the six
  pairings without BEN first, then BEN's four through one server that the
  runner starts and stops. No sharding after all: one server at about 75 s a
  board is about 21 hours for BEN's four pairings, which fits the unattended
  week, and running BEN alone on the box keeps its clock-limited play at full
  strength. A pairing that aborts is skipped and the run exits 1; the runner
  is resumable per pairing. The pre-registered rule (this plan's decision
  rule) and the "read first" checks are in the runner's header. Dry run on a
  dev build (2 boards, 4 worlds): all ten pairings completed, and the BEN
  server was stopped at the end. Queued for the away week as `play-stage1`
  (`docs/away-queue-2027-01.md`, order 6), launched by the `at` job of
  2026-12-31 20:00; read owed on 2027-01-09. Not in the run: the calibration
  readout (one engine in all four seats against Pavlicek), which the arena
  cannot do yet.
- **Stage 1, early half (queued 2026-12-28).** Queued the six pairings
  without BEN (`ENTRANTS="mc rulebot bga epbot"`) as pueue label
  `play-stage1-early`, frozen from clean HEAD `44d63719` in worktree
  `~/ab/pons-play-stage1`, writing to `ab-results/play-stage1/` (log
  `ab-results/play-stage1.log`, est. 2-3 hours). Reasons: these four
  engines are not clock-limited, so they do not need an idle box; the
  make-or-use reading (`rulebot` or `bga` against `mc`) needs no BEN
  pairing; and it exercises the release-build runner before the unattended
  week. The away launcher now resumes in that worktree with the same seed
  (`ab-results/play-stage1/seed`) and frozen book; the runner skips the
  six finished pairings and plays only the four with BEN (about 21 hours).
  Keep the worktree until the BEN half is read; if removed, the launcher
  falls back to freezing a fresh one, and a bidding default flipped in
  between could change some contracts between the two halves. Read of the
  early half is owed when it finishes; stage 2 can be queued for the away
  week only without waiting for BEN (jdh8's call).
- **Stage 1, early half (read 2026-12-28).** pueue 1 `play-stage1-early`,
  frozen at `44d63719`, seed 1798411411 (in `ab-results/play-stage1/seed`),
  256 boards a pairing, 16 worlds, nobody vulnerable, plain scoring,
  `american()` self-play contracts; 52 minutes; results
  `ab-results/play-stage1/*.txt`. Entrants: `mc` (pons's own Monte-Carlo
  player), `rulebot`, `bga`, `epbot`. BEN's four pairings run in the away
  week on the same seed and worktree. Read-first checks held: all six files
  end in a summary; each engine's `lead` regret row is identical in all its
  pairings (mc 0.243, rulebot 0.282, epbot 0.224 tricks a board), and bga's
  is mc's (0.243). Pairings, X - Y in IMPs/board with 95% interval; mean
  declarer tricks X / Y (double dummy 8.969 on these contracts):

  | Pairing (X - Y) | IMPs/board (95%) | Mean declarer tricks X / Y |
  | --------------- | ---------------- | -------------------------- |
  | mc - rulebot    | +5.639 +-0.570   | 9.855 / 7.714              |
  | mc - bga        | +0.698 +-0.418   | 9.290 / 9.059              |
  | mc - epbot      | +1.369 +-0.474   | 9.380 / 8.824              |
  | rulebot - bga   | -5.224 +-0.573   | 7.816 / 9.733              |
  | rulebot - epbot | -5.325 +-0.571   | 7.898 / 9.710              |
  | bga - epbot     | +0.173 +-0.472   | 9.282 / 9.208              |

  Round-robin IMPs a board summed over the three pairings each engine
  played: mc +7.706, bga +4.699, epbot +3.783, rulebot -16.188. Order so far:
  mc, bga, epbot, rulebot; bga and epbot tie by the rule (their own pairing's
  interval contains 0), and the tie goes to bga, the easier to seat. Tricks
  given up against double dummy per board, as declarer / on defence after the
  lead (range over each engine's three pairings): mc 0.52 to 0.61 / 0.44 to
  0.55; bga 0.59 to 0.77 / 0.60 to 0.77; epbot 0.73 to 0.97 / 0.71 to 0.97;
  rulebot 2.04 to 2.26 / 1.21 to 1.43. By the pre-registered rule, neither
  rulebot nor bga beats mc; mc beats both, and epbot, with the lower bound
  above 0. So the make-or-use branch is "make": phase 2, with nothing to port
  from rulebot or bga. Still open until BEN's four pairings are read (owed
  2027-01-09): the top three for stage 2, and which of epbot and ben is the
  north star. rulebot is last by more than 5 IMPs a board against every
  other entrant. The worktree
  `~/ab/pons-play-stage1` is kept for the away launcher.
- **Stage 2 without BEN (queued 2026-12-30).** On jdh8's word, stage 2 runs
  before BEN's stage 1 half is read, on the top three of the other four: `mc`,
  `bga`, `epbot` (`ENTRANTS="mc bga epbot" COUNT=1024
  scripts/ab-play-stage1.sh ab-results/play-stage2`), three pairings, 1,024
  boards each, 16 worlds, one fresh seed (`ab-results/play-stage2/seed`).
  pueue 25 `play-stage2-no-ben`, log `ab-results/play-stage2-no-ben.log`,
  frozen at stage 1's `44d63719` so the generating book is the same; about
  2.3 hours, scaled from the early half. The log's banner still says
  `play-stage1`. Read by the plan's decision rule: the final order of the
  three, whether `bga` and `epbot` still tie, and the tournament's standard
  deviation at 1,024 boards. If BEN then makes stage 1's top three, only its
  pairings against the two survivors are owed: rerun in the kept worktree
  `~/ab/pons-play-stage2-no-ben` with `ben` added to `ENTRANTS`, dropping the
  displaced engine; the same directory keeps the seed.
- **Next.** Read stage 2's BEN-free half and stage 1's BEN half by the runner's
  rule; add BEN to stage 2 if it makes the top three; then the calibration
  readout (needs an all-four-seats mode for a shim engine), and the corpus check (before which `--dump` must rebuild the
  dump's generating book, noted under 0c).

## Phase 2: the native ladder

Runs only on a "make" verdict. Each rung is an arena A/B against the previous pons PIMC on one seed, and the yardstick match re-runs after each batch of wins, as bidding anchors do. The order below follows the survey's evidence and is re-sorted by the regret table.

| Rung | Change | Why |
| --- | --- | --- |
| `R1` | Score-aware choice: maximise expected contract score instead of mean tricks, in all three roles. | Mean tricks risks the contract for an overtrick. `DeclarerObjective::Make` already exists and has never been measured on a harness. |
| `R2` | Authored play-history world weights: weight each sampled world by the likelihood of the cards seen, under the lead convention and under "this player would not have erred double-dummy in this world", with one temperature knob. | GIB's Bayes weighting without nets. The survey's largest reported lever: `bridge-bot` credits +0.93 IMPs per board (self-reported) to learned policy and belief nets over bare PIMC. |
| `R3` | Carding as agreements: authored rules for leads, count, attitude and suit preference with readings consumed by partner's and declarer's samplers; knobs per system. | The play-side twin of the alert-and-reading rule for calls, and what a product needs. |
| `R4` | Strategy fusion: single-suit override from jdh8's `suit-combination` crate when declarer first attacks a suit of six or more combined cards; αμ at M = 2 after that. | BEN does the same with SuitC because double dummy "always finds the queen". |
| `R5` | World count under a time budget, and a claim when every world agrees. | Needed by the product and by any timed match. |

Stop when pons PIMC is non-inferior to the north star, or when two consecutive rungs fail to win.

## Phase 3: the uses

- **Played-out scorer (`ab-dump-play`)**: one engine in all four seats prices each arm's contract on the divergent boards. The first holder is whichever entrant the calibration readout picks; EPBot at 2.6 s per board prices a few thousand divergent boards in hours. pons PIMC takes over when a holdout puts its make-rates within 2 percentage points of Pavlicek's actual table in the aligned cells, the way the sd-blend was validated, because only it reads each arm's disclosures. Either holder earns its row in [measurement.md](measurement.md) only with its calibration recorded there. Plain double dummy stays the verdict until jdh8 says otherwise.
- **Browser and desktop play**: `View`, `Strategy` and `Table` need no solver. The Monte Carlo strategy takes its solver through one seam, `ddss` natively and `pons-dds` in `web/`.
- **Robot matches**: the Blue Chip table manager stays deferred ([ben-gen-design.md](ben-gen-design.md)); it buys only WBridge5, GIB and the other protocol-only engines.

## Not doing

- No nets in the engine.
- No GPL or closed code in the crate; outside engines run as shims.
- No table manager until a yardstick needs one.
- No new double-dummy solver.
- No imperfect-information search (IS-MCTS, a true single-dummy solver) until PIMC with world weights stops paying.

## Decisions (jdh8, 2026-12-25)

jdh8 took each of the first four defaults as proposed and added the fifth.

1. **Order of uses**: instrument, then product, then robot matches. Decided: that order. It makes calibration against Pavlicek, not raw strength, the first gate after the tournament.
2. **EPBot as a card-play yardstick**: requires Bridge Calculator's Linux `bcalconsole` installed on zoo (freeware for private and non-commercial use, fetched over plain HTTP) and our `kernel32` stand-in kept as dev-only source. Decided: yes, with the binary outside the repository.
3. **If `bgadll-cpp` beats pons PIMC**: port its mechanism, or link it behind a native-only feature. Decided: port.
4. **The `ben-cardbot` image** as a second BEN-family yardstick (GPL, nets, run as a container). Decided: stage 2 only, and only if stock BEN tops stage 1.
5. **Ties**: how to resolve tied entrants (added by jdh8 after accepting the four defaults above). Decided: pick the most ergonomic engine on plain Linux, penalising compatibility layers such as Wine (an example only; no current entrant needs Wine, as EPBot runs through a native Linux `bcalconsole`).
