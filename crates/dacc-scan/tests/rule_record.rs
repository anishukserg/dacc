//! Запись `rule!` (работа w-rule-record): скан разбирает её синтаксическим
//! деревом, порождает модуль `rule` со ссылками `RuleRef` и списком
//! `ALL_RULES`, а `rules::scan_rules` отдаёт данные для проекций.

use std::fs;
use std::path::{Path, PathBuf};

use dacc_scan::rules::{scan_rules, ScannedKnown, ScannedRule};

const ACTIVE: &str = "dacc_knowledge::adr!(status: DocStatus::Active,);";
const WORK: &str = "dacc_work::work!(\"w-split-gate\", title: NonEmptyStr::new(\"x\"),);";

const FILE_SIZE: &str = r#"
dacc_work::rule!("r-file-size",
    origin: crate::adr::adr_direct_plan,
    measure: dacc_rules::Measure::FileLines { limit: 500, test_limit: 1000 },
    known: &[
        dacc_work::Known {
            path: "crates/dacc-cli/src/gate.rs",
            measure: 1148,
            discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_gate),
        },
        dacc_work::Known {
            path: "crates/dacc-cli/src/hooks.rs",
            measure: 1_000,
            discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_gate),
        },
    ],
);
"#;

const NO_MOD_RS: &str = r#"
dacc_work::rule!("r-no-mod-rs",
    origin: crate::adr::adr_direct_plan,
    measure: dacc_rules::Measure::NoModRs,
    known: &[],
);
"#;

/// Реестр с каталогами записей; `rule/` создаётся, только если есть записи.
fn fixture(tag: &str, rules: &[(&str, &str)]) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-scan-rule")
        .join(format!("{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for dir in [
        "adr",
        "rfc",
        "thrust",
        "slice",
        "work",
        "obligation",
        "limitation",
        "upgrade",
        "invariant",
        "review",
        "guarantee",
        "level",
        "admission",
        "journal",
        "out",
    ] {
        fs::create_dir_all(root.join(dir)).expect("каталог создан");
    }
    fs::write(root.join("adr/adr-direct-plan.rs"), ACTIVE).expect("решение записано");
    fs::write(root.join("work/w-split-gate.rs"), WORK).expect("работа записана");
    if !rules.is_empty() {
        fs::create_dir_all(root.join("rule")).expect("каталог правил создан");
    }
    for (name, text) in rules {
        fs::write(root.join("rule").join(name), text).expect("правило записано");
    }
    root
}

fn emit(root: &Path) -> Result<String, dacc_scan::ScanError> {
    let out = root.join("out");
    dacc_scan::emit_registry(root, &[], &out)?;
    Ok(fs::read_to_string(out.join("plan.rs")).expect("plan.rs порождён"))
}

fn two_rules(tag: &str) -> PathBuf {
    fixture(
        tag,
        &[("r-file-size.rs", FILE_SIZE), ("r-no-mod-rs.rs", NO_MOD_RS)],
    )
}

/// Порождается модуль `rule` со ссылками, список и сверка исполнителей долга.
#[test]
fn rule_records_generate_refs_list_and_discharge_checks() {
    let root = two_rules("generate");
    let code = emit(&root).expect("годные правила отвергнуты");
    assert!(code.contains("pub mod rule {"), "{code}");
    assert!(
        code.contains("pub const r_file_size: RuleRef = RuleRef::__from_scan(\"r-file-size\");"),
        "{code}"
    );
    assert!(
        code.contains("pub const r_no_mod_rs: RuleRef = RuleRef::__from_scan(\"r-no-mod-rs\");"),
        "{code}"
    );
    assert!(
        code.contains("pub static ALL_RULES: &[&dacc_work::Rule] = &["),
        "{code}"
    );
    assert!(code.contains("&r_file_size::RULE,"), "{code}");
    let check = code
        .lines()
        .find(|line| line.contains("const _: () = assert!") && line.contains("r_file_size::RULE"))
        .unwrap_or_else(|| panic!("нет сверки исполнителей долга: {code}"));
    assert!(check.contains("WORK_STATES"), "{check}");
}

