//! Rule lists as hand classifiers
//!
//! [`Rules`] is the authored form of a [`Classifier`]: an ordered list of
//! [`Rule`]s, each tying a call to a [`Constraint`] with a weight.  The logit
//! of a call is the **maximum** of `weight + constraint` over its rules —
//! alternative justifications for the same call do not multiply its
//! probability.
//!
//! Weights are soft priority in **centinats** — hundredths of a nat, so `155`
//! is a weight of 1.55.  A gap of about 300 is near-deterministic after
//! softmax.  The unit is integral on purpose: two rules either agree on a rung
//! exactly or they do not, and a book diagnostic can rely on that equality.
//! Under `f32` it could not — several tables build a declining ladder by
//! repeated subtraction, and the rounding drifted a rung off the literal it was
//! meant to match at some sites but not others.
//!
//! Equal weight on the same call is therefore a *claim*: that two rules are
//! alternative justifications of one bid, which the reader already unions
//! ([`Inferences`][super::inference::Inferences] disjoins every matching rule's
//! projection).  Such a pair says nothing a single rule with an
//! [`EnvelopeUnion`] constraint does not, so prefer authoring the union.
//! Differing weights are the opposite — an authored precedence, where the lower
//! rule speaks only for hands the higher one rejects.
//!
//! # Delegated choice
//!
//! A table may author only the **admissible set** and leave the choice among
//! the admitted calls to another classifier ([`Rules::choose_by`]): the
//! chooser's logits replace the admitted calls', every other call stays at
//! `-∞`.  That is the restriction rule of the proposal hook
//! (`docs/ai-bidder/logit-calibration.md` §4) made a node: the readings,
//! alerts and the fall-through are the table's as before — a hand the table
//! rejects, or one the chooser gives no finite mass on any admitted call, has
//! no mass here and falls through to the floor like any rejected table — and
//! only the selection is the chooser's.  The `bba` system
//! (`docs/bba-system.md`) is built from these: BBA's walked bands as the
//! admissible set, our own floor as the chooser.

use super::Map;
use super::array::Logits;
use super::constraint::{
    Constraint, ConstraintDependencies, Description, ProjectionDependencies, ProjectionKind,
};
use super::context::Context;
use super::inference::{Envelope, EnvelopeUnion, ReadingProfile};
use super::trie::Classifier;
use contract_bridge::Hand;
use contract_bridge::auction::{Auction, Call};
use core::fmt;
use core::panic::Location;
use std::collections::HashMap;
use std::sync::Arc;

/// A weight in centinats as the logit it contributes
///
/// Division, never multiplication by `0.01`: `i16 → f32` is exact and IEEE
/// division is correctly rounded, so `nats(155)` is bit-for-bit the `1.55f32`
/// this book authored before the unit change.  `x * 0.01` is not.
#[must_use]
const fn nats(centinats: i16) -> f32 {
    centinats as f32 / 100.0
}

/// A per-call alert: the name of the artificial convention a rule's call shows
///
/// In real bridge an artificial call is *alerted* so the opponents read it as the
/// convention rather than as natural.  Per-call alerts are the whole of a
/// system's identity — even a strong club announces itself through its
/// opening's own alert.  Here an alert does two jobs: it is the build-time
/// **gate** (`[`Rules::alert`]` stamps a block, [`Rules::gated`] ships only the
/// active variant), and it marks a call as artificial so the inference reader
/// suppresses the natural single-suit reading and projects the convention instead.
///
/// The newtype is open — each convention mints its own alert as a constant, such
/// as `const STAYMAN: Alert = Alert("stayman");`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Alert(pub &'static str);

/// A face-of-auction predicate gating a rule's liveness (see [`Rules::face`])
type FaceGate = Arc<dyn Fn(&Context<'_>) -> bool + Send + Sync>;

/// Identity of a pure, hand-independent face recognizer.
///
/// Public [`Rules::face`] predicates stay opaque and are evaluated at every
/// authored occurrence.  Internal tables may opt a recognizer into this
/// identity contract when repeated occurrences are exactly the same pure
/// predicate.  The compiled executor can then evaluate it lazily at its first
/// declaration-order occurrence and reuse that bit for the rest of one
/// immutable decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct FaceId {
    family: &'static str,
    variant: u8,
}

impl FaceId {
    pub(crate) const fn new(family: &'static str, variant: u8) -> Self {
        Self { family, variant }
    }
}

/// A single bidding rule: a call justified by a constraint
#[derive(Clone)]
pub struct Rule {
    call: Call,
    weight: i16,
    when: Arc<dyn Constraint>,
    label: &'static str,
    alert: Option<Alert>,
    penalty: bool,
    natural: bool,
    face: Option<FaceGate>,
    face_id: Option<FaceId>,
    origin: &'static Location<'static>,
}

impl Rule {
    /// The call this rule justifies
    #[must_use]
    pub const fn call(&self) -> Call {
        self.call
    }

    /// The weight (soft priority) of this rule, in **centinats**
    ///
    /// See the [module documentation][self] for the unit.  Integral so that two
    /// rules either agree on a rung exactly or do not — the equality a book
    /// diagnostic can rely on, which `f32` could not give once a weight was
    /// ever *computed* rather than authored.
    #[must_use]
    pub const fn weight(&self) -> i16 {
        self.weight
    }

    /// Where this rule was authored, for build-time diagnostics
    ///
    /// Captured by `#[track_caller]` at [`Rules::rule`].  Two rules colliding on
    /// one call at one weight mean something quite different depending on
    /// whether one author wrote both or two authors each wrote one, and only
    /// the origin can tell them apart — the row layer's `Pattern` carries the
    /// *auction* it attaches to, never the source site.
    #[must_use]
    pub const fn origin(&self) -> &'static Location<'static> {
        self.origin
    }

