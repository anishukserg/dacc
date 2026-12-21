//! Модульные тесты защиты файлов правил качества: что защищено, какой текст судится, что такое «одни
//! удаления».

use super::*;

fn config(files: &[&str], baselines: &[&str]) -> Config {
    Config {
        quality_files: files.iter().map(|path| (*path).to_owned()).collect(),
        quality_baselines: baselines.iter().map(|path| (*path).to_owned()).collect(),
        ..Config::default()
    }
}

/// Имя без `/` — в любом каталоге, путь с `/` — только от корня; умолчание встроено.
#[test]
fn a_name_matches_in_any_directory_and_a_path_only_from_the_root() {
    let plain = Config::default();
    for path in [
        "clippy.toml",
        "doc/clippy.toml",
        "examples/sub/.clippy.toml",
        "deny.toml",
        "rustqual.toml",
        "dupes.toml",
        ".dupes-ignore.toml",
        "crates/a/dupes.toml",
        "ci/.dupes-ignore.toml",
        ".cargo/config.toml",
        ".cargo/config",
        "crates/a/.cargo/config.toml",
        "a/b/.cargo/config",
        "crates/a/Cargo.toml",
        "Cargo.toml",
    ] {
        assert!(protects(path, &plain), "{path}");
    }
    for path in [
        "config.toml",
        "x.cargo/config.toml",
        ".cargo/config.bak",
        "a/.cargo/sub/config.toml",
        "src/clippy.toml.bak",
        "dupes.toml.bak",
        "my-dupes.toml",
        "dacc.toml",
        ".config/nextest.toml",
    ] {
        assert!(!protects(path, &plain), "{path}");
    }
    let listed = config(
        &["strict.toml", ".config/nextest.toml"],
        &["tools/base.txt"],
    );
    for path in [
        "strict.toml",
        "a/b/strict.toml",
        ".config/nextest.toml",
        "tools/base.txt",
    ] {
        assert!(protects(path, &listed), "{path}");
    }
    for path in ["a/.config/nextest.toml", "base.txt", "a/tools/base.txt"] {
        assert!(!protects(path, &listed), "{path}");
    }
}

/// Элемент с `/` защищает сам путь и всё под ним, но не соседа с общим началом имени.
#[test]
fn a_listed_directory_protects_everything_under_it() {
    let listed = config(&["tools/nightly", "tools/base.txt"], &["lint/base"]);
    for path in [
        "tools/nightly",
        "tools/nightly/coverage",
        "tools/nightly/a/b",
        "tools/base.txt",
        "lint/base/x.txt",
    ] {
        assert!(protects(path, &listed), "{path}");
    }
    for path in [
        "tools/nightlyx/a",
        "tools/nightl",
        "a/tools/nightly/coverage",
        "tools/base.txt.bak",
        "tools",
    ] {
        assert!(!protects(path, &listed), "{path}");
    }
}

/// Хвостовой `/` — каталог от корня и всё под ним; без `/` то же слово — имя файла в любом каталоге.
#[test]
fn a_trailing_slash_names_a_directory_from_the_root() {
    let dir = config(&["ci/", "tools/nightly/"], &["lint/"]);
    for path in ["ci/run.sh", "ci/a/b", "tools/nightly/x", "lint/base.txt"] {
        assert!(protects(path, &dir), "{path}");
    }
    for path in [
        "a/ci/run.sh",
        "ci",
        "a/ci",
        "cix/run.sh",
        "tools/nightly",
        "lint",
    ] {
        assert!(!protects(path, &dir), "{path}");
    }
    let name = config(&["ci"], &[]);
    assert!(protects("ci", &name));
    assert!(protects("a/ci", &name));
    assert!(!protects("ci/run.sh", &name));
}

/// База добавочного шага защищена по её пути от корня: ровно этот путь, не одноимённый файл глубже.
#[test]
fn a_step_baseline_is_protected_by_its_path_from_the_root() {
    let step = crate::config::ExtraStep {
        name: "s".to_owned(),
        command: vec!["true".to_owned()],
        tier: crate::config::extra::StepTier::Commit,
        timeout: None,
        version: None,
        baseline: Some("tools/base.txt".to_owned()),
        adapter: None,
    };
    let with = Config {
        extra_steps: vec![step],
        ..Config::default()
    };
    assert!(protects("tools/base.txt", &with));
    assert!(is_step_baseline("tools/base.txt", &with));
    assert!(!protects("a/tools/base.txt", &with));
    assert!(!protects("tools/base.txt", &Config::default()));
}

/// Не манифест судится по всему тексту, отсутствие файла отличается от пустого файла.
#[test]
fn a_plain_file_is_judged_by_its_whole_text() {
    assert_eq!(
        protected_text("clippy.toml", Some("a = 1\n")).as_deref(),
        Some("a = 1\n")
    );
    assert_eq!(protected_text("clippy.toml", None), None);
    assert_ne!(
        protected_text("clippy.toml", Some("")),
        protected_text("clippy.toml", None)
    );
}

fn lints(manifest: &str) -> String {
    protected_text("Cargo.toml", Some(manifest)).unwrap_or_default()
}

