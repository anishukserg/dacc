//! Машинный контракт и потолки ответов слоя доступа (RFC-0003): бюджет
//! ответов map и state, явное усечение и поле legitimate у отказа.
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]

use crate::common;

use common::TempRepo;

/// Реестр с направлением, срезом и работой — минимальный предмет карты.
fn registry_repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "doc/taxonomy.rs",
        "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli, Work],\n}\n",
    );
    repo.write(
        "doc/thrust/t-001.rs",
        "dacc_work::thrust!(\"t-001\",\n    title: NonEmptyStr::new(\"Первое направление\"),\n    outcome: NonEmptyStr::new(\"Исход первого направления.\"),\n);\n",
    );
    repo.write(
        "doc/slice/s-001.rs",
        "dacc_work::slice!(\"s-001\",\n    title: NonEmptyStr::new(\"Первый срез\"),\n    thrust: crate::thrust::t-001,\n    outcome: NonEmptyStr::new(\"Исход первого среза.\"),\n    specification: crate::rfc::rfc-001,\n    max_radius: BlastRadius::Crate,\n);\n",
    );
    repo.write(
        "doc/work/w-001.rs",
        "dacc_work::work!(\"w-001\",\n    title: NonEmptyStr::new(\"Первая работа\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Specification(crate::rfc::rfc-001),\n    taxon: taxon!(Subsystem, Cli),\n    radius: BlastRadius::Local,\n    outcome: NonEmptyStr::new(\"Исход первой работы.\"),\n);\n",
    );
    repo.write("doc/adr/adr-001.rs", "adr!(status: DocStatus::Active,);\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): реестр"]);
    repo
}

/// Сводка и изменения дня: brief — открытые срезы и работы, state — события
/// дня и открытая работа в потолке 2 КБ с явным усечением.
#[dacc_derive::doc_anchor(id = "state-cap-enforced")]
#[test]
fn brief_and_state_answer_within_their_budget() {
    let repo = registry_repo("access-brief-state");
    let brief = repo.tool(&["brief"]);
    assert_eq!(brief.code, 0, "{}", brief.output());
    assert!(brief.stdout.contains("w-001"), "{}", brief.output());
    assert!(brief.stdout.contains("s-001"), "{}", brief.output());
    let json = repo.tool(&["brief", "--format", "json"]);
    assert_eq!(json.code, 0, "{}", json.output());
    assert!(
        json.stdout.contains("\"schema\": \"dacc-brief\""),
        "{}",
        json.output()
    );

    let state = repo.tool(&["state"]);
    assert_eq!(state.code, 0, "{}", state.output());

    // Потолок 2 КБ и явное усечение на большом реестре.
    for i in 0..80 {
        repo.write(
            &format!("doc/work/w-1{i:02}.rs"),
            &format!(
                "dacc_work::work!(\"w-1{i:02}\",\n    title: NonEmptyStr::new(\"Длинное имя открытой работы номер {i} {}\"),\n    slice: crate::slice::s_001,\n    taxon: taxon!(Subsystem, Cli),\n);\n",
                "х".repeat(40)
            ),
        );
    }
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): много работ"]);
    let big = repo.tool(&["state"]);
    assert_eq!(big.code, 0, "{}", big.output());
    assert!(
        big.stdout.len() <= 2048,
        "ответ state длиной {}",
        big.stdout.len()
    );
    assert!(big.stdout.contains("truncated"), "{}", big.output());
}

/// Машинный контракт: help --format json объявляет стоимость и мутирование
/// каждой команды, и законный отказ в json несёт поле legitimate.
#[dacc_derive::doc_anchor(id = "legitimate-refusal-enforced")]
#[test]
fn help_declares_cost_and_refusals_are_legitimate() {
    let repo = registry_repo("access-help");
    let help = repo.tool(&["help", "--format", "json"]);
    assert_eq!(help.code, 0, "{}", help.output());
    for command in [
        "map", "where", "ls", "show", "refs", "find", "brief", "state", "emit", "help",
    ] {
        assert!(
            help.stdout.contains(&format!("\"command\": \"{command}\"")),
            "{}",
            help.output()
        );
    }
    assert!(
        help.stdout.contains("\"mutates\": true"),
        "{}",
        help.output()
    );
    assert!(help.stdout.contains("\"cost\""), "{}", help.output());

    // Законный отказ отличается от сбоя полем legitimate.
    let error = repo.tool(&["show", "w-999", "--format", "json"]);
    assert_eq!(error.code, 1, "{}", error.output());
    assert!(
        error.stdout.contains("\"legitimate\": true"),
        "{}",
        error.output()
    );
    assert!(
        error.stdout.contains("record-not-found"),
        "{}",
        error.output()
    );
}