    /// The human-readable meaning of this rule, or `""` if unlabeled
    ///
    /// Set with [`Rules::note`].  Feeds the description corpus and any
    /// `explain()`-style tooling that names a bid's meaning; the empty default
    /// keeps the 510 authored rules churn-free until a meaning is worth adding.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        self.label
    }

    /// The [`Alert`] this rule carries, or [`None`] if its call is natural
    ///
    /// Set per block with [`Rules::alert`].  An unalerted rule is always live; an
    /// alerted one survives [`Rules::gated`] only when its alert is active.  This
    /// is how one book holds two convention variants (e.g. Puppet vs European
    /// 1NT responses) and authors only the selected one into the trie.
    #[must_use]
    pub const fn alert(&self) -> Option<Alert> {
        self.alert
    }

    /// Whether this rule's call is **penalty-oriented** — a pass/double-inversion
    /// trigger
    ///
    /// Set with [`Rules::penalty`].  Marks a double that starts or continues a
    /// penalty process (a natural penalty double, a cards/values double whose
    /// point is to punish their runout), as opposed to a takeout, negative,
    /// responsive, support or lead-directing double.  Orthogonal to
    /// [`alert`][Self::alert]: alerting is *disclosure*, this is the reading
    /// switch, and the shipped natural `(1NT) X` is a penalty trigger that is
    /// not alerted.  See `docs/pdi.md`.
    #[must_use]
    pub const fn penalty_oriented(&self) -> bool {
        self.penalty
    }

    /// Whether this rule is **declared natural** despite flooring a suit its
    /// call does not name
    ///
    /// Set with [`Rules::natural`].  Read only by the alert invariants
    /// (`artificial_calls_are_alerted`, the row package check), which class a
    /// rule as artificial when its projection floors another suit at four.
    /// That is per rule, so a natural call whose *other* rules do not floor
    /// the suit — a `1NT` rebid that is balanced or 5m-4♥ — needs this to say
    /// so.  It weighs nothing and never reaches the reading.
    #[must_use]
    pub const fn declared_natural(&self) -> bool {
        self.natural
    }

    /// Whether this rule is live on the current face of the auction
    ///
    /// A rule with a [`Rules::face`] gate exists only on faces where the gate
    /// holds — bidder ([`eval`][Self::eval]) and reader (the inference
    /// consult sites) both check it, so the two cannot drift.  Ungated rules
    /// are always live.
    #[must_use]
    pub fn face_live(&self, context: &Context<'_>) -> bool {
        self.face.as_ref().is_none_or(|face| face(context))
    }

    /// The logit this rule contributes for a hand
    #[must_use]
    pub fn eval(&self, hand: Hand, context: &Context<'_>) -> f32 {
        if !self.face_live(context) {
            return f32::NEG_INFINITY;
        }
        nats(self.weight) + self.when.eval(hand, context)
    }

    /// Runtime facts this rule's bidder-side evaluation may consult.
    ///
    /// An opaque face gate is conservatively treated as depending on every
    /// fact.  It remains evaluated before the constraint, exactly as in
    /// [`eval`][Self::eval].
    #[must_use]
    pub fn dependencies(&self) -> ConstraintDependencies {
        if self.face.is_some() {
            ConstraintDependencies::ALL
        } else {
            self.when.dependencies()
        }
    }

    /// Runtime dependencies of the constraint's four reading folds.
    #[must_use]
    pub fn projection_dependencies(&self) -> ProjectionDependencies {
        self.when.projection_dependencies()
    }

    /// The constraint's meaning as a [`Description`]
    ///
    /// Renders the *actual* constraint behind the call — `15–17 HCP, and
    /// balanced` — rather than the hand-authored [`label`][Self::label] or a
    /// structurally-guessed gloss.  This is the readable face of a book: the
    /// meaning is read straight from the logic it bids on, so the two cannot
    /// drift.  A bare [`pred`][super::constraint::pred] renders
    /// [`Opaque`][Description::Opaque]; use
    /// [`described`][super::constraint::described] to give one a meaning.
    #[must_use]
    pub fn describe(&self) -> Description {
        self.when.describe()
    }

    /// The forward [`Envelope`] this rule's constraint implies
    ///
    /// The reading-side dual of [`eval`][Self::eval]: where `eval` scores a
    /// known hand, `project` reports the per-suit length and point ranges every
    /// hand the rule accepts must fall within — what a *partner* who saw only
    /// the call may assert.  Mirrors [`describe`][Self::describe] (both delegate
    /// to the constraint fold); sound by construction (see
    /// [`Constraint::project`]).
    #[must_use]
    pub fn project(&self, context: &Context<'_>) -> Envelope {
        // ponytail: hull the envelope union to a single box, so the
        // alert/`artificial` checks and `authored_reading` stay on `Envelope`.
        // The overlay that the sampler consumes uses
        // [`project_union`][Self::project_union] to keep the boxes when
        // `ReadingProfile::envelope_union` is on.
        self.when.project(context).hull()
    }

    /// The forward reading as a union of boxes — [`project`][Self::project]
    /// without the hull
    ///
    /// The overlay [`Inferences::read`][super::inference::Inferences] feeds the
    /// sampler; keeps the disjunctive boxes under
    /// [`envelope_union`][field@crate::bidding::inference::ReadingProfile::envelope_union]
    /// (off → one box, the hull).
    #[must_use]
    pub fn project_union(&self, context: &Context<'_>) -> super::inference::EnvelopeUnion {
        self.when.project(context)
    }

    /// The **two-sided** envelope of this rule's constraint — floors and
    /// ceilings ([`Constraint::project_band`])
    ///
    /// What a *declined* call asserts: a passed hand satisfied some Pass
    /// rule's gate, so it lies within the union of the gates' bands.  The
    /// reading-side fold behind
    /// [`pass`][field@crate::bidding::ReadingProfile::pass].
    #[must_use]
    pub fn project_band(&self, context: &Context<'_>) -> Envelope {
        self.when.project_band(context).hull()
    }

    /// The two-sided band as a union of boxes — [`project_band`][Self::project_band]
    /// without the hull (the envelope-union overlay's Pass reading)
    #[must_use]
    pub fn project_band_union(&self, context: &Context<'_>) -> super::inference::EnvelopeUnion {
        self.when.project_band(context)
    }

    /// The two-sided band of this rule's **negation** as a union of boxes
    /// ([`Constraint::project_complement`])
    ///
    /// What a made bid asserts about a sibling rule it declined: under argmax
    /// selection a hand inside a strictly heavier sibling gate could not have
    /// made this bid, so it lies in the gate's complement.
    #[must_use]
    pub fn project_complement_union(
        &self,
        context: &Context<'_>,
    ) -> super::inference::EnvelopeUnion {
        self.when.project_complement(context)
    }

    /// The **agreement** this rule announces, as a union of boxes
    /// ([`Constraint::announce`])
    ///
    /// The disclosure twin of [`project_union`][Self::project_union].  Identical to
    /// it unless the rule's constraint used
    /// [`announced`][super::constraint::announced], which is what keeps the two
    /// overlays byte-identical everywhere the split is not deliberately taken.
    #[must_use]
    pub fn announce_union(&self, context: &Context<'_>) -> super::inference::EnvelopeUnion {
        self.when.announce(context)
    }
}

impl fmt::Debug for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Rule")
            .field("call", &self.call)
            .field("weight", &self.weight)
            .field("label", &self.label)
            .field("alert", &self.alert)
            .field("face", &self.face.is_some())
            .finish_non_exhaustive()
    }
}

/// An ordered list of [`Rule`]s acting as a [`Classifier`]
#[derive(Clone, Debug, Default)]
pub struct Rules {
    rules: Vec<Rule>,
    /// Who chooses among the admitted calls, when not the weights
    /// ([`choose_by`][Self::choose_by])
    chooser: Option<Arc<dyn Classifier>>,
    /// Points added to the profile's strength dial while this table
    /// classifies ([`with_strength_dial`][Self::with_strength_dial])
    strength_dial: u8,
}

impl Rules {
    /// Construct an empty rule list
    #[must_use]
    pub const fn new() -> Self {
        Self {
            rules: Vec::new(),
            chooser: None,
            strength_dial: 0,
        }
    }

