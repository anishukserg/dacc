//! Гейт `layering` пилота A одним правилом (решение 70, работа w-pattern-alternation).
//!
//! Источник — строка `| 2 | layering` таблицы раздела 7 отчёта пилота A и пункты E1 и D7: проверка
//! (1) там записана как «16 модулей `pilot_a::<m>::` и идентификаторы
//! `pilot_a::SysIndex\|ItemDef\|FieldDef` (3 правила)» в членах `app-axe`, область
//! `src/**`, `production_only=false`. Без альтернатив это 19 правил. Тест — дифференциальный: на
//! одной фикстуре одно правило с 19 вариантами и 19 отдельных правил находят одни и те же места,
//! и эти места названы по строкам, а не «что-то нашлось».
//!
//! Запись в строке отчёта — сокращение таблицы Markdown, а не шаблон: `\|` там экранирует `|`
//! ячейки, а «`SysIndex|ItemDef|FieldDef` после `pilot_a::`» — группа, которой в языке
//! шаблона нет (групп нет, `|` разделяет варианты верхнего уровня). Настоящий текст правила — три
//! полных варианта `pilot_a::SysIndex | pilot_a::ItemDef | pilot_a::FieldDef`; два
//! последних теста держат границу: сокращение, переписанное буквально, значит другое.
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 5 мест на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use dacc_rules::{check_member, MeasureBuf, Rule};
use std::path::Path;

#[path = "support/fixture.rs"]
mod fixture;
use fixture::Fixture;

/// Шестнадцать модулей из строки отчёта, в её порядке.
const MODULES: [&str; 16] = [
    "overlay",
    "storage",
    "router",
    "recovery",
    "journal_log",
    "journal_log_binary_reader",
    "journal_log_reader",
    "query",
    "quick_sql",
    "on_disk",
    "lock_table",
    "txn_table",
    "virtual_index",
    "session_options",
    "sys_index",
    "compat_map",
];

/// Три идентификатора из строки отчёта: каждый с путём `pilot_a::`.
const IDENTS: [&str; 3] = ["SysIndex", "ItemDef", "FieldDef"];

