//! Пакеты яруса записей (ADR-2026-077): реестр и крейты рабочего пространства,
//! которые от него зависят прямо или через цепочку. Замыкание обратных
//! зависимостей считается по `cargo metadata --no-deps`: зависимость любого
//! вида — обычная, build и dev — ведёт к реестру, потому что тест зависимого
//! крейта может читать реестр и в сборке тестов.
//!
//! Граница названа: замыкание видит только зависимости, которые объявлены в
//! манифестах. Крейт, читающий файлы реестра по пути (`include_str!`, обход
//! каталога в тесте), от реестра по Cargo не зависит, и ярус записей его не
//! запускает; такой крейт и записи, которые он читает, ведут на обычный ярус
//! через список путей хука, если запись — вне списка.
//!
//! Всё, чего метаданные не дали прочесть, — отказ с причиной: ярус записей не
//! угадывает, а калитка уходит на обычный ярус.

use crate::json_read::Value;
use std::collections::BTreeSet;
use std::path::Path;

/// Имена пакетов яруса записей: реестр с манифестом `registry` и его зависимые,
/// отсортированные. `Err` — причина, по которой замыкание не определено.
pub(super) fn checked_packages(metadata: &Value, registry: &Path) -> Result<Vec<String>, String> {
    let packages = metadata
        .get("packages")
        .and_then(Value::as_array)
        .ok_or_else(|| "cargo metadata names no packages".to_owned())?;
    let mut members: Vec<(&str, &Path, Vec<&str>)> = Vec::new();
    for package in packages {
        let text = |key: &str| {
            package
                .get(key)
                .and_then(Value::as_str)
                .ok_or_else(|| format!("a package of cargo metadata has no `{key}`"))
        };
        let dependencies = package
            .get("dependencies")
            .and_then(Value::as_array)
            .ok_or_else(|| "a package of cargo metadata has no `dependencies`".to_owned())?;
        let mut names = Vec::new();
        for dependency in dependencies {
            names.push(
                dependency
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "a dependency of cargo metadata has no `name`".to_owned())?,
            );
        }
        members.push((text("name")?, Path::new(text("manifest_path")?), names));
    }
    let same = |manifest: &Path| {
        manifest == registry
            || matches!(
                (manifest.canonicalize(), registry.canonicalize()),
                (Ok(left), Ok(right)) if left == right
            )
    };
    let Some((registry_name, _, _)) = members.iter().find(|(_, manifest, _)| same(manifest)) else {
        return Err(format!(
            "the registry {} is not a member of the workspace",
            registry.display()
        ));
    };
    let mut closure: BTreeSet<&str> = BTreeSet::from([*registry_name]);
    // Имя в зависимостях считается ребром, даже если источник — не путь: лишний
    // зависимый запускает больше проверок, а не меньше.
    while let Some(dependent) = members.iter().find_map(|(name, _, dependencies)| {
        (!closure.contains(name) && dependencies.iter().any(|dep| closure.contains(dep)))
            .then_some(*name)
    }) {
        closure.insert(dependent);
    }
    Ok(closure.into_iter().map(str::to_owned).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json_read::parse;

    /// Метаданные из пакетов: имя, манифест и зависимости (имена).
    fn metadata(packages: &[(&str, &str, &[&str])]) -> Value {
        let items: Vec<String> = packages
            .iter()
            .map(|(name, manifest, dependencies)| {
                let dependencies: Vec<String> = dependencies
                    .iter()
                    .map(|dep| format!("{{\"name\":\"{dep}\",\"kind\":null}}"))
                    .collect();
                format!(
                    "{{\"name\":\"{name}\",\"manifest_path\":\"{manifest}\",\"dependencies\":[{}]}}",
                    dependencies.join(",")
                )
            })
            .collect();
        parse(&format!("{{\"packages\":[{}]}}", items.join(","))).expect("метаданные разобраны")
    }

    #[test]
    fn the_closure_follows_every_kind_of_dependency_and_the_chain() {
        let metadata = metadata(&[
            ("reg", "/w/doc/Cargo.toml", &[]),
            ("app", "/w/app/Cargo.toml", &["reg"]),
            ("chain", "/w/chain/Cargo.toml", &["app"]),
            ("other", "/w/other/Cargo.toml", &["serde"]),
            ("lonely", "/w/lonely/Cargo.toml", &[]),
        ]);
        assert_eq!(
            checked_packages(&metadata, Path::new("/w/doc/Cargo.toml")).unwrap(),
            ["app", "chain", "reg"]
        );
    }

    #[test]
    fn a_registry_without_dependents_checks_itself_only() {
        let metadata = metadata(&[
            ("reg", "/w/doc/Cargo.toml", &["core"]),
            ("core", "/w/core/Cargo.toml", &[]),
        ]);
        assert_eq!(
            checked_packages(&metadata, Path::new("/w/doc/Cargo.toml")).unwrap(),
            ["reg"]
        );
    }

    #[test]
    fn what_the_metadata_does_not_name_is_a_refusal_with_a_reason() {
        let none = parse("{\"packages\":[]}").unwrap();
        let why = checked_packages(&none, Path::new("/w/doc/Cargo.toml")).unwrap_err();
        assert!(why.contains("not a member"), "{why}");
        let other = metadata(&[("app", "/w/app/Cargo.toml", &[])]);
        let why = checked_packages(&other, Path::new("/w/doc/Cargo.toml")).unwrap_err();
        assert!(why.contains("not a member"), "{why}");
        // Нет списка зависимостей: зависимых определить нельзя.
        let broken =
            parse("{\"packages\":[{\"name\":\"reg\",\"manifest_path\":\"/w/doc/Cargo.toml\"}]}")
                .unwrap();
        let why = checked_packages(&broken, Path::new("/w/doc/Cargo.toml")).unwrap_err();
        assert!(why.contains("dependencies"), "{why}");
        let nameless = parse(
            "{\"packages\":[{\"name\":\"reg\",\"manifest_path\":\"/w/doc/Cargo.toml\",\"dependencies\":[{}]}]}",
        )
        .unwrap();
        checked_packages(&nameless, Path::new("/w/doc/Cargo.toml"))
            .expect_err("пакет без имени принят");
        checked_packages(&Value::Null, Path::new("/w/doc/Cargo.toml"))
            .expect_err("пустое значение принято за список пакетов");
    }
}
