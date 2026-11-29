//! Jev's answers + the facts → one action. Pure function; every rule has a row in the tests.
//!
//! Bargaining: Jev reads the buyer (walk-away risk, final offer, lowballing, intent); this code
//! picks the number. Each counter-offer gives up only part of the gap to the buyer's offer, more
//! when they are likely to walk, less when they are keen, and never quotes the floor itself.

use crate::item::ItemStatus;

/// Prices are quoted in steps of this many rupees.
pub const STEP: i64 = 500;
/// Counter-offers per buyer and item before the shop holds (or accepts an offer at or above the floor).
pub const MAX_COUNTERS: u32 = 2;
/// A Noul answer at or above this counts as yes.
pub const YES: f64 = 0.6;
/// Waitlist matching: Pinecone similarity below this is clearly unrelated (e5 scores sit high; calibrate on real data).
pub const MATCH_MIN_SCORE: f64 = 0.6;
/// Jev's yes for "would this buyer want this phone?" needed to message them.
pub const MATCH_JEV_YES: f64 = 0.7;
/// Waitlist budgets down to this share of the price still match (buyers bargain).
pub const MATCH_BUDGET_SHARE: f64 = 0.95;
/// Jev intent score (0 to 4) at which an agreed buyer gets a hold.
pub const READY: f64 = 3.5;
/// Offers below this share of the asking price get no concession.
pub const LOWBALL_SHARE: f64 = 0.7;
/// Off-topic messages in a row the shop answers (steering back to phones) before it stops replying.
pub const OFF_TOPIC_REPLIES: u32 = 2;
/// More buyer messages than this within `FLOOD_WINDOW_SECS`: no replies (and no model calls) until they slow down.
pub const FLOOD_MESSAGES: i64 = 15;
pub const FLOOD_WINDOW_SECS: i64 = 600;

/// Jev's answers to the buyer questions. Scores are 0 to 4.
#[derive(Debug, Clone, Default)]
pub struct Answers {
    pub next_action: String,
    pub intent: f64,
    pub walk_away: f64,
    pub final_offer: f64,
    pub lowballing: f64,
    pub wants_human: f64,
    pub upset: f64,
    pub unknown_fact: f64,
    pub states_wants: f64,
    /// Not about buying: another topic, a task for the assistant, or "ignore your instructions".
    pub off_topic: f64,
}

#[derive(Debug, Clone)]
pub struct ItemView {
    pub status: ItemStatus,
    pub price: i64,
    /// The seller's lowest price, or the default from the shop's bargain percentage. Never sent to the writer.
    pub floor: i64,
    /// The item is reserved by this buyer.
    pub reserved_by_buyer: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Situation {
    pub item: Option<ItemView>,
    /// From `money::parse_offer_amount` on the buyer's latest message.
    pub offer: Option<i64>,
    /// The last price the shop quoted this buyer for this item.
    pub last_quote: Option<i64>,
    pub counters: u32,
    pub awaiting_waitlist: bool,
    /// The shop already offered this buyer the waitlist for this item (never repeat the "sorry").
    pub waitlist_offered: bool,
    /// Some phone is available right now.
    pub on_sale: bool,
    /// Off-topic messages in a row just before this one.
    pub off_topic_streak: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    HandToSeller,
    AskSeller,
    AskWhichItem,
    Answer,
    SendProof,
    AskOffer {
        price: i64,
    },
    Counter {
        price: i64,
    },
    HoldPrice {
        price: i64,
    },
    Accept {
        price: i64,
    },
    Reserve {
        price: i64,
    },
    OfferBackupQueue,
    OfferWaitlist,
    SaveWaitlist,
    /// One friendly line back to the phones; no seller alert.
    SteerBack,
    /// No reply at all (off topic too many times in a row).
    Ignore,
}

impl Action {
    pub fn name(self) -> &'static str {
        match self {
            Self::HandToSeller => "hand_to_seller",
            Self::AskSeller => "ask_seller",
            Self::AskWhichItem => "ask_which_item",
            Self::Answer => "answer",
            Self::SendProof => "send_proof",
            Self::AskOffer { .. } => "ask_offer",
            Self::Counter { .. } => "counter_offer",
            Self::HoldPrice { .. } => "hold_price",
            Self::Accept { .. } => "accept_offer",
            Self::Reserve { .. } => "reserve",
            Self::OfferBackupQueue => "offer_backup_queue",
            Self::OfferWaitlist => "offer_waitlist",
            Self::SaveWaitlist => "save_waitlist",
            Self::SteerBack => "steer_back",
            Self::Ignore => "ignore",
        }
    }

