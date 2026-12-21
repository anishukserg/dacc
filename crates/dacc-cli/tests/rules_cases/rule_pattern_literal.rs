//! Запись `rule!` с атомом шаблона от записи до суждения калитки (решение 70, работа
//! w-pattern-string-literal): запись, обычная строка с `\"` или сырая `r#"…"#`, порождает проекцию
//! `dacc.rules`, калитка и команда `rules` судят по ней файлы членов, а негодный атом останавливает
//! порождение и калитку с названием файла, строки и причины.

use crate::rule_pattern_support::{self, committed, emit, pattern_repo};

/// Файл записи правила в `doc/rule/` и тема коммита сценариев файла.
const RULE: &str = "r-env";
const SUBJECT: &str = "[CHORE](cli): правило с атомом";

/// Правило `direct_env_guard`: литерал с началом `PILOT_A_` после скобки или запятой.
fn record(pattern: &str) -> String {
    format!(
        "dacc_work::rule!(\"r-env\",\n    origin: crate::adr::adr_2026_068,\n    \
         measure: dacc_rules::Measure::ForbiddenPattern {{\n        pattern: {pattern},\n        \
         scope: &[\"src/**\"],\n        production_only: true,\n    }},\n    known: &[],\n);\n"
    )
}

/// Запись из README: сырая строка, кавычки атома как есть.
const RAW: &str = "r#\"( \"PILOT_A_\"* | , \"PILOT_A_\"*\"#";

/// Тот же шаблон в обычной строке: кавычки атома экранированы.
const COOKED: &str = "\"( \\\"PILOT_A_\\\"* | , \\\"PILOT_A_\\\"*\"";

/// Два чтения (после скобки и после запятой) и четыре контрольные строки, что не ловятся: чужой
/// префикс, сырая строка вне позиции аргумента, значение без префикса, символ.
const BAD: &str = "pub fn f(a: u8) {\n    let _ = std::env::var(\"PILOT_A_A\");\n    take(1, \"PILOT_A_B\");\n    let _ = std::env::var(\"OTHER\");\n    let _ = r\"PILOT_A_C\";\n    let _ = std::env::var('A');\n    let _ = a;\n}\n";

const CLEAN: &str = "pub fn f(a: u8) {\n    let _ = std::env::var(\"OTHER\");\n    let _ = r\"PILOT_A_C\";\n    let _ = [\"PILOT_A_D\"];\n    let _ = a;\n}\n";

/// Проекция правила, которую дают обе записи.
const LITERAL_PROJECTION: &str =
    "r-env\tforbidden-pattern\tpattern=( \"PILOT_A_\"* | \\, \"PILOT_A_\"*,scope=src/**,production_only=true\n";

/// Обе записи дают одну проекцию: атом как есть, запятая шаблона — `\,`.
#[test]
fn both_spellings_of_the_record_give_the_same_projection() {
    let raw = pattern_repo("lit-raw", RULE, &record(RAW), CLEAN);
    let cooked = pattern_repo("lit-cooked", RULE, &record(COOKED), CLEAN);
    rule_pattern_support::same_projection(&[&raw, &cooked], LITERAL_PROJECTION);
}

/// Оба чтения названы в одном вердикте, с каноническим текстом шаблона; команда `rules` и калитка
/// судят одинаково. Запись обычной строкой — тот же вердикт.
#[test]
fn every_call_argument_literal_is_judged_by_the_rules_command_and_the_gate() {
    for (name, literal) in [("lit-judged-raw", RAW), ("lit-judged-cooked", COOKED)] {
        let repo = pattern_repo(name, RULE, &record(literal), BAD);
        committed(&repo, SUBJECT);
        let line =
            "src/bad.rs: r-env: pattern `(\"PILOT_A_\"* | ,\"PILOT_A_\"*` forbidden at lines 2, 3";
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
    let repo = pattern_repo("lit-clean", RULE, &record(RAW), CLEAN);
    committed(&repo, SUBJECT);
    rule_pattern_support::clean_file_passes(&repo);
}

/// Негодный атом в записи останавливает порождение проекции: файл записи, параметр, причина.
#[test]
fn a_record_with_a_bad_atom_stops_the_emit_naming_file_and_reason() {
    for (tag, pattern, reason) in [
        ("prefix", "\"x\\\"a\\\"\"", "identifier"),
        ("empty", "\"\\\"\\\"*\"", "empty"),
        ("escape", "\"\\\"a\\\\q\\\"\"", "escape"),
    ] {
        let repo = pattern_repo(&format!("lit-bad-{tag}"), RULE, &record(pattern), CLEAN);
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
    let repo = pattern_repo("lit-bad-tree", RULE, &record(RAW), CLEAN);
    for run in emit(&repo) {
        assert_eq!(run.code, 0, "{}", run.output());
    }
    let projection = std::fs::read_to_string(repo.path("dacc.rules")).expect("dacc.rules");
    let bad = projection.replace("( \"PILOT_A_\"* | \\, \"PILOT_A_\"*", "x\"PILOT_A_\"*");
    assert_ne!(bad, projection);
    repo.write("dacc.rules", &bad);
    repo.write("doc/rule/r-env.rs", &record("\"x\\\"PILOT_A_\\\"*\""));
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): негодный атом в дереве"]);
    let gate = repo.tool(&["gate"]);
    assert_eq!(gate.code, 1, "{}", gate.output());
    let out = gate.output();
    assert!(out.contains("r-env.rs"), "{out}");
    assert!(out.contains("parameter `pattern`"), "{out}");
    assert!(out.contains("identifier"), "{out}");
}
