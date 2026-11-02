//! Гейт `layering` AngaraBase одним правилом (решение 70, работа w-pattern-alternation).
//!
//! Источник — строка `| 2 | layering` таблицы раздела 7 PILOT-REPORT.md пилота и пункты E1 и D7: проверка
//! (1) там записана как «16 модулей `angarabase::<m>::` и идентификаторы
//! `angarabase::SysCatalog\|TableDef\|ColumnDef` (3 правила)» в членах `angara-cli`, область
//! `src/**`, `production_only=false`. Без альтернатив это 19 правил. Тест — дифференциальный: на
//! одной фикстуре одно правило с 19 вариантами и 19 отдельных правил находят одни и те же места,
//! и эти места названы по строкам, а не «что-то нашлось».
//!
//! Запись в строке отчёта — сокращение таблицы Markdown, а не шаблон: `\|` там экранирует `|`
//! ячейки, а «`SysCatalog|TableDef|ColumnDef` после `angarabase::`» — группа, которой в языке
//! шаблона нет (групп нет, `|` разделяет варианты верхнего уровня). Настоящий текст правила — три
//! полных варианта `angarabase::SysCatalog | angarabase::TableDef | angarabase::ColumnDef`; два
//! последних теста держат границу: сокращение, переписанное буквально, значит другое.

use dacc_rules::{check_member, MeasureBuf, Rule};
use std::path::Path;

#[path = "support/fixture.rs"]
mod fixture;
use fixture::Fixture;

/// Шестнадцать модулей из строки отчёта, в её порядке.
const MODULES: [&str; 16] = [
    "tx_overlay",
    "storage",
    "router",
    "recovery",
    "transaction_log",
    "transaction_log_binary_reader",
    "transaction_log_reader",
    "query",
    "mvp_sql",
    "on_disk",
    "lock_manager",
    "txn_manager",
    "virtual_catalog",
    "session_settings",
    "sys_catalog",
    "compat_semantic_map",
];

/// Три идентификатора из строки отчёта: каждый с путём `angarabase::`.
const IDENTS: [&str; 3] = ["SysCatalog", "TableDef", "ColumnDef"];

/// Девятнадцать вариантов, по одному на прежнее правило.
fn variants() -> Vec<String> {
    let modules = MODULES.iter().map(|m| format!("angarabase::{m}::"));
    let idents = IDENTS.iter().map(|i| format!("angarabase::{i}"));
    modules.chain(idents).collect()
}

fn rule(id: &str, pattern: &str) -> Rule {
    Rule::new(
        id,
        MeasureBuf::ForbiddenPattern {
            pattern: pattern.to_owned(),
            scope: vec!["src/**".to_owned()],
            production_only: false,
        },
    )
    .with_members(&["angara-cli"])
}

/// Одно правило: все варианты через `|`.
fn one_rule() -> Vec<Rule> {
    vec![rule("r-layering", &variants().join(" | "))]
}

/// Девятнадцать правил, как до альтернатив.
fn nineteen_rules() -> Vec<Rule> {
    variants()
        .iter()
        .enumerate()
        .map(|(at, pattern)| rule(&format!("r-layering-{:02}", at + 1), pattern))
        .collect()
}

