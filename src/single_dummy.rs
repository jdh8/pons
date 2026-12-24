//! Single-dummy trick estimation by Monte-Carlo double-dummy
//!
//! Double-dummy scoring sees all 52 cards; a real player sees only their own.
//! This module prices the two views' gap at the two seats where it is known to
//! matter, both by the same Monte-Carlo double-dummy technique (sample hidden
//! layouts, solve each double-dummy, aggregate):
//!
//! - [`single_dummy()`] — **declarer's view before play**: how many tricks will
//!   this strain make, over random hidden defender hands?  The trick histogram
//!   answers contract-choice questions.
//! - [`single_dummy_leads`] / [`single_dummy_lead_tricks`] — **the opening
//!   leader's view**: pick the blind lead that maximizes expected defensive
//!   tricks over worlds inside the auction's readings, then play the actual
//!   deal double-dummy from that card.  This scores a *reached contract* under the
//!   one information asymmetry that dominates real-vs-DD results at partscore
//!   level (Pavlicek: 1NT makes 67.7% at the table vs 60.5% double-dummy).
//! - [`single_dummy_playout`] / [`single_dummy_declarer_tricks`] —
//!   **declarer's view during play**: after the lead, declarer chooses every
//!   card by the same Monte-Carlo double-dummy averaging over worlds inside
//!   the auction's readings and consistent with the cards seen, while the
//!   defenders play on double-dummy.  This prices the *other* seam — declarer's
//!   misguesses, which dominate at the slam level where the lead gap tapers
//!   to zero and plain DD is systematically optimistic for the side bidding
//!   more slams.
//!
//! A *true* single-dummy solver (each player acting on only what it sees at
//! every trick, with defenders also fallible and signalling) is an
//! imperfect-information search orders of magnitude more expensive, and is
//! intentionally out of scope: the DD-averaging proxy is what the field uses
//! (GIB, Q-plus, …).
//!
//! The build reuses the crate's existing pieces: the actor's two known hands are
//! pinned into a partial deal and the rest dealt by
//! [`fill_deals`][contract_bridge::deck::fill_deals] (as in
//! [`sampler`][crate::bidding::sample_layouts]); each layout is solved by
//! `Solver::solve_deals`; and the results fold straight into a
//! [`HistogramTable`][crate::stats::HistogramTable], whose
//! [`expected_tricks`][crate::stats::HistogramTable::expected_tricks] and
//! [`make_probability`][crate::stats::HistogramTable::make_probability] read out
//! the answer.

use crate::bidding::{
    HiddenHand, Inferences, Relative, SampleStats, sample_hidden_remnants_with_stats,
    sample_layouts_with_stats,
};
use crate::play::{Strategy, Table, View};
use crate::stats::HistogramTable;
use contract_bridge::deal::PartialDeal;
use contract_bridge::deck::fill_deals;
use contract_bridge::{Builder, Card, FullDeal, Hand, Seat, Strain};
use ddss::{
    Board, CurrentTrick, FoundPlays, NonEmptyStrainFlags, Objective, Play, Solver, Target,
    TrickCount,
};
use rand::Rng;

/// Monte-Carlo single-dummy trick distribution for a declaring side
///
/// Pins `declarer` at `seat` and `dummy` at `seat.partner()`, deals the two
/// hidden defender hands uniformly at random `n` times, solves each layout
/// double-dummy, and returns the per-(seat × strain) trick [`HistogramTable`].
/// The meaningful rows are the declaring side's (`seat` and `seat.partner()`);
/// the defenders' rows are solved too but describe *them* as declarer, which is
/// rarely what a single-dummy caller wants.
///
/// Read the result with [`HistogramTable::expected_tricks`] (mean tricks in a
/// strain) and [`HistogramTable::make_probability`] (fraction of layouts a
/// contract makes).  With `n == 0` the histogram is empty and those readers
/// return [`f64::NAN`].
///
/// # Panics
///
/// Panics if `declarer` and `dummy` are not disjoint thirteen-card hands (they
/// together form one side's 26 cards, so an overlap is a caller error).
#[must_use]
pub fn single_dummy(
    declarer: Hand,
    dummy: Hand,
    seat: Seat,
    rng: &mut impl Rng,
    n: usize,
) -> HistogramTable {
    let mut builder = Builder::new();
    builder[seat] = declarer;
    builder[seat.partner()] = dummy;
    let partial = builder
        .build_partial()
        .expect("declarer and dummy must be disjoint thirteen-card hands");

    // `fill_deals` is infinite, so `take(n)` always yields exactly `n` layouts —
    // no rejection, no starvation.  One solve per layout; the fold into a
    // `HistogramTable` is `FromIterator<TrickCountTable>` (free aggregation).
    let deals: Vec<_> = fill_deals(rng, partial).take(n).collect();
    crate::dd::solver()
        .solve_deals(&deals, NonEmptyStrainFlags::ALL)
        .into_iter()
        .collect()
}