/// Потолки и xml: map не превышает 8 КБ с явным усечением, map и where
/// отвечают xml с версией контракта.
#[dacc_derive::doc_anchor(id = "map-cap-enforced")]
#[test]
fn map_is_capped_and_xml_carries_the_version() {
    let repo = registry_repo("access-limits");
    repo.write(
        "src/lib.rs",
        "#[doc_anchor(id = \"plan-ir\")]\npub struct PlanIr;\n",
    );
    for i in 0..200 {
        repo.write(
            &format!("doc/work/w-2{i:03}.rs"),
            &format!(
                "dacc_work::work!(\"w-2{i:03}\",\n    title: NonEmptyStr::new(\"Длинное имя работы номер {i} {}\"),\n    slice: crate::slice::s_001,\n    taxon: taxon!(Subsystem, Cli),\n);\n",
                "х".repeat(60)
            ),
        );
    }
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): большой реестр"]);

    let big = repo.tool(&["map"]);
    assert_eq!(big.code, 0, "{}", big.output());
    assert!(
        big.stdout.len() <= 8192,
        "ответ map длиной {}",
        big.stdout.len()
    );
    assert!(big.stdout.contains("truncated"), "{}", big.output());

    let xml = repo.tool(&["map", "--format", "xml"]);
    assert_eq!(xml.code, 0, "{}", xml.output());
    assert!(xml.stdout.contains("<map"), "{}", xml.output());
    assert!(xml.stdout.contains("version=\"1\""), "{}", xml.output());

    let where_xml = repo.tool(&["where", "--file", "src/lib.rs", "--format", "xml"]);
    assert_eq!(where_xml.code, 0, "{}", where_xml.output());
    assert!(
        where_xml.stdout.contains("version=\"1\""),
        "{}",
        where_xml.output()
    );
    assert!(
        where_xml.stdout.contains("plan-ir"),
        "{}",
        where_xml.output()
    );
}

