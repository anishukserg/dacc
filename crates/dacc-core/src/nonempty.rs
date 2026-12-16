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
    /// Список из головы и хвоста; хвост может быть пустым.
    #[must_use]
    pub const fn new(head: T, tail: &'static [T]) -> Self {
        Self { head, tail }
    }

    /// Первый элемент — голова списка; он есть всегда.
    #[must_use]
    pub const fn first(&self) -> &T {
        &self.head
    }

    /// Число элементов: голова и хвост, не меньше одного. Сложение с
    /// насыщением: длина среза не превышает `isize::MAX`, поэтому прибавление
    /// единицы не переполняет `usize`.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.tail.len().saturating_add(1)
    }

    /// Всегда `false`. Метод существует ради читаемости вызывающего кода
    /// и как исполняемое доказательство инварианта.
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Элементы по порядку: сначала голова, затем хвост.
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

/// Остаток байтов после пробельной кодовой точки UTF-8 в начале `b`; `None` —
/// если там содержание. `&str` всегда корректный UTF-8, поэтому совпадение с
/// префиксом последовательности однозначно. Список — `White_Space` из PropList.txt:
/// U+0009–000D, 0020, 0085, 00A0, 1680, 2000–200A, 2028, 2029, 202F, 205F, 3000.
/// Разбор по байтам, а не `char::is_whitespace`: тот не был `const` на прежней
/// MSRV 1.83.
const fn strip_white_space(b: &[u8]) -> Option<&[u8]> {
    match b {
        [0x09..=0x0D | 0x20, rest @ ..]
        | [0xC2, 0x85 | 0xA0, rest @ ..]
        | [0xE1, 0x9A, 0x80, rest @ ..]
        | [0xE2, 0x80, 0x80..=0x8A | 0xA8 | 0xA9 | 0xAF, rest @ ..]
        | [0xE2, 0x81, 0x9F, rest @ ..]
        | [0xE3, 0x80, 0x80, rest @ ..] => Some(rest),
        _ => None,
    }
}

impl NonEmptyStr {
    /// Непустая строка; пустая или из одних пробельных символов отвергается.
    ///
    /// # Panics
    ///
    /// Паникует, если в `text` нет ни одного непробельного символа; в `const`
    /// это ошибка вычисления константы (E0080).
    #[must_use]
    pub const fn new(text: &'static str) -> Self {
        let mut rest = text.as_bytes();
        while !rest.is_empty() {
            match strip_white_space(rest) {
                Some(tail) => rest = tail,
                None => return Self(text),
            }
        }
        panic!("dacc: пустая строка там, где требуется содержание");
    }

    /// Исходная строка, как её передали в [`NonEmptyStr::new`].
    #[must_use]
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
        std::hint::black_box(NonEmptyStr::new(blank));
    }
}
