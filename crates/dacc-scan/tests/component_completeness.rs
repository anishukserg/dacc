//! Полнота записей component! (решение 56, работа w-component-record): каждый
//! член снимка `workspace.tsv` принадлежит ровно одной записи. Нарушение — ошибка
//! скана с именем члена, а не находка гейта.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 4 места на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 1 место на 2026-12-15")]

#[path = "support/third_party_fixture.rs"]
mod third_party_fixture;

use std::{
    fs,
    path::{Path, PathBuf},
};
use third_party_fixture::{put, record as third_party, refusal, snapshot, snapshot_publishing};

/// Колонки записей сторонних зависимостей: «в продукте» по снимку (работа w-component-columns).
#[path = "component_completeness/columns.rs"]
mod columns;

const ACTIVE: &str = "dacc_knowledge::adr!(status: DocStatus::Active,);";

/// Запись component! для члена; путь члена — через модуль `workspace`.
fn record(id: &str, ident: &str) -> String {
    format!(
        "dacc_work::component!(\"{id}\",\n    member: crate::workspace::{ident},\n    \
         subsystem: taxon!(Subsystem, Scan),\n    owner: taxon!(Team, Core),\n    \
         rules: RulesEntry::Macro,\n);\n"
    )
}

/// Каталог реестра с пустыми каталогами записей (включая `component`), одним
/// решением, снимком и заданными записями компонентов: имя файла → текст.
fn fixture(tag: &str, snapshot: Option<&str>, components: &[(&str, String)]) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-scan-component")
        .join(format!("{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for dir in [
        "adr",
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
        "component",
        "out",
    ] {
        fs::create_dir_all(root.join(dir)).expect("каталог создан");
    }
    fs::write(root.join("adr/adr-direct-plan.rs"), ACTIVE).expect("запись создана");
    if let Some(text) = snapshot {
        fs::write(root.join("workspace.tsv"), text).expect("снимок записан");
    }
    for (name, text) in components {
        fs::write(root.join("component").join(name), text).expect("запись компонента записана");
    }
    root
}

fn emit(root: &Path) -> Result<(), dacc_scan::ScanError> {
    dacc_scan::emit_registry(root, &[], &root.join("out"))
}

/// Обе записи на месте — скан проходит и порождает модуль `component`.
#[test]
fn every_member_with_a_component_record_passes() {
    let root = fixture(
        "complete",
        Some(&snapshot("", "")),
        &[
            ("c-alpha.rs", record("c-alpha", "alpha")),
            ("c-beta-two.rs", record("c-beta-two", "beta_two")),
        ],
    );
    emit(&root).expect("полный набор записей принят");
    let plan = fs::read_to_string(root.join("out/plan.rs")).expect("plan.rs записан");
    assert!(plan.contains("ALL_COMPONENTS"), "{plan}");
    assert!(plan.contains("pub mod component {"), "{plan}");
    assert!(
        plan.contains("ComponentRef::__from_scan(\"c-beta-two\")"),
        "{plan}"
    );
}

/// У члена нет записи — ошибка называет члена.
#[test]
fn a_member_without_a_component_record_is_refused() {
    let root = fixture(
        "missing",
        Some(&snapshot("", "")),
        &[("c-alpha.rs", record("c-alpha", "alpha"))],
    );
    let error = emit(&root).expect_err("член без записи принят").to_string();
    assert!(
        error.contains("member beta-two has no component! record"),
        "{error}"
    );
    assert!(!error.contains("member alpha has"), "{error}");
}

/// Каталога записей нет вовсе — не хуже пустого каталога: все члены без записей.
#[test]
fn a_missing_component_directory_leaves_every_member_uncovered() {
    let root = fixture("nodir", Some(&snapshot("", "")), &[]);
    fs::remove_dir_all(root.join("component")).expect("каталог удалён");
    let error = emit(&root)
        .expect_err("члены без записей приняты")
        .to_string();
    assert!(
        error.contains("member alpha has no component! record"),
        "{error}"
    );
}

