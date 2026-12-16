//! Календарная проверка дат без зависимостей.
//!
//! Единственный источник истины для вопроса «существует ли такая дата»: его
//! используют и макрос `date!` (компиляция реестра), и разбор времени журнала
//! (`dacc_journal::time::is_timestamp`). Правило одно — расхождение невозможно.
//!
//! Григорианский календарь в пролептическом виде, как у `chrono::NaiveDate`:
//! месяц 1..=12, день 1..=число дней месяца, високосный год по правилу
//! «делится на 4, но не на 100, кроме делящихся на 400».

/// Високосный ли год по григорианскому правилу.
#[must_use]
pub const fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Число дней в месяце; 0 для месяца вне 1..=12.
#[must_use]
pub const fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Существует ли такая дата в пролептическом григорианском календаре.
#[must_use]
pub const fn is_valid_ymd(year: i32, month: u32, day: u32) -> bool {
    month >= 1 && month <= 12 && day >= 1 && day <= days_in_month(year, month)
}

/// Календарная дата без зависимостей: год, месяц, день существующей даты.
///
/// Нужна там, где дату сравнивают в `const`-контексте: `chrono::NaiveDate`
/// не отдаёт год, месяц и день константной функцией на минимальной версии
/// `chrono` рабочего пространства, а проверка срока записи должна быть
/// ошибкой компиляции. Значение строит [`CalendarDate::new`]; несуществующая
/// дата — ошибка вычисления константы, как у макроса `date!`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarDate {
    year: i32,
    month: u32,
    day: u32,
}

impl CalendarDate {
    /// Дата; несуществующая дата не вычисляется в константе.
    ///
    /// # Panics
    ///
    /// Паникует, если такой даты нет в григорианском календаре; в `const`
    /// это ошибка вычисления константы.
    #[must_use]
    pub const fn new(year: i32, month: u32, day: u32) -> Self {
        assert!(is_valid_ymd(year, month, day), "dacc: некорректная дата");
        Self { year, month, day }
    }

    /// Год даты.
    #[must_use]
    pub const fn year(self) -> i32 {
        self.year
    }

    /// Месяц даты, 1..=12.
    #[must_use]
    pub const fn month(self) -> u32 {
        self.month
    }

    /// День месяца, от 1 до числа дней месяца.
    #[must_use]
    pub const fn day(self) -> u32 {
        self.day
    }

    /// Эта дата не позже `other` (лексикографически по году, месяцу, дню).
    #[must_use]
    pub const fn is_not_after(self, other: Self) -> bool {
        if self.year != other.year {
            return self.year < other.year;
        }
        if self.month != other.month {
            return self.month < other.month;
        }
        self.day <= other.day
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap_years_follow_the_gregorian_rule() {
        for leap in [2000, 2004, 2024, 2400] {
            assert!(is_leap_year(leap), "{leap}");
        }
        for common in [1900, 2100, 2023, 2026] {
            assert!(!is_leap_year(common), "{common}");
        }
    }

    #[test]
    fn month_lengths_respect_february() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_month(2026, 4), 30);
        assert_eq!(days_in_month(2026, 1), 31);
        assert_eq!(days_in_month(2026, 13), 0);
    }

    #[test]
    fn impossible_dates_are_rejected() {
        for bad in [
            (2026, 2, 29),
            (2026, 4, 31),
            (2026, 13, 1),
            (2026, 0, 1),
            (2026, 1, 0),
            (2026, 1, 32),
        ] {
            assert!(!is_valid_ymd(bad.0, bad.1, bad.2), "{bad:?}");
        }
        for ok in [(2024, 2, 29), (2026, 2, 28), (2026, 12, 31), (2026, 1, 1)] {
            assert!(is_valid_ymd(ok.0, ok.1, ok.2), "{ok:?}");
        }
    }

    #[test]
    fn calendar_dates_order_by_year_month_day() {
        const A: CalendarDate = CalendarDate::new(2026, 10, 1);
        const B: CalendarDate = CalendarDate::new(2026, 10, 15);
        const C: CalendarDate = CalendarDate::new(2027, 1, 1);
        const D: CalendarDate = CalendarDate::new(2026, 12, 1);
        assert!(A.is_not_after(A) && A.is_not_after(B) && B.is_not_after(C));
        assert!(!B.is_not_after(A) && !C.is_not_after(D) && D.is_not_after(C));
        assert_eq!((A.year(), A.month(), A.day()), (2026, 10, 1));
    }

    #[test]
    fn calendar_dates_reject_impossible_days() {
        let result = std::panic::catch_unwind(|| CalendarDate::new(2026, 2, 29));
        result.expect_err("несуществующая дата 2026-02-29 должна быть отвергнута");
        assert_eq!(CalendarDate::new(2024, 2, 29).day(), 29);
    }
}
