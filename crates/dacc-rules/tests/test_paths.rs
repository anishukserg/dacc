//! Шаблоны тестовых путей правила на крейте-фикстуре с раскладкой пилота A (работа
//! w-rule-test-paths, ADR-2026-068): тестовые файлы там называются `tests_*.rs` и `test_*.rs`, а
//! тестовые модули лежат в каталогах `*_tests/`. Встроенная классификация (каталог `tests/`,
//! `tests.rs`, `*_tests.rs`) их не знает, поэтому тестовый предел, `TestLocality` и
//! `production_only` судят их как production. Поле правила `tests` добавляет шаблоны к встроенным.

use dacc_rules::{check_member, parse_rules, AllowEntry, Rule, Verdict, PROJECTION_HEADER};

#[path = "support/fixture.rs"]
mod fixture;
use fixture::Fixture;

const ACTION: &str = "fix the violation or record known debt";

/// Шаблоны раскладки пилота A.
const PILOT_A: &str = "**/tests_*.rs;**/test_*.rs;**/*_tests/**";

/// `n` функций по строке: ровно `n` production-строк.
fn body(n: usize) -> String {
    let mut out = String::new();
    for i in 0..n {
        out.extend(["pub fn f", &i.to_string(), "() {}\n"]);
    }
    out
}

/// Правила из строк проекции `dacc.rules`: так их читает макрос и калитка.
fn rules(lines: &[&str]) -> Result<Vec<Rule>, String> {
    let text = format!("{PROJECTION_HEADER}\n{}\n", lines.join("\n"));
    parse_rules(&text)
}

fn allow(rule: &str, path: &str, measure: usize) -> AllowEntry {
    AllowEntry {
        rule: rule.to_owned(),
        path: path.to_owned(),
        measure,
        discharge: "w-debt".to_owned(),
    }
}

fn judge(f: &Fixture, rules: &[Rule], allow: &[AllowEntry]) -> Verdict {
    check_member(
        Some("engine"),
        &f.0,
        std::path::Path::new("src/lib.rs"),
        rules,
        allow,
    )
}

/// Крейт с тремя тестовыми файлами раскладки пилота A; каждый больше производственного предела 5
/// и меньше тестового 30. В `tests_exec.rs` есть инлайновый тестовый модуль, в `test_util.rs` —
/// токен `Rc`.
fn pilot_a() -> Fixture {
    let f = Fixture::new();
    f.file("src/lib.rs", "mod engine;\nmod query;\nmod test_util;\n")
        .file(
            "src/query/tests_exec.rs",
            &format!(
                "{}#[cfg(test)]\nmod tests {{\n    fn t() {{}}\n}}\n",
                body(8)
            ),
        )
        .file(
            "src/test_util.rs",
            &format!("use std::rc::Rc;\n{}", body(8)),
        )
        .file("src/engine/stats_tests/part_01.rs", &body(8));
    f
}

/// Три правила раскладки с шаблонами пилота A: предел строк, тестовые модули и запрещённый токен
/// вне тестов.
fn layout_rules() -> Result<Vec<Rule>, String> {
    rules(&[
        &format!("r-lines\tfile-lines\tlimit=5,test_limit=30,tests={PILOT_A}"),
        &format!("r-locality\ttest-locality\ttests={PILOT_A}"),
        &format!(
            "r-rc\tforbidden-pattern\tpattern=Rc,scope=src/**,production_only=true,tests={PILOT_A}"
        ),
    ])
}

/// Атака: без `tests` тестовые файлы раскладки судятся как production.
#[test]
fn without_tests_the_pilot_a_layout_is_judged_as_production() {
    let f = pilot_a();
    let rules = rules(&[
        "r-lines\tfile-lines\tlimit=5,test_limit=30",
        "r-locality\ttest-locality",
        "r-rc\tforbidden-pattern\tpattern=Rc,scope=src/**,production_only=true",
    ])
    .expect("a valid projection");
    assert_eq!(
        judge(&f, &rules, &[]).errors,
        [
            format!("src/engine/stats_tests/part_01.rs: r-lines: 8 production lines, limit 5 — {ACTION}"),
            format!("src/query/tests_exec.rs: r-lines: 8 production lines, limit 5 — {ACTION}"),
            format!("src/query/tests_exec.rs: r-locality: 1 inline test module(s) in a production file — {ACTION}"),
            format!("src/test_util.rs: r-lines: 9 production lines, limit 5 — {ACTION}"),
            format!("src/test_util.rs: r-rc: pattern `Rc` forbidden at line 1 — {ACTION}"),
        ]
    );
}

/// С шаблонами пилота A те же файлы тестовые: предел тестовый, инлайновый модуль в тестовом файле
/// законен, токен в тестовом файле `production_only` не ищется.
#[test]
fn with_tests_the_pilot_a_layout_passes() {
    let f = pilot_a();
    let verdict = judge(&f, &layout_rules().expect("a valid projection"), &[]);
    assert!(verdict.is_ok(), "{:?}", verdict.errors);
}

/// Тестовый предел остаётся пределом: тестовый файл длиннее его по-прежнему нарушение, и мера в
/// сообщении — строки тестового файла.
#[test]
fn a_file_classified_by_tests_is_still_held_to_the_test_limit() {
    let f = pilot_a();
    f.file("src/query/tests_exec.rs", &body(31));
    let rules = rules(&[&format!(
        "r-lines\tfile-lines\tlimit=5,test_limit=30,tests={PILOT_A}"
    )])
    .expect("a valid projection");
    assert_eq!(
        judge(&f, &rules, &[]).errors,
        [format!(
            "src/query/tests_exec.rs: r-lines: 31 lines in a test file, test limit 30 — {ACTION}"
        )]
    );
}

