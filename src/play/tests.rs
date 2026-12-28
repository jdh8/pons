use super::*;
use contract_bridge::auction::Call;
use contract_bridge::deal::Builder;
use contract_bridge::deck::full_deal;
use contract_bridge::{Bid, Level};
use proptest::prelude::*;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

fn card(text: &str) -> Card {
    text.parse().expect("valid test card")
}

/// North declares; East leads.
fn deal() -> FullDeal {
    let mut builder = Builder::new();
    builder[Seat::North] = "AJT9.AKQ.AKQ2.AK".parse().expect("valid test hand");
    builder[Seat::East] = "32.432.543.76532".parse().expect("valid test hand");
    builder[Seat::South] = "K876.JT9.JT9.QJ4".parse().expect("valid test hand");
    builder[Seat::West] = "Q54.8765.876.T98".parse().expect("valid test hand");
    builder.build_full().expect("52 disjoint cards")
}

/// The `n`th legal card: a strategy that needs no judgment.
fn nth_legal(n: usize) -> impl FnMut(&View<'_>) -> Card {
    move |view| {
        let legal = view.legal_plays();
        legal
            .into_iter()
            .nth(n % legal.len())
            .expect("the actor has a legal play")
    }
}

/// The table turns clockwise from declarer's left, declarer decides for
/// dummy, and the trick's winner leads the next.
#[test]
fn a_trick_goes_round_and_its_winner_leads() {
    let mut table = Table::new(deal(), Seat::North, Strain::Spades);
    assert_eq!(table.turn(), Some(Seat::East));
    assert_eq!(table.actor(), Some(Seat::East));
    assert_eq!(table.view(Seat::East).dummy(), None);

    table.play(card("♣7")).expect("East holds the ♣7");
    assert_eq!(table.turn(), Some(Seat::South));
    assert_eq!(table.actor(), Some(Seat::North), "declarer plays dummy");
    assert_eq!(
        table.view(Seat::North).legal_plays(),
        "...QJ4".parse::<Hand>().expect("valid test hand"),
    );
    assert_eq!(table.view(Seat::South).legal_plays(), Hand::EMPTY);

    for text in ["♣4", "♣8", "♣A"] {
        table.play(card(text)).expect("each seat follows");
    }
    assert_eq!(table.tricks().len(), 1);
    assert_eq!(table.tricks()[0].winner, Seat::North);
    assert_eq!(table.leader(), Seat::North);
    assert_eq!(table.declarer_tricks(), 1);
    assert!(table.trick().is_empty());
}

/// A trump beats the led suit, a discard does not, and a failure to follow
/// is remembered as a show-out everyone saw.
#[test]
fn a_ruff_wins_and_shows_out() {
    // South declares hearts with a club void opposite West's club lead.
    let mut builder = Builder::new();
    builder[Seat::South] = "AKQ.AKQJT98.432.".parse().expect("valid test hand");
    builder[Seat::West] = "JT9.2.AKQ.AKQJT9".parse().expect("valid test hand");
    builder[Seat::North] = "8765.76.JT9.8765".parse().expect("valid test hand");
    builder[Seat::East] = "432.543.8765.432".parse().expect("valid test hand");
    let deal = builder.build_full().expect("52 disjoint cards");
    let mut table = Table::new(deal, Seat::South, Strain::Hearts);

    for text in ["♣A", "♣5", "♣2", "♥8"] {
        table.play(card(text)).expect("legal");
    }
    assert_eq!(table.tricks()[0].winner, Seat::South);
    assert_eq!(table.declarer_tricks(), 1);
    // West sees that South cannot hold a club, and nothing else.
    let west = table.view(Seat::West);
    assert_eq!(west.may_hold(Seat::South)[Suit::Clubs], Holding::EMPTY);
    assert_eq!(west.may_hold(Seat::East)[Suit::Clubs].len(), 2);

    // In notrump the same ruff is a discard and the ace holds.
    let mut table = Table::new(deal, Seat::South, Strain::Notrump);
    for text in ["♣A", "♣5", "♣2", "♥8"] {
        table.play(card(text)).expect("legal");
    }
    assert_eq!(table.tricks()[0].winner, Seat::West);
    assert_eq!(table.declarer_tricks(), 0);
}

