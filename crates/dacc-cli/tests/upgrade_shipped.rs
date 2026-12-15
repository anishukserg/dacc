//! Шаги перехода DACC поставляются с инструментом (работа w-upgrade-steps-shipped):
//! `cargo dacc upgrade` по умолчанию читает записи, вшитые в бинарь, а не реестр дерева,
//! поэтому работает в проекте без записей DACC и в каталоге вне репозитория; `show`
//! находит поставляемую запись, когда в реестре дерева её нет; диапазон без слов идёт от
//! закрепления дерева до инструмента; `--registry` читает собственные записи проекта.
//! Настоящая команда на временных каталогах, а не вызов функций.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 4 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 4 места на 2026-12-15"
)]
#![expect(clippy::similar_names, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 4 места на 2026-12-15")]

mod common;

use common::upgrade::{at, mixed, outcome_of, stdout};
use common::{tool_at, TempRepo};
use std::fs;
use std::path::{Path, PathBuf};

/// Версия инструмента, под которой собраны тесты: версия пакета.
const TOOL: &str = env!("CARGO_PKG_VERSION");

/// Запись DACC выпуска 1.1.0, которая обязана прийти с инструментом. Ответ `upgrade` режется
/// на 8 КБ и с каждой новой записью теряет хвост: тесты просят `--full`, а не гадают, какая
/// запись ещё влезает.
const SHIPPED: &str = "u-1-1-0-registry-one-include";

/// Корень репозитория DACC: дерево, где шаги лежат и в реестре.
fn dacc_tree() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Каталог вне репозитория git: ни реестра, ни `dacc.toml`, ни журнала.
fn plain_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dacc-cli-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("каталог вне репозитория");
    dir
}

/// `Cargo.lock`, в котором `dacc-work` закреплён на `version`.
fn lock(version: &str) -> String {
    format!("version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"{version}\"\n")
}

/// Чистый проект: репозиторий без `doc/upgrade`, без `dacc.toml` и без журнала.
fn clean_project(name: &str) -> TempRepo {
    TempRepo::new(name)
}

/// Настоящая команда на временном репозитории без `doc/upgrade`: `upgrade 0.6.0 1.1.0`
/// называет шаг DACC, а не отвечает `no upgrade steps` с кодом 0.
#[test]
fn the_steps_of_dacc_come_with_the_tool() {
    let repo = clean_project("upgrade-shipped-clean");
    let out = stdout(&repo, &["upgrade", "0.6.0", "1.1.0", "--full"]);
    assert!(!out.contains("no upgrade steps"), "{out}");
    assert!(
        out.starts_with("upgrade 0.6.0 -> 1.1.0: "),
        "первая строка называет диапазон: {out}"
    );
    for step in [SHIPPED, "u-1-0-0-agents-md", "u-1-1-0-gate-nextest"] {
        assert!(out.contains(step), "{step} нет в:\n{out}");
    }
    // Шаг пред-1.0 в диапазон (0.6.0, 1.1.0] не входит; обязательные идут первыми.
    assert!(!out.contains("u-0-6-0-"), "{out}");
    assert!(
        at(&out, "u-1-1-0-gate-nextest") < at(&out, SHIPPED),
        "{out}"
    );
}

/// То же вне реестра и вне репозитория git: ни реестр, ни `dacc.toml`, ни журнал не нужны,
/// а машинный ответ несёт те же шаги и называет источник.
#[test]
fn the_same_outside_a_registry_and_outside_a_repository() {
    let dir = plain_dir("upgrade-shipped-plain");
    let others = tool_at(&dir, &["ls", "upgrade"], &[]);
    assert_ne!(others.code, 0, "каталог не должен быть репозиторием");
    assert!(
        others.output().contains("not a git repository"),
        "{}",
        others.output()
    );
    let text = tool_at(&dir, &["upgrade", "0.6.0", "1.1.0", "--full"], &[]);
    assert_eq!(text.code, 0, "{}", text.output());
    assert!(text.stdout.contains(SHIPPED), "{}", text.stdout);
    let inside = stdout(
        &clean_project("upgrade-shipped-same"),
        &["upgrade", "0.6.0", "1.1.0", "--full"],
    );
    assert_eq!(text.stdout, inside, "вне репозитория ответ тот же");
    let json = tool_at(
        &dir,
        &["upgrade", "0.6.0", "1.1.0", "--format", "json"],
        &[],
    );
    let outcome = outcome_of(&json);
    let data = common::upgrade::data_of(&outcome);
    assert_eq!(data.get("source").text(), "shipped");
    assert_eq!(data.get("to").text(), "1.1.0");
    assert!(data.get("total").number().unwrap_or(0) > 30, "{data:?}");
    let _ = fs::remove_dir_all(&dir);
}

