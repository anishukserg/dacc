//! Набор публикации и его порядок — данные, а не проза (решение 67, работа
//! w-publish-set). `doc/publish-order.txt` перечисляет публикуемые крейты в
//! порядке публикации; тест сверяет список с членами рабочего пространства и
//! с графом их зависимостей, поэтому релиз не пропустит крейт молча.
//!
//! Версии связей внутри набора тоже данные (работа w-version-1-1-0, запись
//! v-project-init): каждая path-зависимость в `[workspace.dependencies]` точна
//! (`=<версия рабочего пространства>`), а члены берут её оттуда. Без `=`
//! фасад `dacc` тянул бы `dacc-work` любой 1.x, и закрепление проекта, который
//! `cargo dacc init` привязал к `dacc = "=<версия>"`, уехало бы выше инструмента.
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(clippy::assigning_clones, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::excessive_nesting, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 6 мест на 2026-12-15")]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// Член рабочего пространства: публикуется ли он и от каких членов зависит.
struct Member {
    publish: bool,
    deps: BTreeSet<String>,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Каталоги членов по `members` корневого манифеста; `dir/*` раскрывается в
/// подкаталоги с `Cargo.toml`.
fn member_dirs(root: &Path) -> Vec<PathBuf> {
    let manifest = fs::read_to_string(root.join("Cargo.toml")).expect("корневой манифест");
    let list = manifest
        .split_once("members")
        .and_then(|(_, rest)| rest.split_once('['))
        .and_then(|(_, rest)| rest.split_once(']'))
        .expect("members корневого манифеста")
        .0;
    let mut dirs = Vec::new();
    for item in list.split(',').map(|i| i.trim().trim_matches('"')) {
        if let Some(parent) = item.strip_suffix("/*") {
            let mut found: Vec<PathBuf> = fs::read_dir(root.join(parent))
                .expect("каталог членов")
                .map(|e| e.expect("запись каталога").path())
                .filter(|p| p.join("Cargo.toml").is_file())
                .collect();
            found.sort();
            dirs.extend(found);
        } else if !item.is_empty() {
            dirs.push(root.join(item));
        }
    }
    dirs
}

/// Имя, признак публикации и ключи таблиц зависимостей одного манифеста.
fn read_manifest(text: &str) -> (String, bool, BTreeSet<String>) {
    let (mut name, mut publish, mut table) = (None, true, String::new());
    let mut keys = BTreeSet::new();
    for line in text.lines().map(str::trim) {
        if let Some(header) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            table = header.to_owned();
        } else if let Some((key, value)) = line.split_once('=') {
            let (key, value) = (key.trim(), value.trim());
            match table.as_str() {
                "package" if key == "name" => name = Some(value.trim_matches('"').to_owned()),
                "package" if key == "publish" => publish = value != "false",
                "dependencies" | "dev-dependencies" | "build-dependencies" => {
                    keys.insert(key.split('.').next().unwrap_or(key).to_owned());
                }
                _ => {}
            }
        }
    }
    (name.expect("package.name"), publish, keys)
}

/// Члены рабочего пространства; зависимости сужены до самих членов.
fn members(root: &Path) -> BTreeMap<String, Member> {
    let parsed: Vec<_> = member_dirs(root)
        .iter()
        .map(|dir| read_manifest(&fs::read_to_string(dir.join("Cargo.toml")).expect("манифест")))
        .collect();
    let names: BTreeSet<String> = parsed.iter().map(|(n, _, _)| n.clone()).collect();
    parsed
        .into_iter()
        .map(|(name, publish, keys)| {
            let deps = keys.into_iter().filter(|k| names.contains(k)).collect();
            (name, Member { publish, deps })
        })
        .collect()
}

/// Объявленный порядок: по крейту в строке, `#` начинает комментарий.
fn declared(text: &str) -> Vec<String> {
    text.lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Расхождения объявленного порядка с рабочим пространством; пусто — сходится.
fn violations(order: &[String], members: &BTreeMap<String, Member>) -> Vec<String> {
    let mut out = Vec::new();
    let listed: BTreeSet<&String> = order.iter().collect();
    if listed.len() != order.len() {
        out.push("a crate is listed twice".to_owned());
    }
    for (name, m) in members {
        if m.publish && !listed.contains(name) {
            out.push(format!("{name} is publishable but missing from the order"));
        }
    }
    for name in order {
        match members.get(name) {
            None => out.push(format!("{name} is not a workspace member")),
            Some(m) if !m.publish => out.push(format!("{name} has publish = false")),
            Some(_) => {}
        }
    }
    for (at, name) in order.iter().enumerate() {
        let Some(member) = members.get(name) else {
            continue;
        };
        for dep in &member.deps {
            let before = order.iter().position(|o| o == dep).is_some_and(|i| i < at);
            if members[dep].publish && !before {
                out.push(format!("{name} is listed before its dependency {dep}"));
            }
        }
    }
    out
}

/// Красный до решения 67: в списке не было ни rules, ни rules-macro, ни фасада.
#[test]
fn the_publish_order_matches_the_workspace() {
    let root = root();
    let text =
        fs::read_to_string(root.join("doc/publish-order.txt")).expect("doc/publish-order.txt");
    let found = violations(&declared(&text), &members(&root));
    assert!(found.is_empty(), "{}", found.join("\n"));
}

fn fixture() -> BTreeMap<String, Member> {
    let member = |publish, deps: &[&str]| Member {
        publish,
        deps: deps.iter().map(|d| (*d).to_owned()).collect(),
    };
    BTreeMap::from([
        ("a".to_owned(), member(true, &[])),
        ("b".to_owned(), member(true, &["a"])),
        ("demo".to_owned(), member(false, &["a"])),
    ])
}

fn order(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| (*n).to_owned()).collect()
}

/// Проверка не пуста: каждое нарушение она ловит, верный порядок пропускает.
#[test]
fn the_check_catches_each_kind_of_drift() {
    let members = fixture();
    assert!(violations(&order(&["a", "b"]), &members).is_empty());
    assert!(violations(&order(&["a"]), &members)[0].contains("b is publishable but missing"));
    assert!(violations(&order(&["b", "a"]), &members)[0].contains("before its dependency a"));
    assert!(violations(&order(&["a", "b", "demo"]), &members)[0].contains("publish = false"));
    assert!(violations(&order(&["a", "b", "x"]), &members)[0].contains("not a workspace member"));
    assert!(violations(&order(&["a", "b", "a"]), &members)[0].contains("twice"));
}

/// Разбор манифеста: имя, `publish = false` и ключи всех трёх таблиц зависимостей.
#[test]
fn the_manifest_reader_sees_publish_and_dependencies() {
    let text = "[package]\nname = \"x\"\npublish = false\n\n[dependencies]\na = { workspace = true }\nb.workspace = true\n\n[dev-dependencies]\nc = \"1\"\n";
    let (name, publish, keys) = read_manifest(text);
    assert_eq!((name.as_str(), publish), ("x", false));
    assert_eq!(
        keys,
        BTreeSet::from(["a".to_owned(), "b".to_owned(), "c".to_owned()])
    );
}

/// Строки таблицы `table` манифеста: ключ и значение, комментарии пропущены.
fn entries<'a>(manifest: &'a str, table: &str) -> Vec<(&'a str, &'a str)> {
    let mut current = "";
    let mut out = Vec::new();
    for line in manifest.lines().map(str::trim) {
        if let Some(header) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            current = header;
        } else if current == table && !line.starts_with('#') {
            if let Some((key, value)) = line.split_once('=') {
                out.push((key.trim(), value.trim()));
            }
        }
    }
    out
}

