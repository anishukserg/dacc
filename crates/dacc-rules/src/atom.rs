//! Атом шаблона лексем: значение строкового литерала (решение 70, работа w-pattern-string-literal).
//!
//! Атом — один элемент варианта, который сопоставляется с одним токеном файла, строкой (обычной или
//! сырой), по её раскрытому значению (`literal.rs`). Четыре признака, два независимых:
//!
//! - **точный** `"text"`: значение равно тексту;
//! - **по началу** `"text"*`: значение начинается с текста;
//! - **без учёта регистра** `i"text"`: буквы ASCII сравниваются без регистра, остальное — точно.
//!   Не-ASCII не сворачивается: `é` и `É` разные буквы, `ß` не `SS`;
//! - оба: `i"text"*`.
//!
//! Атом знает три вещи о себе и о другом атоме: совпадает ли он со значением литерала
//! ([`Atom::matches`]), ловит ли не меньше другого ([`Atom::catches_at_least`], храповик) и могут ли
//! два атома поймать один литерал ([`Atom::may_coincide`], захват позиции). Оба отношения проверены
//! перебором в малом мире строк (`atom_tests.rs`).

/// Атом: текст значения и два признака.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Atom {
    value: String,
    prefix: bool,
    fold: bool,
}

/// Значения равны; при `fold` — с точностью до регистра букв ASCII.
fn same(left: &str, right: &str, fold: bool) -> bool {
    if fold {
        left.eq_ignore_ascii_case(right)
    } else {
        left == right
    }
}

/// `long` начинается с `short`; при `fold` — с точностью до регистра букв ASCII. Сравнение по
/// байтам: байты не-ASCII равны только сами себе, поэтому начало никогда не режет букву.
fn starts(long: &str, short: &str, fold: bool) -> bool {
    if fold {
        long.as_bytes()
            .get(..short.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(short.as_bytes()))
    } else {
        long.starts_with(short)
    }
}

impl Atom {
    /// Атом со значением `value`; `prefix` — по началу значения, `fold` — без учёта регистра ASCII.
    pub(crate) fn new(value: &str, prefix: bool, fold: bool) -> Atom {
        Atom {
            value: value.to_owned(),
            prefix,
            fold,
        }
    }

    /// Атом ловит литерал со значением `literal`.
    pub(crate) fn matches(&self, literal: &str) -> bool {
        if self.prefix {
            starts(literal, &self.value, self.fold)
        } else {
            same(literal, &self.value, self.fold)
        }
    }

    /// Этот (новый) атом не мягче `old`: каждый литерал, пойманный `old`, пойман этим. При `old` с `i`
    /// нужен этот с `i`; точный при точном — равные значения; по началу — значение этого есть начало
    /// значения `old` (точного или по началу); точный при `old` по началу — никогда. Под свёрткой, если
    /// этот с `i`. Решение 70: лишняя ручка допустима, пропуск нет, поэтому правило «при `old` с `i`
    /// нужен этот с `i`» не смягчается и для значений без букв.
    pub(crate) fn catches_at_least(&self, old: &Atom) -> bool {
        if old.fold && !self.fold {
            return false;
        }
        match (self.prefix, old.prefix) {
            (false, true) => false,
            (false, false) => same(&self.value, &old.value, self.fold),
            (true, _) => starts(&old.value, &self.value, self.fold),
        }
    }

    /// Найдётся литерал, который поймают оба атома. Оба точные — значения равны; хоть один по началу —
    /// значение точного начинается с него, а у двух по началу одно значение начало другого; под
    /// свёрткой, если хотя бы один из двух с `i`. Это не догадка «на всякий случай», а ровно
    /// пересечение множеств: ошибки в сторону пропуска нет.
    pub(crate) fn may_coincide(&self, other: &Atom) -> bool {
        let fold = self.fold || other.fold;
        match (self.prefix, other.prefix) {
            (false, false) => same(&self.value, &other.value, fold),
            (true, false) => starts(&other.value, &self.value, fold),
            (false, true) => starts(&self.value, &other.value, fold),
            (true, true) => {
                starts(&self.value, &other.value, fold) || starts(&other.value, &self.value, fold)
            }
        }
    }

    /// Атом в каноническом виде: `i` вплотную перед кавычкой, значение с экранировками, `*` вплотную
    /// за кавычкой. Управляющие символы, `\`, `"` и переводы строк экранируются, чтобы разбор
    /// показанного дал тот же атом, а `|` и `/` внутри кавычек остаются как есть.
    pub(crate) fn display(&self) -> String {
        let mut out = String::with_capacity(self.value.len() + 4);
        if self.fold {
            out.push('i');
        }
        out.push('"');
        for c in self.value.chars() {
            match c {
                '\\' => out.push_str("\\\\"),
                '"' => out.push_str("\\\""),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                '\0' => out.push_str("\\0"),
                c if c.is_control() => out.push_str(&format!("\\u{{{:x}}}", u32::from(c))),
                c => out.push(c),
            }
        }
        out.push('"');
        if self.prefix {
            out.push('*');
        }
        out
    }
}
