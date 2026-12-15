//! Раздел Upgrade notes CHANGELOG.md порождается из записей `upgrade!` (работа
//! w-upgrade-notes-generated, заявка i-changelog-upgrade-notes): `emit changelog`
//! пишет и сверяет размеченные блоки, `commit` перепорождает их, шаг калитки
//! `changelog` отказывает устаревшему блоку и выпуску без блока. Рукописная
//! проза вокруг блоков остаётся как была.
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::panic, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 2 места на 2026-12-15")]

mod common;
mod regen_support;

use common::TempRepo;
use regen_support::{assert_in_head, base, commit, plan};
use std::fs;
use std::path::Path;

const CLOSE: &str = "<!-- /dacc:upgrade-notes -->";

fn open(version: &str) -> String {
    format!("<!-- dacc:upgrade-notes {version} -->")
}

/// Запись `upgrade!` с выпуском `to`.
fn record(slug: &str, to: &str, subject: &str, how: &str) -> String {
    format!(
        "use dacc_core::NonEmptyStr;\n\ndacc_work::upgrade!(\"{slug}\",\n    \
         from: NonEmptyStr::new(\"0.0.1\"),\n    to: NonEmptyStr::new(\"{to}\"),\n    \
         subject: NonEmptyStr::new(\"{subject}\"),\n    how: NonEmptyStr::new(\n        \
         \"{how}\"\n    ),\n);\n"
    )
}

/// Репозиторий из записей `(слаг, выпуск, subject, how)` и текста CHANGELOG.md.
fn repo_with(name: &str, records: &[(&str, &str, &str, &str)], changelog: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    for (slug, to, subject, how) in records {
        repo.write(
            &format!("doc/upgrade/{slug}.rs"),
            &record(slug, to, subject, how),
        );
    }
    repo.write("CHANGELOG.md", changelog);
    repo
}

/// Раздел выпуска с блоком `body` между метками.
fn section(version: &str, body: &str) -> String {
    format!(
        "## {version}\n\n### Upgrade notes\n\nПроза руками.\n\n{}\n{body}{CLOSE}\n\n",
        open(version)
    )
}

fn read(repo: &TempRepo, relative: &str) -> String {
    fs::read_to_string(repo.path(relative)).unwrap_or_else(|e| panic!("{relative}: {e}"))
}

/// Текст между метками блока `version`.
fn block_of(text: &str, version: &str) -> String {
    let head = format!("{}\n", open(version));
    let start = text
        .find(&head)
        .unwrap_or_else(|| panic!("нет блока {version}"))
        + head.len();
    let end = text[start..].find(CLOSE).expect("нет закрывающей метки") + start;
    text[start..end].to_owned()
}

