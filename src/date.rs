//! Calendar dates without a time of day, and uniform draws between two dates.

use std::fmt;
use std::str::FromStr;

use crate::Rng;

/// A calendar date in the proleptic Gregorian calendar, years 1 through 9999.
///
/// Build one with [`Date::new`] or [`Date::parse`] to have it checked. The fields are
/// public so constant dates can be written directly; a date built that way is not checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: u32,
    pub month: u32,
    pub day: u32,
}

/// Text that is not a valid `YYYY-MM-DD` date, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadDate {
    /// The rejected text, or the date written as `YYYY-MM-DD` when it came from parts.
    pub text: String,
    /// Why it was rejected, such as `"day is out of range for the month"`.
    pub reason: &'static str,
}

impl fmt::Display for BadDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid date '{}': {}", self.text, self.reason)
    }
}

impl std::error::Error for BadDate {}

/// Whether `year` is a Gregorian leap year.
pub fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// The number of days in `month` (1 to 12) of `year`.
pub fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    /// A date from its parts, failing when the parts do not name a real day.
    pub fn new(year: u32, month: u32, day: u32) -> Result<Date, BadDate> {
        let reason = if !(1..=9999).contains(&year) {
            "year must be 1 to 9999"
        } else if !(1..=12).contains(&month) {
            "month must be 01 to 12"
        } else if day < 1 || day > days_in_month(year, month) {
            "day is out of range for the month"
        } else {
            return Ok(Date { year, month, day });
        };
        Err(BadDate {
            text: Date { year, month, day }.to_string(),
            reason,
        })
    }

    /// Parses `YYYY-MM-DD` (exactly four, two and two ASCII digits).
    pub fn parse(s: &str) -> Result<Date, BadDate> {
        let b = s.as_bytes();
        let fields = if b.len() == 10 && b[4] == b'-' && b[7] == b'-' {
            digits(&b[0..4])
                .zip(digits(&b[5..7]))
                .zip(digits(&b[8..10]))
        } else {
            None
        };
        let Some(((year, month), day)) = fields else {
            return Err(BadDate {
                text: s.to_string(),
                reason: "expected YYYY-MM-DD",
            });
        };
        Date::new(year, month, day)
    }

    /// Days since 1970-01-01 (negative before it), by Howard Hinnant's `days_from_civil`.
    pub fn to_days(self) -> i64 {
        let m = i64::from(self.month);
        let y = i64::from(self.year) - i64::from(m <= 2);
        // y >= 0 for years 1 to 9999, so the era division needs no negative adjustment.
        let era = y / 400;
        let yoe = y - era * 400;
        let mp = if m > 2 { m - 3 } else { m + 9 };
        let doy = (153 * mp + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// The date `days` after 1970-01-01, by Howard Hinnant's `civil_from_days`. The caller
    /// keeps `days` within years 1 to 9999.
    pub fn from_days(days: i64) -> Date {
        let z = days + 719_468;
        let era = z / 146_097;
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + i64::from(month <= 2);
        // Within years 1 to 9999 every part is small and positive.
        Date {
            year: year as u32,
            month: month as u32,
            day: day as u32,
        }
    }
}

/// The date as `YYYY-MM-DD`.
impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl FromStr for Date {
    type Err = BadDate;

    fn from_str(s: &str) -> Result<Date, BadDate> {
        Date::parse(s)
    }
}

/// A date chosen uniformly from `from` through `to`, inclusive.
///
/// # Panics
///
/// Panics when `from` is after `to`.
pub fn date_between(r: &mut Rng, from: Date, to: Date) -> Date {
    let (lo, hi) = (from.to_days(), to.to_days());
    assert!(lo <= hi, "date_between needs from <= to");
    let span = (hi - lo) as u64;
    Date::from_days(lo + r.below(span + 1) as i64)
}

/// The value of a run of ASCII digits, or `None` if any byte is not a digit.
fn digits(b: &[u8]) -> Option<u32> {
    b.iter().try_fold(0, |n, &c| {
        c.is_ascii_digit().then(|| n * 10 + u32::from(c - b'0'))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Date {
        Date::parse(s).unwrap()
    }

    #[test]
    fn dates_convert_to_and_from_day_numbers() {
        // Expected day numbers computed independently with Python's datetime.
        assert_eq!(d("1970-01-01").to_days(), 0);
        assert_eq!(d("1969-12-31").to_days(), -1);
        assert_eq!(d("0001-01-01").to_days(), -719_162);
        assert_eq!(d("2000-02-29").to_days(), 11_016);
        assert_eq!(d("2026-12-31").to_days(), 20_818);
        assert_eq!(d("9999-12-31").to_days(), 2_932_896);
        assert_eq!(Date::from_days(11_016).to_string(), "2000-02-29");
        assert_eq!(Date::from_days(-719_162).to_string(), "0001-01-01");
        assert_eq!(Date::from_days(2_932_896).to_string(), "9999-12-31");
        assert_eq!(Date::from_days(-1).to_string(), "1969-12-31");
    }

    #[test]
    fn every_day_from_1899_to_2101_round_trips() {
        let start = d("1899-12-01").to_days();
        let end = d("2101-01-31").to_days();
        let mut prev = Date::from_days(start);
        for n in (start + 1)..=end {
            let day = Date::from_days(n);
            assert_eq!(day.to_days(), n);
            assert_eq!(day.to_string().len(), 10);
            // Each day follows the previous one.
            let next_day = prev.day + 1 == day.day && prev.month == day.month;
            let next_month = day.day == 1 && prev.day == days_in_month(prev.year, prev.month);
            assert!(next_day || next_month, "{prev} then {day}");
            prev = day;
        }
    }

    #[test]
    fn leap_years_follow_the_gregorian_rule() {
        assert!(is_leap_year(2000));
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(1900));
        assert!(!is_leap_year(2026));
        assert!(Date::parse("2024-02-29").is_ok());
        assert!(Date::parse("2023-02-29").is_err());
        assert!(Date::parse("1900-02-29").is_err());
    }

    #[test]
    fn bad_date_text_is_refused_with_a_reason() {
        let bad = [
            "",
            "2020-1-01",
            "2020/01/01",
            "2020-13-01",
            "2020-00-10",
            "2020-04-31",
            "0000-01-01",
            "20a0-01-01",
            "2020-01-01x",
            " 2020-01-0",
            "２０２０-01-01",
        ];
        for s in bad {
            assert!(Date::parse(s).is_err(), "{s:?}");
        }
        let err = |s: &str| Date::parse(s).unwrap_err();
        assert_eq!(err("12/31/2026").reason, "expected YYYY-MM-DD");
        assert_eq!(err("12/31/2026").text, "12/31/2026");
        assert_eq!(err("0000-01-01").reason, "year must be 1 to 9999");
        assert_eq!(err("2020-13-01").reason, "month must be 01 to 12");
        assert_eq!(
            err("2020-02-30").reason,
            "day is out of range for the month"
        );
        assert_eq!(err("2020-02-30").text, "2020-02-30");
        assert_eq!(Date::new(7, 2, 29).unwrap_err().text, "0007-02-29");
        assert_eq!("2024-02-29".parse::<Date>(), Ok(d("2024-02-29")));
    }

    #[test]
    fn date_between_stays_in_range_and_reaches_both_ends() {
        let from = d("2024-02-27");
        let to = d("2024-03-02");
        let mut r = Rng::from_u64(3);
        let (mut saw_from, mut saw_to) = (false, false);
        for _ in 0..500 {
            let day = date_between(&mut r, from, to);
            assert!(day >= from && day <= to);
            saw_from |= day == from;
            saw_to |= day == to;
        }
        assert!(saw_from && saw_to);
        assert_eq!(date_between(&mut r, from, from), from);
    }

    #[test]
    #[should_panic]
    fn date_between_reversed_panics() {
        date_between(&mut Rng::from_u64(0), d("2020-01-02"), d("2020-01-01"));
    }
}
