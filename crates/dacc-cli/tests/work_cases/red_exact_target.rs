//! Правило «точный тест в своей цели» (ADR-2026-079, работа w-review-binding-durable): предмет
//! RedBefore разрешается в член, цель cargo и полный путь теста; красный и зелёный прогоны
//! запускают ровно эту цель с `--exact <путь>` и требуют, чтобы исполнился один тест.
//! Одноимённая функция другой цели не засчитывается никогда, юнит-тест в `src/` разрешается
//! в `--lib` по пути модуля, голое имя с несколькими кандидатами — отказ «ambiguous».
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 3 места на 2026-12-15")]

use crate::common;
use crate::done_support;
use crate::work_support;

use common::{Run, TempRepo};
use done_support::*;

fn commit_as(repo: &TempRepo, subject: &str, work: &str) {
    repo.git(&["add", "-A"]);
    let trailer = format!("Dacc-Work: {work}");
    repo.git(&["commit", "-q", "-m", subject, "-m", &trailer]);
}

/// `work done w-004` без путей (дефект Local: проверки нет, остаётся RedBefore).
fn done_w004(repo: &TempRepo, extra: &[&str]) -> Run {
    let mut args = vec!["work", "done", "w-004", "-m", "[FIX](cli): починка"];
    args.extend_from_slice(extra);
    repo.tool(&args)
}

fn untouched(repo: &TempRepo, before: &str, journal: &str) {
    assert_eq!(head(repo), before, "HEAD сдвинут отказом");
    assert_eq!(
        journal_at_head(repo),
        journal,
        "журнал в HEAD изменён отказом"
    );
}

const RED: &str = "#[test]\nfn probe_was_red() {\n    assert!(probe::fixed());\n}\n";

/// Голое имя `--red-before probe_was_red`: красный тест `tests/probe.rs` убран коммитом
/// другой работы, а в `tests/other.rs` есть одноимённая функция. Имя разрешается среди
/// тестовых файлов работы, которых в дереве приземления нет, — отказ (до правки
/// приземлялось: одноимённая функция другого бинаря засчитывалась).
#[test]
fn a_bare_name_that_only_another_binary_has_is_refused() {
    let repo = done_repo("exact-bare-other-bin");
    repo.write("tests/probe.rs", RED);
    commit_as(&repo, "[TEST](cli): красный тест", "w-004");
    repo.git(&["rm", "-q", "tests/probe.rs"]);
    repo.write("tests/other.rs", "#[test]\nfn probe_was_red() {}\n");
    commit_as(&repo, "[TEST](cli): другой бинарь", "w-001");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_w004(&repo, &["--red-before", "probe_was_red"]);
    assert_ne!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.contains("probe_was_red") && run.verdict().contains("[red-before-"),
        "{}",
        run.output()
    );
    untouched(&repo, &before, &journal);
}

/// Юнит-тест в `src/tests.rs`: коммит другой работы снял `mod tests;`, файл остался и
/// добавил одноимённую функцию в другую цель. На дереве приземления тест не подключён к
/// `--lib`, исполняется ноль тестов — отказ
/// `red-before-not-run`, называющий цель и путь (до правки «detected tests::…», приземлялось).
#[test]
fn a_unit_test_whose_module_was_detached_is_not_executed() {
    let repo = unit_repo("exact-unit-detached");
    repo.write("src/lib.rs", &lib(1, true));
    repo.write("src/tests.rs", UNIT);
    commit_as(&repo, "[FIX](cli): правка и юнит-тест", "w-004");
    // Одноимённая функция другой цели: по имени она засчиталась бы доказательством.
    repo.write("src/lib.rs", &lib(1, false));
    repo.write("tests/other.rs", "#[test]\nfn answer_is_one() {}\n");
    commit_as(&repo, "[CHORE](cli): модуль отцеплен", "w-001");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_w004(&repo, &[]);
    assert!(
        run.stdout.contains("red-before-not-run")
            && run.stdout.contains("tests::answer_is_one")
            && run.stdout.contains("--lib"),
        "{}",
        run.output()
    );
    untouched(&repo, &before, &journal);
}

/// Контроль: юнит-тест в `src/tests.rs` с подключённым модулем — нормальное доказательство:
/// красный на родителе (там `answer()` возвращает 0), зелёный на дереве приземления.
#[test]
fn a_unit_test_in_src_is_a_proof_when_its_module_is_attached() {
    let repo = unit_repo("exact-unit-lands");
    repo.write("src/lib.rs", &lib(1, true));
    repo.write("src/tests.rs", UNIT);
    commit_as(&repo, "[FIX](cli): правка и юнит-тест", "w-004");

    let run = done_w004(&repo, &[]);
    work_support::assert_ok(&run);
    assert!(
        run.stdout.contains("red-before: detected"),
        "{}",
        run.output()
    );
}

