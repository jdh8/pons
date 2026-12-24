//! Card play at one table
//!
//! Three pieces, one per job:
//!
//! - A [`Table`] owns the deal and the play so far.  It asks for one card at
//!   a time, checks it against the rules and applies it.
//! - A [`View`] is what one seat may legally see of a table: its own hand,
//!   dummy once the opening lead is faced, the bidding and every card played.
//!   The table stays private behind it, so the accessors are the whitelist.
//! - A [`Strategy`] decides for one seat and only ever receives that seat's
//!   view.
//!
//! Information hygiene therefore holds by construction: a strategy that
//! cheats has to be handed the deal out of band, in plain sight of its
//! caller, as the double-dummy oracle of the single-dummy playout is.
//!
//! Nothing here solves anything, so the module builds without the `dd`
//! feature.  The Monte-Carlo player over the double-dummy solver lives in
//! `single_dummy`.
//!
//! Declarer plays dummy's cards: when dummy is on turn the table asks
//! declarer's strategy, with declarer's view ([`Table::actor`]).

use crate::bidding::Inferences;
use crate::scoring::final_contract;
use contract_bridge::auction::Auction;
use contract_bridge::hand::{Holding, Rank};
use contract_bridge::{AbsoluteVulnerability, Card, Contract, FullDeal, Hand, Seat, Strain, Suit};
use thiserror::Error;

/// The bidding that set the contract: what all four seats heard
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bidding {
    /// The seat that made the first call
    pub dealer: Seat,
    /// Who is vulnerable
    pub vulnerability: AbsoluteVulnerability,
    /// Every call, from the dealer's
    pub auction: Auction,
}

impl Bidding {
    /// The final contract and its declarer, or [`None`] for a pass-out
    #[must_use]
    pub fn contract(&self) -> Option<(Contract, Seat)> {
        final_contract(&self.auction, self.dealer)
    }
}

/// A completed trick
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trick {
    /// The seat that led
    pub leader: Seat,
    /// The four cards in playing order, the leader's first
    pub cards: [Card; 4],
    /// The seat that won, and so leads next
    pub winner: Seat,
}

/// A card the table refused
#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
#[non_exhaustive]
pub enum PlayError {
    /// The card is not in the hand on turn, or it fails to follow suit
    #[error("{seat} cannot play {card}")]
    Illegal {
        /// The seat on turn
        seat: Seat,
        /// The refused card
        card: Card,
    },
    /// All thirteen tricks are already played
    #[error("all thirteen tricks are played")]
    Finished,
}

/// A decision procedure for one seat
///
/// `view` is the acting seat's: declarer's when dummy is on turn.  The
/// strategy returns a card of [`View::legal_plays`] and never applies it; the
/// [`Table`] checks and applies it.  Any `FnMut(&View) -> Card` is a
/// strategy.
pub trait Strategy {
    /// Choose a card from [`View::legal_plays`]
    fn play_card(&mut self, view: &View<'_>) -> Card;
}

impl<F: FnMut(&View<'_>) -> Card> Strategy for F {
    fn play_card(&mut self, view: &View<'_>) -> Card {
        self(view)
    }
}

/// One deal being played in one contract
///
/// The table itself is fully visible ([`deal`][Self::deal]), which loggers
/// and scorers need.  Strategies get a [`View`] instead.
#[derive(Clone, Debug)]
pub struct Table {
    deal: FullDeal,
    declarer: Seat,
    strain: Strain,
    bidding: Option<Bidding>,
    /// Each seat's reading of the auction, if it was given one
    inferences: [Option<Inferences>; 4],
    /// Cards each seat has played, the current trick included
    played: [Hand; 4],
    /// Every card of the suits each seat has failed to follow
    shown_out: [Hand; 4],
    tricks: Vec<Trick>,
    leader: Seat,
    /// Cards played to the current trick, in playing order (at most three)
    trick: Vec<Card>,
    declarer_tricks: u8,
}

/// Winner of a completed trick led by `leader`
fn trick_winner(leader: Seat, trick: &[Card], trump: Option<Suit>) -> Seat {
    let mut winner = leader;
    let mut best = trick[0];
    let mut seat = leader;
    for &card in &trick[1..] {
        seat = seat.lho();
        let beats = if card.suit == best.suit {
            card.rank > best.rank
        } else {
            Some(card.suit) == trump
        };
        if beats {
            winner = seat;
            best = card;
        }
    }
    winner
}

impl Table {
    /// Seat `deal` for play in `strain` by `declarer`, before the opening lead
    ///
    /// The table has no bidding and no readings: add them with
    /// [`from_bidding`][Self::from_bidding] and
    /// [`with_inferences`][Self::with_inferences].
    #[must_use]
    pub fn new(deal: FullDeal, declarer: Seat, strain: Strain) -> Self {
        Self {
            deal,
            declarer,
            strain,
            bidding: None,
            inferences: [const { None }; 4],
            played: [Hand::EMPTY; 4],
            shown_out: [Hand::EMPTY; 4],
            tricks: Vec::with_capacity(13),
            leader: declarer.lho(),
            trick: Vec::with_capacity(4),
            declarer_tricks: 0,
        }
    }

