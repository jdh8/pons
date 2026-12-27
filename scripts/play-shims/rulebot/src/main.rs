//! Play-arena shim for bridge-rulebot (Unlicense, deterministic rules).
//!
//! Speaks the protocol of `examples/play-arena/shim.rs`: one JSON request per
//! line on stdin, one `{"card":…}` per line on stdout.  Seat it with
//! `play-arena --x scripts/play-shims/rulebot.sh`.  Stateless, standard
//! signals, never declines.

use bridge_rulebot::{
    choose_card, choose_opening_lead, LeadContext, PlayContext, PlayedCard, SignalConfig,
};
use bridge_types::{Call, Card, Direction, Rank, Suit, Vulnerability};
use serde_json::{json, Value};
use std::io::{BufRead as _, Write as _};

fn text(value: &Value) -> &str {
    value.as_str().expect("a string")
}

fn seat(value: &Value) -> Direction {
    text(value)
        .chars()
        .next()
        .and_then(Direction::from_char)
        .expect("a seat")
}

/// `"DK"`
fn card(value: &Value) -> Card {
    let mut chars = text(value).chars();
    Card::new(
        chars.next().and_then(Suit::from_char).expect("a suit"),
        chars.next().and_then(Rank::from_char).expect("a rank"),
    )
}

fn cards(value: &Value) -> Vec<Card> {
    value.as_array().expect("a list").iter().map(card).collect()
}

/// `"AQ3.A9.873.KQT87"`, ♠.♥.♦.♣
fn hand(value: &Value) -> Vec<Card> {
    [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs]
        .into_iter()
        .zip(text(value).split('.'))
        .flat_map(|(suit, ranks)| {
            ranks
                .chars()
                .map(move |rank| Card::new(suit, Rank::from_char(rank).expect("a rank")))
        })
        .collect()
}

/// Every card so far, chronological, with the seat that played it
fn played(request: &Value) -> Vec<PlayedCard> {
    request["tricks"]
        .as_array()
        .expect("tricks")
        .iter()
        .chain([&request["trick"]])
        .flat_map(|trick| {
            let order = seat(&trick["leader"]).clockwise_from();
            order
                .into_iter()
                .zip(cards(&trick["cards"]))
                .map(|(seat, card)| PlayedCard { seat, card })
        })
        .collect()
}

fn choose(request: &Value) -> Card {
    // The engine's `seat` is the hand being played: dummy's when declarer
    // plays dummy's card.  Its context has no room for declarer's own hand
    // then, so that hand is not passed.
    let turn = seat(&request["turn"]);
    let declarer = seat(&request["declarer"]);
    let dealer = seat(&request["dealer"]);
    let contract = text(&request["contract"]).to_string();
    let auction = request["auction"]
        .as_array()
        .expect("an auction")
        .iter()
        .map(|call| Call::from_pbn(text(call)).expect("a call"))
        .collect();
    let vulnerability =
        Vulnerability::from_pbn(text(&request["vulnerability"])).expect("a vulnerability");
    let legal = cards(&request["legal"]);
    let played = played(request);
    let config = SignalConfig::default();

    let decision = if played.is_empty() {
        choose_opening_lead(
            &LeadContext {
                seat: turn,
                hand: hand(&request["hand"]),
                declarer,
                dealer,
                contract,
                auction,
                vulnerability,
                legal,
            },
            &config,
        )
    } else {
        let dummy = hand(&request["dummy"]);
        let mut remaining = if turn == declarer.partner() {
            dummy.clone()
        } else {
            hand(&request["hand"])
        };
        remaining.retain(|card| !played.iter().any(|p| p.card == *card));
        choose_card(
            &PlayContext {
                seat: turn,
                hand: remaining,
                dummy,
                declarer,
                dealer,
                contract,
                auction,
                vulnerability,
                played,
                legal,
            },
            &config,
        )
    };
    decision.expect("a non-empty legal set").card
}

fn main() {
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let request: Value =
            serde_json::from_str(&line.expect("reading stdin")).expect("a JSON request");
        let card = choose(&request);
        let answer = json!({"card": format!("{}{}", card.suit.to_char(), card.rank.to_char())});
        writeln!(out, "{answer}")
            .and_then(|()| out.flush())
            .expect("writing stdout");
    }
}
