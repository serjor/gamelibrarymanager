//! The small pieces of text that more than one screen writes: a date, a count
//! and the hours played.

use time::OffsetDateTime;

/// Seconds from the epoch to text, as `2026-08-15 14:30`, in UTC.
///
/// The form is fixed and the system does not decide it: the same moment must
/// read the same on two machines, as the money and the sort do. A moment that
/// the calendar cannot hold gives a dash.
pub fn date_time(seconds: i64) -> String {
    match OffsetDateTime::from_unix_timestamp(seconds) {
        Ok(moment) => format!(
            "{:04}-{:02}-{:02} {:02}:{:02}",
            moment.year(),
            u8::from(moment.month()),
            moment.day(),
            moment.hour(),
            moment.minute(),
        ),
        Err(_) => "—".to_owned(),
    }
}

/// Seconds from the epoch to a date with no time, as `2026-08-15`, in UTC.
pub fn date(seconds: i64) -> String {
    match OffsetDateTime::from_unix_timestamp(seconds) {
        Ok(moment) => format!(
            "{:04}-{:02}-{:02}",
            moment.year(),
            u8::from(moment.month()),
            moment.day(),
        ),
        Err(_) => "—".to_owned(),
    }
}

/// A count as the active language writes it: `1,412` in English, `1412` and
/// `10.000` in Spanish of Spain. The catalogue gives the separator and the
/// fewest digits that make a group: see `crate::i18n::NumberStyle`.
pub fn grouped(count: i64) -> String {
    let catalogue = crate::i18n::active();
    let style = catalogue.number_style();
    let digits = count.unsigned_abs().to_string();
    let mut text = String::with_capacity(digits.len() + digits.len() / 3 + 1);
    if count < 0 {
        text.push('-');
    }
    if digits.len() < 3 + style.minimum_grouping.max(1) {
        text.push_str(&digits);
        return text;
    }
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            text.push_str(&style.group);
        }
        text.push(digit);
    }
    text
}

/// The time played, for the line below the title of a game record.
///
/// Zero minutes is "not played" and not "0 min": no store says that the user
/// opened the game. Under one hour the minutes stay, and from one hour the
/// text gives the nearest whole hour.
pub fn hours(minutes: i64) -> String {
    if minutes <= 0 {
        t!("common-not-played")
    } else if minutes < 60 {
        t!("common-duration-minutes", minutes = minutes)
    } else {
        t!("common-duration-hours", hours = (minutes + 30) / 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_moment_in_one_fixed_form() {
        assert_eq!(date_time(0), "1970-01-01 00:00");
        assert_eq!(date_time(1_786_804_200), "2026-08-15 14:30");
        assert_eq!(date(1_786_804_200), "2026-08-15");
    }

    #[test]
    fn a_moment_out_of_the_calendar_gives_a_dash() {
        assert_eq!(date_time(i64::MAX), "—");
        assert_eq!(date(i64::MAX), "—");
    }

    #[test]
    fn groups_the_digits_of_a_count() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1412), "1,412");
        assert_eq!(grouped(1_000_000), "1,000,000");
        assert_eq!(grouped(-1412), "-1,412");
    }

    #[test]
    fn writes_the_time_played() {
        assert_eq!(hours(0), "not played");
        assert_eq!(hours(45), "45 min");
        assert_eq!(hours(60), "1 h");
        assert_eq!(hours(89), "1 h");
        assert_eq!(hours(90), "2 h");
        assert_eq!(hours(3000), "50 h");
    }
}