    /// Wrap one [`Rule`] as a singleton list
    ///
    /// The regrouping seam for the row layer ([`rows`][super::rows]): a table
    /// split into rows reassembles through [`chain`][Self::chain] into the
    /// same rule list.
    #[must_use]
    pub(crate) fn of(rule: Rule) -> Self {
        Self {
            rules: vec![rule],
            chooser: None,
            strength_dial: 0,
        }
    }

    /// Append a rule justifying a call (builder style)
    ///
    /// `weight` is in **centinats** — `155` is the old `1.55`.  See the
    /// [module documentation][self].
    #[must_use]
    #[track_caller]
    pub fn rule(
        mut self,
        call: impl Into<Call>,
        weight: i16,
        when: impl Constraint + 'static,
    ) -> Self {
        self.rules.push(Rule {
            call: call.into(),
            weight,
            when: Arc::new(when),
            label: "",
            alert: None,
            penalty: false,
            natural: false,
            face: None,
            face_id: None,
            origin: Location::caller(),
        });
        self
    }

    /// Label the most recently added rule with a human-readable meaning
    ///
    /// Chains after [`rule`][Self::rule]: `….rule(call, w, when).note("T/O")`.
    /// The label feeds the description corpus (see [`Rule::label`]).  Labeling
    /// is opt-in and incremental — most rules stay unlabeled and have their
    /// meaning derived structurally at export time.
    ///
    /// # Panics
    ///
    /// Panics if no rule has been added yet.
    #[must_use]
    pub fn note(mut self, label: &'static str) -> Self {
        self.rules
            .last_mut()
            .expect("note() requires a preceding rule()")
            .label = label;
        self
    }

    /// Alert the most recently added rule as the artificial convention `alert`
    ///
    /// Chains after [`rule`][Self::rule], mirroring [`note`][Self::note]:
    /// `….rule(call, w, when).alert(STAYMAN)`.  Marks the call artificial — the
    /// inference reader reads it as the convention rather than as a natural suit —
    /// and where the convention is a build-time variant (Puppet vs European), the
    /// alert doubles as the gate so [`gated`][Self::gated] keeps the rule only when
    /// the variant is active.
    ///
    /// # Panics
    ///
    /// Panics if no rule has been added yet.
    #[must_use]
    pub fn alert(mut self, alert: Alert) -> Self {
        self.rules
            .last_mut()
            .expect("alert() requires a preceding rule()")
            .alert = Some(alert);
        self
    }

    /// [`alert`][Self::alert] the most recently added rule when `on` — the
    /// knob-conditional alert idiom
    ///
    /// The tag must be **absent** (not merely inert) when the knob is off: the
    /// decode gate and the natural-walk suppression are structural on rule
    /// *presence* (the kickback §7.4 trap), so an always-present tag would
    /// move readings with the knob off.
    ///
    /// # Panics
    ///
    /// Panics if no rule has been added yet.
    #[must_use]
    pub fn alert_if(self, on: bool, alert: Alert) -> Self {
        if on { self.alert(alert) } else { self }
    }

    /// Tag the most recently added rule as **penalty-oriented** — a
    /// pass/double-inversion trigger (see [`Rule::penalty_oriented`])
    ///
    /// Chains after [`rule`][Self::rule], mirroring [`alert`][Self::alert]:
    /// `….rule(Call::Double, w, when).penalty()`.
    ///
    /// # Panics
    ///
    /// Panics if no rule has been added yet.
    #[must_use]
    pub fn penalty(mut self) -> Self {
        self.rules
            .last_mut()
            .expect("penalty() requires a preceding rule()")
            .penalty = true;
        self
    }

    /// Declare the most recently added rule **natural** although its
    /// projection floors a suit its call does not name (see
    /// [`Rule::declared_natural`])
    ///
    /// The exemption is per row and greppable (`.natural()`): the alert
    /// invariants skip this rule only.  An alert is not the alternative —
    /// alerting one rule of a call narrows the call's reading to its alerted
    /// rules.
    ///
    /// # Panics
    ///
    /// Panics if no rule has been added yet.
    #[must_use]
    pub fn natural(mut self) -> Self {
        self.rules
            .last_mut()
            .expect("natural() requires a preceding rule()")
            .natural = true;
        self
    }

    /// [`penalty`][Self::penalty] the most recently added rule when `on`
    ///
    /// Unlike [`alert_if`][Self::alert_if], whose tag must be *absent* rather
    /// than merely inert, an inert penalty tag is harmless: it gates nothing,
    /// weighs nothing, and never reaches describe or the projection fold — it
    /// only sets a bit the PDI mask reads.  This exists for authoring clarity
    /// at the knob-conditional sites (a `DoubleStyle` arm that is penalty in
    /// one style and takeout in another).
    ///
    /// # Panics
    ///
    /// Panics if no rule has been added yet.
    #[must_use]
    pub fn penalty_if(self, on: bool) -> Self {
        if on { self.penalty() } else { self }
    }

