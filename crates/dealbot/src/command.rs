//! What the seller's message to the bot means: a command, or a new listing.

use crate::money;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Publish the current draft.
    Post,
    /// Delete the current draft.
    Discard,
    List,
    /// Run scheduled work now (holds, follow-ups).
    Tick,
    Sold(String),
    Release(String),
    Price(String, i64),
    /// Anything with a price in it: a phone to list.
    Listing,
    Help,
}

/// Commands work in either order ("sold P042", "P042 sold") and with or without "#".
pub fn parse(text: &str) -> Command {
    let lower = text.trim().to_lowercase();
    let words: Vec<&str> = lower.split_whitespace().collect();
    let code = words.iter().find_map(|word| item_code(word));
    match (words.as_slice(), code) {
        (["post" | "publish"], _) => Command::Post,
        (["discard" | "cancel"], _) => Command::Discard,
        (["list" | "stock" | "/list"], _) => Command::List,
        (["tick" | "/tick"], _) => Command::Tick,
        ([_, _], Some(code)) if words.contains(&"sold") => Command::Sold(code),
        ([_, _], Some(code)) if words.contains(&"release") => Command::Release(code),
        (["price", _, rest @ ..], Some(code)) if item_code(words[1]).is_some() => {
            match money::parse_offer_amount(&rest.join(" ")) {
                Some(amount) => Command::Price(code, amount),
                None => Command::Help,
            }
        }
        _ if !money::amounts(text).is_empty() => Command::Listing,
        _ => Command::Help,
    }
}

/// "#P042", "p42" or "P042" → "P042".
pub fn item_code(word: &str) -> Option<String> {
    let digits = word.trim_start_matches('#').strip_prefix(['p', 'P'])?;
    let number: u32 = (1..=6)
        .contains(&digits.len())
        .then(|| digits.parse().ok())??;
    Some(format!("P{number:03}"))
}

/// The prices the writer extracted must be amounts the seller actually wrote, and the caption
/// buyers see must not contain the lowest price.
pub fn check_listing(
    seller_text: &str,
    price: i64,
    floor: Option<i64>,
    caption: &str,
) -> Result<(), String> {
    let written = money::amounts(seller_text);
    if !written.contains(&price) {
        return Err(format!(
            "I read the price as {price}, which isn't in your message"
        ));
    }
    if let Some(floor) = floor {
        if !written.contains(&floor) || floor > price {
            return Err(format!(
                "I read the lowest price as {floor}, which doesn't fit your message"
            ));
        }
        if money::amounts(caption).contains(&floor) {
            return Err("the caption mentioned your lowest price".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Command::*, *};

    #[test]
    fn commands() {
        let p42 = || "P042".to_string();
        for (text, expected) in [
            ("post", Post),
            (" Post ", Post),
            ("discard", Discard),
            ("list", List),
            ("tick", Tick),
            ("sold P042", Sold(p42())),
            ("#p42 sold", Sold(p42())),
            ("release #P042", Release(p42())),
            ("price P042 50k", Price(p42(), 50_000)),
            ("price #p42 49,500", Price(p42(), 49_500)),
            ("price P042", Help),
            ("iPhone 13 128GB 89% battery, 52k, lowest 48k", Listing),
            ("hi", Help),
            ("sold", Help),
        ] {
            assert_eq!(parse(text), expected, "{text}");
        }
    }

    #[test]
    fn item_codes() {
        assert_eq!(item_code("#P001").as_deref(), Some("P001"));
        assert_eq!(item_code("p1234").as_deref(), Some("P1234"));
        assert_eq!(item_code("phone"), None);
        assert_eq!(item_code("p"), None);
    }

    #[test]
    fn listing_prices_must_come_from_the_seller() {
        let text = "iPhone 13, 52k, lowest 48k";
        assert!(check_listing(text, 52_000, Some(48_000), "iPhone 13 for 52k").is_ok());
        assert!(check_listing(text, 52_000, None, "").is_ok());
        assert!(check_listing(text, 50_000, None, "").is_err());
        assert!(check_listing(text, 48_000, Some(52_000), "").is_err());
        assert!(check_listing(text, 52_000, Some(48_000), "52k, can go 48k").is_err());
    }
}
