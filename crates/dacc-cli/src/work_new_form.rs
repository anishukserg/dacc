//! Форма записи и ответа `work new` (решение 75, работа w-project-init;
//! ответ — работа w-1-1-0-divergence-note).
//!
//! Реестр на одном фасаде `dacc` пишет записи `dacc::work!` и `use dacc::{…}`, реестр с крейтами
//! слоёв — `dacc_work::work!` и `use dacc_core::{…}`. Запись не той формы не собирается, поэтому
//! форму выбирает манифест реестра, прочитанный построчно, без разбора TOML: есть зависимость
//! `dacc-work` — прямая; иначе есть `dacc` — фасад; иначе прямая, как было до решения 75.

use crate::config::Config;
use crate::format::Format;
use std::fs;
use std::path::Path;

/// Форма записи реестра.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Form {
    /// Крейты слоёв: `dacc_work::work!`, `use dacc_core::{…}`.
    Direct,
    /// Один фасад: `dacc::work!`, `use dacc::{…}`.
    Facade,
}

impl Form {
    /// Форма реестра в корне `root`: по его манифесту. Нет манифеста или он не читается — прямая:
    /// так реестр без манифеста в дереве (проект, которому он не нужен) писал всегда.
    pub(crate) fn read(root: &Path, config: &Config) -> Form {
        fs::read_to_string(root.join(config.doc_manifest()))
            .map_or(Form::Direct, |text| Form::of_manifest(&text))
    }

    /// Форма по тексту манифеста реестра.
    pub(crate) fn of_manifest(manifest: &str) -> Form {
        if depends_on(manifest, "dacc-work") || !depends_on(manifest, "dacc") {
            Form::Direct
        } else {
            Form::Facade
        }
    }

    /// Путь макроса записи работы.
    pub(crate) fn work_macro(self) -> &'static str {
        match self {
            Form::Direct => "dacc_work::work!",
            Form::Facade => "dacc::work!",
        }
    }

    /// Строки `use` записи после общей первой и пустая строка за ними; у расследования больше имён.
    pub(crate) fn imports(self, inquiry: bool) -> &'static str {
        match (self, inquiry) {
            (Form::Direct, true) => {
                "use dacc_core::{taxon, BlastRadius, NonEmptyStr};\nuse dacc_work::{InquiryOutcome, WorkOrigin};\nuse std::num::NonZeroU16;\n\n"
            }
            (Form::Direct, false) => {
                "use dacc_core::{taxon, BlastRadius, NonEmptyStr};\nuse dacc_work::WorkOrigin;\n\n"
            }
            (Form::Facade, true) => {
                "use dacc::{taxon, BlastRadius, InquiryOutcome, NonEmptyStr, WorkOrigin};\nuse std::num::NonZeroU16;\n\n"
            }
            (Form::Facade, false) => "use dacc::{taxon, BlastRadius, NonEmptyStr, WorkOrigin};\n\n",
        }
    }
}

/// Примечание к происхождению Divergence (решение 63, работа
/// w-1-1-0-divergence-note): правило выбора Defect/Divergence живёт в шаге
/// перехода u-1-0-0-defect-origin, который читается один раз — во время
/// миграции, — а выбор Divergence отказом не является и подсказки по коду
/// отказа не имеет, поэтому критерий называется в ответе успешной команды:
/// пилот B дважды за неделю завёл limitation! с работой Divergence для чистых
/// дефектов и обе починил в тот же день, оставив постоянные записи.
pub(crate) fn divergence_note(rfc: &str, limitation: &str) -> String {
    format!(
        "note: this work declares the limitation {limitation} of {rfc}. Divergence is for a known limitation the project wants listed; to fix a defect, create the work with --origin defect --rfc <rfc-slug> --violated <the broken promise> instead (u-1-0-0-defect-origin): limitation! is for limitations you want to list, not the price of every fix"
    )
}

