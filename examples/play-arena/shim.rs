//! Outside engines as child processes (play-engine plan, phase 1).
//!
//! A [`Shim`] is one long-lived process per team.  Each decision is one JSON
//! line out and one JSON line back, so every foreign engine stays out of the
//! pons process and out of `Cargo.toml`.
//!
//! The request carries what the acting seat's [`View`] shows and nothing
//! else.  It is self-contained (the whole play so far), so a stateless shim
//! answers from it alone and a stateful one resets when `id` changes:
//!
//! ```json
//! {"id": "17/1", "seat": "S", "turn": "N", "declarer": "S",
//!  "dealer": "W", "vulnerability": "none",
//!  "auction": ["P", "1NT", "P", "3NT", "P", "P", "P"], "contract": "3NT",
//!  "hand": "AQ4.K82.QJ5.KT93", "dummy": "K52.A7.KT964.Q42",
//!  "tricks": [{"leader": "W", "cards": ["S6", "S2", "SJ", "SQ"], "winner": "S"}],
//!  "trick": {"leader": "S", "cards": ["D5", "D3"]},
//!  "legal": ["DK", "DT", "D9", "D6", "D4"]}
//! ```
//!
//! - `id` is `board/table`; one process serves every seat of its side.
//! - `seat` decides and `turn` plays: they differ when declarer plays dummy.
//! - `hand` is `seat`'s thirteen cards as dealt and `dummy` is dummy's
//!   (`null` before the opening lead), both `♠.♥.♦.♣`; subtract the played
//!   cards for what is left.
//! - `contract` ends in `x` or `xx` when doubled or redoubled.
//!
//! The answer is `{"card": "DK"}`, or `{"card": null}` to decline: the arena
//! then plays its own Monte-Carlo card (`bgadll-cpp` has no opening lead).
//! The [`Table`][pons::play::Table] checks the card like any other, so an
//! illegal answer aborts the match.
//!
//! A shim that dies or answers anything else panics the arena: a match with
//! a missing engine has no result.
// ponytail: no per-decision timeout; a hung shim hangs the match.  Add one
// when an engine is seen to stall (EPBot's poll loop is the shim's to bound).

use anyhow::Context as _;
use contract_bridge::auction::Call;
use contract_bridge::{Card, Hand, Strain};
use pons::play::{Strategy, View};
use serde_json::{Value, json};
use std::io::{BufRead as _, BufReader, Write as _};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

/// A running shim process
pub struct Shim {
    command: &'static str,
    child: Child,
    /// `None` only while dropping
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
}

impl Shim {
    /// Start `command`, split on whitespace, with its stderr on ours
    pub fn spawn(command: &'static str) -> anyhow::Result<Self> {
        let mut words = command.split_whitespace();
        let program = words.next().context("an empty shim command")?;
        let mut child = Command::new(program)
            .args(words)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .with_context(|| format!("starting the shim `{command}`"))?;
        Ok(Self {
            command,
            stdin: child.stdin.take(),
            stdout: BufReader::new(child.stdout.take().expect("stdout is piped")),
            child,
        })
    }

    /// Seat this shim for one side of table `id`, with `fallback` playing the
    /// cards it declines
    pub fn seat<'a, F: Strategy>(&'a mut self, id: String, fallback: F) -> Seated<'a, F> {
        Seated {
            shim: self,
            id,
            fallback,
        }
    }

    /// One exchange: the shim's card, or `None` when it declines
    fn ask(&mut self, request: &Value) -> Option<Card> {
        let command = self.command;
        let stdin = self.stdin.as_mut().expect("the shim is running");
        writeln!(stdin, "{request}")
            .and_then(|()| stdin.flush())
            .unwrap_or_else(|error| panic!("writing to the shim `{command}`: {error}"));
        let mut line = String::new();
        let read = self
            .stdout
            .read_line(&mut line)
            .unwrap_or_else(|error| panic!("reading from the shim `{command}`: {error}"));
        assert!(read > 0, "the shim `{command}` exited mid-match");
        let answer: Value = serde_json::from_str(&line)
            .unwrap_or_else(|error| panic!("the shim `{command}` answered {line:?}: {error}"));
        match &answer["card"] {
            Value::Null if answer.get("card").is_some() => None,
            Value::String(card) => Some(card.parse().unwrap_or_else(|error| {
                panic!("the shim `{command}` answered the card {card:?}: {error}")
            })),
            _ => panic!("the shim `{command}` answered {line:?}, not a card"),
        }
    }
}

impl Drop for Shim {
    /// Close the pipe, which is the shim's signal to exit, and reap it
    fn drop(&mut self) {
        drop(self.stdin.take());
        let _ = self.child.wait();
    }
}

/// A [`Shim`] seated at one table
pub struct Seated<'a, F> {
    shim: &'a mut Shim,
    id: String,
    fallback: F,
}

impl<F: Strategy> Strategy for Seated<'_, F> {
    fn play_card(&mut self, view: &View<'_>) -> Card {
        self.shim
            .ask(&request(&self.id, view))
            .unwrap_or_else(|| self.fallback.play_card(view))
    }
}

/// A card as suit letter and rank letter: `SA`, `HT`, `C2`
fn card(card: Card) -> String {
    format!("{}{}", card.suit.letter(), card.rank)
}

fn cards(cards: impl IntoIterator<Item = Card>) -> Vec<String> {
    cards.into_iter().map(card).collect()
}

fn strain(strain: Strain) -> String {
    match strain {
        Strain::Notrump => "NT".into(),
        suit => suit.letter().to_string(),
    }
}

/// What `view`'s seat may see, as one request
fn request(id: &str, view: &View<'_>) -> Value {
    let bidding = view
        .bidding()
        .expect("the arena seats every table from its bidding");
    let (contract, _) = bidding.contract().expect("a seated table has a contract");
    let auction: Vec<String> = bidding
        .auction
        .iter()
        .map(|call| match call {
            Call::Bid(bid) => format!("{}{}", bid.level, strain(bid.strain)),
            other => other.to_string(),
        })
        .collect();
    let dealt = |left: Hand, seat| (left | view.played(seat)).to_string();
    json!({
        "id": id,
        "seat": view.seat().letter(),
        "turn": view.turn().map(|seat| seat.letter()),
        "declarer": view.declarer().letter(),
        "dealer": bidding.dealer.letter(),
        "vulnerability": bidding.vulnerability.to_string(),
        "auction": auction,
        "contract": format!(
            "{}{}{}",
            contract.bid.level,
            strain(contract.bid.strain),
            contract.penalty,
        ),
        "hand": dealt(view.hand(), view.seat()),
        "dummy": view.dummy().map(|left| dealt(left, view.dummy_seat())),
        "tricks": view.tricks().iter().map(|trick| json!({
            "leader": trick.leader.letter(),
            "cards": cards(trick.cards),
            "winner": trick.winner.letter(),
        })).collect::<Vec<_>>(),
        "trick": {
            "leader": view.leader().letter(),
            "cards": cards(view.trick().iter().copied()),
        },
        "legal": cards(view.legal_plays()),
    })
}