/// Фикстура: каждая строка названа в ожидаемом перечне ниже, остальные — контроль.
fn angara_cli() -> Fixture {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! The CLI.\n");
    // Шестнадцать модулей, по одному пути в строке, в двух файлах: сообщение называет не больше
    // десяти строк файла, остальные сворачивает.
    for (name, chunk) in [("modules_a", &MODULES[..8]), ("modules_b", &MODULES[8..])] {
        let text: String = chunk
            .iter()
            .map(|m| format!("use angarabase::{m}::Thing;\n"))
            .collect();
        f.file(&format!("src/{name}.rs"), &text);
    }
    f.file(
        "src/idents.rs",
        "use angarabase::SysCatalog;\n\
         use angarabase::TableDef as T;\n\
         pub fn f(_: angarabase::ColumnDef) {}\n\
         use angarabase::SysCatalogView;\n\
         use other::TableDef;\n\
         use angarabase::core_api::Handle;\n",
    );
    f.file(
        "src/crowded.rs",
        "pub fn f() {\n    let _ = (angarabase::storage::A, angarabase::router::B, angarabase::SysCatalog);\n    let _ = angarabase\n        ::query\n        ::run;\n}\n",
    );
    // Тестовый код при `production_only=false` ловится (как у прежнего скрипта: тестовый файл —
    // красный).
    f.file(
        "src/tests.rs",
        "use angarabase::lock_manager::LockManager;\n",
    );
    f.file(
        "src/cfg_test.rs",
        "pub fn f() {}\n#[cfg(test)]\nmod tests {\n    use angarabase::mvp_sql::Q;\n}\n",
    );
    // Контроль: ни одной находки. Комментарии, строки, составной импорт, путь без хвоста `::`,
    // тестовый каталог вне области `src/**`.
    f.file(
        "src/clean.rs",
        "//! angarabase::storage:: in a doc comment\n\
         // angarabase::router::Foo\n\
         /* angarabase::SysCatalog */\n\
         pub const A: &str = \"angarabase::query::\";\n\
         pub const B: &str = r#\"angarabase::TableDef\"#;\n\
         use angarabase::{storage::X, router::Y};\n\
         use angarabase::query;\n\
         pub fn g() { let sys_catalog = 1; let _ = sys_catalog; }\n",
    );
    f.file("tests/it.rs", "use angarabase::storage::Outside;\n");
    f
}

/// Что должно найтись: файл и строка, по вхождению. Строка `crowded.rs:2` — три вхождения.
fn expected() -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = Vec::new();
    for line in 1..=8 {
        out.push(("src/modules_a.rs".to_owned(), line));
        out.push(("src/modules_b.rs".to_owned(), line));
    }
    for line in [1, 2, 3] {
        out.push(("src/idents.rs".to_owned(), line));
    }
    for line in [2, 2, 2, 3] {
        out.push(("src/crowded.rs".to_owned(), line));
    }
    out.push(("src/tests.rs".to_owned(), 1));
    out.push(("src/cfg_test.rs".to_owned(), 4));
    out.sort();
    out
}

/// Места находок из текстов ошибок: пара «файл, строка» на каждое вхождение, отсортированно.
fn places(errors: &[String]) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    for error in errors {
        let path = error.split(": ").next().expect("a path").to_owned();
        let (_, after) = error
            .split_once(" forbidden at line")
            .unwrap_or_else(|| panic!("not a forbidden-pattern error: {error}"));
        let list = after
            .trim_start_matches('s')
            .split(" — ")
            .next()
            .expect("lines")
            .trim();
        assert!(
            !list.contains("more"),
            "a folded list loses places: {error}"
        );
        for line in list.split(", ") {
            out.push((path.clone(), line.parse().expect("a line number")));
        }
    }
    out.sort();
    out
}

fn judge(f: &Fixture, member: &str, rules: &[Rule]) -> Vec<String> {
    check_member(Some(member), &f.0, Path::new("src/lib.rs"), rules, &[]).errors
}

#[test]
fn nineteen_rules_become_one_and_find_the_same_places() {
    let f = angara_cli();
    let one = places(&judge(&f, "angara-cli", &one_rule()));
    let nineteen = places(&judge(&f, "angara-cli", &nineteen_rules()));
    // Дифференциальная часть: множества находок равны.
    assert_eq!(one, nineteen);
    // Не пусто и не случайно: места названы поимённо, их 25.
    assert_eq!(one, expected());
    assert_eq!(one.len(), 25);
}

/// Каждый из девятнадцати прежних шаблонов что-то находит на фикстуре: ни один вариант
/// объединённого правила не мёртв, и равенство выше не держится на трёх живых.
#[test]
fn every_one_of_the_nineteen_old_patterns_finds_something_on_the_fixture() {
    let f = angara_cli();
    let rules = nineteen_rules();
    assert_eq!(rules.len(), 19);
    for rule in &rules {
        let errors = judge(&f, "angara-cli", std::slice::from_ref(rule));
        assert!(!errors.is_empty(), "{} finds nothing", rule.id);
    }
}

