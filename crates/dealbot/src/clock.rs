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

fn minutes(hhmm: &str) -> Option<i64> {
    let (h, m) = hhmm.split_once(':')?;
    Some(h.parse::<i64>().ok()? * 60 + m.parse::<i64>().ok()?)
}

#[cfg(test)]
mod tests {
    use super::quiet_wait;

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
}
