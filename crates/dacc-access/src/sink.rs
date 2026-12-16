//! Запись текста в `String`. Приёмник — строго `String`: `put` и `putln` не возвращают
//! `Result`, потому что запись в строку не отказывает. Невозможная ошибка реализации `Display`
//! даёт панику, как у `format!`; запись в файл или поток через эти макросы не соберётся.

use std::fmt;

/// Дописывает форматированный текст в строку.
pub(crate) fn put(out: &mut String, args: fmt::Arguments<'_>) {
    out.push_str(&args.to_string());
}

/// То же с переводом строки в конце.
pub(crate) fn putln(out: &mut String, args: fmt::Arguments<'_>) {
    put(out, args);
    out.push('\n');
}

/// Как `write!` для `String`: `put!(out, "{x}")`; приёмник обязан быть `String`.
macro_rules! put {
    ($dst:expr, $($arg:tt)*) => {
        $crate::sink::put(&mut $dst, format_args!($($arg)*))
    };
}

/// Как `writeln!` для `String`.
macro_rules! putln {
    ($dst:expr, $($arg:tt)*) => {
        $crate::sink::putln(&mut $dst, format_args!($($arg)*))
    };
}
