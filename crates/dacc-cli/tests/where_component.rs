//! where --file отвечает по компоненту (работа w-where-by-component, решение
//! 56): член, компонент, подсистема, владелец и запись правил берутся из
//! снимка рабочего пространства и записей component!, а не из документов,
//! цитирующих якоря. Файл без якоря получает тот же ответ.
#![expect(
    clippy::missing_assert_message,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]

mod common;

use common::TempRepo;

/// Запись компонента для члена `member`.
fn component(id: &str, member: &str, subsystem: &str, owner: &str, rules: &str) -> String {
    format!(
        "dacc_work::component!(\"{id}\",\n    member: crate::workspace::{member},\n    \
         subsystem: taxon!(Subsystem, {subsystem}),\n    owner: taxon!(Team, {owner}),\n    \
         rules: {rules},\n);\n"
    )
}

/// Два члена рабочего пространства; `with_snapshot` — записан ли снимок.
fn component_repo(name: &str, with_snapshot: bool) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    for member in ["alpha-core", "beta"] {
        repo.write(
            &format!("crates/{member}/Cargo.toml"),
            &format!("[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        repo.write(&format!("crates/{member}/src/lib.rs"), "//! Member.\n");
    }
    repo.write("crates/beta/src/plain.rs", "pub struct Plain;\n");
    repo.write("outside/loose.rs", "pub struct Loose;\n");
    if with_snapshot {
        assert_eq!(repo.tool(&["emit", "workspace"]).code, 0);
    }
    repo.write(
        "doc/component/c-alpha-core.rs",
        &component(
            "c-alpha-core",
            "alpha_core",
            "Scan",
            "Core",
            "RulesEntry::Exempt {\n        reason: NonEmptyStr::new(\"not wired yet\"),\n    }",
        ),
    );
    repo.write(
        "doc/component/c-beta.rs",
        &component("c-beta", "beta", "Access", "Cli", "RulesEntry::Macro"),
    );
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): компоненты"]);
    repo
}

/// Файл без якорей называет член, компонент, подсистему, владельца и вход
/// правил; ответ текстом сохраняет строку об отсутствии разметки.
#[test]
fn where_names_the_component_of_a_file_without_anchors() {
    let repo = component_repo("where-component-text", true);
    let run = repo.tool(&["where", "--file", "crates/beta/src/plain.rs"]);
    assert_eq!(run.code, 0, "{}", run.output());
    for expected in [
        "member: beta",
        "component: c-beta",
        "subsystems: Access",
        "owner: Cli",
        "rules: macro",
        "no doc_anchor markup",
    ] {
        assert!(
            run.stdout.contains(expected),
            "{expected}: {}",
            run.output()
        );
    }

    // Член с дефисом в имени пакета: идентификатор записи — с подчёркиванием;
    // изъятие из правил называет причину.
    let exempt = repo.tool(&["where", "--file", "crates/alpha-core/src/lib.rs"]);
    assert_eq!(exempt.code, 0, "{}", exempt.output());
    assert!(
        exempt.stdout.contains("component: c-alpha-core"),
        "{}",
        exempt.output()
    );
    assert!(
        exempt.stdout.contains("rules: exempt (not wired yet)"),
        "{}",
        exempt.output()
    );
}

/// Те же факты в JSON и XML.
#[test]
fn where_component_facts_reach_json_and_xml() {
    let repo = component_repo("where-component-machine", true);
    let json = repo.tool(&[
        "where",
        "--file",
        "crates/beta/src/plain.rs",
        "--format",
        "json",
    ]);
    assert_eq!(json.code, 0, "{}", json.output());
    for expected in [
        "\"member\": \"beta\"",
        "\"component\": \"c-beta\"",
        "\"subsystems\": [\"Access\"]",
        "\"owner\": \"Cli\"",
        "\"rules\": \"macro\"",
    ] {
        assert!(
            json.stdout.contains(expected),
            "{expected}: {}",
            json.output()
        );
    }
    let xml = repo.tool(&[
        "where",
        "--file",
        "crates/alpha-core/src/lib.rs",
        "--format",
        "xml",
    ]);
    assert_eq!(xml.code, 0, "{}", xml.output());
    for expected in [
        "<member name=\"alpha-core\"/>",
        "<component id=\"c-alpha-core\" owner=\"Core\" rules=\"exempt (not wired yet)\"/>",
        "<subsystem name=\"Scan\"/>",
    ] {
        assert!(
            xml.stdout.contains(expected),
            "{expected}: {}",
            xml.output()
        );
    }
}

/// Файл вне членов отвечает явно, а не пустой строкой.
#[test]
fn where_says_no_member_for_a_file_outside_the_workspace() {
    let repo = component_repo("where-component-outside", true);
    let run = repo.tool(&["where", "--file", "outside/loose.rs"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.stdout.contains("member: no member"), "{}", run.output());
    let json = repo.tool(&["where", "--file", "outside/loose.rs", "--format", "json"]);
    assert!(
        json.stdout.contains("\"member\": \"no member\""),
        "{}",
        json.output()
    );
}

/// Без снимка факты называют причину неизвестности.
#[test]
fn where_without_a_snapshot_says_unknown() {
    let repo = component_repo("where-component-nosnapshot", false);
    let run = repo.tool(&["where", "--file", "crates/beta/src/plain.rs"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout
            .contains("member: unknown (no workspace snapshot)"),
        "{}",
        run.output()
    );
}
