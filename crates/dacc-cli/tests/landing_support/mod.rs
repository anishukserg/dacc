//! Общие помощники сценариев на настоящем проекте после `cargo dacc init` (работа
//! w-divergence-landing): проект до `init`, проверка успешного запуска и записи формы фасада
//! (профиль допуска, срез). Модуль новый и стоит отдельно от `init_support`: красный прогон работы
//! накладывает на родителя только тестовые файлы, а помощник, добавленный в прежний модуль без
//! тестов, на родителе не появился бы.

use crate::common::TempRepo;
use crate::init_support::{patch_table, path_with_tool, repo_root, shell};
use std::fs;

/// Проект до `init` сценариев посадки: пакет с минимальной версией и лицензией, закрепление компилятора, политика
/// зависимостей DACC и `Cargo.lock`, который cargo написал до реестра.
pub(crate) fn landing_project(name: &str) -> (TempRepo, String) {
    // Приземление идёт через полный ярус калитки: он зовёт настоящий cargo-nextest.
    crate::common::tools::require_tool("cargo-nextest");
    let repo = TempRepo::outside_the_workspace(name);
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"proj\"\nversion = \"0.1.0\"\nedition = \"2021\"\nrust-version = \"1.99.1\"\nlicense = \"Apache-2.0\"\n",
    );
    repo.write("src/lib.rs", "/// One.\npub fn one() -> u32 {\n    1\n}\n");
    repo.write(".gitignore", "/target\n");
    for file in ["rust-toolchain.toml", "deny.toml"] {
        let copied = fs::copy(repo_root().join(file), repo.path(file));
        assert!(copied.is_ok(), "{file}: {copied:?}");
    }
    let path = path_with_tool(&repo);
    let lock = shell(&repo, "cargo generate-lockfile --offline", &path);
    assert_eq!(lock.code, 0, "{}", lock.output());
    // Замена путей объявлена после lock: проект выбрал её, а lock ещё не знает.
    let manifest = fs::read_to_string(repo.path("Cargo.toml")).unwrap_or_default();
    repo.write("Cargo.toml", &format!("{manifest}{}", patch_table()));
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "initial commit"]);
    (repo, path)
}

/// Запись формы фасада: профиль допуска человека с правами приземлять.
pub(crate) fn admission(slug: &str, name: &str) -> String {
    format!(
        "use dacc::{{Identity, NonEmptyStr, Rights}};\n\n\
         dacc::admission!(\"{slug}\",\n\
         \x20   identity: Identity::Human {{\n\
         \x20       name: NonEmptyStr::new(\"{name}\"),\n\
         \x20   }},\n\
         \x20   rights: Rights {{\n\
         \x20       authorship: true,\n\
         \x20       landing: true,\n\
         \x20       irreversible: false,\n\
         \x20       loosen: false,\n\
         \x20   }};\n\
         );\n"
    )
}

/// Срез формы фасада, куда помещаются работы: потолок радиуса — Crate.
pub(crate) fn slice(slug: &str, rfc: &str) -> String {
    format!(
        "use dacc::{{BlastRadius, NonEmptyStr}};\n\n\
         dacc::slice!(\"{slug}\",\n\
         \x20   title: NonEmptyStr::new(\"Slice {slug}\"),\n\
         \x20   thrust: crate::thrust::t_adopt_dacc,\n\
         \x20   outcome: NonEmptyStr::new(\"The slice lands its work.\"),\n\
         \x20   specification: crate::rfc::{rfc},\n\
         \x20   max_radius: BlastRadius::Crate;\n\
         );\n"
    )
}