/// Данные проекций: идентификатор, мера, известные долги с путём, мерой и работой.
#[test]
fn scan_rules_returns_projection_data() {
    let root = two_rules("data");
    let rules = scan_rules(&root).expect("годные правила отвергнуты");
    let ids: Vec<&str> = rules.iter().map(|rule| rule.id.as_str()).collect();
    assert_eq!(ids, ["r-file-size", "r-no-mod-rs"]);
    let size: &ScannedRule = &rules[0];
    assert_eq!(size.measure_kind, "file-lines");
    assert_eq!(size.measure_params, "limit=500,test_limit=1000");
    assert!(size.file.ends_with("rule/r-file-size.rs"), "{}", size.file);
    assert_eq!(
        size.known,
        [
            ScannedKnown {
                path: "crates/dacc-cli/src/gate.rs".into(),
                measure: 1148,
                discharge: "w-split-gate".into(),
            },
            ScannedKnown {
                path: "crates/dacc-cli/src/hooks.rs".into(),
                measure: 1000,
                discharge: "w-split-gate".into(),
            },
        ]
    );
    assert_eq!(rules[1].measure_kind, "no-mod-rs");
    assert_eq!(rules[1].measure_params, "");
    assert!(rules[1].known.is_empty());
}

/// Скан и `dacc_rules::Measure` называют меру одинаково (один формат проекции).
#[test]
fn scanned_measures_match_the_measure_type() {
    use dacc_rules::Measure;
    let cases: [(&str, Measure); 5] = [
        (
            "dacc_rules::Measure::FileLines { limit: 500, test_limit: 1000 }",
            Measure::FileLines {
                limit: 500,
                test_limit: 1000,
            },
        ),
        ("dacc_rules::Measure::NoModRs", Measure::NoModRs),
        ("dacc_rules::Measure::NoPartFiles", Measure::NoPartFiles),
        ("dacc_rules::Measure::TestLocality", Measure::TestLocality),
        (
            "dacc_rules::Measure::PubModCount { max: 22 }",
            Measure::PubModCount { max: 22 },
        ),
    ];
    for (index, (expr, measure)) in cases.into_iter().enumerate() {
        let text = NO_MOD_RS.replace("dacc_rules::Measure::NoModRs", expr);
        let root = fixture(&format!("measure{index}"), &[("r-no-mod-rs.rs", &text)]);
        let rules = scan_rules(&root).unwrap_or_else(|e| panic!("{expr}: {e}"));
        assert_eq!(rules[0].measure_kind, measure.kind(), "{expr}");
        assert_eq!(rules[0].measure_params, measure.params(), "{expr}");
    }
}

/// Нет каталога `rule` или он пуст — это пустой список правил, не ошибка.
#[test]
fn missing_or_empty_rule_dir_is_an_empty_registry() {
    let missing = fixture("missing", &[]);
    assert!(scan_rules(&missing).expect("нет каталога").is_empty());
    let code = emit(&missing).expect("реестр без каталога отвергнут");
    assert!(
        code.contains("pub static ALL_RULES: &[&dacc_work::Rule] = &["),
        "{code}"
    );
    assert!(!code.contains("rule::"), "{code}");

    let empty = fixture("empty", &[]);
    fs::create_dir_all(empty.join("rule")).expect("пустой каталог создан");
    assert!(scan_rules(&empty).expect("пустой каталог").is_empty());
    emit(&empty).expect("реестр с пустым каталогом отвергнут");
}

/// Отказ называет файл правила и причину — и скан данных, и порождение.
fn assert_refused(tag: &str, text: &str, reason: &str) {
    let root = fixture(tag, &[("r-x.rs", text)]);
    let file = root.join("rule/r-x.rs").display().to_string();
    for (what, result) in [
        ("scan_rules", scan_rules(&root).map(|_| String::new())),
        ("emit_registry", emit(&root)),
    ] {
        let err = result.expect_err(&format!("{what}: негодное правило принято"));
        let message = err.to_string();
        assert!(message.contains(&file), "{what}: нет «{file}»: {message}");
        assert!(
            message.contains(reason),
            "{what}: нет «{reason}»: {message}"
        );
    }
}

fn rule(measure: &str, known: &str) -> String {
    format!(
        "dacc_work::rule!(\"r-x\", origin: crate::adr::adr_direct_plan, measure: {measure}, known: &[{known}],);"
    )
}