/// Манифест судится по строкам кода таблиц линтов; комментарии, пустые строки и отступы не в счёте.
#[test]
fn a_manifest_is_judged_by_the_code_lines_of_its_lint_tables() {
    let base =
        "[package]\nname = \"a\"\n\n[lints.clippy]\nall = \"deny\"\n\n[dependencies]\nx = \"1\"\n";
    let same = "[package]\nname = \"b\"\n# о линтах\n[lints.clippy]\n   all = \"deny\"   # пояснение\n\n\n[dependencies]\ny = \"2\"\n";
    assert_eq!(lints(base), "[lints.clippy]\nall = \"deny\"");
    assert_eq!(lints(base), lints(same));
    for changed in [
        base.replace("deny", "warn"),
        base.replace("all = \"deny\"", "all = \"deny\"\npedantic = \"warn\""),
        base.replace("[lints.clippy]\nall = \"deny\"\n", ""),
        base.replace("[lints.clippy]", "[lints.rust]"),
    ] {
        assert_ne!(lints(base), lints(&changed), "{changed}");
    }
    // Нет манифеста и манифест без линтов — одно и то же.
    assert_eq!(protected_text("Cargo.toml", None), Some(String::new()));
    assert_eq!(lints("[package]\nname = \"a\"\n"), "");
}

/// Таблицы линтов рабочего пространства, точечные ключи и значение на нескольких строках.
#[test]
fn every_spelling_of_a_lint_table_is_judged() {
    let text = "[workspace]\nmembers = [\"a\"]\nlints.rust.unsafe_code = \"forbid\"\n\n[workspace.lints.clippy]\nall = \"deny\"\n\n[workspace.dependencies]\nserde = \"1\"\n\n[lints]\nworkspace = true\n";
    assert_eq!(
        lints(text),
        "lints.rust.unsafe_code = \"forbid\"\n[workspace.lints.clippy]\nall = \"deny\"\n[lints]\nworkspace = true"
    );
    let top =
        "lints.workspace = true\nname = \"a\"\nworkspace.lints.rust = { unused = \"deny\" }\n";
    assert_eq!(
        lints(top),
        "lints.workspace = true\nworkspace.lints.rust = { unused = \"deny\" }"
    );
    let long =
        "[lints]\nclippy = {\n    all = \"deny\",\n    [\"x\"],\n}\n[package]\nname = \"a\"\n";
    assert_eq!(
        lints(long),
        "[lints]\nclippy = {\nall = \"deny\",\n[\"x\"],\n}"
    );
    // Правка внутри многострочного значения видна.
    assert_ne!(lints(long), lints(&long.replace("deny", "warn")));
}

/// `[workspace.dependencies]` и прочее вне линтов свободно; `lintsfoo` — не таблица линтов.
#[test]
fn dependencies_and_lookalikes_are_free() {
    let base = "[workspace.dependencies]\nserde = \"1\"\n\n[lintsfoo]\nx = 1\n";
    assert_eq!(lints(base), "");
    assert_eq!(lints("[workspace.package]\nversion = \"1\"\n"), "");
}

/// Одни удаления и перестановка — свободно; добавленная строка и лишний повтор — рост.
#[test]
fn only_deletions_and_reordering_are_free() {
    let base = "a\nb\nb\nc\n";
    assert!(only_deletions(base, base));
    assert!(only_deletions(base, "a\nc\n"));
    assert!(only_deletions(base, ""));
    assert!(only_deletions(base, "c\nb\na\nb\n"));
    assert!(only_deletions(base, "a\n\n\nb\n"));
    assert!(only_deletions("", ""));
    assert!(!only_deletions(base, "a\nb\nb\nb\nc\n"));
    assert!(!only_deletions(base, "a\nd\n"));
    assert!(!only_deletions(base, "a\nb\nb\nc\nc\n"));
    assert!(!only_deletions("", "a\n"));
    // Удаление и добавление в одной правке — рост: строка `d` новая.
    assert!(!only_deletions(base, "b\nd\n"));
}

/// Пакет узнаётся по `[package]` в коде манифеста; комментарий и виртуальный корень — не пакет.
#[test]
fn a_package_is_told_by_its_package_table_in_code() {
    assert!(has_package("[package]\nname = \"a\"\n"));
    assert!(has_package("  [ package ]  # пакет\nname = \"a\"\n"));
    assert!(has_package("[package.metadata]\nx = 1\n"));
    assert!(has_package("package.name = \"a\"\n"));
    assert!(has_package("package = { name = \"a\", version = \"1\" }\n"));
    assert!(has_package("package={ name = \"a\" }\n"));
    assert!(!has_package("# [package]\nname = \"a\"\n"));
    assert!(!has_package("[workspace]\nmembers = []\n"));
    assert!(!has_package("[workspace.package]\nversion = \"1\"\n"));
    assert!(!has_package("[dependencies]\npackage.x = 1\n"));
    assert!(!has_package("[dependencies]\npackage = { path = \"a\" }\n"));
    assert!(!has_package("packages = []\n"));
    assert!(!has_package(""));
}
