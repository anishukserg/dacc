//! `work new` пишет запись в форме реестра (решение 75, работа w-project-init): реестр на одном
//! фасаде `dacc` получает `dacc::work!` и `use dacc::{…}`, иначе первая же новая работа проекта,
//! заведённого `cargo dacc init`, не собралась бы. Форму определяет манифест реестра, прочитанный
//! построчно: есть зависимость `dacc-work` — прямая; иначе есть `dacc` — фасад; иначе прямая, как
//! было. Прямая форма остаётся побайтно прежней.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;
use crate::work_support;

use common::{Run, TempRepo};
use work_support::planned_repo;

/// Запись, которую `work new` писал до решения 75, побайтно.
const DIRECT: &str = "use crate::taxonomy::Subsystem;\n\
    use dacc_core::{taxon, BlastRadius, NonEmptyStr};\n\
    use dacc_work::WorkOrigin;\n\n\
    dacc_work::work!(\"w-new\",\n\
    \x20   title: NonEmptyStr::new(\"Работа\"),\n\
    \x20   slice: crate::slice::s_001,\n\
    \x20   origin: WorkOrigin::Specification(crate::rfc::rfc_001),\n\
    \x20   taxon: taxon!(Subsystem, Cli),\n\
    \x20   radius: BlastRadius::Local,\n\
    \x20   outcome: NonEmptyStr::new(\"Исход\"),\n\
    );\n";

/// Та же запись в форме фасада.
const FACADE: &str = "use crate::taxonomy::Subsystem;\n\
    use dacc::{taxon, BlastRadius, NonEmptyStr, WorkOrigin};\n\n\
    dacc::work!(\"w-new\",\n\
    \x20   title: NonEmptyStr::new(\"Работа\"),\n\
    \x20   slice: crate::slice::s_001,\n\
    \x20   origin: WorkOrigin::Specification(crate::rfc::rfc_001),\n\
    \x20   taxon: taxon!(Subsystem, Cli),\n\
    \x20   radius: BlastRadius::Local,\n\
    \x20   outcome: NonEmptyStr::new(\"Исход\"),\n\
    );\n";

fn work_new(repo: &TempRepo, extra: &[&str]) -> Run {
    let mut args = vec![
        "work",
        "new",
        "w-new",
        "--slice",
        "s-001",
        "--title",
        "Работа",
        "--outcome",
        "Исход",
        "--taxon",
        "cli",
        "--radius",
        "local",
    ];
    args.extend_from_slice(extra);
    repo.tool(&args)
}

fn specification() -> [&'static str; 4] {
    ["--origin", "specification", "--rfc", "rfc-001"]
}

/// Запись `w-new` после `work new` в репозитории с манифестом реестра `manifest` (`None` —
/// манифеста нет).
fn record_with(name: &str, manifest: Option<&str>, extra: &[&str]) -> String {
    let repo = planned_repo(name);
    if let Some(text) = manifest {
        repo.write("doc/Cargo.toml", text);
    }
    let run = work_new(&repo, extra);
    assert_eq!(run.code, 0, "{}", run.output());
    std::fs::read_to_string(repo.path("doc/work/w-new.rs")).expect("запись работы")
}

fn manifest(dependencies: &str, build: &str) -> String {
    format!(
        "[package]\nname = \"dacc-registry\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
         [dependencies]\n{dependencies}\n[build-dependencies]\n{build}"
    )
}

/// Реестр на одном фасаде: зависимость `dacc` — запись в форме фасада, и это единственное, чем
/// она отличается от прямой.
#[test]
fn a_facade_registry_gets_a_record_in_the_facade_form() {
    let facade = manifest("dacc = \"1.0.0\"\nchrono = \"0.4\"\n", "dacc = \"1.0.0\"\n");
    let record = record_with("work-new-facade", Some(&facade), &specification());
    assert_eq!(record, FACADE);
}

