//! Калитка перепроверяет приземления в журнале (работа w-gate-landing-recheck,
//! v-land-independence, третья находка): право landing и loosen исполнителя и
//! независимость проверки по радиусу судят не только `work land` и `work done`,
//! но и шаг журнала калитки для каждого нового события landed. Событие,
//! дописанное в `doc/journal.toml` руками и закоммиченное мимо команд, не
//! обходит ни одну проверку. Приземления, честно записанные командами, калитка
//! пропускает, а прежние события и восстановленные из истории — не судит.
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 6 мест на 2026-12-15")]

use crate::common;
use crate::done_support;
use crate::independence_support;
use crate::recheck_support;
use crate::work_support;

use common::TempRepo;
use done_support::*;
use independence_support::*;
use recheck_support::*;
use std::fs;

/// Событие landed, дописанное руками профилем без права приземления,
/// отвергается; тот же журнал профиля с правом проходит.
#[test]
fn a_hand_appended_landing_without_the_landing_right_is_refused() {
    let repo = recheck_repo("recheck-landing", &[]);
    feature(&repo);
    repo.commit_work("[FEAT](cli): значение", "w-002");
    let (commit, tree) = (head(&repo), tree_of(&repo, "HEAD"));

    forge(
        &repo,
        &events("w-002", "a-nolanding", &commit, &tree, Some("a-nolanding")),
    );
    let run = gate(&repo);
    assert_rechecked(&run, "landing-denied");
    assert!(run.stdout.contains("a-nolanding"), "{}", run.output());

    forge(
        &repo,
        &events("w-002", "a-plain", &commit, &tree, Some("a-plain")),
    );
    assert_passes(&gate(&repo));
}

/// Ослабляющий коммит, приземлённый руками профилем без права loosen,
/// отвергается, а профиль с правом проходит.
#[test]
fn a_hand_appended_loosening_landing_without_the_loosen_right_is_refused() {
    let repo = recheck_repo("recheck-loosen", &[]);
    let commit = loosening_commit(&repo, "w-002");
    let tree = tree_of(&repo, "HEAD");

    forge(
        &repo,
        &events("w-002", "a-plain", &commit, &tree, Some("a-plain")),
    );
    let run = gate(&repo);
    assert_rechecked(&run, "loosen-denied");
    assert!(run.stdout.contains("src/big.rs"), "{}", run.output());

    forge(
        &repo,
        &events("w-002", "a-loosener", &commit, &tree, Some("a-loosener")),
    );
    assert_passes(&gate(&repo));
}

/// Перепроверка приземления в журнале судит задним числом (работа w-loosening-knob-since): коммит,
/// чьё дерево закрепляет dacc-work ниже 1.2.0, сделан до ручек 1.2, и профиль без права loosen,
/// приземливший правку файла правил качества, проходит перепроверку; при закреплении 1.2.0 тот же
/// коммит отвергается.
#[test]
fn a_recheck_judges_a_1_2_knob_by_the_lock_of_the_landed_commit() {
    for (version, refused) in [("1.1.0", false), ("1.2.0", true)] {
        let repo = recheck_repo(&format!("recheck-knob-{version}"), &[]);
        pin(&repo, version);
        repo.write("clippy.toml", "too-many-lines-threshold = 200\n");
        repo.git(&["add", "-A"]);
        let trailers = "Dacc-Work: w-002\nDacc-Loosen: осознанное решение";
        repo.git(&["commit", "-q", "-m", "[CHORE](cli): линты", "-m", trailers]);
        let (commit, tree) = (head(&repo), tree_of(&repo, "HEAD"));
        forge(
            &repo,
            &events("w-002", "a-plain", &commit, &tree, Some("a-plain")),
        );
        let run = gate(&repo);
        if refused {
            assert_rechecked(&run, "loosen-denied");
        } else {
            assert_passes(&run);
        }
    }
}

/// Работа радиуса Crate без независимой проверки в дереве родителя не
/// приземляется руками; автор берётся из события started в журнале.
#[test]
fn a_hand_appended_crate_landing_needs_an_independent_review() {
    let repo = recheck_repo("recheck-review", &[("w-010", Some("Crate"))]);
    start(&repo, "w-010", "a-opus");
    feature(&repo);
    repo.commit_work("[FEAT](cli): значение", "w-010");
    let (commit, tree) = (head(&repo), tree_of(&repo, "HEAD"));

    forge(&repo, &events("w-010", "a-anna", &commit, &tree, None));
    assert_rechecked(&gate(&repo), "review-missing");
}