/// Single-dummy opening lead and the double-dummy tricks it concedes
///
/// The information asymmetry that dominates real-vs-DD trick results at the
/// partscore level is the **opening lead**: a double-dummy defender always
/// finds the killing start, while a real leader leads blind (Pavlicek's actual-
/// vs-DD study: 1NT makes 67.7% at the table against 60.5% double-dummy, and
/// the gap tapers to zero as the level rises).  This scorer models exactly that
/// seam and nothing else: the leader — `declarer`'s left-hand opponent —
/// chooses a card *single-dummy*, maximizing mean defensive tricks over `n`
/// layouts consistent with what the auction showed, and the play thereafter is
/// double-dummy on the **actual** `deal`.
///
/// `inferences` must be read from the **leader's** perspective (e.g. via
/// [`Partnership::infer`][crate::bidding::Partnership::infer] on an auction prefix that
/// puts the leader on lead), so the sampled worlds respect both sides'
/// disclosures — an overcall directs partner's lead here in precisely the way
/// plain DD scoring erases.  If the reading is too tight to sample from, the
/// worlds are topped up with unconstrained layouts (a weak signal, not an
/// error).  One [`Target::Legal`] solve per world prices every candidate lead
/// at once; sequence equals share their listed score.
///
/// Returns the chosen lead and the declaring side's double-dummy tricks on
/// `deal` after it.  Ceiling, stated: play *after* trick one's first card is
/// still perfect on both sides, so declarer misguesses (the slam-level bias —
/// [`single_dummy_playout`] models exactly that seam) and later defensive
/// signalling are not modelled.
///
/// # Panics
///
/// Panics if `n == 0` (a lead cannot be chosen over zero worlds) or if `deal`
/// is not a valid full deal containing the leader's thirteen cards.
#[must_use]
pub fn single_dummy_lead_tricks(
    deal: &FullDeal,
    strain: Strain,
    declarer: Seat,
    inferences: &Inferences,
    rng: &mut (impl Rng + Send),
    n: usize,
) -> (Card, TrickCount) {
    let question = LeadQuestion {
        deal: *deal,
        strain,
        declarer,
        inferences: inferences.clone(),
    };
    single_dummy_leads(&[question], rng, n)
        .pop()
        .expect("one question yields one answer")
}

/// One opening-lead position for [`single_dummy_leads`]: the actual deal, the
/// contract's strain and declarer, and the auction reading from the leader's
/// perspective.
#[derive(Clone, Debug)]
pub struct LeadQuestion {
    /// The actual full deal the contract is played on
    pub deal: FullDeal,
    /// Trump strain of the contract
    pub strain: Strain,
    /// Declarer's absolute seat; the leader is `declarer.lho()`
    pub declarer: Seat,
    /// What the auction showed, read from the **leader's** perspective
    pub inferences: Inferences,
}

/// Batched [`single_dummy_lead_tricks`]: answer many opening-lead positions
/// with pooled double-dummy calls
///
/// Semantically identical to mapping [`single_dummy_lead_tricks`] over
/// `questions` with the same `rng` — same worlds, same leads, same tricks —
/// but the positions' solves are pooled into batched
/// [`Solver::solve_boards`] calls, so one slow board no longer stalls a tiny
/// batch, and a sampler thread draws the next worlds while the solver works:
/// wall-clock approaches the slower of sampling and total solving over the
/// pool width, instead of the sum of per-position maxima.  Prefer this
/// whenever positions are known in advance (a tournament scorer pricing
/// thousands of auctions).  `rng` is `Send` because the sampler thread
/// borrows it.
#[must_use]
pub fn single_dummy_leads(
    questions: &[LeadQuestion],
    rng: &mut (impl Rng + Send),
    n: usize,
) -> Vec<(Card, TrickCount)> {
    single_dummy_leads_with_stats(questions, rng, n).0
}

