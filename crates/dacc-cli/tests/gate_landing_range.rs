//! Перепроверка приземлений по диапазону коммитов (работа w-gate-landing-recheck):
//! хук pre-commit обходится `git commit --no-verify`, поэтому CI судит записи
//! журнала всех коммитов диапазона, `gate --journal-only --base <начало> --at
//! <конец>`: каждый коммит, тронувший журнал, — как в хуке, от своего родителя.
//! Честная серия (проверка, `work done`, посторонний коммит) проходит; коммит,
//! дописавший приземление руками, отвергается, как и слияние, написавшее его.

mod common;
mod done_support;
mod independence_support;
mod recheck_support;
mod work_support;

use common::TempRepo;
use done_support::*;
use independence_support::*;
use recheck_support::*;

/// Диапазон от коммита крейта документов: проверка Crate-работы отдельным
/// коммитом, затем `work done` под a-anna (приземление `self`) и посторонний
/// коммит. Возвращает репозиторий и начало диапазона.
fn honest_range(name: &str) -> (TempRepo, String) {
    let repo = recheck_repo(name, &[("w-010", Some("Crate"))]);
    let start = head(&repo);
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
    let run = repo.tool_env(
        &[
            "work",
            "done",
            "w-010",
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
        ],
        &[("DACC_EXECUTOR", "a-anna")],
    );
    work_support::assert_ok(&run);
    repo.write("notes.txt", "заметка\n");
    repo.commit_work("[DOCS](cli): заметка", "w-001");
    (repo, start)
}

/// Калитка по диапазону `<start>..<end>` на рабочем дереве.
fn range_gate(repo: &TempRepo, start: &str, end: &str) -> common::Run {
    repo.tool(&["gate", "--journal-only", "--base", start, "--at", end])
}

/// Коммит с приземлением, дописанным руками мимо хуков.
fn forged_commit(repo: &TempRepo, executor: &str) {
    repo.write("extra.txt", "правка\n");
    repo.commit_work("[FEAT](cli): правка", "w-002");
    let (commit, tree) = (head(repo), tree_of(repo, "HEAD"));
    forge(
        repo,
        &events("w-002", executor, &commit, &tree, Some(executor)),
    );
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[PLAN](cli): журнал",
        "-m",
        "Dacc-Work: w-001",
    ]);
}

/// Серия честных коммитов: проверка появилась в диапазоне, а `self` внесён не
/// последним коммитом. Судя всё от одной опоры, калитка отказала бы такому
/// приземлению `self`.
#[test]
fn an_honest_range_passes_commit_by_commit() {
    let (repo, start) = honest_range("range-honest");
    assert_passes(&range_gate(&repo, &start, "HEAD"));
}

/// Коммит диапазона, дописавший приземление руками, отвергается кодом
/// приземления и называет запись; диапазон до него проходит.
#[test]
fn a_forged_landing_inside_the_range_is_refused() {
    let (repo, start) = honest_range("range-forged");
    let before = head(&repo);
    forged_commit(&repo, "a-nolanding");
    let run = range_gate(&repo, &start, "HEAD");
    assert_rechecked(&run, "landing-denied");
    assert!(run.stdout.contains("a-nolanding"), "{}", run.output());

    // Контроль: тот же диапазон без отвергнутого коммита проходит, а профиль с
    // правом приземляет тем же коммитом.
    repo.git(&["checkout", "-q", &before]);
    assert_passes(&range_gate(&repo, &start, &before));
}

