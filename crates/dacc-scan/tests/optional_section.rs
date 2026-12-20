//! Секция необязательных полей в тексте записи (ADR-2026-076, работа
//! w-records-frozen-form): скан читает записи с `;` так же, как без него.
//! Идентификатор, статус и член компонента, стоящие последними перед `;`,
//! читаются без знака, а запись с пустой секцией проходит полную сборку реестра.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use std::{
    fs,
    path::{Path, PathBuf},
};

use dacc_scan::Status;

const SNAPSHOT: &str = "# порождено cargo dacc emit workspace — не править\n\
    alpha\tcrates/alpha\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=\text=\tpublish=yes\n";

/// Каталог реестра с каталогами записей, снимком и заданными записями: путь
/// от каталога → текст.
fn fixture(tag: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-scan-optional-section")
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
    fs::write(root.join("workspace.tsv"), SNAPSHOT).expect("снимок записан");
    for (path, text) in files {
        fs::write(root.join(path), text).expect("запись создана");
    }
    root
}

/// Статус решения читается без `;`: пустая секция, запятая перед `;` и запятая
/// после него дают тот же статус, что и запись без секции.
#[test]
fn the_status_before_a_semicolon_is_read_without_it() {
    let root = fixture(
        "status",
        &[
            (
                "adr/adr-plain.rs",
                "dacc_knowledge::adr!(status: DocStatus::Active,);",
            ),
            (
                "adr/adr-section.rs",
                "dacc_knowledge::adr!(status: DocStatus::Active;);",
            ),
            (
                "adr/adr-comma.rs",
                "dacc_knowledge::adr!(status: DocStatus::Deprecated,;);",
            ),
            (
                "adr/adr-after.rs",
                "dacc_knowledge::adr!(status: DocStatus::Draft;,);",
            ),
        ],
    );
    let found = dacc_scan::scan_decisions(&root.join("adr")).expect("записи приняты");
    let status = |slug: &str| {
        found
            .iter()
            .find(|entry| entry.slug == slug)
            .map(|entry| entry.status)
    };
    assert_eq!(status("adr-plain"), Some(Status::Active));
    assert_eq!(status("adr-section"), Some(Status::Active));
    assert_eq!(status("adr-comma"), Some(Status::Deprecated));
    assert_eq!(status("adr-after"), Some(Status::Draft));
}

/// Член компонента, стоящий последним перед `;`, читается как член: покрытие
/// снимка находит запись, а поля секции за `;` членом не становятся.
#[test]
fn the_component_member_before_a_semicolon_covers_the_snapshot() {
    let record =
        "dacc_work::component!(\"c-alpha\",\n    subsystem: taxon!(Subsystem, Scan),\n    \
                  owner: taxon!(Team, Core),\n    rules: RulesEntry::Macro,\n    \
                  member: crate::workspace::alpha;\n    accepted: crate::reason::beta,\n);\n";
    let root = fixture(
        "component",
        &[
            (
                "adr/adr-direct-plan.rs",
                "dacc_knowledge::adr!(status: DocStatus::Active,);",
            ),
            ("component/c-alpha.rs", record),
        ],
    );
    dacc_scan::emit_registry(&root, &[], &root.join("out")).expect("запись с `;` принята");
    let plan = fs::read_to_string(root.join("out/plan.rs")).expect("plan.rs записан");
    assert!(plan.contains("ALL_COMPONENTS"), "{plan}");

    let without = fixture(
        "component-missing",
        &[(
            "adr/adr-direct-plan.rs",
            "dacc_knowledge::adr!(status: DocStatus::Active,);",
        )],
    );
    let refused = dacc_scan::emit_registry(&without, &[], &without.join("out"));
    assert!(
        refused.is_err_and(|error| error.to_string().contains("alpha")),
        "снимок без записи компонента не принят"
    );
}

/// Идентификатор записи читается первым токеном: секция за `;` его не трогает, а
/// расхождение с именем файла по-прежнему отказ.
#[test]
fn the_record_id_is_checked_with_a_section_present() {
    let ok = fixture(
        "id",
        &[
            (
                "adr/adr-direct-plan.rs",
                "dacc_knowledge::adr!(status: DocStatus::Active,);",
            ),
            (
                "work/w-section.rs",
                "dacc_work::work!(\"w-section\", title: NonEmptyStr::new(\"x\"); );",
            ),
        ],
    );
    // Покрытие членов здесь не предмет: снимок убран.
    fs::remove_file(ok.join("workspace.tsv")).expect("снимок убран");
    dacc_scan::emit_registry(&ok, &[], &ok.join("out")).expect("запись с секцией принята");

    let bad = fixture(
        "id-mismatch",
        &[
            (
                "adr/adr-direct-plan.rs",
                "dacc_knowledge::adr!(status: DocStatus::Active,);",
            ),
            (
                "work/w-section.rs",
                "dacc_work::work!(\"w-other\", title: NonEmptyStr::new(\"x\"); );",
            ),
        ],
    );
    fs::remove_file(bad.join("workspace.tsv")).expect("снимок убран");
    let refused = dacc_scan::emit_registry(&bad, &[], &bad.join("out"));
    assert!(
        refused.is_err_and(|error| error.to_string().contains("w-other")),
        "идентификатор не совпал с именем файла"
    );
}
