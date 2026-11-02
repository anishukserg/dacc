//! Запись `rule!` с разрывом шаблона от записи до суждения калитки (решение 70, работа
//! w-pattern-gap): запись порождает проекцию `dacc.rules`, калитка и команда `rules` судят по ней
//! файлы членов — проглатывание результата через цепочку, — а негодный разрыв останавливает
//! порождение с названием файла, параметра и причины.

mod common;

use common::{Run, TempRepo};

/// Корень члена с вызовом макроса; макрос объявлен тут же, чтобы член собирался.
const WITH_CALL: &str = "//! Member.\nmacro_rules! check_crate { () => {}; }\ncheck_crate!();\n";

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
    repo.write("doc/rule/r-swallow.rs", record_text);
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
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): правило с разрывом"]);
}

/// Строки 2 и 3 — проглатывание (цепочка в 0 и 8 токенов); контроль: `.ok()` в другом операторе
/// (строки 4–5), в замыкании (6) и далеко, за границей разрыва в двенадцать токенов (7).
const BAD: &str = "pub fn f() {\n    let a = load().ok();\n    let b = load().map_err(|e| e).ok();\n    let c = load();\n    let d = c.ok();\n    let e = load().map(|r| r.ok());\n    let g = load().map_err(|e| a.b(c).d(e)).ok();\n}\n";

const CLEAN: &str = "pub fn f() {\n    let c = load();\n    let d = c.ok();\n    let e = load().map(|r| r.ok());\n}\n";

/// Обе записи дают одну проекцию: шаблон как есть, точки и число не экранируются.
#[test]
fn both_spellings_of_the_record_give_the_same_projection() {
    let plain = repo("gap-plain", &record(PLAIN), CLEAN);
    let raw = repo("gap-raw", &record(RAW), CLEAN);
    for repo in [&plain, &raw] {
        for run in emit(repo) {
            assert_eq!(run.code, 0, "{}", run.output());
        }
    }
    let want = "r-swallow\tforbidden-pattern\tpattern=load ( ) ..12 . ok ( ),scope=src/**,production_only=true\n";
    for repo in [&plain, &raw] {
        let projection = std::fs::read_to_string(repo.path("dacc.rules")).expect("dacc.rules");
        assert!(projection.ends_with(want), "{projection}");
    }
}

/// Оба проглатывания названы в одном вердикте с каноническим текстом шаблона; команда `rules` и
/// калитка судят одинаково; контрольные строки не названы.
#[test]
fn every_swallow_through_a_chain_is_judged_by_the_rules_command_and_the_gate() {
    for (name, literal) in [("gap-judged-plain", PLAIN), ("gap-judged-raw", RAW)] {
        let repo = repo(name, &record(literal), BAD);
        committed(&repo);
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
    let repo = repo("gap-clean", &record(RAW), CLEAN);
    committed(&repo);
    let rules = repo.tool(&["rules"]);
    assert_eq!(rules.code, 0, "{}", rules.output());
    assert!(
        rules.verdict().starts_with("RULES OK"),
        "{}",
        rules.output()
    );
}

/// Негодный разрыв в записи останавливает порождение проекции: файл записи, параметр, причина.
#[test]
fn a_record_with_a_bad_gap_stops_the_emit_naming_file_and_reason() {
    for (tag, pattern, reason) in [
        ("zero", "\"load ( ) ..0 . ok ( )\"", "out of range"),
        ("big", "\"load ( ) ..65 . ok ( )\"", "out of range"),
        ("end", "\"load ( ) ..3\"", "end of an alternative"),
    ] {
        let repo = repo(&format!("gap-bad-{tag}"), &record(pattern), CLEAN);
        assert_eq!(repo.tool(&["emit", "workspace"]).code, 0);
        let run = repo.tool(&["emit", "rules"]);
        assert_ne!(run.code, 0, "{tag}: {}", run.output());
        let out = run.output();
        assert!(out.contains("r-swallow.rs"), "{tag}: {out}");
        assert!(out.contains("parameter `pattern`"), "{tag}: {out}");
        assert!(out.contains(reason), "{tag}: {out}");
    }
}
