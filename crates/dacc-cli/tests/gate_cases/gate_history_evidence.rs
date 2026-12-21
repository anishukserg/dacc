//! Восстановление из истории судится калиткой (работа w-history-evidence, заявка
//! i-history-evidence, четвёртая находка v-gate-landing-recheck): новое событие
//! landed с `evidence = "history"` не несёт ни прав, ни независимости, поэтому
//! калитка принимает его, только если оно записано так, как пишет его
//! `cargo dacc journal import`: коммитом одного журнала, для работы без других
//! событий, на коммит из истории до коммита записи, которому не принадлежит
//! другая работа и до которого журнал не начинался. Прежние события, уже
//! лежащие в опоре, не судятся, а диапазон не судит коммиты, закрепившие
//! dacc-work ниже версии правила.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 4 места на 2026-12-15")]

use crate::common;
use crate::done_support;
use crate::independence_support;
use crate::recheck_support;
use crate::work_support;

use common::{Run, TempRepo};
use done_support::*;
use independence_support::*;
use recheck_support::*;
use std::fs;

const CODE: &str = "history-evidence-invalid";

/// Приземление из истории работы `work` на коммит `commit`, записанное руками.
fn history(work: &str, commit: &str, tree: &str) -> String {
    format!(
        "[[events]]\nevent = \"landed\"\nwork = \"{work}\"\n{AT}\ncommit = \"{commit}\"\ntree = \"{tree}\"\nevidence = \"history\"\n"
    )
}

/// Отказ шага журнала кодом восстановления из истории; `why` — часть текста
/// причины, `fix:` с исправлением стоит перед вердиктом.
fn assert_history_refused(run: &Run, why: &str) {
    assert_ne!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().contains(&format!("[{CODE}]")),
        "ожидался {CODE}: {}",
        run.output()
    );
    assert!(run.stdout.contains(why), "нет «{why}»: {}", run.output());
    assert!(
        run.stdout.contains("fix: restore from history only"),
        "нет исправления: {}",
        run.output()
    );
}

/// Репозиторий, где работа w-002 сделана до журнала: событий нет, коммит работы
/// несёт её трейлер. Возвращает репозиторий, коммит работы и его дерево.
fn pre_journal(name: &str) -> (TempRepo, String, String) {
    let repo = recheck_repo(name, &[("w-010", None)]);
    feature(&repo);
    repo.commit_work("[FEAT](cli): значение", "w-002");
    let (commit, tree) = (head(&repo), tree_of(&repo, "HEAD"));
    (repo, commit, tree)
}

/// Коммит без трейлера — история до трейлеров.
fn untrailed(repo: &TempRepo) -> String {
    repo.write("old.txt", "до трейлеров\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "старый коммит"]);
    head(repo)
}

/// Коммит всего рабочего дерева мимо хуков, трейлер основания — w-001.
fn forced(repo: &TempRepo, subject: &str) {
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        subject,
        "-m",
        "Dacc-Work: w-001",
    ]);
}

/// Приземление из истории, дописанное руками в журнал без других правок,
/// неотличимо от записи `journal import`: подтверждение человека калитка не
/// проверяет, и этот случай — граница, а не отказ.
#[test]
fn a_journal_only_restoration_of_a_pre_journal_work_passes() {
    let (repo, commit, tree) = pre_journal("history-boundary");
    forge(&repo, &history("w-002", &commit, &tree));
    assert_passes(&gate(&repo));
}

/// Работа без коммита с её трейлером не приземляется из истории чужим коммитом.
#[test]
fn a_landing_for_a_work_without_a_commit_of_its_own_is_refused() {
    let repo = recheck_repo("history-no-commit", &[]);
    // Коммит крейта документов несёт трейлер w-001, а приземляется w-002.
    let (commit, tree) = (head(&repo), tree_of(&repo, "HEAD"));
    forge(&repo, &history("w-002", &commit, &tree));
    assert_history_refused(&gate(&repo), "is based on work w-001");

    // Контроль: работе w-001 тот же коммит принадлежит.
    forge(&repo, &history("w-001", &commit, &tree));
    assert_passes(&gate(&repo));
}