/// Слияние, написавшее приземление в журнал само, судится так же; слияние без
/// своих событий — нет.
#[test]
fn a_landing_written_by_a_merge_commit_is_refused() {
    let repo = recheck_repo("range-merge", &[]);
    let start = head(&repo);
    repo.git(&["checkout", "-q", "-b", "side"]);
    feature(&repo);
    repo.commit_work("[FEAT](cli): значение", "w-002");
    let (side, tree) = (head(&repo), tree_of(&repo, "HEAD"));
    repo.git(&["checkout", "-q", "-"]);
    repo.write("notes.txt", "заметка\n");
    repo.commit_work("[DOCS](cli): заметка", "w-001");
    repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    let message = [
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): слияние",
        "-m",
        "Dacc-Work: w-001",
    ];

    // Слияние без записей журнала проходит.
    repo.git(&message);
    assert_passes(&range_gate(&repo, &start, "HEAD"));

    // Слияние, написавшее приземление стороны руками, — нет.
    repo.git(&["reset", "-q", "--hard", "HEAD^"]);
    repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    forge(
        &repo,
        &events("w-002", "a-nolanding", &side, &tree, Some("a-nolanding")),
    );
    repo.git(&["add", "-A"]);
    repo.git(&message);
    assert_rechecked(&range_gate(&repo, &start, "HEAD"), "landing-denied");
}

/// Cargo.lock крейта-основы с закреплённой версией dacc-work.
fn lock_pinning(version: &str) -> String {
    let lock = common::minimal_crate_files()
        .into_iter()
        .find(|(path, _)| *path == "Cargo.lock")
        .map(|(_, text)| text)
        .expect("Cargo.lock крейта");
    format!("{lock}\n[[package]]\nname = \"dacc-work\"\nversion = \"{version}\"\n")
}

/// Закрепляет в Cargo.lock версию dacc-work коммитом работы w-001.
fn pin(repo: &TempRepo, version: &str) {
    repo.write("Cargo.lock", &lock_pinning(version));
    repo.write("pin.txt", &format!("{version}\n"));
    repo.commit_work("[CHORE](cli): версия инструмента", "w-001");
}

/// Диапазон: закрепление версии `version`, коммит с приземлением, дописанным
/// руками, и закрепление версии инструмента на конце (калитка сверяет версию
/// проверяемого дерева). Возвращает репозиторий, начало диапазона и коммит
/// работы, чьё приземление записано.
fn pinned_range(name: &str, version: &str) -> (TempRepo, String, String) {
    let repo = recheck_repo(name, &[]);
    let start = head(&repo);
    pin(&repo, version);
    forged_commit(&repo, "a-nolanding");
    let work = repo.git(&["rev-parse", "HEAD^"]).trim().to_owned();
    if version != env!("CARGO_PKG_VERSION") {
        pin(&repo, env!("CARGO_PKG_VERSION"));
    }
    (repo, start, work)
}

/// Диапазон судит коммит, лишь если тот закрепляет dacc-work не ниже версии
/// правила (`version::NEXT_RELEASE`, 1.0.0): правило не имеет обратной силы, и
/// первая отправка после его появления не наказывает приземления, которые ему
/// предшествовали. Хук pre-commit судит создаваемый коммит всегда.
#[test]
fn a_range_commit_pinning_the_tool_below_the_rule_is_not_judged() {
    let (repo, start, work) = pinned_range("range-pin-old", "0.6.0");
    assert_passes(&range_gate(&repo, &start, "HEAD"));

    // Тот же журнал в создаваемом коммите того же дерева судится. Создаваемый
    // коммит делает текущий инструмент и закрепляет его версию (иначе калитка
    // откажет раньше, tool-version-drift): версия выпуска правила и версия
    // инструмента совпали, поэтому судится он без условий.
    repo.git(&["checkout", "-q", &work]);
    repo.write("Cargo.lock", &lock_pinning(env!("CARGO_PKG_VERSION")));
    let tree = tree_of(&repo, "HEAD");
    forge(
        &repo,
        &events("w-002", "a-nolanding", &work, &tree, Some("a-nolanding")),
    );
    assert_rechecked(&gate(&repo), "landing-denied");
}

/// Контроль: тот же коммит, закрепляющий версию правила, судится.
#[test]
fn a_range_commit_pinning_the_rule_version_is_judged() {
    let (repo, start, _) = pinned_range("range-pin-new", "1.0.0");
    assert_rechecked(&range_gate(&repo, &start, "HEAD"), "landing-denied");
}
