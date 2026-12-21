//! Слияние журнала параллельных веток (решение 57): `hooks install` объявляет
//! драйвер `dacc-journal` в `.gitattributes` и настраивает его в репозитории;
//! драйвер дописывает добавки второй ветки в конец первой. Встроенная `union`
//! для этого не годится: она сливает построчно и портит таблицы событий.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use crate::common;

use common::{TempRepo, BIN};
use std::fs;

const JOURNAL: &str = "doc/journal.toml";

const FIRST: &str =
    "[[events]]\nevent = \"started\"\nwork = \"w-base\"\nat = \"2026-10-09T10:00:00Z\"\n";

/// Событие started: дописывание одной ветки.
fn started(work: &str, at: &str) -> String {
    format!("[[events]]\nevent = \"started\"\nwork = \"{work}\"\nat = \"{at}\"\n")
}

/// Коммит всего дерева без хуков.
fn committed(repo: &TempRepo, message: &str) {
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", message]);
}

/// Установка хуков в фикстуре. Драйвер в настройке — `cargo dacc …`, а в
/// тесте нужен собранный бинарь: после установки команда драйвера заменяется
/// путём к нему. Так установка проверяется как есть (атрибут и настройка
/// пишутся инструментом), а подмена касается только запуска драйвера.
fn installed(repo: &TempRepo) {
    let install = repo.tool(&["hooks", "install"]);
    assert_eq!(install.code, 0, "{}", install.output());
    let driver = format!("'{BIN}' journal merge %O %A %B");
    repo.git(&["config", "merge.dacc-journal.driver", &driver]);
}

/// Две ветки от общего коммита: B дописывает `w-b` в момент `at_b`, A —
/// `w-a` в момент `at_a`; `rewrite` переписывает первую запись в ветке A.
/// После вызова выбрана ветка A.
fn diverged(repo: &TempRepo, at_a: &str, at_b: &str, rewrite: bool) {
    repo.write(JOURNAL, FIRST);
    installed(repo);
    committed(repo, "база");
    repo.git(&["branch", "-M", "main"]);

    repo.git(&["checkout", "-q", "-b", "b"]);
    repo.write(JOURNAL, &format!("{FIRST}{}", started("w-b", at_b)));
    committed(repo, "ветка b");

    repo.git(&["checkout", "-q", "-b", "a", "main"]);
    let base = if rewrite {
        FIRST.replace("w-base", "w-other")
    } else {
        FIRST.to_owned()
    };
    repo.write(JOURNAL, &format!("{base}{}", started("w-a", at_a)));
    committed(repo, "ветка a");
}

fn journal(repo: &TempRepo) -> String {
    fs::read_to_string(repo.path(JOURNAL)).expect("журнал")
}

/// Журнал читается свёрткой без нарушений; возвращает число событий.
fn events(repo: &TempRepo) -> usize {
    let (events, violations) = dacc_journal::read_file(&repo.path(JOURNAL)).expect("чтение");
    assert!(violations.is_empty(), "журнал не разобран: {violations:?}");
    events.len()
}

#[test]
fn parallel_appends_merge_without_conflict() {
    let repo = TempRepo::new("journal-merge");
    diverged(&repo, "2026-10-09T11:00:02Z", "2026-10-09T11:00:01Z", false);
    let ours = journal(&repo);

    let code = repo.git_code(&["merge", "--no-verify", "--no-edit", "b"]);
    assert_eq!(code, 0, "слияние журнала дало конфликт");

    let merged = journal(&repo);
    assert!(
        merged.starts_with(&ours),
        "журнал первого родителя не префикс:\n{merged}"
    );
    assert!(
        merged.contains("w-b"),
        "событие ветки b потеряно:\n{merged}"
    );
    assert_eq!(events(&repo), 3);
}

