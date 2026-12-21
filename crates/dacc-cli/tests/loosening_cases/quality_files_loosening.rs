//! Файлы правил качества как ручки ослабления (ADR-2026-082 «Первое», «Четвёртое», работа
//! w-rules-protection): любая правка `clippy.toml`, `.clippy.toml`, `deny.toml`, `rustqual.toml`,
//! `.cargo/config.toml` и `.cargo/config` в любом каталоге, файлов ключа `quality_files`, строк кода таблиц линтов любого
//! `Cargo.toml` и добавленная строка базы из `quality_baselines` требуют трейлер `Dacc-Loosen`;
//! правка только комментариев манифеста, `[workspace.dependencies]`, удаления строк базы и
//! добавление элемента ключа свободны, сужение ключа — ручка.

use crate::common;

use common::{tier, Run, TempRepo};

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

/// Вместо текста в правке: файл удалить.
const GONE: &str = "\0gone";

/// Коммит правок `edits` (путь, новый текст; `GONE` — удалить) поверх базы; `trailer` — строка трейлера.
fn change(repo: &TempRepo, edits: &[(&str, &str)], trailer: Option<&str>) -> Run {
    for (path, text) in edits {
        if *text == GONE {
            tier::remove(repo, path);
        } else {
            repo.write(path, text);
        }
    }
    let paths: Vec<&str> = edits.iter().map(|(path, _)| *path).collect();
    commit_paths(repo, &paths, trailer)
}