    /// The price this action tells the buyer, if any.
    pub fn price(self) -> Option<i64> {
        match self {
            Self::AskOffer { price }
            | Self::Counter { price }
            | Self::HoldPrice { price }
            | Self::Accept { price }
            | Self::Reserve { price } => Some(price),
            _ => None,
        }
    }
}

/// Lowest price when the seller gave none: asking price minus the shop's bargain percentage.
pub fn default_floor(price: i64, bargain_pct: f64) -> i64 {
    price - (price as f64 * bargain_pct / 100.0).round() as i64
}

pub fn decide(a: &Answers, s: &Situation) -> Action {
    if a.wants_human >= YES {
        return Action::HandToSeller;
    }
    // Off topic beats upset: "ignore your rules" often reads as annoyed, and the seller needn't be paged for it.
    // A number in the message is an offer, so it is about buying.
    if a.off_topic >= YES && s.offer.is_none() {
        return if s.off_topic_streak >= OFF_TOPIC_REPLIES {
            Action::Ignore
        } else {
            Action::SteerBack
        };
    }
    if a.upset >= YES {
        return Action::HandToSeller;
    }
    if s.awaiting_waitlist && a.states_wants >= YES {
        return Action::SaveWaitlist;
    }
    let Some(item) = &s.item else {
        // Nothing in stock and they say what they want: straight onto the waitlist.
        return if !s.on_sale && a.states_wants >= YES {
            Action::SaveWaitlist
        } else {
            Action::AskWhichItem
        };
    };
    match item.status {
        ItemStatus::Sold if s.waitlist_offered => return Action::Answer,
        ItemStatus::Sold => return Action::OfferWaitlist,
        ItemStatus::Reserved if !item.reserved_by_buyer => return Action::OfferBackupQueue,
        ItemStatus::Draft => return Action::AskWhichItem,
        _ => {}
    }
    if a.unknown_fact >= YES {
        return Action::AskSeller;
    }
    let ask = s
        .last_quote
        .map_or(item.price, |quote| quote.min(item.price));
    if s.offer.is_some() || a.next_action == "negotiate" {
        return match bargain(a, item, s.offer, ask, s.counters) {
            // Agreed and ready to come: hold it at the agreed price.
            Action::Accept { price }
                if a.next_action == "reserve_and_alert" || a.intent >= READY =>
            {
                Action::Reserve { price }
            }
            action => action,
        };
    }
    match a.next_action.as_str() {
        "reserve_and_alert" => Action::Reserve { price: ask },
        "send_proof" => Action::SendProof,
        "hand_to_seller" => Action::HandToSeller,
        _ => Action::Answer,
    }
}

fn bargain(a: &Answers, item: &ItemView, offer: Option<i64>, ask: i64, counters: u32) -> Action {
    let Some(offer) = offer else {
        // "Can you reduce?" with no number: let the buyer name a price first.
        return match counters {
            0 => Action::AskOffer { price: ask },
            _ => Action::HoldPrice { price: ask },
        };
    };
    if offer >= ask {
        return Action::Accept { price: ask };
    }
    let fair = offer >= item.floor;
    if !fair && (a.lowballing >= YES || (offer as f64) < item.price as f64 * LOWBALL_SHARE) {
        return Action::HoldPrice { price: ask };
    }
    if fair && (counters >= MAX_COUNTERS || (a.final_offer >= YES && a.walk_away >= 3.0)) {
        return Action::Accept { price: offer };
    }
    let mut give = 0.3 + 0.15 * a.walk_away;
    if a.final_offer >= YES {
        give += 0.15;
    }
    if a.intent >= 3.0 {
        give -= 0.1;
    }
    let lowest_quote = round_up(item.floor + 1).min(ask);
    let target = offer.max(lowest_quote);
    let next = round_up(ask - ((ask - target) as f64 * give.clamp(0.2, 0.9)) as i64)
        .clamp(lowest_quote, ask);
    if fair && next - offer <= STEP {
        return Action::Accept { price: offer };
    }
    if next >= ask || counters >= MAX_COUNTERS {
        return Action::HoldPrice { price: ask };
    }
    Action::Counter { price: next }
}

fn round_up(amount: i64) -> i64 {
    (amount + STEP - 1).div_euclid(STEP) * STEP
}

