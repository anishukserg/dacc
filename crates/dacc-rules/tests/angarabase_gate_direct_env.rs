//! Гейт `direct_env_guard` AngaraBase и общее описание трёх гейтов на атоме шаблона (решение 70, работа
//! w-pattern-string-literal). Два других гейта: `angarabase_gate_dialect.rs`, `angarabase_gate_pg_leak.rs`.
//!
//! Источник — раздел 7 PILOT-REPORT.md пилота и пункт X1 раздела 2 («атом шаблона над содержимым
//! строкового литерала: точное значение или начало, при желании без учёта регистра»), строки таблицы
//! `| 24 | direct_env_guard`, `| 121 | dialect_governance`, `| 105 | pg_leak_deny` и сами скрипты
//! `tools/lint/direct_env_guard.py`, `dialect_governance.sh`, `pg_leak_deny.sh`. Для каждого гейта
//! правило записано так, как его написал бы проект, а фикстура держит положительные контроли (места,
//! которые гейт обязан назвать) и отрицательные (места, которые он обязан не трогать).
//!
//! Правило не повторяет скрипт: шаблон лексический и видит значение целого литерала, скрипт ищет
//! регулярным выражением по тексту. Отличия названы в тестах `*_differs_*` и в комментариях ниже:
//!
//! - **direct_env_guard**: правило ловит и сырую строку `r"ANGARABASE_X"`, и значение с маленькими
//!   буквами, и `format!("ANGARABASE_{}", n)` — любой литерал, начинающийся с `ANGARABASE_` после `(`
//!   или `,`; скрипт ждёт ровно ключ `ANGARABASE_[A-Z0-9_]+` в простых кавычках. Зато правило видит
//!   production-код после тестового модуля, а скрипт обрезает файл на первом `#[cfg(test)]`. Строка
//!   вхождения — строка первого токена шаблона, то есть скобки или запятой, а не ключа.
//! - **dialect_governance**: правило ловит литерал, равный имени переменной, везде, где его видит
//!   обход крейта (`src/`, `tests/`, `benches/`, `examples/`, `build.rs`); скрипт ищет подстроку во
//!   всех файлах `crates/`, в том числе в комментариях, документации, манифестах и в длинных
//!   строках (`"…_PROFILE_V2"`, `"export …=1"`). Это слабее по охвату и точнее по смыслу: упоминание
//!   в прозе нарушением не считается.
//! - **pg_leak_deny**: из шести проверок скрипта литерал нужен одной — третьей (`pg_catalog.` в
//!   строках SQL); остальные — идентификаторы и пути, их шаблон выражал и раньше. Атом по началу
//!   ловит строку, которая начинается с `pg_catalog.`, но не `SELECT … FROM pg_catalog.x`:
//!   начала в таком литерале нет, а атома «содержит» язык не знает. Скрипт ловит оба вида и ещё
//!   `pg_catalog.` в коде и в хвостовых комментариях строки.

use dacc_rules::{AllowEntry, MeasureBuf, Rule};

#[path = "support/fixture.rs"]
mod fixture;
#[path = "support/gates.rs"]
mod gates;
use fixture::Fixture;
use gates::{expect, judge, places, text};

// ---------------------------------------------------------------------------------------------
// direct_env_guard (строка 24): литерал с началом `ANGARABASE_` в позиции аргумента вызова
// ---------------------------------------------------------------------------------------------

/// Правило из строки отчёта: после `(` или после `,` литерал, начинающийся с `ANGARABASE_`;
/// `production_only`. Список разрешённых путей скрипта (37 масок) — исключения области; тестовые
/// пути скрипта (`skip_test_path`: `test_support/`, `test_*.rs`, `*_test.rs` и прочие) — поле
/// `tests` правила вдобавок к встроенным.
fn direct_env_rule() -> Rule {
    Rule::new(
        "r-direct-env",
        MeasureBuf::ForbiddenPattern {
            pattern: r#"( "ANGARABASE_"* | , "ANGARABASE_"*"#.to_owned(),
            scope: [
                "src/**",
                "!src/settings.rs",
                "!src/settings/**",
                "!src/sql_execution_mode.rs",
            ]
            .map(str::to_owned)
            .to_vec(),
            production_only: true,
        },
    )
    .with_members(&["engine-sql"])
    .with_tests(&[
        "**/test_support/**",
        "**/test_util/**",
        "**/*_tests/**",
        "**/test.rs",
        "**/*_test.rs",
        "**/test_*.rs",
        "**/tests_*.rs",
    ])
}