/// Начатая работа не восстанавливается из истории: коммит новее события started.
#[test]
fn a_landing_claiming_a_commit_newer_than_the_start_is_refused() {
    let repo = recheck_repo("history-started", &[]);
    start(&repo, "w-002", "a-anna");
    feature(&repo);
    repo.commit_work("[FEAT](cli): значение", "w-002");
    let (commit, tree) = (head(&repo), tree_of(&repo, "HEAD"));
    forge(&repo, &history("w-002", &commit, &tree));
    let run = gate(&repo);
    assert_history_refused(&run, "has other events in the journal");
    assert!(run.stdout.contains("journal.toml#0"), "{}", run.output());
}

/// Коммит работы без событий, сделанный после начала журнала, — не история:
/// работу надо было вести командами, а не восстанавливать.
#[test]
fn a_commit_made_after_the_journal_began_is_refused() {
    let repo = recheck_repo("history-late", &[("w-010", None)]);
    start(&repo, "w-010", "a-anna");
    feature(&repo);
    repo.commit_work("[FEAT](cli): значение", "w-002");
    let (commit, tree) = (head(&repo), tree_of(&repo, "HEAD"));
    forge(&repo, &history("w-002", &commit, &tree));
    assert_history_refused(&gate(&repo), "does not predate the journal");
}

/// Работа, часть коммитов которой сделана после начала журнала, не
/// восстанавливается по её старому коммиту: приземление названо бы раньше работы.
#[test]
fn an_older_commit_does_not_hide_a_later_commit_of_the_work() {
    let (repo, old, tree) = pre_journal("history-straddle");
    start(&repo, "w-010", "a-anna");
    repo.write("src/more.rs", "//! Ещё.\n");
    repo.commit_work("[FEAT](cli): ещё", "w-002");
    forge(&repo, &history("w-002", &old, &tree));
    assert_history_refused(&gate(&repo), "that does not predate the journal");
}

/// Контроль: коммит работы сделан до журнала, а в журнале к тому времени уже
/// есть события других работ, — это восстановление, которое проходит.
#[test]
fn a_commit_made_before_the_journal_began_passes_when_it_has_events() {
    let (repo, commit, tree) = pre_journal("history-second");
    start(&repo, "w-010", "a-anna");
    forge(&repo, &history("w-002", &commit, &tree));
    assert_passes(&gate(&repo));
}

/// Приземление вместе с содержанием в одном коммите — не запись импорта.
#[test]
fn a_landing_written_together_with_code_is_refused() {
    let (repo, commit, tree) = pre_journal("history-with-code");
    forge(&repo, &history("w-002", &commit, &tree));
    repo.write("extra.txt", "правка\n");
    let run = gate(&repo);
    assert_history_refused(&run, "also changes extra.txt");

    // Контроль: журнал без правки проходит.
    fs::remove_file(repo.path("extra.txt")).expect("правка убрана");
    assert_passes(&gate(&repo));
}

/// Ветвь, отведённая до журнала и влитая после его начала, — не история: её
/// коммит не лежит в истории раньше первого коммита с событиями.
#[test]
fn a_branch_merged_after_the_journal_began_is_not_history() {
    let repo = recheck_repo("history-late-branch", &[("w-010", None)]);
    repo.git(&["checkout", "-q", "-b", "side"]);
    feature(&repo);
    repo.commit_work("[FEAT](cli): значение", "w-002");
    let (side, tree) = (head(&repo), tree_of(&repo, "HEAD"));
    repo.git(&["checkout", "-q", "-"]);
    start(&repo, "w-010", "a-anna");
    repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    forced(&repo, "[CHORE](cli): слияние");
    forge(&repo, &history("w-002", &side, &tree));
    assert_history_refused(&gate(&repo), "does not predate the journal");
}

/// Порождённое проектом (`derived_paths`) команда коммита включает в коммит
/// импорта сама: оно не делает его коммитом содержания.
#[test]
fn files_the_project_derives_do_not_make_a_commit_of_content() {
    let (repo, commit, tree) = pre_journal("history-derived");
    repo.write(
        "dacc.toml",
        "doctest_floor = \"0\"\nderived_paths = \"gen\"\n",
    );
    forced(&repo, "[CHORE](cli): порождённое");
    forge(&repo, &history("w-002", &commit, &tree));
    repo.write("gen/page.md", "порождённое\n");
    assert_passes(&gate(&repo));

    repo.write("other/page.md", "содержание\n");
    assert_history_refused(&gate(&repo), "also changes other/page.md");
}