/// Строковое поле `key = "..."` внутри значения-таблицы `{ ... }`.
fn field<'a>(value: &'a str, key: &str) -> Option<&'a str> {
    let rest = value.split_once(&format!("{key} = \""))?.1;
    rest.split_once('"').map(|(found, _)| found)
}

/// Расхождения внутренних зависимостей с версией рабочего пространства: `root` — корневой
/// манифест, `others` — манифесты членов с их путями. Внутренняя зависимость — запись
/// `[workspace.dependencies]` с именем члена. Пусто — все они путевые, точные и общие.
fn exactness_violations(root: &str, others: &[(String, String)]) -> Vec<String> {
    let version = entries(root, "workspace.package")
        .into_iter()
        .find(|(key, _)| *key == "version")
        .and_then(|(_, value)| value.strip_prefix('"')?.strip_suffix('"'));
    let Some(version) = version else {
        return vec!["workspace.package has no version".to_owned()];
    };
    let names: Vec<&str> = others
        .iter()
        .filter_map(|(_, text)| {
            let (_, name) = entries(text, "package")
                .into_iter()
                .find(|(key, _)| *key == "name")?;
            name.strip_prefix('"')?.strip_suffix('"')
        })
        .collect();
    let internal: Vec<(&str, &str)> = entries(root, "workspace.dependencies")
        .into_iter()
        .filter(|(name, _)| names.contains(name))
        .collect();
    let mut out = Vec::new();
    if internal.is_empty() {
        out.push("no internal dependency found in [workspace.dependencies]".to_owned());
    }
    for (name, value) in &internal {
        if field(value, "path").is_none() {
            out.push(format!("{name} is not a path dependency"));
        }
        match field(value, "version") {
            Some(found) if found == format!("={version}") => {}
            Some(found) => out.push(format!("{name} requires {found}, expected ={version}")),
            None => out.push(format!("{name} names no version, expected ={version}")),
        }
    }
    for (path, text) in others {
        for table in ["dependencies", "dev-dependencies", "build-dependencies"] {
            for (key, value) in entries(text, table) {
                let name = key.split('.').next().unwrap_or(key);
                let inherited = value.contains("workspace = true") || key.ends_with(".workspace");
                if (names.contains(&name) || field(value, "path").is_some()) && !inherited {
                    out.push(format!(
                        "{path}: {name} is not inherited from the workspace"
                    ));
                }
            }
        }
    }
    out
}

