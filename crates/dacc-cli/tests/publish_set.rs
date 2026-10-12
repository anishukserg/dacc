//! Набор публикации и его порядок — данные, а не проза (решение 67, работа
//! w-publish-set). `doc/publish-order.txt` перечисляет публикуемые крейты в
//! порядке публикации; тест сверяет список с членами рабочего пространства и
//! с графом их зависимостей, поэтому релиз не пропустит крейт молча.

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