/// [`single_dummy_leads`] with each question's [`SampleStats`]: the same
/// answers for the same `rng`, plus — aligned by index with `questions` — how
/// many of the leader's `n` worlds the auction reading accepted and how many
/// were topped up unconstrained ([`fallback`][SampleStats::fallback])
///
/// # Panics
///
/// As [`single_dummy_leads`].
#[must_use]
pub fn single_dummy_leads_with_stats(
    questions: &[LeadQuestion],
    rng: &mut (impl Rng + Send),
    n: usize,
) -> (Vec<(Card, TrickCount)>, Vec<SampleStats>) {
    assert!(n > 0, "a lead needs at least one sampled world");
    // Sampling and solving overlap: a scoped thread owns `rng` and samples
    // the questions in order, while this thread (where the solver must stay)
    // solves whatever the sampler has ready.  The draws happen in the same
    // order as a serial loop and each world's DD score does not depend on its
    // batch, so the answers are identical; wall time approaches the slower
    // phase instead of the sum.
    let solver = crate::dd::solver();
    let mut found = Vec::with_capacity(questions.len() * (n + 1));
    let sampling = std::thread::scope(|scope| {
        let (tx, rx) = std::sync::mpsc::channel();
        let sampler = scope.spawn(move || {
            questions
                .iter()
                .map(|question| {
                    let (objectives, stats) = lead_objectives(question, rng, n);
                    // The receiver outlives every send unless this thread's
                    // caller already panicked; nothing is lost either way.
                    let _ = tx.send(objectives);
                    stats
                })
                .collect::<Vec<_>>()
        });
        // `recv` waits for the next question, and `try_iter` adds every
        // question already sampled, so batches grow while DD is the slower
        // phase.
        while let Ok(first) = rx.recv() {
            let batch: Vec<_> = first.into_iter().chain(rx.try_iter().flatten()).collect();
            found.extend(solver.solve_boards(&batch));
        }
        sampler
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    });

    let answers = questions
        .iter()
        .zip(found.chunks_exact(n + 1))
        .map(|(question, chunk)| {
            let (actual, worlds) = chunk.split_last().expect("chunks are n + 1 long");
            let lead = pick_lead(question.deal[question.declarer.lho()], worlds);

            // SAFETY: a defensive trick count is at most 13, so the
            // subtraction and the conversion back cannot fail.
            #[allow(clippy::cast_possible_truncation)]
            let tricks = TrickCount::try_new(13 - score_of(&actual.plays, lead) as u8)
                .expect("13 minus a trick count is a trick count");
            (lead, tricks)
        })
        .collect();
    (answers, sampling)
}

/// `n` worlds for a blind opening lead from `hand` at `leader`
///
/// Worlds come from inside `inferences`, the auction read from the leader's
/// seat.  A tight or jointly infeasible reading is topped up unconstrained,
/// so the lead is still chosen over `n` worlds.
fn lead_worlds(
    hand: Hand,
    leader: Seat,
    inferences: &Inferences,
    rng: &mut impl Rng,
    n: usize,
) -> (Vec<FullDeal>, SampleStats) {
    let (mut worlds, mut stats) = sample_layouts_with_stats(hand, leader, inferences, rng, n);
    if worlds.len() < n {
        let mut builder = Builder::new();
        builder[leader] = hand;
        let partial = builder
            .build_partial()
            .expect("one thirteen-card hand is a valid partial deal");
        stats.fallback = n - worlds.len();
        stats.fallback_draws = stats.fallback;
        worlds.extend(fill_deals(rng, partial).take(stats.fallback));
    }
    (worlds, stats)
}

/// The trick-one [`Target::Legal`] solve of `world` with `leader` on lead
///
/// A legal-solve score is the tricks the *defense* takes after that lead with
/// perfect play thereafter.
fn lead_objective(world: FullDeal, strain: Strain, leader: Seat) -> Objective {
    Objective {
        board: Board::try_new(world.into(), CurrentTrick::new(strain, leader))
            .expect("a full deal at trick one is a valid board"),
        target: Target::Legal,
    }
}

