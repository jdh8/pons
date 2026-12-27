//! Duplicate card-play match between two engines (play-engine plan, phase 0c).
//!
//! Every board is one deal in one contract, played at two tables with the
//! lineups swapped: engine X declares at table 1 and defends at table 2,
//! engine Y the reverse.  The auction is fixed, so the two tables differ only
//! in the cards played, and the board's swing is X's.
//!
//! - **Boards** are bid in `american()` self-play (deal `i` is a pure
//!   function of `(--seed, i)`, the dealer rotates), or read from table A of
//!   an aligned dump (`--dump`, a `bba-gen` file or shard directory).
//! - **Engines** see only their [`View`]; the Monte-Carlo player reads the
//!   auction through `common::TableReader`.  The double-dummy oracle is the
//!   one cheat, and it is handed the deal by name.
//! - **The report** prints every card, then paired IMPs per board with a 95%
//!   interval, mean declarer tricks, and the regret table: the tricks each
//!   engine gave up against double dummy, by role and trick number.
//!
//! A card the [`Table`] refuses aborts the match, so a rules disagreement
//! cannot skew a result.  Scoring is plain: both tables play the same
//! contract, so a perfect-defence score adds no independent signal.
//!
//! ```text
//! cargo run --release --features serde --example play-arena -- \
//!     --x monte-carlo --y double-dummy --count 256 --seed 1
//! ```
//!
//! An engine name with a `/` in it is a command: an outside engine behind
//! the JSON-lines protocol of [`shim`] (`--x scripts/play-shims/rulebot`).

use anyhow::Context as _;
use clap::Parser;
use contract_bridge::auction::Auction;
use contract_bridge::deck::full_deal;
use contract_bridge::{AbsoluteVulnerability, Card, Contract, FullDeal, Seat};
use ddss::{Board, CurrentTrick, PlayTrace, Solver};
use pons::american;
use pons::bidding::Inferences;
use pons::bidding::agreements::Agreements;
use pons::play::{Bidding, Strategy, Table, View};
use pons::scoring::{final_contract, imps, ns_score_tricks};
use pons::single_dummy::{DeclarerObjective, DoubleDummy, MonteCarlo};
use rand::rngs::StdRng;
use rayon::prelude::*;
use std::fmt::Write as _;

#[path = "../common/mod.rs"]
#[allow(dead_code)]
mod common;
use common::{TableReader, bid_out, board_rng, mean_with_ci};

mod shim;
use shim::Shim;

/// A card player the arena can seat
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Engine {
    /// pons's Monte-Carlo double-dummy player, `--worlds` per decision
    MonteCarlo,
    /// The same player with a declarer who plays to make the contract
    /// (`DeclarerObjective::Make`) instead of for mean tricks; its defence
    /// is the Monte-Carlo player's
    MonteCarloMake,
    /// `MonteCarloMake` from the three level up, `MonteCarlo` below: run
    /// `play-make` read the make objective as a loss at levels 1-2 and a
    /// gain from level 3 (a post-hoc slice this engine is there to test)
    MonteCarloMake3,
    /// The oracle: the double-dummy best card of the actual deal
    DoubleDummy,
    /// The first legal card in the hand's fixed order: a floor, not a player
    First,
    /// An outside engine: a command speaking the [`shim`] protocol
    Shim {
        /// The command's file name, for the report
        name: &'static str,
        command: &'static str,
    },
}

impl std::str::FromStr for Engine {
    type Err = String;

    /// A built-in engine by name, or a command, named after its first word
    /// with a `/` (`python3 scripts/play-shims/ben.py` is `ben`)
    fn from_str(s: &str) -> Result<Self, String> {
        const BUILT_IN: [Engine; 5] = [
            Engine::MonteCarlo,
            Engine::MonteCarloMake,
            Engine::MonteCarloMake3,
            Engine::DoubleDummy,
            Engine::First,
        ];
        if let Some(engine) = BUILT_IN.into_iter().find(|engine| engine.name() == s) {
            return Ok(engine);
        }
        let program = s.split_whitespace().find(|word| word.contains('/'));
        let Some(name) = program.and_then(|word| std::path::Path::new(word).file_stem()) else {
            let names = BUILT_IN.map(Engine::name).join(", ");
            return Err(format!(
                "expected one of {names}, or a shim command with a `/`"
            ));
        };
        // Leaked so the engine stays `Copy`: two strings per run.
        Ok(Self::Shim {
            name: name.to_string_lossy().into_owned().leak(),
            command: s.to_owned().leak(),
        })
    }
}

