//! Проверка и блоки Upgrade notes (ADR-2026-066, работа
//! w-upgrade-notes-generated): `work done` перепорождает блоки CHANGELOG.md после
//! чтения проверяющего, и дерево приземления отличается от проверенного в этом
//! файле. Прощается ровно содержимое размеченных блоков: деревья равны, если в
//! обоих заменить содержимое каждого блока пустотой (метки остаются). Проза
//! вне блоков остаётся проверенной, снятая или сломанная метка — расхождение.

use crate::common;
use crate::done_support;
use crate::independence_support;
use crate::work_support;

use common::{Run, TempRepo};
use done_support::{assert_refused_untouched, feature, fold_into_root, head, journal_at_head};
use independence_support::*;

const OPEN: &str = "<!-- dacc:upgrade-notes 1.0.0 -->";
const CLOSE: &str = "<!-- /dacc:upgrade-notes -->";

fn record(slug: &str, subject: &str, how: &str) -> String {
    format!(
        "use dacc_core::NonEmptyStr;\n\ndacc_work::upgrade!(\"{slug}\",\n    from: NonEmptyStr::new(\"0.0.1\"),\n    to: NonEmptyStr::new(\"1.0.0\"),\n    subject: NonEmptyStr::new(\"{subject}\"),\n    how: NonEmptyStr::new(\"{how}\"),\n);\n"
    )
}

fn changelog() -> String {
    format!("# Changelog\n\nВступление.\n\n{OPEN}\n- `release`: do it\n{CLOSE}\n\nПосле блока.\n")
}

/// Работа w-010 радиуса Crate, начатая a-opus; в корне — запись выпуска и
/// свежий CHANGELOG.md с блоком.
fn started(name: &str) -> TempRepo {
    let repo = indep_repo(name, &[("w-010", Some("Crate"))]);
    repo.write(
        "doc/upgrade/u-1-0-0-a.rs",
        &record("u-1-0-0-a", "release", "do it"),
    );
    repo.write("CHANGELOG.md", &changelog());
    fold_into_root(&repo);
    start(&repo, "w-010", "a-opus");
    repo
}

/// `work done` работы w-010 от профиля `landing`; `extra` — флаги перед путями.
fn done_as(repo: &TempRepo, landing: &str, extra: &[&str], paths: &[&str]) -> Run {
    let mut args = vec!["work", "done", "w-010", "-m", "[FEAT](cli): значение"];
    args.extend_from_slice(extra);
    args.push("--");
    args.extend_from_slice(paths);
    repo.tool_env(&args, &[("DACC_EXECUTOR", landing)])
}

const CODE: [&str; 2] = ["src/lib.rs", "tests/value.rs"];

/// Отказ `review-stale`, названный по пути CHANGELOG.md, и никаких следов.
fn assert_stale_over_changelog(repo: &TempRepo, run: &Run, before: &str, journal: &str) {
    assert_refused_untouched(repo, run, before, journal);
    assert!(run.stdout.contains("review-stale"), "{}", run.output());
    let out = run.output();
    assert!(out.contains("v-001"), "{out}");
    assert!(out.contains("CHANGELOG.md"), "{out}");
}

/// Проверка прочитала снимок, где запись выпуска уже есть, а блок ещё нет;
/// `work done` порождает блок и включает файл в коммит. Дерево приземления
/// отличается от проверенного только содержимым блока: проверка засчитана.
#[test]
fn a_regenerated_block_does_not_make_the_review_stale() {
    let repo = started("cl-bind-regen");
    feature(&repo);
    repo.write(
        "doc/upgrade/u-1-0-0-b.rs",
        &record("u-1-0-0-b", "added", "later"),
    );
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);

    let paths = [CODE[0], CODE[1], "doc/upgrade/u-1-0-0-b.rs"];
    let run = done_as(&repo, "a-anna", &[], &paths);
    work_support::assert_ok(&run);
    assert!(
        run.stdout.contains("regenerated: CHANGELOG.md"),
        "{}",
        run.output()
    );
    let text = repo.git(&["show", "HEAD:CHANGELOG.md"]);
    assert!(text.contains("- `added`: later\n"), "{text}");
    assert!(text.contains("Вступление.") && text.contains("После блока."));
    let journal = journal_at_head(&repo);
    assert!(
        journal.contains("event = \"landed\"\nwork = \"w-010\""),
        "{journal}"
    );
}

/// Проза вне блоков — проверенный текст: правка после чтения проверяющим —
/// расхождение, названное по файлу.
#[test]
fn prose_outside_the_blocks_edited_after_the_review_is_a_divergence() {
    let repo = started("cl-bind-prose");
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
    let edited = changelog().replace("После блока.", "Переписано после проверки.");
    repo.write("CHANGELOG.md", &edited);
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let paths = [CODE[0], CODE[1], "CHANGELOG.md"];
    let run = done_as(&repo, "a-anna", &[], &paths);
    assert_stale_over_changelog(&repo, &run, &before, &journal);
}

/// Метка — часть проверенного текста: снятая, сломанная или с иной версией
/// она остаётся расхождением даже у держателя права loosen с трейлером.
#[test]
fn a_marker_removed_or_broken_after_the_review_is_a_divergence() {
    let mangled = [
        (
            "both",
            changelog()
                .replace(&format!("{OPEN}\n"), "")
                .replace(&format!("{CLOSE}\n"), ""),
        ),
        ("closing", changelog().replace(&format!("{CLOSE}\n"), "")),
        (
            "version",
            changelog().replace(OPEN, "<!-- dacc:upgrade-notes 1.0.1 -->"),
        ),
    ];
    for (case, text) in mangled {
        let repo = started(&format!("cl-bind-marker-{case}"));
        feature(&repo);
        add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
        repo.write("CHANGELOG.md", &text);
        let (before, journal) = (head(&repo), journal_at_head(&repo));

        let paths = [CODE[0], CODE[1], "CHANGELOG.md"];
        let run = done_as(
            &repo,
            "a-loosener",
            &["--trailer", "Dacc-Loosen: осознанное решение"],
            &paths,
        );
        assert_stale_over_changelog(&repo, &run, &before, &journal);
    }
}