/// Коммит на ветви, которой нет в истории опоры.
#[test]
fn a_commit_outside_the_history_is_refused() {
    let repo = recheck_repo("history-outside", &[]);
    repo.git(&["checkout", "-q", "-b", "side"]);
    feature(&repo);
    repo.commit_work("[FEAT](cli): значение", "w-002");
    let (side, tree) = (head(&repo), tree_of(&repo, "HEAD"));
    repo.git(&["checkout", "-q", "-"]);
    forge(&repo, &history("w-002", &side, &tree));
    assert_history_refused(&gate(&repo), "is not in the history before");
}

/// Прежнее событие в опоре не судится, даже если новое такое же отвергнуто.
#[test]
fn an_old_history_landing_stays_exempt() {
    let (repo, commit, tree) = pre_journal("history-old");
    forge(&repo, &history("w-002", &commit, &tree));
    repo.write("extra.txt", "правка\n");
    forced(&repo, "[PLAN](cli): прежний журнал");
    assert_passes(&gate(&repo));
}

/// Журнал рабочего дерева с дописанными руками событиями: в слиянии он не равен
/// журналу HEAD, поэтому `forge` здесь не годится.
fn append(repo: &TempRepo, added: &str) {
    let text = fs::read_to_string(repo.path("doc/journal.toml")).expect("журнал");
    repo.write("doc/journal.toml", &format!("{text}{added}"));
}

/// Приземление главной ветки из истории: её коммит HEAD несёт трейлер w-001.
fn own_landing(repo: &TempRepo) -> String {
    history("w-001", &head(repo), &tree_of(repo, "HEAD"))
}

/// Слияние в процессе приносит приземление ветки, которое судили на ветке;
/// приземление, написанное в самом слиянии, — отвергается.
#[test]
fn a_merge_in_progress_judges_only_what_it_writes() {
    let (repo, _, _) = side_import("history-merge");
    repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    assert_passes(&gate(&repo));

    append(&repo, &own_landing(&repo));
    assert_history_refused(&gate(&repo), "written by a merge");
}

/// Репозиторий: ветка side с коммитом работы w-002 и записью импорта; основная
/// ветка ушла вперёд посторонним коммитом.
fn side_import(name: &str) -> (TempRepo, String, String) {
    let repo = recheck_repo(name, &[]);
    repo.git(&["checkout", "-q", "-b", "side"]);
    feature(&repo);
    repo.commit_work("[FEAT](cli): значение", "w-002");
    let (commit, tree) = (head(&repo), tree_of(&repo, "HEAD"));
    forge(&repo, &history("w-002", &commit, &tree));
    forced(&repo, "[PLAN](cli): журнал");
    repo.git(&["checkout", "-q", "-"]);
    repo.write("notes.txt", "заметка\n");
    repo.commit_work("[DOCS](cli): заметка", "w-001");
    (repo, commit, tree)
}

/// Калитка по диапазону `<start>..HEAD` на рабочем дереве.
fn range(repo: &TempRepo, start: &str) -> Run {
    repo.tool(&["gate", "--journal-only", "--base", start, "--at", "HEAD"])
}

/// Диапазон: запись импорта отдельным коммитом проходит, а вместе с содержанием —
/// нет; слияние, принёсшее запись, проходит, написавшее свою — нет.
#[test]
fn the_range_judges_each_commit_that_touched_the_journal() {
    let (repo, commit, tree) = pre_journal("history-range");
    let start = head(&repo);
    forge(&repo, &history("w-002", &commit, &tree));
    forced(&repo, "[PLAN](cli): журнал");
    assert_passes(&range(&repo, &start));

    let (repo, commit, tree) = pre_journal("history-range-code");
    let start = head(&repo);
    forge(&repo, &history("w-002", &commit, &tree));
    repo.write("extra.txt", "правка\n");
    forced(&repo, "[PLAN](cli): журнал");
    assert_history_refused(&range(&repo, &start), "also changes extra.txt");

    let (repo, _, _) = side_import("history-range-merge");
    let start = repo.git(&["rev-parse", "HEAD~1"]).trim().to_owned();
    let message = [
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): слияние",
        "-m",
        "Dacc-Work: w-001",
    ];
    repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    repo.git(&message);
    assert_passes(&range(&repo, &start));

    repo.git(&["reset", "-q", "--hard", "HEAD^"]);
    repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    append(&repo, &own_landing(&repo));
    repo.git(&["add", "-A"]);
    repo.git(&message);
    assert_history_refused(&range(&repo, &start), "written by a merge");
}