    /// Gate the most recently added rule on a face-of-auction predicate
    ///
    /// Chains after [`rule`][Self::rule], mirroring [`alert`][Self::alert].
    /// Where the gate fails, the rule is as-if-absent: [`Rule::eval`] returns
    /// −∞ and the inference reader skips it, so a conditionally-artificial
    /// call (e.g. a Kickback 4♠ that is only an ask when the ladder proves
    /// one) never poisons the natural reading of the same call on other
    /// faces.
    ///
    /// # Panics
    ///
    /// Panics if no rule has been added yet.
    #[must_use]
    pub fn face(mut self, face: impl Fn(&Context<'_>) -> bool + Send + Sync + 'static) -> Self {
        let rule = self
            .rules
            .last_mut()
            .expect("face() requires a preceding rule()");
        rule.face = Some(Arc::new(face));
        rule.face_id = None;
        self
    }

    /// Mark the most recent rule with a repeated pure face recognizer.
    ///
    /// `id` is a semantic promise: every occurrence of the same identity in a
    /// partnership must return the same bit for one [`Context`].  Unlike the public
    /// opaque [`Self::face`] escape hatch, compiled serving may reuse that bit
    /// across rules and a subsequent explanation of the same decision.
    #[must_use]
    pub(crate) fn shared_face(
        mut self,
        id: FaceId,
        face: impl Fn(&Context<'_>) -> bool + Send + Sync + 'static,
    ) -> Self {
        let rule = self
            .rules
            .last_mut()
            .expect("shared_face() requires a preceding rule()");
        rule.face = Some(Arc::new(face));
        rule.face_id = Some(id);
        self
    }

    /// Append another block's rules after this one's
    ///
    /// The chooser, if any, stays this block's.
    #[must_use]
    pub fn chain(mut self, other: Rules) -> Self {
        self.rules.extend(other.rules);
        self
    }

    /// Leave the choice among the admitted calls to `chooser`
    ///
    /// The rules keep authoring the admissible set — their constraints, labels,
    /// alerts and projections are read exactly as before — but a call's logit
    /// is no longer its best rule's weight: every call some rule admits takes
    /// the chooser's logit for it, and every other call stays at
    /// [`f32::NEG_INFINITY`].  The rungs are then an admissibility mask over
    /// the chooser, which is the restriction rule of the proposal hook
    /// (`docs/ai-bidder/logit-calibration.md` §4).  Fall-through is unchanged:
    /// a hand no rule admits, or one the chooser puts no finite mass on inside
    /// the admitted set, leaves the table without mass, and the resolution
    /// walks on to the floor as it does for any rejecting table.
    ///
    /// The chooser is called with the same hand and context the table was,
    /// so a floor shell that reads the auction's rails (`forced`) or the
    /// regime input (`with_compact`) behaves at this node exactly as it does
    /// off-book.  Its own legality mask is kept; the rules only ever narrow.
    #[must_use]
    pub fn choose_by(mut self, chooser: Arc<dyn Classifier>) -> Self {
        self.chooser = Some(chooser);
        self
    }

    /// Classify this table with every point gate moved by `dial` points
    ///
    /// The deviation panel's antisymmetric dial
    /// ([`ReadingProfile::strength_dial`][crate::bidding::inference::ReadingProfile::strength_dial]),
    /// scoped to one table: our opener's points measure `dial` more and
    /// responder's `dial` fewer.  This is how a structure figured opposite one
    /// opening range is reused opposite a weaker one, e.g. the house
    /// `1NT (2x)` lane under Strawberry's 11–14 `1♣ (2x)`.  Readings stay
    /// undialled, as with the profile's dial: the calls disclose the
    /// authored ranges.  0, the default, leaves the table as authored.
    #[must_use]
    pub const fn with_strength_dial(mut self, dial: u8) -> Self {
        self.strength_dial = dial;
        self
    }

    /// The points this table adds to the strength dial
    #[must_use]
    pub const fn strength_dial(&self) -> u8 {
        self.strength_dial
    }

    /// `context` with this table's dial added, when it has one
    fn dialled<'a>(&self, context: &Context<'a>) -> Option<Context<'a>> {
        (self.strength_dial != 0).then(|| {
            let mut profile = context.decision_profile();
            profile.reading.strength_dial = profile
                .reading
                .strength_dial
                .saturating_add(self.strength_dial);
            context.clone().with_profile(profile)
        })
    }

    /// The classifier that chooses among the admitted calls, if any
    #[must_use]
    pub fn chooser(&self) -> Option<&dyn Classifier> {
        self.chooser.as_deref()
    }

    /// Apply the delegated choice to the weight-folded logits
    ///
    /// Identity without a chooser, so both classify paths stay byte-identical
    /// for every authored table.
    fn choose(&self, mut admitted: Logits, hand: Hand, context: &Context<'_>) -> Logits {
        let Some(chooser) = &self.chooser else {
            return admitted;
        };
        let chosen = chooser.classify(hand, context);
        for (call, slot) in admitted.iter_mut() {
            if *slot > f32::NEG_INFINITY {
                *slot = *chosen.get(call);
            }
        }
        admitted
    }

    /// Keep only the rules whose [`alert`][Rule::alert] is in the `active` set
    ///
    /// Unalerted rules (`alert: None`) always survive; an alerted rule lives
    /// only when its slug is listed.  Called before trie insertion so a book
    /// that authored two convention variants ships only the selected one — the
    /// build-time gate that keeps `classify()` free of any variant check.
    ///
    /// The set is explicit (not a closure) so the build can check it: a slug
    /// in `active` that no rule carries is a stale gate entry — the silent
    /// failure mode where a renamed or never-attached alert dropped its whole
    /// variant everywhere — and panics here instead.  After the retain, no two
    /// surviving rules may author the same call under *different* slugs: that
    /// is two variants shipping into one node (the other silent failure mode,
    /// a missing tag or an over-wide set).
    ///
    /// # Panics
    ///
    /// Panics on a dead slug in `active`, or when two retained rules share a
    /// call under different alerts.
    #[must_use]
    pub fn gated(mut self, active: &[Alert]) -> Self {
        for alert in active {
            assert!(
                self.rules.iter().any(|rule| rule.alert == Some(*alert)),
                "gated: no rule carries {alert:?} — stale slug in the active set",
            );
        }
        self.rules
            .retain(|rule| rule.alert.is_none_or(|alert| active.contains(&alert)));
        for (i, rule) in self.rules.iter().enumerate() {
            if let Some(alert) = rule.alert
                && let Some(twin) = self.rules[i + 1..].iter().find(|other| {
                    other.call == rule.call && other.alert.is_some_and(|a| a != alert)
                })
            {
                panic!(
                    "gated: {} is authored by two variants at once ({alert:?} and {:?})",
                    rule.call,
                    twin.alert.expect("matched is_some"),
                );
            }
        }
        self
    }

    /// [`gated`][Self::gated]'s complement: drop the rules tagged with a
    /// `dormant` slug, keep everything else
    ///
    /// For the two-variant table whose natural form is "everything except the
    /// inactive scheme" (the 1NT minor-scheme selection).  The same dead-slug
    /// check applies: a `dormant` slug no rule carries is a stale entry and
    /// panics rather than silently dropping nothing.
    ///
    /// # Panics
    ///
    /// Panics on a dead slug in `dormant`.
    #[must_use]
    pub fn gated_out(mut self, dormant: &[Alert]) -> Self {
        for alert in dormant {
            assert!(
                self.rules.iter().any(|rule| rule.alert == Some(*alert)),
                "gated_out: no rule carries {alert:?} — stale slug in the dormant set",
            );
        }
        self.rules
            .retain(|rule| rule.alert.is_none_or(|alert| !dormant.contains(&alert)));
        self
    }

    /// Drop every rule whose call is illegal after `auction`
    ///
    /// An illegal rule is not inert.  Its finite weight still gives the table
    /// mass, so the trie keeps the node from the floor, and the driver, finding
    /// no legal finite call, passes.  That is how `1♠ - 2♥ - 3♥` came to pass a
    /// game force: the six-heart `3♥` rebid outweighed nothing it could bid.
    /// Rows lower every table through this, so a node is total over its
    /// *legal* calls or falls through.
    #[must_use]
    pub fn legal_after(mut self, auction: &Auction) -> Self {
        self.rules
            .retain(|rule| auction.can_push(rule.call).is_ok());
        self
    }

