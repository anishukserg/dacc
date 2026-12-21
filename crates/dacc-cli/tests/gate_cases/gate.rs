//! Сценарии калитки (решения 8 и 9), перенесённые из самотеста правил
//! коммитов. Все они отказывают до запуска cargo: во временном дереве нет
//! Cargo.toml, и калитка обязана остановиться на этом, а не искать рабочее
//! пространство в родительских каталогах.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 4 места на 2026-12-15")]

use crate::common;

use common::TempRepo;
use std::fs;

/// Список внешних имён в каталоге git временного репозитория.
fn with_external_names(repo: &TempRepo, names: &str) {
    fs::write(repo.path(".git/info/dacc-external-names"), names).expect("список записан");
}

#[test]
fn external_name_in_the_tree_is_refused() {
    let repo = TempRepo::new("gate-external-name");
    with_external_names(&repo, "# внешние проекты\nzzvneshniy\n");
    repo.write("leak.txt", "текст с именем ZZVneshniy внутри\n");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("  external name in file: leak.txt"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict().starts_with("GATE FAIL: external names"),
        "{}",
        run.output()
    );
}

#[test]
fn ignored_files_are_not_walked_by_the_gate() {
    // Обход рабочего дерева уважает .gitignore: файл в игнорируемом каталоге
    // калитка не видит (работа 57), и она доходит до отсутствия манифеста, а не
    // отказывает на внешнем имени.
    let repo = TempRepo::new("gate-gitignore");
    with_external_names(&repo, "# внешние проекты\nzzvneshniy\n");
    repo.write(".gitignore", ".venv-docs/\n");
    repo.write(".venv-docs/leak.txt", "текст с именем ZZVneshniy внутри\n");
    let run = repo.tool(&["gate"]);
    assert!(
        !run.stdout.contains("external name in file"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict().starts_with("GATE FAIL: no Cargo.toml"),
        "{}",
        run.output()
    );
}

#[test]
fn ignored_files_in_an_explicit_tree_are_not_walked() {
    // Явное дерево — подкаталог репозитория — тоже уважает .gitignore: файл в
    // игнорируемом каталоге калитка не видит, а тот же текст в неигнорируемом
    // файле дерева — видит.
    let repo = TempRepo::new("gate-gitignore-tree");
    with_external_names(&repo, "zzvneshniy\n");
    repo.write(".gitignore", "ignored/\n");
    repo.write(
        "tree/ignored/leak.txt",
        "текст с именем ZZVneshniy внутри\n",
    );
    let root = repo.root.to_str().expect("путь в UTF-8").to_owned();
    let tree = repo.path("tree");
    let tree = tree.to_str().expect("путь в UTF-8");

    let run = repo.tool(&["gate", "--repo", &root, tree]);
    assert!(
        !run.stdout.contains("external name in file"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: no Cargo.toml in the tree"),
        "{}",
        run.output()
    );

    // Контроль: то же имя в неигнорируемом файле того же дерева — найдено.
    repo.write("tree/seen.txt", "текст с именем ZZVneshniy внутри\n");
    let run = repo.tool(&["gate", "--repo", &root, tree]);
    assert!(
        run.stdout.contains("external name in file: seen.txt"),
        "{}",
        run.output()
    );
}

#[test]
fn missing_list_is_a_skipped_step_not_a_passed_one() {
    let repo = TempRepo::new("gate-no-list");
    repo.write("leak.txt", "текст с именем ZZVneshniy внутри\n");
    let run = repo.tool(&["gate"]);
    assert!(run.stdout.contains("step not run"), "{}", run.output());
}

#[test]
fn tree_without_manifest_does_not_start_cargo() {
    let repo = TempRepo::new("gate-no-manifest");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: no Cargo.toml in the tree"),
        "{}",
        run.output()
    );
}

#[test]
fn broken_markdown_link_is_refused_even_inside_a_git_directory() {
    // Дерево коммита выгружается внутрь каталога git: исключение путей по
    // подстроке «/.git/» отсекало бы все файлы, и шаг молча оставался бы без
    // предмета.
    let repo = TempRepo::inside("gate-markdown", ".git");
    repo.write("doc.md", "# Документ\n\nСм. [файл](missing.md).\n");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("  broken link: doc.md: missing.md"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: relative links in markdown"),
        "{}",
        run.output()
    );

    // Контроль: ссылка на существующий файл проходит шаг, и калитка доходит до
    // проверки манифеста.
    repo.write("present.md", "есть\n");
    repo.write("doc.md", "# Документ\n\nСм. [файл](present.md#раздел).\n");
    let run = repo.tool(&["gate"]);
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: no Cargo.toml in the tree"),
        "{}",
        run.output()
    );

    // Код в документе — не ссылка: форма темы коммита в обратных кавычках и
    // пример в огороженном блоке кода не отвергают документ (работа 31).
    repo.write(
        "doc.md",
        "# Документ\n\nТема `[ТИП](область): суть`.\n\n```text\n[FEAT](cli): суть\n```\n",
    );
    let run = repo.tool(&["gate"]);
    assert!(!run.stdout.contains("broken link"), "{}", run.output());
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: no Cargo.toml in the tree"),
        "{}",
        run.output()
    );
}

