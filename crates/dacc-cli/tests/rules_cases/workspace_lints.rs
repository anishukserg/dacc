//! Запреты рабочего пространства держит каждый его член.
//!
//! `unsafe_code` и `unstable_features` запрещены на уровне `forbid` в
//! `[workspace.lints]`. Член получает их одним из двух способов: `[lints]
//! workspace = true` или собственной таблицей, повторяющей каждую запись
//! рабочего пространства на том же уровне — Cargo не соединяет `workspace =
//! true` с добавками, а реестры `doc` и `examples/demo-doc` держат строгий
//! профиль продукта (решение 16). Член без обоих способов молча выпадает из
//! запрета, и его не поймает ничего, кроме этого теста. Весь стандарт линтов
//! (`[workspace.lints.clippy]` и уровень 4) наследуют только члены с `[lints]
//! workspace = true`; собственный профиль разрешён явному списку `OWN_PROFILE`.
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Члены без `[lints] workspace = true`: у реестров свой строгий профиль продукта
/// (решение 16), замороженные образцы не меняются (хэш каталога, решение 76), а порождённый
/// ими код не проходит стандарт линтов портфеля. Им хватает запретов из `GUARDED`.
const OWN_PROFILE: [(&str, &str); 4] = [
    ("doc", "реестр проекта: строгий профиль продукта"),
    (
        "examples/demo-doc",
        "образец реестра: тот же профиль продукта",
    ),
    ("examples/frozen-registry", "замороженный образец формы 1.1"),
    ("examples/frozen-facade", "замороженный образец фасада 1.1"),
];

/// Запреты, которые обязан держать каждый член с собственным профилем.
const GUARDED: [&str; 2] = ["unsafe_code", "unstable_features"];

/// Запись lint: таблица (`rust`, `clippy`, …), имя и уровень.
type Entry = (String, String, String);

/// Корень репозитория.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("корень репозитория")
        .to_path_buf()
}

/// Уровень из значения `"forbid"` или `{ level = "forbid", priority = -1 }`.
fn level_of(value: &str) -> Option<String> {
    let value = value.trim();
    if let Some(quoted) = value.strip_prefix('"') {
        return quoted.split('"').next().map(str::to_owned);
    }
    let after = value.split_once("level")?.1;
    let after = after.trim_start().strip_prefix('=')?.trim_start();
    after
        .strip_prefix('"')?
        .split('"')
        .next()
        .map(str::to_owned)
}

/// Записи lint в таблицах `[<prefix>.<таблица>]`: для рабочего пространства
/// префикс `workspace.lints`, для члена — `lints`.
fn entries(manifest: &str, prefix: &str) -> BTreeSet<Entry> {
    let mut out = BTreeSet::new();
    let mut table: Option<String> = None;
    for line in manifest.lines() {
        let line = line.trim();
        if let Some(header) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            table = header
                .strip_prefix(prefix)
                .and_then(|rest| rest.strip_prefix('.'))
                .map(str::to_owned);
        } else if let (Some(table), Some((key, value))) = (&table, line.split_once('=')) {
            if let Some(level) = level_of(value) {
                out.insert((table.clone(), key.trim().to_owned(), level));
            }
        }
    }
    out
}

/// В манифесте есть `[lints]` с `workspace = true`.
fn inherits(manifest: &str) -> bool {
    let mut in_lints = false;
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_lints = line == "[lints]";
        } else if in_lints && line.replace(' ', "") == "workspace=true" {
            return true;
        }
    }
    false
}

/// Запреты рабочего пространства, которых член не держит; пусто — держит.
fn missing(workspace: &BTreeSet<Entry>, member: &str) -> Vec<Entry> {
    if inherits(member) {
        return Vec::new();
    }
    let own = entries(member, "lints");
    workspace.difference(&own).cloned().collect()
}

/// Пути членов: литералы как есть, `<каталог>/*` — каталоги с Cargo.toml.
fn members(root: &Path, manifest: &str) -> Vec<String> {
    let list = manifest
        .split_once("members")
        .and_then(|(_, rest)| rest.split_once('['))
        .and_then(|(_, rest)| rest.split_once(']'))
        .map(|(list, _)| list)
        .expect("members в корневом Cargo.toml");
    let mut out = Vec::new();
    for item in list.split(',').map(|s| s.trim().trim_matches('"')) {
        if item.is_empty() {
            continue;
        }
        if let Some(dir) = item.strip_suffix("/*") {
            let mut found: Vec<String> = fs::read_dir(root.join(dir))
                .expect("каталог членов")
                .flatten()
                .filter(|entry| entry.path().join("Cargo.toml").is_file())
                .map(|entry| format!("{dir}/{}", entry.file_name().to_string_lossy()))
                .collect();
            found.sort();
            out.extend(found);
        } else {
            out.push(item.to_owned());
        }
    }
    out
}

#[test]
fn every_member_carries_the_workspace_lints() {
    let root = root();
    let manifest = fs::read_to_string(root.join("Cargo.toml")).expect("корневой Cargo.toml");
    let workspace: BTreeSet<Entry> = entries(&manifest, "workspace.lints")
        .into_iter()
        .filter(|(table, name, _)| table == "rust" && GUARDED.contains(&name.as_str()))
        .collect();
    assert!(
        workspace.len() >= 2,
        "в [workspace.lints] нечего повторять: {workspace:?}"
    );
    let members = members(&root, &manifest);
    assert!(members.len() >= 10, "члены не прочитаны: {members:?}");
    for (own, _reason) in OWN_PROFILE {
        assert!(
            members.iter().any(|m| m == own),
            "{own} не член: список устарел"
        );
    }
    let mut failures = Vec::new();
    for member in &members {
        let text = fs::read_to_string(root.join(member).join("Cargo.toml"))
            .unwrap_or_else(|error| panic!("{member}/Cargo.toml не прочитан: {error}"));
        if OWN_PROFILE.iter().any(|(own, _)| own == member) {
            let lacking = missing(&workspace, &text);
            if !lacking.is_empty() {
                failures.push(format!(
                    "{member}: нет `[lints] workspace = true` и нет записей {lacking:?}"
                ));
            }
        } else if !inherits(&text) {
            failures.push(format!("{member}: нет `[lints] workspace = true`"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_member_without_the_forbids_is_caught() {
    let workspace = entries(
        "[workspace.lints.rust]\nunsafe_code = \"forbid\"\nunstable_features = \"forbid\"\n",
        "workspace.lints",
    );
    assert_eq!(workspace.len(), 2);
    // Отказ: нет таблицы, ослаблен уровень, нет одного из запретов.
    assert_eq!(missing(&workspace, "[package]\nname = \"a\"\n").len(), 2);
    let weak = "[lints.rust]\nunsafe_code = \"warn\"\nunstable_features = \"forbid\"\n";
    assert_eq!(missing(&workspace, weak).len(), 1);
    let partial = "[lints.rust]\nunsafe_code = \"forbid\"\n";
    assert_eq!(missing(&workspace, partial).len(), 1);
    // Допустимо: наследование или полное повторение.
    assert!(missing(&workspace, "[lints]\nworkspace = true\n").is_empty());
    let own = "[lints.rust]\nunsafe_code = \"forbid\"\nunstable_features = \"forbid\"\n";
    assert!(missing(&workspace, own).is_empty());
    let extended = "[lints.rust]\nunsafe_code = { level = \"forbid\", priority = 1 }\nunstable_features = \"forbid\"\n";
    assert!(missing(&workspace, extended).is_empty());
}
