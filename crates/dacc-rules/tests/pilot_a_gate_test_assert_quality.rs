//! Гейт `test_assert_quality` пилота A на ограниченном разрыве шаблона (решение 70, работа
//! w-pattern-gap).
//!
//! Источник — раздел 7 отчёта пилота A, строка `| 141 | test_assert_quality`, пункт X2 раздела 2
//! (`assert ! ( <разрыв> . is_ok ( ) ) ;`) и сам скрипт `test_assert_quality.sh`. Условие
//! гейта: `assert!(<выражение>.is_ok());` без сообщения и без содержания — зелёный при любом значении.
//! Правило: шесть вариантов `assert ! ( ..32 . is_ok ( ) ) ;` для `assert`/`debug_assert` и `is_ok`,
//! `is_some`, `is_err`, без `production_only`: гейт смотрит и тесты. Исключение скрипта
//! `// test-quality-ok: <причина>` в строке — мера `MarkerNear` с той же строкой (`window = 0`).
//!
//! **Почему N = 32.** Выражение между `assert!(` и `.is_ok()` в настоящем дереве пилота A (замер
//! 2026-11-02, 1978 файлов `.rs`): 245 вхождений в 90 файлах, разрыв — медиана 5 токенов, 95% не
//! больше 14, 99% не больше 20, самый длинный 25. N = 24 берёт 243 из 245, N = 32 и любой выше — все
//! 245. Взято 32: запас в 7 токенов над самым длинным, а число вхождений при N = 64 то же самое, так
//! что больший запас ничего не добавляет.
//!
//! **Отличия от скрипта** (скрипт читает добавленные строки `git diff`, по одной, и берёт только те, что
//! начинаются с `assert!` или `debug_assert!` после отбрасывания `//`-хвоста, без `test-quality-ok`;
//! скрипт воспроизведён по тексту в `script_hits`, и каждое отличие держит тест на фикстуре):
//!
//! - **область**: скрипт смотрит добавленные строки, правило — всё дерево, и существующие слабые
//!   проверки становятся известным долгом по файлам (настоящее дерево: 245 вхождений в 90 файлах, из
//!   них 3 с `test-quality-ok`; скрипт по тексту всего дерева — 228 строк в 86 файлах и 3 с пометкой);
//! - **многострочные проверки** (`assert!(\n    call()\n        .is_ok()\n);`): скрипт не видит —
//!   известный пробел в его шапке, — правило видит (в настоящем дереве 14 из 245);
//! - **не в начале строки** (`if ok { assert!(r.is_ok()); }`, `x => assert!(..)`): скрипт требует,
//!   чтобы строка начиналась с `assert!`, правило — нет;
//! - **`;` в выражении** (`assert!(run(|| { step(); 1 }).is_ok());`): скрипт ловит, у правила разрыв
//!   кончается на `;`, оно слепо;
//! - **строки**: строка, которая сама похожа на проверку, внутри многострочного строкового литерала —
//!   скрипт называет, правило нет: строка не токены кода;
//! - **пометка**: `ForbiddenPattern` пометку не знает; исключение — `MarkerNear` с окном 0;
//! - **длинное выражение**: больше 32 токенов правило не берёт, скрипт берёт любую длину.
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use dacc_rules::{AllowEntry, MeasureBuf, Rule};

#[path = "support/fixture.rs"]
mod fixture;
#[path = "support/gates.rs"]
mod gates;
use fixture::Fixture;
use gates::{judge, places, text};

const MARKER: &str = "test-quality-ok";

/// Шесть вариантов правила: `assert`/`debug_assert` и `is_ok`/`is_some`/`is_err`.
fn weak_pattern() -> String {
    let variants: Vec<String> = ["assert", "debug_assert"]
        .iter()
        .flat_map(|name| {
            ["is_ok", "is_some", "is_err"]
                .map(|method| format!("{name} ! ( ..32 . {method} ( ) ) ;"))
        })
        .collect();
    variants.join(" | ")
}

fn weak_rule() -> Rule {
    Rule::new(
        "r-weak-assert",
        MeasureBuf::ForbiddenPattern {
            pattern: weak_pattern(),
            scope: vec!["**".to_owned()],
            production_only: false,
        },
    )
}

/// Исключение скрипта: пометка в той же строке. `window = 0` — только строки самого вхождения.
fn marked_rule() -> Rule {
    Rule::new(
        "r-weak-assert",
        MeasureBuf::MarkerNear {
            pattern: weak_pattern(),
            marker: MARKER.to_owned(),
            window: 0,
            scope: vec!["**".to_owned()],
            production_only: false,
        },
    )
}

/// После `.is_ok`, `.is_some` или `.is_err` (текст `tail` за именем метода): `()`, затем `)` и `;`.
fn closes_assert(tail: &str) -> bool {
    tail.trim_start()
        .strip_prefix('(')
        .and_then(|tail| tail.trim_start().strip_prefix(')'))
        .and_then(|tail| tail.trim_start().strip_prefix(')'))
        .is_some_and(|after| after.trim_start().starts_with(';'))
}

