//! Исследование не добавляет код (инвариант i-investigation-no-code).
//!
//! Коммит, все трейлеры `Dacc-Work` которого называют работы происхождения
//! `WorkOrigin::Inquiry`, меняет только каталог реестра (`config.doc`) и
//! Markdown (`*.md`: проекции сайта, заметки исследования). Любой другой путь —
//! отказ `inquiry-lands-code`. Коммит хотя бы с одной работой другого
//! происхождения и коммит без трейлеров работы (только `Dacc-Slice`) правило не
//! затрагивает.
//!
//! Правило одно на оба пути: хук commit-msg смотрит пути индекса коммита,
//! который создаётся, а `msg-check --range` — пути каждого коммита диапазона.
//! Происхождение работы читается из записи в дереве того же коммита.
//!
//! Правило не судит историю задним числом: в диапазоне оно применяется к
//! коммиту, чей Cargo.lock закрепляет dacc-work версии не ниже 0.7.0 (запись
//! обновления u-0-7-0-inquiry-no-code). Нет Cargo.lock, записи dacc-work или
//! версия не читается — правило применяется. Коммит, который создаётся, всегда
//! делается текущим инструментом, и для него правило действует без условий.

use crate::code;
use crate::config::Config;
use crate::git;
use crate::message::Problem;
use crate::record::{field_value, flat, record_fields};
use crate::version::lock_version;
use std::path::Path;

/// Версия dacc-work, с которой правило судит коммиты диапазона.
const ENFORCED_FROM: (u64, u64, u64) = (0, 7, 0);

/// Сколько нарушающих путей называть в тексте отказа.
const NAMED_PATHS: usize = 5;

/// Ключ трейлера основания — единица работы.
const WORK_TRAILER: &str = "Dacc-Work:";

/// Отказ коммита-исследования, который меняет код.
///
/// `tree` — дерево проверки: пустая строка — индекс (коммит создаётся),
/// иначе ревизия коммита диапазона. `Err` — пути или записи нечем прочитать:
/// гарантия не молчит там, где не может проверить.
pub fn problem(
    dir: &Path,
    tree: &str,
    config: &Config,
    text: &str,
) -> Result<Option<Problem>, String> {
    if !tree.is_empty() && pins_older_tool(dir, tree) {
        return Ok(None);
    }
    let works: Vec<&str> = text
        .lines()
        .filter_map(|line| line.strip_prefix(WORK_TRAILER))
        .map(str::trim)
        .collect();
    if works.is_empty() || !works.iter().all(|work| is_inquiry(dir, tree, config, work)) {
        return Ok(None);
    }
    let offending: Vec<String> = changed_paths(dir, tree)?
        .into_iter()
        .filter(|path| !allowed(path, &config.doc))
        .collect();
    if offending.is_empty() {
        return Ok(None);
    }
    let more = offending.len().saturating_sub(NAMED_PATHS);
    let mut named = offending
        .iter()
        .take(NAMED_PATHS)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    if more > 0 {
        named.push_str(&format!(" and {more} more"));
    }
    Ok(Some(Problem {
        code: code::INQUIRY_LANDS_CODE,
        text: format!(
            "inquiry {} adds no code, yet the commit changes {named}; only {}/ and *.md may change (invariant i-investigation-no-code)",
            works.join(", "),
            config.doc
        ),
    }))
}

/// Дерево коммита закрепляет dacc-work ниже 0.7.0: коммит сделан до правила.
/// Нет Cargo.lock, записи или читаемой версии — не старше: правило применяется.
fn pins_older_tool(dir: &Path, commit: &str) -> bool {
    git::read(dir, &["show", &format!("{commit}:Cargo.lock")])
        .and_then(|lock| lock_version(&lock))
        .and_then(|version| parse_version(&version))
        .is_some_and(|version| version < ENFORCED_FROM)
}

/// `major.minor.patch`; суффикс пререлиза и сборки отбрасывается.
fn parse_version(version: &str) -> Option<(u64, u64, u64)> {
    let core = version.split(['-', '+']).next()?;
    let mut parts = core.split('.').map(|part| part.parse::<u64>().ok());
    let version = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(version)
}

