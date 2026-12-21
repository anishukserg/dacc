//! Журнал называет, кто приземлил работу (работа w-landing-executor, тезис 4
//! DACC.md): события gate и landed несут профиль исполнителя (поле `executor`),
//! который `work land` и `work done` берут из объявленного профиля; приземление
//! без профиля не пишется; калитка не принимает новое событие с исполнителем,
//! которого нет среди записей допуска дерева до коммита; `metrics` считает
//! приземления по исполнителям, `work state` называет приземлившего.
#![expect(clippy::indexing_slicing, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use crate::common;
use crate::done_support;
use crate::work_support;

use common::TempRepo;
use done_support::*;
use work_support::*;

/// Профиль a-x с правом приземления, без права ослабления.
const PROFILE_X: &str = "dacc_work::admission!(\"a-x\",\n    identity: Identity::Agent { model: NonEmptyStr::new(\"модель\"), operator: NonEmptyStr::new(\"оператор\") },\n    rights: Rights { authorship: true, landing: true, irreversible: true, loosen: false },\n);\n";

/// Репозиторий `done_repo` с профилем a-x в корневом коммите и объявленным a-x.
fn x_repo(name: &str) -> TempRepo {
    let repo = done_repo(name);
    repo.write("doc/admission/a-x.rs", PROFILE_X);
    fold_into_root(&repo);
    repo.set_executor("a-x");
    repo
}

/// Тексты событий журнала данного вида.
fn events_of(journal: &str, kind: &str) -> Vec<String> {
    journal
        .split("[[events]]\n")
        .filter(|event| event.starts_with(&format!("event = \"{kind}\"\n")))
        .map(str::to_owned)
        .collect()
}

/// Каждое событие gate и landed журнала HEAD называет исполнителя a-x.
fn assert_named(repo: &TempRepo, work: &str) {
    let journal = journal_at_head(repo);
    for kind in ["gate", "landed"] {
        let events: Vec<String> = events_of(&journal, kind)
            .into_iter()
            .filter(|event| event.contains(&format!("work = \"{work}\"\n")))
            .collect();
        assert_eq!(events.len(), 1, "{kind}: {journal}");
        assert!(
            events[0].contains("executor = \"a-x\"\n"),
            "{kind} без executor: {journal}"
        );
    }
}

/// `work land` пишет профиль в gate и landed.
#[test]
fn land_names_the_executor_in_gate_and_landed() {
    let repo = x_repo("landing-executor-land");
    fix(&repo);
    repo.commit_work("[FIX](cli): починка", "w-003");
    let run = repo.tool(&["work", "land", "w-003"]);
    assert_ok(&run);
    assert_named(&repo, "w-003");
}

/// `work done` пишет профиль в gate и landed.
#[test]
fn done_names_the_executor_in_gate_and_landed() {
    let repo = x_repo("landing-executor-done");
    feature(&repo);
    let run = done(
        &repo,
        "w-002",
        &[
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
        ],
    );
    assert_ok(&run);
    assert_named(&repo, "w-002");
}

/// Приземление без объявленного профиля не пишется (отказ уже в проверке
/// права landing): ни `work land`, ни `work done` журнал не трогают.
#[test]
fn landing_without_a_profile_is_refused_and_writes_nothing() {
    let repo = x_repo("landing-executor-none");
    fix(&repo);
    repo.commit_work("[FIX](cli): починка", "w-003");
    let run = repo.tool_env(&["work", "land", "w-003"], &[("DACC_EXECUTOR", "")]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("landing-denied"), "{}", run.output());
    assert!(
        run.stdout.contains("no executor profile declared"),
        "{}",
        run.output()
    );
    assert_eq!(journal_at_head(&repo), "");

    feature(&repo);
    let before = head(&repo);
    let run = repo.tool_env(
        &[
            "work",
            "done",
            "w-002",
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
        ],
        &[("DACC_EXECUTOR", "")],
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("landing-denied"), "{}", run.output());
    assert_eq!(head(&repo), before);
    assert_eq!(journal_at_head(&repo), "");
}