/// Чтения ключа: шесть положительных контролей разных форм и один «не чтение», который ловят и
/// скрипт, и правило (литерал после запятой в массиве).
const READS: &str = "pub fn reads() {\n\
    let _ = std::env::var(\"ANGARABASE_HEAVY_TMP\");\n\
    let _ = truthy_env(\"ANGARABASE_FLAG\");\n\
    let _ = bootstrap_env_u64_v0(\"ANGARABASE_LIMIT\", 5);\n\
    set_var(\"HOME\", \"x\");\n\
    take(1, \"ANGARABASE_SECOND\");\n\
    let _ = env!(\"ANGARABASE_BUILD_VERSION\");\n\
    let _ = std::env::var(\n\
        \"ANGARABASE_MULTILINE\",\n\
    );\n\
    let _ = std::env::var(\"ANGARABASE_A\").or_else(|_| std::env::var(\"ANGARABASE_B\"));\n\
    let _ = &[\"x\", \"ANGARABASE_ARRAY_SECOND\"];\n\
}\n";

/// То, что правило ловит, а скрипт нет.
const DIFFERS: &str = "pub fn differs(n: u32) {\n\
    let _ = std::env::var(r\"ANGARABASE_RAW\");\n\
    let _ = std::env::var(\"ANGARABASE_lower_case\");\n\
    let _ = format!(\"ANGARABASE_{}\", n);\n\
    let _ = std::env::var(\"ANGARABASE_\");\n\
}\n";

/// Отрицательные контроли: ни правило, ни скрипт не ловят.
fn clean() -> String {
    text(&[
        "//! std::env::var(\"ANGARABASE_IN_DOC\")",
        "pub const KEY: &str = \"ANGARABASE_CONST\";",
        "pub const KEYS: [&str; 1] = [\"ANGARABASE_ARRAY\"];",
        "// std::env::var(\"ANGARABASE_IN_COMMENT\")",
        "pub fn g(k: &str) -> bool {",
        "    let _ = std::env::var(\"ANGARABASE\");",
        "    let _ = std::env::var(\"OTHER_ANGARABASE_X\");",
        "    let _ = std::env::var(\"angarabase_lower\");",
        "    let _ = std::env::var(b\"ANGARABASE_BYTES\");",
        "    let _ = std::env::var('A');",
        "    match k { \"ANGARABASE_ARM\" => true, _ => false }",
        "}",
    ])
}

/// Production-код до и после тестового модуля: скрипт видит первый, правило — оба.
const AFTER_TESTS: &str = "pub fn before() { std::env::var(\"ANGARABASE_BEFORE\"); }\n\
#[cfg(test)]\n\
mod tests {\n\
    fn t() { std::env::var(\"ANGARABASE_IN_TEST\"); }\n\
}\n\
pub fn after() { std::env::var(\"ANGARABASE_AFTER\"); }\n";

fn engine_sql_env() -> Fixture {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! The engine.\n");
    f.file("src/reads.rs", READS);
    f.file("src/differs.rs", DIFFERS);
    f.file("src/clean.rs", &clean());
    f.file("src/tail.rs", AFTER_TESTS);
    // Не судятся: допустимые пути скрипта, тестовые файлы и каталог вне области.
    for (path, body) in [
        (
            "src/settings.rs",
            "pub fn s() { std::env::var(\"ANGARABASE_SETTINGS\"); }\n",
        ),
        (
            "src/settings/mod.rs",
            "pub fn s() { std::env::var(\"ANGARABASE_SETTINGS_MOD\"); }\n",
        ),
        (
            "src/sql_execution_mode.rs",
            "pub fn m() { std::env::var(\"ANGARABASE_MODE\"); }\n",
        ),
        (
            "src/tests.rs",
            "fn t() { std::env::var(\"ANGARABASE_TEST_FILE\"); }\n",
        ),
        (
            "src/reads_tests.rs",
            "fn t() { std::env::var(\"ANGARABASE_TESTS_SUFFIX\"); }\n",
        ),
        (
            "src/test_support/mod.rs",
            "pub fn s() { std::env::var(\"ANGARABASE_SUPPORT\"); }\n",
        ),
        (
            "src/test_env.rs",
            "pub fn s() { std::env::var(\"ANGARABASE_TEST_PREFIX\"); }\n",
        ),
        (
            "src/probe_test.rs",
            "pub fn s() { std::env::var(\"ANGARABASE_TEST_SUFFIX\"); }\n",
        ),
        (
            "tests/it.rs",
            "fn it() { std::env::var(\"ANGARABASE_IT\"); }\n",
        ),
    ] {
        f.file(path, body);
    }
    f
}

/// Места, которые правило обязано назвать: положительные контроли `reads.rs` (по одному на строку
/// первого токена шаблона — скобки или запятой) и production-код по обе стороны тестового модуля.
fn direct_env_expected() -> Vec<(String, usize)> {
    expect(&[
        // 2: var(, 3: truthy_env(, 4: bootstrap_env_u64_v0(, 6: `, "ANGARABASE_SECOND"`, 7: env!(,
        // 8: var( с ключом на следующей строке, 11 дважды: два вызова, 12: `, "ANGARABASE_ARRAY_SECOND"`.
        ("src/reads.rs", &[2, 3, 4, 6, 7, 8, 11, 11, 12]),
        // Сырая строка, значение с маленькими буквами, `format!`, голый префикс.
        ("src/differs.rs", &[2, 3, 4, 5]),
        // Production-код до тестового модуля и после него.
        ("src/tail.rs", &[1, 6]),
    ])
}

