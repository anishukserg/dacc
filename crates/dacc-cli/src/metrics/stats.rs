//! Арифметика метрик потока: целочисленная, чтобы вывод не зависел от
//! округления плавающей точки и платформы. Ранг, доля и длительность — одни и
//! те же функции для текста и для JSON.

/// Значение по методу ближайшего ранга: `percent` процентов упорядоченной
/// выборки — элемент с рангом `⌈percent·n/100⌉` (нумерация с единицы). Не
/// интерполирует: результат всегда принадлежит выборке. Пустая выборка — `None`.
pub(super) fn nearest_rank<T: Copy>(sorted: &[T], percent: usize) -> Option<T> {
    let rank = (percent * sorted.len()).div_ceil(100).max(1);
    sorted.get(rank - 1).copied()
}

/// Частное `num/den` с двумя знаками после запятой, округление половины вверх:
/// `5/2` → `2.50`. Нулевой знаменатель — `None`.
pub(super) fn ratio(num: usize, den: usize) -> Option<String> {
    if den == 0 {
        return None;
    }
    let hundredths = (num * 200 + den) / (2 * den);
    Some(format!("{}.{:02}", hundredths / 100, hundredths % 100))
}

/// Доля `num/den` в промилле, округление половины вверх. Нулевой знаменатель —
/// `None`.
pub(super) fn permille(num: usize, den: usize) -> Option<usize> {
    (den != 0).then(|| (num * 2000 + den) / (2 * den))
}

/// Промилле как процент с одним знаком: `625` → `62.5`.
pub(super) fn percent(permille: usize) -> String {
    format!("{}.{}", permille / 10, permille % 10)
}

/// Длительность для человека: `45s`, `1m00s`, `12m30s`, `3h05m`, `2d04h`.
pub(super) fn duration(seconds: u64) -> String {
    match seconds {
        0..=59 => format!("{seconds}s"),
        60..=3599 => format!("{}m{:02}s", seconds / 60, seconds % 60),
        3600..=86_399 => format!("{}h{:02}m", seconds / 3600, seconds % 3600 / 60),
        _ => format!("{}d{:02}h", seconds / 86_400, seconds % 86_400 / 3600),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_rank_picks_a_member_of_the_sample() {
        assert_eq!(nearest_rank::<u64>(&[], 50), None);
        assert_eq!(nearest_rank(&[7], 50), Some(7));
        assert_eq!(nearest_rank(&[60, 750], 50), Some(60));
        assert_eq!(nearest_rank(&[60, 750], 90), Some(750));
        let ten: Vec<u64> = (1..=10).collect();
        assert_eq!(nearest_rank(&ten, 50), Some(5));
        assert_eq!(nearest_rank(&ten, 90), Some(9));
        assert_eq!(nearest_rank(&ten, 100), Some(10));
        assert_eq!(nearest_rank(&ten, 0), Some(1));
    }

    #[test]
    fn ratios_round_half_up_on_integers() {
        assert_eq!(ratio(5, 2).as_deref(), Some("2.50"));
        assert_eq!(ratio(1, 3).as_deref(), Some("0.33"));
        assert_eq!(ratio(2, 3).as_deref(), Some("0.67"));
        assert_eq!(ratio(0, 4).as_deref(), Some("0.00"));
        assert_eq!(ratio(1, 0), None);
    }

    #[test]
    fn shares_are_permille_and_one_decimal() {
        assert_eq!(permille(5, 8), Some(625));
        assert_eq!(permille(431, 785), Some(549));
        assert_eq!(permille(0, 8), Some(0));
        assert_eq!(permille(1, 0), None);
        assert_eq!(percent(625), "62.5");
        assert_eq!(percent(1000), "100.0");
        assert_eq!(percent(5), "0.5");
    }

    #[test]
    fn durations_read_in_the_largest_two_units() {
        assert_eq!(duration(0), "0s");
        assert_eq!(duration(59), "59s");
        assert_eq!(duration(60), "1m00s");
        assert_eq!(duration(750), "12m30s");
        assert_eq!(duration(3600 + 5 * 60 + 59), "1h05m");
        assert_eq!(duration(2 * 86_400 + 4 * 3600 + 59), "2d04h");
    }
}
