//! Общие помощники сценариев перепроверки приземлений в журнале (работа
//! w-gate-landing-recheck): репозиторий с профилем без права приземления и
//! крейтом документов, дописанные руками события, вердикты калитки.

#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::format_push_string,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(unreachable_pub, reason = "LINT-DEBT: 12 мест на 2026-12-15")]

use crate::common::{Run, TempRepo};
use crate::done_support::*;
use crate::independence_support::*;

pub const AT: &str = "at = \"2026-10-10T10:00:00Z\"";

/// Запись профиля допуска: человек с данным именем и правами.
pub fn profile(slug: &str, landing: bool, loosen: bool) -> String {
    format!(
        "dacc_work::admission!(\"{slug}\",\n    identity: Identity::Human {{ name: NonEmptyStr::new(\"Имя {slug}\") }},\n    rights: Rights {{ authorship: true, landing: {landing}, irreversible: true, loosen: {loosen} }},\n);\n"
    )
}

/// Репозиторий сценариев `indep_repo` с профилем a-nolanding без права
/// приземления в корневом коммите и закоммиченным крейтом документов, который
/// сворачивает журнал в калитке.
pub fn recheck_repo(name: &str, works: &[(&str, Option<&str>)]) -> TempRepo {
    let repo = indep_repo(name, works);
    repo.write(
        "doc/admission/a-nolanding.rs",
        &profile("a-nolanding", false, false),
    );
    fold_into_root(&repo);
    with_doc_crate(&repo);
    repo
}

/// Хэш дерева ревизии без журнала — через инструмент.
pub fn tree_of(repo: &TempRepo, revision: &str) -> String {
    let run = repo.tool(&["journal", "hash", revision]);
    assert_eq!(run.code, 0, "{}", run.output());
    run.stdout.trim().to_owned()
}

fn by(executor: &str) -> String {
    format!("executor = \"{executor}\"\n")
}

/// События gate и landed работы `work` на коммит `commit` и дерево `tree`;
/// `started` — исполнитель события started, если журнал его ещё не несёт.
pub fn events(
    work: &str,
    executor: &str,
    commit: &str,
    tree: &str,
    started: Option<&str>,
) -> String {
    let mut text = String::new();
    if let Some(author) = started {
        text.push_str(&format!(
            "[[events]]\nevent = \"started\"\nwork = \"{work}\"\n{AT}\n{}",
            by(author)
        ));
    }
    text.push_str(&format!(
        "[[events]]\nevent = \"gate\"\nwork = \"{work}\"\n{AT}\ngate = \"commit\"\ntree = \"{tree}\"\npassed = \"1\"\ntotal = \"1\"\nattacks = \"0\"\n{}[[events]]\nevent = \"landed\"\nwork = \"{work}\"\n{AT}\ncommit = \"{commit}\"\ntree = \"{tree}\"\n{}",
        by(executor),
        by(executor)
    ));
    text
}

/// Журнал рабочего дерева: прежний текст из HEAD и дописанные руками события.
pub fn forge(repo: &TempRepo, added: &str) {
    repo.write(
        "doc/journal.toml",
        &format!("{}{added}", journal_at_head(repo)),
    );
}

/// Калитка журнала на рабочем дереве против HEAD.
pub fn gate(repo: &TempRepo) -> Run {
    repo.tool(&["gate", "--journal-only"])
}

/// Калитка отказала кодом приземления, и отказ назван найденным в журнале.
pub fn assert_rechecked(run: &Run, code: &str) {
    assert_ne!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().contains(&format!("[{code}]")),
        "ожидался {code}: {}",
        run.output()
    );
    assert!(
        run.verdict().contains("journal landing recheck"),
        "отказ не назван перепроверкой журнала: {}",
        run.output()
    );
}

pub fn assert_passes(run: &Run) {
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("GATE OK"), "{}", run.output());
}

/// Закоммитить правку ослабляющим коммитом работы `work`: в список исключений
/// дописана строка известного долга.
pub fn loosening_commit(repo: &TempRepo, work: &str) -> String {
    repo.write("dacc.allow", "r-file-size\tsrc/big.rs\t600\tw-001\n");
    repo.git(&["add", "-A"]);
    let trailers = format!("Dacc-Work: {work}\nDacc-Loosen: осознанное решение");
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): долг", "-m", &trailers]);
    head(repo)
}

/// Cargo.lock крейта-основы с закреплённой версией dacc-work.
pub fn lock_pinning(version: &str) -> String {
    let lock = crate::common::minimal_crate_files()
        .into_iter()
        .find(|(path, _)| *path == "Cargo.lock")
        .map(|(_, text)| text)
        .expect("Cargo.lock крейта");
    format!("{lock}\n[[package]]\nname = \"dacc-work\"\nversion = \"{version}\"\n")
}

/// Закрепляет в Cargo.lock версию dacc-work коммитом работы w-001.
pub fn pin(repo: &TempRepo, version: &str) {
    repo.write("Cargo.lock", &lock_pinning(version));
    repo.write("pin.txt", &format!("{version}\n"));
    repo.commit_work("[CHORE](cli): версия инструмента", "w-001");
}
