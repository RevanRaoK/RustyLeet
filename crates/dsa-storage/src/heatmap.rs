//! Month-wise activity heatmap aggregation.

use std::collections::BTreeMap;

use crate::date::CivilDate;

pub const MONTH_LABELS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeatmapDay {
    pub date: CivilDate,
    pub count: u32,
    pub intensity: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeatmapMonth {
    pub month: u8,
    pub label: &'static str,
    pub weeks: Vec<[Option<HeatmapDay>; 7]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeatmapMonthwise {
    pub year: i32,
    pub months: Vec<HeatmapMonth>,
    pub total_sessions: u32,
    pub active_days: u32,
    pub max_streak: u32,
    pub current_streak: u32,
}

pub fn intensity_for(count: u32) -> u8 {
    match count {
        0 => 0,
        1..=2 => 1,
        3..=5 => 2,
        6..=9 => 3,
        _ => 4,
    }
}

pub fn build_heatmap(
    year: i32,
    activity: &BTreeMap<CivilDate, u32>,
    today: CivilDate,
) -> HeatmapMonthwise {
    let count_on = |d: CivilDate| activity.get(&d).copied().unwrap_or(0);
    let mut months = Vec::with_capacity(12);

    for (idx, label) in MONTH_LABELS.iter().enumerate() {
        let month = (idx + 1) as u8;
        let mut days: Vec<CivilDate> = Vec::new();
        let mut day = 1u8;
        while let Some(date) = CivilDate::new(year, month, day) {
            days.push(date);
            day += 1;
        }
        let first_wd = days[0].weekday_sun0() as usize;
        let week_count = (first_wd + days.len()).div_ceil(7);
        let mut weeks = vec![[None; 7]; week_count];
        for (i, &date) in days.iter().enumerate() {
            let slot = first_wd + i;
            let count = count_on(date);
            weeks[slot / 7][slot % 7] = Some(HeatmapDay {
                date,
                count,
                intensity: intensity_for(count),
            });
        }
        months.push(HeatmapMonth {
            month,
            label,
            weeks,
        });
    }

    let mut total_sessions = 0u32;
    let mut active_days = 0u32;
    let mut max_streak = 0u32;
    let mut run = 0u32;
    let mut cursor = CivilDate::new(year, 1, 1).expect("year has Jan 1");
    while cursor.year == year {
        let count = count_on(cursor);
        if count > 0 {
            total_sessions += count;
            active_days += 1;
            run += 1;
            max_streak = max_streak.max(run);
        } else {
            run = 0;
        }
        cursor = cursor.next_day();
    }

    let mut current_streak = 0u32;
    if today.year == year {
        let mut cursor = today;
        while cursor.year == year && count_on(cursor) > 0 {
            current_streak += 1;
            cursor = cursor.add_days(-1);
        }
    }

    HeatmapMonthwise {
        year,
        months,
        total_sessions,
        active_days,
        max_streak,
        current_streak,
    }
}

pub fn day_label(day: &HeatmapDay) -> String {
    let month = MONTH_LABELS[(day.date.month as usize).saturating_sub(1)];
    let tail = match day.count {
        0 => "no sessions".to_string(),
        1 => "1 session".to_string(),
        n => format!("{n} sessions"),
    };
    format!("{month} {}, {}: {tail}", day.date.day, day.date.year)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(year: i32, month: u8, day: u8) -> CivilDate {
        CivilDate::new(year, month, day).unwrap()
    }

    fn day(hm: &HeatmapMonthwise, month: u8, day: u8) -> HeatmapDay {
        hm.months[(month - 1) as usize]
            .weeks
            .iter()
            .flatten()
            .flatten()
            .copied()
            .find(|hd| hd.date.day == day && hd.date.month == month)
            .unwrap()
    }

    #[test]
    fn intensity_thresholds() {
        assert_eq!(intensity_for(0), 0);
        assert_eq!(intensity_for(1), 1);
        assert_eq!(intensity_for(2), 1);
        assert_eq!(intensity_for(3), 2);
        assert_eq!(intensity_for(5), 2);
        assert_eq!(intensity_for(6), 3);
        assert_eq!(intensity_for(9), 3);
        assert_eq!(intensity_for(10), 4);
        assert_eq!(intensity_for(11), 4);
    }

    #[test]
    fn feb_2024_is_leap_with_five_weeks() {
        let hm = build_heatmap(2024, &BTreeMap::new(), d(2024, 12, 30));
        let feb = &hm.months[1];
        assert_eq!(feb.month, 2);
        assert_eq!(feb.label, "Feb");
        assert_eq!(feb.weeks.len(), 5);
        assert_eq!(d(2024, 2, 1).weekday_sun0(), 4);
        let days: Vec<HeatmapDay> = feb.weeks.iter().flatten().flatten().copied().collect();
        assert_eq!(days.len(), 29);
        assert_eq!(days.first().unwrap().date, d(2024, 2, 1));
        assert_eq!(days.last().unwrap().date, d(2024, 2, 29));
        assert!(feb.weeks[0][3].is_none());
        assert_eq!(feb.weeks[0][4].unwrap().date, d(2024, 2, 1));
    }

    #[test]
    fn dec_2026_layout_has_blanks_and_thirty_one_days() {
        let hm = build_heatmap(2026, &BTreeMap::new(), d(2026, 12, 30));
        let dec = &hm.months[11];
        assert_eq!(dec.month, 12);
        assert_eq!(dec.label, "Dec");
        assert_eq!(dec.weeks.len(), 5);
        assert!(dec.weeks[0][0].is_none());
        assert!(dec.weeks[0][1].is_none());
        assert_eq!(dec.weeks[0][2].unwrap().date, d(2026, 12, 1));
        assert_eq!(dec.weeks[4][4].unwrap().date, d(2026, 12, 31));
        assert!(dec.weeks[4][5].is_none());
        assert!(dec.weeks[4][6].is_none());
        let count = dec.weeks.iter().flatten().flatten().count();
        assert_eq!(count, 31);
    }

    #[test]
    fn months_never_include_other_month_days() {
        let hm = build_heatmap(2026, &BTreeMap::new(), d(2026, 12, 30));
        assert_eq!(hm.months.len(), 12);
        for (i, month) in hm.months.iter().enumerate() {
            assert_eq!(month.month as usize, i + 1);
            assert_eq!(month.label, MONTH_LABELS[i]);
            for hd in month.weeks.iter().flatten().flatten() {
                assert_eq!(hd.date.year, 2026);
                assert_eq!(hd.date.month, month.month);
            }
        }
        // Every day appears exactly once
        let all: Vec<HeatmapDay> = hm
            .months
            .iter()
            .flat_map(|m| m.weeks.iter().flatten().flatten().copied())
            .collect();
        assert_eq!(all.len(), 365);
    }

    #[test]
    fn streak_across_jan_feb_boundary() {
        let mut activity = BTreeMap::new();
        for date in [d(2026, 1, 30), d(2026, 1, 31), d(2026, 2, 1), d(2026, 2, 2)] {
            activity.insert(date, 1);
        }
        let hm = build_heatmap(2026, &activity, d(2026, 2, 2));
        assert_eq!(hm.max_streak, 4);
        assert_eq!(hm.current_streak, 4);
        assert_eq!(hm.active_days, 4);
        assert_eq!(hm.total_sessions, 4);
    }

    #[test]
    fn streak_ends_at_dec_31_and_does_not_spill_years() {
        let mut activity = BTreeMap::new();
        for date in [
            d(2025, 12, 31),
            d(2026, 12, 29),
            d(2026, 12, 30),
            d(2026, 12, 31),
        ] {
            activity.insert(date, 2);
        }
        let hm = build_heatmap(2026, &activity, d(2026, 12, 31));
        assert_eq!(hm.max_streak, 3);
        assert_eq!(hm.current_streak, 3);
        assert_eq!(hm.total_sessions, 6);
        assert_eq!(hm.active_days, 3);
    }

    #[test]
    fn current_streak_is_zero_outside_year_or_inactive() {
        let mut activity = BTreeMap::new();
        activity.insert(d(2026, 12, 31), 1);
        let outside = build_heatmap(2026, &activity, d(2027, 1, 1));
        assert_eq!(outside.current_streak, 0);
        let inactive = build_heatmap(2026, &activity, d(2026, 12, 30));
        assert_eq!(inactive.current_streak, 0);
    }

    #[test]
    fn streak_counts_consecutive_calendar_days_across_leap_day() {
        let mut activity = BTreeMap::new();
        for date in [d(2024, 2, 28), d(2024, 2, 29), d(2024, 3, 1)] {
            activity.insert(date, 1);
        }
        let hm = build_heatmap(2024, &activity, d(2024, 3, 1));
        assert_eq!(hm.max_streak, 3);
        assert_eq!(hm.current_streak, 3);
    }

    #[test]
    fn day_label_singular_plural_and_zero() {
        let zero = HeatmapDay {
            date: d(2026, 12, 30),
            count: 0,
            intensity: 0,
        };
        let one = HeatmapDay {
            date: d(2026, 12, 30),
            count: 1,
            intensity: 1,
        };
        let two = HeatmapDay {
            date: d(2026, 12, 30),
            count: 2,
            intensity: 1,
        };
        assert_eq!(day_label(&zero), "Dec 30, 2026: no sessions");
        assert_eq!(day_label(&one), "Dec 30, 2026: 1 session");
        assert_eq!(day_label(&two), "Dec 30, 2026: 2 sessions");
    }

    #[test]
    fn totals_ignore_adjacent_year_activity() {
        let mut activity = BTreeMap::new();
        activity.insert(d(2025, 12, 31), 7);
        activity.insert(d(2026, 1, 1), 3);
        activity.insert(d(2026, 6, 15), 2);
        activity.insert(d(2027, 1, 1), 9);
        let hm = build_heatmap(2026, &activity, d(2027, 1, 1));
        assert_eq!(hm.total_sessions, 5);
        assert_eq!(hm.active_days, 2);
        assert_eq!(hm.max_streak, 1);
        assert_eq!(hm.current_streak, 0);
        assert_eq!(day(&hm, 1, 1).count, 3);
        assert_eq!(day(&hm, 6, 15).intensity, 1);
        assert_eq!(day(&hm, 12, 31).count, 0);
    }
}