    /// View the rules in declaration order
    #[must_use]
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }

    /// Explain a classification: the winning rule per call
    ///
    /// For every call with finite logit, returns the index of the rule that
    /// produced its maximum together with that logit.  This answers "why did
    /// you bid that" — and "why did you not" for absent calls.
    #[must_use]
    pub fn explain(&self, hand: Hand, context: &Context<'_>) -> Map<(usize, f32)> {
        let dialled = self.dialled(context);
        let context = dialled.as_ref().unwrap_or(context);
        let mut best = Map::new();

        for (index, rule) in self.rules.iter().enumerate() {
            let logit = rule.eval(hand, context);

            let entry = best.entry(rule.call);
            if logit > f32::NEG_INFINITY && entry.is_none_or(|(_, incumbent)| logit > incumbent) {
                entry.replace((index, logit));
            }
        }
        best
    }

    /// Compile an immutable sidecar plan for this authored rule list.
    ///
    /// The returned plan borrows nothing and retains stable authored indices;
    /// callers keep this `Rules` value as the source of constraints, labels,
    /// alerts, and explanations.
    #[must_use]
    #[cfg(test)]
    pub(crate) fn compile(&self, context: &Context<'_>) -> CompiledRules {
        CompiledRules::compile(self, context)
    }
}

/// Stable index of a rule in its authored [`Rules`] list.
pub(crate) type RuleIndex = u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct IndexRange {
    start: RuleIndex,
    end: RuleIndex,
}

impl IndexRange {
    fn from_bounds(start: usize, end: usize) -> Self {
        Self {
            start: RuleIndex::try_from(start).expect("a rule table fits in u32 indices"),
            end: RuleIndex::try_from(end).expect("a rule table fits in u32 indices"),
        }
    }

    fn slice(self, indices: &[RuleIndex]) -> &[RuleIndex] {
        &indices[self.start as usize..self.end as usize]
    }
}

/// One call's authored rules, stored as ranges into compact shared index pools.
#[derive(Clone, Debug)]
pub(crate) struct CompiledCallPlan {
    call: Call,
    rules: IndexRange,
    alerted: IndexRange,
}

impl CompiledCallPlan {
    /// The call this group classifies/projects.
    #[must_use]
    #[cfg(test)]
    pub(crate) const fn call(&self) -> Call {
        self.call
    }
}

/// Pass-specific projection inputs.
///
/// Pass indices deliberately include face-gated rules without checking their
/// face: the band they project is what a passer *may* hold, and a wider band
/// is sound.
#[derive(Clone, Debug)]
pub(crate) struct CompiledPassPlan {
    rules: IndexRange,
}

/// Index into a table-wide intern pool; `u32::MAX` denotes a live virtual fold.
#[derive(Clone, Copy, Debug)]
struct ProjectionPlan(RuleIndex);

/// A compiled projection is borrowed from the partnership-wide pool until a fold
/// genuinely needs owned mutable boxes; dynamic projections remain owned.
pub(crate) enum ProjectedUnion<'a> {
    Borrowed(&'a EnvelopeUnion),
    Owned(EnvelopeUnion),
}

impl<'a> ProjectedUnion<'a> {
    pub(crate) const fn as_union(&self) -> &EnvelopeUnion {
        match self {
            Self::Borrowed(value) => value,
            Self::Owned(value) => value,
        }
    }

    pub(crate) fn into_owned(self) -> EnvelopeUnion {
        match self {
            Self::Borrowed(value) => value.clone(),
            Self::Owned(value) => value,
        }
    }

    /// Fold two projections under the partnership's pinned reading profile.
    pub(crate) fn disjoin(self, other: Self, profile: ReadingProfile) -> Self {
        Self::Owned(self.into_owned().disjoin_with(other.into_owned(), profile))
    }
}

/// Whole-partnership pool of projections already proved context-independent.
///
/// Row tables are often cloned into several concrete routes while retaining
/// the same constraint `Arc`. Computing and owning those boxes once keeps
/// eager `System::bind` compilation within its construction and memory gates.
#[derive(Default)]
pub(crate) struct ProjectionCache {
    values: HashMap<(usize, u8), Arc<EnvelopeUnion>>,
}

/// Partnership-wide slot assignment for explicitly shareable face recognizers.
#[derive(Default)]
pub(crate) struct FaceRegistry {
    slots: HashMap<FaceId, u32>,
}

impl FaceRegistry {
    fn slot(&mut self, id: FaceId) -> u32 {
        let next = u32::try_from(self.slots.len()).expect("too many compiled face predicates");
        *self.slots.entry(id).or_insert(next)
    }

    pub(crate) fn len(&self) -> usize {
        self.slots.len()
    }
}

impl ProjectionPlan {
    const DYNAMIC: Self = Self(RuleIndex::MAX);

    // Keep these inputs explicit: the dependency/purity promises, finalized
    // context, and two partnership-wide pools have independent semantics.
    #[allow(clippy::too_many_arguments)]
    fn compile(
        rule: &Rule,
        kind: ProjectionKind,
        eager: bool,
        dependencies: ConstraintDependencies,
        pure: bool,
        context: &Context<'_>,
        constants: &mut Vec<Arc<EnvelopeUnion>>,
        cache: &mut ProjectionCache,
    ) -> Self {
        if !eager || !pure || !dependencies.projection_context_independent() {
            return Self::DYNAMIC;
        }
        let constraint = Arc::as_ptr(&rule.when).cast::<()>() as usize;
        let value = Arc::clone(
            cache
                .values
                .entry((constraint, kind as u8))
                .or_insert_with(|| {
                    Arc::new(match kind {
                        ProjectionKind::Forward => rule.project_union(context),
                        ProjectionKind::Band => rule.project_band_union(context),
                        ProjectionKind::Complement => rule.project_complement_union(context),
                        ProjectionKind::Announcement => rule.announce_union(context),
                    })
                }),
        );
        let index = constants
            .iter()
            .position(|candidate| Arc::ptr_eq(candidate, &value))
            .unwrap_or_else(|| {
                constants.push(value);
                constants.len() - 1
            });
        Self(RuleIndex::try_from(index).expect("a projection pool fits in u32 indices"))
    }

    const fn is_constant(&self) -> bool {
        self.0 != RuleIndex::MAX
    }

    fn constant<'a>(&self, constants: &'a [Arc<EnvelopeUnion>]) -> Option<&'a EnvelopeUnion> {
        self.is_constant()
            .then(|| constants[self.0 as usize].as_ref())
    }
}

#[derive(Clone, Copy, Debug)]
enum CompiledFacePlan {
    Always,
    Opaque,
    Shared(u32),
}

/// Stack-first memo for repeated explicit face identities under one identical
/// context (for example, the three projection folds of one authored call).
///
/// The shipped partnership has fewer than 64 identities, so two bitsets cover its
/// memo without clearing a large stack array at every historical call. A
/// future convention with more identities spills safely; the order of first
/// evaluation remains authored order in either representation.
pub(crate) struct FaceMemo {
    known: u64,
    live: u64,
    overflow: Vec<(u32, bool)>,
}

impl FaceMemo {
    pub(crate) const fn new() -> Self {
        Self {
            known: 0,
            live: 0,
            overflow: Vec::new(),
        }
    }

    fn get(&self, slot: u32) -> Option<bool> {
        if let Some(bit) = 1_u64.checked_shl(slot) {
            return ((self.known & bit) != 0).then_some((self.live & bit) != 0);
        }
        self.overflow
            .iter()
            .find_map(|&(candidate, value)| (candidate == slot).then_some(value))
    }