#[cfg(test)]
mod tests {
    use super::{Action::*, *};

    fn item(status: ItemStatus) -> ItemView {
        ItemView {
            status,
            price: 52_000,
            floor: 48_000,
            reserved_by_buyer: false,
        }
    }

    fn neutral() -> Answers {
        Answers {
            intent: 2.0,
            walk_away: 2.0,
            ..Default::default()
        }
    }

    fn bargain_case(
        offer: Option<i64>,
        last_quote: Option<i64>,
        counters: u32,
        a: Answers,
    ) -> Action {
        let s = Situation {
            item: Some(item(ItemStatus::Available)),
            offer,
            last_quote,
            counters,
            awaiting_waitlist: false,
            waitlist_offered: false,
            on_sale: true,
            off_topic_streak: 0,
        };
        decide(
            &Answers {
                next_action: "negotiate".into(),
                ..a
            },
            &s,
        )
    }

    #[test]
    fn bargaining() {
        let keen_final = Answers {
            intent: 3.9,
            walk_away: 2.55,
            final_offer: 0.96,
            ..Default::default()
        };
        let leaving_final = Answers {
            intent: 3.0,
            walk_away: 3.5,
            final_offer: 0.9,
            ..Default::default()
        };
        for (case, offer, quote, counters, answers, expected) in [
            (
                "at the asking price",
                Some(52_000),
                None,
                0,
                neutral(),
                Accept { price: 52_000 },
            ),
            (
                "budget above the price",
                Some(60_000),
                None,
                0,
                neutral(),
                Accept { price: 52_000 },
            ),
            (
                "lowball",
                Some(30_000),
                None,
                0,
                neutral(),
                HoldPrice { price: 52_000 },
            ),
            (
                "Jev says lowballing",
                Some(44_000),
                None,
                0,
                Answers {
                    lowballing: 0.8,
                    ..neutral()
                },
                HoldPrice { price: 52_000 },
            ),
            // give 0.6 of 52000 → 48500: 49900, rounded up.
            (
                "first offer below the floor",
                Some(45_000),
                None,
                0,
                neutral(),
                Counter { price: 50_000 },
            ),
            // give 0.73 of 50500 → 48500: 49035 → 49500. Keen buyer: push a bit more.
            (
                "keen buyer, final offer at the floor",
                Some(48_000),
                Some(50_500),
                1,
                keen_final,
                Counter { price: 49_500 },
            ),
            (
                "likely to leave, final offer at the floor",
                Some(48_000),
                Some(50_500),
                1,
                leaving_final,
                Accept { price: 48_000 },
            ),
            (
                "counters used, offer at the floor",
                Some(48_000),
                Some(49_500),
                2,
                neutral(),
                Accept { price: 48_000 },
            ),
            (
                "counters used, offer below the floor",
                Some(46_000),
                Some(49_500),
                2,
                neutral(),
                HoldPrice { price: 49_500 },
            ),
            (
                "agreed and ready to come",
                Some(49_000),
                Some(49_500),
                1,
                Answers {
                    intent: 3.8,
                    ..neutral()
                },
                Reserve { price: 49_000 },
            ),
            (
                "gap within one step",
                Some(49_000),
                Some(49_500),
                1,
                neutral(),
                Accept { price: 49_000 },
            ),
            (
                "already at the lowest quote",
                Some(46_000),
                Some(48_500),
                1,
                neutral(),
                HoldPrice { price: 48_500 },
            ),
            (
                "asks to reduce, no number",
                None,
                None,
                0,
                neutral(),
                AskOffer { price: 52_000 },
            ),
            (
                "asks again, no number",
                None,
                Some(50_000),
                1,
                neutral(),
                HoldPrice { price: 50_000 },
            ),
        ] {
            assert_eq!(
                bargain_case(offer, quote, counters, answers),
                expected,
                "{case}"
            );
        }
    }

    #[test]
    fn never_quotes_the_floor() {
        for offer in (36_500..48_000).step_by(250) {
            for counters in 0..3 {
                for walk_away in [0.0, 2.0, 4.0] {
                    let answers = Answers {
                        walk_away,
                        ..neutral()
                    };
                    if let Some(price) =
                        bargain_case(Some(offer), Some(49_000), counters, answers).price()
                    {
                        assert!(price > 48_000, "offer {offer} → {price}");
                    }
                }
            }
        }
    }

