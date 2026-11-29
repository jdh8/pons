//! Responsive doubles — when partner doubles (or overcalls) and they raise
//!
//! Their raise removes the room to bid two suits, so the second double is
//! takeout of the remaining ones.  `agreements.defense.responsive_takeout_enabled` covers the
//! doubled auction, `agreements.defense.responsive_overcall_enabled` the overcalled one,
//! with overcaller's answer to the double.
use super::*;

/// Advancer's action when partner made a takeout double and they raised `t` to `raise_lvl`
///
/// Responsive double: both suits of the rank opposite the opened suit (minor/major).
/// Natural bids at the minimum legal level (2–3) for suits other than `t`, 5-card, 8+ HCP.
fn responsive_doubles(t: Suit, _raise_lvl: u8) -> Rules {
    // Responsive double shows the two unbid suits of the same rank (minor or major).
    let mut rules = if matches!(t, Suit::Hearts | Suit::Spades) {
        // t major → both minors
        Rules::new()
            .rule(
                Call::Double,
                150,
                len(Suit::Clubs, 4..) & len(Suit::Diamonds, 4..) & points(8..),
            )
            .alert(RESPONSIVE)
    } else {
        // t minor → both majors
        Rules::new()
            .rule(
                Call::Double,
                150,
                len(Suit::Hearts, 4..) & len(Suit::Spades, 4..) & points(8..),
            )
            .alert(RESPONSIVE)
    };

    rules = rules.rule(Call::Pass, 0, hcp(0..));

    // Natural bids for suits ≠ t at levels 2 and 3.
    for suit in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
        if suit == t {
            continue;
        }
        let strain = Strain::from(suit);
        for bid_lvl in 2u8..=3 {
            rules = rules.rule(
                Bid::new(bid_lvl, strain),
                100,
                min_level_is(bid_lvl, strain) & len(suit, 5..) & points(8..),
            );
        }
    }
    rules
}

/// Advancer's responsive double after partner *overcalled* `overcall` over their
/// `open`, and they raised (`(1t) overcall (2t) ?`)
///
/// A single-rule node: a `Call::Double` showing the two suits unbid by opener and
/// partner (all four minus `{open, overcall}`), 4+ in each, 8+ points.  By design it
/// has **no** catch-all — a hand that does not qualify gets all `-∞` logits and falls
/// through to the instinct floor's natural advances (mass-aware shadowing,
/// [`Trie::classify_floored`]), so this *layers* a responsive double onto the floor
/// rather than replacing it.  `Double` is always legal here (the opponents have a live
/// contract), so the lone rule cannot trip the silent-pass trap.
//
///
/// Two opt-in gates tighten it: `deny_three` keeps a hand with three cards in
/// partner's suit out (it raises instead), and `hcp_floor` adds a raw-HCP
/// floor under the points band.  Off, each reissues the rule without its term.
// ponytail: faithful reconstruction of the never-committed "8+ floor double" (ledger
// #100); on by default since 2026-11-29.
fn responsive_overcall_doubles(
    open: Suit,
    overcall: Suit,
    deny_three: bool,
    hcp_floor: u8,
) -> Rules {
    let (s1, s2) = unbid_suits(open, overcall);
    let shown = len(s1, 4..) & len(s2, 4..) & points(8..);
    let short = len(overcall, ..=2);
    let rules = Rules::new();
    match (deny_three, hcp_floor) {
        (false, 0) => rules.rule(Call::Double, 150, shown),
        (true, 0) => rules.rule(Call::Double, 150, shown & short),
        (false, floor) => rules.rule(Call::Double, 150, shown & hcp(floor..)),
        (true, floor) => rules.rule(Call::Double, 150, shown & short & hcp(floor..)),
    }
    .alert(RESPONSIVE)
}

/// The two suits neither opener nor overcaller bid, lower first
fn unbid_suits(open: Suit, overcall: Suit) -> (Suit, Suit) {
    let mut unbid = [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades]
        .into_iter()
        .filter(|&s| s != open && s != overcall);
    let s1 = unbid.next().expect("two suits remain unbid");
    let s2 = unbid.next().expect("two suits remain unbid");
    (s1, s2)
}