/// The table refuses a card not held and a revoke, and stays as it was.
#[test]
fn an_illegal_card_is_refused() {
    let mut table = Table::new(deal(), Seat::North, Strain::Spades);
    assert_eq!(
        table.play(card("♠A")),
        Err(PlayError::Illegal {
            seat: Seat::East,
            card: card("♠A"),
        }),
    );
    table.play(card("♣7")).expect("East holds the ♣7");
    assert_eq!(
        table.play(card("♠K")),
        Err(PlayError::Illegal {
            seat: Seat::South,
            card: card("♠K"),
        }),
        "South holds a club and must follow",
    );
    assert_eq!(table.trick(), [card("♣7")]);
    assert_eq!(table.turn(), Some(Seat::South));
}

/// Thirteen tricks end the play, and the two sides' tricks sum to thirteen.
#[test]
fn a_playout_takes_thirteen_tricks() {
    let mut table = Table::new(deal(), Seat::North, Strain::Notrump);
    let (mut high, mut low) = (nth_legal(0), nth_legal(12));
    let tricks = table.run(&mut high, &mut low).expect("legal plays only");
    assert_eq!(table.tricks().len(), 13);
    assert_eq!(table.turn(), None);
    assert_eq!(table.actor(), None);
    assert_eq!(tricks, table.declarer_tricks());
    let won = table
        .tricks()
        .iter()
        .filter(|trick| trick.winner == Seat::North || trick.winner == Seat::South)
        .count();
    assert_eq!(usize::from(tricks), won);
    assert_eq!(table.play(card("♠A")), Err(PlayError::Finished));
    assert_eq!(table.step(&mut high), Err(PlayError::Finished));
}

/// A rank in the current trick separates the cards around it; a rank gone in
/// a completed trick joins them.
#[test]
fn sequences_collapse_across_completed_tricks_only() {
    let mut builder = Builder::new();
    builder[Seat::North] = "986.AKQ.AKQ.AKQJ".parse().expect("valid test hand");
    builder[Seat::East] = "7.JT98.T987.T987".parse().expect("valid test hand");
    builder[Seat::South] = "AKQJT.765.654.65".parse().expect("valid test hand");
    builder[Seat::West] = "5432.432.J32.432".parse().expect("valid test hand");
    let deal = builder.build_full().expect("52 disjoint cards");
    let mut table = Table::new(deal, Seat::North, Strain::Notrump);

    // East leads the ♠7 and dummy's five honors are one sequence.
    table.play(card("♠7")).expect("legal");
    assert_eq!(table.view(Seat::North).distinct_plays(), [card("♠A")]);

    // North's 9-8 touch, but the 7 still in the trick keeps the 6 apart.
    for text in ["♠A", "♠2"] {
        table.play(card(text)).expect("legal");
    }
    assert_eq!(
        table.view(Seat::North).distinct_plays(),
        [card("♠9"), card("♠6")],
    );

    // Once that trick is over the 7 is gone, and 8-6 is one sequence.
    for text in ["♠9", "♥5", "♥2", "♥A", "♥8"] {
        table.play(card(text)).expect("legal");
    }
    let north = table.view(Seat::North);
    assert_eq!(north.legal_plays()[Suit::Spades].len(), 2);
    let spades: Vec<Card> = north
        .distinct_plays()
        .into_iter()
        .filter(|card| card.suit == Suit::Spades)
        .collect();
    assert_eq!(spades, [card("♠8")]);
}

/// The bidding names the contract and declarer; a pass-out seats no table.
#[test]
fn the_bidding_seats_the_table() {
    let one_notrump = Call::Bid(Bid {
        level: Level::new(1),
        strain: Strain::Notrump,
    });
    let bidding = |calls: &[Call]| {
        let mut auction = Auction::new();
        auction.try_extend(calls.iter().copied()).expect("legal");
        Bidding {
            dealer: Seat::East,
            vulnerability: AbsoluteVulnerability::NONE,
            auction,
        }
    };
    let table = Table::from_bidding(
        deal(),
        bidding(&[Call::Pass, one_notrump, Call::Pass, Call::Pass, Call::Pass]),
    )
    .expect("a contract was reached");
    assert_eq!(table.declarer(), Seat::South);
    assert_eq!(table.strain(), Strain::Notrump);
    assert_eq!(table.turn(), Some(Seat::West));
    assert!(table.view(Seat::West).bidding().is_some());
    assert!(Table::from_bidding(deal(), bidding(&[Call::Pass; 4])).is_none());
}

/// Everything a view hands out, for comparing two tables through one seat's
/// eyes.
#[derive(Debug, PartialEq, Eq)]
struct Seen {
    hand: Hand,
    dummy: Option<Hand>,
    played: [Hand; 4],
    unseen: Hand,
    may_hold: [Hand; 4],
    hand_len: [usize; 4],
    turn: Option<Seat>,
    leader: Seat,
    trick: Vec<Card>,
    tricks: Vec<Trick>,
    declarer_tricks: u8,
    legal: Hand,
    distinct: Vec<Card>,
}