/// Проверка, прочитавшая содержание до коммита, засчитывается; проверяющий той же
/// идентичности, что автор из started, — нет.
#[test]
fn a_hand_appended_landing_is_judged_against_the_author_of_the_started_event() {
    let repo = recheck_repo("recheck-author", &[("w-010", Some("Crate"))]);
    start(&repo, "w-010", "a-opus");
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-opus2", &[RESOLVED]);
    repo.commit_work("[FEAT](cli): значение", "w-010");
    let (commit, tree) = (head(&repo), tree_of(&repo, "HEAD"));

    forge(&repo, &events("w-010", "a-anna", &commit, &tree, None));
    let run = gate(&repo);
    assert_rechecked(&run, "review-not-independent");
    assert!(
        run.stdout.contains("reviewer vs author"),
        "{}",
        run.output()
    );

    // Контроль: проверяющий другой идентичности проходит.
    let repo = recheck_repo("recheck-author-ok", &[("w-010", Some("Crate"))]);
    start(&repo, "w-010", "a-opus");
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
    repo.commit_work("[FEAT](cli): значение", "w-010");
    let (commit, tree) = (head(&repo), tree_of(&repo, "HEAD"));
    forge(&repo, &events("w-010", "a-anna", &commit, &tree, None));
    assert_passes(&gate(&repo));
}

/// Приземление `self`, внесённое одним коммитом с содержанием, судится по
/// родителю этого коммита (опоре): профиль без права приземления отвергается.
#[test]
fn a_hand_appended_self_landing_is_rechecked_against_the_base() {
    let repo = recheck_repo("recheck-self", &[]);
    let base = head(&repo);
    feature(&repo);
    repo.git(&["add", "-A"]);
    let content = tree_of_index(&repo);

    for (executor, ok) in [("a-nolanding", false), ("a-plain", true)] {
        forge(
            &repo,
            &events("w-002", executor, "self", &content, Some(executor)),
        );
        let run = repo.tool(&["gate", "--journal-only", "--content-hash", &content]);
        if ok {
            assert_passes(&run);
        } else {
            assert_rechecked(&run, "landing-denied");
        }
    }
    assert_eq!(head(&repo), base);
}

/// Тот же обход через настоящий коммит: хук pre-commit выгружает индекс и
/// судит приземление `self`, дописанное руками, по дереву создаваемого коммита.
#[test]
fn the_pre_commit_hook_refuses_a_hand_appended_self_landing() {
    let repo = recheck_repo("recheck-hook", &[]);
    repo.executable(
        "hooks/pre-commit",
        &format!("#!/bin/sh\nexec '{}' hook pre-commit\n", common::BIN),
    );
    feature(&repo);
    repo.git(&["add", "-A"]);
    let content = tree_of_index(&repo);
    // Дерево без журнала уже проверено: хук проверяет только журнал.
    let proofs = repo.path(".git/dacc-proofs");
    fs::create_dir_all(&proofs).expect("каталог доказательств");
    fs::write(
        proofs.join(&content),
        "2026-10-10T10:00:00Z\nGATE OK (проба)\n",
    )
    .expect("доказательство записано");
    let before = head(&repo);
    let attempt = |repo: &TempRepo| {
        repo.git(&["add", "-A"]);
        let output = common::clean("git")
            .current_dir(&repo.root)
            .args([
                "commit",
                "-q",
                "-m",
                "[FEAT](cli): значение",
                "-m",
                "Dacc-Work: w-002",
            ])
            .output()
            .expect("git не запустился");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        (output.status.success(), text)
    };

    let denied = events(
        "w-002",
        "a-nolanding",
        "self",
        &content,
        Some("a-nolanding"),
    );
    forge(&repo, &denied);
    let (ok, text) = attempt(&repo);
    assert!(!ok && text.contains("[landing-denied]"), "{text}");
    assert_eq!(head(&repo), before);

    let allowed = events("w-002", "a-plain", "self", &content, Some("a-plain"));
    forge(&repo, &allowed);
    let (ok, text) = attempt(&repo);
    assert!(ok, "{text}");
    assert_ne!(head(&repo), before);
}

/// Хэш дерева индекса без журнала: дерево создаваемого коммита.
fn tree_of_index(repo: &TempRepo) -> String {
    let tree = repo.git(&["write-tree"]).trim().to_owned();
    let commit = repo.git(&["commit-tree", &tree, "-p", "HEAD", "-m", "проба"]);
    tree_of(repo, commit.trim())
}

/// Честное приземление `work land` — и обычное, и ослабляющее, и по радиусу
/// Crate — калитка пропускает: она судит ту же запись теми же функциями.
#[test]
fn honest_work_land_passes_the_recheck() {
    let repo = recheck_repo("recheck-honest-land", &[("w-010", Some("Crate"))]);
    start(&repo, "w-010", "a-opus");
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
    repo.commit_work("[FEAT](cli): значение", "w-010");
    work_support::assert_ok(&land_as(&repo, "w-010", "a-anna"));
    assert_passes(&repo.tool(&["gate", "--journal-only", "--base", "HEAD~1"]));

    let repo = recheck_repo("recheck-honest-loosen", &[]);
    loosening_commit(&repo, "w-002");
    work_support::assert_ok(&land_as(&repo, "w-002", "a-loosener"));
    assert_passes(&repo.tool(&["gate", "--journal-only", "--base", "HEAD~1"]));
}

