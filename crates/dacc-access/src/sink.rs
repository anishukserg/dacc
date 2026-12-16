//! Запись текста в `String`. Приёмник-строка не отказывает, поэтому `write_fmt` у неё не
//! возвращает ошибки на деле; макросы здесь не требуют разбирать результат, который всегда `Ok`.

/// Дописывает форматированный текст в строку, как `write!`; результат всегда `Ok` и не разбирается.
macro_rules! put {
    ($dst:expr, $($arg:tt)*) => {
        $dst.write_fmt(format_args!($($arg)*)).unwrap_or_default()
    };
}

/// То же с переводом строки в конце, как `writeln!`.
macro_rules! putln {
    ($dst:expr, $($arg:tt)*) => {{
        $dst.write_fmt(format_args!($($arg)*)).unwrap_or_default();
        $dst.push('\n');
    }};
}
