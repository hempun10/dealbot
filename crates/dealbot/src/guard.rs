//! Last check on every reply before it reaches a buyer.

use crate::{command::item_code, money};

/// Removes emoji (with the joiners, skin tones and variation selectors that build them) and tidies the gap each
/// leaves. The shop's messages to buyers carry none.
pub fn strip_emoji(text: &str) -> String {
    let emoji = |c: char| {
        matches!(c, '\u{1F000}'..='\u{1FAFF}' | '\u{2600}'..='\u{27BF}' | '\u{2B00}'..='\u{2BFF}'
            | '\u{FE00}'..='\u{FE0F}' | '\u{200D}' | '\u{E0020}'..='\u{E007F}')
    };
    text.lines()
        .map(|line| {
            let kept: String = line.chars().filter(|&c| !emoji(c)).collect();
            let mut line = kept.split_whitespace().collect::<Vec<_>>().join(" ");
            for gap in [" .", " ,", " !", " ?"] {
                line = line.replace(gap, &gap[1..]);
            }
            line
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The text has Nepali (Devanagari) letters.
pub fn devanagari(text: &str) -> bool {
    text.chars().any(|c| ('\u{0900}'..='\u{097F}').contains(&c))
}

/// Longest reply the shop sends (about three short sentences); longer means the writer went off script.
pub const MAX_REPLY_CHARS: usize = 400;

/// `allowed`: prices the reply may state (asking price, the price of the action, the last quote).
/// Amounts the buyer wrote may be repeated, but the floor only if the buyer said it first.
/// `required`: the price the action quotes; the reply must state it (so a counter-offer can't turn
/// into accepting the buyer's number). `codes`: item codes the reply may mention.
pub fn check_reply(
    reply: &str,
    floor: Option<i64>,
    allowed: &[i64],
    required: Option<i64>,
    buyer_text: &str,
    codes: &[String],
) -> Result<(), String> {
    if reply.trim().is_empty() {
        return Err("it is empty".into());
    }
    if reply.chars().count() > MAX_REPLY_CHARS {
        return Err(format!(
            "it is too long: at most 3 short sentences, under {MAX_REPLY_CHARS} characters"
        ));
    }
    if devanagari(reply) && !devanagari(buyer_text) {
        return Err("it uses Devanagari letters but the buyer writes in Latin letters".into());
    }
    let buyer = money::amounts(buyer_text);
    let stated = money::amounts(reply);
    if let Some(price) = required.filter(|price| !stated.contains(price)) {
        return Err(format!("it must state the price {price}"));
    }
    for amount in stated {
        if Some(amount) == floor && !buyer.contains(&amount) {
            return Err("it mentions the lowest price".into());
        }
        if !allowed.contains(&amount) && !buyer.contains(&amount) {
            return Err(format!(
                "it mentions {amount}, which is not a price it may state"
            ));
        }
    }
    for word in reply.split(|c: char| !(c.is_alphanumeric() || c == '#')) {
        let looks_like_code = word.starts_with('#') || word.starts_with('P');
        if let Some(code) = item_code(word).filter(|_| looks_like_code)
            && !codes.contains(&code)
        {
            return Err(format!("it mentions another item, #{code}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{check_reply, strip_emoji};

    #[test]
    fn replies() {
        let floor = Some(48_000);
        let allowed = [52_000, 50_500];
        for (reply, buyer, ok) in [
            (
                "52k ho dai, 89% battery, aaja 5pm aauna milcha",
                "kati ho?",
                true,
            ),
            ("iPhone 13 128GB, 3 hours ma ready", "", true),
            ("50.5k samma milaidinchu", "45 ma dinus", true),
            ("48k samma milcha", "kati last?", false),
            ("48,000 is too low", "48k final", true),
            ("50k ma lanus", "45k", false),
            ("#P001 ho yo", "", true),
            ("#P002 pani cha", "", false),
            ("P002 herna", "", false),
            ("तपाईँको budget kati ho?", "45 ma dinus", false),
            ("तपाईँको budget?", "तपाईँ", true),
        ] {
            assert_eq!(
                check_reply(reply, floor, &allowed, None, buyer, &["P001".into()]).is_ok(),
                ok,
                "{reply}"
            );
        }
    }

    #[test]
    fn a_quoted_price_must_be_stated() {
        let check = |reply| {
            check_reply(
                reply,
                Some(48_000),
                &[52_000, 49_000],
                Some(49_000),
                "48k final",
                &[],
            )
        };
        assert!(check("49k ma milcha dai").is_ok());
        assert!(check("Dai, 48k ma milcha 👍").is_err());
    }

    #[test]
    fn emoji_are_removed() {
        for (text, expected) in [
            ("Hajur available cha 👍", "Hajur available cha"),
            ("Sorry dai 🙏. Last 49k ho", "Sorry dai. Last 49k ho"),
            (
                "Thik cha 👍🏽 Kati baje aaunu huncha?",
                "Thik cha Kati baje aaunu huncha?",
            ),
            ("❤️ dhanyabad", "dhanyabad"),
            ("iPhone 13 🙂\n89% battery ✅", "iPhone 13\n89% battery"),
            (
                "49.5k ma final, 5 baje New Road · cash",
                "49.5k ma final, 5 baje New Road · cash",
            ),
        ] {
            assert_eq!(strip_emoji(text), expected, "{text}");
        }
    }

    #[test]
    fn long_replies_are_blocked() {
        let check = |reply: &str| check_reply(reply, None, &[], None, "", &[]);
        assert!(check(&"ramro phone ho ".repeat(26)).is_ok());
        assert!(check(&"ramro phone ho ".repeat(27)).is_err());
    }
}