impl Engine {
    fn name(self) -> &'static str {
        match self {
            Self::MonteCarlo => "monte-carlo",
            Self::MonteCarloMake => "monte-carlo-make",
            Self::MonteCarloMake3 => "monte-carlo-make3",
            Self::DoubleDummy => "double-dummy",
            Self::First => "first",
            Self::Shim { name, .. } => name,
        }
    }

    /// Start this engine's process, if it is an outside engine
    fn spawn(self) -> anyhow::Result<Option<Shim>> {
        match self {
            Self::Shim { command, .. } => Shim::spawn(command).map(Some),
            _ => Ok(None),
        }
    }

    /// Seat this engine for one side of one table; `shim` is its process
    /// and the table's id, for an outside engine
    fn seat<'a>(
        self,
        solver: &'a Solver,
        rng: &'a mut StdRng,
        shim: Option<(&'a mut Shim, String)>,
        deal: FullDeal,
        contract: Contract,
        worlds: usize,
    ) -> Box<dyn Strategy + 'a> {
        match self {
            Self::Shim { .. } => {
                let (shim, id) = shim.expect("an outside engine was spawned");
                Box::new(shim.seat(id, MonteCarlo::new(solver, rng, worlds)))
            }
            Self::MonteCarloMake3 if contract.bid.level.get() < 3 => {
                Box::new(MonteCarlo::new(solver, rng, worlds))
            }
            Self::MonteCarlo => Box::new(MonteCarlo::new(solver, rng, worlds)),
            Self::MonteCarloMake | Self::MonteCarloMake3 => Box::new(
                MonteCarlo::new(solver, rng, worlds)
                    .objective(DeclarerObjective::Make(6 + contract.bid.level.get())),
            ),
            Self::DoubleDummy => Box::new(DoubleDummy::new(solver, deal)),
            Self::First => Box::new(|view: &View<'_>| {
                view.legal_plays()
                    .into_iter()
                    .next()
                    .expect("the actor has a legal play")
            }),
        }
    }
}

#[derive(Parser)]
#[command(about = "Duplicate card-play match: paired IMPs, mean tricks, regret against DD")]
struct Args {
    /// Engine X: declares at table 1, defends at table 2.  One of
    /// monte-carlo, monte-carlo-make, monte-carlo-make3, double-dummy,
    /// first, or a shim command (it has a `/`)
    #[arg(long, default_value = "monte-carlo")]
    x: Engine,
    /// Engine Y: defends at table 1, declares at table 2
    #[arg(long, default_value = "double-dummy")]
    y: Engine,
    /// Boards to deal and bid (pass-outs are dropped), or to take from --dump
    #[arg(short, long, default_value_t = 256)]
    count: usize,
    /// Seed: deal `i` and both sides' sampling at board `i` are keyed on
    /// (seed, i); fresh per experiment
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// Worlds per Monte-Carlo decision
    #[arg(long, default_value_t = 16)]
    worlds: usize,
    /// Vulnerability the boards are bid and scored at (a dump brings its own)
    #[arg(short, long, default_value = "none")]
    vulnerability: AbsoluteVulnerability,
    /// Take the boards from table A of this aligned dump instead of self-play.
    /// The auctions are read through the default book: the dump's own floor
    /// and knobs are not rebuilt
    #[arg(long)]
    dump: Option<String>,
}

/// One board to play: a deal and the auction that set its contract
struct Deal {
    index: usize,
    deal: FullDeal,
    bidding: Bidding,
    contract: Contract,
    declarer: Seat,
}

/// Roles of the regret table
const ROLES: [&str; 3] = ["lead", "declarer", "defence"];

/// Everything a match produced
#[derive(Default)]
struct Report {
    /// One line per table: the contract, the result and every card
    plays: Vec<String>,
    /// X's swing per board, in IMPs
    imps: Vec<i64>,
    /// Declarer's tricks per board: `[X declaring, Y declaring, double dummy]`
    tricks: Vec<[u8; 3]>,
    /// Tricks given up against double dummy, `[engine][role][trick]`
    regret: [[[u32; 13]; 3]; 2],
}

/// One table's result
struct Played {
    /// Declarer's tricks
    tricks: u8,
    /// Declarer's double-dummy tricks before the opening lead
    double_dummy: u8,
    /// Every card, trick by trick
    log: String,
    /// Each card that gave tricks up against double dummy:
    /// `(by the declaring side?, role, trick, tricks)`
    given_up: Vec<(bool, usize, usize, u8)>,
}