/// The lead of `hand` with the most defensive tricks summed over `worlds`
///
/// Every card of the leader's hand is legal at trick one, so each solve scores
/// all of them.  `max_by_key` keeps a deterministic tie-break: the last
/// maximum in the hand's fixed iteration order.
fn pick_lead(hand: Hand, worlds: &[FoundPlays]) -> Card {
    let mut totals: Vec<(Card, u64)> = hand.into_iter().map(|card| (card, 0)).collect();
    for world in worlds {
        for (card, total) in &mut totals {
            *total += score_of(&world.plays, *card);
        }
    }
    totals
        .into_iter()
        .max_by_key(|&(_, total)| total)
        .expect("the leader holds thirteen cards")
        .0
}

/// One lead question's trick-one solves: `n` sampled worlds, then the actual
/// deal
///
/// The lead is chosen from the sampled worlds only (no peeking at the real
/// layout), and the actual deal's entry converts the chosen lead into
/// declarer tricks as `13 − defensive tricks`.
fn lead_objectives(
    question: &LeadQuestion,
    rng: &mut impl Rng,
    n: usize,
) -> (Vec<Objective>, SampleStats) {
    let leader = question.declarer.lho();
    let (mut worlds, stats) =
        lead_worlds(question.deal[leader], leader, &question.inferences, rng, n);
    worlds.push(question.deal);
    let objectives = worlds
        .into_iter()
        .map(|world| lead_objective(world, question.strain, leader))
        .collect();
    (objectives, stats)
}

/// Solved score of `card` among `plays`, matching its sequence equals
///
/// A [`Target::Legal`] solve lists one [`Play`] per sequence; a candidate
/// matches the play whose `card` or `equals` holds its rank.  An absent card
/// scores zero (it was not legal in that position).
fn score_of(plays: &[Play], card: Card) -> u64 {
    plays
        .iter()
        .find(|play| {
            card.suit == play.card.suit
                && (card.rank == play.card.rank || play.equals.contains(card.rank))
        })
        .map_or(0, |play| u64::from(u8::from(play.score)))
}

/// What the single-dummy declarer optimizes at each decision
///
/// Mean tricks and making a contract are different objectives: twelve sure
/// tricks make six, while a line worth thirteen in 80% of layouts and ten in
/// the rest averages 12.4 tricks yet fails six one time in five.  The default
/// [`MeanTricks`][Self::MeanTricks] has no contract level and so cannot play
/// safe for one; [`Make`][Self::Make] can.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DeclarerObjective {
    /// Maximize declarer's mean tricks over the sampled worlds (the shipped
    /// default — overtrick-greedy, contract-blind)
    #[default]
    MeanTricks,
    /// Maximize the share of sampled worlds in which declarer's side takes at
    /// least this many tricks in all (`6 + level`), ties broken by mean
    /// tricks — a safety-play declarer.  A target above thirteen never makes,
    /// so it degenerates to [`MeanTricks`][Self::MeanTricks].
    Make(u8),
}

/// Pick declarer's card from per-world `Target::Legal` solves
///
/// `won` is the tricks declarer's side has already taken in completed tricks;
/// each solved score counts the rest, the current trick included.  Ties keep
/// a deterministic order: the last maximum in `candidates`' fixed order, as in
/// the lead scorer.
fn pick_declarer_card(
    candidates: &[Card],
    worlds: &[FoundPlays],
    objective: DeclarerObjective,
    won: u8,
) -> Card {
    match objective {
        DeclarerObjective::MeanTricks => {
            // Total declarer-side tricks per candidate across the worlds.
            let mut totals: Vec<(Card, u64)> = candidates.iter().map(|&card| (card, 0)).collect();
            for world in worlds {
                for (card, total) in &mut totals {
                    *total += score_of(&world.plays, *card);
                }
            }
            totals
                .into_iter()
                .max_by_key(|&(_, total)| total)
                .expect("a non-forced turn has candidates")
                .0
        }
        DeclarerObjective::Make(need) => {
            // (worlds made, total tricks) per candidate, compared
            // lexicographically: making first, mean tricks as the tie-break.
            let mut tallies: Vec<(Card, (u64, u64))> =
                candidates.iter().map(|&card| (card, (0, 0))).collect();
            for world in worlds {
                for (card, (makes, total)) in &mut tallies {
                    let tricks = score_of(&world.plays, *card);
                    *makes += u64::from(u64::from(won) + tricks >= u64::from(need));
                    *total += tricks;
                }
            }
            tallies
                .into_iter()
                .max_by_key(|&(_, tally)| tally)
                .expect("a non-forced turn has candidates")
                .0
        }
    }
}

