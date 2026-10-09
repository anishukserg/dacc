//! Разбор аргументов команд work и slice: слова, строки `--trailer` и формат.
//!
//! Значение флага берётся дословно: слово после флага, принимающего значение,
//! не бывает флагом, даже если оно равно `--trailer` или `--format`.
//! `work drop w-001 --reason --trailer` записывает причину `--trailer`.

use crate::code;
use crate::format::{self, Format};
use crate::work::{usage, Refusal};
use std::ffi::OsString;

/// Флаги, после которых следующее слово — значение. `--trailer` разбирается
/// отдельно, `--format` — в [`take_format`].
const VALUE_FLAGS: &[&str] = &[
    "--reason",
    "--commit",
    "--red-before",
    "--mutation-proof",
    "--anti-vacuum",
    "--work",
    "--land",
    "--slice",
    "--title",
    "--outcome",
    "--taxon",
    "--radius",
    "--origin",
    "--adr",
    "--rfc",
    "--limitation",
    "--obligation",
    "--question",
    "--produces",
    "--timebox",
    "--superseded",
    "--justification",
    "--cycles",
    "--format",
];

/// Аргументы словами и строки `--trailer`, извлечённые из любого места.
pub(crate) fn words(args: &[OsString]) -> Result<(Vec<String>, Vec<String>), Refusal> {
    let mut words = Vec::new();
    let mut trailers = Vec::new();
    let mut rest = args.iter().map(|arg| arg.to_string_lossy().into_owned());
    while let Some(word) = rest.next() {
        if word == "--trailer" {
            let trailer = rest.next().ok_or_else(|| {
                usage(code::TRAILER_NEEDS_VALUE, "--trailer needs a trailer line")
            })?;
            if !trailer.contains(": ") {
                return Err(usage(
                    code::TRAILER_KEY_VALUE,
                    format!("trailer `{trailer}` must be of the form `Key: value`"),
                ));
            }
            trailers.push(trailer);
        } else if VALUE_FLAGS.contains(&word.as_str()) {
            // Значение уходит в слова дословно, не пройдя разбор флагов.
            words.push(word);
            words.extend(rest.next());
        } else {
            words.push(word);
        }
    }
    Ok((words, trailers))
}

/// Формат из слов и остальные слова: `--format <значение>` берётся из любого
/// места, а значения других флагов не просматриваются.
pub(crate) fn take_format(words: Vec<String>) -> Result<(Format, Vec<String>), Refusal> {
    let mut format = Format::Text;
    let mut rest = Vec::new();
    let mut iter = words.into_iter();
    while let Some(word) = iter.next() {
        if word == "--format" {
            let value = iter
                .next()
                .ok_or_else(|| usage(code::FORMAT_CHOICE, "--format needs `json` or `text`"))?;
            format =
                format::parse(&value).map_err(|problem| usage(code::FORMAT_CHOICE, problem))?;
        } else if VALUE_FLAGS.contains(&word.as_str()) {
            rest.push(word);
            rest.extend(iter.next());
        } else {
            rest.push(word);
        }
    }
    Ok((format, rest))
}