/// В коде строки после первой `(` есть слабая проверка: `.is_ok()`, `.is_some()` или `.is_err()`
/// сразу перед `)` и `;`.
fn is_weak(code: &str) -> bool {
    let Some((_, rest)) = code.split_once('(') else {
        return false;
    };
    ["is_ok", "is_some", "is_err"].iter().any(|method| {
        rest.match_indices(&format!(".{method}"))
            .any(|(at, found)| rest.get(at + found.len()..).is_some_and(closes_assert))
    })
}

/// Скрипт, воспроизведённый по тексту: строки, которые он назвал бы в добавленном diff. Для каждой
/// строки отбрасывает хвост с `//`, требует начала с `assert!` или `debug_assert!`, ищет
/// `.is_ok()`, `.is_some()` или `.is_err()` сразу перед `)` и `;`, пропускает строки с пометкой.
fn script_hits(source: &str) -> Vec<usize> {
    source
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            let code = line.split("//").next().unwrap_or("");
            let start = code.trim_start();
            (start.starts_with("assert!") || start.starts_with("debug_assert!"))
                && is_weak(code)
                && !line.contains(MARKER)
        })
        .map(|(at, _)| at + 1)
        .collect()
}

fn rule_places(rule: &Rule, body: &str) -> Result<Vec<usize>, String> {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! The engine.\n");
    f.file("src/t.rs", body);
    let found = places(&judge(&f, "pilot-a", std::slice::from_ref(rule), &[]))?;
    Ok(found.into_iter().map(|(_, line)| line).collect())
}

// ---------------------------------------------------------------------------------------------
// положительные контроли: слабые проверки, которые гейт обязан назвать
// ---------------------------------------------------------------------------------------------

/// Строки 2–8 — формы в одну строку (три метода, `debug_assert`, вызов с аргументами и запятой,
/// отрицание, индекс и вызовы); 9–13 — оператор на пяти строках; 14 — пробелы вокруг скобок.
const WEAK: &[&str] = &[
    "fn t() {",
    "    assert!(result.is_ok());",
    "    assert!(opt.is_some());",
    "    assert!(result.is_err());",
    "    debug_assert!(self.check().is_ok());",
    "    assert!(foo(a, b).is_ok());",
    "    assert!(!x.is_some());",
    "    assert!(a.b.c(d)[1].is_some());",
    "    assert!(",
    "        call(a)",
    "            .await",
    "            .is_ok()",
    "    );",
    "    assert!(result . is_ok( ) ) ;",
    "}",
];

#[test]
fn the_gate_names_every_weak_assert_with_the_line_where_the_statement_starts() {
    assert_eq!(
        rule_places(&weak_rule(), &text(WEAK)).expect("места разбираются"),
        [2, 3, 4, 5, 6, 7, 8, 9, 14]
    );
}

#[test]
fn the_message_names_the_six_alternatives_in_the_canonical_text() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! The engine.\n");
    f.file("src/t.rs", &text(WEAK));
    let errors = judge(&f, "pilot-a", &[weak_rule()], &[]);
    assert!(
        errors[0].contains("pattern `assert!( ..32 .is_ok()); | assert!( ..32 .is_some()); | assert!( ..32 .is_err());"),
        "{errors:#?}"
    );
    assert!(errors[0].contains("debug_assert!( ..32 .is_err());` forbidden at lines 2, 3, 4,"));
}

/// Край разрыва: выражение ровно из 32 токенов видно, из 33 — нет.
#[test]
fn an_expression_of_thirty_two_tokens_is_found_and_one_more_is_not() {
    let call = |tokens: usize| {
        format!(
            "fn t() {{ assert!({} .is_ok()); }}\n",
            vec!["x"; tokens].join(" ")
        )
    };
    for (tokens, found) in [(1, true), (31, true), (32, true), (33, false), (100, false)] {
        let got = rule_places(&weak_rule(), &call(tokens)).expect("места разбираются");
        assert_eq!(got, if found { vec![1] } else { vec![] }, "{tokens} tokens");
    }
}

// ---------------------------------------------------------------------------------------------
// отрицательные контроли
// ---------------------------------------------------------------------------------------------

const STRONG: &[&str] = &[
    "fn u() {",
    "    assert!(result.is_ok(), \"message\");",
    "    assert_eq!(got, want);",
    "    assert!(matches!(r, Ok(_)));",
    "    let ok = result.is_ok();",
    "    assert!(x > 1);",
    "    assert!(result.unwrap().is_empty());",
    "    assert!(result.is_ok_and(|v| v > 1));",
    "    // assert!(result.is_ok());",
    "    let s = \"assert!(result.is_ok());\";",
    "    assert!(a.is_ok() && b.is_ok(), \"both\");",
    "}",
];

#[test]
fn the_gate_leaves_assertions_with_content_comments_and_strings_alone() {
    assert_eq!(
        rule_places(&weak_rule(), &text(STRONG)).expect("места разбираются"),
        Vec::<usize>::new()
    );
    assert_eq!(script_hits(&text(STRONG)), Vec::<usize>::new());
}

