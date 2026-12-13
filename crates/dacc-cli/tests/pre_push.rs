//! Сценарии pre-push (решения 9 и 13), перенесённые из самотеста правил
//! коммитов, и новые: неизвестная удалённая вершина и несколько ссылок в одном
//! вводе.

mod common;
mod done_support;
mod independence_support;
mod recheck_support;
mod work_support;

use common::{Run, TempRepo};
use recheck_support::{events, forge, profile, tree_of};
use work_support::{planned_repo, with_parent};

const ZERO: &str = "0000000000000000000000000000000000000000";

/// Нулевой идентификатор в репозитории SHA-256: git шлёт 64 нуля.
const ZERO_SHA256: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// Репозиторий с чистым базовым коммитом, списком внешних имён и коммитом со
/// следом имени поверх. Возвращает репозиторий, чистую и «грязную» вершины.
fn history_with_leak(name: &str) -> (TempRepo, String, String) {
    let repo = TempRepo::new(name);
    repo.write("clean.txt", "чисто\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "база"]);
    let clean = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    std::fs::write(repo.path(".git/info/dacc-external-names"), "zzvneshniy\n")
        .expect("список записан");
    repo.write("leak.txt", "след ZZVneshniy\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "след"]);
    let leak = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    (repo, clean, leak)
}

/// pre-push со строками `<ссылка> <локальный sha> <ссылка> <удалённый sha>`.
fn push(repo: &TempRepo, refs: &[(&str, &str, &str)]) -> Run {
    let input: String = refs
        .iter()
        .map(|(reference, local, remote)| format!("{reference} {local} {reference} {remote}\n"))
        .collect();
    repo.tool_with_input(&["hook", "pre-push", "origin", "selftest"], &input)
}

#[test]
fn history_with_an_external_name_is_not_published() {
    let (repo, _, leak) = history_with_leak("push-leak");
    let run = push(&repo, &[("refs/heads/master", leak.as_str(), ZERO)]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stderr.contains("contains an external name"),
        "{}",
        run.output()
    );
    assert!(run.stderr.contains("  file: leak.txt"), "{}", run.output());
    assert!(run.stderr.contains("PUSH REFUSED"), "{}", run.output());
}

#[test]
fn archive_branch_is_not_published() {
    let (repo, clean, _) = history_with_leak("push-archive");
    let run = push(&repo, &[("refs/heads/archive/old", clean.as_str(), ZERO)]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stderr.contains("archive branch"), "{}", run.output());
}

#[test]
fn clean_history_is_published() {
    let (repo, clean, _) = history_with_leak("push-clean");
    let run = push(&repo, &[("refs/heads/master", clean.as_str(), ZERO)]);
    assert_eq!(run.code, 0, "{}", run.output());
    // Во временном репозитории нет Cargo.toml: шаг зависимостей назван
    // невыполненным, а не пройден молча.
    assert!(
        run.stderr.contains("dependencies were not checked"),
        "{}",
        run.output()
    );
}

#[test]
fn unknown_remote_tip_without_remote_refs_checks_the_whole_history() {
    // Удалённой вершины нет локально: диапазон не строится, и это не должно
    // превращаться в «нечего проверять». Ссылок удалённого репозитория в этом
    // репозитории нет, поэтому судится вся история.
    let (repo, _, leak) = history_with_leak("push-unknown-remote");
    let unknown = "1111111111111111111111111111111111111111";
    let run = push(&repo, &[("refs/heads/master", leak.as_str(), unknown)]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stderr.contains("contains an external name"),
        "{}",
        run.output()
    );
}

#[test]
fn unknown_remote_tip_skips_commits_on_remote_refs() {
    // Неизвестная вершина при существующих ссылках удалённого: коммиты на них
    // не судятся (там они уже лежат), остальные судятся.
    let (repo, _, leak) = history_with_leak("push-unknown-with-remote-refs");
    repo.git(&["update-ref", "refs/remotes/origin/master", &leak]);
    repo.git(&["rm", "-q", "leak.txt"]);
    repo.git(&["commit", "-q", "-m", "след убран"]);
    let clean = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let unknown = "1111111111111111111111111111111111111111";
    let run = push(&repo, &[("refs/heads/master", clean.as_str(), unknown)]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(!run.stderr.contains("external name"), "{}", run.output());

    repo.write("again.txt", "снова ZZVneshniy\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "снова"]);
    let again = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let run = push(&repo, &[("refs/heads/master", again.as_str(), unknown)]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stderr.contains("  file: again.txt"), "{}", run.output());
    // Названа одна вершина: коммит на ссылке удалённого не судится.
    let on_remote = repo.git(&["rev-parse", "--short", &leak]);
    assert_eq!(
        run.stderr.matches("contains an external name").count(),
        1,
        "{}",
        run.output()
    );
    assert!(!run.stderr.contains(on_remote.trim()), "{}", run.output());
}

#[test]
fn every_reference_in_the_input_is_checked() {
    let (repo, clean, _) = history_with_leak("push-several");
    let run = push(
        &repo,
        &[
            ("refs/heads/master", clean.as_str(), ZERO),
            ("refs/heads/archive/old", clean.as_str(), ZERO),
        ],
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stderr.contains("archive branch refs/heads/archive/old"),
        "{}",
        run.output()
    );
}

#[test]
fn deleting_a_reference_in_a_sha256_repository_is_not_checked() {
    // Удаление ссылки: локальный id нулевой, проверять нечего. В SHA-256 это
    // 64 нуля; принятые за настоящий коммит, они дали бы отказ.
    let (repo, _, leak) = history_with_leak("push-sha256-delete");
    let run = push(&repo, &[("refs/heads/gone", ZERO_SHA256, leak.as_str())]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(!run.stderr.contains("PUSH REFUSED"), "{}", run.output());
}

/// Репозиторий с коммитом работы w-002 и коммитом журнала, дописавшим
/// приземление этой работы руками мимо хуков. Крейта нет: шаг зависимостей
/// хука назван невыполненным. `pin` — версия dacc-work в Cargo.lock дерева.
/// Возвращает репозиторий, опору диапазона и вершину.
fn forged_landing(name: &str, executor: &str, pin: Option<&str>) -> (TempRepo, String, String) {
    let repo = planned_repo(name);
    repo.write(
        "doc/admission/a-nolanding.rs",
        &profile("a-nolanding", false, false),
    );
    // Профиль входит в корневой коммит: выдача после корня должна быть
    // приземлена, а в корне права — начало истории.
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--amend", "--no-edit", "--no-verify"]);
    with_parent(&repo);
    let base = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    repo.write("feature.txt", "значение\n");
    if let Some(version) = pin {
        repo.write(
            "Cargo.lock",
            &format!("version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"{version}\"\n"),
        );
    }
    repo.commit_work("[FEAT](cli): значение", "w-002");
    let commit = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let tree = tree_of(&repo, "HEAD");
    forge(
        &repo,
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
    let tip = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    (repo, base, tip)
}

/// Приземление, дописанное в журнал руками и закоммиченное через
/// `--no-verify`, не уходит из репозитория: pre-push судит журнал отправляемых
/// коммитов калиткой. Профиль с правом приземления проходит.
#[test]
fn a_hand_appended_landing_in_the_pushed_range_is_not_published() {
    let (repo, base, tip) = forged_landing("push-forged-landing", "a-nolanding", None);
    let run = push(&repo, &[("refs/heads/master", tip.as_str(), base.as_str())]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stderr.contains("journal landing recheck") && run.stderr.contains("[landing-denied]"),
        "{}",
        run.output()
    );
    assert!(run.stderr.contains("PUSH REFUSED"), "{}", run.output());

    // Новая ссылка: диапазон — все коммиты, которых нет ни в одной удалённой ветке.
    let run = push(&repo, &[("refs/heads/feature", tip.as_str(), ZERO)]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stderr.contains("[landing-denied]"), "{}", run.output());

    let (repo, base, tip) = forged_landing("push-honest-landing", "a-maintainer", None);
    let run = push(&repo, &[("refs/heads/master", tip.as_str(), base.as_str())]);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Приземление, сделанное до правила, при отправке не судится: коммит журнала,
/// закрепляющий dacc-work ниже версии правила, правилом не охвачен; закрепляющий
/// версию ввода правила (1.0.0, `version::JOURNAL_RANGE_SINCE`; инструмент уже
/// новее) — судится.
#[test]
fn a_landing_made_before_the_rule_is_published() {
    let (repo, base, tip) = forged_landing("push-pre-rule", "a-nolanding", Some("0.6.0"));
    let run = push(&repo, &[("refs/heads/master", tip.as_str(), base.as_str())]);
    assert_eq!(run.code, 0, "{}", run.output());

    let (repo, base, tip) = forged_landing("push-at-rule", "a-nolanding", Some("1.0.0"));
    let run = push(&repo, &[("refs/heads/master", tip.as_str(), base.as_str())]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stderr.contains("[landing-denied]"), "{}", run.output());
}