    fn insert(&mut self, slot: u32, live: bool) {
        if let Some(bit) = 1_u64.checked_shl(slot) {
            self.known |= bit;
            if live {
                self.live |= bit;
            }
            return;
        }
        self.overflow.push((slot, live));
    }
}

impl Default for FaceMemo {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug)]
struct CompiledRulePlan {
    authored_index: RuleIndex,
    call: Call,
    weight: i16,
    dependencies: ConstraintDependencies,
    face: CompiledFacePlan,
    projection_dependencies: ProjectionDependencies,
    projections: [ProjectionPlan; 4],
}

impl CompiledRulePlan {
    // The compiler inputs stay separate here because each has distinct
    // ownership and profile semantics; bundling them would only hide those
    // invariants behind an ad-hoc parameter object.
    #[allow(clippy::too_many_arguments)]
    fn compile(
        index: usize,
        rule: &Rule,
        context: &Context<'_>,
        constants: &mut Vec<Arc<EnvelopeUnion>>,
        cache: &mut ProjectionCache,
        faces: &mut FaceRegistry,
        profile: ReadingProfile,
        eager_forward: bool,
    ) -> Self {
        let projection_dependencies = rule.projection_dependencies();
        let projections = [
            ProjectionKind::Forward,
            ProjectionKind::Band,
            ProjectionKind::Complement,
            ProjectionKind::Announcement,
        ]
        .map(|kind| {
            let eager = match kind {
                ProjectionKind::Forward => eager_forward,
                ProjectionKind::Band => rule.call == Call::Pass && profile.pass,
                // Any rule can be a made bid's stronger sibling, so the
                // made-bid fold wants every complement frozen, not just the
                // ones above the Pass ceiling.
                ProjectionKind::Complement => profile.bid_exclusion,
                ProjectionKind::Announcement => rule.alert.is_some() && profile.announced,
            };
            ProjectionPlan::compile(
                rule,
                kind,
                eager,
                projection_dependencies.get(kind),
                projection_dependencies.is_pure(),
                context,
                constants,
                cache,
            )
        });
        Self {
            authored_index: RuleIndex::try_from(index).expect("a rule table fits in u32 indices"),
            call: rule.call,
            weight: rule.weight,
            dependencies: rule.dependencies(),
            face: match (&rule.face, rule.face_id) {
                (None, _) => CompiledFacePlan::Always,
                (Some(_), Some(id)) => CompiledFacePlan::Shared(faces.slot(id)),
                (Some(_), None) => CompiledFacePlan::Opaque,
            },
            projection_dependencies,
            projections,
        }
    }

    const fn projection(&self, kind: ProjectionKind) -> &ProjectionPlan {
        &self.projections[kind as usize]
    }

    fn face_live(&self, rule: &Rule, context: &Context<'_>, memo: &mut FaceMemo) -> bool {
        match self.face {
            CompiledFacePlan::Always => true,
            CompiledFacePlan::Opaque => rule.face_live(context),
            CompiledFacePlan::Shared(slot) => {
                if let Some(live) = memo.get(slot) {
                    return live;
                }
                let live = context.compiled_rule_face(slot, || rule.face_live(context));
                memo.insert(slot, live);
                live
            }
        }
    }

    fn eval(&self, rule: &Rule, hand: Hand, context: &Context<'_>, memo: &mut FaceMemo) -> f32 {
        if !self.face_live(rule, context, memo) {
            return f32::NEG_INFINITY;
        }
        nats(rule.weight) + rule.when.eval(hand, context)
    }
}

/// Immutable execution and reading plan for an authored [`Rules`] table.
///
/// The sidecar owns only compact indices and frozen context-independent
/// projections.  It intentionally does not clone constraints or replace the
/// authored table.  Classification still walks every rule globally in
/// declaration order, preserving face-first evaluation, eager constraint
/// operands, floating-point folding, and explanation tie identity.
#[derive(Clone)]
pub(crate) struct CompiledRules {
    #[cfg(test)]
    profile: ReadingProfile,
    rules: Box<[CompiledRulePlan]>,
    grouped_indices: Box<[RuleIndex]>,
    alerted_indices: Box<[RuleIndex]>,
    calls: Box<[CompiledCallPlan]>,
    pass: Option<CompiledPassPlan>,
    constant_projections: Box<[Arc<EnvelopeUnion>]>,
    dependencies: ConstraintDependencies,
}

impl fmt::Debug for CompiledRules {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CompiledRules")
            .field("rules", &self.rules.len())
            .field("calls", &self.calls)
            .field("pass", &self.pass)
            .field("constant_projections", &self.constant_projections.len())
            .field("dependencies", &self.dependencies)
            .finish_non_exhaustive()
    }
}

impl CompiledRules {
    /// Compile `authored`, freezing only projections whose dependency hook
    /// proves them context-independent.  Profile-sensitive constants are
    /// guarded by the captured [`ReadingProfile`].
    #[must_use]
    #[cfg(test)]
    pub(crate) fn compile(authored: &Rules, context: &Context<'_>) -> Self {
        Self::compile_with_cache(
            authored,
            context,
            &mut ProjectionCache::default(),
            &mut FaceRegistry::default(),
        )
    }

    /// Compile while interning context-independent projections across every
    /// rule table in one finalized partnership.
    #[must_use]
    pub(crate) fn compile_with_cache(
        authored: &Rules,
        context: &Context<'_>,
        cache: &mut ProjectionCache,
        faces: &mut FaceRegistry,
    ) -> Self {
        // Off the context, not the thread: the caller already pinned the
        // agreements this bake belongs to, and reading the thread here is how
        // a sidecar baked under one system used to end up serving another.
        let profile = context.reading_profile();
        let mut by_call: Map<usize> = Map::new();
        let mut alerted_by_call: Map<usize> = Map::new();
        for rule in &authored.rules {
            *by_call.entry(rule.call).get_or_insert(0) += 1;
            if rule.alert.is_some() {
                *alerted_by_call.entry(rule.call).get_or_insert(0) += 1;
            }
        }

        let mut rules = Vec::with_capacity(authored.rules.len());
        let mut constant_projections = Vec::new();
        let mut dependencies = ConstraintDependencies::NONE;

        for (index, rule) in authored.rules.iter().enumerate() {
            let index = RuleIndex::try_from(index).expect("a rule table fits in u32 indices");
            let call_is_alerted = rule.call != Call::Pass
                && alerted_by_call
                    .get(rule.call)
                    .is_some_and(|&count| count > 0);
            let plan = CompiledRulePlan::compile(
                index as usize,
                rule,
                context,
                &mut constant_projections,
                cache,
                faces,
                profile,
                profile.decodes_nonpass(call_is_alerted),
            );
            dependencies = dependencies | plan.dependencies;
            rules.push(plan);
        }

        let mut grouped_indices = vec![0; authored.rules.len()];
        let mut alerted_indices = vec![0; alerted_by_call.values().copied().sum()];
        let mut calls = Vec::with_capacity(by_call.keys().count());
        let mut grouped_next: Map<usize> = Map::new();
        let mut alerted_next: Map<usize> = Map::new();
        let mut rules_start = 0;
        let mut alerts_start = 0;
        for (call, &count) in &by_call {
            let rules_range = IndexRange::from_bounds(rules_start, rules_start + count);
            grouped_next.insert(call, rules_start);
            rules_start += count;

            let alert_count = alerted_by_call.get(call).copied().unwrap_or(0);
            let alerted_range = IndexRange::from_bounds(alerts_start, alerts_start + alert_count);
            alerted_next.insert(call, alerts_start);
            alerts_start += alert_count;

            calls.push(CompiledCallPlan {
                call,
                rules: rules_range,
                alerted: alerted_range,
            });
        }
        for (index, rule) in authored.rules.iter().enumerate() {
            let index = RuleIndex::try_from(index).expect("a rule table fits in u32 indices");
            let grouped_slot = grouped_next
                .entry(rule.call)
                .as_mut()
                .expect("a rule call has a grouped range");
            grouped_indices[*grouped_slot] = index;
            *grouped_slot += 1;
            if rule.alert.is_some() {
                let alerted_slot = alerted_next
                    .entry(rule.call)
                    .as_mut()
                    .expect("an alerted call has an alerted range");
                alerted_indices[*alerted_slot] = index;
                *alerted_slot += 1;
            }
        }

        let pass = calls
            .iter()
            .find(|plan| plan.call == Call::Pass)
            .map(|plan| CompiledPassPlan { rules: plan.rules });

        Self {
            #[cfg(test)]
            profile,
            rules: rules.into_boxed_slice(),
            grouped_indices: grouped_indices.into_boxed_slice(),
            alerted_indices: alerted_indices.into_boxed_slice(),
            calls: calls.into_boxed_slice(),
            pass,
            constant_projections: constant_projections.into_boxed_slice(),
            dependencies,
        }
    }