/// Коммит уже сделанных в дереве правок `paths`; `trailer` — строка трейлера.
fn commit_paths(repo: &TempRepo, paths: &[&str], trailer: Option<&str>) -> Run {
    let extra = trailer.map(|t| format!("{t}\n")).unwrap_or_default();
    let file = repo.outside(
        "message.txt",
        &format!("[FEAT](cli): правка\n\nDacc-Work: w-dec\n{extra}"),
    );
    let message = file.display().to_string();
    let mut args = vec!["commit", "--no-regen", "-F", &message, "--"];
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

/// Файлы умолчания — в любом каталоге; `.cargo/config.toml` и старое `.cargo/config` — при любом
/// каталоге над `.cargo`.
#[test]
fn an_edit_of_a_default_quality_file_is_a_loosening() {
    for path in [
        "clippy.toml",
        ".clippy.toml",
        "deny.toml",
        "rustqual.toml",
        ".cargo/config.toml",
        ".cargo/config",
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

/// `.cargo/config.toml` и `.cargo/config` защищены и под подкаталогом: исход работы — в любом каталоге.
#[test]
fn a_nested_cargo_config_is_a_loosening() {
    for path in ["crates/a/.cargo/config.toml", "crates/a/.cargo/config"] {
        loosens(
            &format!("qf-nested-{}", path.replace('/', "-")),
            "",
            &[(path, "a = 1\n")],
            &[(path, "a = 2\n")],
            &format!("quality file changed: {path}"),
        );
    }
    free(
        "qf-cargo-lookalike",
        "",
        &[("crates/a/cargo/config.toml", "a = 1\n")],
        &[("crates/a/cargo/config.toml", "a = 2\n")],
    );
}

/// Удаление защищённого файла — правка: без трейлера отказ, с трейлером коммит.
#[test]
fn deleting_a_quality_file_is_a_loosening() {
    loosens(
        "qd-file",
        "",
        &[("clippy.toml", "a = 1\n")],
        &[("clippy.toml", GONE)],
        "quality file changed: clippy.toml",
    );
}

/// Удалённый манифест с `[lints]` — правка таблицы линтов.
#[test]
fn deleting_a_manifest_with_lints_is_a_loosening() {
    let member = "[package]\nname = \"a\"\n\n[lints]\nworkspace = true\n";
    loosens(
        "qd-manifest",
        "",
        &[("crates/a/Cargo.toml", member)],
        &[("crates/a/Cargo.toml", GONE)],
        "lints table changed: crates/a/Cargo.toml",
    );
}

/// `git mv clippy.toml sub/clippy.toml` — удаление по старому пути и новый файл по новому: ручка
/// по обоим путям (переименования дерево сравнивает без распознавания).
#[test]
fn moving_a_quality_file_is_a_loosening_by_both_paths() {
    let moved = |name: &str, trailer: Option<&str>| {
        let repo = base(name, "", &[("clippy.toml", "a = 1\n")]);
        tier::rename(&repo, "clippy.toml", "sub/clippy.toml");
        commit_paths(&repo, &["clippy.toml", "sub/clippy.toml"], trailer)
    };
    let bare = moved("qd-move-bare", None);
    assert_eq!(bare.code, 4, "{}", bare.output());
    let out = bare.output();
    assert!(out.contains("loosening-unstated"), "{out}");
    for knob in [
        "quality file changed: clippy.toml",
        "quality file changed: sub/clippy.toml",
    ] {
        assert!(out.contains(knob), "нет ручки «{knob}»: {out}");
    }
    let stated = moved(
        "qd-move-stated",
        Some("Dacc-Loosen: файл перенесён осознанно"),
    );
    assert_eq!(stated.code, 0, "{}", stated.output());
}

/// Элемент-каталог ключа `quality_files` защищает файлы под ним, но не соседа с общим началом имени.
#[test]
fn a_listed_directory_protects_the_files_under_it() {
    let keys = "quality_files = \"tools/nightly\"\n";
    loosens(
        "qdir-under",
        keys,
        &[("tools/nightly/coverage", "a\n")],
        &[("tools/nightly/coverage", "b\n")],
        "quality file changed: tools/nightly/coverage",
    );
    free(
        "qdir-sibling",
        keys,
        &[("tools/nightlyx/a", "a\n")],
        &[("tools/nightlyx/a", "b\n")],
    );
}

/// Элемент с хвостовым `/` — каталог от корня: файлы под ним защищены, а одноимённый каталог глубже
/// и файл с таким именем свободны.
#[test]
fn a_trailing_slash_names_a_directory_from_the_root() {
    let keys = "quality_files = \"ci/\"\n";
    loosens(
        "qslash-under",
        keys,
        &[("ci/run.sh", "a\n")],
        &[("ci/run.sh", "b\n")],
        "quality file changed: ci/run.sh",
    );
    free(
        "qslash-nested",
        keys,
        &[("a/ci/run.sh", "a\n")],
        &[("a/ci/run.sh", "b\n")],
    );
    free("qslash-name", keys, &[("a/ci", "a\n")], &[("a/ci", "b\n")]);
}

/// Элемент с `.` или `..` в пути, абсолютный и пустой — ошибка настройки, а не молчаливое отсутствие защиты.
#[test]
fn a_malformed_key_element_is_refused() {
    for element in ["./a", "a/../b", "/a"] {
        let repo = base("qk-bad", "", &[]);
        repo.write(
            "dacc.toml",
            &format!("{FLOOR}quality_files = \"{element}\"\n"),
        );
        let run = repo.tool(&["status"]);
        let out = run.output();
        assert_ne!(run.code, 0, "{element}: {out}");
        assert!(out.contains("quality_files"), "{element}: {out}");
        assert!(out.contains(element), "{element}: {out}");
    }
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

/// Новый пакет без таблицы линтов не наследует линты рабочего пространства: ручка `lints table
/// missing`; с `[lints]` он по-прежнему `lints table changed`.
#[test]
fn a_new_package_without_a_lint_table_is_a_loosening() {
    let bare = "[package]\nname = \"b\"\nversion = \"0.1.0\"\n";
    loosens(
        "np-bare",
        "",
        &[("Cargo.toml", MANIFEST)],
        &[("crates/b/Cargo.toml", bare)],
        "lints table missing: crates/b/Cargo.toml",
    );
    let inherits = format!("{bare}\n[lints]\nworkspace = true\n");
    loosens(
        "np-inherits",
        "",
        &[("Cargo.toml", MANIFEST)],
        &[("crates/b/Cargo.toml", &inherits)],
        "lints table changed: crates/b/Cargo.toml",
    );
}

/// Виртуальный корень без `[package]`, манифест с `[package]` только в комментарии и правка
/// существующего манифеста без `[lints]` вне таблиц линтов свободны.
#[test]
fn a_manifest_that_is_not_a_new_package_is_free() {
    free(
        "np-virtual",
        "",
        &[],
        &[("crates/Cargo.toml", "[workspace]\nmembers = [\"b\"]\n")],
    );
    free(
        "np-comment",
        "",
        &[],
        &[("crates/b/Cargo.toml", "# [package]\nname = \"b\"\n")],
    );
    let bare = "[package]\nname = \"b\"\nversion = \"0.1.0\"\n";
    free(
        "np-existing",
        "",
        &[("crates/b/Cargo.toml", bare)],
        &[(
            "crates/b/Cargo.toml",
            &format!("{bare}\n[dependencies]\nserde = \"1\"\n"),
        )],
    );
}
