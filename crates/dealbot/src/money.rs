//! Money amounts in buyer and agent messages: "48k", "48,000", "48000", "48 hajar", "1.2 lakh".
//! Used before the policy runs (offers) and by the reply guard (never leak the floor price).

/// Every amount in the text, in order. Small numbers without a money word ("iPhone 13", "5pm",
/// "89%", "128GB") are not amounts.
pub fn amounts(text: &str) -> Vec<i64> {
    let chars: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let starts_number =
            chars[i].is_ascii_digit() && (i == 0 || !chars[i - 1].is_alphanumeric());
        if !starts_number {
            i += 1;
            continue;
        }
        let mut digits = String::new();
        let mut fraction = String::new();
        let mut in_fraction = false;
        while i < chars.len() {
            let c = chars[i];
            let next_is_digit = chars.get(i + 1).is_some_and(|n| n.is_ascii_digit());
            if c.is_ascii_digit() {
                if in_fraction {
                    fraction.push(c)
                } else {
                    digits.push(c)
                }
            } else if c == ',' && !in_fraction && next_is_digit {
            } else if c == '.' && !in_fraction && next_is_digit {
                in_fraction = true;
            } else {
                break;
            }
            i += 1;
        }
        // The word right after the number, with at most one space: "48k", "48 k", "48 hajar".
        let mut j = i;
        if chars.get(j) == Some(&' ') {
            j += 1;
        }
        let word: String = chars[j..]
            .iter()
            .take_while(|c| c.is_alphabetic() || **c == '%')
            .collect::<String>()
            .to_lowercase();
        let multiplier = match word.as_str() {
            "k" => Some(1_000.0),
            "hajar" | "hazar" | "thousand" => Some(1_000.0),
            "lakh" | "lakhs" | "lac" => Some(100_000.0),
            _ => None,
        };
        let value: f64 = format!(
            "{digits}.{}",
            if fraction.is_empty() { "0" } else { &fraction }
        )
        .parse()
        .unwrap_or(0.0);
        match multiplier {
            Some(m) => {
                found.push((value * m).round() as i64);
                i = j + word.chars().count();
            }
            None if fraction.is_empty() && digits.len() >= 4 && !is_unit(&word) => {
                found.push(value as i64);
            }
            None => {}
        }
    }
    found
}

/// The buyer's offer: the last amount they wrote ("52k is a lot, 48k?" offers 48k).
pub fn parse_offer_amount(text: &str) -> Option<i64> {
    amounts(text).last().copied()
}

fn is_unit(word: &str) -> bool {
    matches!(
        word,
        "%" | "mah" | "gb" | "tb" | "mb" | "pm" | "am" | "hz" | "mp" | "w"
    )
}

/// The buyer's offer for an item priced `price`. Besides full amounts, a bare "45" or "49.5" counts
/// as thousands when that lands near the price (buyers drop the "k"), unless the number is in the
/// model name ("iPhone 13") or has a unit after it ("5 baje", "128 GB").
pub fn offer_for(text: &str, price: i64, model: &str) -> Option<i64> {
    if let Some(amount) = parse_offer_amount(text) {
        return Some(amount);
    }
    const UNITS: &[&str] = &[
        "gb", "tb", "mb", "mah", "mp", "hz", "w", "baje", "pm", "am", "hour", "hours", "ghanta",
        "din", "days", "month", "months", "mahina", "year", "years", "barsa", "ota", "wata",
    ];
    let model = model.to_lowercase();
    let in_model: Vec<&str> = model
        .split(|c: char| !c.is_ascii_digit())
        .filter(|n| !n.is_empty())
        .collect();
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower
        .split_whitespace()
        .map(|word| {
            word.trim_matches(|c: char| "?!,;:".contains(c))
                .trim_end_matches('.')
        })
        .collect();
    let range = (price as f64 * 0.3)..=(price as f64 * 1.2);
    words
        .iter()
        .enumerate()
        .filter(|(i, word)| {
            let next = words.get(i + 1).copied().unwrap_or_default();
            word.len() <= 5
                && word.starts_with(|c: char| c.is_ascii_digit())
                && word.chars().all(|c| c.is_ascii_digit() || c == '.')
                && !in_model.contains(word)
                && !UNITS.contains(&next)
        })
        .filter_map(|(_, word)| word.parse::<f64>().ok())
        .map(|thousands| (thousands * 1000.0).round())
        .filter(|amount| range.contains(amount))
        .map(|amount| amount as i64)
        .next_back()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_formats() {
        assert_eq!(parse_offer_amount("48k"), Some(48_000));
        assert_eq!(parse_offer_amount("48 K final?"), Some(48_000));
        assert_eq!(parse_offer_amount("48,000 dinchu"), Some(48_000));
        assert_eq!(parse_offer_amount("Rs 48000"), Some(48_000));
        assert_eq!(parse_offer_amount("48 hajar ma dinus"), Some(48_000));
        assert_eq!(parse_offer_amount("1.2 lakh"), Some(120_000));
        assert_eq!(parse_offer_amount("52.5k"), Some(52_500));
    }

    #[test]
    fn last_amount_is_the_offer() {
        assert_eq!(parse_offer_amount("52k is too much, 48k?"), Some(48_000));
    }

    #[test]
    fn not_money() {
        assert_eq!(parse_offer_amount("can I come at 5pm"), None);
        assert_eq!(parse_offer_amount("iPhone 13 128GB"), None);
        assert_eq!(parse_offer_amount("battery 89%"), None);
        assert_eq!(parse_offer_amount("5000mAh battery"), None);
        assert_eq!(parse_offer_amount("in 3 hours"), None);
        assert_eq!(parse_offer_amount("#P042"), None);
    }

    #[test]
    fn offers_without_the_k() {
        for (text, price, expected) in [
            ("45 ma dinus na", 52_000, Some(45_000)),
            ("49.5 ma milcha?", 52_000, Some(49_500)),
            ("dinus na 47", 52_000, Some(47_000)),
            ("48k final", 52_000, Some(48_000)),
            ("iphone 13 ko kati?", 52_000, None),
            ("5 baje aauchu", 52_000, None),
            ("89% battery cha?", 80_000, None),
            ("2 ota cha?", 52_000, None),
            ("128 gb ho?", 150_000, None),
        ] {
            assert_eq!(offer_for(text, price, "iPhone 13"), expected, "{text}");
        }
    }
}