/// Голое имя с двумя кандидатами в тестовых файлах работы — отказ «ambiguous» с перечнем
/// `<bin>::<fn>` (до правки красным засчитывалась любая функция с таким именем).
#[test]
fn a_bare_name_with_two_candidates_is_ambiguous() {
    let repo = done_repo("exact-ambiguous");
    fix(&repo);
    repo.write("tests/second.rs", RED);
    commit_as(&repo, "[FIX](cli): правка и два теста", "w-004");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_w004(&repo, &["--red-before", "probe_was_red"]);
    assert!(run.stdout.contains("ambiguous"), "{}", run.output());
    assert!(
        run.stdout.contains("probe::probe_was_red") && run.stdout.contains("second::probe_was_red"),
        "{}",
        run.output()
    );
    untouched(&repo, &before, &journal);
    // Разрешённая форма принимается.
    let named = done_w004(&repo, &["--red-before", "second::probe_was_red"]);
    work_support::assert_ok(&named);
}

/// База с модулем `tests` в библиотеке: `answer()` возвращает 0, `src/tests.rs` без тестов.
fn unit_repo(name: &str) -> TempRepo {
    let repo = done_repo(name);
    repo.write("src/lib.rs", &lib(0, true));
    repo.write("src/tests.rs", "// тестов пока нет\n");
    fold_into_root(&repo);
    repo
}

fn lib(value: u32, with_tests: bool) -> String {
    let module = if with_tests {
        "\n#[cfg(test)]\nmod tests;\n"
    } else {
        ""
    };
    format!(
        "//! Probe crate for the full gate.\n\n/// Ответ.\npub fn answer() -> u32 {{\n    {value}\n}}\n{module}"
    )
}

const UNIT: &str = "#[test]\nfn answer_is_one() {\n    assert_eq!(crate::answer(), 1);\n}\n";

/// Прежняя форма юнит-теста `<основа файла>::<fn>`: до работы инструмент сам писал её в журнал
/// (`tests::answer_is_one` для `src/tests.rs`). Форма принимается: первое слово — основа файла,
/// и это единственный тест среди файлов работы (до правки — red-before-unknown).
#[test]
fn the_old_form_of_a_unit_test_is_accepted() {
    let repo = unit_repo("exact-old-unit-form");
    repo.write("src/lib.rs", &lib(1, true));
    repo.write("src/tests.rs", UNIT);
    commit_as(&repo, "[FIX](cli): правка и юнит-тест", "w-004");

    let run = done_w004(&repo, &["--red-before", "tests::answer_is_one"]);
    work_support::assert_ok(&run);
}

/// Контроль: прежняя форма интеграционного теста `<bin>::<fn>` — то же, что метка цели.
#[test]
fn the_old_form_of_an_integration_test_is_accepted() {
    let repo = done_repo("exact-old-integration-form");
    fix(&repo);
    commit_as(&repo, "[FIX](cli): правка и тест", "w-004");

    work_support::assert_ok(&done_w004(&repo, &["--red-before", "probe::probe_was_red"]));
}

/// Прежняя форма, под которую подходят две цели (юнит-тест `src/tests.rs` и интеграционный
/// бинарь `tests`), — отказ «ambiguous» с перечнем (до правки приземлялась единственная
/// подошедшая по метке цель).
#[test]
fn an_old_form_that_two_targets_share_is_ambiguous() {
    let repo = unit_repo("exact-old-form-ambiguous");
    repo.write("src/lib.rs", &lib(1, true));
    repo.write("src/tests.rs", UNIT);
    repo.write(
        "tests/tests.rs",
        "#[test]\nfn answer_is_one() {\n    assert_eq!(probe::answer(), 1);\n}\n",
    );
    commit_as(&repo, "[FIX](cli): правка и два теста", "w-004");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_w004(&repo, &["--red-before", "tests::answer_is_one"]);
    assert!(run.stdout.contains("ambiguous"), "{}", run.output());
    assert!(
        run.stdout.contains("lib::tests::answer_is_one")
            && run.stdout.contains("tests::answer_is_one ("),
        "{}",
        run.output()
    );
    untouched(&repo, &before, &journal);
}

/// Неизвестный предмет — red-before-unknown, и совет называет принятые формы: новую
/// `<цель>::<путь>` и прежнюю `<основа файла>::<fn>`.
#[test]
fn an_unknown_subject_advises_the_accepted_forms() {
    let repo = done_repo("exact-unknown-subject");
    fix(&repo);
    commit_as(&repo, "[FIX](cli): правка и тест", "w-004");

    let run = done_w004(&repo, &["--red-before", "probe::no_such_test"]);
    assert!(
        run.stdout.contains("red-before-unknown"),
        "{}",
        run.output()
    );
    let fix_line = run
        .stdout
        .lines()
        .find_map(|line| line.strip_prefix("fix: "))
        .unwrap_or_default();
    assert!(
        fix_line.contains("<target>::<path>") && fix_line.contains("<file stem>::<fn>"),
        "{}",
        run.output()
    );
}