    /// Seat `deal` for play in the contract `bidding` reached, or [`None`]
    /// for a pass-out
    #[must_use]
    pub fn from_bidding(deal: FullDeal, bidding: Bidding) -> Option<Self> {
        let (contract, declarer) = bidding.contract()?;
        let mut table = Self::new(deal, declarer, contract.bid.strain);
        table.bidding = Some(bidding);
        Some(table)
    }

    /// Give `seat` its reading of the auction, which its [`View`] hands back
    ///
    /// The reading must be taken from `seat`'s own perspective and from
    /// nothing `seat` could not know; the table cannot check that.
    #[must_use]
    pub fn with_inferences(mut self, seat: Seat, inferences: Inferences) -> Self {
        self.inferences[seat as usize] = Some(inferences);
        self
    }

    /// The full deal as dealt
    #[must_use]
    pub const fn deal(&self) -> &FullDeal {
        &self.deal
    }

    /// Declarer's seat
    #[must_use]
    pub const fn declarer(&self) -> Seat {
        self.declarer
    }

    /// Dummy's seat
    #[must_use]
    pub const fn dummy(&self) -> Seat {
        self.declarer.partner()
    }

    /// The contract's strain
    #[must_use]
    pub const fn strain(&self) -> Strain {
        self.strain
    }

    /// The bidding, if the table was seated [from one][Self::from_bidding]
    #[must_use]
    pub const fn bidding(&self) -> Option<&Bidding> {
        self.bidding.as_ref()
    }

    /// The cards `seat` still holds
    #[must_use]
    pub fn remaining(&self, seat: Seat) -> Hand {
        self.deal[seat] - self.played[seat as usize]
    }

    /// The completed tricks in playing order
    #[must_use]
    pub fn tricks(&self) -> &[Trick] {
        &self.tricks
    }

    /// The seat that led, or will lead, the current trick
    #[must_use]
    pub const fn leader(&self) -> Seat {
        self.leader
    }

    /// The cards played to the current trick, in playing order
    #[must_use]
    pub fn trick(&self) -> &[Card] {
        &self.trick
    }

    /// Tricks the declaring side has won so far
    #[must_use]
    pub const fn declarer_tricks(&self) -> u8 {
        self.declarer_tricks
    }

    /// The seat whose card is due, or [`None`] once thirteen tricks are played
    ///
    /// This may be dummy; [`actor`][Self::actor] names who decides.
    #[must_use]
    pub fn turn(&self) -> Option<Seat> {
        (self.tricks.len() < 13).then(|| self.trick.iter().fold(self.leader, |seat, _| seat.lho()))
    }

    /// The seat that decides the next card: [`turn`][Self::turn], except that
    /// declarer decides for dummy
    #[must_use]
    pub fn actor(&self) -> Option<Seat> {
        self.turn().map(|seat| {
            if seat == self.dummy() {
                self.declarer
            } else {
                seat
            }
        })
    }

    /// What `seat` may legally see
    #[must_use]
    pub const fn view(&self, seat: Seat) -> View<'_> {
        View { table: self, seat }
    }