/// Play one table out and price every card against double dummy
fn play_table(
    board: &Deal,
    readings: &[(Seat, Inferences)],
    solver: &Solver,
    declaring: &mut dyn Strategy,
    defending: &mut dyn Strategy,
) -> anyhow::Result<Played> {
    let mut table = Table::from_bidding(board.deal, board.bidding.clone())
        .context("a board with a contract seats a table")?;
    for (seat, inferences) in readings {
        table = table.with_inferences(*seat, inferences.clone());
    }
    let tricks = table
        .run(declaring, defending)
        .with_context(|| format!("board {}", board.index))?;

    let leader = board.declarer.lho();
    let cards: Vec<Card> = table
        .tricks()
        .iter()
        .flat_map(|trick| trick.cards)
        .collect();
    let analysis = solver.analyse_play(&PlayTrace {
        board: Board::try_new(
            board.deal.into(),
            CurrentTrick::new(board.contract.bid.strain, leader),
        )
        .expect("a full deal at trick one is a valid board"),
        cards: cards.iter().copied().collect(),
    });
    let values: Vec<u8> = analysis.tricks.iter().map(|&t| u8::from(t)).collect();

    // Declarer's double-dummy tricks fall when the declaring side errs and
    // rise when a defender does.
    let mut given_up = Vec::new();
    let mut log = String::new();
    for (number, trick) in table.tricks().iter().enumerate() {
        let mut seat = trick.leader;
        log.push(' ');
        for (position, card) in trick.cards.iter().enumerate() {
            let at = 4 * number + position;
            let declaring_side = seat == board.declarer || seat == board.declarer.partner();
            // The solver stops before the thirteenth trick, which is forced.
            let lost = match (values.get(at), values.get(at + 1)) {
                (Some(&before), Some(&after)) if declaring_side => before.saturating_sub(after),
                (Some(&before), Some(&after)) => after.saturating_sub(before),
                _ => 0,
            };
            let role = match (at, declaring_side) {
                (0, _) => 0,
                (_, true) => 1,
                (_, false) => 2,
            };
            if lost > 0 {
                given_up.push((declaring_side, role, number, lost));
            }
            write!(log, "{card}").expect("writing to a string");
            seat = seat.lho();
        }
    }
    Ok(Played {
        tricks,
        double_dummy: values[0],
        log,
        given_up,
    })
}

/// Play every board at both tables
fn play_match(
    boards: &[Deal],
    reader: &TableReader,
    (x, y): (Engine, Engine),
    worlds: usize,
    seed: u64,
) -> anyhow::Result<Report> {
    let solver = pons::dd::solver();
    let mut report = Report::default();
    // One process per team, for the whole match.
    let mut shims = [x.spawn()?, y.spawn()?];
    for board in boards {
        let Bidding {
            dealer,
            vulnerability,
            ref auction,
        } = board.bidding;
        let readings: Vec<(Seat, Inferences)> =
            [board.declarer, board.declarer.lho(), board.declarer.rho()]
                .into_iter()
                .map(|seat| (seat, reader.view(auction, dealer, seat, vulnerability)))
                .collect();

        let mut scores = [0i64; 2];
        let mut made = [0u8; 3];
        // Table 1 seats X as declarer, table 2 seats Y.  Sampling is keyed
        // on the role, not the engine, so a homogeneous field plays both
        // tables card for card.
        for (table, (declaring, defending)) in [(x, y), (y, x)].into_iter().enumerate() {
            let mut rngs =
                [0x000d_ec1a, 0x000d_efe0].map(|salt| board_rng(seed ^ salt, board.index as u64));
            let [declarer_rng, defender_rng] = &mut rngs;
            let [x_shim, y_shim] = &mut shims;
            let (declarer_shim, defender_shim) = if table == 0 {
                (x_shim, y_shim)
            } else {
                (y_shim, x_shim)
            };
            let id = format!("{}/{}", board.index, table + 1);
            let mut declarer = declaring.seat(
                &solver,
                declarer_rng,
                declarer_shim.as_mut().map(|shim| (shim, id.clone())),
                board.deal,
                board.contract,
                worlds,
            );
            let mut defender = defending.seat(
                &solver,
                defender_rng,
                defender_shim.as_mut().map(|shim| (shim, id)),
                board.deal,
                board.contract,
                worlds,
            );
            let Played {
                tricks,
                double_dummy,
                log,
                given_up,
            } = play_table(
                board,
                &readings,
                &solver,
                declarer.as_mut(),
                defender.as_mut(),
            )?;
            scores[table] = ns_score_tricks(board.contract, board.declarer, tricks, vulnerability);
            made[table] = tricks;
            made[2] = double_dummy;
            for (declaring_side, role, trick, lost) in given_up {
                // Team 0 is X: the declaring side at table 1, the defence at 2.
                let team = usize::from(declaring_side != (table == 0));
                report.regret[team][role][trick] += u32::from(lost);
            }
            report.plays.push(format!(
                "play {} {} {} by {} {}={} tricks {tricks} dd {double_dummy} |{log}",
                board.index,
                table + 1,
                board.contract,
                board.declarer,
                if table == 0 { "X" } else { "Y" },
                declaring.name(),
            ));
        }
        let sign = match board.declarer {
            Seat::North | Seat::South => 1,
            Seat::East | Seat::West => -1,
        };
        report.imps.push(imps(sign * (scores[0] - scores[1])));
        report.tricks.push(made);
    }
    Ok(report)
}

