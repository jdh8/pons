#![doc = include_str!("../README.md")]
#![warn(missing_docs)]
// Categorical `clippy::pedantic` noise on a numerics-heavy bridge engine: int
// casts on card counts, big book/match tables, and suit/holding names that
// collide by design.  Allowed so a pedantic lint run is quiet on `src/` without
// rewriting correct code; no-ops under the default CI lint set.
#![allow(
    clippy::similar_names,
    clippy::cast_lossless,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    clippy::doc_markdown
)]

/// Bidding in contract bridge
pub mod bidding;
/// Double-dummy solver access with a configurable thread pool
#[cfg(feature = "dd")]
pub mod dd;
/// GIB hand-record format (deal + cached double-dummy table)
#[cfg(feature = "dd")]
pub mod gib;
/// Compact binary DD database format (`.pdd`)
#[cfg(feature = "dd")]
pub mod pdd;
pub mod play;
pub mod scoring;
/// Single-dummy trick estimation by Monte-Carlo double-dummy
#[cfg(feature = "dd")]
pub mod single_dummy;
/// Statistics
#[cfg(feature = "dd")]
pub mod stats;

pub use bidding::{
    Alert, Bidder, Competitive, Constructive, Context, Defensive, OrElse, Partnership, Phase,
    Rules, System, Table, Trie, Versus, american, american_advanced, american_basic, american_book,
    american_book_default, american_bws, american_default, american_floor, american_floor_default,
    american_instinct, american_instinct_default, american_with_card, instinct, strawberry,
    strawberry_book, strawberry_instinct,
};
#[cfg(feature = "dd")]
pub use single_dummy::{
    DeclarerObjective, DoubleDummy, LeadQuestion, MonteCarlo, single_dummy,
    single_dummy_declarer_tricks, single_dummy_declarer_tricks_with_stats,
    single_dummy_lead_tricks, single_dummy_leads, single_dummy_leads_with_stats,
    single_dummy_playout, single_dummy_playout_with, single_dummy_playout_with_stats,
};
#[cfg(feature = "dd")]
pub use stats::{Accumulator, Statistics};