/// Журнал с новыми событиями w-001 на дереве HEAD без журнала; исполнитель
/// событий gate и landed — `executor` (пусто — поле не пишется).
fn journal_naming(repo: &TempRepo, executor: &str) -> String {
    let commit = head(repo);
    let tree = repo
        .tool(&["journal", "hash", "HEAD"])
        .stdout
        .trim()
        .to_owned();
    let at = "at = \"2026-10-10T10:00:00Z\"";
    let by = if executor.is_empty() {
        String::new()
    } else {
        format!("executor = \"{executor}\"\n")
    };
    format!(
        "[[events]]\nevent = \"started\"\nwork = \"w-001\"\n{at}\n[[events]]\nevent = \"gate\"\nwork = \"w-001\"\n{at}\ngate = \"commit\"\ntree = \"{tree}\"\npassed = \"1\"\ntotal = \"1\"\nattacks = \"0\"\n{by}[[events]]\nevent = \"landed\"\nwork = \"w-001\"\n{at}\ncommit = \"{commit}\"\ntree = \"{tree}\"\n{by}"
    )
}

/// Калитка: исполнитель нового события — запись допуска дерева до коммита.
/// Названный профиль проходит, выдуманный и отсутствующий — отказ с кодом
/// `journal-executor-unknown` и исправлением.
#[test]
fn the_gate_wants_a_known_executor_in_new_events() {
    let repo = x_repo("landing-executor-gate");
    with_doc_crate(&repo);
    // Крейт документов пополнил корень: журнал называет обычный, не корневой коммит.
    repo.commit_work("[CHORE](cli): обычный коммит", "w-001");
    for (executor, ok) in [("a-x", true), ("a-ghost", false), ("", false)] {
        repo.write("doc/journal.toml", &journal_naming(&repo, executor));
        let run = repo.tool(&["gate", "--journal-only"]);
        if ok {
            assert_eq!(run.code, 0, "{}", run.output());
            continue;
        }
        assert_ne!(run.code, 0, "{executor}: {}", run.output());
        assert!(
            run.verdict().contains("[journal-executor-unknown]"),
            "{executor}: {}",
            run.output()
        );
        assert!(run.stdout.contains("executor"), "{}", run.output());
    }
}

/// Прежний журнал без исполнителей принимается: событие, уже лежащее в опоре,
/// не проверяется на поле, а свёртка читает его как есть.
#[test]
fn an_old_journal_without_executors_is_accepted() {
    let repo = x_repo("landing-executor-old");
    with_doc_crate(&repo);
    repo.write("doc/journal.toml", &journal_naming(&repo, ""));
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "прежний журнал"]);
    let run = repo.tool(&["gate", "--journal-only"]);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// `metrics` считает приземления по исполнителям, `work state` называет
/// приземлившего.
#[test]
fn metrics_and_state_name_the_executor() {
    let repo = x_repo("landing-executor-read");
    feature(&repo);
    let run = done(
        &repo,
        "w-002",
        &[
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
        ],
    );
    assert_ok(&run);
    let metrics = repo.tool(&["metrics"]);
    assert_eq!(metrics.code, 0, "{}", metrics.output());
    assert!(
        metrics.stdout.contains("landings by executor: a-x 1\n"),
        "{}",
        metrics.output()
    );
    let json = repo.tool(&["metrics", "--format", "json"]);
    assert!(
        json.stdout
            .contains("\"landings_by_executor\":{\"executors\":{\"a-x\":1},\"unnamed\":0}"),
        "{}",
        json.output()
    );
    let state = state_of(&repo, "w-002");
    assert!(state.contains("(landed by a-x)"), "{state}");
    let json = repo.tool(&["work", "state", "w-002", "--format", "json"]);
    assert!(
        json.stdout.contains("\"landed_by\":\"a-x\""),
        "{}",
        json.output()
    );
}