fn seen(view: &View<'_>) -> Seen {
    Seen {
        hand: view.hand(),
        dummy: view.dummy(),
        played: Seat::ALL.map(|seat| view.played(seat)),
        unseen: view.unseen(),
        may_hold: Seat::ALL.map(|seat| view.may_hold(seat)),
        hand_len: Seat::ALL.map(|seat| view.hand_len(seat)),
        turn: view.turn(),
        leader: view.leader(),
        trick: view.trick().to_vec(),
        tricks: view.tricks().to_vec(),
        declarer_tricks: view.declarer_tricks(),
        legal: view.legal_plays(),
        distinct: view.distinct_plays(),
    }
}

/// `table`'s deal with cards swapped among the hands `viewer` cannot see,
/// keeping every card already played where it was and giving no hand a suit
/// it has shown out of: a deal `viewer` cannot tell from the real one.
fn twin(table: &Table, viewer: Seat, rng: &mut StdRng) -> FullDeal {
    let view = table.view(viewer);
    let hidden: Vec<Seat> = Seat::ALL
        .into_iter()
        .filter(|&seat| !view.sees(seat))
        .collect();
    let mut hands = Seat::ALL.map(|seat| table.deal[seat]);
    for _ in 0..8 {
        let a = hidden[rng.random_range(0..hidden.len())];
        let b = hidden[rng.random_range(0..hidden.len())];
        let (from_a, from_b) = (
            hands[a as usize] - table.played[a as usize],
            hands[b as usize] - table.played[b as usize],
        );
        if a == b || from_a.is_empty() || from_b.is_empty() {
            continue;
        }
        let x = from_a
            .into_iter()
            .nth(rng.random_range(0..from_a.len()))
            .expect("in range");
        let y = from_b
            .into_iter()
            .nth(rng.random_range(0..from_b.len()))
            .expect("in range");
        if table.shown_out[b as usize].contains(x) || table.shown_out[a as usize].contains(y) {
            continue;
        }
        hands[a as usize].remove(x);
        hands[a as usize].insert(y);
        hands[b as usize].remove(y);
        hands[b as usize].insert(x);
    }
    let mut builder = Builder::new();
    for seat in Seat::ALL {
        builder[seat] = hands[seat as usize];
    }
    builder.build_full().expect("swaps keep 52 disjoint cards")
}

proptest! {
    /// A view never exposes a hidden card.  Directly: the hands it shows are
    /// the viewer's and dummy's, and its bounds on a hidden hand are sound.
    /// And by indistinguishability: reshuffle the cards the viewer cannot
    /// see into another deal the same play is legal on, replay it, and every
    /// accessor answers the same.
    #[test]
    fn a_view_never_exposes_a_hidden_card(seed in any::<u64>(), cards in 0usize..=52) {
        let mut rng = StdRng::seed_from_u64(seed);
        let deal = full_deal(&mut rng);
        let declarer = Seat::ALL[rng.random_range(0..4)];
        let strain = Strain::ASC[rng.random_range(0..5)];
        let mut table = Table::new(deal, declarer, strain);
        let mut log = Vec::new();
        for _ in 0..cards {
            let n = rng.random_range(0..13);
            log.push(table.step(&mut nth_legal(n)).expect("legal plays only"));
        }

        for viewer in Seat::ALL {
            let view = table.view(viewer);
            let mut hidden = Hand::EMPTY;
            for seat in Seat::ALL {
                let held = table.remaining(seat);
                if view.sees(seat) {
                    prop_assert_eq!(view.may_hold(seat), held);
                } else {
                    hidden |= held;
                    prop_assert_eq!(held - view.may_hold(seat), Hand::EMPTY);
                }
            }
            prop_assert_eq!(view.hand(), table.remaining(viewer));
            // One line: proptest 1.0.0's `prop_assert_eq!` rejects the trailing
            // comma rustfmt adds to a wrapped call (the minimal-versions gate).
            let dummy = (!log.is_empty()).then(|| table.remaining(table.dummy()));
            prop_assert_eq!(view.dummy(), dummy);
            prop_assert_eq!(view.unseen(), hidden);

            let mut other = Table::new(twin(&table, viewer, &mut rng), declarer, strain);
            for &card in &log {
                prop_assert_eq!(other.play(card), Ok(()));
            }
            prop_assert_eq!(seen(&view), seen(&other.view(viewer)));
        }
    }
}