/// The trick in progress as the solver sees it
fn current_trick(view: &View<'_>) -> CurrentTrick {
    CurrentTrick::from_slice(view.strain(), view.leader(), view.trick())
        .expect("a tracked trick holds at most three distinct cards")
}

/// The omniscient player: the double-dummy best card of the actual deal
///
/// It is handed the full deal out of band and reads only the cards played
/// from its [`View`], so the cheating is its caller's stated choice, not a
/// leak of the [`Table`].  Seated in all four chairs it reproduces the
/// double-dummy trick count.
pub struct DoubleDummy<'a> {
    solver: &'a Solver,
    deal: FullDeal,
}

impl<'a> DoubleDummy<'a> {
    /// An oracle for the table playing `deal`
    #[must_use]
    pub const fn new(solver: &'a Solver, deal: FullDeal) -> Self {
        Self { solver, deal }
    }
}

impl Strategy for DoubleDummy<'_> {
    fn play_card(&mut self, view: &View<'_>) -> Card {
        // Forced (a single sequence): play it without solving.  Also
        // load-bearing: DDS mode-0 answers a single-choice position with the
        // sentinel score −2, which ddss rejects as invalid.
        if let [only] = view.distinct_plays()[..] {
            return only;
        }
        let mut remaining = Builder::from(PartialDeal::from(self.deal));
        for seat in Seat::ALL {
            remaining[seat] -= view.played(seat);
        }
        let board = Board::try_new(
            remaining
                .build_partial()
                .expect("the tracked position is a valid partial deal"),
            current_trick(view),
        )
        .expect("the tracked position is a valid board");
        let found = self.solver.solve_board(&Objective {
            board,
            target: Target::Legal,
        });
        // Target::Legal sorts plays by score descending: the first is the
        // double-dummy best for the side to move.
        found
            .plays
            .first()
            .expect("a position with a choice has legal plays")
            .card
    }
}

/// The Monte-Carlo double-dummy player, for any seat
///
/// At each decision it samples `worlds` layouts of the cards its [`View`]
/// cannot locate, inside the seat's reading of the auction
/// ([`View::inferences`]) and the show-outs so far, solves each double-dummy
/// and plays the card with the best outcome over them.  It never sees a
/// hidden card.
///
/// - **The opening lead** maximizes mean defensive tricks, as
///   [`single_dummy_leads`] does: same worlds, same card for the same `rng`.
/// - **Declarer and dummy turns** maximize the [`DeclarerObjective`], as
///   [`single_dummy_playout`] does.
/// - **A defender's later turns** maximize mean defensive tricks over worlds
///   that deal declarer's and partner's unseen cards
///   ([`sample_hidden_remnants`][crate::bidding::sample_hidden_remnants]).
/// - **Forced turns** (one legal sequence) are played without solving.
///
/// One player can sit in every seat of a [`Table`]: it keeps nothing between
/// decisions but its `rng` and its [`stats`][Self::stats].
pub struct MonteCarlo<'a, R> {
    solver: &'a Solver,
    rng: &'a mut R,
    worlds: usize,
    objective: DeclarerObjective,
    stats: SampleStats,
}

impl<'a, R: Rng> MonteCarlo<'a, R> {
    /// A player that samples `worlds` layouts per decision from `rng`
    ///
    /// # Panics
    ///
    /// Panics if `worlds == 0`: a card cannot be chosen over zero worlds.
    #[must_use]
    pub fn new(solver: &'a Solver, rng: &'a mut R, worlds: usize) -> Self {
        assert!(worlds > 0, "a decision needs at least one sampled world");
        Self {
            solver,
            rng,
            worlds,
            objective: DeclarerObjective::default(),
            stats: SampleStats::default(),
        }
    }

    /// Set what declarer's choices optimize (default: mean tricks)
    #[must_use]
    pub const fn objective(mut self, objective: DeclarerObjective) -> Self {
        self.objective = objective;
        self
    }

    /// The sampling of every non-forced decision so far, summed
    /// ([`requested`][SampleStats::requested] is `worlds` per decision;
    /// [`fallback`][SampleStats::fallback] counts the worlds topped up
    /// because the auction reading starved)
    #[must_use]
    pub const fn stats(&self) -> SampleStats {
        self.stats
    }

