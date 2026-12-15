//! Отсутствующий каталог реестра, кроме `adr`, считается пустым (решение 75, работа
//! w-project-init): git не хранит пустых каталогов, поэтому реестру нового проекта не нужны
//! заглушки. `adr` остаётся обязательным: реестр без единого решения отказывает, как и прежде.
//!
//! Ловушка — перезапуск `build.rs`. Cargo считает `rerun-if-changed` на несуществующем пути
//! изменённым при каждой сборке, а появление каталога обязано вызвать пересканирование. Поэтому
//! проверка — настоящая повторная сборка: без изменений скан не перезапускается, после создания
//! каталога и записи в нём — перезапускается.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 7 мест на 2026-12-15")]

use dacc_scan::ScanError;
use std::fs;
use std::path::Path;

#[path = "support/registry_build.rs"]
mod registry_build;
use registry_build::{cargo_build, emit, fixture, stderr};

const GROUP: &str = "dacc-scan-missing-dirs";

/// Все каталоги и файлы реестра фикстуры, кроме `adr` и таксономии.
const OPTIONAL: [&str; 17] = [
    "rfc",
    "thrust",
    "slice",
    "work",
    "obligation",
    "limitation",
    "upgrade",
    "invariant",
    "review",
    "guarantee",
    "level",
    "admission",
    "journal",
    "journal.toml",
    "component",
    "rule",
    "intake",
];

/// Реестр нового проекта: решение и таксономия, больше ничего. Фикстура лежит в каталоге сборки
/// репозитория DACC, и без своего `.git` скан следил бы за `.git` чужого репозитория: его
/// индекс обновляет любой `git status`, и сборка «без изменений» перезапускалась бы без причины.
fn bare(tag: &str) -> std::path::PathBuf {
    let root = fixture(GROUP, tag, None, &[]);
    let mut git = std::process::Command::new("git");
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            git.env_remove(key);
        }
    }
    let init = git.args(["init", "-q"]).current_dir(&root).status();
    assert!(init.expect("git запущен").success(), "git init");
    // Каталог сборки общий у тестов группы, а отпечаток крейта-члена считается по имени и пути
    // от корня: одноимённые фикстуры делили бы его и перезапускали друг друга. Имя — по метке.
    let manifest = root.join("registry/Cargo.toml");
    let text = fs::read_to_string(&manifest).expect("манифест прочитан");
    let named = text.replace(
        "name = \"fixture-registry\"",
        &format!("name = \"fixture-missing-{tag}\""),
    );
    assert_ne!(text, named, "имя фикстуры не найдено");
    fs::write(&manifest, named).expect("манифест записан");
    let registry = root.join("registry");
    for name in OPTIONAL {
        let path = registry.join(name);
        if path.is_dir() {
            fs::remove_dir_all(&path).expect("каталог убран");
        } else if path.exists() {
            fs::remove_file(&path).expect("файл убран");
        }
    }
    root
}

/// Скан реестра из одного `adr` обходится без остальных каталогов, а порождённое собирается
/// настоящей `cargo build`.
#[test]
fn a_registry_of_one_decision_scans_and_builds() {
    let root = bare("bare");
    let plan = emit(&root).expect("скан реестра без каталогов");
    assert!(plan.contains("pub mod"), "{plan}");
    let built = cargo_build(GROUP, &root);
    assert!(built.status.success(), "{}", stderr(&built));
}

/// `adr` обязателен: отсутствие каталога — ошибка ввода-вывода с его именем, как прежде. Это
/// не «пустой реестр»: пустой каталог отказывает проверкой живости (следующий тест).
#[test]
fn a_missing_adr_directory_still_refuses() {
    let root = bare("no-adr");
    fs::remove_dir_all(root.join("registry/adr")).expect("каталог решений убран");
    match emit(&root) {
        Err(ScanError::Io(text)) => assert!(text.contains("adr"), "{text}"),
        other => panic!("реестр без каталога adr принят или отказал иначе: {other:?}"),
    }
}

/// Реестр без единого решения отказывает, как и прежде: проверка живости, а не пустой успех.
#[test]
fn a_registry_without_any_decision_refuses() {
    let root = bare("empty-adr");
    fs::remove_file(root.join("registry/adr/adr-direct-plan.rs")).expect("решение убрано");
    match emit(&root) {
        Err(ScanError::DeadPattern { .. }) => {}
        other => panic!("реестр без решений принят или отказал иначе: {other:?}"),
    }
}

fn compiled(output: &std::process::Output) -> bool {
    stderr(output).contains("Compiling")
}

fn record(registry: &Path, dir: &str, name: &str, text: &str) {
    fs::create_dir_all(registry.join(dir)).expect("каталог создан");
    fs::write(registry.join(dir).join(name), text).expect("запись создана");
}

/// Настоящая повторная сборка. Без изменений `build.rs` не перезапускается: отсутствующие
/// каталоги не объявлены в `rerun-if-changed`, иначе Cargo считал бы их изменёнными всегда.
/// Новый каталог с записью перезапускает скан, и запись видна в порождённом коде; запись,
/// добавленная в уже существующий каталог, тоже.
#[test]
fn a_new_directory_reruns_the_scan_and_an_unchanged_registry_does_not() {
    let root = bare("rerun");
    let registry = root.join("registry");
    let first = cargo_build(GROUP, &root);
    assert!(first.status.success(), "{}", stderr(&first));
    assert!(compiled(&first), "{}", stderr(&first));

    let again = cargo_build(GROUP, &root);
    assert!(again.status.success(), "{}", stderr(&again));
    assert!(
        !compiled(&again),
        "сборка без изменений перезапустила build.rs: отсутствующий путь объявлен в rerun-if-changed\n{}",
        stderr(&again)
    );

    record(
        &registry,
        "thrust",
        "t-x.rs",
        "use dacc_core::NonEmptyStr;\n\
         dacc_work::thrust!(\"t-x\", title: NonEmptyStr::new(\"Направление\"), outcome: NonEmptyStr::new(\"Исход\"),);\n",
    );
    let created = cargo_build(GROUP, &root);
    assert!(created.status.success(), "{}", stderr(&created));
    assert!(
        compiled(&created),
        "каталог thrust появился, а скан не перезапущен\n{}",
        stderr(&created)
    );

    let steady = cargo_build(GROUP, &root);
    assert!(
        !compiled(&steady),
        "сборка после появления каталога снова перезапускает скан\n{}",
        stderr(&steady)
    );

    record(
        &registry,
        "thrust",
        "t-y.rs",
        "use dacc_core::NonEmptyStr;\n\
         dacc_work::thrust!(\"t-y\", title: NonEmptyStr::new(\"Ещё\"), outcome: NonEmptyStr::new(\"Исход\"),);\n",
    );
    let added = cargo_build(GROUP, &root);
    assert!(added.status.success(), "{}", stderr(&added));
    assert!(compiled(&added), "{}", stderr(&added));
}
