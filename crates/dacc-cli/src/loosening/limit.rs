//! Числовой предел в `dacc.toml` как храповик: ёмкость долга (`debt_capacity`, потолок) и пол
//! числа тестов (`tests_floor`, нижняя граница). Ввод ключа там, где его не было, и сдвиг в
//! сторону строгости ужесточают; сдвиг в сторону простора и снятие ключа — ручки ослабления.
//! Одна функция на оба ключа: правила у них одни, различается только сторона.
//!
//! Там же — список имён, где ослабляет только добавленное имя ([`added`]): `derived_paths` и
//! `harness_false_targets`.

/// С какой стороны предел ослабляется.
#[derive(Clone, Copy)]
pub(super) enum Side {
    /// Потолок: рост предела ослабляет.
    Ceiling,
    /// Нижняя граница: снижение предела ослабляет.
    Floor,
}

/// Ручка изменения предела `key` между двумя настройками; пусто — предел не ослаблен (введён,
/// сдвинут к строгости или не менялся).
pub(super) fn knobs(key: &str, side: Side, old: Option<usize>, new: Option<usize>) -> Vec<String> {
    let Some(was) = old else {
        return Vec::new();
    };
    let Some(now) = new else {
        return vec![format!("{key} removed ({was} → none)")];
    };
    let (loosened, word) = match side {
        Side::Ceiling => (now > was, "raised"),
        Side::Floor => (now < was, "lowered"),
    };
    if !loosened {
        return Vec::new();
    }
    vec![format!("{key} {word} ({was} → {now})")]
}

/// Имена списка `new`, которых не было в списке `old`. Пустой прежний список — все имена новые, в
/// том числе первое объявление ключа; снятое имя в результат не входит.
pub(super) fn added<'a>(old: &'a [String], new: &'a [String]) -> impl Iterator<Item = &'a String> {
    new.iter().filter(|name| !old.contains(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ceiling_loosens_up_and_a_floor_loosens_down_and_both_when_removed() {
        let ceiling = |from, to| knobs("cap", Side::Ceiling, from, to);
        assert_eq!(ceiling(Some(5), Some(8)), ["cap raised (5 → 8)"]);
        assert!(ceiling(Some(5), Some(3)).is_empty());
        let floor = |from, to| knobs("floor", Side::Floor, from, to);
        assert_eq!(floor(Some(900), Some(800)), ["floor lowered (900 → 800)"]);
        assert!(floor(Some(900), Some(950)).is_empty());
        for both in [ceiling(Some(5), None), floor(Some(5), None)] {
            assert_eq!(both.len(), 1);
            assert!(both[0].ends_with("removed (5 → none)"), "{both:?}");
        }
        assert!(ceiling(None, Some(5)).is_empty(), "ввод ужесточает");
        assert!(floor(None, Some(5)).is_empty(), "ввод ужесточает");
        assert!(ceiling(Some(5), Some(5)).is_empty());
        assert!(floor(None, None).is_empty());
    }

    #[test]
    fn only_a_new_name_is_added() {
        let names = |words: &[&str]| words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
        let added = |from: &[&str], to: &[&str]| {
            added(&names(from), &names(to)).cloned().collect::<Vec<_>>()
        };
        assert_eq!(added(&["a"], &["a", "b"]), ["b"]);
        assert_eq!(added(&[], &["a"]), ["a"]);
        assert!(added(&["a", "b"], &["b"]).is_empty());
    }
}