    /// Play `card` from the hand on [`turn`][Self::turn]
    ///
    /// # Errors
    ///
    /// [`PlayError::Illegal`] if the hand on turn does not hold `card` or
    /// could have followed suit and did not; [`PlayError::Finished`] after
    /// the thirteenth trick.  The table is left unchanged.
    pub fn play(&mut self, card: Card) -> Result<(), PlayError> {
        let seat = self.turn().ok_or(PlayError::Finished)?;
        let hand = self.remaining(seat);
        let led = self.trick.first().map(|first| first.suit);
        if !hand.contains(card) || led.is_some_and(|led| card.suit != led && !hand[led].is_empty())
        {
            return Err(PlayError::Illegal { seat, card });
        }
        if let Some(led) = led
            && card.suit != led
        {
            // Shown out: everyone saw this seat holds no more of the suit.
            self.shown_out[seat as usize][led] = Holding::ALL;
        }
        self.played[seat as usize].insert(card);
        self.trick.push(card);
        if let Ok(cards) = <[Card; 4]>::try_from(&self.trick[..]) {
            let winner = trick_winner(self.leader, &cards, self.strain.suit());
            self.declarer_tricks += u8::from(winner == self.declarer || winner == self.dummy());
            self.tricks.push(Trick {
                leader: self.leader,
                cards,
                winner,
            });
            self.leader = winner;
            self.trick.clear();
        }
        Ok(())
    }

    /// Ask `strategy`, which must belong to the [`actor`][Self::actor], for
    /// one card and play it
    ///
    /// # Errors
    ///
    /// As [`play`][Self::play], when the table refuses the strategy's card.
    pub fn step(&mut self, strategy: &mut dyn Strategy) -> Result<Card, PlayError> {
        let actor = self.actor().ok_or(PlayError::Finished)?;
        let card = strategy.play_card(&self.view(actor));
        self.play(card)?;
        Ok(card)
    }

    /// Play the deal out and return the declaring side's tricks
    ///
    /// `declaring` decides for declarer and dummy, `defending` for both
    /// defenders.  To seat one strategy everywhere, or one per seat, loop
    /// over [`step`][Self::step] instead.
    ///
    /// # Errors
    ///
    /// As [`play`][Self::play], when the table refuses a strategy's card.
    pub fn run(
        &mut self,
        declaring: &mut dyn Strategy,
        defending: &mut dyn Strategy,
    ) -> Result<u8, PlayError> {
        while let Some(actor) = self.actor() {
            if actor == self.declarer {
                self.step(declaring)?;
            } else {
                self.step(defending)?;
            }
        }
        Ok(self.declarer_tricks)
    }
}

/// What one seat may legally see of a [`Table`]
///
/// The table is private and these accessors are the whitelist: the hidden
/// hands are unreachable.  Deliberately not `Debug`, which would print them.
#[derive(Clone, Copy)]
pub struct View<'a> {
    table: &'a Table,
    seat: Seat,
}

impl<'a> View<'a> {
    /// The seat this view belongs to
    #[must_use]
    pub const fn seat(&self) -> Seat {
        self.seat
    }

    /// Declarer's seat
    #[must_use]
    pub const fn declarer(&self) -> Seat {
        self.table.declarer
    }

    /// Dummy's seat
    #[must_use]
    pub const fn dummy_seat(&self) -> Seat {
        self.table.dummy()
    }

    /// The contract's strain
    #[must_use]
    pub const fn strain(&self) -> Strain {
        self.table.strain
    }

