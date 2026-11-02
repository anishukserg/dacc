//! Запись `rule!` с атомом шаблона от записи до суждения калитки (решение 70, работа
//! w-pattern-string-literal): запись, обычная строка с `\"` или сырая `r#"…"#`, порождает проекцию
//! `dacc.rules`, калитка и команда `rules` судят по ней файлы членов, а негодный атом останавливает
//! порождение и калитку с названием файла, строки и причины.

mod common;

use common::{Run, TempRepo};

/// Корень члена с вызовом макроса; макрос объявлен тут же, чтобы член собирался.
const WITH_CALL: &str = "//! Member.\nmacro_rules! check_crate { () => {}; }\ncheck_crate!();\n";

/// Правило `direct_env_guard`: литерал с началом `ANGARABASE_` после скобки или запятой.
fn record(pattern: &str) -> String {
    format!(
        "dacc_work::rule!(\"r-env\",\n    origin: crate::adr::adr_2026_068,\n    \
         measure: dacc_rules::Measure::ForbiddenPattern {{\n        pattern: {pattern},\n        \
         scope: &[\"src/**\"],\n        production_only: true,\n    }},\n    known: &[],\n);\n"
    )
}

/// Запись из README: сырая строка, кавычки атома как есть.
const RAW: &str = "r#\"( \"ANGARABASE_\"* | , \"ANGARABASE_\"*\"#";

/// Тот же шаблон в обычной строке: кавычки атома экранированы.
const COOKED: &str = "\"( \\\"ANGARABASE_\\\"* | , \\\"ANGARABASE_\\\"*\"";

fn repo(name: &str, record_text: &str, bad: &str) -> TempRepo {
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
        repo.write(&format!("crates/{member}/src/lib.rs"), WITH_CALL);
    }
    repo.write("crates/alpha/src/bad.rs", bad);
    repo.write("doc/rule/r-env.rs", record_text);
    repo.write("dacc.toml", "gate_command = \"true\"\n");
    repo
}

fn emit(repo: &TempRepo) -> Vec<Run> {
    ["workspace", "rules"]
        .iter()
        .map(|target| repo.tool(&["emit", target]))
        .collect()
}

fn committed(repo: &TempRepo) {
    for run in emit(repo) {
        assert_eq!(run.code, 0, "{}", run.output());
    }
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): правило с атомом"]);
}

/// Два чтения (после скобки и после запятой) и четыре контрольные строки, что не ловятся: чужой
/// префикс, сырая строка вне позиции аргумента, значение без префикса, символ.
const BAD: &str = "pub fn f(a: u8) {\n    let _ = std::env::var(\"ANGARABASE_A\");\n    take(1, \"ANGARABASE_B\");\n    let _ = std::env::var(\"OTHER\");\n    let _ = r\"ANGARABASE_C\";\n    let _ = std::env::var('A');\n    let _ = a;\n}\n";

const CLEAN: &str = "pub fn f(a: u8) {\n    let _ = std::env::var(\"OTHER\");\n    let _ = r\"ANGARABASE_C\";\n    let _ = [\"ANGARABASE_D\"];\n    let _ = a;\n}\n";

/// Обе записи дают одну проекцию: атом как есть, запятая шаблона — `\,`.
#[test]
fn both_spellings_of_the_record_give_the_same_projection() {
    let raw = repo("lit-raw", &record(RAW), CLEAN);
    let cooked = repo("lit-cooked", &record(COOKED), CLEAN);
    for repo in [&raw, &cooked] {
        for run in emit(repo) {
            assert_eq!(run.code, 0, "{}", run.output());
        }
    }
    let want = "r-env\tforbidden-pattern\tpattern=( \"ANGARABASE_\"* | \\, \"ANGARABASE_\"*,scope=src/**,production_only=true\n";
    for repo in [&raw, &cooked] {
        let projection = std::fs::read_to_string(repo.path("dacc.rules")).expect("dacc.rules");
        assert!(projection.ends_with(want), "{projection}");
    }
}