/// Ни `dacc.toml`, ни журнал, ни сверка версии команде не мешают: остальные команды дерева с
/// испорченной настройкой и журналом отказывают, а `upgrade` отвечает шагами DACC.
#[test]
fn a_broken_config_and_journal_do_not_stop_the_command() {
    let repo = clean_project("upgrade-shipped-broken");
    repo.write("dacc.toml", "no_such_key = \"1\"\n");
    repo.write("doc/journal.toml", "this is [[ not a journal\n");
    repo.write("Cargo.lock", &lock("0.0.1"));
    let others = repo.tool(&["ls", "upgrade"]);
    assert_ne!(others.code, 0, "{}", others.output());
    let out = stdout(&repo, &["upgrade", "0.6.0", "1.1.0", "--full"]);
    assert!(out.contains(SHIPPED), "{out}");
    let bare = stdout(&repo, &["upgrade"]);
    assert!(
        bare.starts_with(&format!("upgrade 0.0.1 -> {TOOL}: ")),
        "{bare}"
    );
    // Отказ дерева остаётся только у `--registry`: он читает настройку.
    let own = repo.tool(&["upgrade", "--registry"]);
    assert_ne!(own.code, 0, "{}", own.output());
}

/// Настоящий ответ равен в дереве DACC и на чистом проекте, байт в байт: поставляемые
/// записи не зависят от того, где они прочитаны.
#[test]
fn the_answer_is_the_same_in_the_dacc_tree_and_in_a_clean_project() {
    let args = ["upgrade", "0.6.0", "1.1.0", "--full"];
    let in_tree = tool_at(&dacc_tree(), &args, &[]);
    assert_eq!(in_tree.code, 0, "{}", in_tree.output());
    let project = stdout(&clean_project("upgrade-shipped-equal"), &args);
    assert!(project.len() > 8192, "{}", project.len());
    assert_eq!(in_tree.stdout.as_bytes(), project.as_bytes());
}

/// Поставляемые записи — это записи `doc/upgrade` дерева DACC, прочитанные тем же разбором:
/// файлы каталога, положенные в `doc/upgrade` временного репозитория, `--registry` читает
/// так же, как ответ без флага читает вшитый файл, на всём диапазоне. Репозиторий временный:
/// калитка гоняет тесты в выгруженном дереве без `.git`, где `--registry` не нашёл бы реестра.
#[test]
fn the_shipped_steps_are_the_records_of_the_dacc_tree() {
    let repo = clean_project("upgrade-shipped-records");
    let mut copied = 0;
    for entry in fs::read_dir(dacc_tree().join("doc/upgrade")).expect("doc/upgrade дерева DACC")
    {
        let path = entry.expect("запись каталога").path();
        if path.extension().is_some_and(|extension| extension == "rs") {
            let name = path.file_name().expect("имя файла").to_string_lossy();
            let text = fs::read_to_string(&path).expect("запись читается");
            repo.write(&format!("doc/upgrade/{name}"), &text);
            copied += 1;
        }
    }
    assert!(copied > 60, "{copied}");
    let range = ["0.0.0", "99.0.0", "--full"];
    let shipped = repo.tool(&[&["upgrade"], &range[..]].concat());
    let registry = repo.tool(&[&["upgrade", "--registry"], &range[..]].concat());
    assert_eq!(registry.code, 0, "{}", registry.output());
    assert!(registry.stdout.contains(SHIPPED), "{}", registry.stdout);
    assert!(
        registry.stdout.starts_with("upgrade 0.0.0 -> 99.0.0: "),
        "{}",
        registry.stdout
    );
    assert_eq!(
        shipped.stdout, registry.stdout,
        "файл поставки разошёлся с doc/upgrade"
    );
}

