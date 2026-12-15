//! Файлы правил качества как ручки ослабления (ADR-2026-082 «Первое», «Четвёртое», работа
//! w-rules-protection): любая правка `clippy.toml`, `.clippy.toml`, `deny.toml`, `rustqual.toml`,
//! `.cargo/config.toml` в любом каталоге, файлов ключа `quality_files`, строк кода таблиц линтов любого
//! `Cargo.toml` и добавленная строка базы из `quality_baselines` требуют трейлер `Dacc-Loosen`;
//! правка только комментариев манифеста, `[workspace.dependencies]`, удаления строк базы и
//! добавление элемента ключа свободны, сужение ключа — ручка.

mod common;

use common::{Run, TempRepo};

const TAXONOMY: &str = "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n}\n";
const WORK: &str = "dacc_work::work!(\"w-dec\",\n    title: NonEmptyStr::new(\"Решение\"),\n    origin: WorkOrigin::Decision { adr: crate::adr::a_x },\n);\n";
const LOCK: &str = "version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"1.0.0\"\n";
const FLOOR: &str = "doctest_floor = \"47\"\n";
const MANIFEST: &str = "[workspace]\nmembers = [\"crates/a\"]\n\n[workspace.lints.clippy]\nall = \"deny\"\n\n[workspace.dependencies]\nserde = \"1\"\n";

/// Репозиторий с базовым коммитом: хук commit-msg, `dacc.toml` из `FLOOR` и `keys`, файлы `files`.
/// База проходит хук сама: корневой коммит ничего не ослабляет.
fn base(name: &str, keys: &str, files: &[(&str, &str)]) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/work/w-dec.rs", WORK);
    repo.write("Cargo.lock", LOCK);
    // Дерево закрепляет dacc-work 1.0.0: инструмент той же версии (ADR-2026-076).
    repo.set_tool_version("1.0.0");
    repo.write("dacc.toml", &format!("{FLOOR}{keys}"));
    for (path, text) in files {
        repo.write(path, text);
    }
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): база",
        "-m",
        "Dacc-Work: w-dec",
    ]);
    repo
}

/// Коммит правок `edits` (путь, новый текст) поверх базы; `trailer` — строка трейлера.
fn change(repo: &TempRepo, edits: &[(&str, &str)], trailer: Option<&str>) -> Run {
    let mut paths = vec!["--"];
    for (path, text) in edits {
        repo.write(path, text);
        paths.push(path);
    }
    let extra = trailer.map(|t| format!("{t}\n")).unwrap_or_default();
    let file = repo.outside(
        "message.txt",
        &format!("[FEAT](cli): правка\n\nDacc-Work: w-dec\n{extra}"),
    );
    let message = file.display().to_string();
    let mut args = vec!["commit", "--no-regen", "-F", &message];
    args.extend(paths);
    repo.tool(&args)
}

/// Без трейлера — отказ `loosening-unstated` с ручкой `knob`; с трейлером — коммит.
fn loosens(name: &str, keys: &str, files: &[(&str, &str)], edits: &[(&str, &str)], knob: &str) {
    let bare = change(&base(&format!("{name}-bare"), keys, files), edits, None);
    assert_eq!(bare.code, 4, "{name}: {}", bare.output());
    let out = bare.output();
    assert!(out.contains("loosening-unstated"), "{name}: {out}");
    assert!(out.contains(knob), "{name}: нет ручки «{knob}»: {out}");
    let stated = change(
        &base(&format!("{name}-stated"), keys, files),
        edits,
        Some("Dacc-Loosen: правило сменено осознанно"),
    );
    assert_eq!(stated.code, 0, "{name}: {}", stated.output());
}

fn free(name: &str, keys: &str, files: &[(&str, &str)], edits: &[(&str, &str)]) {
    let run = change(&base(name, keys, files), edits, None);
    assert_eq!(run.code, 0, "{name}: {}", run.output());
}

/// Файлы умолчания — в любом каталоге, кроме `.cargo/config.toml`, который назван путём от корня.
#[test]
fn an_edit_of_a_default_quality_file_is_a_loosening() {
    for path in [
        "clippy.toml",
        ".clippy.toml",
        "deny.toml",
        "rustqual.toml",
        ".cargo/config.toml",
        "doc/clippy.toml",
        "examples/sub/deny.toml",
    ] {
        let name = format!("qf-{}", path.replace('/', "-"));
        loosens(
            &name,
            "",
            &[(path, "a = 1\n")],
            &[(path, "a = 2\n")],
            &format!("quality file changed: {path}"),
        );
    }
}

/// Новый и удалённый файл правил — тоже правка; комментарий в файле — тоже: текст судится целиком.
#[test]
fn a_new_file_and_a_comment_in_a_quality_file_are_loosenings() {
    loosens(
        "qf-new",
        "",
        &[],
        &[("clippy.toml", "a = 1\n")],
        "quality file changed: clippy.toml",
    );
    loosens(
        "qf-comment",
        "",
        &[("deny.toml", "a = 1\n")],
        &[("deny.toml", "# пояснение\na = 1\n")],
        "quality file changed: deny.toml",
    );
}

/// Такое же имя в каталоге `.cargo` подкаталога не защищено: `.cargo/config.toml` — путь от корня.
#[test]
fn a_cargo_config_below_the_root_is_free() {
    free(
        "qf-nested-cargo",
        "",
        &[("crates/a/.cargo/config.toml", "a = 1\n")],
        &[("crates/a/.cargo/config.toml", "a = 2\n")],
    );
}