/// Оба чтения названы в одном вердикте, с каноническим текстом шаблона; команда `rules` и калитка
/// судят одинаково. Запись обычной строкой — тот же вердикт.
#[test]
fn every_call_argument_literal_is_judged_by_the_rules_command_and_the_gate() {
    for (name, literal) in [("lit-judged-raw", RAW), ("lit-judged-cooked", COOKED)] {
        let repo = repo(name, &record(literal), BAD);
        committed(&repo);
        let line = "src/bad.rs: r-env: pattern `(\"ANGARABASE_\"* | ,\"ANGARABASE_\"*` forbidden at lines 2, 3";
        let rules = repo.tool(&["rules"]);
        assert_eq!(rules.code, 1, "{}", rules.output());
        assert!(rules.stdout.contains(line), "{}", rules.output());
        assert!(
            rules.stdout.contains("alpha: 1 violation"),
            "{}",
            rules.output()
        );
        let gate = repo.tool(&["gate"]);
        assert_eq!(gate.code, 1, "{}", gate.output());
        assert!(gate.stdout.contains(line), "{}", gate.output());
        assert!(
            gate.verdict().starts_with("GATE FAIL: rules: "),
            "{}",
            gate.output()
        );
    }
}

/// Контроль: файл без чтений проходит.
#[test]
fn the_same_rule_passes_a_clean_file() {
    let repo = repo("lit-clean", &record(RAW), CLEAN);
    committed(&repo);
    let rules = repo.tool(&["rules"]);
    assert_eq!(rules.code, 0, "{}", rules.output());
    assert!(
        rules.verdict().starts_with("RULES OK"),
        "{}",
        rules.output()
    );
}

/// Негодный атом в записи останавливает порождение проекции: файл записи, параметр, причина.
#[test]
fn a_record_with_a_bad_atom_stops_the_emit_naming_file_and_reason() {
    for (tag, pattern, reason) in [
        ("prefix", "\"x\\\"a\\\"\"", "identifier"),
        ("empty", "\"\\\"\\\"*\"", "empty"),
        ("escape", "\"\\\"a\\\\q\\\"\"", "escape"),
    ] {
        let repo = repo(&format!("lit-bad-{tag}"), &record(pattern), CLEAN);
        assert_eq!(repo.tool(&["emit", "workspace"]).code, 0);
        let run = repo.tool(&["emit", "rules"]);
        assert_ne!(run.code, 0, "{tag}: {}", run.output());
        let out = run.output();
        assert!(out.contains("r-env.rs"), "{tag}: {out}");
        assert!(out.contains("parameter `pattern`"), "{tag}: {out}");
        assert!(out.contains(reason), "{tag}: {out}");
    }
}

/// Запись и проекция согласованы по тексту, но атом негоден: калитка отказывает и называет файл
/// записи, параметр и причину.
#[test]
fn a_tree_whose_record_and_projection_agree_on_a_bad_atom_is_refused_by_the_gate() {
    let repo = repo("lit-bad-tree", &record(RAW), CLEAN);
    for run in emit(&repo) {
        assert_eq!(run.code, 0, "{}", run.output());
    }
    let projection = std::fs::read_to_string(repo.path("dacc.rules")).expect("dacc.rules");
    let bad = projection.replace(
        "( \"ANGARABASE_\"* | \\, \"ANGARABASE_\"*",
        "x\"ANGARABASE_\"*",
    );
    assert_ne!(bad, projection);
    repo.write("dacc.rules", &bad);
    repo.write("doc/rule/r-env.rs", &record("\"x\\\"ANGARABASE_\\\"*\""));
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): негодный атом в дереве"]);
    let gate = repo.tool(&["gate"]);
    assert_eq!(gate.code, 1, "{}", gate.output());
    let out = gate.output();
    assert!(out.contains("r-env.rs"), "{out}");
    assert!(out.contains("parameter `pattern`"), "{out}");
    assert!(out.contains("identifier"), "{out}");
}