/// Честное `work done` (`commit = "self"`) — тот же вердикт: коммит, который
/// создаётся, калитка судит по его дереву и родителю.
#[test]
fn honest_work_done_passes_the_recheck() {
    let repo = recheck_repo("recheck-honest-done", &[("w-010", Some("Crate"))]);
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
    // Содержание закоммичено снимком проверки: коммит приземления несёт один журнал.
    let run = repo.tool_env(
        &["work", "done", "w-010", "-m", "[FEAT](cli): значение"],
        &[("DACC_EXECUTOR", "a-anna")],
    );
    work_support::assert_ok(&run);
    let content = tree_of(&repo, "HEAD");
    let gated = repo.tool(&[
        "gate",
        "--journal-only",
        "--base",
        "HEAD~1",
        "--content-hash",
        &content,
    ]);
    assert_passes(&gated);
}

/// Приземляемый коммит несёт трейлер своей работы и лежит в истории: иначе
/// профиль выбрал бы для приземления любой коммит, где проверка не нужна.
#[test]
fn the_landed_commit_must_belong_to_the_work_and_to_the_history() {
    let repo = recheck_repo("recheck-commit", &[]);
    // Коммит крейта документов несёт трейлер w-001, а приземляется w-002.
    let (other, tree) = (head(&repo), tree_of(&repo, "HEAD"));
    forge(
        &repo,
        &events("w-002", "a-plain", &other, &tree, Some("a-plain")),
    );
    assert_rechecked(&gate(&repo), "commit-not-based-on-work");

    // Коммит с верным трейлером на ветви, которой в истории HEAD нет.
    fs::remove_file(repo.path("doc/journal.toml")).expect("журнал убран");
    repo.git(&["checkout", "-q", "-b", "side"]);
    feature(&repo);
    repo.commit_work("[FEAT](cli): значение", "w-002");
    let (side, tree) = (head(&repo), tree_of(&repo, "HEAD"));
    repo.git(&["checkout", "-q", "-"]);
    forge(
        &repo,
        &events("w-002", "a-plain", &side, &tree, Some("a-plain")),
    );
    assert_rechecked(&gate(&repo), "commit-not-in-history");

    // Слияние в процессе приносит этот коммит в историю.
    repo.write(".git/MERGE_HEAD", &format!("{side}\n"));
    assert_passes(&gate(&repo));
}

/// Прежние события и приземления из истории не судятся: журнал, уже лежащий в
/// опоре, и восстановленное из трейлеров приземление калитка принимает как есть.
#[test]
fn old_and_history_landings_stay_exempt() {
    let repo = recheck_repo("recheck-exempt", &[]);
    feature(&repo);
    repo.commit_work("[FEAT](cli): значение", "w-002");
    let (commit, tree) = (head(&repo), tree_of(&repo, "HEAD"));

    let history = format!(
        "[[events]]\nevent = \"landed\"\nwork = \"w-002\"\n{AT}\ncommit = \"{commit}\"\ntree = \"{tree}\"\nevidence = \"history\"\n"
    );
    forge(&repo, &history);
    assert_passes(&gate(&repo));

    // Контроль: то же приземление с доказательством калитки отвергается ...
    forge(
        &repo,
        &events("w-002", "a-nolanding", &commit, &tree, Some("a-nolanding")),
    );
    assert_rechecked(&gate(&repo), "landing-denied");

    // ... а войдя в опору, перестаёт быть новым.
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "прежний журнал"]);
    assert_passes(&gate(&repo));
}

/// Новый файл события в прежнем каталоге журнала не новый только по номеру
/// записи: он вне `journal.toml`, и калитка судит его так же.
#[test]
fn a_landing_in_a_new_legacy_event_file_is_rechecked() {
    let repo = recheck_repo("recheck-legacy", &[]);
    feature(&repo);
    repo.commit_work("[FEAT](cli): значение", "w-002");
    let (commit, tree) = (head(&repo), tree_of(&repo, "HEAD"));
    let flat = |kind: &str, extra: &str| {
        format!("event = \"{kind}\"\nwork = \"w-002\"\n{AT}\n{extra}executor = \"a-nolanding\"\n")
    };
    let gate_fields = format!(
        "gate = \"commit\"\ntree = \"{tree}\"\npassed = \"1\"\ntotal = \"1\"\nattacks = \"0\"\n"
    );
    repo.write(
        "doc/journal/w-002/20261010T100000Z-started.toml",
        &flat("started", ""),
    );
    repo.write(
        "doc/journal/w-002/20261010T100000Z-gate.toml",
        &flat("gate", &gate_fields),
    );
    let landed_fields = format!("commit = \"{commit}\"\ntree = \"{tree}\"\n");
    repo.write(
        "doc/journal/w-002/20261010T100000Z-landed.toml",
        &flat("landed", &landed_fields),
    );
    assert_rechecked(&gate(&repo), "landing-denied");
}
