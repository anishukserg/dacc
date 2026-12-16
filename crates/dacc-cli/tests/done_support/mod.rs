//! Общие помощники сценариев `work done`: репозиторий с планом, дефектами и
//! профилем без права loosen, содержание работ, чтение истории.

#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::missing_assert_message,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(unreachable_pub, reason = "LINT-DEBT: 20 мест на 2026-12-15")]

use crate::common::{Run, TempRepo};
use crate::work_support::{minimal_crate, planned_repo};

pub const LIB_AFTER: &str =
    "//! Probe crate for the full gate.\n\n/// Значение.\npub fn value() -> u32 {\n    1\n}\n";

pub const VALUE_TEST: &str =
    "#[test]\nfn value_is_one() {\n    assert_eq!(probe::value(), 1);\n}\n";

/// Профиль без права loosen: приземление есть, ослабление — нет.
pub const PLAIN_PROFILE: &str = "dacc_work::admission!(\"a-plain\",\n    identity: Identity::Human { name: NonEmptyStr::new(\"человек\") },\n    rights: Rights { authorship: true, landing: true, irreversible: true, loosen: false },\n);\n";

/// Работа-дефект w-003 с происхождением Divergence.
pub const DEFECT: &str = "dacc_work::work!(\"w-003\",\n    title: NonEmptyStr::new(\"Починка расхождения\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Divergence { specification: crate::rfc::rfc_001, limitation: crate::limitation::l_001 },\n    taxon: taxon!(Subsystem, Cli),\n    radius: BlastRadius::Local,\n    outcome: NonEmptyStr::new(\"Исход починки.\"),\n);\n";

/// Работа-дефект w-004 с происхождением Defect: RedBefore находится сам.
pub const DEFECT_ORIGIN: &str = "dacc_work::work!(\"w-004\",\n    title: NonEmptyStr::new(\"Починка дефекта\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_001, violated: NonEmptyStr::new(\"значение должно быть починено\") },\n    taxon: taxon!(Subsystem, Cli),\n    radius: BlastRadius::Local,\n    outcome: NonEmptyStr::new(\"Исход починки.\"),\n);\n";

/// Репозиторий с планом, крейтом `probe`, работой-дефектом w-003 и профилем без
/// права loosen; база закоммичена.
pub fn done_repo(name: &str) -> TempRepo {
    let repo = planned_repo(name);
    repo.write("doc/work/w-003.rs", DEFECT);
    repo.write("doc/work/w-004.rs", DEFECT_ORIGIN);
    repo.write("doc/admission/a-plain.rs", PLAIN_PROFILE);
    repo.write(
        "doc/admission/a-loosener.rs",
        &PLAIN_PROFILE
            .replace("a-plain", "a-loosener")
            .replace("loosen: false", "loosen: true"),
    );
    minimal_crate(&repo);
    fold_into_root(&repo);
    repo
}

/// Запись `upgrade!` выпуска 1.0.0.
pub fn upgrade_record(slug: &str, subject: &str, how: &str) -> String {
    format!(
        "use dacc_core::NonEmptyStr;\n\ndacc_work::upgrade!(\"{slug}\",\n    from: NonEmptyStr::new(\"0.0.1\"),\n    to: NonEmptyStr::new(\"1.0.0\"),\n    subject: NonEmptyStr::new(\"{subject}\"),\n    how: NonEmptyStr::new(\"{how}\"),\n);\n"
    )
}

/// CHANGELOG.md с размеченным блоком выпуска 1.0.0 и пунктами `items`.
fn changelog_with(items: &str) -> String {
    format!(
        "# Changelog\n\nВступление.\n\n<!-- dacc:upgrade-notes 1.0.0 -->\n{items}<!-- /dacc:upgrade-notes -->\n\nПосле блока.\n"
    )
}

/// `done_repo` с записью выпуска `u-1-0-0-a` и свежим CHANGELOG.md в корне.
pub fn changelog_repo(name: &str) -> TempRepo {
    let repo = done_repo(name);
    repo.write(
        "doc/upgrade/u-1-0-0-a.rs",
        &upgrade_record("u-1-0-0-a", "release", "do it"),
    );
    repo.write("CHANGELOG.md", &changelog_with("- `release`: do it\n"));
    fold_into_root(&repo);
    repo
}

/// Профили и крейт входят в корневой коммит: выдача прав после корня должна
/// быть приземлена держателем права (l-admission-self-grant), а в корне права
/// — начало истории. Хук не пропускает пополнение корня как расширение прав,
/// поэтому пополнение идёт мимо него.
pub fn fold_into_root(repo: &TempRepo) {
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--amend", "--no-edit", "--no-verify"]);
}