/// Случай, на котором `union` ломает журнал: последняя строка добавок
/// совпадает. Драйвер дописывает добавку целиком: журнал читается, первый
/// родитель — префикс.
#[test]
fn identical_lines_in_both_appends_stay_whole_events() {
    let repo = TempRepo::new("journal-merge-same");
    let same = "2026-10-09T11:00:00Z";
    diverged(&repo, same, same, false);
    let ours = journal(&repo);

    let code = repo.git_code(&["merge", "--no-verify", "--no-edit", "b"]);
    assert_eq!(code, 0, "слияние журнала дало конфликт");

    let merged = journal(&repo);
    assert!(merged.starts_with(&ours), "не префикс:\n{merged}");
    assert_eq!(merged.matches("[[events]]").count(), 3, "{merged}");
    assert_eq!(events(&repo), 3);
}

/// Журнал после слияния проходит проверку append-only относительно первого
/// родителя. Слияние ведётся без коммита, и опорой калитки остаётся HEAD —
/// ветка A. Проверяются два уровня: прямо — версия первого родителя есть
/// префикс слитого журнала (то, что требует калитка), и косвенно — шаг журнала
/// калитки на слитом дереве не называет журнал переписанным.
#[test]
fn merged_journal_passes_the_gate_prefix_check() {
    let repo = TempRepo::new("journal-merge-gate");
    diverged(&repo, "2026-10-09T11:00:02Z", "2026-10-09T11:00:01Z", false);
    let first_parent = repo.git(&["show", &format!("HEAD:{JOURNAL}")]);

    let code = repo.git_code(&["merge", "--no-verify", "--no-commit", "--no-ff", "b"]);
    assert_eq!(code, 0, "слияние журнала дало конфликт");

    let merged = journal(&repo);
    assert!(merged.starts_with(&first_parent), "не префикс:\n{merged}");
    assert!(merged.contains("w-a") && merged.contains("w-b"), "{merged}");

    let run = repo.tool(&["gate"]);
    assert!(
        !run.output().contains("not append-only"),
        "калитка отвергла слитый журнал: {}",
        run.output()
    );
}

/// Ветка A переписала прежнюю запись: база не префикс её версии. Драйвер не
/// сливает, git записывает конфликт, а журнал ветки A остаётся нетронутым.
#[test]
fn a_rewritten_history_is_a_conflict_and_leaves_ours_untouched() {
    let repo = TempRepo::new("journal-merge-rewrite");
    diverged(&repo, "2026-10-09T11:00:02Z", "2026-10-09T11:00:01Z", true);
    let ours = journal(&repo);

    let code = repo.git_code(&["merge", "--no-verify", "--no-edit", "b"]);
    assert_ne!(code, 0, "переписанная история слилась");
    assert_eq!(journal(&repo), ours, "журнал ветки a изменён");
}

/// Установка дописывает строку к чужим атрибутам, не трогая их, настраивает
/// драйвер, и повтор ничего не меняет.
#[test]
fn install_keeps_existing_attributes_and_is_idempotent() {
    let repo = TempRepo::new("journal-merge-attrs");
    repo.write(".gitattributes", "*.png binary");
    let driver = || repo.git(&["config", "--get-all", "merge.dacc-journal.driver"]);

    assert_eq!(repo.tool(&["hooks", "install"]).code, 0);
    let once = fs::read_to_string(repo.path(".gitattributes")).expect("атрибуты");
    assert_eq!(once, "*.png binary\ndoc/journal.toml merge=dacc-journal\n");
    assert_eq!(driver(), "cargo dacc journal merge %O %A %B\n");
    assert_eq!(
        repo.git(&["config", "--get-all", "merge.dacc-journal.name"]),
        "DACC append-only journal\n"
    );

    assert_eq!(repo.tool(&["hooks", "install"]).code, 0);
    let twice = fs::read_to_string(repo.path(".gitattributes")).expect("атрибуты");
    assert_eq!(once, twice, "повторная установка изменила файл");
    assert_eq!(
        driver(),
        "cargo dacc journal merge %O %A %B\n",
        "значение удвоено"
    );
}
