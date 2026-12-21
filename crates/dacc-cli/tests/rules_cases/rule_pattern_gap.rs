//! Запись `rule!` с разрывом шаблона от записи до суждения калитки (решение 70, работа
//! w-pattern-gap): запись порождает проекцию `dacc.rules`, калитка и команда `rules` судят по ней
//! файлы членов — проглатывание результата через цепочку, — а негодный разрыв останавливает
//! порождение с названием файла, параметра и причины.

use crate::rule_pattern_support::{self, committed, pattern_repo};

/// Файл записи правила в `doc/rule/` и тема коммита сценариев файла.
const RULE: &str = "r-swallow";
const SUBJECT: &str = "[CHORE](cli): правило с разрывом";

/// Правило: вызов `load()` и `.ok()` в том же операторе, цепочка не длиннее двенадцати токенов.
fn record(pattern: &str) -> String {
    format!(
        "dacc_work::rule!(\"r-swallow\",\n    origin: crate::adr::adr_2026_068,\n    \
         measure: dacc_rules::Measure::ForbiddenPattern {{\n        pattern: {pattern},\n        \
         scope: &[\"src/**\"],\n        production_only: true,\n    }},\n    known: &[],\n);\n"
    )
}

const PLAIN: &str = "\"load ( ) ..12 . ok ( )\"";
const RAW: &str = "r#\"load ( ) ..12 . ok ( )\"#";

/// Строки 2 и 3 — проглатывание (цепочка в 0 и 8 токенов); контроль: `.ok()` в другом операторе
/// (строки 4–5), в замыкании (6) и далеко, за границей разрыва в двенадцать токенов (7).
const BAD: &str = "pub fn f() {\n    let a = load().ok();\n    let b = load().map_err(|e| e).ok();\n    let c = load();\n    let d = c.ok();\n    let e = load().map(|r| r.ok());\n    let g = load().map_err(|e| a.b(c).d(e)).ok();\n}\n";

const CLEAN: &str = "pub fn f() {\n    let c = load();\n    let d = c.ok();\n    let e = load().map(|r| r.ok());\n}\n";

/// Проекция правила, которую дают обе записи.
const GAP_PROJECTION: &str =
    "r-swallow\tforbidden-pattern\tpattern=load ( ) ..12 . ok ( ),scope=src/**,production_only=true\n";

/// Обе записи дают одну проекцию: шаблон как есть, точки и число не экранируются.
#[test]
fn both_spellings_of_the_record_give_the_same_projection() {
    let plain = pattern_repo("gap-plain", RULE, &record(PLAIN), CLEAN);
    let raw = pattern_repo("gap-raw", RULE, &record(RAW), CLEAN);
    rule_pattern_support::same_projection(&[&plain, &raw], GAP_PROJECTION);
}

/// Оба проглатывания названы в одном вердикте с каноническим текстом шаблона; команда `rules` и
/// калитка судят одинаково; контрольные строки не названы.
#[test]
fn every_swallow_through_a_chain_is_judged_by_the_rules_command_and_the_gate() {
    for (name, literal) in [("gap-judged-plain", PLAIN), ("gap-judged-raw", RAW)] {
        let repo = pattern_repo(name, RULE, &record(literal), BAD);
        committed(&repo, SUBJECT);
        let line = "src/bad.rs: r-swallow: pattern `load() ..12 .ok()` forbidden at lines 2, 3 — ";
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

/// Контроль: файл без проглатываний проходит.
#[test]
fn the_same_rule_passes_a_clean_file() {
    let repo = pattern_repo("gap-clean", RULE, &record(RAW), CLEAN);
    committed(&repo, SUBJECT);
    rule_pattern_support::clean_file_passes(&repo);
}

/// Негодный разрыв в записи останавливает порождение проекции: файл записи, параметр, причина.
#[test]
fn a_record_with_a_bad_gap_stops_the_emit_naming_file_and_reason() {
    for (tag, pattern, reason) in [
        ("zero", "\"load ( ) ..0 . ok ( )\"", "out of range"),
        ("big", "\"load ( ) ..65 . ok ( )\"", "out of range"),
        ("end", "\"load ( ) ..3\"", "end of an alternative"),
    ] {
        let repo = pattern_repo(&format!("gap-bad-{tag}"), RULE, &record(pattern), CLEAN);
        assert_eq!(repo.tool(&["emit", "workspace"]).code, 0);
        let run = repo.tool(&["emit", "rules"]);
        assert_ne!(run.code, 0, "{tag}: {}", run.output());
        let out = run.output();
        assert!(out.contains("r-swallow.rs"), "{tag}: {out}");
        assert!(out.contains("parameter `pattern`"), "{tag}: {out}");
        assert!(out.contains(reason), "{tag}: {out}");
    }
}
