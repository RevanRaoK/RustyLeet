//! Civil calendar dates without external time crates.

use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CivilDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

fn is_leap(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

impl CivilDate {
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        if !(1..=12).contains(&month) {
            return None;
        }
        if day == 0 || day > days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// Epoch day number where 1970-01-01 is day 0.
    pub fn from_days(days: i64) -> Self {
        // Shift epoch to 0000-03-01 so leap days land at the end of each 400-year era.
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = z - era * 146_097; // 0..=146096
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365; // 0..=399
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // 0..=365
        let mp = (5 * doy + 2) / 153; // 0..=11, March = 0
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = (mp + if mp < 10 { 3 } else { -9 }) as u8;
        let mut year = yoe + era * 400;
        if month <= 2 {
            year += 1;
        }
        Self {
            year: year as i32,
            month,
            day,
        }
    }

    pub fn to_days(self) -> i64 {
        let y = self.year as i64 - if self.month <= 2 { 1 } else { 0 };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let m = self.month as i64;
        let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    pub fn parse_iso(s: &str) -> Option<Self> {
        let b = s.as_bytes();
        if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
            return None;
        }
        let digits = |range: std::ops::Range<usize>| -> Option<u32> {
            let mut value = 0u32;
            for &ch in &b[range] {
                if !ch.is_ascii_digit() {
                    return None;
                }
                value = value * 10 + u32::from(ch - b'0');
            }
            Some(value)
        };
        let year = digits(0..4)?;
        let month = digits(5..7)?;
        let day = digits(8..10)?;
        Self::new(year as i32, month as u8, day as u8)
    }

    pub fn to_iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    pub fn add_days(self, delta: i64) -> Self {
        Self::from_days(self.to_days() + delta)
    }

    pub fn next_day(self) -> Self {
        self.add_days(1)
    }

    /// 0 = Sunday, 1 = Monday, ..., 6 = Saturday.
    pub fn weekday_sun0(self) -> u8 {
        // 1970-01-01 was Thursday (4 in Sunday-first numbering).
        let days = self.to_days();
        (((days % 7 + 7) % 7 + 4) % 7) as u8
    }

    pub fn today_utc() -> Self {
        let secs = match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(d) => d.as_secs() as i64,
            Err(e) => -(e.duration().as_secs() as i64),
        };
        Self::from_days(secs.div_euclid(86_400))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap_year_feb_29() {
        assert!(CivilDate::new(2024, 2, 29).is_some());
        assert!(CivilDate::new(2023, 2, 29).is_none());
        assert!(CivilDate::new(2000, 2, 29).is_some());
        assert!(CivilDate::new(1900, 2, 29).is_none());
        assert!(CivilDate::new(2026, 4, 31).is_none());
        assert!(CivilDate::new(2026, 13, 1).is_none());
        assert!(CivilDate::new(2026, 0, 1).is_none());
        assert!(CivilDate::new(2026, 1, 0).is_none());
    }

    #[test]
    fn epoch_roundtrip_and_weekday() {
        let epoch = CivilDate::from_days(0);
        assert_eq!(
            epoch,
            CivilDate {
                year: 1970,
                month: 1,
                day: 1
            }
        );
        assert_eq!(epoch.to_days(), 0);
        assert_eq!(epoch.weekday_sun0(), 4); // Thursday

        let date = CivilDate::new(2026, 12, 30).unwrap();
        let days = date.to_days();
        assert_eq!(CivilDate::from_days(days), date);
        assert_eq!(date.weekday_sun0(), 3); // Wednesday
        assert_eq!(date.next_day(), CivilDate::new(2026, 12, 31).unwrap());
        assert_eq!(
            CivilDate::new(2026, 12, 31).unwrap().next_day(),
            CivilDate::new(2027, 1, 1).unwrap()
        );
        assert_eq!(
            CivilDate::new(1970, 1, 1).unwrap().add_days(-1),
            CivilDate::new(1969, 12, 31).unwrap()
        );
        // Leap day boundary
        assert_eq!(
            CivilDate::new(2024, 2, 28).unwrap().next_day(),
            CivilDate::new(2024, 2, 29).unwrap()
        );
        assert_eq!(
            CivilDate::new(2024, 2, 29).unwrap().next_day(),
            CivilDate::new(2024, 3, 1).unwrap()
        );
    }

    #[test]
    fn parse_iso_is_strict_and_to_iso_roundtrips() {
        let d = CivilDate::parse_iso("2026-12-30").unwrap();
        assert_eq!(d, CivilDate::new(2026, 12, 30).unwrap());
        assert_eq!(d.to_iso(), "2026-12-30");
        assert!(CivilDate::parse_iso("2026-2-3").is_none());
        assert!(CivilDate::parse_iso("2026-02-30").is_none());
        assert!(CivilDate::parse_iso("2026-12-30 ").is_none());
        assert!(CivilDate::parse_iso("2026/12/30").is_none());
    }

    #[test]
    fn today_utc_is_sane() {
        let today = CivilDate::today_utc();
        assert!(today.year >= 2024);
        assert!(CivilDate::new(today.year, today.month, today.day).is_some());
        assert_eq!(CivilDate::from_days(today.to_days()), today);
    }
}
