use super::*;

/// A few self-play boards and their reader, small enough for a unit test
fn fixture(count: usize) -> (Vec<Deal>, TableReader) {
    self_play(&Args {
        x: Engine::First,
        y: Engine::First,
        count,
        seed: 20_261_225,
        worlds: 4,
        vulnerability: AbsoluteVulnerability::NONE,
        dump: None,
    })
}

fn run(boards: &[Deal], reader: &TableReader, engines: (Engine, Engine)) -> Report {
    play_match(boards, reader, engines, 4, 20_261_225).expect("legal plays only")
}

/// The plan's three self-checks, on one set of boards.
#[test]
fn the_arena_checks_itself() {
    let (boards, reader) = fixture(6);
    assert!(boards.len() >= 4, "most boards reach a contract");

    // A homogeneous deterministic field is exactly level: both tables play
    // card for card.
    let engines = (Engine::MonteCarlo, Engine::MonteCarlo);
    let level = run(&boards, &reader, engines);
    assert!(level.imps.iter().all(|&swing| swing == 0));
    assert!(level.tricks.iter().all(|made| made[0] == made[1]));
    assert!(
        level
            .summary(engines)
            .starts_with("X − Y: 0.000 ± 0.000 IMPs/board"),
        "{}",
        level.summary(engines),
    );

    // The make objective changes declarer's cards only: as the defence it
    // is the Monte-Carlo player, so table 2 repeats the level field's.
    let make = run(
        &boards,
        &reader,
        (Engine::MonteCarloMake, Engine::MonteCarlo),
    );
    for (made, level) in make.tricks.iter().zip(&level.tricks) {
        assert_eq!(made[1], level[1]);
    }

    // The gated engine is the level field's declarer below the three level
    // and the make declarer's from there up.
    let gated = run(
        &boards,
        &reader,
        (Engine::MonteCarloMake3, Engine::MonteCarlo),
    );
    for (board, made) in boards
        .iter()
        .zip(&gated.tricks)
        .enumerate()
        .map(|(i, pair)| {
            let from = if pair.0.contract.bid.level.get() < 3 {
                &level
            } else {
                &make
            };
            (from.tricks[i], pair.1)
        })
    {
        assert_eq!(board, *made);
    }

    // One seed twice gives one report.
    let again = run(&boards, &reader, engines);
    assert_eq!(level.plays, again.plays);
    assert_eq!(level.summary(engines), again.summary(engines));

    // An oracle against an oracle reproduces the double-dummy trick count
    // on every board and gives nothing up.
    let oracles = run(&boards, &reader, (Engine::DoubleDummy, Engine::DoubleDummy));
    for made in &oracles.tricks {
        assert_eq!([made[0], made[1]], [made[2]; 2]);
    }
    assert_eq!(oracles.regret, [[[0; 13]; 3]; 2]);
}

/// The swing is X's: the oracle beats the floor and never errs, while every
/// trick the floor gives up lands in Y's rows.
#[test]
fn the_swing_and_the_regret_are_signed_for_x() {
    let (boards, reader) = fixture(8);
    let report = run(&boards, &reader, (Engine::DoubleDummy, Engine::First));
    assert!(report.imps.iter().all(|&swing| swing >= 0));
    assert!(report.imps.iter().sum::<i64>() > 0);
    assert_eq!(report.regret[0], [[0; 13]; 3]);
    assert!(report.regret[1].iter().flatten().sum::<u32>() > 0);
    // Each board's two results differ from double dummy by exactly what the
    // floor gave up there, so the totals reconcile.
    let (mut gained, mut lost) = (0u32, 0u32);
    for made in &report.tricks {
        gained += u32::from(made[0] - made[2]);
        lost += u32::from(made[2] - made[1]);
    }
    let floor = report.regret[1];
    assert_eq!(gained, floor[0].iter().chain(&floor[2]).sum::<u32>());
    assert_eq!(lost, floor[1].iter().sum::<u32>());
}

/// The shim seam, on two shell one-liners: one declines every card, so the
/// arena's own Monte-Carlo player plays for it; one answers the first card
/// of `legal`, which is the floor engine.  Either must tie its built-in twin
/// card for card.
#[cfg(unix)]
#[test]
fn a_shim_plays_what_its_twin_plays() {
    let (boards, reader) = fixture(6);
    let dir = std::env::temp_dir().join(format!("pons-play-shim-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a temporary directory");
    let shim = |name: &str, body: &str| -> Engine {
        let path = dir.join(name);
        std::fs::write(&path, format!("while read -r line; do {body}; done\n")).expect("a script");
        format!("sh {}", path.display()).parse().expect("a command")
    };
    let declines = shim("declines.sh", r#"echo '{"card":null}'"#);
    let first = shim(
        "first.sh",
        r#"card=${line#*\"legal\":\[\"}; echo "{\"card\":\"${card%%\"*}\"}""#,
    );
    assert_eq!(first.name(), "first");

    for (shim, twin) in [(declines, Engine::MonteCarlo), (first, Engine::First)] {
        let report = run(&boards, &reader, (shim, twin));
        assert!(report.imps.iter().all(|&swing| swing == 0), "{shim:?}");
        let twins = run(&boards, &reader, (twin, twin));
        // Past the engine's name, every table's cards are its twin's.
        let cards = |report: &Report| -> Vec<String> {
            let tail = |line: &String| line.split_once('|').expect("a play line").1.to_owned();
            report.plays.iter().map(tail).collect()
        };
        assert_eq!(cards(&report), cards(&twins), "{shim:?}");
    }
    std::fs::remove_dir_all(&dir).expect("removing the scripts");
}