    /// The bidding, if the table was seated from one
    #[must_use]
    pub const fn bidding(&self) -> Option<&'a Bidding> {
        self.table.bidding.as_ref()
    }

    /// This seat's reading of the auction, if the table was given one
    #[must_use]
    pub const fn inferences(&self) -> Option<&'a Inferences> {
        self.table.inferences[self.seat as usize].as_ref()
    }

    /// Whether this seat sees `seat`'s cards: its own, and dummy's once the
    /// opening lead is faced
    fn sees(&self, seat: Seat) -> bool {
        seat == self.seat || seat == self.table.dummy() && self.all_played() != Hand::EMPTY
    }

    /// The cards this seat still holds
    #[must_use]
    pub fn hand(&self) -> Hand {
        self.table.remaining(self.seat)
    }

    /// The cards dummy still holds, or [`None`] before the opening lead
    #[must_use]
    pub fn dummy(&self) -> Option<Hand> {
        let dummy = self.table.dummy();
        (self.all_played() != Hand::EMPTY).then(|| self.table.remaining(dummy))
    }

    /// The cards `seat` has played, the current trick included
    #[must_use]
    pub const fn played(&self, seat: Seat) -> Hand {
        self.table.played[seat as usize]
    }

    /// Every card played so far, the current trick included
    #[must_use]
    pub fn all_played(&self) -> Hand {
        self.table
            .played
            .iter()
            .fold(Hand::EMPTY, |all, &hand| all | hand)
    }

    /// The cards this seat cannot locate: the pack less its own hand, dummy
    /// once exposed, and everything played
    #[must_use]
    pub fn unseen(&self) -> Hand {
        Hand::ALL - self.hand() - self.dummy().unwrap_or(Hand::EMPTY) - self.all_played()
    }

    /// The cards `seat` may still hold, as far as this seat can tell
    ///
    /// Exact for a hand this seat sees.  For a hidden hand: the
    /// [`unseen`][Self::unseen] cards outside the suits it has shown out of.
    #[must_use]
    pub fn may_hold(&self, seat: Seat) -> Hand {
        if self.sees(seat) {
            self.table.remaining(seat)
        } else {
            self.unseen() - self.table.shown_out[seat as usize]
        }
    }

    /// How many cards `seat` still holds
    #[must_use]
    pub const fn hand_len(&self, seat: Seat) -> usize {
        13 - self.table.played[seat as usize].len()
    }

    /// The seat whose card is due, or [`None`] once thirteen tricks are played
    #[must_use]
    pub fn turn(&self) -> Option<Seat> {
        self.table.turn()
    }

    /// The seat that led, or will lead, the current trick
    #[must_use]
    pub const fn leader(&self) -> Seat {
        self.table.leader
    }

    /// The cards played to the current trick, in playing order
    #[must_use]
    pub fn trick(&self) -> &'a [Card] {
        &self.table.trick
    }

    /// The completed tricks in playing order
    #[must_use]
    pub fn tricks(&self) -> &'a [Trick] {
        &self.table.tricks
    }

    /// Tricks the declaring side has won so far
    #[must_use]
    pub const fn declarer_tricks(&self) -> u8 {
        self.table.declarer_tricks
    }

    /// The cards this seat may play now: empty unless it is the
    /// [actor][Table::actor]
    ///
    /// For declarer on dummy's turn these are dummy's cards.
    #[must_use]
    pub fn legal_plays(&self) -> Hand {
        let Some(turn) = self.table.turn() else {
            return Hand::EMPTY;
        };
        if self.table.actor() != Some(self.seat) {
            return Hand::EMPTY;
        }
        let hand = self.table.remaining(turn);
        let led = self.table.trick.first().map(|first| first.suit);
        match led.filter(|&suit| !hand[suit].is_empty()) {
            Some(suit) => {
                let mut follow = Hand::EMPTY;
                follow[suit] = hand[suit];
                follow
            }
            None => hand,
        }
    }

    /// [`legal_plays`][Self::legal_plays] collapsed to one card per sequence,
    /// the highest
    ///
    /// Two legal cards are equivalent iff they share a suit and every rank
    /// between them is in the same hand or was played to a **completed**
    /// trick.  A rank sitting in the current trick still separates the cards
    /// above it from the cards below: holding 8-6 behind a led 7, the 8 wins
    /// and the 6 does not.  This is the double-dummy solver's "equals" rule,
    /// so it ignores what the choice among equals may signal.
    ///
    /// Suits ascend and ranks descend within a suit.
    #[must_use]
    pub fn distinct_plays(&self) -> Vec<Card> {
        let legal = self.legal_plays();
        let mut gone = self.all_played();
        for &card in &self.table.trick {
            gone.remove(card);
        }
        let mut out = Vec::new();
        for suit in Suit::ASC {
            let own = legal[suit];
            let covered = own | gone[suit];
            let mut in_sequence = false;
            for rank in (2..=14).rev().map(Rank::new) {
                if own.contains(rank) {
                    if !in_sequence {
                        out.push(Card { suit, rank });
                    }
                    in_sequence = true;
                } else if !covered.contains(rank) {
                    in_sequence = false;
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests;
