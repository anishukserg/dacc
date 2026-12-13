//! Непустой список: нарушение выражается типом, а не проверяется.
//!
//! Приём из решения 4. Значение `NonEmpty` невозможно
//! получить пустым, поэтому правило «список обязан быть непуст» не нужно
//! проверять — оно невыразимо.
//!
//! Для строк этого мало: `nonempty![""]` непуст как список и пуст по смыслу
//! (атака E6). Поэтому списки имён и шагов строятся из [`NonEmptyStr`] через
//! [`nonempty_str!`](crate::nonempty_str), где пустое значение — ошибка вычисления константы.

/// Список, содержащий хотя бы один элемент, конструируемый в `const`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NonEmpty<T: 'static> {
    head: T,
    tail: &'static [T],
}

impl<T: 'static> NonEmpty<T> {
    pub const fn new(head: T, tail: &'static [T]) -> Self {
        Self { head, tail }
    }

    pub const fn first(&self) -> &T {
        &self.head
    }

    pub const fn len(&self) -> usize {
        1 + self.tail.len()
    }

    /// Всегда `false`. Метод существует ради читаемости вызывающего кода
    /// и как исполняемое доказательство инварианта.
    // `allow`, а не `expect`: пока в репозитории нет clippy.toml, действует умолчание
    // `avoid-breaking-exported-api = true`, `unused_self` молчит о публичном API, и `expect`
    // числился бы невыполненным; при стандарте (`false`) линт срабатывает. С clippy.toml
    // стандарта (выпуск 1.2) заменить на `expect`.
    #[allow(
        clippy::unused_self,
        reason = "пара к `len(&self)` по соглашению коллекций (`len_without_is_empty`): `is_empty` без `self` вызывался бы как функция, а не как метод"
    )]
    pub const fn is_empty(&self) -> bool {
        false
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        std::iter::once(&self.head).chain(self.tail.iter())
    }
}

/// Строка, в которой есть хотя бы один непробельный символ.
///
/// Пробельный — любая кодовая точка со свойством Unicode `White_Space`, а не
/// только ASCII: U+00A0 и U+3000 выглядят пустотой и содержанием не являются.
/// Конструктор — `const fn`: в статике и в [`nonempty_str!`](crate::nonempty_str)
/// пустое значение отвергается при компиляции (E0080), в рантайме — паникой.
///
/// Атака: «пустота», набранная не ASCII-пробелами, не проходит как содержание:
///
/// ```compile_fail,E0080
/// const BLANK: dacc_core::NonEmptyStr = dacc_core::NonEmptyStr::new("\u{3000}\u{00A0}");
/// ```
///
/// Контроль: та же форма с содержанием среди тех же символов собирается.
///
/// ```
/// const TEXT: dacc_core::NonEmptyStr = dacc_core::NonEmptyStr::new("\u{3000}a\u{00A0}");
/// assert_eq!(TEXT.as_str(), "\u{3000}a\u{00A0}");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NonEmptyStr(&'static str);

/// Длина в байтах пробельной кодовой точки UTF-8 на позиции `i`; 0 — если там
/// содержание. `&str` всегда корректный UTF-8, поэтому совпадение с префиксом
/// последовательности однозначно. Список — `White_Space` из PropList.txt:
/// U+0009–000D, 0020, 0085, 00A0, 1680, 2000–200A, 2028, 2029, 202F, 205F, 3000.
/// Разбор по байтам, а не `char::is_whitespace`: тот не был `const` на прежней
/// MSRV 1.83.
const fn white_space_len(b: &[u8], i: usize) -> usize {
    let rest = b.len() - i;
    match b[i] {
        0x09..=0x0D | 0x20 => 1,
        0xC2 if rest >= 2 && (b[i + 1] == 0x85 || b[i + 1] == 0xA0) => 2,
        0xE1 if rest >= 3 && b[i + 1] == 0x9A && b[i + 2] == 0x80 => 3,
        0xE2 if rest >= 3 => {
            let (b1, b2) = (b[i + 1], b[i + 2]);
            let space = b1 == 0x80 && (b2 <= 0x8A || b2 == 0xA8 || b2 == 0xA9 || b2 == 0xAF);
            if space || (b1 == 0x81 && b2 == 0x9F) {
                3
            } else {
                0
            }
        }
        0xE3 if rest >= 3 && b[i + 1] == 0x80 && b[i + 2] == 0x80 => 3,
        _ => 0,
    }
}

impl NonEmptyStr {
    pub const fn new(text: &'static str) -> Self {
        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let skip = white_space_len(bytes, i);
            if skip == 0 {
                return Self(text);
            }
            i += skip;
        }
        panic!("dacc: пустая строка там, где требуется содержание");
    }

    pub const fn as_str(&self) -> &'static str {
        self.0
    }
}

/// Конструктор непустого списка. Пустой список — ошибка раскрытия макроса.
#[macro_export]
macro_rules! nonempty {
    [$head:expr $(, $tail:expr)* $(,)?] => {
        $crate::NonEmpty::new($head, &[$($tail),*])
    };
}

/// Непустой список непустых строк. Пустой список — ошибка раскрытия макроса,
/// пустая строка — ошибка вычисления константы в любом контексте: значения
/// вычисляются в `const`, даже когда макрос стоит в теле функции.
#[macro_export]
macro_rules! nonempty_str {
    [$head:literal $(, $tail:literal)* $(,)?] => {{
        const HEAD: $crate::NonEmptyStr = $crate::NonEmptyStr::new($head);
        const TAIL: &[$crate::NonEmptyStr] = &[$($crate::NonEmptyStr::new($tail)),*];
        $crate::NonEmpty::new(HEAD, TAIL)
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    static ONE: NonEmpty<&str> = nonempty!["первый"];
    static THREE: NonEmpty<&str> = nonempty!["a", "b", "c"];
    static AUTHORS: NonEmpty<NonEmptyStr> = nonempty_str!["Анищук Сергей", "Второй автор"];

    #[test]
    fn const_construction_works() {
        assert_eq!(ONE.len(), 1);
        assert_eq!(THREE.len(), 3);
        assert!(!THREE.is_empty());
    }

    #[test]
    fn iterates_head_then_tail() {
        assert_eq!(THREE.iter().copied().collect::<Vec<_>>(), ["a", "b", "c"]);
    }

    #[test]
    fn nonempty_str_list_keeps_order() {
        let names: Vec<_> = AUTHORS.iter().map(NonEmptyStr::as_str).collect();
        assert_eq!(names, ["Анищук Сергей", "Второй автор"]);
    }

    #[test]
    #[should_panic(expected = "пустая строка")]
    fn blank_string_is_rejected_at_runtime_too() {
        let blank: &'static str = String::from(" \t").leak();
        let _ = NonEmptyStr::new(blank);
    }
}