/// Настройка с командой проекта в проверяемом дереве (решение 20).
fn with_gate_command(repo: &TempRepo, command: &str) {
    repo.write("dacc.toml", &format!("gate_command = \"{command}\"\n"));
}

#[test]
fn a_passing_project_command_is_a_step_and_the_gate_goes_on() {
    let repo = TempRepo::new("gate-command-passes");
    with_gate_command(&repo, "true");
    let run = repo.tool(&["gate"]);
    // Шаг выполнен — у него есть журнал, — и калитка дошла до проверки
    // манифеста, как в прочих сценариях.
    assert!(
        repo.path("target/gate-tree/project.log").is_file(),
        "шаг команды проекта не выполнялся: {}",
        run.output()
    );
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: no Cargo.toml in the tree"),
        "{}",
        run.output()
    );
}

#[test]
fn a_failing_project_command_fails_the_gate() {
    let repo = TempRepo::new("gate-command-fails");
    with_gate_command(&repo, "false");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(
        run.verdict(),
        "GATE FAIL: project command: false (code 1) [step-failed]",
        "{}",
        run.output()
    );
}

#[test]
fn a_missing_project_program_is_refused_not_skipped() {
    let repo = TempRepo::new("gate-command-missing");
    with_gate_command(&repo, "dacc-zzz-no-such-program --check");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.verdict().contains("dacc-zzz-no-such-program"),
        "{}",
        run.output()
    );
}

#[test]
fn a_project_command_replaces_fmt_clippy_and_test_but_attacks_still_run() {
    // Решение 28: при заданной команде проекта калитка пропускает стандартные
    // шаги cargo (форматирование, clippy, тесты), но проба сверки кодов и
    // атаки — ядро DACC — по-прежнему выполняются.
    let repo = TempRepo::new("gate-command-replaces-cargo");
    with_gate_command(&repo, "true");
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\nrust-version = \"1.83\"\n\n[workspace]\n",
    );
    repo.write("src/lib.rs", "//! Demo.\n");
    let run = repo.tool(&["gate"]);

    // Команда проекта выполнена, а fmt/clippy/test пропущены: журналов нет.
    assert!(
        repo.path("target/gate-tree/project.log").is_file(),
        "команда проекта не выполнялась: {}",
        run.output()
    );
    for skipped in ["fmt", "clippy", "test"] {
        assert!(
            !repo
                .path(&format!("target/gate-tree/{skipped}.log"))
                .is_file(),
            "шаг {skipped} не пропущен при заданной команде проекта: {}",
            run.output()
        );
    }

    // Проба и атаки выполняются: их журналы есть. Калитка отказала на атаках
    // (нет Cargo.lock), а не на пропущенном шаге cargo.
    assert!(
        repo.path("target/gate-tree/probe.log").is_file(),
        "проба сверки кодов не выполнялась: {}",
        run.output()
    );
    assert!(
        repo.path("target/gate-tree/attacks.log").is_file(),
        "атаки не выполнялись: {}",
        run.output()
    );
    assert!(
        run.verdict().starts_with("GATE FAIL: attacks"),
        "{}",
        run.output()
    );
}