/// Контроль, что молчание не от слепоты: слабые формы фикстуры скрипт называет те же, кроме
/// многострочной (строки 9–13), которой он не видит, и записи с пробелами вокруг точки (14): в его
/// регулярном выражении `\.is_ok` точка и имя вплотную, а токены пробелов не знают.
#[test]
fn the_script_names_the_one_line_forms_and_not_the_wrapped_or_the_spaced_statement() {
    assert_eq!(script_hits(&text(WEAK)), [2, 3, 4, 5, 6, 7, 8]);
}

// ---------------------------------------------------------------------------------------------
// отличия от скрипта
// ---------------------------------------------------------------------------------------------

/// Не в начале строки: правило видит, скрипт требует начала с `assert!`. Строка в литерале: наоборот.
#[test]
fn the_gate_sees_an_assert_inside_a_block_and_ignores_one_inside_a_string_literal() {
    let source = text(&[
        "fn a() {",
        "    if ready { assert!(r.is_ok()); }",
        "    match x { _ => { assert!(y.is_err()); } }",
        "    let a = 1; assert!(z.is_some());",
        "    let code = r#\"",
        "assert!(inner.is_ok());",
        "\"#;",
        "}",
    ]);
    assert_eq!(
        rule_places(&weak_rule(), &source).expect("места разбираются"),
        [2, 3, 4]
    );
    assert_eq!(script_hits(&source), [6]);
}

/// `;` в выражении: разрыв на нём кончается, правило слепо, скрипт ловит.
#[test]
fn a_semicolon_inside_the_expression_hides_the_assert_from_the_gate_not_from_the_script() {
    let source = text(&[
        "fn a() {",
        "    assert!(run(|| { step(); 1 }).is_ok());",
        "}",
    ]);
    assert_eq!(
        rule_places(&weak_rule(), &source).expect("места разбираются"),
        Vec::<usize>::new()
    );
    assert_eq!(script_hits(&source), [2]);
}

/// Пометка скрипта: `ForbiddenPattern` её не знает, `MarkerNear` с окном 0 принимает ту, что в строке.
#[test]
fn the_exemption_marker_is_a_marker_near_rule_on_the_same_line() {
    let source = text(&[
        "fn a(r: R) {",
        "    debug_assert!(self.check().is_ok()); // test-quality-ok: invariant guard",
        "    assert!(r.is_ok());",
        "    // test-quality-ok: the next line is not marked",
        "    assert!(r.is_some());",
        "    assert!(r.is_err()); /* test-quality-ok: block comment */",
        "}",
    ]);
    assert_eq!(
        rule_places(&weak_rule(), &source).expect("места разбираются"),
        [2, 3, 5, 6]
    );
    assert_eq!(script_hits(&source), [3, 5]);
    let f = Fixture::new();
    f.file("src/lib.rs", "//! The engine.\n");
    f.file("src/t.rs", &source);
    let errors = judge(&f, "pilot-a", &[marked_rule()], &[]);
    assert_eq!(errors.len(), 1, "{errors:#?}");
    assert!(
        errors[0].contains("without marker `test-quality-ok` within 0 lines at lines 3, 5 —"),
        "{errors:#?}"
    );
}

/// Область: известный долг по файлам вместо добавленных строк `git diff`. Число вхождений в файле —
/// запись; лишнее слабое утверждение — ошибка, исправленное без снятия записи — устаревшая запись.
#[test]
fn the_whole_tree_known_debt_replaces_the_diff_scope() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! The engine.\n");
    f.file("src/a.rs", &text(WEAK));
    f.file(
        "tests/b.rs",
        "fn t() { assert!(x.is_ok()); assert!(y.is_ok()); }\n",
    );
    let debt = |a: usize, b: usize| {
        [("src/a.rs", a), ("tests/b.rs", b)].map(|(path, measure)| AllowEntry {
            rule: "r-weak-assert".to_owned(),
            path: path.to_owned(),
            measure,
            discharge: "w-assert-content".to_owned(),
        })
    };
    assert!(judge(&f, "pilot-a", &[weak_rule()], &debt(9, 2)).is_empty());
    // Лишнее слабое утверждение в src/a.rs сверх записи.
    assert_eq!(judge(&f, "pilot-a", &[weak_rule()], &debt(8, 2)).len(), 1);
    // Запись выше числа: устаревшая запись.
    assert_eq!(judge(&f, "pilot-a", &[weak_rule()], &debt(9, 3)).len(), 1);
    // Тестовый каталог гейт смотрит: правило без `production_only`.
    let found = places(&judge(&f, "pilot-a", &[weak_rule()], &[])).expect("места разбираются");
    assert!(
        found.iter().any(|(path, _)| path == "tests/b.rs"),
        "{found:?}"
    );
    assert_eq!(
        found
            .iter()
            .filter(|(path, _)| path == "tests/b.rs")
            .count(),
        2
    );
}