/// Реестр с крейтами слоёв — прямая форма, побайтно как до решения 75.
#[test]
fn a_direct_registry_gets_the_record_it_always_got() {
    let direct = manifest(
        "dacc-core = { workspace = true }\ndacc-work = { workspace = true }\n",
        "dacc-scan = { workspace = true }\n",
    );
    let record = record_with("work-new-direct", Some(&direct), &specification());
    assert_eq!(record, DIRECT);
}

/// Нет манифеста реестра или в нём нет ни одной из двух зависимостей — прямая форма, как раньше.
#[test]
fn without_a_manifest_or_a_dacc_dependency_the_form_is_direct() {
    assert_eq!(
        record_with("work-new-no-manifest", None, &specification()),
        DIRECT
    );
    let none = manifest("chrono = \"0.4\"\n", "");
    assert_eq!(
        record_with("work-new-none", Some(&none), &specification()),
        DIRECT
    );
}

/// Есть `dacc-work` — прямая, даже если рядом зависимость `dacc`: так сказано в норме.
#[test]
fn a_registry_with_both_dependencies_is_direct() {
    let both = manifest("dacc = \"1\"\ndacc-work = \"1\"\ndacc-core = \"1\"\n", "");
    assert_eq!(
        record_with("work-new-both", Some(&both), &specification()),
        DIRECT
    );
}

/// Форма читается построчно, и читается зависимость, а не упоминание: комментарий, строка в
/// `[build-dependencies]`, ключ с общим началом (`dacc-scan`, `dacc-core`) формы не определяют;
/// таблица `[dependencies.dacc]` и ключ `dacc.workspace = true` — определяют.
#[test]
fn the_manifest_is_read_by_lines() {
    let cases: [(&str, &str, &str); 6] = [
        (
            "comment",
            "[dependencies]\n# dacc = \"1\"\nchrono = \"0.4\"\n",
            DIRECT,
        ),
        (
            "build-only",
            "[dependencies]\nchrono = \"0.4\"\n[build-dependencies]\ndacc = \"1\"\n",
            DIRECT,
        ),
        (
            "prefix",
            "[dependencies]\ndacc-core = \"1\"\ndacc-scan = \"1\"\n",
            DIRECT,
        ),
        (
            "table",
            "[dependencies.dacc]\nversion = \"1\"\n[dependencies.chrono]\nversion = \"0.4\"\n",
            FACADE,
        ),
        (
            "dotted",
            "[dependencies]\ndacc.workspace = true\nchrono.workspace = true\n",
            FACADE,
        ),
        (
            "spaces",
            "[dependencies]\n  dacc   =   { version = \"1\" }\n",
            FACADE,
        ),
    ];
    for (name, text, expected) in cases {
        let record = record_with(
            &format!("work-new-lines-{name}"),
            Some(&format!("[package]\nname = \"r\"\n{text}")),
            &specification(),
        );
        assert_eq!(record, expected, "{name}");
    }
}

/// Работа-расследование несёт больше имён: форма фасада называет их все через `dacc`.
#[test]
fn an_inquiry_in_the_facade_form_imports_everything_from_dacc() {
    let facade = manifest("dacc = \"1\"\n", "dacc = \"1\"\n");
    let record = record_with(
        "work-new-facade-inquiry",
        Some(&facade),
        &[
            "--origin",
            "inquiry",
            "--question",
            "Что?",
            "--produces",
            "Adr",
            "--timebox",
            "5",
        ],
    );
    assert!(
        record.contains("use dacc::{taxon, BlastRadius, InquiryOutcome, NonEmptyStr, WorkOrigin};\nuse std::num::NonZeroU16;\n"),
        "{record}"
    );
    assert!(record.contains("dacc::work!(\"w-new\","), "{record}");
    assert!(!record.contains("dacc_work"), "{record}");
    assert!(!record.contains("dacc_core"), "{record}");
}
