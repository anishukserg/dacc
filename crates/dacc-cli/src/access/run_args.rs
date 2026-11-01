//! Разбор аргументов `cargo dacc run <глагол> [аргументы cargo] [--format json]`
//! (решение 73, работа w-dacc-run). Глагол — из закрытого списка; до первого
//! `--` отказывают аргументы, меняющие, что исполняется или как читается вывод;
//! после `--` аргументы идут тестовому бинарю или clippy как есть и не
//! проверяются. `--format` до первого `--` — флаг самой команды и в cargo не
//! идёт: у cargo test, clippy, check, build и doc такого флага нет, а `--format`
//! тестового бинаря (`-- --format terse`) стоит после `--` и принадлежит ему.

use crate::code;
use crate::format::{self, Format};
use crate::work::{usage, Refusal};
use std::ffi::OsString;

/// Закрытый список глаголов cargo, которые раннер запускает. Произвольная
/// команда — отказ: таблица команд проекта расширяла бы права, а агент может её
/// править (решение 73).
pub(super) const VERBS: [&str; 5] = ["test", "clippy", "check", "build", "doc"];

/// Разобранный вызов: что запускать и как отвечать.
pub(super) struct Plan {
    pub(super) verb: &'static str,
    pub(super) format: Format,
    /// Аргументы cargo после глагола как есть, без `--format` команды; сюда же
    /// входят первый `--` и всё после него.
    pub(super) cargo_args: Vec<OsString>,
    /// Манифест, названный пользователем: он нужен и `cargo metadata`, чтобы
    /// каталог сборки был того же дерева, что и прогон.
    pub(super) manifest: Option<OsString>,
}

pub(super) fn parse(args: &[OsString], form: &str) -> Result<Plan, Refusal> {
    let mut format = Format::Text;
    let mut verb = None;
    let mut cargo_args = Vec::new();
    let mut manifest = None;
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let text = word.to_string_lossy();
        if text == "--" {
            cargo_args.push(word.clone());
            cargo_args.extend(words.by_ref().cloned());
            break;
        }
        if text == "--format" {
            format = format_value(words.next())?;
            continue;
        }
        if verb.is_none() {
            verb = Some(verb_of(&text)?);
            continue;
        }
        refuse_argument(&text)?;
        if text == "--manifest-path" {
            cargo_args.push(word.clone());
            if let Some(value) = words.next() {
                manifest = Some(value.clone());
                cargo_args.push(value.clone());
            }
            continue;
        }
        if let Some(value) = text.strip_prefix("--manifest-path=") {
            manifest = Some(OsString::from(value));
        }
        cargo_args.push(word.clone());
    }
    let verb = verb.ok_or_else(|| usage(code::USAGE, form.to_owned()))?;
    Ok(Plan {
        verb,
        format,
        cargo_args,
        manifest,
    })
}

/// Глагол из закрытого списка либо отказ, называющий разрешённые.
#[dacc_derive::doc_anchor(id = "run-verbs-closed-list")]
fn verb_of(word: &str) -> Result<&'static str, Refusal> {
    VERBS
        .iter()
        .copied()
        .find(|verb| *verb == word)
        .ok_or_else(|| {
            usage(
                code::RUN_VERB_REFUSED,
                format!(
                    "run: `{word}` is not a verb the runner starts; allowed: {}",
                    VERBS.join(", ")
                ),
            )
        })
}

/// Значение `--format` команды: как у соседних, xml — только у map и where.
fn format_value(value: Option<&OsString>) -> Result<Format, Refusal> {
    let Some(value) = value else {
        return Err(usage(
            code::FORMAT_CHOICE,
            "--format needs `json`, `text` or `xml`",
        ));
    };
    match format::parse(&value.to_string_lossy()) {
        Ok(Format::Xml) => Err(usage(
            code::FORMAT_CHOICE,
            "xml is supported by map and where",
        )),
        Ok(format) => Ok(format),
        Err(problem) => Err(usage(code::FORMAT_CHOICE, problem)),
    }
}

/// Отказ аргументу до `--`, который меняет, что исполняется или как читается
/// вывод: конфигурация cargo, нестабильные флаги, свой формат сообщений.
fn refuse_argument(word: &str) -> Result<(), Refusal> {
    let reason = if word == "--config" || word.starts_with("--config=") {
        "overrides the cargo configuration of the tree"
    } else if word == "--message-format" || word.starts_with("--message-format=") {
        "changes the message format, which the runner fixes to json so the log can be read"
    } else if unstable_flag(word) {
        "enables unstable cargo flags"
    } else if word == "--fix" {
        "rewrites the sources of the tree, which may include the registry crate"
    } else if word == "--open" {
        "starts a program (a browser) outside the run"
    } else {
        return Ok(());
    };
    Err(usage(
        code::RUN_ARG_REFUSED,
        format!("run: {word} {reason}; arguments for the test binary or clippy go after --"),
    ))
}

/// `-Z` в слове из коротких флагов: `-Zfoo`, `-qZ`, `-vvZ`. Короткий флаг со
/// значением (`-p`, `-F`, `-j`, `-C`) закрывает слово: остаток — его значение,
/// и `-pZebra` — пакет, а не нестабильный флаг.
fn unstable_flag(word: &str) -> bool {
    let Some(cluster) = word.strip_prefix('-').filter(|rest| !rest.starts_with('-')) else {
        return false;
    };
    for flag in cluster.chars() {
        match flag {
            'Z' => return true,
            'p' | 'F' | 'j' | 'C' => return false,
            _ => {}
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(list: &[&str]) -> Vec<OsString> {
        list.iter().map(OsString::from).collect()
    }

    #[test]
    fn short_flag_clusters_are_read_up_to_a_flag_with_a_value() {
        for word in ["-Z", "-Zfoo", "-qZ", "-vvZ", "-qZhelp"] {
            assert!(unstable_flag(word), "{word}");
        }
        for word in [
            "-p", "-pZebra", "-j2", "-qpZ", "-q", "-", "--Z", "--zebra", "Z",
        ] {
            assert!(!unstable_flag(word), "{word}");
        }
    }

    #[test]
    fn the_plan_keeps_the_arguments_in_order_and_drops_only_the_format() {
        let plan = parse(
            &words(&[
                "test", "-p", "a", "--format", "json", "--", "--format", "terse",
            ]),
            "run",
        )
        .expect("разбор");
        assert_eq!(plan.verb, "test");
        assert_eq!(plan.format, Format::Json);
        assert_eq!(
            plan.cargo_args,
            words(&["-p", "a", "--", "--format", "terse"])
        );
        assert_eq!(plan.manifest, None);
    }

    #[test]
    fn the_manifest_path_is_taken_in_both_forms() {
        for list in [
            ["check", "--manifest-path", "x/Cargo.toml"],
            ["check", "--manifest-path=x/Cargo.toml", "-q"],
        ] {
            let plan = parse(&words(&list), "run").expect("разбор");
            assert_eq!(plan.manifest, Some(OsString::from("x/Cargo.toml")));
        }
    }

    #[test]
    fn the_verb_is_the_first_word_and_a_list_member() {
        for list in [
            &["Test"][..],
            &["test "],
            &["-p", "test"],
            &["--", "test"],
            &[],
        ] {
            assert!(parse(&words(list), "run").is_err(), "{list:?}");
        }
        for verb in VERBS {
            assert!(parse(&words(&[verb]), "run").is_ok(), "{verb}");
        }
    }
}