impl Report {
    /// The summary: paired IMPs, mean tricks and the regret table
    #[allow(clippy::cast_precision_loss)]
    fn summary(&self, (x, y): (Engine, Engine)) -> String {
        let boards = self.imps.len().max(1) as f64;
        let (mean, half_width) = mean_with_ci(&self.imps);
        let mean_tricks = |column: usize| {
            self.tricks
                .iter()
                .map(|made| f64::from(made[column]))
                .sum::<f64>()
                / boards
        };
        let mut out = String::new();
        writeln!(out, "X − Y: {mean:.3} ± {half_width:.3} IMPs/board (95%)").expect("string");
        writeln!(
            out,
            "mean declarer tricks: X {:.3}, Y {:.3}, double dummy {:.3}",
            mean_tricks(0),
            mean_tricks(1),
            mean_tricks(2),
        )
        .expect("string");
        writeln!(
            out,
            "\ntricks given up against double dummy, per board (by trick 1..13)"
        )
        .expect("string");
        for (team, (side, engine)) in [("X", x), ("Y", y)].into_iter().enumerate() {
            for (role, label) in ROLES.into_iter().enumerate() {
                let by_trick = self.regret[team][role];
                write!(
                    out,
                    "{side} {:<13} {label:<9} {:>6.3} |",
                    engine.name(),
                    f64::from(by_trick.iter().sum::<u32>()) / boards,
                )
                .expect("string");
                for lost in by_trick {
                    write!(out, " {:.2}", f64::from(lost) / boards).expect("string");
                }
                out.push('\n');
            }
        }
        out
    }
}

/// Deal and bid `count` boards in `american()` self-play, dropping pass-outs
fn self_play(args: &Args) -> (Vec<Deal>, TableReader) {
    let partnership = american(&Agreements::default()).bind();
    let boards = (0..args.count)
        .into_par_iter()
        .filter_map(|index| {
            let deal = full_deal(&mut board_rng(args.seed, index as u64));
            let dealer = Seat::ALL[index % 4];
            let auction = bid_out(
                &partnership,
                &partnership,
                true,
                dealer,
                args.vulnerability,
                &deal,
            );
            seated(index, deal, dealer, args.vulnerability, auction)
        })
        .collect();
    (
        boards,
        TableReader::self_play(&partnership, &partnership, false),
    )
}

/// The first `count` boards of a dump's table A, read through the default
/// book with the dump's own declaration of the opponents
///
/// An approximation for any dump the default book did not bid: the generating
/// floor and knobs (`gen_args`) are not rebuilt here, as `ab-dump-sd` does
/// for its arms.
fn from_dump(path: &str, count: usize) -> (Vec<Deal>, TableReader) {
    let dump = common::load_dump(path);
    let agreements = Agreements::default();
    let mut partnership = american(&agreements).bind();
    if dump.declares_european_minors() {
        partnership = common::european_minors_opponents(partnership, &agreements);
    }
    let vulnerability = dump.vulnerability;
    let boards = dump
        .boards
        .into_iter()
        .take(count)
        .enumerate()
        .filter_map(|(index, board)| {
            seated(
                index,
                board.deal,
                board.dealer,
                vulnerability,
                board.table_a,
            )
        })
        .collect();
    (boards, TableReader::new(partnership))
}

/// A board with a contract, or `None` for a pass-out
fn seated(
    index: usize,
    deal: FullDeal,
    dealer: Seat,
    vulnerability: AbsoluteVulnerability,
    auction: Auction,
) -> Option<Deal> {
    let (contract, declarer) = final_contract(&auction, dealer)?;
    Some(Deal {
        index,
        deal,
        bidding: Bidding {
            dealer,
            vulnerability,
            auction,
        },
        contract,
        declarer,
    })
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let (boards, reader) = match &args.dump {
        Some(path) => from_dump(path, args.count),
        None => self_play(&args),
    };
    let report = play_match(&boards, &reader, (args.x, args.y), args.worlds, args.seed)?;
    for line in &report.plays {
        println!("{line}");
    }
    println!(
        "=== play arena: X={} vs Y={}, {} contracts of {} boards from {}, {} worlds, seed {} ===",
        args.x.name(),
        args.y.name(),
        boards.len(),
        args.count,
        args.dump.as_deref().unwrap_or("self-play"),
        args.worlds,
        args.seed,
    );
    println!("reading: {}", reader.mode());
    print!("{}", report.summary((args.x, args.y)));
    Ok(())
}

#[cfg(test)]
mod tests;