#[test]
fn the_single_rule_names_its_nineteen_alternatives_in_the_canonical_text() {
    let f = angara_cli();
    let errors = judge(&f, "angara-cli", &one_rule());
    let head = format!(
        "src/idents.rs: r-layering: pattern `{}` forbidden at lines 1, 2, 3",
        variants().join(" | ")
    );
    assert!(
        errors.iter().any(|e| e.starts_with(&head)),
        "{errors:#?}\nwanted {head}"
    );
}

/// Правило действует в `angara-cli`, и только там: в другом члене оба вида правил молчат.
#[test]
fn both_forms_stay_inside_their_member() {
    let f = angara_cli();
    assert!(judge(&f, "engine-sql", &one_rule()).is_empty());
    assert!(judge(&f, "engine-sql", &nineteen_rules()).is_empty());
}

/// Сокращение отчёта `angarabase::SysCatalog|TableDef|ColumnDef` как шаблон — три варианта,
/// два из которых без пути: он ловит голый `TableDef` (`other::TableDef` в `idents.rs`), которого
/// прежний гейт не ловил. Группа в языке не нужна и не существует; пишут три полных варианта.
#[test]
fn the_grouped_shorthand_of_the_report_row_is_not_the_pattern() {
    let f = angara_cli();
    let shorthand = [rule(
        "r-shorthand",
        "angarabase::SysCatalog|TableDef|ColumnDef",
    )];
    let found = places(&judge(&f, "angara-cli", &shorthand));
    assert!(
        found.contains(&("src/idents.rs".to_owned(), 5)),
        "the bare TableDef is caught: {found:?}"
    );
    let full = [rule(
        "r-full",
        "angarabase::SysCatalog | angarabase::TableDef | angarabase::ColumnDef",
    )];
    let found = places(&judge(&f, "angara-cli", &full));
    assert!(
        !found.contains(&("src/idents.rs".to_owned(), 5)),
        "the full form does not catch it: {found:?}"
    );
}

/// Та же строка, скопированная вместе с `\` ячейки Markdown, — три знака кода `|`: шаблон ловит
/// только код `angarabase::SysCatalog | TableDef | ColumnDef`, то есть почти никогда ничего.
#[test]
fn the_cell_escape_copied_into_a_pattern_is_a_code_sign_and_catches_almost_nothing() {
    let f = angara_cli();
    let copied = [rule(
        "r-copied",
        "angarabase::SysCatalog\\|TableDef\\|ColumnDef",
    )];
    assert!(judge(&f, "angara-cli", &copied).is_empty());
    f.file(
        "src/bits.rs",
        "pub const M: u8 = angarabase::SysCatalog | TableDef | ColumnDef;\n",
    );
    assert_eq!(
        places(&judge(&f, "angara-cli", &copied)),
        [("src/bits.rs".to_owned(), 1)]
    );
}

/// Ратчет правила из 19 вариантов: новый модуль, новый идентификатор и перестановка ничего не стоят —
/// добавленный вариант ничего из прежних не содержит и концом с началом не перекрывается; снятый
/// модуль — ручка, и сообщение называет его.
#[test]
fn a_twentieth_alternative_and_a_reordering_cost_nothing_and_a_dropped_one_does() {
    let measure = |parts: &[String]| MeasureBuf::ForbiddenPattern {
        pattern: parts.join(" | "),
        scope: vec!["src/**".to_owned()],
        production_only: false,
    };
    let old = measure(&variants());
    let mut with_module = variants();
    with_module.push("angarabase::new_module::".to_owned());
    with_module.push("angarabase::NewType".to_owned());
    assert!(old.loosened_by(&measure(&with_module)).is_empty());
    let mut reversed = variants();
    reversed.reverse();
    assert!(old.loosened_by(&measure(&reversed)).is_empty());
    let mut without_query = variants();
    without_query.retain(|v| v != "angarabase::query::");
    let knobs = old.loosened_by(&measure(&without_query));
    assert_eq!(knobs.len(), 1, "{knobs:?}");
    assert!(
        knobs[0]
            .detail
            .ends_with("; not caught by the new pattern: `angarabase::query::`"),
        "{}",
        knobs[0].detail
    );
}