    /// The blind opening lead over `self.worlds` worlds
    fn lead(&mut self, view: &View<'_>, inferences: &Inferences) -> Card {
        let (hand, leader) = (view.hand(), view.seat());
        let (worlds, sampled) = lead_worlds(hand, leader, inferences, self.rng, self.worlds);
        self.stats += sampled;
        let objectives: Vec<Objective> = worlds
            .into_iter()
            .map(|world| lead_objective(world, view.strain(), leader))
            .collect();
        pick_lead(hand, &self.solver.solve_boards(&objectives))
    }

    /// The pick among `candidates` after the opening lead: best outcome over
    /// `self.worlds` worlds consistent with the view
    ///
    /// Declarer and dummy turns optimize `self.objective`.  A defender
    /// maximizes its side's mean tricks.
    fn line(&mut self, view: &View<'_>, inferences: &Inferences, candidates: &[Card]) -> Card {
        let seat = view.seat();
        let dummy_seat = view.dummy_seat();
        let dummy = view.dummy().expect("dummy is exposed after the lead");
        // The two hands this seat cannot see, clockwise from its left: both
        // defenders for declarer, declarer and partner for a defender.
        let (lho, partner, rho) = (
            (seat.lho(), Relative::Lho),
            (seat.partner(), Relative::Partner),
            (seat.rho(), Relative::Rho),
        );
        let [(first, first_is), (second, second_is)] = if partner.0 == dummy_seat {
            [lho, rho]
        } else if lho.0 == dummy_seat {
            [partner, rho]
        } else {
            [lho, partner]
        };
        let hidden = |seat, who| HiddenHand {
            who,
            played: view.played(seat),
            may: view.may_hold(seat),
        };
        let (worlds, sampled) = sample_hidden_remnants_with_stats(
            view.unseen(),
            hidden(first, first_is),
            hidden(second, second_is),
            inferences,
            self.rng,
            self.worlds,
        );
        self.stats += sampled;
        let trick = current_trick(view);
        let objectives: Vec<Objective> = worlds
            .into_iter()
            .map(|(one, other)| {
                let mut builder = Builder::default();
                builder[seat] = view.hand();
                builder[dummy_seat] = dummy;
                builder[first] = one;
                builder[second] = other;
                Objective {
                    board: Board::try_new(
                        builder
                            .build_partial()
                            .expect("a world splits the unseen pool disjointly"),
                        trick.clone(),
                    )
                    .expect("a sampled world respects hand sizes and show-outs"),
                    target: Target::Legal,
                }
            })
            .collect();

        // A legal-solve score is the tricks of the side to move, so the same
        // maximum serves either side.
        let objective = if seat == view.declarer() {
            self.objective
        } else {
            DeclarerObjective::MeanTricks
        };
        pick_declarer_card(
            candidates,
            &self.solver.solve_boards(&objectives),
            objective,
            view.declarer_tricks(),
        )
    }
}

impl<R: Rng> Strategy for MonteCarlo<'_, R> {
    /// # Panics
    ///
    /// Panics if the table gave this seat no reading
    /// ([`Table::with_inferences`]): a silent default would change what the
    /// worlds are sampled from without saying so.
    fn play_card(&mut self, view: &View<'_>) -> Card {
        let inferences = view
            .inferences()
            .expect("the Monte-Carlo player needs its seat's reading of the auction");
        if view.dummy().is_none() {
            return self.lead(view, inferences);
        }
        match view.distinct_plays()[..] {
            [only] => only,
            ref candidates => self.line(view, inferences, candidates),
        }
    }
}

