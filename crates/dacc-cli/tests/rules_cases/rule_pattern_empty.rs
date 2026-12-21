//! Мёртвый шаблон правила (работа w-scope-glob-empty): правило с областью `["src/**",
//! "src/ghost/**"]` сканирует файлы, пока выбирает хоть один шаблон, и общая проверка «область
//! пуста» молчит, а второй шаблон давно ничего не выбирает — опечатка, переименованный каталог,
//! пропавший закреплённый файл. Прежний скрипт пилота A отказывал именно на пропавшем
//! файле. Калитка считает каждый шаблон отдельно, складывает по членам и отказывает кодом
//! `rule-scope-empty`, называя шаблон; исключение, которое ничего не исключает, — тот же отказ.
#![expect(
    clippy::format_push_string,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]

use crate::common;

use common::{Run, TempRepo};

/// Корень члена с вызовом макроса; макрос объявлен тут же, чтобы член собирался.
const WITH_CALL: &str = "//! Member.\nmacro_rules! check_crate { () => {}; }\ncheck_crate!();\n";

/// Записи полей `members` и `tests` правила: `members` стоит после `known`, `tests` — после `members`.
fn tail(members: &[&str], tests: &[&str]) -> String {
    let quote = |items: &[&str]| -> String {
        items
            .iter()
            .map(|item| format!("{item:?}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut out = String::new();
    if !members.is_empty() {
        out.push_str(&format!("    members: &[{}],\n", quote(members)));
    }
    if !tests.is_empty() {
        out.push_str(&format!("    tests: &[{}],\n", quote(tests)));
    }
    out
}

/// Запись правила `ForbiddenPattern` с областью `scope`, членами `members` и тестовыми путями `tests`.
fn record_in(scope: &[&str], members: &[&str], tests: &[&str]) -> String {
    let globs: Vec<String> = scope.iter().map(|item| format!("{item:?}")).collect();
    format!(
        "dacc_work::rule!(\"r-env\",\n    origin: crate::adr::adr_2026_068,\n    \
         measure: dacc_rules::Measure::ForbiddenPattern {{\n        pattern: \"std::env::var\",\n        \
         scope: &[{}],\n        production_only: true,\n    }},\n    known: &[],\n{});\n",
        globs.join(", "),
        tail(members, tests)
    )
}

/// Запись правила `ForbiddenPattern` с областью `scope` и тестовыми путями `tests`.
fn record(scope: &[&str], tests: &[&str]) -> String {
    record_in(scope, &[], tests)
}

/// Запись правила `FileLines` без области: у него есть только тестовые пути `tests`.
fn lines_record(tests: &[&str]) -> String {
    format!(
        "dacc_work::rule!(\"r-env\",\n    origin: crate::adr::adr_2026_068,\n    \
         measure: dacc_rules::Measure::FileLines {{ limit: 1000, test_limit: 1000 }},\n    \
         known: &[],\n{});\n",
        tail(&[], tests)
    )
}

/// Два члена с вызовом макроса. У `alpha` — `src/query/exec.rs`, `src/gen/out.rs` и `tests/it.rs`;
/// файлы `extra` лежат у `beta` (путь от каталога члена).
fn repo(name: &str, record_text: &str, extra: &[&str]) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/journal/README.md", "журнал\n");
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    for member in ["alpha", "beta"] {
        repo.write(
            &format!("crates/{member}/Cargo.toml"),
            &format!("[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        repo.write(&format!("crates/{member}/src/lib.rs"), WITH_CALL);
    }
    for file in ["src/query/exec.rs", "src/gen/out.rs", "tests/it.rs"] {
        repo.write(&format!("crates/alpha/{file}"), "//! File.\nfn f() {}\n");
    }
    for file in extra {
        repo.write(&format!("crates/beta/{file}"), "//! File.\nfn g() {}\n");
    }
    repo.write("doc/rule/r-env.rs", record_text);
    // Команда проекта заменяет шаги cargo: сценарии ждут отказ на шаге `rules` либо проход мимо.
    repo.write("dacc.toml", "gate_command = \"true\"\n");
    for target in ["workspace", "rules"] {
        let emit = repo.tool(&["emit", target]);
        assert_eq!(emit.code, 0, "{}", emit.output());
    }
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): правило с областью"]);
    repo
}

/// Шаг `rules` отказал названным мёртвым шаблоном: строка перечня, вердикт и подсказка.
fn assert_dead(run: &Run, what: &str, target: &str) {
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: rules: ")
            && run.verdict().ends_with("[rule-scope-empty]"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains(&format!(
            "r-env: {what} matches no file {target} in any member — correct the pattern or remove it"
        )),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains(&format!(
            "fix: {what} of r-env matches no file {target}: correct the pattern or remove it\n"
        )),
        "{}",
        run.output()
    );
}

/// Шаг `rules` прошёл: каждый шаблон что-то выбирает.
fn assert_passes(run: &Run) {
    assert!(
        !run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("rule-scope-empty"), "{}", run.output());
}

/// Атака: второй шаблон области мёртв, первый жив. Раньше правило принималось молча.
#[test]
fn a_dead_pattern_beside_a_live_one_is_refused_and_named() {
    let repo = repo(
        "pattern-dead-include",
        &record(&["src/query/**", "src/ghost/**"], &[]),
        &[],
    );
    let run = repo.tool(&["gate"]);
    assert_dead(&run, "the scope pattern `src/ghost/**`", "the rule scans");
    // Живой шаблон не назван мёртвым.
    assert!(
        !run.stdout.contains("scope pattern `src/query/**`"),
        "{}",
        run.output()
    );
    // Тот же отказ называет и команда `rules`, и машинный вердикт несёт код.
    let rules = repo.tool(&["rules"]);
    assert_eq!(rules.code, 1, "{}", rules.output());
    assert!(
        rules.stdout.contains("`src/ghost/**`"),
        "{}",
        rules.output()
    );
    let json = repo.tool(&["gate", "--format", "json"]);
    assert!(
        json.stdout.contains("\"code\":\"rule-scope-empty\""),
        "{}",
        json.output()
    );
}

/// Контроль: оба шаблона выбирают файлы — калитка проходит шаг.
#[test]
fn a_scope_whose_patterns_all_select_files_passes() {
    let repo = repo(
        "pattern-all-live",
        &record(&["src/query/**", "src/gen/**"], &[]),
        &[],
    );
    assert_passes(&repo.tool(&["gate"]));
}

/// Шаблон живёт в сумме членов: он выбирает файл только у `beta`, и этого довольно.
#[test]
fn a_pattern_live_in_one_member_only_passes() {
    let scope = record(&["src/query/**", "src/other/**"], &[]);
    let one = repo("pattern-one-member", &scope, &["src/other/x.rs"]);
    assert_passes(&one.tool(&["gate"]));
    let none = repo("pattern-no-member", &scope, &[]);
    assert_dead(
        &none.tool(&["gate"]),
        "the scope pattern `src/other/**`",
        "the rule scans",
    );
}

/// Исключение, которое ничего не исключает, — тот же отказ; исключение, что убирает файл области,
/// живо.
#[test]
fn an_exclusion_that_excludes_nothing_is_refused() {
    let dead = repo(
        "pattern-dead-exclusion",
        &record(&["src/**", "!src/ghost/**"], &[]),
        &[],
    );
    assert_dead(
        &dead.tool(&["gate"]),
        "the exclusion `!src/ghost/**`",
        "the scope selects",
    );
    let live = repo(
        "pattern-live-exclusion",
        &record(&["src/**", "!src/gen/**"], &[]),
        &[],
    );
    assert_passes(&live.tool(&["gate"]));
}

/// Исключение, вычёркивающее файл, которого область и не выбирала, ничего не исключает.
#[test]
fn an_exclusion_of_a_file_outside_the_scope_is_refused() {
    let repo = repo(
        "pattern-exclusion-outside",
        &record(&["src/query/**", "!tests/**"], &[]),
        &[],
    );
    assert_dead(
        &repo.tool(&["gate"]),
        "the exclusion `!tests/**`",
        "the scope selects",
    );
}

/// Шаблон, чьи файлы вычеркнуло исключение, ничего не сканирует — мёртв, хотя называет файл.
#[test]
fn an_include_swallowed_by_an_exclusion_is_refused() {
    let repo = repo(
        "pattern-swallowed",
        &record(&["src/query/**", "src/gen/**", "!src/gen/**"], &[]),
        &[],
    );
    assert_dead(
        &repo.tool(&["gate"]),
        "the scope pattern `src/gen/**`",
        "the rule scans",
    );
}

/// Тестовый путь, не называющий ни одного файла, — мёртвый шаблон; живой рядом с ним — нет.
#[test]
fn a_dead_test_path_is_refused_and_a_live_one_passes() {
    let dead = repo(
        "pattern-dead-test-path",
        &record(&["src/**"], &["tests_*.rs", "tests/**"]),
        &[],
    );
    assert_dead(
        &dead.tool(&["gate"]),
        "the test path `tests_*.rs`",
        "the crate has",
    );
    let live = repo(
        "pattern-live-test-path",
        &record(&["src/**"], &["tests/**"]),
        &[],
    );
    assert_passes(&live.tool(&["gate"]));
}

/// Область, мёртвая целиком, по-прежнему называется одной строкой «область пуста» — не россыпью
/// строк по шаблонам.
#[test]
fn a_scope_dead_as_a_whole_is_not_repeated_per_pattern() {
    let repo = repo(
        "pattern-whole-dead",
        &record(&["src/qeury/**", "src/ghost/**"], &[]),
        &[],
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("the scope `src/qeury/**`, `src/ghost/**`"),
        "{}",
        run.output()
    );
    assert!(
        !run.stdout.contains("scope pattern"),
        "каждый шаблон назван отдельно, хотя область пуста целиком:\n{}",
        run.output()
    );
}

/// Шаблон, записанный в области дважды, мёртв один раз: одна строка перечня, одно нарушение, и
/// отказ называет шаблон так же, как при единственном шаблоне.
#[test]
fn a_pattern_written_twice_is_named_once() {
    let repo = repo(
        "pattern-written-twice",
        &record(&["src/query/**", "src/ghost/**", "src/ghost/**"], &[]),
        &[],
    );
    let run = repo.tool(&["gate"]);
    assert_dead(&run, "the scope pattern `src/ghost/**`", "the rule scans");
    let line = "r-env: the scope pattern `src/ghost/**` matches no file the rule scans";
    assert_eq!(run.stdout.matches(line).count(), 1, "{}", run.output());
    // Нарушение одно, поэтому вердикт — ветка единственного нарушения, а не общая сводка.
    assert_eq!(
        run.verdict(),
        "GATE FAIL: rules: the scope pattern `src/ghost/**` of the rule r-env matches no file the rule scans in any member [rule-scope-empty]",
        "{}",
        run.output()
    );
}

/// Правило с членами судит шаблон по названным членам: каталог, что есть только у `beta`, для
/// правила с членом `alpha` не существует; с обоими членами он жив.
#[test]
fn a_pattern_is_counted_over_the_members_the_rule_names() {
    let scope = ["src/query/**", "src/other/**"];
    let outside = repo(
        "pattern-outside-members",
        &record_in(&scope, &["alpha"], &[]),
        &["src/other/x.rs"],
    );
    assert_dead(
        &outside.tool(&["gate"]),
        "the scope pattern `src/other/**`",
        "the rule scans",
    );
    let inside = repo(
        "pattern-inside-members",
        &record_in(&scope, &["alpha", "beta"], &[]),
        &["src/other/x.rs"],
    );
    assert_passes(&inside.tool(&["gate"]));
    // Тестовый путь тоже считается только по названным членам.
    let tests = repo(
        "pattern-test-path-members",
        &record_in(&["src/**"], &["beta"], &["tests/**"]),
        &[],
    );
    assert_dead(
        &tests.tool(&["gate"]),
        "the test path `tests/**`",
        "the crate has",
    );
}

/// У правила без области тестовые пути всё равно считаются: живой проходит, мёртвый назван.
#[test]
fn a_test_path_of_a_rule_without_a_scope_is_counted() {
    let dead = repo(
        "pattern-test-path-no-scope",
        &lines_record(&["tests/**", "**/tests_*.rs"]),
        &[],
    );
    assert_dead(
        &dead.tool(&["gate"]),
        "the test path `**/tests_*.rs`",
        "the crate has",
    );
    let live = repo(
        "pattern-test-path-no-scope-live",
        &lines_record(&["tests/**"]),
        &[],
    );
    assert_passes(&live.tool(&["gate"]));
}