/// Красный до работы w-version-1-1-0: версии связей были «1.0.0» без `=`.
#[test]
fn every_internal_dependency_is_exact_and_equals_the_workspace_version() {
    let root = root();
    let read = |path: &Path| fs::read_to_string(path).expect("манифест");
    let members: Vec<(String, String)> = member_dirs(&root)
        .iter()
        .map(|dir| (dir.display().to_string(), read(&dir.join("Cargo.toml"))))
        .collect();
    let found = exactness_violations(&read(&root.join("Cargo.toml")), &members);
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// Проверка не пуста: каждую порчу она ловит, верный манифест пропускает.
#[test]
fn the_exactness_check_catches_each_kind_of_drift() {
    let root = |dependency: &str| {
        format!(
            "[workspace.package]\nversion = \"1.1.0\"\n\n[workspace.dependencies]\n# комментарий\n\
             {dependency}\nchrono = \"0.4\"\n"
        )
    };
    let exact = root("a = { path = \"crates/a\", version = \"=1.1.0\" }");
    // Члены: `a` без зависимостей и `b` с одной строкой зависимости.
    let members = |line: &str| {
        vec![
            (
                "crates/a".to_owned(),
                "[package]\nname = \"a\"\n".to_owned(),
            ),
            (
                "crates/b".to_owned(),
                format!("[package]\nname = \"b\"\n[dependencies]\n{line}\n"),
            ),
        ]
    };
    let inherited = members("a = { workspace = true }");
    assert!(exactness_violations(&exact, &inherited).is_empty());
    assert!(exactness_violations(&exact, &members("a.workspace = true")).is_empty());

    let dependency = |version: &str| {
        root(&format!(
            "a = {{ path = \"crates/a\", version = \"{version}\" }}"
        ))
    };
    assert!(exactness_violations(&dependency("1.1.0"), &inherited)[0].contains("requires 1.1.0"));
    assert!(exactness_violations(&dependency("^1.1.0"), &inherited)[0].contains("requires ^1.1.0"));
    assert!(exactness_violations(&dependency("=1.0.0"), &inherited)[0].contains("requires =1.0.0"));
    let versionless = root("a = { path = \"crates/a\" }");
    assert!(exactness_violations(&versionless, &inherited)[0].contains("names no version"));
    let registry = root("a = \"=1.1.0\"");
    assert!(exactness_violations(&registry, &inherited)[0].contains("not a path dependency"));

    assert!(exactness_violations(&exact, &members("a = \"=1.1.0\""))[0].contains("not inherited"));
    let own = members("a = { path = \"../a\", version = \"=1.1.0\" }");
    assert!(exactness_violations(&exact, &own)[0].contains("not inherited"));
    let unlisted = members("c = { path = \"../c\", version = \"=1.1.0\" }");
    assert!(exactness_violations(&exact, &unlisted)[0].contains("not inherited"));
    assert!(exactness_violations(&root("chrono2 = \"1\""), &inherited)[0].contains("no internal"));
    assert!(exactness_violations("[workspace.dependencies]\n", &[])[0].contains("no version"));
}
