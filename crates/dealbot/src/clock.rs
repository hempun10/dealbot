//! Quiet hours: no message a buyer didn't ask for between `shop.quiet_start` and `quiet_end`.

/// ponytail: fixed offsets for the shop's time zone (no DST in Nepal or India); add a tz crate for other shops.
pub fn utc_offset_minutes(timezone: &str) -> i64 {
    match timezone {
        "Asia/Kathmandu" => 345,
        "Asia/Kolkata" | "Asia/Calcutta" => 330,
        _ => 0,
    }
}

/// Seconds until quiet hours end, or None when it is not quiet now. Times are "HH:MM" local.
pub fn quiet_wait(now: i64, timezone: &str, start: &str, end: &str) -> Option<i64> {
    let (start, end) = (minutes(start)?, minutes(end)?);
    let local = (now + utc_offset_minutes(timezone) * 60).rem_euclid(86_400) / 60;
    let quiet = if start <= end {
        (start..end).contains(&local)
    } else {
        local >= start || local < end
    };
    quiet.then(|| (end - local).rem_euclid(1_440) * 60)
}

/// When to nudge a buyer who went quiet, from Jev's follow-up choice; never inside quiet hours.
/// None for "never" or an unknown choice.
pub fn follow_up_due(
    now: i64,
    choice: &str,
    timezone: &str,
    quiet_start: &str,
    quiet_end: &str,
) -> Option<i64> {
    let offset = utc_offset_minutes(timezone) * 60;
    let due = match choice {
        "in_2h" => now + 2 * 3600,
        "tonight" => {
            // 19:00 local today, or in 2 hours if that has passed.
            let local_midnight = now + offset - (now + offset).rem_euclid(86_400) - offset;
            (local_midnight + 19 * 3600).max(now + 2 * 3600)
        }
        "tomorrow" => now + 24 * 3600,
        _ => return None,
    };
    Some(due + quiet_wait(due, timezone, quiet_start, quiet_end).unwrap_or(0))
}

fn minutes(hhmm: &str) -> Option<i64> {
    let (h, m) = hhmm.split_once(':')?;
    Some(h.parse::<i64>().ok()? * 60 + m.parse::<i64>().ok()?)
}

#[cfg(test)]
mod tests {
    use super::{follow_up_due, quiet_wait};

    /// Unix time for a Kathmandu wall-clock time on 2026-11-28 (UTC+5:45).
    fn ktm(h: i64, m: i64) -> i64 {
        1_795_824_000 + (h * 60 + m - 345) * 60
    }

    #[test]
    fn quiet_hours_over_midnight() {
        let q = |h, m| quiet_wait(ktm(h, m), "Asia/Kathmandu", "22:00", "08:00");
        assert_eq!(q(12, 0), None);
        assert_eq!(q(21, 59), None);
        assert_eq!(q(22, 0), Some(10 * 3600));
        assert_eq!(q(7, 30), Some(30 * 60));
        assert_eq!(q(8, 0), None);
    }

    #[test]
    fn follow_ups_skip_quiet_hours() {
        let due =
            |h, m, choice| follow_up_due(ktm(h, m), choice, "Asia/Kathmandu", "22:00", "08:00");
        assert_eq!(due(12, 0, "in_2h"), Some(ktm(14, 0)));
        assert_eq!(due(12, 0, "tonight"), Some(ktm(19, 0)));
        assert_eq!(due(18, 0, "tonight"), Some(ktm(20, 0)));
        // 21:00 + 2 h lands at 23:00, inside quiet hours: moved to 08:00 next day.
        assert_eq!(due(21, 0, "in_2h"), Some(ktm(8, 0) + 86_400));
        assert_eq!(due(12, 0, "tomorrow"), Some(ktm(12, 0) + 86_400));
        assert_eq!(due(12, 0, "never"), None);
    }
}