/// Путь, который коммиту-исследованию можно менять: реестр или Markdown.
fn allowed(path: &str, doc: &str) -> bool {
    path.strip_prefix(doc)
        .is_some_and(|rest| rest.starts_with('/'))
        || path.ends_with(".md")
}

/// Работа `work` в дереве `tree` имеет происхождение Inquiry. Записи нет или
/// её не прочитать — работа не исследование: об отсутствии работы в дереве
/// говорит проверка основания, а не это правило.
fn is_inquiry(dir: &Path, tree: &str, config: &Config, work: &str) -> bool {
    let spec = format!("{tree}:{}/{work}.rs", config.work_dir());
    git::read(dir, &["show", &spec]).is_some_and(|text| origin_is_inquiry(&text))
}

/// Происхождение записи — `WorkOrigin::Inquiry { … }`: имя читается до
/// первой фигурной скобки, чтобы текст вопроса не менял вердикт.
fn origin_is_inquiry(record: &str) -> bool {
    let fields = record_fields(record);
    field_value(&fields, "origin").is_some_and(|value| {
        let value = flat(value);
        let name = value.split('{').next().unwrap_or("");
        name.ends_with("WorkOrigin::Inquiry")
    })
}

/// Пути, которые меняет коммит: для индекса — против HEAD (пустое дерево до
/// первого коммита), для коммита — против его родителя; корневой коммит
/// сравнивается с пустым деревом, слияние пути не называет.
fn changed_paths(dir: &Path, tree: &str) -> Result<Vec<String>, String> {
    let mut cmd = git::command(dir);
    if tree.is_empty() {
        cmd.args(["diff", "--cached", "--name-only", "--no-renames", "-z"]);
    } else {
        cmd.args([
            "diff-tree",
            "--no-commit-id",
            "--name-only",
            "--no-renames",
            "--root",
            "-r",
            "-z",
            tree,
        ]);
    }
    let out = cmd
        .output()
        .map_err(|error| format!("git did not start: {error}"))?;
    if !out.status.success() {
        return Err(format!(
            "changed paths of {} cannot be read",
            if tree.is_empty() { "the index" } else { tree }
        ));
    }
    Ok(out
        .stdout
        .split(|&byte| byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Реестр и Markdown разрешены; соседний каталог с тем же префиксом имени
    /// и код — нет.
    #[test]
    fn allowed_is_registry_or_markdown() {
        assert!(allowed("doc/work/w-x.rs", "doc"));
        assert!(allowed("site/src/page.md", "doc"));
        assert!(allowed("README.md", "doc"));
        assert!(!allowed("docs/x.rs", "doc"));
        assert!(!allowed("doc.rs", "doc"));
        assert!(!allowed("crates/x/src/lib.rs", "doc"));
        assert!(allowed("a/registry/work/w.rs", "a/registry"));
    }

    /// Версия сравнивается по числам, суффикс отбрасывается.
    #[test]
    fn version_is_compared_semantically() {
        assert_eq!(parse_version("0.7.0-dev"), Some((0, 7, 0)));
        assert_eq!(parse_version("0.10.2"), Some((0, 10, 2)));
        assert!(parse_version("0.10.0") > parse_version("0.9.9"));
        assert_eq!(parse_version("0.7"), None);
        assert_eq!(parse_version("x.y.z"), None);
    }

    /// Происхождение читается по имени, а не по тексту вопроса.
    #[test]
    fn origin_is_read_by_name() {
        let inquiry = "work!(\"w\",\n    origin: WorkOrigin::Inquiry { question: NonEmptyStr::new(\"про Decision\"), produces: InquiryOutcome::Adr },\n);";
        let decision =
            "work!(\"w\",\n    origin: WorkOrigin::Decision { adr: crate::adr::a_inquiry },\n);";
        assert!(origin_is_inquiry(inquiry));
        assert!(!origin_is_inquiry(decision));
        assert!(!origin_is_inquiry("work!(\"w\")"));
    }
}
