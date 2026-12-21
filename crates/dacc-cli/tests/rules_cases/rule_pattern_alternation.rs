//! Запись `rule!` с вариантами шаблона от записи до суждения калитки (решение 70, работа
//! w-pattern-alternation): запись с `|` и `\|` порождает проекцию `dacc.rules`, калитка и команда
//! `rules` судят по ней файлы членов, а шаблон, негодный по решению 70, останавливает порождение и
//! калитку с названием файла, строки и причины.

use crate::rule_pattern_support::{self, committed, emit, pattern_repo};

/// Файл записи правила в `doc/rule/` и тема коммита сценариев файла.
const RULE: &str = "r-panics";
const SUBJECT: &str = "[CHORE](cli): правило с вариантами";

/// Запрещены три вида вызова: `unwrap(`, `expect(` без парной скобки и `a || b` со знаком кода.
fn record(pattern: &str) -> String {
    format!(
        "dacc_work::rule!(\"r-panics\",\n    origin: crate::adr::adr_2026_068,\n    \
         measure: dacc_rules::Measure::ForbiddenPattern {{\n        pattern: {pattern},\n        \
         scope: &[\"src/**\"],\n        production_only: true,\n    }},\n    known: &[],\n);\n"
    )
}

/// Запись из задания: сырая строка, `\|` — знак кода.
const RAW: &str = "r\".unwrap( | .expect( | a \\|\\| b\"";

/// Тот же шаблон в обычной строке: обратная черта удваивается.
const COOKED: &str = "\".unwrap( | .expect( | a \\\\|\\\\| b\"";

/// Файл с тремя нарушениями на строках 2, 3 и 4 и тремя контрольными строками, что не ловятся.
const BAD: &str = "pub fn f(v: Option<u8>, r: Result<u8, ()>, a: bool, b: bool) -> bool {\n    let _ = v.unwrap();\n    let _ = r.expect(\"m\");\n    let c = a || b;\n    let _ = v.unwrap_or(1);\n    let d = a | b;\n    c && d\n}\n";

const CLEAN: &str = "pub fn f(v: Option<u8>, a: bool, b: bool) -> bool {\n    let _ = v.unwrap_or(1);\n    let d = a | b;\n    d\n}\n";

/// Проекция правила, которую дают обе записи.
const ALTERNATION_PROJECTION: &str =
    "r-panics\tforbidden-pattern\tpattern=.unwrap( | .expect( | a \\\\|\\\\| b,scope=src/**,production_only=true\n";

/// Проекция несёт `|` как есть и `\|` с удвоенной чертой, обе формы записи дают одну проекцию.
#[test]
fn both_spellings_of_the_record_give_the_same_projection() {
    let raw = pattern_repo("alt-raw", RULE, &record(RAW), CLEAN);
    let cooked = pattern_repo("alt-cooked", RULE, &record(COOKED), CLEAN);
    rule_pattern_support::same_projection(&[&raw, &cooked], ALTERNATION_PROJECTION);
}

/// Нарушения всех трёх вариантов названы в одном вердикте, с каноническим текстом шаблона; та же
/// команда и калитка судят одинаково.
#[test]
fn every_alternative_is_judged_by_the_rules_command_and_the_gate() {
    let repo = pattern_repo("alt-judged", RULE, &record(RAW), BAD);
    committed(&repo, SUBJECT);
    let line =
        "src/bad.rs: r-panics: pattern `.unwrap( | .expect( | a\\|\\|b` forbidden at lines 2, 3, 4";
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

/// Контроль: файл без нарушений проходит; `unwrap_or(` и `a | b` вариантами не ловятся.
#[test]
fn the_same_rule_passes_a_clean_file() {
    let repo = pattern_repo("alt-clean", RULE, &record(RAW), CLEAN);
    committed(&repo, SUBJECT);
    rule_pattern_support::clean_file_passes(&repo);
}

/// Пустой вариант в записи останавливает порождение проекции: файл записи, параметр, причина и
/// подсказка про `\|`.
#[test]
fn a_record_with_an_empty_alternative_stops_the_emit_naming_file_and_reason() {
    let repo = pattern_repo("alt-empty", RULE, &record("\"a || b\""), CLEAN);
    assert_eq!(repo.tool(&["emit", "workspace"]).code, 0);
    let run = repo.tool(&["emit", "rules"]);
    assert_ne!(run.code, 0, "{}", run.output());
    let out = run.output();
    assert!(out.contains("r-panics.rs"), "{out}");
    assert!(out.contains("parameter `pattern`"), "{out}");
    assert!(
        out.contains("empty alternative") && out.contains("\\|"),
        "{out}"
    );
}

/// Запись и проекция согласованы по тексту, но шаблон `a || b` негоден: калитка отказывает, и отказ
/// называет файл записи, параметр и причину с подсказкой `\|`.
#[test]
fn a_tree_whose_record_and_projection_agree_on_an_empty_alternative_is_refused_by_the_gate() {
    let repo = pattern_repo("alt-bad-tree", RULE, &record(RAW), CLEAN);
    for run in emit(&repo) {
        assert_eq!(run.code, 0, "{}", run.output());
    }
    // Проекция с негодным шаблоном `a || b` как текстом, согласованная с записью.
    let projection = std::fs::read_to_string(repo.path("dacc.rules")).expect("dacc.rules");
    let bad = projection.replace(".unwrap( | .expect( | a \\\\|\\\\| b", "a || b");
    assert_ne!(bad, projection);
    repo.write("dacc.rules", &bad);
    repo.write("doc/rule/r-panics.rs", &record("\"a || b\""));
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): негодный шаблон в дереве",
    ]);
    let gate = repo.tool(&["gate"]);
    assert_eq!(gate.code, 1, "{}", gate.output());
    let out = gate.output();
    assert!(out.contains("r-panics.rs"), "{out}");
    assert!(out.contains("parameter `pattern`"), "{out}");
    assert!(
        out.contains("empty alternative") && out.contains("\\|"),
        "{out}"
    );
}