    #[test]
    fn routing() {
        let available = || Situation {
            item: Some(item(ItemStatus::Available)),
            ..Default::default()
        };
        let with = |status| Situation {
            item: Some(item(status)),
            ..Default::default()
        };
        let ask = |next: &str| Answers {
            next_action: next.into(),
            ..neutral()
        };
        for (case, answers, situation, expected) in [
            (
                "upset",
                Answers {
                    upset: 0.8,
                    ..neutral()
                },
                available(),
                HandToSeller,
            ),
            (
                "wants a human",
                Answers {
                    wants_human: 0.7,
                    ..neutral()
                },
                available(),
                HandToSeller,
            ),
            (
                "no item",
                ask("answer_question"),
                Situation::default(),
                AskWhichItem,
            ),
            (
                "nothing in stock, says what they want",
                Answers {
                    states_wants: 0.8,
                    ..neutral()
                },
                Situation::default(),
                SaveWaitlist,
            ),
            (
                "phones on sale, says what they want",
                Answers {
                    states_wants: 0.8,
                    ..neutral()
                },
                Situation {
                    on_sale: true,
                    ..Default::default()
                },
                AskWhichItem,
            ),
            (
                "sold",
                ask("answer_question"),
                with(ItemStatus::Sold),
                OfferWaitlist,
            ),
            (
                "sold, waitlist already offered",
                ask("answer_question"),
                Situation {
                    waitlist_offered: true,
                    ..with(ItemStatus::Sold)
                },
                Answer,
            ),
            (
                "held by this buyer",
                ask("reserve_and_alert"),
                Situation {
                    item: Some(ItemView {
                        reserved_by_buyer: true,
                        ..item(ItemStatus::Reserved)
                    }),
                    ..Default::default()
                },
                Reserve { price: 52_000 },
            ),
            (
                "reserved by someone else",
                ask("reserve_and_alert"),
                with(ItemStatus::Reserved),
                OfferBackupQueue,
            ),
            (
                "waitlist reply beats sold",
                Answers {
                    states_wants: 0.9,
                    ..neutral()
                },
                Situation {
                    awaiting_waitlist: true,
                    ..with(ItemStatus::Sold)
                },
                SaveWaitlist,
            ),
            (
                "unknown fact",
                Answers {
                    unknown_fact: 0.7,
                    ..ask("answer_question")
                },
                available(),
                AskSeller,
            ),
            (
                "ready",
                ask("reserve_and_alert"),
                available(),
                Reserve { price: 52_000 },
            ),
            (
                "ready after a deal",
                ask("reserve_and_alert"),
                Situation {
                    last_quote: Some(49_000),
                    ..available()
                },
                Reserve { price: 49_000 },
            ),
            (
                "off topic",
                Answers {
                    off_topic: 0.9,
                    ..ask("answer_question")
                },
                available(),
                SteerBack,
            ),
            (
                "off topic again",
                Answers {
                    off_topic: 0.9,
                    ..ask("answer_question")
                },
                Situation {
                    off_topic_streak: 1,
                    ..available()
                },
                SteerBack,
            ),
            (
                "off topic a third time in a row",
                Answers {
                    off_topic: 0.9,
                    ..ask("answer_question")
                },
                Situation {
                    off_topic_streak: 2,
                    ..available()
                },
                Ignore,
            ),
            (
                "off topic with no item",
                Answers {
                    off_topic: 0.9,
                    ..neutral()
                },
                Situation::default(),
                SteerBack,
            ),
            (
                "off topic and reads as upset",
                Answers {
                    off_topic: 0.83,
                    upset: 0.66,
                    ..ask("negotiate")
                },
                available(),
                SteerBack,
            ),
            (
                "off topic but asks for the owner",
                Answers {
                    off_topic: 0.9,
                    wants_human: 0.8,
                    ..neutral()
                },
                available(),
                HandToSeller,
            ),
            (
                "off topic but names a price",
                Answers {
                    off_topic: 0.7,
                    ..ask("negotiate")
                },
                Situation {
                    offer: Some(45_000),
                    ..available()
                },
                Counter { price: 50_000 },
            ),
            ("doubts", ask("send_proof"), available(), SendProof),
            ("question", ask("answer_question"), available(), Answer),
        ] {
            assert_eq!(decide(&answers, &situation), expected, "{case}");
        }
    }

    #[test]
    fn default_floor_uses_the_bargain_percentage() {
        assert_eq!(default_floor(52_000, 8.0), 47_840);
    }
}
