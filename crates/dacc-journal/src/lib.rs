//! The work-layer journal: the event format, the transition rules, and the
//! fold into a state.
//!
//! An event is a file of a flat TOML subset in the journal directory. The crate
//! has no dependencies: both the registry scan (at build time) and the command
//! tool (in the hook) use it, so they share one transition rule set.

// Нестабильные возможности запрещены и в doctest: lints манифеста на них не
// распространяются, а атаки выполняются под RUSTC_BOOTSTRAP (решение 12).
#![doc(test(attr(forbid(unstable_features))))]
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 12 мест на 2026-12-15"
)]
#![expect(clippy::as_conversions, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![cfg_attr(
    test,
    expect(clippy::assert_is_empty, reason = "LINT-DEBT: 3 места на 2026-12-15")
)]
#![cfg_attr(
    test,
    expect(
        clippy::assertions_on_result_states,
        reason = "LINT-DEBT: 2 места на 2026-12-15"
    )
)]
#![expect(
    clippy::cast_possible_wrap,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::excessive_nesting, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(clippy::indexing_slicing, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::integer_division, reason = "LINT-DEBT: 7 мест на 2026-12-15")]
#![expect(clippy::manual_let_else, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::map_err_ignore, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::missing_errors_doc, reason = "LINT-DEBT: 7 мест на 2026-12-15")]
#![expect(
    clippy::must_use_candidate,
    reason = "LINT-DEBT: 19 мест на 2026-12-15"
)]
#![cfg_attr(
    test,
    expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 3 места на 2026-12-15")
)]
#![expect(clippy::similar_names, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::single_match_else, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::too_many_lines, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![cfg_attr(
    test,
    expect(clippy::unwrap_in_result, reason = "LINT-DEBT: 1 место на 2026-12-15")
)]
#![expect(missing_docs, reason = "LINT-DEBT: 28 мест на 2026-12-15")]
#![cfg_attr(
    test,
    expect(redundant_imports, reason = "LINT-DEBT: 1 место на 2026-12-15")
)]
#![expect(trivial_casts, reason = "LINT-DEBT: 1 место на 2026-12-15")]

// Правила о форме дерева проверяются при сборке крейта (решение 60, работа w-file-size-rule).
dacc_rules_macro::check_crate!();

pub mod event;
mod event_parse;
pub mod fold;
pub mod format;
pub mod proof;
pub mod time;
mod void;

pub use event::{Event, Evidence, GateVerdict, Kind, Proof, Subject, SELF_COMMIT};
pub use fold::{fold, fold_sequence, place_appended, Journal, Stage, Violation};

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Разбирает файл события. `file` — путь от каталога журнала через `/`.
pub fn parse_event(file: &str, text: &str) -> Result<Event, Violation> {
    let record = format::parse(text).map_err(|error| Violation {
        file: file.to_owned(),
        reason: format!("line {}: {}", error.line, error.reason),
    })?;
    Event::from_record(file, &record).map_err(|reason| Violation {
        file: file.to_owned(),
        reason,
    })
}

/// Читает события каталога журнала: файлы `*.toml` на любой глубине, по порядку
/// путей; прочие файлы пропускаются. Нечитаемый каталог — ошибка ввода-вывода,
/// неразобранный файл — нарушение с его именем.
pub fn read_dir(dir: &Path) -> io::Result<(Vec<Event>, Vec<Violation>)> {
    let mut files = Vec::new();
    collect(dir, dir, &mut files)?;
    files.sort();
    let mut events = Vec::new();
    let mut violations = Vec::new();
    for (relative, path) in files {
        let bytes = fs::read(&path)?;
        let parsed = String::from_utf8(bytes)
            .map_err(|_| Violation {
                file: relative.clone(),
                reason: "the file is not UTF-8".to_owned(),
            })
            .and_then(|text| parse_event(&relative, &text));
        match parsed {
            Ok(event) => events.push(event),
            Err(violation) => violations.push(violation),
        }
    }
    Ok((events, violations))
}

/// Читает одну запись журнала `journal.toml` (решение 43): массив таблиц
/// `[[events]]`, по таблице на событие. Отсутствующий файл — пустой журнал, а
/// не ошибка: запись появляется с первым событием. Неразобранная таблица —
/// нарушение с её позицией.
pub fn read_file(path: &Path) -> io::Result<(Vec<Event>, Vec<Violation>)> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok((Vec::new(), Vec::new()));
        }
        Err(error) => return Err(error),
    };
    let text = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => {
            return Ok((
                Vec::new(),
                vec![Violation {
                    file: "journal.toml".to_owned(),
                    reason: "the file is not UTF-8".to_owned(),
                }],
            ));
        }
    };
    let records = match format::parse_events(&text) {
        Ok(records) => records,
        Err(error) => {
            return Ok((
                Vec::new(),
                vec![Violation {
                    file: "journal.toml".to_owned(),
                    reason: format!("line {}: {}", error.line, error.reason),
                }],
            ));
        }
    };
    let mut events = Vec::new();
    let mut violations = Vec::new();
    for (index, record) in records.into_iter().enumerate() {
        match Event::from_entry(&record, index) {
            Ok(event) => events.push(event),
            Err(reason) => violations.push(Violation {
                file: format!("journal.toml#{index}"),
                reason,
            }),
        }
    }
    Ok((events, violations))
}

fn collect(root: &Path, dir: &Path, files: &mut Vec<(String, PathBuf)>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            collect(root, &path, files)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("toml") {
            let relative = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .components()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            files.push((relative, path));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TREE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    /// События одной секунды упорядочиваются автоматом, а не именем файла:
    /// по алфавиту `gate` раньше `started`, и проверка шла бы до начала.
    #[test]
    fn same_second_events_follow_the_automaton() {
        let at = "2026-09-11T10:00:00Z".to_owned();
        let work = Subject::Work("w-022".to_owned());
        let events = [
            Event::new(
                work.clone(),
                at.clone(),
                Kind::Landed {
                    commit: TREE.into(),
                    tree: TREE.into(),
                    evidence: Evidence::Gate,
                    proofs: Vec::new(),
                    executor: None,
                },
            ),
            Event::new(
                work.clone(),
                at.clone(),
                Kind::Gate {
                    gate: "commit".into(),
                    tree: TREE.into(),
                    verdict: GateVerdict::Prose("GATE OK".into()),
                    executor: None,
                },
            ),
            Event::new(work, at, Kind::Started { executor: None }),
        ];
        let (journal, violations) = fold(&events, &[], &[]);
        assert!(violations.is_empty(), "{violations:?}");
        assert_eq!(journal.stage("w-022"), Stage::Landed);
    }
}
