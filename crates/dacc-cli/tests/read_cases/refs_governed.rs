//! Обратные ссылки из кода на решение (работа w-governed-by): `refs` решения
//! называет места кода, объявившие `#[governed_by("adr-…")]`, — файл от корня
//! и строку атрибута, в тексте и в JSON.

use crate::common;

use common::TempRepo;

#[test]
fn refs_of_a_decision_name_the_code_that_declares_it() {
    let repo = TempRepo::new("refs-governed");
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    repo.write(
        "crates/alpha/Cargo.toml",
        "[package]\nname = \"alpha\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write(
        "crates/alpha/src/lib.rs",
        "//! Member.\n\n#[dacc_derive::governed_by(\"adr-2026-001\")]\npub fn ruled() {}\n",
    );
    repo.write(
        "doc/adr/adr-2026-001.rs",
        "dacc_knowledge::adr!(\n    title: \"Решение\",\n    status: DocStatus::Active,\n);\n",
    );
    let emit = repo.tool(&["emit", "workspace"]);
    assert_eq!(emit.code, 0, "{}", emit.output());

    let text = repo.tool(&["refs", "adr-2026-001"]);
    assert_eq!(text.code, 0, "{}", text.output());
    assert!(
        text.stdout.contains("<- code crates/alpha/src/lib.rs:3"),
        "{}",
        text.output()
    );

    let json = repo.tool(&["refs", "adr-2026-001", "--format", "json"]);
    assert_eq!(json.code, 0, "{}", json.output());
    assert!(
        json.stdout.contains("\"file\":\"crates/alpha/src/lib.rs\"")
            || json
                .stdout
                .contains("\"file\": \"crates/alpha/src/lib.rs\""),
        "{}",
        json.output()
    );
}