/// Single-dummy declarer playout: a fallible declarer against perfect defense
///
/// The dual of [`single_dummy_leads`]: where that scorer prices the
/// *defenders'* information asymmetry (the blind opening lead), this one
/// prices *declarer's* — the misguesses double-dummy scoring erases, which
/// dominate real-vs-DD results at the slam level where a DD declarer picks
/// every two-way queen, drops every offside singleton king, and finds every
/// squeeze.  Given the reached contract and the opening `lead` (choose it
/// with [`single_dummy_lead_tricks`] to compose both seams — or take the
/// actual deal's double-dummy lead to isolate this one), the deal is played
/// out card by card:
///
/// - **Declarer and dummy turns** choose single-dummy: `k` worlds consistent
///   with declarer's view — the defenders' unseen cards split at their
///   remaining sizes, hard-constrained by remembered show-outs and
///   soft-constrained by the auction reading
///   ([`sample_hidden_remnants`][crate::bidding::sample_hidden_remnants])
///   — are solved double-dummy, and the candidate with the best mean
///   declarer outcome is played on the **actual** deal.  This objective is
///   contract-blind: it will risk the contract for an overtrick whenever the
///   risky line's mean is higher — [`single_dummy_playout_with`] takes a
///   [`DeclarerObjective::Make`] target instead.
/// - **Defender turns** play the double-dummy best card of the actual
///   position (perfect defense — the conservative side kept from plain DD).
/// - **Forced turns** (one legal sequence) are played without solving.
///
/// `inferences` must be read from **declarer's** perspective (e.g. via
/// [`Partnership::infer`][crate::bidding::Partnership::infer] on an auction prefix that
/// puts declarer to act), so the sampled worlds respect both defenders'
/// disclosures.
///
/// Returns declarer's tricks on `deal`.  Ceiling, stated: the defenders are
/// omniscient — they defend double-dummy against the actual layout and are
/// never fooled by declarer's line — so this bracket is *pessimistic* for
/// declarer everywhere (real defenders err after trick one too, which is not
/// modelled).  At the slam boundary, where the lead seam has tapered out,
/// that makes plain DD the optimist end and this the pessimist, with the
/// table result between (Pavlicek: actual − DD ≈ −1.3pp of make-rate at
/// small slams, −6.0pp at grands).
///
/// # Panics
///
/// Panics if `k == 0` (a line cannot be chosen over zero worlds), if `lead`
/// is not in the opening leader's hand, or if `deal` is not a valid full
/// deal.
#[must_use]
pub fn single_dummy_playout(
    deal: &FullDeal,
    strain: Strain,
    declarer: Seat,
    lead: Card,
    inferences: &Inferences,
    rng: &mut impl Rng,
    k: usize,
) -> TrickCount {
    single_dummy_playout_with(
        deal,
        strain,
        declarer,
        lead,
        inferences,
        rng,
        k,
        DeclarerObjective::MeanTricks,
    )
}

/// [`single_dummy_playout`] with an explicit declarer objective
///
/// [`DeclarerObjective::MeanTricks`] is exactly [`single_dummy_playout`] —
/// same worlds, same cards, same result for the same `rng`.
/// [`DeclarerObjective::Make`] instead plays each declarer-side decision for
/// the share of sampled worlds that reach the target (a safety-play
/// declarer), breaking ties by mean tricks.  The defenders are unchanged:
/// double-dummy trick maximization on the actual position, which on a known
/// layout also defeats any contract that can be defeated.
///
/// # Panics
///
/// As [`single_dummy_playout`].
#[must_use]
// Each argument is a distinct fact of the position, as in `single_dummy_declarer_tricks`.
#[allow(clippy::too_many_arguments)]
pub fn single_dummy_playout_with(
    deal: &FullDeal,
    strain: Strain,
    declarer: Seat,
    lead: Card,
    inferences: &Inferences,
    rng: &mut impl Rng,
    k: usize,
    objective: DeclarerObjective,
) -> TrickCount {
    single_dummy_playout_with_stats(deal, strain, declarer, lead, inferences, rng, k, objective).0
}

/// [`single_dummy_playout_with`] with its [`SampleStats`]: the same tricks for
/// the same `rng`, plus the sampling of every non-forced declarer decision
/// summed ([`requested`][SampleStats::requested] is `k` per decision;
/// [`fallback`][SampleStats::fallback] counts the worlds topped up hard-only
/// because the soft auction reading starved)
///
/// # Panics
///
/// As [`single_dummy_playout`].
#[must_use]
// Each argument is a distinct fact of the position, as in `single_dummy_declarer_tricks`.
#[allow(clippy::too_many_arguments)]
pub fn single_dummy_playout_with_stats(
    deal: &FullDeal,
    strain: Strain,
    declarer: Seat,
    lead: Card,
    inferences: &Inferences,
    rng: &mut impl Rng,
    k: usize,
    objective: DeclarerObjective,
) -> (TrickCount, SampleStats) {
    assert!(k > 0, "a declarer line needs at least one sampled world");
    assert!(
        deal[declarer.lho()].contains(lead),
        "the opening lead must come from the leader's hand"
    );
    let mut table =
        Table::new(*deal, declarer, strain).with_inferences(declarer, inferences.clone());
    table
        .play(lead)
        .expect("any card of the leader's hand is a legal opening lead");
    let solver = crate::dd::solver();
    let mut line = MonteCarlo::new(&solver, rng, k).objective(objective);
    let mut defense = DoubleDummy::new(&solver, *deal);
    let tricks = table
        .run(&mut line, &mut defense)
        .expect("both players choose among the legal plays");
    (
        TrickCount::try_new(tricks).expect("at most thirteen tricks"),
        line.stats(),
    )
}