fn entry(path: &str, measure: &str, work: &str) -> String {
    format!(
        "dacc_work::Known {{ path: \"{path}\", measure: {measure}, discharge: dacc_work::DebtDischarge::ByWork(crate::work::{work}) }},"
    )
}

const FILE_LINES: &str = "dacc_rules::Measure::FileLines { limit: 500, test_limit: 1000 }";

#[test]
fn duplicate_known_path_is_refused() {
    let known = [
        entry("src/a.rs", "600", "w_split_gate"),
        entry("src/a.rs", "700", "w_split_gate"),
    ]
    .concat();
    assert_refused("dup", &rule(FILE_LINES, &known), "duplicate");
}

#[test]
fn zero_known_measure_is_refused() {
    let known = entry("src/a.rs", "0", "w_split_gate");
    assert_refused("zero-known", &rule(FILE_LINES, &known), "zero");
}

#[test]
fn zero_measure_parameter_is_refused() {
    let measure = "dacc_rules::Measure::FileLines { limit: 0, test_limit: 1000 }";
    assert_refused("zero-param", &rule(measure, ""), "zero");
}

#[test]
fn non_literal_measure_parameter_is_refused() {
    let measure = "dacc_rules::Measure::FileLines { limit: LIMIT, test_limit: 1000 }";
    assert_refused("non-literal", &rule(measure, ""), "literal");
    let measure = "dacc_rules::Measure::PubModCount { max: 11 * 2 }";
    assert_refused("expression", &rule(measure, ""), "literal");
}

#[test]
fn unknown_measure_and_missing_parameter_are_refused() {
    assert_refused(
        "unknown",
        &rule("dacc_rules::Measure::Made", ""),
        "unknown measure",
    );
    assert_refused(
        "missing-param",
        &rule("dacc_rules::Measure::FileLines { limit: 500 }", ""),
        "test_limit",
    );
}

#[test]
fn discharge_naming_an_unknown_work_is_refused() {
    let known = entry("src/a.rs", "600", "w_no_such_work");
    assert_refused("no-work", &rule(FILE_LINES, &known), "w-no-such-work");
}

#[test]
fn non_literal_known_path_is_refused() {
    let known = "dacc_work::Known { path: PATH, measure: 5, discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_gate) },";
    assert_refused("path", &rule(FILE_LINES, known), "literal");
}

/// Литерал идентификатора обязан совпасть с именем файла (как у прочих записей).
#[test]
fn rule_id_must_equal_the_file_name() {
    let text = rule(FILE_LINES, "").replace("\"r-x\"", "\"r-y\"");
    let root = fixture("id", &[("r-x.rs", &text)]);
    let err = emit(&root).expect_err("расхождение принято");
    assert!(err.to_string().contains("r-x.rs"), "{err}");
}

// --- ForbiddenPattern: строки, список и флаг в записи (работа w-rule-forbidden-pattern) ---

const FORBIDDEN: &str = "dacc_rules::Measure::ForbiddenPattern { pattern: \"std::env::var\", scope: &[\"src/**\", \"!src/gen/**\"], production_only: true }";

/// Скан называет меру с параметрами тем же текстом, что `Measure::params`: строка, список и
/// флаг записываются литералами, а запятая, `;`, табуляция и перевод строки в шаблоне
/// экранируются одинаково.
#[test]
fn scanned_pattern_measures_match_the_measure_type() {
    use dacc_rules::Measure;
    let cases: [(&str, Measure); 4] = [
        (
            FORBIDDEN,
            Measure::ForbiddenPattern {
                pattern: "std::env::var",
                scope: &["src/**", "!src/gen/**"],
                production_only: true,
            },
        ),
        (
            "dacc_rules::Measure::ForbiddenPattern { scope: [\"a/**\"], pattern: r#\"Rc\"#, production_only: false }",
            Measure::ForbiddenPattern {
                pattern: "Rc",
                scope: &["a/**"],
                production_only: false,
            },
        ),
        (
            "dacc_rules::Measure::ForbiddenPattern { pattern: \"Foo<A,\\tB>\\n::new\", scope: &[\"src/**\"], production_only: false }",
            Measure::ForbiddenPattern {
                pattern: "Foo<A,\tB>\n::new",
                scope: &["src/**"],
                production_only: false,
            },
        ),
        (
            "dacc_rules::Measure::ForbiddenPattern { pattern: \"unsafe fn\", scope: &[\"src/**\", \"tests/**\", \"!src/a;b/**\"], production_only: true }",
            Measure::ForbiddenPattern {
                pattern: "unsafe fn",
                scope: &["src/**", "tests/**", "!src/a;b/**"],
                production_only: true,
            },
        ),
    ];
    for (index, (expr, measure)) in cases.into_iter().enumerate() {
        let text = NO_MOD_RS.replace("dacc_rules::Measure::NoModRs", expr);
        let root = fixture(&format!("pattern{index}"), &[("r-no-mod-rs.rs", &text)]);
        let rules = scan_rules(&root).unwrap_or_else(|e| panic!("{expr}: {e}"));
        assert_eq!(rules[0].measure_kind, "forbidden-pattern", "{expr}");
        assert_eq!(rules[0].measure_params, measure.params(), "{expr}");
        // Проекция разбирается обратно в ту же меру.
        let parsed =
            dacc_rules::MeasureBuf::parse(&rules[0].measure_kind, &rules[0].measure_params);
        assert_eq!(parsed, measure.to_buf(), "{expr}");
    }
}