/// Девятнадцать вариантов, по одному на прежнее правило.
fn variants() -> Vec<String> {
    let modules = MODULES.iter().map(|m| format!("pilot_a::{m}::"));
    let idents = IDENTS.iter().map(|i| format!("pilot_a::{i}"));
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
    .with_members(&["app-axe"])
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
fn app_axe() -> Fixture {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! The CLI.\n");
    // Шестнадцать модулей, по одному пути в строке, в двух файлах: сообщение называет не больше
    // десяти строк файла, остальные сворачивает.
    for (name, chunk) in [("modules_a", &MODULES[..8]), ("modules_b", &MODULES[8..])] {
        let text = chunk
            .iter()
            .map(|m| format!("use pilot_a::{m}::Thing;\n"))
            .collect::<Vec<_>>()
            .concat();
        f.file(&format!("src/{name}.rs"), &text);
    }
    f.file(
        "src/idents.rs",
        "use pilot_a::SysIndex;\n\
         use pilot_a::ItemDef as T;\n\
         pub fn f(_: pilot_a::FieldDef) {}\n\
         use pilot_a::SysIndexView;\n\
         use other::ItemDef;\n\
         use pilot_a::kernel_api::Handle;\n",
    );
    f.file(
        "src/crowded.rs",
        "pub fn f() {\n    let _ = (pilot_a::storage::A, pilot_a::router::B, pilot_a::SysIndex);\n    let _ = pilot_a\n        ::query\n        ::run;\n}\n",
    );
    // Тестовый код при `production_only=false` ловится (как у прежнего скрипта: тестовый файл —
    // красный).
    f.file("src/tests.rs", "use pilot_a::lock_table::LockTable;\n");
    f.file(
        "src/cfg_test.rs",
        "pub fn f() {}\n#[cfg(test)]\nmod tests {\n    use pilot_a::quick_sql::Q;\n}\n",
    );
    // Контроль: ни одной находки. Комментарии, строки, составной импорт, путь без хвоста `::`,
    // тестовый каталог вне области `src/**`.
    f.file(
        "src/clean.rs",
        "//! pilot_a::storage:: in a doc comment\n\
         // pilot_a::router::Foo\n\
         /* pilot_a::SysIndex */\n\
         pub const A: &str = \"pilot_a::query::\";\n\
         pub const B: &str = r#\"pilot_a::ItemDef\"#;\n\
         use pilot_a::{storage::X, router::Y};\n\
         use pilot_a::query;\n\
         pub fn g() { let sys_index = 1; let _ = sys_index; }\n",
    );
    f.file("tests/it.rs", "use pilot_a::storage::Outside;\n");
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
fn places(errors: &[String]) -> Result<Vec<(String, usize)>, String> {
    let mut out = Vec::new();
    for error in errors {
        let path = error
            .split(": ")
            .next()
            .ok_or_else(|| format!("no path in: {error}"))?
            .to_owned();
        let (_, after) = error
            .split_once(" forbidden at line")
            .ok_or_else(|| format!("not a forbidden-pattern error: {error}"))?;
        let list = after
            .trim_start_matches('s')
            .split(" — ")
            .next()
            .ok_or_else(|| format!("no lines in: {error}"))?
            .trim();
        if list.contains("more") {
            return Err(format!("a folded list loses places: {error}"));
        }
        for line in list.split(", ") {
            let number = line
                .parse()
                .map_err(|e| format!("not a line number `{line}` in {error}: {e}"))?;
            out.push((path.clone(), number));
        }
    }
    out.sort();
    Ok(out)
}

fn judge(f: &Fixture, member: &str, rules: &[Rule]) -> Vec<String> {
    check_member(Some(member), &f.0, Path::new("src/lib.rs"), rules, &[]).errors
}

#[test]
fn nineteen_rules_become_one_and_find_the_same_places() {
    let f = app_axe();
    let one = places(&judge(&f, "app-axe", &one_rule())).expect("места разбираются");
    let nineteen = places(&judge(&f, "app-axe", &nineteen_rules())).expect("места разбираются");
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
    let f = app_axe();
    let rules = nineteen_rules();
    assert_eq!(rules.len(), 19);
    for rule in &rules {
        let errors = judge(&f, "app-axe", std::slice::from_ref(rule));
        assert!(!errors.is_empty(), "{} finds nothing", rule.id);
    }
}

#[test]
fn the_single_rule_names_its_nineteen_alternatives_in_the_canonical_text() {
    let f = app_axe();
    let errors = judge(&f, "app-axe", &one_rule());
    let head = format!(
        "src/idents.rs: r-layering: pattern `{}` forbidden at lines 1, 2, 3",
        variants().join(" | ")
    );
    assert!(
        errors.iter().any(|e| e.starts_with(&head)),
        "{errors:#?}\nwanted {head}"
    );
}

/// Правило действует в `app-axe`, и только там: в другом члене оба вида правил молчат.
#[test]
fn both_forms_stay_inside_their_member() {
    let f = app_axe();
    assert!(judge(&f, "engine-g", &one_rule()).is_empty());
    assert!(judge(&f, "engine-g", &nineteen_rules()).is_empty());
}

/// Сокращение отчёта `pilot_a::SysIndex|ItemDef|FieldDef` как шаблон — три варианта,
/// два из которых без пути: он ловит голый `ItemDef` (`other::ItemDef` в `idents.rs`), которого
/// прежний гейт не ловил. Группа в языке не нужна и не существует; пишут три полных варианта.
#[test]
fn the_grouped_shorthand_of_the_report_row_is_not_the_pattern() {
    let f = app_axe();
    let shorthand = [rule("r-shorthand", "pilot_a::SysIndex|ItemDef|FieldDef")];
    let found = places(&judge(&f, "app-axe", &shorthand)).expect("места разбираются");
    assert!(
        found.contains(&("src/idents.rs".to_owned(), 5)),
        "the bare ItemDef is caught: {found:?}"
    );
    let full = [rule(
        "r-full",
        "pilot_a::SysIndex | pilot_a::ItemDef | pilot_a::FieldDef",
    )];
    let found = places(&judge(&f, "app-axe", &full)).expect("места разбираются");
    assert!(
        !found.contains(&("src/idents.rs".to_owned(), 5)),
        "the full form does not catch it: {found:?}"
    );
}

/// Та же строка, скопированная вместе с `\` ячейки Markdown, — три знака кода `|`: шаблон ловит
/// только код `pilot_a::SysIndex | ItemDef | FieldDef`, то есть почти никогда ничего.
#[test]
fn the_cell_escape_copied_into_a_pattern_is_a_code_sign_and_catches_almost_nothing() {
    let f = app_axe();
    let copied = [rule("r-copied", "pilot_a::SysIndex\\|ItemDef\\|FieldDef")];
    assert!(judge(&f, "app-axe", &copied).is_empty());
    f.file(
        "src/bits.rs",
        "pub const M: u8 = pilot_a::SysIndex | ItemDef | FieldDef;\n",
    );
    assert_eq!(
        places(&judge(&f, "app-axe", &copied)).expect("места разбираются"),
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
    with_module.push("pilot_a::new_module::".to_owned());
    with_module.push("pilot_a::NewType".to_owned());
    assert!(old.loosened_by(&measure(&with_module)).is_empty());
    let mut reversed = variants();
    reversed.reverse();
    assert!(old.loosened_by(&measure(&reversed)).is_empty());
    let mut without_query = variants();
    without_query.retain(|v| v != "pilot_a::query::");
    let knobs = old.loosened_by(&measure(&without_query));
    assert_eq!(knobs.len(), 1, "{knobs:?}");
    assert!(
        knobs[0]
            .detail
            .ends_with("; not caught by the new pattern: `pilot_a::query::`"),
        "{}",
        knobs[0].detail
    );
}