#[test]
fn explicit_tree_is_checked_instead_of_the_working_tree() {
    let repo = TempRepo::new("gate-explicit-tree");
    with_external_names(&repo, "zzvneshniy\n");
    repo.write("outside.txt", "ZZVneshniy вне проверяемого дерева\n");
    repo.write("tree/clean.txt", "чисто\n");
    let root = repo.root.to_str().expect("путь в UTF-8").to_owned();
    let tree = repo.path("tree");
    let tree = tree.to_str().expect("путь в UTF-8");

    // Внешнее имя лежит вне дерева: шаг пройден, калитка дошла до манифеста.
    let run = repo.tool(&["gate", "--repo", &root, tree]);
    assert!(
        !run.stdout.contains("external name in file"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: no Cargo.toml in the tree"),
        "{}",
        run.output()
    );

    let run = repo.tool(&["gate", tree, "лишний"]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(run.verdict().contains("extra argument"), "{}", run.output());
}

#[test]
fn stale_directives_are_refused() {
    // Свежесть директив агентов проверяет и калитка, а не только
    // `emit all --check`: устаревший AGENTS.md не проходит коммит.
    let repo = TempRepo::new("gate-directives-stale");
    repo.write("AGENTS.md", "# Agent directives\n\nустарело\n");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: directives"),
        "{}",
        run.output()
    );
}

#[test]
fn fresh_directives_pass_and_the_gate_goes_on() {
    let repo = TempRepo::new("gate-directives-fresh");
    let emit = repo.tool(&["emit", "all"]);
    assert_eq!(emit.code, 0, "{}", emit.output());
    let run = repo.tool(&["gate"]);
    // Директивы свежие: калитка дошла до проверки манифеста.
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: no Cargo.toml in the tree"),
        "{}",
        run.output()
    );
}

#[test]
fn missing_directives_are_a_skipped_step_not_a_passed_one() {
    let repo = TempRepo::new("gate-directives-missing");
    let run = repo.tool(&["gate"]);
    assert!(
        run.stdout.contains("directives: no AGENTS.md"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: no Cargo.toml in the tree"),
        "{}",
        run.output()
    );
}

#[test]
fn the_journal_gate_does_not_check_directives() {
    // Коммит только журнала не меняет ни AGENTS.md, ни настройку: дерево без
    // журнала уже прошло калитку, и устаревшие директивы его не останавливают.
    let repo = TempRepo::new("gate-directives-journal-only");
    repo.write("AGENTS.md", "# Agent directives\n\nустарело\n");
    let run = repo.tool(&["gate", "--journal-only"]);
    assert!(
        !run.verdict().starts_with("GATE FAIL: directives"),
        "{}",
        run.output()
    );
}

/// Крейт с тремя настоящими атаками (`compile_fail,E0308`) и заданной
/// настройкой: команда проекта заменяет fmt, clippy и тесты, но проба сверки
/// кодов и атаки выполняются (решение 28).
fn attack_repo(name: &str, config: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    // Атака на элементе: у крейтового doctest нет имени элемента, и калитка его
    // не считает.
    let attack = |n: u8| {
        format!("/// ```compile_fail,E0308\n/// let _: u8 = \"x\";\n/// ```\npub struct A{n};\n\n")
    };
    repo.write("src/lib.rs", &(1..=3).map(attack).collect::<String>());
    repo.write("dacc.toml", &format!("gate_command = \"true\"\n{config}"));
    repo
}

/// Явный пол — точное число: дерево, где прошло больше атак, чем записано в
/// `doctest_floor`, отказывает и называет верное число. Иначе записанный когда-то
/// пол оставлял бы запас, и удалённые атаки не заметил бы никто.
#[test]
fn an_explicit_floor_below_the_attack_count_is_refused() {
    let repo = attack_repo("gate-floor-below", "doctest_floor = \"2\"\n");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: attacks passed 3 above the exact floor 2"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict().contains("doctest_floor = \"3\""),
        "отказ не называет число для обновления: {}",
        run.output()
    );
}

/// Контроль: пол, равный числу прошедших атак, проходит, и вердикт называет
/// число атак.
#[test]
fn an_explicit_floor_equal_to_the_attack_count_passes() {
    let repo = attack_repo("gate-floor-equal", "doctest_floor = \"3\"\n");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().contains("attacks 3"), "{}", run.output());
}

/// Контроль: пол выше числа атак отказывает прежним текстом — атаки не были
/// выполнены или удалены.
#[test]
fn an_explicit_floor_above_the_attack_count_is_refused() {
    let repo = attack_repo("gate-floor-above", "doctest_floor = \"4\"\n");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: attacks passed 3 at floor 4"),
        "{}",
        run.output()
    );
}

/// Потребитель без явного пола держит прежнее правило «не меньше 20»: три
/// атаки отказывают по умолчанию, а не по точному счёту.
#[test]
fn an_unset_floor_keeps_the_default_lower_bound() {
    let repo = attack_repo("gate-floor-unset", "");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: attacks passed 3 at floor 20"),
        "{}",
        run.output()
    );
}