/// Минимальный проверщик JSON: скобки и литералы сбалансированы — без
/// зависимостей, как и сам инструмент.
fn json_is_well_formed(text: &str) -> bool {
    let mut depth = 0i32;
    let mut in_string = false;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if in_string {
            match c {
                '\\' => {
                    chars.next();
                }
                '"' => in_string = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => in_string = true,
            '{' | '[' => depth += 1,
            '}' | ']' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0 && !in_string
}

/// Усечение карты происходит до сериализации (работа w-cap-before-render):
/// ответ валиден, укладывается в потолок и сохраняет часть записей, а не
/// вырезает массив целиком.
#[dacc_derive::doc_anchor(id = "truncation-explicit-enforced")]
#[test]
fn map_json_truncation_keeps_context_and_validity() {
    let repo = registry_repo("access-cap");
    for i in 0..200 {
        repo.write(
            &format!("doc/work/w-3{i:03}.rs"),
            &format!(
                "dacc_work::work!(\"w-3{i:03}\",\n    title: NonEmptyStr::new(\"Имя с фигурными }} и кавычками \\\" и переводом\nстроки номер {i} {}\"),\n    slice: crate::slice::s_001,\n    taxon: taxon!(Subsystem, Cli),\n);\n",
                "х".repeat(40)
            ),
        );
    }
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): большой реестр"]);

    let json = repo.tool(&["map", "--format", "json"]);
    assert_eq!(json.code, 0, "{}", json.output());
    assert!(
        json.stdout.len() <= 8192,
        "ответ map длиной {}",
        json.stdout.len()
    );
    assert!(
        json.stdout.contains("\"truncated\": true"),
        "{}",
        json.output()
    );
    assert!(
        json_is_well_formed(&json.stdout),
        "json повреждён: {}",
        json.output()
    );
    // Часть записей сохраняется — усечение не вырезает массив целиком.
    assert!(json.stdout.contains("\"id\": \"w-"), "{}", json.output());
    // Счётчики усечения — наравне с xml и текстом: json называет показанное и
    // полное число записей (работа w-1-1-0-map-json-counters); до неё json
    // говорил только truncated, и форматы одной команды расходились в том,
    // сколько они сказали.
    assert!(
        json.stdout.contains("\"total\": 203"),
        "полное число названо: {}",
        json.output()
    );
    let shown: usize = json
        .stdout
        .split("\"shown\": ")
        .nth(1)
        .and_then(|rest| rest.split(',').next())
        .and_then(|value| value.parse().ok())
        .unwrap_or(usize::MAX);
    assert!(
        shown < 203,
        "показанное число меньше полного: {}",
        json.output()
    );

    // Без усечения счётчики равны и усечение не названо.
    let tiny = registry_repo("access-cap-tiny");
    let whole = tiny.tool(&["map", "--format", "json"]);
    assert_eq!(whole.code, 0, "{}", whole.output());
    assert!(
        whole
            .stdout
            .contains("\"shown\": 3, \"total\": 3, \"truncated\": false"),
        "без усечения счётчики равны: {}",
        whole.output()
    );
}

/// survey считает bus-factor по авторам git-истории и называет концентрацию
/// числом и именами; без истории отвечает честным отказом, а не нулём.
#[test]
fn survey_counts_bus_factor_by_authors() {
    let repo = registry_repo("access-survey-bus-factor");
    let survey = repo.tool(&["survey"]);
    assert_eq!(survey.code, 0, "{}", survey.output());
    assert!(
        survey
            .stdout
            .contains("bus-factor: 1 of 1 authors hold 100%"),
        "{}",
        survey.output()
    );

    // Реестр без единого коммита: истории нет, и замер честно отказывает.
    let fresh = TempRepo::new("access-survey-no-history");
    fresh.write(
        "doc/work/w-001.rs",
        "dacc_work::work!(\"w-001\",\n    title: NonEmptyStr::new(\"Первая работа\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Specification(crate::rfc::rfc-001),\n    taxon: taxon!(Subsystem, Cli),\n    radius: BlastRadius::Local,\n    outcome: NonEmptyStr::new(\"Исход первой работы.\"),\n);\n",
    );
    let empty = fresh.tool(&["survey"]);
    assert_eq!(empty.code, 0, "{}", empty.output());
    assert!(
        empty.stdout.contains("bus-factor: n/a (no git history)"),
        "{}",
        empty.output()
    );
}

/// Допуск исполнителя: радиус места из активных работ сопоставляется с
/// правами профиля, и попытка взять место выше прав отвергается с причиной.
#[test]
fn where_admission_matches_rights_against_the_place_radius() {
    let repo = registry_repo("access-where-admission");
    repo.write(
        "src/lib.rs",
        "#[doc_anchor(id = \"plan-ir\")]\npub struct PlanIr;\n",
    );
    repo.write(
        "doc/adr/adr-001.rs",
        "adr!(status: DocStatus::Active, code_refs: &[crate::anchor::plan_ir],);\n",
    );
    repo.write(
        "doc/work/w-900.rs",
        "dacc_work::work!(\"w-900\",\n    title: NonEmptyStr::new(\"Необратимая работа\"),\n    slice: crate::slice::s_001,\n    origin: WorkOrigin::Decision(crate::adr::adr_001),\n    taxon: taxon!(Subsystem, Cli),\n    radius: BlastRadius::Persistent,\n    outcome: NonEmptyStr::new(\"Готово.\"),\n);\n",
    );
    repo.write(
        "doc/admission/a-limited.rs",
        "dacc_work::admission!(\"a-limited\",\n    identity: Identity::Agent { name: NonEmptyStr::new(\"Ограниченный\"), model: NonEmptyStr::new(\"модель\") },\n    rights: Rights { authorship: true, landing: true, irreversible: false },\n);\n",
    );
    repo.write(
        "doc/admission/a-full.rs",
        "dacc_work::admission!(\"a-full\",\n    identity: Identity::Human { name: NonEmptyStr::new(\"Полный\") },\n    rights: Rights { authorship: true, landing: true, irreversible: true },\n);\n",
    );
    // Профили входят в корневой коммит: выдача прав после корня должна быть
    // приземлена держателем права (l-admission-self-grant).
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--amend", "--no-edit", "--no-verify"]);

    // Обход: место с радиусом Persistent берётся профилем без права
    // необратимого исполнения — отказ с причиной.
    let refused = repo.tool_env(
        &["where", "--file", "src/lib.rs", "--format", "json"],
        &[("DACC_EXECUTOR", "a-limited")],
    );
    assert_eq!(refused.code, 0, "{}", refused.output());
    assert!(
        refused.stdout.contains("\"allowed\": false")
            && refused.stdout.contains("irreversible execution right"),
        "{}",
        refused.output()
    );

    // Контроль: тот же радиус места берётся профилем с правом.
    let allowed = repo.tool_env(
        &["where", "--file", "src/lib.rs", "--format", "json"],
        &[("DACC_EXECUTOR", "a-full")],
    );
    assert_eq!(allowed.code, 0, "{}", allowed.output());
    assert!(
        allowed.stdout.contains("\"allowed\": true"),
        "{}",
        allowed.output()
    );

    // Без заявленного профиля допуск не выдаётся — и это видно в ответе.
    let undeclared = repo.tool(&["where", "--file", "src/lib.rs", "--format", "json"]);
    assert_eq!(undeclared.code, 0, "{}", undeclared.output());
    assert!(
        undeclared.stdout.contains("\"declared\": false"),
        "{}",
        undeclared.output()
    );
}

/// survey принимает объявленный справкой флаг (работа w-survey-emit-flag):
/// `--emit <путь>` записывает отчёт в файл, а без значения — отказ с кодом.
#[test]
fn survey_writes_the_report_with_emit() {
    let repo = registry_repo("access-survey-emit");
    let survey = repo.tool(&["survey", "--emit", "survey.txt"]);
    assert_eq!(survey.code, 0, "{}", survey.output());
    assert!(
        survey.stdout.contains("SURVEY survey.txt"),
        "{}",
        survey.output()
    );
    let report = std::fs::read_to_string(repo.path("survey.txt")).expect("отчёт записан");
    assert!(report.contains("bus-factor:"), "{report}");

    let bare = repo.tool(&["survey", "--emit"]);
    assert_eq!(bare.code, 2, "{}", bare.output());
    assert!(
        bare.output().contains("flag-needs-value"),
        "{}",
        bare.output()
    );
}