/// Ключ `quality_files` дополняет умолчание: имя без `/` — в любом каталоге, путь с `/` — только он.
#[test]
fn the_quality_files_key_adds_names_and_paths() {
    let keys = "quality_files = \"strict.toml tools/nightly/coverage\"\n";
    loosens(
        "qk-name",
        keys,
        &[("strict.toml", "a\n"), ("sub/strict.toml", "a\n")],
        &[("sub/strict.toml", "b\n")],
        "quality file changed: sub/strict.toml",
    );
    loosens(
        "qk-path",
        keys,
        &[("tools/nightly/coverage", "a\n")],
        &[("tools/nightly/coverage", "b\n")],
        "quality file changed: tools/nightly/coverage",
    );
    free(
        "qk-path-below",
        keys,
        &[("sub/tools/nightly/coverage", "a\n")],
        &[("sub/tools/nightly/coverage", "b\n")],
    );
    free(
        "qk-other",
        keys,
        &[("other.toml", "a\n")],
        &[("other.toml", "b\n")],
    );
}

/// Файл, правка которого вносится вместе с добавлением его в ключ, всё равно судится.
#[test]
fn adding_the_key_in_the_same_commit_does_not_hide_the_edit() {
    loosens(
        "qk-same-commit",
        "",
        &[("strict.toml", "a\n")],
        &[
            (
                "dacc.toml",
                &format!("{FLOOR}quality_files = \"strict.toml\"\n"),
            ),
            ("strict.toml", "b\n"),
        ],
        "quality file changed: strict.toml",
    );
}

/// Добавление элемента и первое объявление ключа свободны; сужение и снятие — ручка.
#[test]
fn narrowing_the_quality_keys_is_a_loosening_and_widening_is_free() {
    let one = format!("{FLOOR}quality_files = \"a.toml\"\n");
    let two = format!("{FLOOR}quality_files = \"a.toml b.toml\"\n");
    free("qn-first", "", &[], &[("dacc.toml", &one)]);
    free(
        "qn-widen",
        "quality_files = \"a.toml\"\n",
        &[],
        &[("dacc.toml", &two)],
    );
    loosens(
        "qn-narrow",
        "quality_files = \"a.toml b.toml\"\n",
        &[],
        &[("dacc.toml", &one)],
        "quality_files narrowed: b.toml",
    );
    loosens(
        "qn-drop",
        "quality_files = \"a.toml\"\n",
        &[],
        &[("dacc.toml", FLOOR)],
        "quality_files narrowed: a.toml",
    );
    loosens(
        "qn-baselines-drop",
        "quality_baselines = \"tools/base.txt\"\n",
        &[],
        &[("dacc.toml", FLOOR)],
        "quality_baselines narrowed: tools/base.txt",
    );
}

/// База: одни удаления и перестановка свободны, добавленная строка и повтор — ручка.
#[test]
fn a_baseline_may_only_shrink() {
    let keys = "quality_baselines = \"tools/base.txt\"\n";
    let files = [("tools/base.txt", "a\nb\nb\nc\n")];
    free("qb-delete", keys, &files, &[("tools/base.txt", "a\nc\n")]);
    free("qb-all", keys, &files, &[("tools/base.txt", "")]);
    free(
        "qb-reorder",
        keys,
        &files,
        &[("tools/base.txt", "c\nb\na\nb\n")],
    );
    loosens(
        "qb-added",
        keys,
        &files,
        &[("tools/base.txt", "a\nb\nb\nc\nd\n")],
        "quality baseline grew: tools/base.txt",
    );
    loosens(
        "qb-repeat",
        keys,
        &files,
        &[("tools/base.txt", "a\nb\nb\nb\nc\n")],
        "quality baseline grew: tools/base.txt",
    );
    loosens(
        "qb-swap",
        keys,
        &files,
        &[("tools/base.txt", "a\nb\nd\n")],
        "quality baseline grew: tools/base.txt",
    );
}

/// Строки кода таблиц линтов любого `Cargo.toml` — ручка; прочее в манифесте и комментарии свободны.
#[test]
fn the_lint_tables_of_a_manifest_are_protected_and_the_rest_is_free() {
    let member = "[package]\nname = \"a\"\n\n[lints]\nworkspace = true\n";
    loosens(
        "cm-root",
        "",
        &[("Cargo.toml", MANIFEST)],
        &[("Cargo.toml", &MANIFEST.replace("deny", "warn"))],
        "lints table changed: Cargo.toml",
    );
    loosens(
        "cm-member",
        "",
        &[("crates/a/Cargo.toml", member)],
        &[("crates/a/Cargo.toml", "[package]\nname = \"a\"\n")],
        "lints table changed: crates/a/Cargo.toml",
    );
    free(
        "cm-comments",
        "",
        &[("Cargo.toml", MANIFEST)],
        &[(
            "Cargo.toml",
            &MANIFEST.replace("all = \"deny\"", "# линт\n\nall = \"deny\"   # строго"),
        )],
    );
    free(
        "cm-dependencies",
        "",
        &[("Cargo.toml", MANIFEST)],
        &[(
            "Cargo.toml",
            &MANIFEST.replace("serde = \"1\"", "serde = \"2\""),
        )],
    );
}