/// Диапазон: коммит с записью вместе с содержанием, закрепивший dacc-work ниже
/// версии правила, не судится; закрепивший версию правила (1.0.0, она не
/// меняется, `version::JOURNAL_RANGE_SINCE`) — судится, хотя инструмент уже
/// новее. Конец диапазона закрепляет версию инструмента: калитка сверяет её.
#[test]
fn a_range_commit_pinning_the_tool_below_the_rule_is_not_judged() {
    for (version, judged) in [("0.6.0", false), ("1.0.0", true)] {
        let repo = recheck_repo(&format!("history-pin-{version}"), &[]);
        let start = head(&repo);
        pin(&repo, version);
        feature(&repo);
        repo.commit_work("[FEAT](cli): значение", "w-002");
        let (commit, tree) = (head(&repo), tree_of(&repo, "HEAD"));
        forge(&repo, &history("w-002", &commit, &tree));
        repo.write("extra.txt", "правка\n");
        forced(&repo, "[PLAN](cli): журнал");
        pin(&repo, env!("CARGO_PKG_VERSION"));
        let run = range(&repo, &start);
        if judged {
            assert_history_refused(&run, "also changes extra.txt");
        } else {
            assert_passes(&run);
        }
    }
}

/// Хук pre-commit, доказательство дерева без журнала для коммита одного журнала.
fn hooked(repo: &TempRepo) {
    repo.executable(
        "hooks/pre-commit",
        &format!("#!/bin/sh\nexec '{}' hook pre-commit\n", common::BIN),
    );
    let proofs = repo.path(".git/dacc-proofs");
    fs::create_dir_all(&proofs).expect("каталог доказательств");
    fs::write(
        proofs.join(tree_of(repo, "HEAD")),
        "2026-10-10T10:00:00Z\nGATE OK (проба)\n",
    )
    .expect("доказательство записано");
}

/// Честный импорт — и по трейлеру, и по названному коммиту до трейлеров, и второй,
/// когда в журнале уже есть события, — проходит хук pre-commit и калитку.
#[test]
fn an_honest_import_passes_the_pre_commit_hook_and_the_gate() {
    let repo = recheck_repo("history-honest", &[]);
    let (start, old) = (head(&repo), untrailed(&repo));
    feature(&repo);
    repo.commit_work("[FEAT](cli): значение", "w-002");
    repo.write("src/more.rs", "//! Ещё.\n");
    repo.commit_work("[FEAT](cli): ещё", "w-003");
    hooked(&repo);

    let first = repo.tool(&["journal", "import", "--work", "w-001", "--land", "w-002"]);
    work_support::assert_ok(&first);
    let second = repo.tool(&[
        "journal",
        "import",
        "--work",
        "w-001",
        "--land",
        "w-003",
        "--land",
        &format!("w-004={old}"),
    ]);
    work_support::assert_ok(&second);
    let journal = journal_at_head(&repo);
    assert_eq!(journal.matches("evidence = \"history\"").count(), 3);
    assert_passes(&range(&repo, &start));
}

/// Импорт работы, сделанной после начала журнала, отвергает хук: запись откатана.
#[test]
fn an_import_of_a_work_done_after_the_journal_began_is_refused_by_the_hook() {
    let repo = recheck_repo("history-late-import", &[]);
    start(&repo, "w-004", "a-anna");
    feature(&repo);
    repo.commit_work("[FEAT](cli): значение", "w-002");
    hooked(&repo);
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = repo.tool(&["journal", "import", "--work", "w-001", "--land", "w-002"]);
    assert_ne!(run.code, 0, "{}", run.output());
    assert!(run.output().contains(CODE), "{}", run.output());
    assert_eq!(head(&repo), before, "{}", run.output());
    assert_eq!(journal_at_head(&repo), journal);
    assert!(
        repo.git(&["status", "--porcelain", "--", "doc/journal.toml"])
            .is_empty(),
        "журнал изменён отказом"
    );
}
