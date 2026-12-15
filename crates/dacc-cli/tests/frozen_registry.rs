//! Заморозка образцов реестра (ADR-2026-076, работы w-records-frozen-form и
//! w-registry-one-include): файлы `examples/frozen-registry` (прямые зависимости от крейтов
//! слоёв и список include) и `examples/frozen-facade` (одна зависимость `dacc` и одна строка
//! include) — записи всех видов в форме 1.1, журнал, таксономия и крейт реестра — не меняются
//! в пределах major. Хэш содержимого каждого записан здесь константой; тест краснеет на любой
//! правке, добавлении, удалении и переименовании файла. Обе формы собираются и обе заморожены.
//!
//! Что тест не доказывает: что образец собирается. Это делает калитка: образец
//! — член рабочего пространства, и его собирает каждый прогон. Тест держит
//! другое: образец не подправили под новый выпуск вместо того, чтобы сохранить
//! форму записей.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 9 мест на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(
    clippy::missing_assert_message,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 2 места на 2026-12-15")]

mod common;

use common::frozen::{directory_hash, fnv1a_64, Sample, FACADE, REGISTRY};
use std::fs;

/// Хэш замороженного образца. Менять константу — значит менять образец. Выпуск 1.1 ещё не
/// опубликован: переименование вариантов `Discharge` (работа w-api-lints-1-1-0) вошло в форму
/// 1.1 до заморозки; после публикации правка образца — нарушение обещания.
const FROZEN_HASH: u64 = 0x56ab_15fe_0ea4_de33;

/// Хэш замороженного образца на одном фасаде (`examples/frozen-facade`). Менять константу —
/// значит менять образец.
const FACADE_HASH: u64 = 0x6dc5_efe7_7534_94d1;

/// Образец прежней формы не изменился. Отказ называет текущий хэш, число файлов и правило.
#[test]
fn the_frozen_sample_is_unchanged() {
    if let Err(message) = REGISTRY.verify(&REGISTRY.dir(), FROZEN_HASH) {
        panic!("{message}");
    }
}

/// Образец на одном фасаде не изменился: обе формы подключения заморожены, а не только прежняя.
#[test]
fn the_frozen_facade_sample_is_unchanged() {
    if let Err(message) = FACADE.verify(&FACADE.dir(), FACADE_HASH) {
        panic!("{message}");
    }
}