/// Две записи на одного члена — ошибка, а не молчаливый выбор одной из них.
#[test]
fn two_component_records_for_one_member_are_refused() {
    let root = fixture(
        "duplicate",
        Some(&snapshot("", "")),
        &[
            ("c-alpha.rs", record("c-alpha", "alpha")),
            ("c-alpha-again.rs", record("c-alpha-again", "alpha")),
            ("c-beta-two.rs", record("c-beta-two", "beta_two")),
        ],
    );
    let error = emit(&root)
        .expect_err("две записи на члена приняты")
        .to_string();
    assert!(
        error.contains("member alpha has more than one component! record"),
        "{error}"
    );
    assert!(error.contains("c-alpha"), "{error}");
}

/// Запись без поля member не может доказать покрытие.
#[test]
fn a_component_record_without_a_member_field_is_refused() {
    let bare = "dacc_work::component!(\"c-alpha\", owner: taxon!(Team, Core),);\n".to_owned();
    let root = fixture("nomember", Some(&snapshot("", "")), &[("c-alpha.rs", bare)]);
    let error = emit(&root)
        .expect_err("запись без member принята")
        .to_string();
    assert!(error.contains("no `member:` field"), "{error}");
}

/// Снимка нет — полноту не с чем сверять: записи не требуются.
#[test]
fn without_a_snapshot_there_is_no_completeness_check() {
    let root = fixture("nosnapshot", None, &[]);
    emit(&root).expect("без снимка полнота не проверяется");
}

