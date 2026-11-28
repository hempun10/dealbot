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
}
