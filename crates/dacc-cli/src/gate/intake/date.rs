//! Календарный день заявки и день коммита (работа w-intake-ttl).
//!
//! Источник «сегодня» — дата коммитера проверяемого коммита, записанная в его
//! объекте (`git show --date=short`, часовой пояс самого коммита), а не часы
//! машины: вердикт по тому же коммиту всегда один (решение 65). Дату коммита
//! автор задаёт сам, поэтому «сегодня» не раньше даты первого родителя
//! ([`judged_day`]).

use crate::git;
use std::fmt;
use std::path::Path;

/// День календаря; порядок полей задаёт порядок сравнения.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) struct Day {
    year: i32,
    month: u32,
    of_month: u32,
}

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.of_month)
    }
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 0,
    }
}

impl Day {
    /// Существующий день; несуществующий — `None`.
    pub(crate) fn new(year: i32, month: u32, day: u32) -> Option<Day> {
        (day >= 1 && day <= days_in_month(year, month)).then_some(Day {
            year,
            month,
            of_month: day,
        })
    }

    /// День из `ГГГГ-ММ-ДД`.
    pub(crate) fn parse(text: &str) -> Option<Day> {
        let mut parts = text.trim().splitn(3, '-');
        let year = parts.next()?.parse().ok()?;
        let month = parts.next()?.parse().ok()?;
        let day = parts.next()?.parse().ok()?;
        Day::new(year, month, day)
    }

    /// День из значения поля записи: `date!(2026, 10, 1)` или
    /// `dacc_core::date!(2026, 10, 1)`. Другая форма — `None`.
    pub(crate) fn from_macro(value: &str) -> Option<Day> {
        let (name, rest) = value.split_once('(')?;
        let name: String = name.chars().filter(|c| !c.is_whitespace()).collect();
        if !name.ends_with("date!") {
            return None;
        }
        let (args, tail) = rest.split_once(')')?;
        if !tail.trim().is_empty() {
            return None;
        }
        let mut parts = args.split(',').map(str::trim);
        let year = parts.next()?.parse().ok()?;
        let month = parts.next()?.parse().ok()?;
        let day = parts.next()?.parse().ok()?;
        if parts.next().is_some_and(|rest| !rest.is_empty()) {
            return None;
        }
        Day::new(year, month, day)
    }

    /// Номер дня от 1970-01-01 (гражданский календарь Хиннанта).
    fn ordinal(self) -> i64 {
        let year = i64::from(self.year) - i64::from(self.month <= 2);
        let era = year.div_euclid(400);
        let year_of_era = year - era * 400;
        let month = i64::from(self.month);
        let shifted = if month > 2 { month - 3 } else { month + 9 };
        let day_of_year = (153 * shifted + 2) / 5 + i64::from(self.of_month) - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146_097 + day_of_era - 719_468
    }

    /// Сколько дней от этого дня до `later`; отрицательно, если `later` раньше.
    pub(crate) fn days_until(self, later: Day) -> i64 {
        later.ordinal() - self.ordinal()
    }
}

/// День даты коммитера коммита `rev`. `None` — ревизии нет, она не коммит
/// или имя похоже на параметр git.
pub(crate) fn commit_day(dir: &Path, rev: &str) -> Option<Day> {
    if rev.starts_with('-') {
        return None;
    }
    let spec = format!("{rev}^{{commit}}");
    let text = git::read(dir, &["show", "-s", "--format=%cd", "--date=short", &spec])?;
    Day::parse(text.lines().next()?)
}

/// День, по которому судятся сроки коммита `rev`: бо́льший из дат коммитера
/// самого коммита и его первого родителя. Коммит не отодвигает часы за родителя
/// — того судили по его собственной дате, когда он проходил калитку, — и
/// заявку, истёкшую на дату родителя, нельзя воскресить задним числом. У
/// корня и у коммита, родителя которого нет в репозитории (мелкий клон), день
/// — дата самого коммита.
pub(crate) fn judged_day(dir: &Path, rev: &str) -> Option<Day> {
    let own = commit_day(dir, rev)?;
    match commit_day(dir, &format!("{rev}^1")) {
        Some(parent) => Some(own.max(parent)),
        None => Some(own),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_are_read_from_text_and_from_the_record_macro() {
        let day = Day::new(2026, 10, 1);
        assert_eq!(Day::parse("2026-10-01"), day);
        assert_eq!(Day::from_macro("date!(2026, 10, 1)"), day);
        assert_eq!(Day::from_macro("dacc_core::date!( 2026,10,1 )"), day);
        assert_eq!(day.map(|d| d.to_string()).as_deref(), Some("2026-10-01"));
        for bad in [
            "date!(2026, 2, 30)",
            "date!(2026, 10)",
            "other!(2026, 1, 1)",
            "date!(2026, 1, 1) + 1",
        ] {
            assert_eq!(Day::from_macro(bad), None, "{bad}");
        }
        assert_eq!(Day::parse("2026-13-01"), None);
    }

    #[test]
    fn distances_cross_months_years_and_leap_days() {
        let d = |y, m, day| Day::new(y, m, day).expect("день");
        assert_eq!(d(2026, 10, 5).days_until(d(2026, 10, 12)), 7);
        assert_eq!(d(2026, 10, 12).days_until(d(2026, 10, 5)), -7);
        assert_eq!(d(2026, 12, 30).days_until(d(2027, 1, 2)), 3);
        assert_eq!(d(2024, 2, 28).days_until(d(2024, 3, 1)), 2);
        assert_eq!(d(2026, 2, 28).days_until(d(2026, 3, 1)), 1);
        assert!(d(2026, 10, 1) < d(2026, 10, 2) && d(2026, 12, 1) < d(2027, 1, 1));
    }
}