/// `show` поставляемой записи в дереве проекта: запись показана и источник назван; запись
/// реестра дерева с тем же идентификатором идёт первой и без строки источника.
#[test]
fn show_finds_a_shipped_step_in_a_project_tree() {
    let repo = mixed("upgrade-shipped-show");
    let out = stdout(&repo, &["show", SHIPPED]);
    assert!(
        out.starts_with(&format!("upgrade {SHIPPED} [None] ")),
        "{out}"
    );
    assert!(out.contains("source: shipped with cargo-dacc"), "{out}");
    assert!(
        out.contains(&format!("dacc_work::upgrade!(\"{SHIPPED}\"")),
        "{out}"
    );
    let json = stdout(&repo, &["show", SHIPPED, "--format", "json"]);
    assert!(json.contains("\"schema\": \"dacc-show\""), "{json}");
    assert!(
        json.contains("\"source\": \"shipped with cargo-dacc"),
        "{json}"
    );
    // Запись реестра дерева первая.
    repo.write(
        &format!("doc/upgrade/{SHIPPED}.rs"),
        &common::upgrade::record(SHIPPED, "0.9.0", Some("None"), "own subject", "own how"),
    );
    let own = stdout(&repo, &["show", SHIPPED]);
    assert!(own.contains("own subject"), "{own}");
    assert!(!own.contains("source:"), "{own}");
    // Запись реестра дерева видна и без поставляемой.
    assert!(stdout(&repo, &["show", "u-0-7-0-old"]).contains("old form subject"));
}

/// Несуществующая запись отказывается по-прежнему: код 1 и `record-not-found`; `ls`, `refs`
/// и `find` остались про реестр дерева.
#[test]
fn a_missing_record_is_refused_as_before() {
    let repo = mixed("upgrade-shipped-missing");
    let run = repo.tool(&["show", "u-9-9-9-nothing"]);
    assert_eq!(run.code, 1, "{}", run.output());
    let text = run.output();
    assert!(
        text.contains("record u-9-9-9-nothing is not found in the registry"),
        "{text}"
    );
    assert!(text.contains("[record-not-found]"), "{text}");
    let refs = repo.tool(&["refs", SHIPPED]);
    assert_eq!(refs.code, 1, "refs про реестр дерева: {}", refs.output());
    let ls = stdout(&repo, &["ls", "upgrade"]);
    assert!(!ls.contains(SHIPPED), "{ls}");
    let find = stdout(&repo, &["find", SHIPPED]);
    assert!(!find.contains(&format!("upgrade {SHIPPED}")), "{find}");
}

/// Строка «как прочесть» работает и вне репозитория: подсказка, которую печатает `upgrade`
/// в каталоге без реестра, не ведёт в отказ.
#[test]
fn show_works_outside_a_repository_for_a_shipped_step() {
    let dir = plain_dir("upgrade-shipped-show-plain");
    let shown = tool_at(&dir, &["show", SHIPPED], &[]);
    assert_eq!(shown.code, 0, "{}", shown.output());
    assert!(shown.stdout.contains("source: shipped"), "{}", shown.stdout);
    let missing = tool_at(&dir, &["show", "u-9-9-9-nothing"], &[]);
    assert_eq!(missing.code, 2, "{}", missing.output());
    assert!(
        missing.output().contains("not a git repository"),
        "{}",
        missing.output()
    );
    let _ = fs::remove_dir_all(&dir);
}

/// Без слов диапазон идёт от закрепления дерева до инструмента: ответ тот же, что у
/// явного `upgrade <закрепление> <инструмент>`, и сверка версии ему не мешает (закрепление
/// другого major — отказ у остальных команд).
#[test]
fn without_words_the_range_runs_from_the_pin_to_the_tool() {
    let repo = clean_project("upgrade-shipped-pin-older");
    repo.write("Cargo.lock", &lock("0.6.0"));
    let bare = stdout(&repo, &["upgrade", "--full"]);
    let named = stdout(&repo, &["upgrade", "0.6.0", TOOL, "--full"]);
    assert_eq!(bare, named);
    assert!(
        bare.starts_with(&format!("upgrade 0.6.0 -> {TOOL}: ")),
        "{bare}"
    );
    assert!(bare.contains(SHIPPED), "{bare}");
    let others = repo.tool(&["ls", "upgrade"]);
    assert_eq!(others.code, 0, "ls не сверяет версию: {}", others.output());
    // Верхний край — версия инструмента, а не последний шаг файла поставки.
    repo.set_tool_version("1.0.0");
    let older = stdout(&repo, &["upgrade", "--full"]);
    assert!(older.starts_with("upgrade 0.6.0 -> 1.0.0: "), "{older}");
    assert!(older.contains("u-1-0-0-agents-md"), "{older}");
    assert!(!older.contains("u-1-1-0-"), "{older}");
    let json = repo.tool(&["upgrade", "--format", "json", "--full"]);
    let outcome = outcome_of(&json);
    let data = common::upgrade::data_of(&outcome);
    assert_eq!(data.get("from").text(), "0.6.0");
    assert_eq!(data.get("to").text(), "1.0.0");
}