/// Хэш — настоящий FNV-1a на 64 бита: известные значения алгоритма.
#[test]
fn the_hash_is_fnv_1a_64() {
    assert_eq!(fnv1a_64(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a_64(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(fnv1a_64(b"foobar"), 0x8594_4171_f739_67e8);
}

/// Сверка живая: копия образца проходит её, а правка байта, добавленный, удалённый и
/// переименованный файл — нет. Тест держит саму сверку: она не отвечает `Ok` всегда и не
/// сверяет каталог с его же хэшем. Проверяются оба образца: у каждого своя константа.
fn the_check_sees_changes(sample: Sample, expected: u64, record: &str, word: &str, longer: &str) {
    let case = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-cli")
        .join(format!(
            "frozen-hash-{}-{}",
            sample.name,
            std::process::id()
        ));
    let _ = fs::remove_dir_all(&case);
    sample.copy(&case);
    assert_eq!(directory_hash(&case), directory_hash(&sample.dir()));
    assert_eq!(sample.verify(&case, expected), Ok(()), "копия образца");

    let record_path = case.join(record);
    let text = fs::read_to_string(&record_path).expect("запись образца");
    assert!(text.contains(word), "{record} без слова {word}");
    fs::write(&record_path, text.replacen(word, longer, 1)).expect("правка");
    let refusal = sample
        .verify(&case, expected)
        .expect_err("правка содержимого");
    assert!(
        refusal.contains(sample.constant),
        "отказ не называет константу: {refusal}"
    );
    fs::write(&record_path, &text).expect("возврат");
    assert_eq!(sample.verify(&case, expected), Ok(()), "возврат правки");

    fs::write(case.join("extra.rs"), "//! Лишний файл.\n").expect("лишний файл");
    assert!(sample.verify(&case, expected).is_err(), "добавленный файл");
    fs::remove_file(case.join("extra.rs")).expect("уборка");

    fs::remove_file(&record_path).expect("удаление");
    assert!(sample.verify(&case, expected).is_err(), "удалённый файл");
    fs::write(&record_path, &text).expect("возврат");

    let renamed = record_path.with_file_name("renamed.rs");
    fs::rename(&record_path, renamed).expect("переименование");
    assert!(
        sample.verify(&case, expected).is_err(),
        "переименованный файл"
    );
    let _ = fs::remove_dir_all(&case);
}

#[test]
fn the_check_sees_content_added_removed_and_renamed_files() {
    the_check_sees_changes(
        REGISTRY,
        FROZEN_HASH,
        "limitation/l-frozen.rs",
        "Ограничение",
        "Ограничения",
    );
}

#[test]
fn the_check_sees_the_same_changes_in_the_facade_sample() {
    the_check_sees_changes(
        FACADE,
        FACADE_HASH,
        "limitation/l-facade.rs",
        "Ограничение",
        "Ограничения",
    );
}

/// Хэши двух образцов разные: сверка одного не проходит на каталоге другого, то есть
/// константы не перепутаны и сверка не слепа к каталогу.
#[test]
fn the_two_samples_do_not_share_a_hash() {
    assert_ne!(FROZEN_HASH, FACADE_HASH);
    assert!(REGISTRY.verify(&FACADE.dir(), FROZEN_HASH).is_err());
    assert!(FACADE.verify(&REGISTRY.dir(), FACADE_HASH).is_err());
}

/// Строки раздела манифеста: от заголовка `[name]` до следующего заголовка, без пустых.
fn section(manifest: &str, name: &str) -> Vec<String> {
    manifest
        .lines()
        .skip_while(|line| line.trim() != format!("[{name}]"))
        .skip(1)
        .take_while(|line| !line.trim_start().starts_with('['))
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// Образец на одном фасаде держит форму, а не копию прежнего: зависимости — только `dacc` и
/// `chrono`, build-зависимость — только `dacc`, `lib.rs` подключает порождённое одной строкой, а
/// ни один его файл не называет крейт слоя. Хэш замораживает содержимое, но его константу можно
/// сменить осознанно; этот тест не даёт образцу незаметно стать вторым образцом прежней формы.
#[test]
fn the_facade_sample_depends_on_the_facade_alone_and_includes_once() {
    let dir = FACADE.dir();
    let manifest = fs::read_to_string(dir.join("Cargo.toml")).expect("манифест образца");
    let names = |name: &str| -> Vec<String> {
        section(&manifest, name)
            .iter()
            .map(|line| line.split('=').next().unwrap_or_default().trim().to_owned())
            .collect()
    };
    assert_eq!(names("dependencies"), ["dacc", "chrono"], "{manifest}");
    assert_eq!(names("build-dependencies"), ["dacc"], "{manifest}");
    let lib = fs::read_to_string(dir.join("lib.rs")).expect("lib.rs образца");
    assert_eq!(lib.matches("include!(").count(), 1, "{lib}");
    assert!(lib.contains("include!(concat!(env!(\"OUT_DIR\"), \"/dacc-registry.rs\"));"));
    assert!(lib.contains("\ndacc::check_crate!();\n"));
    let build = fs::read_to_string(dir.join("build.rs")).expect("build.rs образца");
    assert!(build.contains("dacc::emit_registry(") && build.contains("dacc::emit_markup("));
    for path in common::frozen::files(&dir)
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
    {
        let text = fs::read_to_string(dir.join(path)).expect("файл образца");
        for layer in [
            "dacc_core",
            "dacc_knowledge",
            "dacc_work",
            "dacc_rules",
            "dacc_derive",
            "dacc_scan",
            "dacc_journal",
            "dacc_access",
        ] {
            assert!(
                !text.contains(layer),
                "{}: называет {layer}",
                path.display()
            );
        }
    }
}

/// Прежний образец остаётся в прежней форме: прямые зависимости и список include, а не фасад.
/// Заморожены обе формы, и одна не подменяет другую.
#[test]
fn the_registry_sample_keeps_the_direct_form() {
    let dir = REGISTRY.dir();
    let manifest = fs::read_to_string(dir.join("Cargo.toml")).expect("манифест образца");
    assert!(section(&manifest, "dependencies")
        .iter()
        .any(|l| l.starts_with("dacc-core")));
    assert!(!manifest.contains("dacc = "), "{manifest}");
    let lib = fs::read_to_string(dir.join("lib.rs")).expect("lib.rs образца");
    assert_eq!(lib.matches("include!(").count(), 10, "{lib}");
    assert!(!lib.contains("dacc-registry.rs"), "{lib}");
}

/// Оба образца — члены рабочего пространства: один `cargo check --workspace` собирает обе формы
/// вместе, и калитка собирает их в каждом прогоне.
#[test]
fn both_samples_are_workspace_members_built_together() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml");
    let manifest = fs::read_to_string(root).expect("корневой манифест");
    for sample in [FACADE, REGISTRY] {
        assert!(
            manifest.contains(&format!("\"examples/{}\"", sample.name)),
            "{} не член рабочего пространства: {manifest}",
            sample.name
        );
    }
}