/// Ответ `work new` в форме вывода: текст — строкой WORK NEW и примечанием к
/// Divergence, json — полями work и note объекта dacc-outcome без текстовых
/// строк, чтобы машинный ответ оставался одним разборным объектом.
pub(crate) fn answer(id: &str, path: &Path, note: Option<&str>, format: Format) {
    match format {
        Format::Text => {
            println!("WORK NEW {id} {}", path.display());
            if let Some(note) = note {
                println!("{note}");
            }
        }
        Format::Json => {
            crate::outcome::data(
                "work",
                format!(
                    "{{\"id\": {}, \"path\": {}}}",
                    crate::format::string(id),
                    crate::format::string(path.to_str().unwrap_or_default())
                ),
            );
            if let Some(note) = note {
                crate::outcome::data("note", crate::format::string(note));
            }
        }
        Format::Xml => {}
    }
}

/// Объявлена ли в манифесте зависимость `name` в разделе `[dependencies]`: ключом `name = …`,
/// `name.workspace = …` или таблицей `[dependencies.name]`. Построчно: комментарий, ключ с общим
/// началом (`dacc-core` для `dacc`) и раздел `[build-dependencies]` зависимостью не считаются.
/// Многострочное значение, чья строка выглядит как ключ, читается как ключ: разбора TOML нет.
fn depends_on(manifest: &str, name: &str) -> bool {
    let mut in_dependencies = false;
    for line in manifest.lines() {
        let line = line.trim();
        if let Some(header) = line.strip_prefix('[') {
            if header.starts_with('[') {
                in_dependencies = false;
                continue;
            }
            let header = header.split(']').next().unwrap_or_default();
            let header: String = header.chars().filter(|c| !c.is_whitespace()).collect();
            in_dependencies = header == "dependencies";
            if header.strip_prefix("dependencies.") == Some(name) {
                return true;
            }
            continue;
        }
        if !in_dependencies {
            continue;
        }
        let key: String = line
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
            .collect();
        let rest = line[key.len()..].trim_start();
        if key == name && (rest.starts_with('=') || rest.starts_with('.')) {
            return true;
        }
    }
    false
}

/// Строковый литерал Rust в двойных кавычках, с экранированием.
pub(crate) fn rust_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Зависимость читается ключом и таблицей; упоминание — нет.
    #[test]
    fn a_dependency_is_a_key_or_a_table_in_the_dependencies_section() {
        let yes = [
            "[dependencies]\ndacc = \"1\"\n",
            "[dependencies]\n dacc  =  { version = \"1\" }\n",
            "[dependencies]\ndacc.workspace = true\n",
            "[dependencies.dacc]\nversion = \"1\"\n",
            "[ dependencies . dacc ]\nversion = \"1\"\n",
        ];
        for manifest in yes {
            assert!(depends_on(manifest, "dacc"), "{manifest}");
        }
        let no = [
            "[dependencies]\n# dacc = \"1\"\n",
            "[dependencies]\ndacc-core = \"1\"\ndaccx = \"1\"\n",
            "[build-dependencies]\ndacc = \"1\"\n",
            "[package]\nname = \"dacc\"\n",
            "[[bin]]\ndacc = \"1\"\n",
            "[dependencies.dacc-core]\nversion = \"1\"\n",
            "",
        ];
        for manifest in no {
            assert!(!depends_on(manifest, "dacc"), "{manifest}");
        }
    }

    /// Порядок решения: `dacc-work` перекрывает `dacc`; ни одной — прямая.
    #[test]
    fn the_form_follows_the_dependencies() {
        let of = Form::of_manifest;
        assert_eq!(of("[dependencies]\ndacc = \"1\"\n"), Form::Facade);
        assert_eq!(of("[dependencies]\ndacc-work = \"1\"\n"), Form::Direct);
        assert_eq!(
            of("[dependencies]\ndacc = \"1\"\ndacc-work = \"1\"\n"),
            Form::Direct
        );
        assert_eq!(of("[dependencies]\nchrono = \"0.4\"\n"), Form::Direct);
        assert_eq!(of(""), Form::Direct);
    }
}
