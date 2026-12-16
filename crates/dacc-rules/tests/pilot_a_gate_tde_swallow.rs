//! Гейт `tde_no_swallow_guard` пилота A на ограниченном разрыве шаблона (решение 70, работа
//! w-pattern-gap).
//!
//! Источник — раздел 7 отчёта пилота A, строка `| 20 | tde_no_swallow_guard`, и пункт X2
//! раздела 2 («шаблон лексем с ограниченным разрывом внутри одного оператора»), а также сам скрипт
//! `tde_no_swallow_guard.sh`. Условие гейта: за вызовом `load_guard_fail_closed()` в том
//! же операторе не должно идти `.ok()` — молчаливое понижение защиты данных на диске. Правило:
//! `load_guard_fail_closed ( ) ..64 . ok ( )`, `production_only`.
//!
//! **Почему N = 64.** Цепочка между вызовом и `.ok()` — адаптеры вроде `.map_err(..)`, и её длина —
//! токены `. map_err (` + тело замыкания + `)`. В настоящем дереве пилота A (замер 2026-11-02,
//! 1978 файлов `.rs` в `crates/`) 841 вызов `.map_err(..)`, тело замыкания: медиана 12 токенов, 95%
//! не больше 28, 99% не больше 39, самое длинное 62. Цепочка (тело и ещё 4 токена) умещается в N = 32
//! у 800 из 841 (95%), в N = 48 у 834 (99,2%), в N = 64 у 840 (99,9%). Ложных срабатываний при
//! N = 64 на настоящем дереве нет: 0 вхождений, как и у скрипта (10 строк с символом, 0 нарушений).
//! Взят верхний предел языка: гейт охраняет жёсткий пол (тихий переход на открытый текст), и лишнего
//! вреда от запаса нет — граница разрыва `;` и баланс скобок держат его в одном операторе.
//!
//! **Отличия от скрипта** (скрипт смотрит строку вызова и ещё четыре, до первого `;`, регулярным
//! выражением `\.ok\s*\(\s*\)`, и пропускает только пути с `/tests/` и строки-комментарии; тесты ниже
//! держат каждое отличие числами на фикстуре, скрипт ограниченно воспроизведён в `script_hits`):
//!
//! - правило видит цепочку в много строк (разрыв считается токенами, а не строками), скрипт — только
//!   пять строк;
//! - правило не видит `.ok()` в замыкании на другой глубине и в строке, скрипт видит их и в
//!   определении самой функции, если в первых строках тела есть `.ok()` (ложные срабатывания);
//! - правило не смотрит тестовые модули и файлы `*_tests.rs`, скрипт смотрит всё, кроме `/tests/`;
//! - оба слепы к `.ok()` после `;` внутри блока замыкания: разрыв, как и скрипт, кончается на `;`;
//! - цепочка длиннее 64 токенов правилу недоступна, скрипту — пока укладывается в пять строк;
//! - правило ищет вызов без аргументов (`load_guard_fail_closed ( )`), как сегодняшние три места
//!   вызова; скрипт — любой вызов.
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::indexing_slicing, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use dacc_rules::{MeasureBuf, Rule};

#[path = "support/fixture.rs"]
mod fixture;
#[path = "support/gates.rs"]
mod gates;
use fixture::Fixture;
use gates::{expect, judge, places, text};

const SYMBOL: &str = "load_guard_fail_closed";

/// Правило из строки отчёта: вызов без аргументов и `.ok()` в том же операторе, цепочка не длиннее 64.
fn swallow_rule() -> Rule {
    Rule::new(
        "r-disk-no-swallow",
        MeasureBuf::ForbiddenPattern {
            pattern: format!("{SYMBOL} ( ) ..64 . ok ( )"),
            scope: vec!["src/**".to_owned()],
            production_only: true,
        },
    )
}

/// Скрипт, воспроизведённый по тексту: строки, где он называет нарушение. Для каждой строки с символом
/// (кроме строк-комментариев) берёт её и четыре следующие, обрезает по первому `;` и ищет `.ok()`.
fn script_hits(source: &str) -> Vec<usize> {
    let lines: Vec<&str> = source.lines().collect();
    let has_ok = |stmt: &str| {
        stmt.match_indices(".ok").any(|(at, found)| {
            stmt.get(at + found.len()..)
                .and_then(|rest| rest.trim_start().strip_prefix('('))
                .is_some_and(|inner| inner.trim_start().starts_with(')'))
        })
    };
    (0..lines.len())
        .filter(|&at| lines[at].contains(SYMBOL) && !lines[at].trim_start().starts_with("//"))
        .filter(|&at| {
            let window = lines[at..lines.len().min(at + 5)].join(" ");
            has_ok(window.split(';').next().unwrap_or(""))
        })
        .map(|at| at + 1)
        .collect()
}

