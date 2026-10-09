//! Проекции правил о форме дерева (срез s-rules-entry, работа w-emit-rules):
//! `cargo dacc emit rules` порождает `dacc.rules` в корне и `dacc.allow` в
//! каждом члене рабочего пространства, `--check` сверяет свежесть, а калитка
//! исполняет ту же сверку отдельным шагом `rules projections`.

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
