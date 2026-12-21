//! Размеченный блок Upgrade notes как ручка ослабления (ADR-2026-061, работа
//! w-upgrade-notes-generated): шаг калитки `changelog` судит записи выпусков не
//! старше самого старого размеченного блока, поэтому снять блок — значит
//! сузить, что судится. Блок, который был в родителе и которого нет в коммите,
//! — ослабление и требует трейлер `Dacc-Loosen`; добавить блок, править прозу и
//! менять содержимое блока свободно.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;

use common::{Run, TempRepo};

const TAXONOMY: &str = "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n}\n";
const WORK: &str = "dacc_work::work!(\"w-dec\",\n    title: NonEmptyStr::new(\"Решение\"),\n    origin: WorkOrigin::Decision { adr: crate::adr::a_x },\n);\n";
const LOCK: &str = "version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"1.0.0\"\n";

const OPEN_110: &str = "<!-- dacc:upgrade-notes 1.1.0 -->";
const OPEN_100: &str = "<!-- dacc:upgrade-notes 1.0.0 -->";
const CLOSE: &str = "<!-- /dacc:upgrade-notes -->";

/// CHANGELOG с блоками 1.1.0 и 1.0.0 и прозой вокруг.
fn changelog() -> String {
    format!(
        "# Changelog\n\n## 1.1.0\n\nПроза.\n\n{OPEN_110}\n- `new`: do\n{CLOSE}\n\n## 1.0.0\n\n{OPEN_100}\n- `old`: do\n{CLOSE}\n\nХвост.\n"
    )
}

/// Базовый коммит с CHANGELOG.md и хуком commit-msg.
fn base(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/work/w-dec.rs", WORK);
    repo.write("Cargo.lock", LOCK);
    // Дерево закрепляет dacc-work 1.0.0: инструмент той же версии (ADR-2026-076).
    repo.set_tool_version("1.0.0");
    repo.write("dacc.toml", "doctest_floor = \"47\"\n");
    repo.write("CHANGELOG.md", &changelog());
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

/// Коммит CHANGELOG.md: `text` — новое содержимое, `None` — файл удалён.
fn change(name: &str, text: Option<&str>, trailer: Option<&str>) -> Run {
    let repo = base(name);
    match text {
        Some(text) => repo.write("CHANGELOG.md", text),
        None => std::fs::remove_file(repo.path("CHANGELOG.md")).expect("файл удалён"),
    }
    let extra = trailer.map(|t| format!("{t}\n")).unwrap_or_default();
    let file = repo.outside(
        "message.txt",
        &format!("[FEAT](cli): журнал изменений\n\nDacc-Work: w-dec\n{extra}"),
    );
    repo.tool(&[
        "commit",
        "--no-regen",
        "-F",
        file.to_str().expect("путь в UTF-8"),
        "--",
        "CHANGELOG.md",
    ])
}

/// Без трейлера — отказ `loosening-unstated`, называющий ручку; с трейлером —
/// принято.
fn loosens(name: &str, text: Option<&str>, knob: &str) {
    let run = change(&format!("{name}-bare"), text, None);
    assert_eq!(run.code, 4, "{}", run.output());
    let out = run.output();
    assert!(out.contains("loosening-unstated"), "{out}");
    assert!(out.contains(knob), "{out}");
    let run = change(
        &format!("{name}-stated"),
        text,
        Some("Dacc-Loosen: раздел переехал в другой файл"),
    );
    assert_eq!(run.code, 0, "{}", run.output());
}

fn frees(name: &str, text: &str) {
    let run = change(name, Some(text), None);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// CHANGELOG, где блок 1.0.0 записан как `old_block`, а блок 1.1.0 — как есть.
fn with_old_block(old_block: &str) -> String {
    format!(
        "# Changelog\n\n## 1.1.0\n\nПроза.\n\n{OPEN_110}\n- `new`: do\n{CLOSE}\n\n## 1.0.0\n\n{old_block}\nХвост.\n"
    )
}

/// Снять блок вместе с метками — ослабление, названное версией блока.
#[test]
fn removing_a_marked_block_is_a_loosening() {
    loosens(
        "changelog-block-removed",
        Some(&with_old_block("- `old`: do\n")),
        "changelog block removed (1.0.0)",
    );
}

/// Метки, испорченные так, что строка перестала быть меткой, снимают блок тихо
/// для разбора файла — ручка называет это снятием.
#[test]
fn a_marker_that_stops_being_a_marker_removes_the_block() {
    let indented = format!("  {OPEN_100}\n- `old`: do\n  {CLOSE}\n");
    loosens(
        "changelog-block-mangled",
        Some(&with_old_block(&indented)),
        "changelog block removed (1.0.0)",
    );
}

/// Версия метки сменена: блок прежней версии исчез, а новый — свободно.
#[test]
fn renaming_the_version_of_a_marker_removes_the_old_block() {
    let renamed = changelog().replace(OPEN_110, "<!-- dacc:upgrade-notes 1.1.1 -->");
    loosens(
        "changelog-block-renamed",
        Some(&renamed),
        "changelog block removed (1.1.0)",
    );
}

/// Файл удалён целиком: исчезли все блоки, каждый назван.
#[test]
fn deleting_the_changelog_removes_every_block() {
    let run = change("changelog-block-deleted", None, None);
    assert_eq!(run.code, 4, "{}", run.output());
    let out = run.output();
    assert!(out.contains("changelog block removed (1.0.0)"), "{out}");
    assert!(out.contains("changelog block removed (1.1.0)"), "{out}");
}

/// Ужесточение и правки, не снимающие блок, трейлера не требуют.
#[test]
fn adding_a_block_and_editing_around_blocks_are_free() {
    let added = format!(
        "{}\n## 1.2.0\n\n<!-- dacc:upgrade-notes 1.2.0 -->\n{CLOSE}\n",
        changelog()
    );
    frees("changelog-block-added", &added);
    frees(
        "changelog-prose-edited",
        &changelog().replace("Проза.", "Другая проза."),
    );
    // Содержимое блока — дело калитки (свежесть), а не ручки: блок на месте.
    frees(
        "changelog-block-content",
        &changelog().replace("- `old`: do\n", ""),
    );
}
