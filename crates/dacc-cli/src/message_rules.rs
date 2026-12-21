//! Правила сообщения коммита: форма темы, области подсистем и трейлеры основания
//! (решения 8 и 20). Проверка файлов, диапазонов и делегированной команды — в
//! `crate::message`.

use crate::code;
use crate::config::Config;
use crate::message::Problem;

/// Ключ трейлера основания — единица работы.
pub(crate) const WORK_TRAILER: &str = "Dacc-Work:";

/// Ключ трейлера основания — срез, для коммита его закрытия.
pub(crate) const SLICE_TRAILER: &str = "Dacc-Slice:";

/// Строка трейлера основания работы: `Dacc-Work: w-slug`.
pub(crate) fn work_line(id: &str) -> String {
    format!("{WORK_TRAILER} {id}")
}

/// Строка трейлера основания среза: `Dacc-Slice: s-slug`.
pub(crate) fn slice_line(id: &str) -> String {
    format!("{SLICE_TRAILER} {id}")
}

/// Формат `git log` с коммитом и работами из трейлеров: новый `Dacc-Work` и прежний `Slipway-Work`
/// (до переименования, решение 29) — их читают импорт и проверка истории опоры.
pub(crate) fn work_log_format() -> String {
    format!(
        "--format=%H %(trailers:key={},valueonly,separator=%x20) %(trailers:key=Slipway-Work,valueonly,separator=%x20)",
        WORK_TRAILER.trim_end_matches(':')
    )
}

/// Значения оси подсистем из текста таксономии, в нижнем регистре.
pub fn subsystem_scopes(taxonomy: &str) -> Vec<String> {
    subsystem_values(taxonomy)
        .iter()
        .map(|value| value.to_lowercase())
        .collect()
}

/// Значения оси подсистем из текста таксономии, как они записаны.
///
/// Берётся первое `Subsystem => [ … ]`; упоминание имени без списка, например в
/// комментарии, пропускается.
pub fn subsystem_values(taxonomy: &str) -> Vec<String> {
    let mut rest = taxonomy;
    while let Some(at) = rest.find("Subsystem") {
        rest = &rest[at + "Subsystem".len()..];
        let Some(list) = rest.trim_start().strip_prefix("=>") else {
            continue;
        };
        let Some(list) = list.trim_start().strip_prefix('[') else {
            continue;
        };
        let Some((values, _)) = list.split_once(']') else {
            continue;
        };
        return values
            .split(',')
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .collect();
    }
    Vec::new()
}

/// Причины отказа сообщения; пустой список — сообщение принято.
///
/// `exists` отвечает, есть ли файл плана — работы или среза — в дереве
/// коммита; без неё проверяется только форма. `config` — правила того дерева,
/// по которым идёт проверка (решение 20).
pub fn problems(
    text: &str,
    scopes: &[String],
    exists: Option<&dyn Fn(&str) -> bool>,
    config: &Config,
) -> Vec<Problem> {
    let mut errors = Vec::new();
    let lines: Vec<&str> = text.lines().filter(|line| !line.starts_with('#')).collect();
    let subject = lines.first().copied().unwrap_or("");

    // Форму темы проверяет команда проекта, если она задана: тип, область,
    // предел длины, точка в конце и пустая строка после темы — её забота
    // (решение 20). Трейлер основания остаётся за DACC: это правило, а не
    // форма.
    if config.message_command.is_none() {
        subject_problems(subject, lines.get(1).copied(), scopes, config, &mut errors);
    }

    let works = trailer_ids(text, WORK_TRAILER, 'w', &mut errors);
    let slices = trailer_ids(text, SLICE_TRAILER, 's', &mut errors);
    if works.is_empty() && slices.is_empty() {
        errors.push(Problem {
            code: code::BASIS_TRAILER_MISSING,
            text: "no Dacc-Work: w-slug or Dacc-Slice: s-slug trailer — the commit has no basis in the plan"
                .to_owned(),
        });
    } else if let Some(exists) = exists {
        for work in works {
            let path = format!("{}/{work}.rs", config.work_dir());
            if !exists(&path) {
                errors.push(Problem {
                    code: code::WORK_NOT_IN_TREE,
                    text: format!("work {work} is not in the commit tree ({path})"),
                });
            }
        }
        for slice in slices {
            let path = format!("{}/{slice}.rs", config.slice_dir());
            if !exists(&path) {
                errors.push(Problem {
                    code: code::SLICE_NOT_IN_TREE,
                    text: format!("slice {slice} is not in the commit tree ({path})"),
                });
            }
        }
    }
    errors
}