/// Overcaller's answer to the responsive double (`(1t) overcall (raise) X - ?`)
///
/// Total, so the floor never answers: left to it, overcaller jumped to game in
/// the overcalled suit on three fires in ten and bid one of doubler's suits
/// below game on almost none (`scripts/ab-responsive-overcall.sh`, 2026-11-28).
/// Four cards in one of doubler's suits bid it, the longer first and the higher
/// on a tie, at the cheapest level; a major fit invites with a jump on 13–15
/// where the two level was open and bids game on 16+.  Every other hand rebids
/// the overcalled suit at the cheapest level, promising nothing more.  There is
/// no penalty pass.
// ponytail: doubler's rebid stays the floor's, and a hand with no fit has one
// answer (no 2NT, no three-card preference); author them if the bucket by
// answer in the A/B asks.
fn answer_responsive_overcall(open: Suit, overcall: Suit, raise_lvl: u8) -> Rules {
    let (low, high) = unbid_suits(open, overcall);
    let cheapest = |suit: Suit| raise_lvl + u8::from(suit < open);
    let rules = fit_answers(
        Rules::new(),
        high,
        cheapest(high),
        at_least_as_long(high, low),
    );
    fit_answers(rules, low, cheapest(low), longer_suit(low, high)).rule(
        Bid::new(cheapest(overcall), Strain::from(overcall)),
        0,
        hcp(0..),
    )
}

/// The answers that take doubler's `suit`: game and the jump invitation in a
/// major, then the cheapest bid at `level`
fn fit_answers(
    mut rules: Rules,
    suit: Suit,
    level: u8,
    preferred: Cons<impl Constraint + Clone + 'static>,
) -> Rules {
    let strain = Strain::from(suit);
    let fit = len(suit, 4..) & preferred;
    if matches!(suit, Suit::Hearts | Suit::Spades) && level < 4 {
        rules = rules.rule(Bid::new(4, strain), 300, fit.clone() & points(16..));
        if level == 2 {
            rules = rules.rule(Bid::new(3, strain), 250, fit.clone() & points(13..=15));
        }
    }
    rules.rule(Bid::new(level, strain), 200, fit)
}

/// Responsive doubles: partner doubled for takeout, they raised
///
/// On by default; the A/B knob (`--conv takeout`) turns it off to compare the
/// shipped node against the bare floor.
pub(super) fn responsive_double_package() -> Package {
    Package {
        name: "responsive-double",
        gate: |agreements| agreements.defense.responsive_takeout_enabled,
        entries: |_| {
            let mut entries = Vec::new();
            for suit in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
                let theirs = Strain::from(suit);
                let opening = Bid::new(1, theirs);
                for raise_lvl in [2u8, 3] {
                    let raise = Bid::new(raise_lvl, theirs);
                    entries.extend(rows_of(
                        Pattern::node(&format!("P* ({opening}) X ({raise})")),
                        responsive_doubles(suit, raise_lvl),
                    ));
                }
            }
            entries
        },
    }
}

/// Responsive double after partner's *overcall* and their raise
///
/// On by default since 2026-11-29; off floors the auction.  See
/// `agreements.defense.responsive_overcall_enabled`.
pub(super) fn responsive_overcall_package() -> Package {
    Package {
        name: "responsive-double-over-overcall",
        gate: |agreements| agreements.defense.responsive_overcall_enabled,
        entries: |agreements| {
            let defense = &agreements.defense;
            let mut entries = Vec::new();
            for suit in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
                let theirs = Strain::from(suit);
                let opening = Bid::new(1, theirs);
                for over in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
                    if over == suit {
                        continue;
                    }
                    // Partner's natural overcall of `over` at its minimum level
                    // over 1t: the 1-level if it outranks their suit, else the 2.
                    let over_lvl = if over > suit { 1 } else { 2 };
                    let overcall = Bid::new(over_lvl, Strain::from(over));
                    for raise_lvl in [2u8, 3] {
                        let raise = Bid::new(raise_lvl, theirs);
                        entries.extend(rows_of(
                            Pattern::node(&format!("P* ({opening}) {overcall} ({raise})")),
                            responsive_overcall_doubles(
                                suit,
                                over,
                                defense.responsive_overcall_deny_three,
                                defense.responsive_overcall_hcp_floor,
                            ),
                        ));
                        // Their redouble changes nothing: overcaller still
                        // names the strain.
                        for their in ["-", "(XX)"] {
                            entries.extend(rows_of(
                                Pattern::node(&format!(
                                    "P* ({opening}) {overcall} ({raise}) X {their}"
                                )),
                                answer_responsive_overcall(suit, over, raise_lvl),
                            ));
                        }
                    }
                }
            }
            entries
        },
    }
}