/// Содержание работы w-002: функция и тест на неё.
pub fn feature(repo: &TempRepo) {
    repo.write("src/lib.rs", LIB_AFTER);
    repo.write("tests/value.rs", VALUE_TEST);
}

/// Содержание починки w-003: тест красен на родителе, где нет `fixed()`.
pub fn fix(repo: &TempRepo) {
    repo.write(
        "tests/probe.rs",
        "#[test]\nfn probe_was_red() {\n    assert!(probe::fixed());\n}\n",
    );
    repo.write(
        "src/lib.rs",
        "//! Probe crate for the full gate.\n\n/// Починено.\npub fn fixed() -> bool {\n    true\n}\n",
    );
}

pub fn commits(repo: &TempRepo) -> usize {
    repo.git(&["rev-list", "--count", "HEAD"])
        .trim()
        .parse()
        .expect("число коммитов")
}

pub fn head(repo: &TempRepo) -> String {
    repo.git(&["rev-parse", "HEAD"]).trim().to_owned()
}

/// Журнал в HEAD; пусто, если файла там нет.
pub fn journal_at_head(repo: &TempRepo) -> String {
    if repo.git_code(&["cat-file", "-e", "HEAD:doc/journal.toml"]) == 0 {
        repo.git(&["show", "HEAD:doc/journal.toml"])
    } else {
        String::new()
    }
}

pub fn done(repo: &TempRepo, work: &str, rest: &[&str]) -> Run {
    let mut args = vec!["work", "done", work];
    args.extend(rest);
    repo.tool(&args)
}

/// Отказ: код 1, коммита нет, журнал нетронут, индекс чист.
pub fn assert_refused_untouched(repo: &TempRepo, run: &Run, before: &str, journal: &str) {
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(head(repo), before, "{}", run.output());
    assert_eq!(journal_at_head(repo), journal);
    assert!(
        repo.git(&["status", "--porcelain", "--", "doc/journal.toml"])
            .is_empty(),
        "журнал изменён отказом"
    );
    assert!(
        repo.git(&["diff", "--cached", "--name-only"]).is_empty(),
        "индекс изменён отказом"
    );
}

/// Крейт документов закоммичен: хук pre-commit сворачивает журнал его сборкой.
pub fn with_doc_crate(repo: &TempRepo) {
    write_doc_crate(repo);
    // Новый манифест пакета без таблицы линтов — ручка (w-rules-protection), а приземление судит
    // всю историю после корня: единственный коммит пополняется, корень не судится.
    if repo.git(&["rev-list", "--count", "HEAD"]).trim() == "1" {
        fold_into_root(repo);
    } else {
        repo.commit_work("[CHORE](cli): крейт документов", "w-001");
    }
}

fn write_doc_crate(repo: &TempRepo) {
    repo.write(
        "doc/Cargo.toml",
        "[package]\nname = \"docprobe\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\npath = \"lib.rs\"\n\n[workspace]\n",
    );
    repo.write("doc/lib.rs", "//! Doc probe.\n");
    repo.write(
        "doc/Cargo.lock",
        "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = \"docprobe\"\nversion = \"0.1.0\"\n",
    );
}

/// Журнал с выдуманным приземлением `self` работы w-002 на дерево `tree`.
pub fn forged_journal(tree: &str) -> String {
    let at = "at = \"2026-10-10T10:00:00Z\"";
    format!(
        "[[events]]\nevent = \"started\"\nwork = \"w-002\"\n{at}\n[[events]]\nevent = \"gate\"\nwork = \"w-002\"\n{at}\ngate = \"commit\"\ntree = \"{tree}\"\npassed = \"1\"\ntotal = \"1\"\nattacks = \"0\"\n[[events]]\nevent = \"landed\"\nwork = \"w-002\"\n{at}\ncommit = \"self\"\ntree = \"{tree}\"\n"
    )
}

/// Запись сопровождающего: права 0.6.0 (поля loosen нет) или с loosen.
pub fn maintainer(loosen: bool) -> String {
    let rights = if loosen {
        "authorship: true, landing: true, irreversible: true, loosen: true"
    } else {
        "authorship: true, landing: true, irreversible: true"
    };
    format!(
        "dacc_work::admission!(\"a-maintainer\",\n    identity: Identity::Human {{ name: NonEmptyStr::new(\"сопровождающий\") }},\n    rights: Rights {{ {rights} }},\n);\n"
    )
}

/// Запись другого профиля: приземляет, но ничьих выдач не держит.
pub fn other(loosen: bool) -> String {
    maintainer(loosen).replace("a-maintainer", "a-other")
}