/// Закрепление равно инструменту или его нет: понятный ответ без шагов, код 0, и в нём
/// названо, что сравнивалось. Закрепление новее инструмента — тоже ответ, а не отказ.
#[test]
fn without_a_pin_or_with_the_pin_of_the_tool_the_answer_says_what_was_compared() {
    let repo = clean_project("upgrade-shipped-pin-equal");
    let none = repo.tool(&["upgrade"]);
    assert_eq!(none.code, 0, "{}", none.output());
    assert!(
        none.stdout.starts_with("no upgrade steps: "),
        "{}",
        none.stdout
    );
    assert!(none.stdout.contains("pins no dacc-work"), "{}", none.stdout);
    assert!(
        none.stdout.contains(&format!("cargo-dacc {TOOL}")),
        "{}",
        none.stdout
    );
    assert!(
        none.stdout.contains("cargo dacc upgrade <from> <to>"),
        "{}",
        none.stdout
    );
    repo.write("Cargo.lock", &lock(TOOL));
    let same = repo.tool(&["upgrade"]);
    assert_eq!(same.code, 0, "{}", same.output());
    assert!(
        same.stdout.starts_with("no upgrade steps: "),
        "{}",
        same.stdout
    );
    assert!(
        same.stdout.contains(&format!("pins dacc-work {TOOL}")),
        "{}",
        same.stdout
    );
    assert!(
        same.stdout.contains(&format!("cargo-dacc {TOOL}")),
        "{}",
        same.stdout
    );
    repo.write("Cargo.lock", &lock("9.9.9"));
    let newer = repo.tool(&["upgrade"]);
    assert_eq!(newer.code, 0, "{}", newer.output());
    assert!(
        newer.stdout.contains("pins dacc-work 9.9.9"),
        "{}",
        newer.stdout
    );
    assert!(newer.stdout.contains("newer"), "{}", newer.stdout);
    // Машинный ответ: тот же объект без шагов и с причиной.
    let json = repo.tool(&["upgrade", "--format", "json"]);
    let outcome = outcome_of(&json);
    let data = common::upgrade::data_of(&outcome);
    assert_eq!(data.get("total").number(), Some(0));
    assert_eq!(data.get("steps").list().len(), 0);
    assert!(
        data.get("note").text().contains("pins dacc-work 9.9.9"),
        "{data:?}"
    );
    assert_eq!(data.get("source").text(), "shipped");
}

/// Пустой выбор при явном диапазоне называет диапазон и версию инструмента, а когда
/// запрошена версия новее инструмента, говорит об этом.
#[test]
fn an_empty_selection_names_the_range_and_the_tool() {
    let repo = clean_project("upgrade-shipped-empty");
    let nothing = stdout(&repo, &["upgrade", "0.0.1", "0.0.2"]);
    assert!(nothing.starts_with("no upgrade steps"), "{nothing}");
    assert!(nothing.contains("0.0.1 -> 0.0.2"), "{nothing}");
    assert!(nothing.contains(&format!("cargo-dacc {TOOL}")), "{nothing}");
    let single = stdout(&repo, &["upgrade", "0.0.2"]);
    assert!(single.contains("for 0.0.2"), "{single}");
    assert!(single.contains(&format!("cargo-dacc {TOOL}")), "{single}");
    // Начало диапазона выше любой записи каталога: записи следующего выпуска
    // (to новее инструмента) не должны делать выбор непустым.
    let newer = stdout(&repo, &["upgrade", "9.9.8", "9.9.9"]);
    assert!(newer.contains("9.9.8 -> 9.9.9"), "{newer}");
    assert!(newer.contains(&format!("cargo-dacc {TOOL}")), "{newer}");
    assert!(newer.contains("newer than the tool"), "{newer}");
    let json = repo.tool(&["upgrade", "9.9.8", "9.9.9", "--format", "json"]);
    let outcome = outcome_of(&json);
    let note = common::upgrade::data_of(&outcome)
        .get("note")
        .text()
        .to_owned();
    assert!(note.contains("newer than the tool"), "{note}");
    assert_eq!(
        common::upgrade::data_of(&outcome).get("steps").list().len(),
        0
    );
}

