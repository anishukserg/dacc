//! Проекции правил о форме дерева (срез s-rules-entry, работа w-emit-rules):
//! `cargo dacc emit rules` порождает `dacc.rules` в корне и `dacc.allow` в
//! каждом члене рабочего пространства, `--check` сверяет свежесть, а калитка
//! исполняет ту же сверку отдельным шагом `rules projections`.
#![expect(
    clippy::missing_assert_message,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]

mod common;

use common::TempRepo;

const HEADER: &str = "# порождено cargo dacc emit rules — не править\n";

/// Запись правила размера файла с одним известным долгом по пути `known_path`.
fn record(limit: usize, known_path: &str) -> String {
    format!(
        "dacc_work::rule!(\"r-file-size\",\n    origin: crate::adr::adr_direct_plan,\n    \
         measure: dacc_rules::Measure::FileLines {{ limit: {limit}, test_limit: 1000 }},\n    \
         known: &[\n        dacc_work::Known {{\n            path: \"{known_path}\",\n            \
         measure: 1148,\n            discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_gate),\n        \
         }},\n    ],\n);\n"
    )
}

/// Два члена, снимок рабочего пространства и запись правила с долгом в `alpha`.
fn rules_repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    for member in ["alpha", "beta"] {
        repo.write(
            &format!("crates/{member}/Cargo.toml"),
            &format!("[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        repo.write(&format!("crates/{member}/src/lib.rs"), "//! Member.\n");
    }
    assert_eq!(repo.tool(&["emit", "workspace"]).code, 0);
    // Скан сверяет исполнителя долга с реестром: работа должна существовать.
    repo.write(
        "doc/adr/adr-direct-plan.rs",
        "dacc_knowledge::adr!(status: DocStatus::Active,);",
    );
    repo.write(
        "doc/work/w-split-gate.rs",
        "dacc_work::work!(\"w-split-gate\", title: NonEmptyStr::new(\"x\"),);",
    );
    repo.write(
        "doc/rule/r-file-size.rs",
        &record(500, "crates/alpha/src/big.rs"),
    );
    repo
}

fn read(repo: &TempRepo, relative: &str) -> String {
    std::fs::read_to_string(repo.path(relative)).unwrap_or_else(|e| panic!("{relative}: {e}"))
}

fn projections(repo: &TempRepo) -> [String; 3] {
    [
        read(repo, "dacc.rules"),
        read(repo, "crates/alpha/dacc.allow"),
        read(repo, "crates/beta/dacc.allow"),
    ]
}

/// Корень получает `dacc.rules`, оба члена — `dacc.allow`: у `alpha` с записью
/// от каталога члена, у `beta` только заголовок.
#[test]
fn emit_rules_writes_the_projections_of_the_members() {
    let repo = rules_repo("emit-rules-write");
    let run = repo.tool(&["emit", "rules"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(
        read(&repo, "dacc.rules"),
        format!("{HEADER}r-file-size\tfile-lines\tlimit=500,test_limit=1000\n")
    );
    assert_eq!(
        read(&repo, "crates/alpha/dacc.allow"),
        format!("{HEADER}r-file-size\tsrc/big.rs\t1148\tw-split-gate\n")
    );
    assert_eq!(read(&repo, "crates/beta/dacc.allow"), HEADER);
}

/// Порождение детерминировано: повторный запуск оставляет те же файлы.
#[test]
fn emit_rules_is_idempotent() {
    let repo = rules_repo("emit-rules-idempotent");
    assert_eq!(repo.tool(&["emit", "rules"]).code, 0);
    let first = projections(&repo);
    assert_eq!(repo.tool(&["emit", "rules"]).code, 0);
    assert_eq!(first, projections(&repo));
}

/// Свежие проекции проходят `--check`; правка меры записи и правка любой
/// проекции делают их устаревшими с кодом `rules-stale`.
#[test]
fn emit_rules_check_refuses_stale_projections() {
    let repo = rules_repo("emit-rules-check");
    assert_eq!(repo.tool(&["emit", "rules"]).code, 0);
    let fresh = repo.tool(&["emit", "rules", "--check"]);
    assert_eq!(fresh.code, 0, "{}", fresh.output());

    repo.write(
        "doc/rule/r-file-size.rs",
        &record(400, "crates/alpha/src/big.rs"),
    );
    let measure = repo.tool(&["emit", "rules", "--check"]);
    assert_eq!(measure.code, 1, "{}", measure.output());
    assert!(
        measure.output().contains("rules-stale"),
        "{}",
        measure.output()
    );
    let json = repo.tool(&["emit", "rules", "--check", "--format", "json"]);
    assert!(
        json.stdout.contains("\"code\": \"rules-stale\""),
        "{}",
        json.output()
    );

    assert_eq!(repo.tool(&["emit", "rules"]).code, 0);
    assert_eq!(repo.tool(&["emit", "rules", "--check"]).code, 0);
    // Правка проекции члена, правка корневой и лишний `dacc.allow` в члене.
    let edits = [
        (
            "crates/beta/dacc.allow",
            format!("{HEADER}r-file-size\tsrc/x.rs\t9\tw-x\n"),
        ),
        ("dacc.rules", HEADER.to_owned()),
        ("crates/alpha/src/dacc.allow", HEADER.to_owned()),
    ];
    for (file, text) in edits {
        let before = std::fs::read_to_string(repo.path(file)).ok();
        repo.write(file, &text);
        let stale = repo.tool(&["emit", "rules", "--check"]);
        assert_eq!(stale.code, 1, "{file}: {}", stale.output());
        assert!(
            stale.output().contains("rules-stale"),
            "{file}: {}",
            stale.output()
        );
        match before {
            Some(old) => repo.write(file, &old),
            None => std::fs::remove_file(repo.path(file)).expect("лишний файл убран"),
        }
        assert_eq!(repo.tool(&["emit", "rules", "--check"]).code, 0, "{file}");
    }
}

/// Путь долга вне всех членов — отказ с этим путём, ничего не записано.
#[test]
fn a_known_path_in_no_member_is_refused_by_name() {
    let repo = rules_repo("emit-rules-orphan");
    repo.write("doc/rule/r-file-size.rs", &record(500, "tools/script.rs"));
    let run = repo.tool(&["emit", "rules"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.output().contains("tools/script.rs"), "{}", run.output());
    assert!(!repo.path("dacc.rules").exists());
    assert!(!repo.path("crates/alpha/dacc.allow").exists());
}

/// Калитка: устаревшая проекция — отказ шага `rules projections`.
#[test]
fn the_gate_refuses_stale_rule_projections() {
    let repo = rules_repo("emit-rules-gate-stale");
    assert_eq!(repo.tool(&["emit", "rules"]).code, 0);
    repo.write("dacc.rules", &format!("{HEADER}устарело\n"));
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: rules projections"),
        "{}",
        run.output()
    );
}

/// Свежие проекции калитку не останавливают.
#[test]
fn the_gate_goes_on_after_fresh_rule_projections() {
    let repo = rules_repo("emit-rules-gate-fresh");
    assert_eq!(repo.tool(&["emit", "rules"]).code, 0);
    let run = repo.tool(&["gate"]);
    assert!(
        !run.verdict().starts_with("GATE FAIL: rules projections"),
        "{}",
        run.output()
    );
}

/// Нет `dacc.rules` и нет записей правил — у шага нет предмета.
#[test]
fn without_records_and_projections_the_gate_step_is_not_run() {
    let repo = TempRepo::new("emit-rules-gate-missing");
    repo.write("Cargo.toml", "[workspace]\nmembers = []\n");
    let run = repo.tool(&["gate"]);
    assert!(
        run.stdout.contains("rules projections: no dacc.rules"),
        "{}",
        run.output()
    );
    assert!(
        !run.verdict().starts_with("GATE FAIL: rules projections"),
        "{}",
        run.output()
    );
}

/// Запись правила `ForbiddenPattern` с одним долгом числом вхождений в `known_path`.
fn pattern_record(known_path: &str, count: usize) -> String {
    format!(
        "dacc_work::rule!(\"r-env\",\n    origin: crate::adr::adr_direct_plan,\n    \
         measure: dacc_rules::Measure::ForbiddenPattern {{\n        pattern: \"std::env::var\",\n        \
         scope: &[\"src/**\", \"!src/settings/**\"],\n        production_only: true,\n    }},\n    \
         known: &[\n        dacc_work::Known {{\n            path: \"{known_path}\",\n            \
         measure: {count},\n            discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_gate),\n        \
         }},\n    ],\n);\n"
    )
}

/// Правило с параметрами порождается строкой с типизированными значениями; долг — числом
/// вхождений, как у остальных мер, в `dacc.allow` члена, путь которого от каталога члена.
#[test]
fn emit_rules_writes_a_pattern_rule_and_its_counts() {
    let repo = rules_repo("emit-rules-pattern");
    repo.write(
        "doc/rule/r-env.rs",
        &pattern_record("crates/alpha/src/env.rs", 211),
    );
    let run = repo.tool(&["emit", "rules"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(
        read(&repo, "dacc.rules"),
        format!(
            "{HEADER}r-env\tforbidden-pattern\tpattern=std::env::var,scope=src/**;!src/settings/**,production_only=true\n\
             r-file-size\tfile-lines\tlimit=500,test_limit=1000\n"
        )
    );
    assert_eq!(
        read(&repo, "crates/alpha/dacc.allow"),
        format!(
            "{HEADER}r-env\tsrc/env.rs\t211\tw-split-gate\nr-file-size\tsrc/big.rs\t1148\tw-split-gate\n"
        )
    );
    // Повторный запуск и сверка: проекция детерминирована и свежа.
    let again = repo.tool(&["emit", "rules"]);
    assert_eq!(again.code, 0, "{}", again.output());
    let check = repo.tool(&["emit", "rules", "--check"]);
    assert_eq!(check.code, 0, "{}", check.output());
    // Правка шаблона, области, флага или числа делает проекции устаревшими.
    for (what, from, to) in [
        ("pattern", "std::env::var", "std::env::vars"),
        ("scope", "!src/settings/**", "!src/config/**"),
        ("flag", "production_only: true", "production_only: false"),
    ] {
        let edited = pattern_record("crates/alpha/src/env.rs", 211).replace(from, to);
        repo.write("doc/rule/r-env.rs", &edited);
        let stale = repo.tool(&["emit", "rules", "--check"]);
        assert_eq!(stale.code, 1, "{what}: {}", stale.output());
        assert!(
            stale.output().contains("rules-stale"),
            "{what}: {}",
            stale.output()
        );
    }
    repo.write(
        "doc/rule/r-env.rs",
        &pattern_record("crates/alpha/src/env.rs", 210),
    );
    assert_eq!(repo.tool(&["emit", "rules", "--check"]).code, 1);
}

/// Негодный шаблон в записи останавливает порождение с именем файла и параметра, ничего не
/// записано.
#[test]
fn emit_rules_refuses_a_bad_pattern_by_file_and_parameter() {
    let repo = rules_repo("emit-rules-pattern-bad");
    let bad = pattern_record("crates/alpha/src/env.rs", 1)
        .replace("pattern: \"std::env::var\"", "pattern: \"\"");
    repo.write("doc/rule/r-env.rs", &bad);
    let run = repo.tool(&["emit", "rules"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.output().contains("r-env.rs"), "{}", run.output());
    assert!(
        run.output().contains("parameter `pattern`"),
        "{}",
        run.output()
    );
    assert!(!repo.path("dacc.rules").exists());
}

/// Запись правила `MarkerNear` с одним долгом числом вхождений без пометки.
fn marker_record(known_path: &str, count: usize) -> String {
    format!(
        "dacc_work::rule!(\"r-safety\",\n    origin: crate::adr::adr_direct_plan,\n    \
         measure: dacc_rules::Measure::MarkerNear {{\n        pattern: \"unsafe {{\",\n        \
         marker: \"SAFETY:\",\n        window: 2,\n        scope: &[\"src/**\", \"!src/gen/**\"],\n        \
         production_only: true,\n    }},\n    \
         known: &[\n        dacc_work::Known {{\n            path: \"{known_path}\",\n            \
         measure: {count},\n            discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_gate),\n        \
         }},\n    ],\n);\n"
    )
}

/// Правило с пометкой порождается строкой с типизированными значениями (число окна, текст
/// пометки, список области, флаг); долг — числом вхождений без пометки в `dacc.allow` члена.
/// Правка пометки, окна, шаблона, области или флага делает проекции устаревшими.
#[test]
fn emit_rules_writes_a_marker_rule_and_its_counts() {
    let repo = rules_repo("emit-rules-marker");
    repo.write(
        "doc/rule/r-safety.rs",
        &marker_record("crates/alpha/src/ffi.rs", 12),
    );
    let run = repo.tool(&["emit", "rules"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(
        read(&repo, "dacc.rules"),
        format!(
            "{HEADER}r-file-size\tfile-lines\tlimit=500,test_limit=1000\n\
             r-safety\tmarker-near\tpattern=unsafe {{,marker=SAFETY:,window=2,scope=src/**;!src/gen/**,production_only=true\n"
        )
    );
    assert_eq!(
        read(&repo, "crates/alpha/dacc.allow"),
        format!("{HEADER}r-file-size\tsrc/big.rs\t1148\tw-split-gate\nr-safety\tsrc/ffi.rs\t12\tw-split-gate\n")
    );
    let check = repo.tool(&["emit", "rules", "--check"]);
    assert_eq!(check.code, 0, "{}", check.output());
    for (what, from, to) in [
        ("pattern", "pattern: \"unsafe {\"", "pattern: \"unsafe fn\""),
        ("marker", "marker: \"SAFETY:\"", "marker: \"JUSTIFIED:\""),
        ("window", "window: 2", "window: 3"),
        ("scope", "!src/gen/**", "!src/other/**"),
        ("flag", "production_only: true", "production_only: false"),
    ] {
        let edited = marker_record("crates/alpha/src/ffi.rs", 12).replace(from, to);
        assert_ne!(
            edited,
            marker_record("crates/alpha/src/ffi.rs", 12),
            "{what}"
        );
        repo.write("doc/rule/r-safety.rs", &edited);
        let stale = repo.tool(&["emit", "rules", "--check"]);
        assert_eq!(stale.code, 1, "{what}: {}", stale.output());
        assert!(
            stale.output().contains("rules-stale"),
            "{what}: {}",
            stale.output()
        );
    }
}

/// Негодная пометка в записи останавливает порождение с именем файла и параметра `marker`.
#[test]
fn emit_rules_refuses_a_bad_marker_by_file_and_parameter() {
    let repo = rules_repo("emit-rules-marker-bad");
    for (name, marker) in [("empty", ""), ("delimiter", "// SAFETY:")] {
        let bad = marker_record("crates/alpha/src/ffi.rs", 1)
            .replace("marker: \"SAFETY:\"", &format!("marker: {marker:?}"));
        repo.write("doc/rule/r-safety.rs", &bad);
        let run = repo.tool(&["emit", "rules"]);
        assert_eq!(run.code, 1, "{name}: {}", run.output());
        assert!(run.output().contains("r-safety.rs"), "{}", run.output());
        assert!(
            run.output().contains("parameter `marker`"),
            "{name}: {}",
            run.output()
        );
        assert!(!repo.path("dacc.rules").exists(), "{name}");
    }
}

// --- RequiredAttr (работа w-rule-required-attr): у меры один параметр-текст и нет области ---

const UNWRAP_ATTR: &str = "#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]";

/// Запись правила `RequiredAttr` с атрибутом сырой строкой и долгом корня `known_path`.
fn attr_record(attr: &str, known_path: &str) -> String {
    format!(
        "dacc_work::rule!(\"r-unwrap\",\n    origin: crate::adr::adr_direct_plan,\n    \
         measure: dacc_rules::Measure::RequiredAttr {{\n        attr: r#\"{attr}\"#,\n    }},\n    \
         known: &[\n        dacc_work::Known {{\n            path: \"{known_path}\",\n            \
         measure: 1,\n            discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_gate),\n        \
         }},\n    ],\n);\n"
    )
}

/// Правило с атрибутом порождается строкой, где запятые атрибута экранированы; долг корня — 1 в
/// `dacc.allow` члена от его каталога. Правка атрибута делает проекции устаревшими.
#[test]
fn emit_rules_writes_an_attribute_rule_and_its_root_debt() {
    let repo = rules_repo("emit-rules-attr");
    repo.write(
        "doc/rule/r-unwrap.rs",
        &attr_record(UNWRAP_ATTR, "crates/alpha/src/lib.rs"),
    );
    let run = repo.tool(&["emit", "rules"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(
        read(&repo, "dacc.rules"),
        format!(
            "{HEADER}r-file-size\tfile-lines\tlimit=500,test_limit=1000\n\
             r-unwrap\trequired-attr\tattr=#![cfg_attr(not(test)\\, deny(clippy::unwrap_used\\, clippy::expect_used))]\n"
        )
    );
    assert_eq!(
        read(&repo, "crates/alpha/dacc.allow"),
        format!("{HEADER}r-file-size\tsrc/big.rs\t1148\tw-split-gate\nr-unwrap\tsrc/lib.rs\t1\tw-split-gate\n")
    );
    let check = repo.tool(&["emit", "rules", "--check"]);
    assert_eq!(check.code, 0, "{}", check.output());
    let edited = attr_record(UNWRAP_ATTR, "crates/alpha/src/lib.rs")
        .replace("deny(clippy::unwrap_used", "forbid(clippy::unwrap_used");
    repo.write("doc/rule/r-unwrap.rs", &edited);
    let stale = repo.tool(&["emit", "rules", "--check"]);
    assert_eq!(stale.code, 1, "{}", stale.output());
    assert!(stale.output().contains("rules-stale"), "{}", stale.output());
}

/// Негодный атрибут в записи останавливает порождение с именем файла и параметра `attr`.
#[test]
fn emit_rules_refuses_a_bad_attribute_by_file_and_parameter() {
    let repo = rules_repo("emit-rules-attr-bad");
    for (name, attr) in [
        ("not inner", "#[deny(clippy::unwrap_used)]"),
        ("bare", "deny(clippy::unwrap_used)"),
        ("empty", ""),
    ] {
        repo.write(
            "doc/rule/r-unwrap.rs",
            &attr_record(attr, "crates/alpha/src/lib.rs"),
        );
        let run = repo.tool(&["emit", "rules"]);
        assert_eq!(run.code, 1, "{name}: {}", run.output());
        assert!(run.output().contains("r-unwrap.rs"), "{}", run.output());
        assert!(
            run.output().contains("parameter `attr`"),
            "{name}: {}",
            run.output()
        );
        assert!(!repo.path("dacc.rules").exists(), "{name}");
    }
}