/// Blind lead, then single-dummy declarer play: the table-proxy bracket
///
/// Composes the two modelled information seams: the opening leader chooses
/// blind over `n` worlds inside the auction's readings
/// ([`single_dummy_lead_tricks`]),
/// then declarer plays the deal out single-dummy over `k` worlds per decision
/// ([`single_dummy_playout`]).  `leader_inferences` reads the auction from
/// the leader's seat and `declarer_inferences` from declarer's — the two
/// views differ (each knows their own hand and reads the other side's
/// calls).
///
/// Returns the chosen lead and **both endpoints' tricks on `deal`**, in
/// composition order: the lead endpoint (double-dummy play after the blind
/// lead — the optimist at slam level, where Pavlicek's after-lead table says
/// DD play overrates declarer by ≈7pp of make-rate) and the playout endpoint
/// (the fallible declarer — the pessimist, its misguess haircut measured
/// ≈1.5× the real one).  Per level and in aggregate, the table make-rate
/// sits between the pair — a calibration statement per arm, not a bound per
/// board nor on an A/B delta; a
/// per-level λ-mixture of the two is the calibrated point estimate
/// (`sd_blend` in the measurement harnesses).  Both come from the *same*
/// composed run — the playout starts from the very lead the first endpoint
/// priced — so the pair is coherent per board, not two independent draws.
///
/// # Panics
///
/// Panics if `n == 0` or `k == 0`, or if `deal` is not a valid full deal.
#[must_use]
// Each argument is a distinct fact of the position, as in `sample_layouts_replay`.
#[allow(clippy::too_many_arguments)]
pub fn single_dummy_declarer_tricks(
    deal: &FullDeal,
    strain: Strain,
    declarer: Seat,
    leader_inferences: &Inferences,
    declarer_inferences: &Inferences,
    rng: &mut (impl Rng + Send),
    n: usize,
    k: usize,
) -> (Card, TrickCount, TrickCount) {
    let (lead, lead_tricks, tricks, _) = single_dummy_declarer_tricks_with_stats(
        deal,
        strain,
        declarer,
        leader_inferences,
        declarer_inferences,
        rng,
        n,
        k,
    );
    (lead, lead_tricks, tricks)
}

/// [`single_dummy_declarer_tricks`] with the [`SampleStats`] of both
/// endpoints, `[lead, playout]`: the same lead and tricks for the same `rng`,
/// plus the leader's `n` worlds ([`single_dummy_leads_with_stats`]) and the
/// playout's summed per-decision worlds ([`single_dummy_playout_with_stats`])
///
/// # Panics
///
/// As [`single_dummy_declarer_tricks`].
#[must_use]
// Each argument is a distinct fact of the position, as in `sample_layouts_replay`.
#[allow(clippy::too_many_arguments)]
pub fn single_dummy_declarer_tricks_with_stats(
    deal: &FullDeal,
    strain: Strain,
    declarer: Seat,
    leader_inferences: &Inferences,
    declarer_inferences: &Inferences,
    rng: &mut (impl Rng + Send),
    n: usize,
    k: usize,
) -> (Card, TrickCount, TrickCount, [SampleStats; 2]) {
    let question = LeadQuestion {
        deal: *deal,
        strain,
        declarer,
        inferences: leader_inferences.clone(),
    };
    let (mut answers, mut sampling) = single_dummy_leads_with_stats(&[question], rng, n);
    let (lead, lead_tricks) = answers.pop().expect("one question yields one answer");
    let lead_stats = sampling.pop().expect("one question yields one answer");
    let (tricks, playout_stats) = single_dummy_playout_with_stats(
        deal,
        strain,
        declarer,
        lead,
        declarer_inferences,
        rng,
        k,
        DeclarerObjective::MeanTricks,
    );
    (lead, lead_tricks, tricks, [lead_stats, playout_stats])
}

#[cfg(test)]
mod tests;