/// Блок 1.0.0 порождается из записей `u-1-0-0-*` байт в байт так, как он записан
/// в CHANGELOG.md репозитория: тот же перенос по 80 знакам, тот же порядок.
#[test]
fn the_1_0_0_block_is_reproduced_byte_for_byte() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let real = fs::read_to_string(root.join("CHANGELOG.md")).expect("CHANGELOG.md репозитория");
    let expected = block_of(&real, "1.0.0");
    assert_ne!(expected.len(), 0);
    let repo = repo_with("upgrade-notes-real", &[], &section("1.0.0", ""));
    let mut copied = 0;
    for entry in fs::read_dir(root.join("doc/upgrade")).expect("doc/upgrade") {
        let entry = entry.expect("запись каталога");
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("u-1-0-0-") && name.ends_with(".rs") {
            repo.write(
                &format!("doc/upgrade/{name}"),
                &fs::read_to_string(entry.path()).expect("запись upgrade!"),
            );
            copied += 1;
        }
    }
    assert_eq!(copied, 24);
    let run = repo.tool(&["emit", "changelog"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let written = block_of(&read(&repo, "CHANGELOG.md"), "1.0.0");
    assert!(written == expected, "блок 1.0.0 расходится с CHANGELOG.md");
    assert!(written.lines().all(|line| line.chars().count() <= 80));
}

/// Перенос жадный по слову, ширина 80 знаков включая отступ: строка ровно в
/// 80 знаков умещается, следующее слово переходит на строку с отступом из двух
/// пробелов; пункт — «- `subject`: how».
#[test]
fn an_item_is_wrapped_greedily_at_80_columns() {
    let words: Vec<String> = (1..=30).map(|n| format!("w{n:02}")).collect();
    let how = words.join(" ");
    let repo = repo_with(
        "upgrade-notes-wrap",
        &[("u-1-0-0-a", "1.0.0", "wrapped", &how)],
        &section("1.0.0", ""),
    );
    assert_eq!(repo.tool(&["emit", "changelog"]).code, 0);
    let expected = format!(
        "- `wrapped`: {}\n  {}\n",
        words[..17].join(" "),
        words[17..].join(" ")
    );
    assert_eq!(expected.lines().next().map(|l| l.chars().count()), Some(80));
    assert_eq!(block_of(&read(&repo, "CHANGELOG.md"), "1.0.0"), expected);
}

/// Проза вокруг блоков и рукописный раздел старого выпуска без меток остаются
/// как были; каждый блок получает записи своего выпуска, внутри — по имени
/// файла записи; повторный запуск ничего не меняет.
#[test]
fn only_the_marked_blocks_are_written_and_the_prose_is_kept() {
    let changelog = format!(
        "# Changelog\n\n## 1.1.0 — unreleased\n\nВступление.\n\n### Upgrade notes\n\n{}\nстарое\n{CLOSE}\n\nПосле блока.\n\n## 1.0.0\n\n{}\n- `old`: stale\n{CLOSE}\n\n### Highlights\n\nТекст.\n\n## 0.6.0\n\n### Upgrade notes\n\n- `old`: hand-written, no markers.\n",
        open("1.1.0"),
        open("1.0.0"),
    );
    let repo = repo_with(
        "upgrade-notes-prose",
        &[
            ("u-1-1-0-b", "1.1.0", "second", "do b"),
            ("u-1-1-0-a", "1.1.0", "first", "do a"),
            ("u-1-0-0-a", "1.0.0", "release", "do it"),
            ("u-0-6-0-a", "0.6.0", "history", "never judged"),
        ],
        &changelog,
    );
    let run = repo.tool(&["emit", "changelog"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let expected = changelog
        .replace("старое\n", "- `first`: do a\n- `second`: do b\n")
        .replace("- `old`: stale\n", "- `release`: do it\n");
    assert_eq!(read(&repo, "CHANGELOG.md"), expected);
    let again = repo.tool(&["emit", "changelog"]);
    assert_eq!(again.code, 0, "{}", again.output());
    assert_eq!(read(&repo, "CHANGELOG.md"), expected);
    let check = repo.tool(&["emit", "changelog", "--check"]);
    assert_eq!(check.code, 0, "{}", check.output());
}

/// `--check` пропускает свежий блок и отказывает кодом `changelog-stale`, когда
/// правлен текст блока или добавлена запись.
#[test]
fn check_refuses_a_stale_block_with_its_code() {
    let repo = repo_with(
        "upgrade-notes-check",
        &[("u-1-0-0-a", "1.0.0", "release", "do it")],
        &section("1.0.0", ""),
    );
    assert_eq!(repo.tool(&["emit", "changelog"]).code, 0);
    let fresh = repo.tool(&["emit", "changelog", "--check"]);
    assert_eq!(fresh.code, 0, "{}", fresh.output());
    let good = read(&repo, "CHANGELOG.md");

    repo.write("CHANGELOG.md", &good.replace("do it", "do something"));
    let edited = repo.tool(&["emit", "changelog", "--check"]);
    assert_eq!(edited.code, 1, "{}", edited.output());
    let json = repo.tool(&["emit", "changelog", "--check", "--format", "json"]);
    assert!(
        json.stdout.contains("\"code\": \"changelog-stale\""),
        "{}",
        json.output()
    );

    repo.write("CHANGELOG.md", &good);
    repo.write(
        "doc/upgrade/u-1-0-0-b.rs",
        &record("u-1-0-0-b", "1.0.0", "added", "later"),
    );
    let added = repo.tool(&["emit", "changelog", "--check"]);
    assert_eq!(added.code, 1, "{}", added.output());
    assert!(
        added.output().contains("changelog-stale"),
        "{}",
        added.output()
    );
}

/// Калитка: блок, не совпадающий с порождением, — отказ шага `changelog` с
/// исправлением `cargo dacc emit changelog`.
#[test]
fn the_gate_refuses_a_stale_block_with_a_fix() {
    let repo = repo_with(
        "upgrade-notes-gate-stale",
        &[("u-1-0-0-a", "1.0.0", "release", "do it")],
        &section("1.0.0", "- `release`: do something\n"),
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: changelog"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict().contains("[changelog-stale]"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("fix: cargo dacc emit changelog"),
        "{}",
        run.output()
    );
}

/// Запись, добавленная без перепорождения, ловится калиткой.
#[test]
fn the_gate_catches_a_record_added_without_regeneration() {
    let repo = repo_with(
        "upgrade-notes-gate-added",
        &[
            ("u-1-0-0-a", "1.0.0", "release", "do it"),
            ("u-1-0-0-b", "1.0.0", "added", "later"),
        ],
        &section("1.0.0", "- `release`: do it\n"),
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: changelog"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("fix: cargo dacc emit changelog"),
        "{}",
        run.output()
    );
}

/// Выпуск записей без размеченного блока — отказ, называющий версию и
/// исправление; `emit` ничего не пишет, пока блока нет.
#[test]
fn a_version_without_a_marked_block_is_refused_by_name() {
    let changelog = section("1.0.0", "");
    let repo = repo_with(
        "upgrade-notes-missing",
        &[
            ("u-1-0-0-a", "1.0.0", "release", "do it"),
            ("u-1-2-0-a", "1.2.0", "next", "do next"),
        ],
        &changelog,
    );
    let run = repo.tool(&["emit", "changelog"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.output().contains("changelog-block"), "{}", run.output());
    assert!(run.output().contains("1.2.0"), "{}", run.output());
    assert_eq!(read(&repo, "CHANGELOG.md"), changelog);

    let gate = repo.tool(&["gate"]);
    assert_eq!(gate.code, 1, "{}", gate.output());
    assert!(
        gate.verdict().starts_with("GATE FAIL: changelog"),
        "{}",
        gate.output()
    );
    assert!(gate.verdict().contains("1.2.0"), "{}", gate.output());
    assert!(
        gate.stdout
            .contains("fix: add the release section of 1.2.0 to CHANGELOG.md"),
        "{}",
        gate.output()
    );
    assert!(
        gate.stdout.contains("<!-- dacc:upgrade-notes 1.2.0 -->"),
        "{}",
        gate.output()
    );
}

/// Выпуск между размеченными тоже нуждается в блоке; выпуск старше самого
/// старого размеченного — рукописная история, её никто не судит.
#[test]
fn history_before_the_oldest_marked_block_is_not_judged() {
    let changelog = format!(
        "{}{}## 0.6.0\n\n### Upgrade notes\n\n- `old`: hand-written.\n",
        section("1.1.0", ""),
        section("1.0.0", "")
    );
    let history = ("u-0-6-0-a", "0.6.0", "old", "hand-written");
    let repo = repo_with(
        "upgrade-notes-history",
        &[("u-1-0-0-a", "1.0.0", "release", "do it"), history],
        &changelog,
    );
    let run = repo.tool(&["emit", "changelog"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(read(&repo, "CHANGELOG.md").ends_with("- `old`: hand-written.\n"));

    repo.write(
        "doc/upgrade/u-1-0-5-a.rs",
        &record("u-1-0-5-a", "1.0.5", "between", "later"),
    );
    let between = repo.tool(&["emit", "changelog", "--check"]);
    assert_eq!(between.code, 1, "{}", between.output());
    assert!(between.output().contains("1.0.5"), "{}", between.output());
}

/// Метки, которые нельзя разобрать, — отказ с номером строки, файл не тронут.
#[test]
fn broken_markers_are_refused_and_nothing_is_written() {
    let open_ok = open("1.0.0");
    let broken = [
        ("unclosed", format!("{open_ok}\n")),
        ("stray-close", format!("{CLOSE}\n")),
        ("nested", format!("{open_ok}\n{}\n{CLOSE}\n", open("1.1.0"))),
        (
            "duplicate",
            format!("{open_ok}\n{CLOSE}\n{open_ok}\n{CLOSE}\n"),
        ),
        (
            "no-version",
            format!("<!-- dacc:upgrade-notes -->\n{CLOSE}\n"),
        ),
    ];
    for (case, text) in broken {
        let repo = repo_with(
            &format!("upgrade-notes-broken-{case}"),
            &[("u-1-0-0-a", "1.0.0", "release", "do it")],
            &text,
        );
        let run = repo.tool(&["emit", "changelog"]);
        assert_eq!(run.code, 1, "{case}: {}", run.output());
        assert!(
            run.output().contains("changelog-block"),
            "{case}: {}",
            run.output()
        );
        assert!(run.output().contains("line "), "{case}: {}", run.output());
        assert_eq!(read(&repo, "CHANGELOG.md"), text, "{case}");
    }
}

/// Нет CHANGELOG.md или в нём нет ни одной метки — у шага нет предмета: проект,
/// не заводивший блоки, калитку не останавливает.
#[test]
fn without_marked_blocks_there_is_nothing_to_judge() {
    let records = [("u-1-0-0-a", "1.0.0", "release", "do it")];
    let plain = "# Changelog\n\n## 1.0.0\n\nРукописный раздел.\n";
    let repo = repo_with("upgrade-notes-unmarked", &records, plain);
    let gate = repo.tool(&["gate"]);
    assert!(
        gate.stdout.contains("changelog: no marked"),
        "{}",
        gate.output()
    );
    assert!(
        !gate.verdict().starts_with("GATE FAIL: changelog"),
        "{}",
        gate.output()
    );
    let emit = repo.tool(&["emit", "changelog"]);
    assert_eq!(emit.code, 0, "{}", emit.output());
    assert_eq!(read(&repo, "CHANGELOG.md"), plain);

    let bare = TempRepo::new("upgrade-notes-no-file");
    bare.write(
        "doc/upgrade/u-1-0-0-a.rs",
        &record("u-1-0-0-a", "1.0.0", "s", "h"),
    );
    let missing = bare.tool(&["emit", "changelog", "--check"]);
    assert_eq!(missing.code, 0, "{}", missing.output());
    assert!(!bare.path("CHANGELOG.md").exists());
}

/// Коммит записи перепорождает CHANGELOG.md и включает его в коммит; коммит, не
/// трогающий блок, его не называет.
#[test]
fn commit_regenerates_the_changelog_and_includes_it() {
    let repo = TempRepo::new("upgrade-notes-commit");
    plan(&repo, false);
    repo.write(
        "doc/upgrade/u-1-0-0-a.rs",
        &record("u-1-0-0-a", "1.0.0", "release", "do it"),
    );
    repo.write("CHANGELOG.md", &section("1.0.0", ""));
    repo.write("tracked.txt", "one\n");
    let emit = repo.tool(&["emit", "changelog"]);
    assert_eq!(emit.code, 0, "{}", emit.output());
    base(&repo);

    repo.write(
        "doc/upgrade/u-1-0-0-b.rs",
        &record("u-1-0-0-b", "1.0.0", "added", "later"),
    );
    let run = commit(&repo, &[], &["doc/upgrade/u-1-0-0-b.rs"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.contains("regenerated: CHANGELOG.md"),
        "{}",
        run.output()
    );
    assert_in_head(&repo, "CHANGELOG.md");
    assert!(repo
        .git(&["show", "HEAD:CHANGELOG.md"])
        .contains("- `added`: later\n"));
    let check = repo.tool(&["emit", "changelog", "--check"]);
    assert_eq!(check.code, 0, "{}", check.output());

    repo.write("tracked.txt", "two\n");
    let quiet = commit(&repo, &[], &["tracked.txt"]);
    assert_eq!(quiet.code, 0, "{}", quiet.output());
    assert!(!quiet.stdout.contains("regenerated:"), "{}", quiet.output());
}

/// `status` называет устаревший CHANGELOG.md с исправлением и выбирает его
/// следующим шагом.
#[test]
fn status_lists_a_stale_changelog_with_its_fix() {
    let repo = repo_with(
        "upgrade-notes-status",
        &[("u-1-0-0-a", "1.0.0", "release", "do it")],
        &section("1.0.0", ""),
    );
    repo.write("doc/journal/README.md", "журнал\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): база"]);
    let run = repo.tool(&["status"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout
            .contains("CHANGELOG.md is stale: cargo dacc emit changelog"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("next: cargo dacc emit changelog\n"),
        "{}",
        run.output()
    );
}
