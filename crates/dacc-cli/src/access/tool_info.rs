//! `cargo dacc version` и `cargo dacc --version` (работа w-trial-refusals): версия инструмента и,
//! если дерево закрепляет `dacc-work`, его версия и отношение к инструменту. Вопрос о версии не
//! должен падать, поэтому отказ сверки дерева входит в ответ его текстом, а код выхода остаётся
//! нулевым. Команда читает один `Cargo.lock` и работает вне репозитория.
//!
//! Первая строка — `cargo-dacc <версия>` из [`version::tool_version`], единственного источника
//! версии. Вторая есть, только когда в дереве есть закрепление: версия `dacc-work` и одно из
//! отношений — версии равны, дерево старше инструмента (порождённое ведёт закрепление), сверка
//! отказала (текст отказа тот, что у команд записи), закрепление не версия вида
//! `major.minor.patch` и сравнить нечего.

use super::form::json_string;
use super::report::reject_extra;
use super::scan_args;
use super::upgrade_source::tree_root;
use crate::format::Format;
use crate::version::{self, Relation};
use crate::work::{usage, Refusal};
use crate::{code, outcome};
use std::ffi::OsString;

const USAGE: &str = "version [--format json]";

/// Что добавляет к ответу порождённое файлов старого дерева.
const FOLLOWS: &str = "the generated files follow the pinned version";

/// Отношение закрепления дерева к инструменту.
enum Rel {
    Same,
    Older,
    Refused(String),
    /// Одна из версий не `major.minor.patch`: меры нет, отказа нет.
    Unreadable,
}

impl Rel {
    fn of(tool: &str, pin: &str) -> Rel {
        match version::relate(tool, pin) {
            Relation::Refused(text) => Rel::Refused(text),
            Relation::TreeOlder => Rel::Older,
            Relation::Same
                if version::parse_version(tool).is_some()
                    && version::parse_version(pin).is_some() =>
            {
                Rel::Same
            }
            Relation::Same => Rel::Unreadable,
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Rel::Same => "same",
            Rel::Older => "older",
            Rel::Refused(_) => "refused",
            Rel::Unreadable => "unreadable",
        }
    }

    /// Пояснение отношения: порождённое при «старше», текст отказа при отказе.
    fn note(&self) -> Option<&str> {
        match self {
            Rel::Older => Some(FOLLOWS),
            Rel::Refused(text) => Some(text),
            Rel::Same | Rel::Unreadable => None,
        }
    }

    fn phrase(&self) -> String {
        match self {
            Rel::Same => "the same as the tool".to_owned(),
            Rel::Older => format!("older than the tool; {FOLLOWS}"),
            Rel::Refused(text) => format!("refused: {text}"),
            Rel::Unreadable => {
                "not comparable with the tool: it is not a major.minor.patch version".to_owned()
            }
        }
    }
}

/// `cargo dacc version [--format json]` и его синоним `--version`.
pub(super) fn run(args: &[OsString]) -> Result<u8, Refusal> {
    let scan = scan_args(args, USAGE)?;
    reject_extra(&scan, USAGE)?;
    if scan.format == Format::Xml {
        return Err(usage(
            code::FORMAT_CHOICE,
            "xml is supported by map and where",
        ));
    }
    let tool = version::tool_version();
    let pin = version::tree_version(&tree_root()).map(|pin| {
        let rel = Rel::of(&tool, &pin);
        (pin, rel)
    });
    match scan.format {
        Format::Json => {
            let tree = pin.as_ref().map_or_else(
                || "null".to_owned(),
                |(pin, rel)| {
                    format!(
                        "{{\"pin\": {}, \"relation\": {}, \"note\": {}}}",
                        json_string(pin),
                        json_string(rel.name()),
                        outcome::optional(rel.note())
                    )
                },
            );
            println!(
                "{{\"schema\": \"dacc-version\", \"tool\": {}, \"tree\": {tree}}}",
                json_string(&tool)
            );
        }
        _ => {
            println!("cargo-dacc {tool}");
            if let Some((pin, rel)) = &pin {
                println!("dacc-work {pin} pinned by the tree: {}", rel.phrase());
            }
        }
    }
    Ok(0)
}
