//! Разбор аргументов команд work и slice: слова, строки `--trailer` и формат.
//!
//! Значение флага берётся дословно: слово после флага, принимающего значение,
//! не бывает флагом, даже если оно равно `--trailer` или `--format`.
//! `work drop w-001 --reason --trailer` записывает причину `--trailer`.
//! `--format <значение>` снимается из слов: формат читает `format::scan`, а
//! негодное значение здесь — отказ.

use crate::code;
use crate::format;
use crate::work::{usage, Refusal};
use std::ffi::OsString;

/// Флаги, после которых следующее слово — значение. `--trailer` и `--format`
/// разбираются отдельно.
const VALUE_FLAGS: &[&str] = &[
    "-m",
    "-F",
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
    "--violated",
    "--intake",
    "--cycles",
    "--since",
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
        } else if word == "--format" {
            let value = rest
                .next()
                .ok_or_else(|| usage(code::FORMAT_CHOICE, "--format needs `json` or `text`"))?;
            format::parse(&value).map_err(|problem| usage(code::FORMAT_CHOICE, problem))?;
        } else {
            words.push(word);
        }
    }
    Ok((words, trailers))
}