#[test]
fn a_pattern_rule_keeps_its_known_counts() {
    let known = entry("crates/dacc-cli/src/a.rs", "211", "w_split_gate");
    let text = rule(FORBIDDEN, &known);
    let root = fixture("pattern-known", &[("r-x.rs", &text)]);
    let rules = scan_rules(&root).expect("a valid pattern rule");
    assert_eq!(rules[0].known[0].measure, 211);
    assert_eq!(rules[0].known[0].path, "crates/dacc-cli/src/a.rs");
}

#[test]
fn malformed_pattern_parameters_are_refused_with_the_file_and_the_reason() {
    let with = |params: &str| format!("dacc_rules::Measure::ForbiddenPattern {{ {params} }}");
    for (tag, params, reason) in [
        (
            "no-scope",
            "pattern: \"Rc\", production_only: true",
            "scope",
        ),
        (
            "no-flag",
            "pattern: \"Rc\", scope: &[\"src/**\"]",
            "production_only",
        ),
        (
            "extra",
            "pattern: \"Rc\", scope: &[\"src/**\"], production_only: true, window: 3",
            "window",
        ),
        (
            "pattern-const",
            "pattern: PATTERN, scope: &[\"src/**\"], production_only: true",
            "string literal",
        ),
        (
            "pattern-number",
            "pattern: 5, scope: &[\"src/**\"], production_only: true",
            "string literal",
        ),
        (
            "pattern-concat",
            "pattern: concat!(\"R\", \"c\"), scope: &[\"src/**\"], production_only: true",
            "string literal",
        ),
        (
            "scope-string",
            "pattern: \"Rc\", scope: \"src/**\", production_only: true",
            "list",
        ),
        (
            "scope-const",
            "pattern: \"Rc\", scope: GLOBS, production_only: true",
            "list",
        ),
        (
            "scope-element",
            "pattern: \"Rc\", scope: &[\"src/**\", GLOB], production_only: true",
            "string literal",
        ),
        (
            "flag-number",
            "pattern: \"Rc\", scope: &[\"src/**\"], production_only: 1",
            "true",
        ),
        (
            "flag-const",
            "pattern: \"Rc\", scope: &[\"src/**\"], production_only: ONLY",
            "true",
        ),
        (
            "empty-pattern",
            "pattern: \"\", scope: &[\"src/**\"], production_only: true",
            "parameter `pattern`",
        ),
        (
            "literal-pattern",
            "pattern: \"\\\"x\\\"\", scope: &[\"src/**\"], production_only: true",
            "parameter `pattern`",
        ),
        (
            "empty-scope",
            "pattern: \"Rc\", scope: &[], production_only: true",
            "parameter `scope`",
        ),
        (
            "exclude-only",
            "pattern: \"Rc\", scope: &[\"!src/**\"], production_only: true",
            "no include glob",
        ),
        (
            "bad-glob",
            "pattern: \"Rc\", scope: &[\"src/ a\"], production_only: true",
            "parameter `scope`",
        ),
    ] {
        assert_refused(tag, &rule(&with(params), ""), reason);
    }
}