    fn assert_compatible(&self, authored: &Rules) {
        debug_assert_eq!(
            self.rules.len(),
            authored.rules.len(),
            "CompiledRules used with a different authored table"
        );
    }

    fn rule<'a>(&self, authored: &'a Rules, index: RuleIndex) -> &'a Rule {
        self.assert_compatible(authored);
        let rule = &authored.rules[index as usize];
        let plan = &self.rules[index as usize];
        debug_assert_eq!(plan.authored_index, index);
        debug_assert_eq!(plan.call, rule.call);
        debug_assert_eq!(plan.weight, rule.weight);
        rule
    }

    /// One call's plan, if authored.
    #[must_use]
    pub(crate) fn call_plan(&self, call: Call) -> Option<&CompiledCallPlan> {
        self.calls.iter().find(|plan| plan.call == call)
    }

    /// Authored indices for `call`, in declaration order.
    #[must_use]
    pub(crate) fn rule_indices(&self, call: Call) -> &[RuleIndex] {
        self.call_plan(call)
            .map_or(&[], |plan| plan.rules.slice(&self.grouped_indices))
    }

    /// Alerted authored indices for `call`, in declaration order.
    #[must_use]
    pub(crate) fn alerted_rule_indices(&self, call: Call) -> &[RuleIndex] {
        self.call_plan(call)
            .map_or(&[], |plan| plan.alerted.slice(&self.alerted_indices))
    }

    /// Pass indices in authored order, deliberately unfiltered by face.
    #[must_use]
    pub(crate) fn pass_rule_indices(&self) -> &[RuleIndex] {
        self.pass
            .as_ref()
            .map_or(&[], |pass| pass.rules.slice(&self.grouped_indices))
    }

    /// Authored indices of the rules on *other* calls whose weight strictly
    /// beats `threshold`, in authored order.
    ///
    /// The exclusion fold's candidate set (see
    /// [`bid_exclusion`][field@crate::bidding::ReadingProfile::bid_exclusion]):
    /// under argmax over `weight/100 + eval`, a rule the bidder passed over
    /// that outweighs the one they used must have been false.  Face liveness
    /// and legality are the reader's to check — both need a [`Context`], and
    /// both only *shrink* this set.
    pub(crate) fn stronger_siblings(
        &self,
        call: Call,
        threshold: i16,
    ) -> impl Iterator<Item = RuleIndex> + '_ {
        self.rules
            .iter()
            .filter(move |plan| plan.call != call && plan.weight > threshold)
            .map(|plan| plan.authored_index)
    }

    /// Whether every [`stronger_sibling`][Self::stronger_siblings] of `call`
    /// is safe to leave unevaluated — no opaque face callback, no opaque
    /// projection fold.
    fn siblings_pure(&self, call: Call, threshold: i16) -> bool {
        self.rules.iter().all(|plan| {
            plan.call == call
                || plan.weight <= threshold
                || (!matches!(plan.face, CompiledFacePlan::Opaque)
                    && plan.projection_dependencies.is_pure())
        })
    }

    /// Whether dropping an unread Pass effect can omit only explicitly pure
    /// projection folds. Pass projection does not consult rule faces.
    pub(crate) fn can_skip_pass_effect(&self) -> bool {
        let Some(pass) = &self.pass else {
            return true;
        };
        pass.rules
            .slice(&self.grouped_indices)
            .iter()
            .all(|&index| self.rules[index as usize].projection_dependencies.is_pure())
    }

    /// Whether dropping an unread non-Pass effect can omit only explicit pure
    /// faces and forward projections. Public `Rules::face` callbacks remain
    /// observable and therefore keep the legacy reader walk.
    pub(crate) fn can_skip_nonpass_effect(&self, call: Call, profile: ReadingProfile) -> bool {
        let indices = self.rule_indices(call);
        indices.iter().all(|&index| {
            let plan = &self.rules[index as usize];
            !matches!(plan.face, CompiledFacePlan::Opaque) && plan.projection_dependencies.is_pure()
        }) && (!profile.bid_exclusion
            // The lowest of the call's own weights is the widest sibling set
            // any of its per-rule thresholds can draw.
            || indices
                .iter()
                .map(|&index| self.rules[index as usize].weight)
                .min()
                .is_none_or(|threshold| self.siblings_pure(call, threshold)))
    }

    /// Whether one authored effect is observationally pure and may be retained
    /// by the append-only deal cache instead of replayed on every decision.
    ///
    /// This deliberately shares the stricter proof used by the structural skip
    /// paths: public face callbacks and opaque custom projection folds remain
    /// observable, while explicitly shared faces and pure folds are reusable.
    pub(crate) fn can_reuse_authored_effect(&self, call: Call, profile: ReadingProfile) -> bool {
        if call == Call::Pass {
            self.can_skip_pass_effect()
        } else {
            self.can_skip_nonpass_effect(call, profile)
        }
    }

    /// Whether one rule's face is live with a caller-owned memo scoped to one
    /// identical context. This is the projection path's no-allocation
    /// once-per-effect cache; opaque faces deliberately bypass it.
    pub(crate) fn face_live_memoized(
        &self,
        authored: &Rules,
        index: RuleIndex,
        context: &Context<'_>,
        memo: &mut FaceMemo,
    ) -> bool {
        let rule = self.rule(authored, index);
        self.rules[index as usize].face_live(rule, context, memo)
    }

    /// One rule projection fold's dependency mask.
    #[must_use]
    #[cfg(test)]
    pub(crate) fn projection_dependencies(
        &self,
        index: RuleIndex,
        kind: ProjectionKind,
    ) -> ConstraintDependencies {
        self.rules[index as usize].projection_dependencies.get(kind)
    }

    /// Whether a fold was frozen under this plan's captured profile.
    #[must_use]
    #[cfg(test)]
    pub(crate) fn projection_is_constant(&self, index: RuleIndex, kind: ProjectionKind) -> bool {
        self.rules[index as usize].projection(kind).is_constant()
    }

    #[cfg(test)]
    fn projection(
        &self,
        authored: &Rules,
        index: RuleIndex,
        kind: ProjectionKind,
        context: &Context<'_>,
    ) -> EnvelopeUnion {
        let rule = self.rule(authored, index);
        if self.profile == context.reading_profile()
            && let Some(projected) = self.rules[index as usize]
                .projection(kind)
                .constant(&self.constant_projections)
        {
            return projected.clone();
        }
        match kind {
            ProjectionKind::Forward => rule.project_union(context),
            ProjectionKind::Band => rule.project_band_union(context),
            ProjectionKind::Complement => rule.project_complement_union(context),
            ProjectionKind::Announcement => rule.announce_union(context),
        }
    }

    #[inline]
    fn projection_matched<'a>(
        &'a self,
        authored: &Rules,
        index: RuleIndex,
        kind: ProjectionKind,
        context: &Context<'_>,
    ) -> ProjectedUnion<'a> {
        let rule = self.rule(authored, index);
        if let Some(projected) = self.rules[index as usize]
            .projection(kind)
            .constant(&self.constant_projections)
        {
            return ProjectedUnion::Borrowed(projected);
        }
        ProjectedUnion::Owned(match kind {
            ProjectionKind::Forward => rule.project_union(context),
            ProjectionKind::Band => rule.project_band_union(context),
            ProjectionKind::Complement => rule.project_complement_union(context),
            ProjectionKind::Announcement => rule.announce_union(context),
        })
    }

    /// Forward projection when the registry has already matched the profile.
    pub(crate) fn project_union_matched(
        &self,
        authored: &Rules,
        index: RuleIndex,
        context: &Context<'_>,
    ) -> ProjectedUnion<'_> {
        self.projection_matched(authored, index, ProjectionKind::Forward, context)
    }

    /// Pass band when the registry has already matched the profile.
    pub(crate) fn project_band_union_matched(
        &self,
        authored: &Rules,
        index: RuleIndex,
        context: &Context<'_>,
    ) -> ProjectedUnion<'_> {
        self.projection_matched(authored, index, ProjectionKind::Band, context)
    }

    /// Complement when the registry has already matched the profile.
    pub(crate) fn project_complement_union_matched(
        &self,
        authored: &Rules,
        index: RuleIndex,
        context: &Context<'_>,
    ) -> ProjectedUnion<'_> {
        self.projection_matched(authored, index, ProjectionKind::Complement, context)
    }

    /// Announcement when the registry has already matched the profile.
    pub(crate) fn announce_union_matched(
        &self,
        authored: &Rules,
        index: RuleIndex,
        context: &Context<'_>,
    ) -> ProjectedUnion<'_> {
        self.projection_matched(authored, index, ProjectionKind::Announcement, context)
    }

    /// Resolve a rule's forward projection through its constant/dynamic plan.
    #[must_use]
    #[cfg(test)]
    pub(crate) fn project_union(
        &self,
        authored: &Rules,
        index: RuleIndex,
        context: &Context<'_>,
    ) -> EnvelopeUnion {
        self.projection(authored, index, ProjectionKind::Forward, context)
    }

    /// Resolve a rule's two-sided band projection.
    #[must_use]
    #[cfg(test)]
    pub(crate) fn project_band_union(
        &self,
        authored: &Rules,
        index: RuleIndex,
        context: &Context<'_>,
    ) -> EnvelopeUnion {
        self.projection(authored, index, ProjectionKind::Band, context)
    }

    /// Resolve a rule's complement projection.
    #[must_use]
    #[cfg(test)]
    pub(crate) fn project_complement_union(
        &self,
        authored: &Rules,
        index: RuleIndex,
        context: &Context<'_>,
    ) -> EnvelopeUnion {
        self.projection(authored, index, ProjectionKind::Complement, context)
    }

    /// Resolve a rule's announced agreement projection.
    #[must_use]
    #[cfg(test)]
    pub(crate) fn announce_union(
        &self,
        authored: &Rules,
        index: RuleIndex,
        context: &Context<'_>,
    ) -> EnvelopeUnion {
        self.projection(authored, index, ProjectionKind::Announcement, context)
    }

    /// Classify through the plan with bit-for-bit legacy folding.
    #[must_use]
    pub(crate) fn classify(&self, authored: &Rules, hand: Hand, context: &Context<'_>) -> Logits {
        self.assert_compatible(authored);
        let dialled = authored.dialled(context);
        let context = dialled.as_ref().unwrap_or(context);
        let mut logits = Logits::new();
        let mut faces = FaceMemo::new();
        for plan in &self.rules {
            let rule = self.rule(authored, plan.authored_index);
            let slot = logits.0.get_mut(plan.call);
            *slot = slot.max(plan.eval(rule, hand, context, &mut faces));
        }
        authored.choose(logits, hand, context)
    }

    /// Explain through the plan while retaining the earliest authored tie.
    #[must_use]
    pub(crate) fn explain(
        &self,
        authored: &Rules,
        hand: Hand,
        context: &Context<'_>,
    ) -> Map<(usize, f32)> {
        self.assert_compatible(authored);
        let dialled = authored.dialled(context);
        let context = dialled.as_ref().unwrap_or(context);
        let mut best = Map::new();
        let mut faces = FaceMemo::new();
        for plan in &self.rules {
            let rule = self.rule(authored, plan.authored_index);
            let logit = plan.eval(rule, hand, context, &mut faces);
            let entry = best.entry(plan.call);
            if logit > f32::NEG_INFINITY && entry.is_none_or(|(_, incumbent)| logit > incumbent) {
                entry.replace((plan.authored_index as usize, logit));
            }
        }
        best
    }
}

impl Classifier for Rules {
    fn classify(&self, hand: Hand, context: &Context<'_>) -> Logits {
        let dialled = self.dialled(context);
        let context = dialled.as_ref().unwrap_or(context);
        let mut logits = Logits::new();

        for rule in &self.rules {
            let slot = logits.0.get_mut(rule.call);
            *slot = slot.max(rule.eval(hand, context));
        }
        self.choose(logits, hand, context)
    }

    fn as_rules(&self) -> Option<&Rules> {
        Some(self)
    }
}

#[cfg(test)]
mod tests;
