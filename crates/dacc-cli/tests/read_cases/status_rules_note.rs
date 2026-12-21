//! Пояснение раздела правил в ответе status (работа w-status-rules-note, RFC-2026-003): «ok» —
//! только без нарушений; с нарушениями строка `rules` и поле `note` JSON называют их число и
//! число членов, где они найдены. Вердикт и код выхода status прежние: он справочный.

use crate::common;

use common::{Run, TempRepo};

/// Корень члена с вызовом макроса; макрос объявлен тут же, чтобы член собирался.
const WITH_CALL: &str = "macro_rules! check_crate { () => {}; }\ncheck_crate!();\n";

/// Правило размера файла: не больше 5 production-строк.
const RULE: &str = "dacc_work::rule!(\"r-file-size\",\n    origin: crate::adr::adr_2026_040,\n    measure: dacc_rules::Measure::FileLines { limit: 5, test_limit: 10 },\n    known: &[],\n);\n";

/// Пояснение при двух нарушениях в одном члене из двух.
const NOTE: &str = "2 violations in 1 member (2 members checked)";

/// Два члена с вызовом макроса и правило размера файла: чистое дерево в коммите.
fn repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/journal/README.md", "журнал\n");
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    for member in ["alpha", "beta"] {
        repo.write(
            &format!("crates/{member}/Cargo.toml"),
            &format!("[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        repo.write(
            &format!("crates/{member}/src/lib.rs"),
            &format!("//! Member.\n{WITH_CALL}"),
        );
    }
    repo.write("doc/rule/r-file-size.rs", RULE);
    for target in ["workspace", "rules"] {
        let emit = repo.tool(&["emit", target]);
        assert_eq!(emit.code, 0, "{}", emit.output());
    }
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): два члена и правило"]);
    repo
}

/// Два файла `alpha` длиннее предела правила.
fn break_alpha(repo: &TempRepo) {
    let big = "//! Big.\nfn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\nfn e() {}\nfn f() {}\n";
    repo.write("crates/alpha/src/big.rs", big);
    repo.write("crates/alpha/src/huge.rs", big);
}

fn status(repo: &TempRepo, args: &[&str]) -> Run {
    let run = repo.tool(args);
    assert_eq!(run.code, 0, "{}", run.output());
    run
}

/// Контроль: без нарушений — «ok (N members checked)» и в строке `rules`, и в `note` JSON.
#[test]
fn a_clean_tree_says_ok_with_the_members_checked() {
    let repo = repo("status-note-clean");
    let text = status(&repo, &["status"]);
    assert!(
        text.stdout.contains("rules: ok (2 members checked)\n"),
        "{}",
        text.output()
    );
    let json = status(&repo, &["status", "--format", "json"]);
    assert!(
        json.stdout.contains("\"note\": \"ok (2 members checked)\""),
        "{}",
        json.output()
    );
}

/// Строка `rules` с нарушениями называет их число и число членов, а не «ok»; вердикт прежний.
#[test]
fn the_rules_line_names_violations_instead_of_ok() {
    let repo = repo("status-note-text");
    break_alpha(&repo);
    let run = status(&repo, &["status"]);
    assert!(
        run.stdout.contains(&format!("rules: {NOTE}\n")),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("rules: ok"), "{}", run.output());
    assert!(
        run.stdout.contains("alpha: 2 violations"),
        "{}",
        run.output()
    );
    assert_eq!(run.verdict(), "STATUS OK (1 items)", "{}", run.output());
}

/// Поле `note` JSON с нарушениями — то же пояснение; остальные ключи прежние.
#[test]
fn the_json_note_names_violations_instead_of_ok() {
    let repo = repo("status-note-json");
    break_alpha(&repo);
    let json = status(&repo, &["status", "--format", "json"]);
    assert!(
        json.stdout.contains(&format!("\"note\": \"{NOTE}\"")),
        "{}",
        json.output()
    );
    assert!(!json.stdout.contains("\"note\": \"ok"), "{}", json.output());
    for key in [
        "\"violations\": 2",
        "\"members_checked\": 2",
        "\"checked\": true",
    ] {
        assert!(json.stdout.contains(key), "{key}: {}", json.output());
    }
}

/// Нарушения рабочего пространства не выдают его за члена, а нарушения члена и
/// рабочего пространства вместе названы обоими местами.
#[test]
fn the_workspace_is_not_counted_as_a_member() {
    let repo = repo("status-note-workspace");
    // Область правила с опечаткой не выбирает файлов ни в одном члене: нарушение у рабочего пространства.
    repo.write(
        "doc/rule/r-env.rs",
        "dacc_work::rule!(\"r-env\",\n    origin: crate::adr::adr_2026_068,\n    measure: dacc_rules::Measure::ForbiddenPattern {\n        pattern: \"std::env::var\",\n        scope: &[\"src/qeury/**\"],\n        production_only: true,\n    },\n    known: &[],\n);\n",
    );
    assert_eq!(repo.tool(&["emit", "rules"]).code, 0);
    let alone = status(&repo, &["status"]);
    assert!(
        alone
            .stdout
            .contains("rules: 1 violation in the workspace (2 members checked)\n"),
        "{}",
        alone.output()
    );
    break_alpha(&repo);
    let both = status(&repo, &["status"]);
    assert!(
        both.stdout
            .contains("rules: 3 violations in 1 member and the workspace (2 members checked)\n"),
        "{}",
        both.output()
    );
}