/// Места правила в файле фикстуры.
fn rule_lines(path: &str, files: &[(&str, &str)]) -> Result<Vec<usize>, String> {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! The engine.\n");
    for (name, body) in files {
        f.file(name, body);
    }
    let found = places(&judge(&f, "engine-g", &[swallow_rule()], &[]))?;
    Ok(found
        .into_iter()
        .filter(|(file, _)| file == path)
        .map(|(_, line)| line)
        .collect())
}

// ---------------------------------------------------------------------------------------------
// положительные контроли: цепочки, которые гейт обязан назвать
// ---------------------------------------------------------------------------------------------

/// Проглатывание в четырёх формах: `.ok().flatten()` (цепочка 0), `.map_err(..).ok()` в строку, то же с
/// блоком в замыкании и многострочное с `io::Error::new` в замыкании. Размеры цепочек: 0, 11, 17, 29.
fn swallows() -> String {
    text(&[
        "pub fn a() {",
        "    let p = crate::security::disk::load_guard_fail_closed().ok().flatten();",
        "    let q = load_guard_fail_closed().map_err(|e| log(e)).ok();",
        "    let r = crate::security::disk::load_guard_fail_closed()",
        "        .map_err(|e| {",
        "            log::warn!(\"{e}\")",
        "        })",
        "        .ok();",
        "    let s = load_guard_fail_closed()",
        "        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))",
        "        .ok()",
        "        .flatten();",
        "}",
    ])
}

#[test]
fn the_gate_names_every_swallow_form_at_the_line_of_the_call() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! The engine.\n");
    f.file("src/swallows.rs", &swallows());
    let errors = judge(&f, "engine-g", &[swallow_rule()], &[]);
    assert_eq!(
        places(&errors).expect("места разбираются"),
        expect(&[("src/swallows.rs", &[2, 3, 4, 9])]),
        "{errors:#?}"
    );
    // Сообщение называет шаблон в каноническом виде.
    assert!(
        errors[0].contains(
            "pattern `load_guard_fail_closed() ..64 .ok()` forbidden at lines 2, 3, 4, 9"
        ),
        "{errors:#?}"
    );
}

/// Край разрыва: цепочка ровно из 64 токенов видна, из 65 — нет. Файл не обязан компилироваться:
/// шаблон лексический.
#[test]
fn a_chain_of_sixty_four_tokens_is_found_and_one_more_is_not() {
    let chain = |tokens: usize| {
        let body = vec!["x"; tokens].join(" ");
        format!("fn a() {{ let p = {SYMBOL}() {body} .ok(); }}\n")
    };
    for (tokens, found) in [(0, true), (63, true), (64, true), (65, false), (200, false)] {
        let got =
            rule_lines("src/c.rs", &[("src/c.rs", &chain(tokens))]).expect("места разбираются");
        assert_eq!(got, if found { vec![1] } else { vec![] }, "{tokens} tokens");
    }
}

// ---------------------------------------------------------------------------------------------
// отрицательные контроли: то, что гейт обязан не трогать
// ---------------------------------------------------------------------------------------------

/// Формы потребителей, как их воспроизводят два синтетических файла-потребителя (`trail.rs`:
/// `.map(..)` оставляет `Result`; `registry.rs`: `match`), `?`, `.expect`, `.ok()` в другом операторе и
/// в замыкании, упоминания в комментарии, документации и строке, определение функции с `.ok()` в теле.
fn handled() -> String {
    text(&[
        "pub fn b() -> std::io::Result<()> {",
        "    let p = load_guard_fail_closed()?;",
        "    let q = match crate::security::disk::load_guard_fail_closed() {",
        "        Ok(profile) => profile.map(|p| *p.log_key()),",
        "        Err(e) => return Err(e),",
        "    };",
        "    let r = crate::security::disk::load_guard_fail_closed()",
        "        .map(|opt| opt.map(|profile| *profile.audit_key()));",
        "    let s = load_guard_fail_closed().expect(\"disk guard\");",
        "    let t = load_guard_fail_closed(); let u = other().ok();",
        "    let v = load_guard_fail_closed().map(|r| r.ok());",
        "    // load_guard_fail_closed().ok().flatten()",
        "    let w = \"load_guard_fail_closed().ok()\";",
        "    Ok(())",
        "}",
        "/// Docs: `load_guard_fail_closed().ok()` swallows the Err.",
        "pub fn load_guard_fail_closed() -> io::Result<Option<DiskGuard>> {",
        "    let key = std::env::var(\"KEY\").ok();",
        "    Ok(None)",
        "}",
    ])
}

#[test]
fn the_gate_leaves_the_handled_forms_the_comments_and_the_definition_alone() {
    assert_eq!(
        rule_lines("src/handled.rs", &[("src/handled.rs", &handled())]).expect("места разбираются"),
        []
    );
}