/// Причины отказа по форме темы — ровно то, что забирает себе делегированная
/// команда проекта: тип, области, точка в конце, предел длины и пустая строка
/// после темы. `after` — строка за темой, если она есть.
fn subject_problems(
    subject: &str,
    after: Option<&str>,
    scopes: &[String],
    config: &Config,
    errors: &mut Vec<Problem>,
) {
    // Revert "…" проверяется как тема, которую он отменяет (работа
    // w-revert-subject): обёртка git не мешает форме.
    let unwrapped = unwrap_revert(subject);
    let checked = unwrapped.as_str();
    match parse_subject(checked) {
        Some((kind, subject_scopes, summary)) => {
            if !config.commit_types.iter().any(|known| known == kind) {
                errors.push(Problem {
                    code: code::TYPE_NOT_IN_SET,
                    text: format!(
                        "type [{kind}] is not in the set: {}",
                        config.commit_types.join(" ")
                    ),
                });
            }
            for scope in subject_scopes.split(',') {
                if !scopes.iter().any(|known| known == scope) {
                    errors.push(Problem {
                        code: code::SCOPE_NOT_AXIS,
                        text: format!(
                            "scope ({scope}) is not a subsystem axis value: {}",
                            scopes.join(" ")
                        ),
                    });
                }
            }
            if summary.ends_with('.') {
                errors.push(Problem {
                    code: code::SUBJECT_PERIOD,
                    text: "subject ends with a period".to_owned(),
                });
            }
            let length = checked.chars().count();
            if length > config.subject_limit {
                errors.push(Problem {
                    code: code::SUBJECT_TOO_LONG,
                    text: format!(
                        "subject is longer than {} characters ({length})",
                        config.subject_limit
                    ),
                });
            }
        }
        None => errors.push(Problem {
            code: code::SUBJECT_FORM,
            text: format!("subject is not in the form [TYPE](scope): summary — `{subject}`"),
        }),
    }

    if after.is_some_and(|line| !line.is_empty()) {
        errors.push(Problem {
            code: code::SUBJECT_BLANK_LINE,
            text: "a blank line must follow the subject".to_owned(),
        });
    }
}

/// Идентификаторы из трейлеров `key`; трейлер не по форме добавляет причину.
fn trailer_ids<'a>(
    text: &'a str,
    key: &str,
    prefix: char,
    errors: &mut Vec<Problem>,
) -> Vec<&'a str> {
    let lines: Vec<&str> = text.lines().filter(|line| line.starts_with(key)).collect();
    if lines
        .iter()
        .any(|line| trailer_id(line, key, prefix).is_none())
    {
        let name = key.trim_end_matches(':');
        errors.push(Problem {
            code: code::TRAILER_FORM_INVALID,
            text: format!("trailer {name} is not in the form {prefix}-slug"),
        });
    }
    lines
        .iter()
        .filter_map(|line| trailer_id(line, key, prefix))
        .collect()
}

/// Обёртка git-отмены `Revert "…"` и вложенные обёртки снимаются: проверяется
/// внутренняя тема — та, которую отменяет этот коммит (работа w-revert-subject).
fn unwrap_revert(subject: &str) -> String {
    let mut current = subject.trim().to_owned();
    while let Some(rest) = current
        .strip_prefix("Revert \"")
        .and_then(|rest| rest.strip_suffix('"'))
    {
        rest.replace("\\\"", "\"").trim().clone_into(&mut current);
    }
    current
}

/// Тип, области и суть темы `[ТИП](область): суть`; `None` — тема не по форме.
fn parse_subject(subject: &str) -> Option<(&str, &str, &str)> {
    let rest = subject.strip_prefix('[')?;
    let (kind, rest) = rest.split_once(']')?;
    if kind.is_empty() || !kind.bytes().all(|b| b.is_ascii_uppercase()) {
        return None;
    }
    let (scopes, rest) = rest.strip_prefix('(')?.split_once(')')?;
    let scope_byte = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b',';
    if scopes.is_empty() || !scopes.bytes().all(scope_byte) {
        return None;
    }
    let summary = rest.strip_prefix(": ")?;
    if summary.is_empty() {
        return None;
    }
    Some((kind, scopes, summary))
}

