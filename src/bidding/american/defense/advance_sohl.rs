//! Sohl after a takeout double — advancing partner's double of a weak two
//!
//! Their weak two steals the room a normal advance needs, so the `2NT` relay
//! comes back: `agreements.defense.advance_sohl_style` picks plain or transfer Sohl, and
//! [`sohl_rows_over`] emits the rows for whichever style is armed.  Shared by
//! [`super::advance_double`] and [`super::gladiator`].

use super::*;

/// A Section-5 sohl structure for our side's advancer over a single
/// interfering suit `over`, hung off the auction-string `base` (a three-call
/// prefix ending at the advancer's first turn) — the advancer's responses, the
/// relay completion, and (for `Transfer`) the transfer / cue-Stayman answers
/// plus the `(2♦)` Smolen + Leaping-Michaels package.  Shared by
/// [`advance_of_double_package`] (`P* (2X) X -`) and
/// [`gladiator_sohl_package`] (`P* (1M) 1NT (2Y)`).
/// `gate_4333` gates the flat-4333 Stayman/cue carve; callers pass `false` when
/// partner is known short in `over`, `true` when partner is balanced (a 1NT).
/// `takeout` is true when partner's call is a takeout double, so a pass
/// converts it (see `agreements.defense.advance_sohl_forced`).
pub(super) fn sohl_rows_over(
    base: &str,
    over: Suit,
    style: LebensohlStyle,
    gate_4333: bool,
    takeout: bool,
    agreements: &Agreements,
) -> Vec<Entry> {
    let mut entries = Vec::new();

    // Advancer's first action shadows the floor (the builders end in a 0.0 Pass,
    // which covers the weak and penalty-pass hands).
    let advancer = match style {
        LebensohlStyle::Transfer if over == Suit::Diamonds => {
            transfer_stayman_2d_responder(gate_4333, agreements)
        }
        LebensohlStyle::Transfer => transfer_lebensohl_responder(over, gate_4333, agreements),
        _ => lebensohl_responder(over, agreements),
    };
    // The builders' 0-weight Pass is the 1NT context's "nothing to say".  Over
    // partner's takeout double that Pass converts the double, so under
    // `advance_sohl_forced` only a trump stack sits and every other hand left
    // over relays `2NT`.
    let forced = takeout && agreements.defense.advance_sohl_forced;
    let advancer = if forced {
        advancer
            .rule(
                Call::Pass,
                150,
                len(over, 4..) & top_honors(over, 2..) & hcp(6..),
            )
            .rule(Bid::new(2, Strain::Notrump), 1, hcp(0..))
            .alert(LEBENSOHL_RELAY)
    } else {
        advancer
    };
    entries.extend(rows_of(Pattern::node(base), advancer));

    // Partner completes the 2NT relay with a forced 3♣; advancer then signs off.
    let relay = format!("{base} 2NT -");
    entries.extend(rows_of(
        Pattern::node(&relay),
        complete_lebensohl_relay(agreements),
    ));
    // Forced, the relay carries weak hands without a five-card suit: a
    // four-card unbid major bids it over the `3♣` completion.
    let mut rebid = lebensohl_relay_rebid(over, agreements);
    if forced {
        for major in [Suit::Hearts, Suit::Spades] {
            if major != over {
                let strain = Strain::from(major);
                rebid = rebid.rule(
                    Bid::new(3, strain),
                    90,
                    min_level_is(3, strain) & len(major, 4..),
                );
            }
        }
    }
    entries.extend(rows_of(Pattern::node(&format!("{relay} 3♣ -")), rebid));

    // Transfer style: partner answers each 3-level transfer / cue. Over (2♦) the
    // Smolen block below owns the 3-level replies, so this covers (2♥)/(2♠).
    if style == LebensohlStyle::Transfer && over != Suit::Diamonds {
        // Over (2♥)/(2♠) the delayed cue (2NT relay, then their suit) is always
        // *recognized* — answered as Stayman with a stopper — even when the bot
        // never bids it itself, so a human partner who plays it gets a sensible
        // reply. `split` (the default-off `competition.delayed_cue` toggle) additionally
        // makes the bot *bid* the convention and read the direct cue as denying a
        // stopper (so it is answered without a free 3NT).
        let recognize = matches!(over, Suit::Hearts | Suit::Spades);
        let split = agreements.competition.delayed_cue && recognize;
        for bid_suit in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
            let resp = call(3, Strain::from(bid_suit));
            let reply = if bid_suit == over {
                if split {
                    cue_stayman_answer_no_stopper(over)
                } else {
                    cue_stayman_answer(over)
                }
            } else if let Some(target) = transfer_target(bid_suit, over) {
                transfer_completion(target, over, agreements)
            } else {
                continue; // the lowest suit has no transfer target — floored
            };
            entries.extend(rows_of(Pattern::node(&format!("{base} {resp} -")), reply));
        }
        // Delayed cue: `base 2NT - 3♣ - 3X` (their suit) — Stayman with a stopper,
        // answered exactly like the direct cue but with 3NT safe. Wired whenever
        // it could be bid (recognition), independent of whether the bot bids it.
        if recognize {
            let cue = call(3, Strain::from(over));
            entries.extend(rows_of(
                Pattern::node(&format!("{relay} 3♣ - {cue} -")),
                cue_stayman_answer(over),
            ));
        }
    }

    // Transfer over (2♦): 3♣-Stayman + Smolen, the Jacoby transfers
    // (3♦→♥, 3♥→♠, 3♠→♣), and Leaping Michaels 4♣/4♦ — the diamond-only package
    // ported from the 1NT (2♦) context. (2♥/2♠ reuse the Transfer completions above.)
    if style == LebensohlStyle::Transfer && over == Suit::Diamonds {
        let nodes: Vec<(&str, Rules)> = vec![
            // 3♣ Stayman, partner's answer; then Smolen after the 3♦ denial.
            ("3♣ -", stayman_2d_answer()),
            ("3♣ - 3♦ -", smolen_at_three()),
            (
                "3♣ - 3♦ - 3♥ -",
                smolen_completion(Suit::Spades, agreements),
            ),
            (
                "3♣ - 3♦ - 3♠ -",
                smolen_completion(Suit::Hearts, agreements),
            ),
            // Partner showed a 4-card major over Stayman; advancer places.
            ("3♣ - 3♥ -", stayman_2d_fit_rebid(Suit::Hearts)),
            ("3♣ - 3♠ -", stayman_2d_fit_rebid(Suit::Spades)),
            // Jacoby transfers: 3♦→♥, 3♥→♠ (auto-driven), 3♠→♣ (forced GF).
            ("3♦ -", transfer_completion(Suit::Hearts, over, agreements)),
            ("3♥ -", transfer_completion(Suit::Spades, over, agreements)),
            ("3♠ -", clubs_transfer_completion(over, agreements)),
            // Leaping Michaels: 4♦ both majors, 4♣ clubs + a major (ask).
            ("4♦ -", lm_2d_both_majors_advance()),
            ("4♣ -", lm_2d_clubs_ask()),
            ("4♣ - 4♦ -", lm_2d_clubs_major()),
        ];
        for (rest, rules) in nodes {
            entries.extend(rows_of(Pattern::node(&format!("{base} {rest}")), rules));
        }
    }
    entries
}

#[cfg(test)]
mod tests;
