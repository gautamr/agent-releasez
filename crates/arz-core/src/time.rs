//! Times from git, written in UTC as RFC 3339 (SPEC §4.2). The core never reads a clock.

/// The earliest and latest second RFC 3339 can write with a four-digit year.
const FIRST_SECOND: i64 = -62_167_219_200; // 0000-01-01T00:00:00Z
const LAST_SECOND: i64 = 253_402_300_799; // 9999-12-31T23:59:59Z

/// Writes seconds since the Unix epoch as `YYYY-MM-DDTHH:MM:SSZ`, or `None` outside years
/// 0000 to 9999.
///
/// ```
/// use arz_core::rfc3339_utc;
///
/// assert_eq!(rfc3339_utc(0).as_deref(), Some("1970-01-01T00:00:00Z"));
/// assert_eq!(rfc3339_utc(1_767_225_600).as_deref(), Some("2026-01-01T00:00:00Z"));
/// ```
#[must_use]
pub fn rfc3339_utc(seconds: i64) -> Option<String> {
    (FIRST_SECOND..=LAST_SECOND).contains(&seconds).then(|| {
        let days = seconds.div_euclid(86_400);
        let second_of_day = seconds.rem_euclid(86_400);
        let (year, month, day) = civil_from_days(days);
        format!(
            "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
            second_of_day / 3_600,
            second_of_day % 3_600 / 60,
            second_of_day % 60
        )
    })
}

/// Howard Hinnant's `civil_from_days`: the proleptic Gregorian date of a day count from
/// 1970-01-01.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{FIRST_SECOND, LAST_SECOND, rfc3339_utc};

    #[test]
    fn known_dates() {
        let cases = [
            (-1, "1969-12-31T23:59:59Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (951_868_799, "2000-02-29T23:59:59Z"),
            (4_107_542_400, "2100-03-01T00:00:00Z"),
            (FIRST_SECOND, "0000-01-01T00:00:00Z"),
            (LAST_SECOND, "9999-12-31T23:59:59Z"),
        ];
        for (seconds, expected) in cases {
            assert_eq!(rfc3339_utc(seconds).as_deref(), Some(expected), "{seconds}");
        }
    }

    #[test]
    fn years_rfc_3339_cannot_write_are_refused() {
        assert_eq!(rfc3339_utc(FIRST_SECOND - 1), None);
        assert_eq!(rfc3339_utc(LAST_SECOND + 1), None);
        assert_eq!(rfc3339_utc(i64::MAX), None);
    }

    proptest! {
        // The written form sorts as the seconds do, which the canonical commit order relies on.
        #[test]
        fn text_order_follows_time_order(a in FIRST_SECOND..=LAST_SECOND, b in FIRST_SECOND..=LAST_SECOND) {
            let (text_a, text_b) = (rfc3339_utc(a).unwrap(), rfc3339_utc(b).unwrap());
            prop_assert_eq!(a.cmp(&b), text_a.cmp(&text_b));
        }
    }
}