/// Идентификатор из строки трейлера — ровно `<ключ> <префикс>NNNN`.
fn trailer_id<'a>(line: &'a str, key: &str, prefix: char) -> Option<&'a str> {
    let id = line.strip_prefix(key)?.strip_prefix(' ')?;
    let rest = id.strip_prefix(prefix)?;
    (rest.starts_with('-') && rest.len() > 1).then_some(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Строки трейлеров и формат `git log` строятся из констант и дают прежний текст.
    #[test]
    fn the_trailer_lines_and_the_log_format_keep_their_text() {
        assert_eq!(work_line("w-1"), "Dacc-Work: w-1");
        assert_eq!(slice_line("s-1"), "Dacc-Slice: s-1");
        assert_eq!(
            work_log_format(),
            "--format=%H %(trailers:key=Dacc-Work,valueonly,separator=%x20) %(trailers:key=Slipway-Work,valueonly,separator=%x20)"
        );
    }

    fn scopes() -> Vec<String> {
        vec!["knowledge".to_owned(), "cli".to_owned()]
    }

    fn planned(path: &str) -> bool {
        path == "doc/work/w-001.rs" || path == "doc/slice/s-001.rs"
    }

    /// Обёртка `Revert "…"` снимается до внутренней темы, включая вложенные
    /// обёртки и экранированные кавычки (работа w-revert-subject).
    #[test]
    fn revert_unwraps_to_the_subject_it_reverts() {
        assert_eq!(
            unwrap_revert("Revert \"[FIX](cli): починка\""),
            "[FIX](cli): починка"
        );
        assert_eq!(
            unwrap_revert("Revert \"Revert \"[FEAT](work): изменение\"\""),
            "[FEAT](work): изменение"
        );
        assert_eq!(
            unwrap_revert("Revert \"Revert \\\"[FEAT](work): изменение\\\"\""),
            "[FEAT](work): изменение"
        );
        assert_eq!(unwrap_revert("[FIX](cli): починка"), "[FIX](cli): починка");
    }

    #[test]
    fn taxonomy_values_become_scopes() {
        let text = "// Subsystem — ось подсистем\ndacc_core::declare_taxonomy! {\n    Subsystem => [Knowledge, Cli],\n    Team => [Core],\n}\n";
        assert_eq!(subsystem_scopes(text), ["knowledge", "cli"]);
        assert!(subsystem_scopes("Team => [Core]").is_empty());
    }

    #[test]
    fn well_formed_messages_pass() {
        for message in [
            "[FEAT](cli,knowledge): суть\n\nтело\n\nDacc-Work: w-001\n",
            "[PLAN](cli): закрыт срез s-001\n\nDacc-Slice: s-001\n",
        ] {
            assert_eq!(
                problems(message, &scopes(), Some(&planned), &Config::default()),
                Vec::<Problem>::new(),
                "{message}"
            );
        }
    }

    #[test]
    fn each_rule_names_its_violation() {
        let long = format!("[FEAT](cli): {}\n\nDacc-Work: w-001", "я".repeat(70));
        let cases = [
            (
                "суть без типа\n\nDacc-Work: w-001",
                "subject is not in the form",
            ),
            ("[FEATURE](cli): суть\n\nDacc-Work: w-001", "type [FEATURE]"),
            ("[FEAT](wal): суть\n\nDacc-Work: w-001", "scope (wal)"),
            (
                "[FEAT](cli,,knowledge): суть\n\nDacc-Work: w-001",
                "scope ()",
            ),
            (
                "[FEAT](cli): суть.\n\nDacc-Work: w-001",
                "subject ends with a period",
            ),
            // Тринадцать символов «[FEAT](cli): » и семьдесят «я».
            (long.as_str(), "subject is longer than 72 characters (83)"),
            (
                "[FEAT](cli): суть\nтело\n\nDacc-Work: w-001",
                "a blank line must follow the subject",
            ),
            (
                "[FEAT](cli): суть\n\nDacc-Work: 1",
                "is not in the form w-slug",
            ),
            (
                "[FEAT](cli): суть\n\nDacc-Work: w00012",
                "is not in the form w-slug",
            ),
            (
                "[FEAT](cli): суть",
                "no Dacc-Work: w-slug or Dacc-Slice: s-slug trailer",
            ),
            (
                "[FEAT](cli): суть\n\nDacc-Work: w-0099",
                "work w-0099 is not in the commit tree",
            ),
            (
                "[PLAN](cli): закрыт срез\n\nDacc-Slice: 7",
                "trailer Dacc-Slice is not in the form s-slug",
            ),
            (
                "[PLAN](cli): закрыт срез\n\nDacc-Slice: s-0099",
                "slice s-0099 is not in the commit tree",
            ),
        ];
        for (message, expected) in cases {
            let found = problems(message, &scopes(), Some(&planned), &Config::default());
            assert!(
                found.iter().any(|problem| problem.text.contains(expected)),
                "«{message}»: ожидалось «{expected}», получено {found:?}"
            );
        }
    }

    #[test]
    fn form_only_does_not_look_for_work() {
        let message = "[FEAT](cli): суть\n\nDacc-Work: w-0099";
        assert!(problems(message, &scopes(), None, &Config::default()).is_empty());
    }

    /// Чужая раскладка: свой набор типов, свой предел темы и свой корень
    /// реестра (решение 20).
    #[test]
    fn configured_rules_replace_the_defaults() {
        let config = Config {
            doc: "docs/registry".to_owned(),
            commit_types: vec!["FEAT".to_owned(), "CHANGE".to_owned()],
            subject_limit: 90,
            ..Config::default()
        };
        // Пятнадцать символов «[CHANGE](cli): » и семьдесят «я»: больше прежних
        // семидесяти двух и меньше настроенных девяноста.
        let long = format!("[CHANGE](cli): {}\n\nDacc-Work: w-001", "я".repeat(70));
        assert_eq!(
            problems(&long, &scopes(), None, &config),
            Vec::<Problem>::new()
        );
        assert!(
            problems(&long, &scopes(), None, &Config::default())
                .iter()
                .any(|problem| problem.text.contains("longer than 72 characters (85)")),
            "прежний предел не применён к контрольному сообщению"
        );

        let refused = problems(
            "[FIX](cli): суть\n\nDacc-Work: w-001",
            &scopes(),
            None,
            &config,
        );
        assert!(
            refused
                .iter()
                .any(|problem| problem.text == "type [FIX] is not in the set: FEAT CHANGE"),
            "{refused:?}"
        );

        let planned = |path: &str| path == "docs/registry/work/w-001.rs";
        let message = "[FEAT](cli): суть\n\nDacc-Work: w-002";
        let missing = problems(message, &scopes(), Some(&planned), &config);
        assert!(
            missing
                .iter()
                .any(|problem| problem.text.contains("docs/registry/work/w-002.rs")),
            "{missing:?}"
        );
        let message = "[FEAT](cli): суть\n\nDacc-Work: w-001";
        assert!(problems(message, &scopes(), Some(&planned), &config).is_empty());
    }

    /// Делегированная проверка формы (решение 20): тему забирает команда
    /// проекта, а трейлер основания и наличие работы в дереве остаются за
    /// DACC. Значений оси подсистем при этом может не быть вовсе.
    #[test]
    fn a_delegated_form_leaves_the_basis_to_dacc() {
        let config = Config {
            message_command: Some(vec!["true".to_owned()]),
            ..Config::default()
        };
        // Тема, невозможная по правилам DACC: свой тип, своя область, длина
        // больше предела, точка в конце и тело сразу за темой.
        let subject = format!("CHANGE: {}.", "и".repeat(80));
        let accepted = format!("{subject}\nтело\n\nDacc-Work: w-001\n");
        assert_eq!(
            problems(&accepted, &[], Some(&planned), &config),
            Vec::<Problem>::new()
        );
        // Без делегирования та же тема отвергается — контроль на то, что дело в
        // настройке, а не в самой теме.
        assert!(!problems(&accepted, &[], Some(&planned), &Config::default()).is_empty());

        for (message, expected) in [
            (
                format!("{subject}\n"),
                "no Dacc-Work: w-slug or Dacc-Slice: s-slug trailer",
            ),
            (
                format!("{subject}\n\nDacc-Work: 7\n"),
                "trailer Dacc-Work is not in the form w-slug",
            ),
            (
                format!("{subject}\n\nDacc-Work: w-0099\n"),
                "work w-0099 is not in the commit tree",
            ),
        ] {
            let found = problems(&message, &[], Some(&planned), &config);
            assert!(
                found.iter().any(|problem| problem.text.contains(expected)),
                "«{message}»: ожидалось «{expected}», получено {found:?}"
            );
        }
    }

    #[test]
    fn comment_lines_are_not_the_subject() {
        let message = "# комментарий git\n[FEAT](cli): суть\n\nDacc-Work: w-001";
        assert!(problems(message, &scopes(), Some(&planned), &Config::default()).is_empty());
    }
}
