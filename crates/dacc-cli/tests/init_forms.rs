//! Формы корневого манифеста для `cargo dacc init` (ADR-2026-075, работа w-project-init): таблица
//! входов и точных выходов. Правка построчная, без разбора TOML; каждая прежняя строка остаётся.

mod common;
mod init_support;

use init_support::*;

/// Формы корневого манифеста: таблица входов и точных выходов. Каждая прежняя строка остаётся.
#[test]
fn the_root_manifest_forms() {
    let package = "[package]\nname = \"p\"\nversion = \"0.1.0\"\n";
    let cases: [(&str, String, &str, String); 6] = [
        (
            "one-line members",
            format!("[workspace]\nmembers = [\"crates/*\", \"tools\"]\n\n{package}"),
            "doc",
            format!("[workspace]\nmembers = [\"crates/*\", \"tools\", \"doc\"]\n\n{package}"),
        ),
        (
            "multi-line members",
            format!("{package}\n[workspace]\nmembers = [\n    \"a\", # the library\n    \"b\"\n]\n"),
            "doc",
            format!("{package}\n[workspace]\nmembers = [\n    \"a\", # the library\n    \"b\",\n    \"doc\",\n]\n"),
        ),
        (
            "workspace without members",
            format!("{package}\n[workspace]\nresolver = \"2\"\n"),
            "doc",
            format!("{package}\n[workspace]\nmembers = [\"doc\"]\nresolver = \"2\"\n"),
        ),
        (
            "package without workspace",
            package.to_owned(),
            "doc",
            format!("{package}\n[workspace]\nmembers = [\"doc\"]\n"),
        ),
        (
            "characters in comments and strings",
            format!(
                "# [workspace] members = [\"x\"] # ]\n{package}description = \"a # b ] [workspace]\"\n\n[workspace]\n# members = [\"y\"]\nmembers = [\"a#b\", \"c]d\"] # [\"z\"]\n"
            ),
            "doc",
            format!(
                "# [workspace] members = [\"x\"] # ]\n{package}description = \"a # b ] [workspace]\"\n\n[workspace]\n# members = [\"y\"]\nmembers = [\"a#b\", \"c]d\", \"doc\"] # [\"z\"]\n"
            ),
        ),
        (
            "another registry name",
            format!("[workspace]\nmembers = [\"a\"]\n\n{package}"),
            "tools/registry",
            format!("[workspace]\nmembers = [\"a\", \"tools/registry\"]\n\n{package}"),
        ),
    ];
    for (name, input, doc, expected) in cases {
        let repo = project_with(
            &format!("init-form-{}", name.replace([' ', '-'], "")),
            Some(&input),
        );
        let run = init(&repo, &["--doc", doc]);
        assert_eq!(run.code, 0, "{name}: {}", run.output());
        assert_eq!(read(&repo, "Cargo.toml"), expected, "{name}");
        assert!(repo.path(&format!("{doc}/lib.rs")).is_file(), "{name}");
        assert!(
            read(&repo, "dacc.toml").contains(&format!("doc = \"{doc}\"\n")),
            "{name}"
        );
        for line in input.lines().filter(|line| !line.trim().is_empty()) {
            let kept = read(&repo, "Cargo.toml").contains(line.trim_end_matches(['\n', ',']));
            assert!(
                kept || line.contains("members = ["),
                "{name}: потеряна строка {line:?}"
            );
        }
    }
}

/// Нет манифеста: пишется виртуальное рабочее пространство, и оно — среди созданного.
#[test]
fn a_tree_without_a_manifest_gets_a_virtual_workspace() {
    let repo = project_with("init-virtual", None);
    let run = init(&repo, &["--format", "json"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(
        read(&repo, "Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"doc\"]\n"
    );
    let paths = paths_of(&run);
    assert!(
        paths.created.contains(&"Cargo.toml".to_owned()),
        "{:?}",
        paths.created
    );
    assert!(
        !paths.changed.contains(&"Cargo.toml".to_owned()),
        "{:?}",
        paths.changed
    );
}