/// Записи компонентов обоих членов снимка `snapshot`: `alpha` и `beta-two`.
fn components() -> [(&'static str, String); 2] {
    [
        ("c-alpha.rs", record("c-alpha", "alpha")),
        ("c-beta-two.rs", record("c-beta-two", "beta_two")),
    ]
}

/// Реестр со снимком `snapshot` и записями сторонних зависимостей: имя файла и текст. Корень
/// реестра; записи положены.
fn registry_with(tag: &str, snapshot: &str, records: &[(&str, String)]) -> PathBuf {
    let root = fixture(tag, Some(snapshot), &components());
    put(&root, records).expect("записи сторонних зависимостей записаны");
    root
}

/// Реестр со снимком `ext` (поля `ext=` двух членов, оба публикуемые) и записями сторонних
/// зависимостей.
fn third_party_registry(tag: &str, ext: (&str, &str), records: &[(&str, String)]) -> PathBuf {
    registry_with(tag, &snapshot(ext.0, ext.1), records)
}

/// Сторонние прямые зависимости любого вида и любого члена покрыты записями: один пакет у двух
/// членов и в двух видах — одна запись; сборка проходит и порождает модуль `third_party`.
#[test]
fn every_direct_dependency_with_a_record_passes() {
    let root = third_party_registry(
        "tp-complete",
        (
            "chrono:normal:registry,syn:dev:registry",
            "chrono:build:registry,local:normal:path",
        ),
        &[
            ("tp-chrono.rs", third_party("tp-chrono", "chrono", "Yes")),
            ("tp-syn.rs", third_party("tp-syn", "syn", "No")),
            ("tp-local.rs", third_party("tp-local", "local", "Yes")),
        ],
    );
    emit(&root).expect("полный набор записей принят");
    let plan = fs::read_to_string(root.join("out/plan.rs")).expect("plan.rs записан");
    assert!(plan.contains("ALL_THIRD_PARTIES"), "{plan}");
    assert!(
        plan.contains("ThirdPartyRef::__from_scan(\"tp-syn\")"),
        "{plan}"
    );
}

/// Новая прямая зависимость без записи — отказ с именем пакета и члена.
#[test]
fn a_direct_dependency_without_a_record_is_refused() {
    let root = third_party_registry(
        "tp-missing",
        ("chrono:normal:registry", "syn:dev:registry"),
        &[("tp-chrono.rs", third_party("tp-chrono", "chrono", "Yes"))],
    );
    let error = refusal(emit(&root));
    assert!(
        error.contains("package syn (a direct dependency of beta-two) has no third_party! record"),
        "{error}"
    );
}

/// Без записей `third_party!` проверки нет (по запросу проекта): зависимость без записи и снимок
/// из шести полей, как у выпуска 1.1, собираются — и без каталога, и с пустым каталогом (git его
/// не хранит, поэтому дерево и клон судятся одинаково).
#[test]
fn without_a_third_party_record_there_is_no_check() {
    let old = "# порождено cargo dacc emit workspace — не править\n\
        alpha\tcrates/alpha\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=\n";
    for with_directory in [false, true] {
        let text = snapshot("chrono:normal:registry", "");
        let with_ext = fixture("tp-nodir", Some(&text), &components());
        let six = fixture(
            "tp-nodir-old",
            Some(old),
            &[("c-alpha.rs", record("c-alpha", "alpha"))],
        );
        if with_directory {
            put(&with_ext, &[]).expect("пустой каталог записей создан");
            put(&six, &[]).expect("пустой каталог записей создан");
        }
        emit(&with_ext).unwrap_or_else(|error| panic!("{with_directory}: {error}"));
        emit(&six).unwrap_or_else(|error| panic!("{with_directory}: {error}"));
    }
}

/// Лишняя запись (пакет, от которого не зависит ни один член) и две записи на один пакет — отказ,
/// а не молчаливый выбор одной из них.
#[test]
fn a_surplus_record_and_two_records_for_one_package_are_refused() {
    let chrono = ("tp-chrono.rs", third_party("tp-chrono", "chrono", "Yes"));
    for (tag, extra, needles) in [
        (
            "tp-extra",
            ("tp-serde.rs", third_party("tp-serde", "serde", "Yes")),
            [
                "tp-serde names package serde",
                "no workspace member depends on directly",
            ],
        ),
        (
            "tp-twice",
            (
                "tp-chrono-again.rs",
                third_party("tp-chrono-again", "chrono", "Yes"),
            ),
            [
                "package chrono has more than one third_party! record",
                "tp-chrono-again",
            ],
        ),
    ] {
        let root = third_party_registry(
            tag,
            ("chrono:normal:registry", ""),
            &[chrono.clone(), extra],
        );
        let error = refusal(emit(&root));
        for needle in needles {
            assert!(error.contains(needle), "{tag}: {error}");
        }
    }
}

/// Запись без поля `package:` не может доказать покрытие.
#[test]
fn a_record_without_a_package_field_is_refused() {
    let bare = "dacc_work::third_party!(\"tp-chrono\", title: NonEmptyStr::new(\"x\"),);\n";
    let root = third_party_registry(
        "tp-nopackage",
        ("chrono:normal:registry", ""),
        &[("tp-chrono.rs", bare.to_owned())],
    );
    let error = refusal(emit(&root));
    assert!(error.contains("no `package:` field"), "{error}");
}

/// Запись есть, а в снимке нет полей `ext=` и `publish=` — прежний формат: отказ с лечением, а не молчаливое
/// «зависимостей нет». Текст отказа называет записи, а не каталог.
#[test]
fn a_snapshot_without_the_ext_field_is_stale_when_a_record_exists() {
    let old = "# порождено cargo dacc emit workspace — не править\n\
        alpha\tcrates/alpha\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=\n";
    let root = fixture(
        "tp-stale",
        Some(old),
        &[("c-alpha.rs", record("c-alpha", "alpha"))],
    );
    put(
        &root,
        &[("tp-chrono.rs", third_party("tp-chrono", "chrono", "Yes"))],
    )
    .expect("запись сторонней зависимости записана");
    let result = emit(&root);
    assert!(
        matches!(result, Err(dacc_scan::ScanError::StaleSnapshot { .. })),
        "{result:?}"
    );
    let error = refusal(result);
    assert!(
        error.contains("has no `ext=` and `publish=` fields"),
        "{error}"
    );
    assert!(error.contains("third_party records"), "{error}");
    assert!(error.contains("cargo dacc emit workspace"), "{error}");
}