/// Контроль, что молчание не от слепоты: те же формы, что гейт не трогает, скрипт частично называет.
#[test]
fn the_script_names_a_closure_a_string_and_the_definition_that_the_gate_leaves_alone() {
    assert_eq!(script_hits(&handled()), [11, 13, 17]);
    // Положительные места фикстуры скрипт называет те же (там `.ok()` в пяти строках до `;`).
    assert_eq!(script_hits(&swallows()), [2, 3, 4, 9]);
}

// ---------------------------------------------------------------------------------------------
// отличия от скрипта
// ---------------------------------------------------------------------------------------------

/// Цепочка на семь строк: правило видит `.ok()` в 55 токенах, скрипт — только пять строк.
#[test]
fn the_gate_sees_a_long_chain_that_the_script_window_of_five_lines_misses() {
    let long = text(&[
        "pub fn c() {",
        "    let p = load_guard_fail_closed()",
        "        .map_err(|e| a(e))",
        "        .map_err(|e| b(e))",
        "        .map_err(|e| c(e))",
        "        .map_err(|e| d(e))",
        "        .map_err(|e| e2(e))",
        "        .ok();",
        "}",
    ]);
    assert_eq!(
        rule_lines("src/long.rs", &[("src/long.rs", &long)]).expect("места разбираются"),
        [2]
    );
    assert_eq!(script_hits(&long), Vec::<usize>::new());
}

/// Оба слепы к `.ok()` после `;` внутри блока замыкания: разрыв, как и скрипт, кончается на `;`.
#[test]
fn both_are_blind_to_an_ok_after_a_semicolon_inside_a_closure_block() {
    let hidden = text(&[
        "pub fn d() {",
        "    let p = load_guard_fail_closed().map_err(|e| { log(e); e }).ok();",
        "}",
    ]);
    assert_eq!(
        rule_lines("src/hidden.rs", &[("src/hidden.rs", &hidden)]).expect("места разбираются"),
        []
    );
    assert_eq!(script_hits(&hidden), Vec::<usize>::new());
}

/// Тестовые модули и файлы `*_tests.rs` гейт не смотрит (`production_only`), скрипт смотрит всё, кроме
/// каталога `/tests/`, который не смотрят оба.
#[test]
fn test_code_is_outside_the_gate_and_inside_the_script_except_the_tests_directory() {
    let inline = text(&[
        "pub fn before() { load_guard_fail_closed().ok(); }",
        "#[cfg(test)]",
        "mod tests {",
        "    fn t() { load_guard_fail_closed().ok(); }",
        "}",
        "pub fn after() { load_guard_fail_closed().ok(); }",
    ]);
    let body = "fn t() { load_guard_fail_closed().ok(); }\n";
    let f = Fixture::new();
    f.file("src/lib.rs", "//! The engine.\n");
    f.file("src/inline.rs", &inline);
    f.file("src/swallow_tests.rs", body);
    f.file("src/tests.rs", body);
    f.file("tests/it.rs", body);
    let found = places(&judge(&f, "engine-g", &[swallow_rule()], &[])).expect("места разбираются");
    assert_eq!(found, expect(&[("src/inline.rs", &[1, 6])]));
    // Скрипт называет и строку 4 в тестовом модуле, и `*_tests.rs`; `/tests/` отсекает путь.
    assert_eq!(script_hits(&inline), [1, 4, 6]);
    assert_eq!(script_hits(body), [1]);
}

/// Вызов с аргументами правило не ищет: сегодняшние три места вызова без аргументов. Скрипт ловит любой.
#[test]
fn a_call_with_arguments_is_outside_the_pattern_and_inside_the_script() {
    let args = "fn e() { let p = load_guard_fail_closed(key).ok(); }\n";
    assert_eq!(
        rule_lines("src/args.rs", &[("src/args.rs", args)]).expect("места разбираются"),
        []
    );
    assert_eq!(script_hits(args), [1]);
}

/// Известный долг: единица на файл со вхождением, как у остальных правил; лишнее вхождение — ошибка.
#[test]
fn known_debt_counts_swallows_per_file_with_the_strict_ratchet() {
    use dacc_rules::AllowEntry;
    let f = Fixture::new();
    f.file("src/lib.rs", "//! The engine.\n");
    f.file("src/swallows.rs", &swallows());
    let debt = |count| {
        [AllowEntry {
            rule: "r-disk-no-swallow".to_owned(),
            path: "src/swallows.rs".to_owned(),
            measure: count,
            discharge: "w-disk-propagate".to_owned(),
        }]
    };
    assert!(judge(&f, "engine-g", &[swallow_rule()], &debt(4)).is_empty());
    assert_eq!(judge(&f, "engine-g", &[swallow_rule()], &debt(3)).len(), 1);
    assert_eq!(judge(&f, "engine-g", &[swallow_rule()], &debt(5)).len(), 1);
}