/// Правило без поля ведёт себя как прежде: встроенные тестовые пути работают, прочее судится как
/// production, и пустой список `tests` — то же, что отсутствие поля.
#[test]
fn a_rule_without_the_field_behaves_as_before() {
    let f = pilot_a();
    f.file("tests/it.rs", &body(8))
        .file("src/query/helper_tests.rs", &body(8))
        .file("src/tests.rs", &body(8));
    let plain = rules(&["r-lines\tfile-lines\tlimit=5,test_limit=30"]).expect("a valid projection");
    let errors = judge(&f, &plain, &[]).errors;
    // Три файла встроенной классификации проходят по тестовому пределу, три файла пилота A — нет.
    assert_eq!(errors.len(), 3, "{errors:?}");
    assert!(errors
        .iter()
        .all(|e| e.contains("production lines, limit 5")));
}

/// Классификация — на правило: два правила с разными `tests` судят один и тот же файл по-разному.
#[test]
fn two_rules_with_different_tests_classify_the_same_file_differently() {
    let f = pilot_a();
    let rules = rules(&[
        "r-lines-exec\tfile-lines\tlimit=5,test_limit=30,tests=**/tests_*.rs",
        "r-lines-util\tfile-lines\tlimit=5,test_limit=30,tests=**/test_*.rs",
    ])
    .expect("a valid projection");
    let errors = judge(&f, &rules, &[]).errors;
    assert_eq!(
        errors,
        [
            format!("src/engine/stats_tests/part_01.rs: r-lines-exec: 8 production lines, limit 5 — {ACTION}"),
            format!("src/engine/stats_tests/part_01.rs: r-lines-util: 8 production lines, limit 5 — {ACTION}"),
            format!("src/query/tests_exec.rs: r-lines-util: 8 production lines, limit 5 — {ACTION}"),
            format!("src/test_util.rs: r-lines-exec: 9 production lines, limit 5 — {ACTION}"),
        ]
    );
}

/// Область шаблонов — путь от каталога члена: шаблон с каталогом не выбирает одноимённые файлы
/// в других каталогах.
#[test]
fn the_globs_are_paths_from_the_member_directory() {
    let f = pilot_a();
    let rules = rules(&["r-lines\tfile-lines\tlimit=5,test_limit=30,tests=src/query/tests_*.rs"])
        .expect("a valid projection");
    let errors = judge(&f, &rules, &[]).errors;
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors.iter().all(|e| !e.contains("tests_exec.rs")));
}

/// Запись `dacc.allow` на файл, который стал тестовым при `production_only`, — запись на файл,
/// которого правило не сканирует; без шаблонов тот же долг законен.
#[test]
fn an_allow_entry_for_a_file_that_became_a_test_file_is_refused() {
    let f = pilot_a();
    let entry = [allow("r-rc", "src/test_util.rs", 1)];
    let plain = rules(&["r-rc\tforbidden-pattern\tpattern=Rc,scope=src/**,production_only=true"])
        .expect("a valid projection");
    assert!(judge(&f, &plain, &entry).is_ok());
    let with = rules(&[&format!(
        "r-rc\tforbidden-pattern\tpattern=Rc,scope=src/**,production_only=true,tests={PILOT_A}"
    )])
    .expect("a valid projection");
    assert_eq!(
        judge(&f, &with, &entry).errors,
        ["src/test_util.rs: r-rc: allow entry names a file that is not among the scanned sources — remove the entry"]
    );
}

/// Счёт файлов правила для калитки идёт по классификации правила: файлы, ставшие тестовыми,
/// из счёта при `production_only` выпадают, а при пределе строк остаются.
#[test]
fn the_scanned_file_count_follows_the_classification_of_the_rule() {
    let f = pilot_a();
    let scoped = |tests: &str| {
        rules(&[
            &format!(
                "r-rc\tforbidden-pattern\tpattern=Rc,scope=src/**,production_only=true{tests}"
            ),
            &format!("r-lines\tfile-lines\tlimit=5,test_limit=30,scope=src/**{tests}"),
        ])
        .expect("a valid projection")
    };
    let plain = judge(&f, &scoped(""), &[]);
    assert_eq!(plain.scope_files.get("r-rc"), Some(&4));
    assert_eq!(plain.scope_files.get("r-lines"), Some(&4));
    let tests = judge(&f, &scoped(&format!(",tests={PILOT_A}")), &[]);
    assert_eq!(tests.scope_files.get("r-rc"), Some(&1));
    assert_eq!(tests.scope_files.get("r-lines"), Some(&4));
}

/// Правило, чьи шаблоны делают тестовым всё, при `production_only` не сканирует ничего.
#[test]
fn a_rule_whose_globs_make_every_file_a_test_file_scans_nothing() {
    let f = pilot_a();
    let rules =
        rules(&["r-rc\tforbidden-pattern\tpattern=Rc,scope=src/**,production_only=true,tests=**"])
            .expect("a valid projection");
    let verdict = judge(&f, &rules, &[]);
    assert!(verdict.is_ok(), "{:?}", verdict.errors);
    assert_eq!(verdict.scope_files.get("r-rc"), Some(&0));
}