#[test]
fn direct_env_guard_names_every_call_argument_literal_with_the_prefix() {
    let f = engine_sql_env();
    let errors = judge(&f, "engine-sql", &[direct_env_rule()], &[]);
    assert_eq!(places(&errors), direct_env_expected(), "{errors:#?}");
    // Сообщение называет шаблон в каноническом виде: два варианта, оба с атомом по началу.
    assert!(
        errors
            .iter()
            .all(|e| e.contains(r#"pattern `("ANGARABASE_"* | ,"ANGARABASE_"*`"#)),
        "{errors:#?}"
    );
}

/// Отрицательные контроли поимённо: каждый файл, который правило обязано не трогать, есть среди
/// просмотренных (или вне области) и не назван в ошибках.
#[test]
fn direct_env_guard_leaves_the_clean_files_the_allowlist_and_the_test_files_alone() {
    let f = engine_sql_env();
    let errors = judge(&f, "engine-sql", &[direct_env_rule()], &[]);
    let named: Vec<&str> = errors
        .iter()
        .map(|e| e.split(": ").next().expect("a path"))
        .collect();
    for untouched in [
        "src/clean.rs",
        "src/settings.rs",
        "src/settings/mod.rs",
        "src/sql_execution_mode.rs",
        "src/tests.rs",
        "src/reads_tests.rs",
        "src/test_support/mod.rs",
        "src/test_env.rs",
        "src/probe_test.rs",
        "tests/it.rs",
    ] {
        assert!(
            !named.contains(&untouched),
            "{untouched} is named: {errors:#?}"
        );
    }
    // Контроль, что молчание не от слепоты: те же файлы без исключений и без тестовых путей ловятся.
    let blind_spots = Rule::new(
        "r-direct-env",
        MeasureBuf::ForbiddenPattern {
            pattern: r#"( "ANGARABASE_"* | , "ANGARABASE_"*"#.to_owned(),
            scope: vec!["src/**".to_owned()],
            production_only: false,
        },
    );
    let wide = places(&judge(&f, "engine-sql", &[blind_spots], &[]));
    for file in [
        "src/settings.rs",
        "src/settings/mod.rs",
        "src/sql_execution_mode.rs",
        "src/tests.rs",
        "src/reads_tests.rs",
        "src/test_support/mod.rs",
        "src/test_env.rs",
        "src/probe_test.rs",
    ] {
        assert!(
            wide.iter().any(|(path, _)| path == file),
            "{file} is not seen: {wide:?}"
        );
    }
    assert!(!wide.iter().any(|(path, _)| path == "src/clean.rs"));
}

/// Правило действует в `engine-sql`, и только там.
#[test]
fn direct_env_guard_stays_inside_its_member() {
    let f = engine_sql_env();
    assert!(judge(&f, "angarabase", &[direct_env_rule()], &[]).is_empty());
}

/// Базовый список скрипта (`path|key`, 211 строк) — известный долг правила: по файлу число
/// вхождений. Равное число проходит, лишнее вхождение и устаревшая запись — ошибки.
#[test]
fn direct_env_guard_baseline_maps_to_known_debt_per_file() {
    let f = engine_sql_env();
    let debt = |reads: usize| {
        [
            ("src/reads.rs", reads),
            ("src/differs.rs", 4),
            ("src/tail.rs", 2),
        ]
        .map(|(path, count)| AllowEntry {
            rule: "r-direct-env".to_owned(),
            path: path.to_owned(),
            measure: count,
            discharge: "w-env-settings".to_owned(),
        })
        .to_vec()
    };
    let rules = [direct_env_rule()];
    assert!(judge(&f, "engine-sql", &rules, &debt(9)).is_empty());
    let grown = judge(&f, "engine-sql", &rules, &debt(8));
    assert_eq!(grown.len(), 1, "{grown:#?}");
    assert!(grown[0].starts_with("src/reads.rs"), "{grown:#?}");
    let stale = judge(&f, "engine-sql", &rules, &debt(10));
    assert_eq!(stale.len(), 1, "{stale:#?}");
    assert!(stale[0].starts_with("src/reads.rs"), "{stale:#?}");
}

/// Форма, которой нет у скрипта: правило ловит то, что скрипт пропускает (сырая строка, маленькие
/// буквы, `format!`, голый префикс, код после тестового модуля), — тест держит отличие, а не прячет.
#[test]
fn direct_env_guard_differs_from_the_script_on_five_forms() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! The engine.\n");
    f.file("src/differs.rs", DIFFERS);
    f.file("src/tail.rs", AFTER_TESTS);
    let found = places(&judge(&f, "engine-sql", &[direct_env_rule()], &[]));
    assert_eq!(
        found,
        expect(&[("src/differs.rs", &[2, 3, 4, 5]), ("src/tail.rs", &[1, 6])])
    );
}
