//! Запись `rule!` с вариантами шаблона от записи до суждения калитки (решение 70, работа
//! w-pattern-alternation): запись с `|` и `\|` порождает проекцию `dacc.rules`, калитка и команда
//! `rules` судят по ней файлы членов, а шаблон, негодный по решению 70, останавливает порождение и
//! калитку с названием файла, строки и причины.

mod common;

use common::{Run, TempRepo};

/// Корень члена с вызовом макроса; макрос объявлен тут же, чтобы член собирался.
const WITH_CALL: &str = "//! Member.\nmacro_rules! check_crate { () => {}; }\ncheck_crate!();\n";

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

/// Два члена с вызовом макроса и файлом `src/bad.rs` у `alpha`; запись правила и её проекция.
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
    repo.write("doc/rule/r-panics.rs", record_text);
    repo.write("dacc.toml", "gate_command = \"true\"\n");
    repo
}

/// Снимок и проекции в свежем виде; код выхода каждого порождения.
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
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): правило с вариантами"]);
}

/// Файл с тремя нарушениями на строках 2, 3 и 4 и тремя контрольными строками, что не ловятся.
const BAD: &str = "pub fn f(v: Option<u8>, r: Result<u8, ()>, a: bool, b: bool) -> bool {\n    let _ = v.unwrap();\n    let _ = r.expect(\"m\");\n    let c = a || b;\n    let _ = v.unwrap_or(1);\n    let d = a | b;\n    c && d\n}\n";

const CLEAN: &str = "pub fn f(v: Option<u8>, a: bool, b: bool) -> bool {\n    let _ = v.unwrap_or(1);\n    let d = a | b;\n    d\n}\n";

/// Проекция несёт `|` как есть и `\|` с удвоенной чертой, обе формы записи дают одну проекцию.
#[test]
fn both_spellings_of_the_record_give_the_same_projection() {
    let raw = repo("alt-raw", &record(RAW), CLEAN);
    let cooked = repo("alt-cooked", &record(COOKED), CLEAN);
    for repo in [&raw, &cooked] {
        for run in emit(repo) {
            assert_eq!(run.code, 0, "{}", run.output());
        }
    }
    let want = "r-panics\tforbidden-pattern\tpattern=.unwrap( | .expect( | a \\\\|\\\\| b,scope=src/**,production_only=true\n";
    for repo in [&raw, &cooked] {
        let projection = std::fs::read_to_string(repo.path("dacc.rules")).expect("dacc.rules");
        assert!(projection.ends_with(want), "{projection}");
    }
}

/// Нарушения всех трёх вариантов названы в одном вердикте, с каноническим текстом шаблона; та же
/// команда и калитка судят одинаково.
#[test]
fn every_alternative_is_judged_by_the_rules_command_and_the_gate() {
    let repo = repo("alt-judged", &record(RAW), BAD);
    committed(&repo);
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
    let repo = repo("alt-clean", &record(RAW), CLEAN);
    committed(&repo);
    let rules = repo.tool(&["rules"]);
    assert_eq!(rules.code, 0, "{}", rules.output());
    assert!(
        rules.verdict().starts_with("RULES OK"),
        "{}",
        rules.output()
    );
}

/// Пустой вариант в записи останавливает порождение проекции: файл записи, параметр, причина и
/// подсказка про `\|`.
#[test]
fn a_record_with_an_empty_alternative_stops_the_emit_naming_file_and_reason() {
    let repo = repo("alt-empty", &record("\"a || b\""), CLEAN);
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
    let repo = repo("alt-bad-tree", &record(RAW), CLEAN);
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