/// `--registry` читает собственные записи проекта, как раньше, и не подмешивает шаги DACC;
/// без слов — все шаги каталога.
#[test]
fn the_registry_flag_reads_the_records_of_the_project() {
    let repo = mixed("upgrade-shipped-registry");
    let out = stdout(&repo, &["upgrade", "--registry", "0.0.1", "0.8.0"]);
    assert_eq!(
        out.lines().next(),
        Some("upgrade 0.0.1 -> 0.8.0: 2 required, 2 other"),
        "{out}"
    );
    assert!(out.contains("HOW-MUST do that"), "{out}");
    assert!(!out.contains("u-1-"), "{out}");
    let all = stdout(&repo, &["upgrade", "--registry"]);
    assert_eq!(
        all.lines().next(),
        Some("upgrade (all steps): 2 required, 2 other"),
        "{all}"
    );
    let json = repo.tool(&[
        "upgrade",
        "--registry",
        "0.0.1",
        "0.8.0",
        "--format",
        "json",
    ]);
    let outcome = outcome_of(&json);
    assert_eq!(
        common::upgrade::data_of(&outcome).get("source").text(),
        "registry"
    );
    let flag_last = stdout(&repo, &["upgrade", "0.0.1", "0.8.0", "--registry"]);
    assert_eq!(flag_last, out);
}

/// Пустой каталог записей проекта: ответ говорит, что в `<doc>/upgrade` записей нет, а шаги
/// DACC даёт команда без флага; каталог с записями вне диапазона называет диапазон.
#[test]
fn an_empty_registry_says_so_and_points_to_the_command_without_the_flag() {
    let repo = clean_project("upgrade-shipped-registry-empty");
    let out = stdout(&repo, &["upgrade", "--registry", "0.6.0", "1.1.0"]);
    assert!(out.contains("no upgrade records in doc/upgrade"), "{out}");
    assert!(out.contains("cargo dacc upgrade 0.6.0 1.1.0"), "{out}");
    assert!(!out.contains("--registry 0.6.0"), "{out}");
    let json = repo.tool(&["upgrade", "--registry", "--format", "json"]);
    let outcome = outcome_of(&json);
    let note = common::upgrade::data_of(&outcome)
        .get("note")
        .text()
        .to_owned();
    assert!(note.contains("no upgrade records in doc/upgrade"), "{note}");
    let filled = mixed("upgrade-shipped-registry-range");
    let none = stdout(&filled, &["upgrade", "--registry", "0.8.0", "0.9.0"]);
    assert!(none.starts_with("no upgrade steps"), "{none}");
    assert!(none.contains("0.8.0 -> 0.9.0"), "{none}");
    assert!(none.contains("doc/upgrade"), "{none}");
    // `--registry` вне репозитория: реестра нет, и это называет отказ.
    let dir = plain_dir("upgrade-shipped-registry-plain");
    let outside = tool_at(&dir, &["upgrade", "--registry"], &[]);
    assert_eq!(outside.code, 2, "{}", outside.output());
    assert!(
        outside.output().contains("not a git repository"),
        "{}",
        outside.output()
    );
    let _ = fs::remove_dir_all(&dir);
}

/// Файл поставки входит в пакет крейта: без него `include_str!` не собрал бы крейт из
/// опубликованного пакета. Список файлов пакета называет сам cargo, без сборки и без сети.
#[test]
fn the_package_carries_the_shipped_steps() {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let output = common::clean(&cargo)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["package", "--list", "--allow-dirty", "--offline"])
        .output()
        .expect("cargo не запустился");
    let list = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        output.status.success(),
        "cargo package --list: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        list.lines().any(|line| line == "upgrade-steps.txt"),
        "upgrade-steps.txt нет в пакете dacc-cli:\n{list}"
    );
}
