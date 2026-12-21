//! Тестовые пути правила на шаге калитки `rules` (работа w-rule-test-paths, ADR-2026-068): поле
//! `tests` записи `rule!` попадает в проекцию `dacc.rules`, калитка судит членов с классификацией
//! правила, а правило, чьи шаблоны сделали тестовыми все файлы области при `production_only`,
//! отказывает кодом `rule-scope-empty`: оно ничего не сканирует.
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use crate::common;

use common::TempRepo;

/// Корень члена с вызовом макроса; макрос объявлен тут же, чтобы член собирался.
const WITH_CALL: &str = "//! Member.\nmacro_rules! check_crate { () => {}; }\ncheck_crate!();\n";

/// Файл длиннее предела 3: производственных строк пять.
const LONG: &str = "//! Long.\nfn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\n";

const ACTION: &str = "fix the violation or record known debt";

/// Два члена; в каждом тестовый по раскладке пилота A файл `src/query/tests_wide.rs`. Правило `rule`
/// записано в `doc/rule/r-size.rs`.
fn repo(name: &str, rule: &str) -> TempRepo {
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
        repo.write(&format!("crates/{member}/src/query/tests_wide.rs"), LONG);
    }
    repo.write(
        "doc/adr/adr-direct-plan.rs",
        "dacc_knowledge::adr!(status: DocStatus::Active,);",
    );
    repo.write("doc/rule/r-size.rs", rule);
    // Команда проекта заменяет шаги cargo: сценарии ждут отказ на шаге `rules` либо проход мимо.
    repo.write("dacc.toml", "gate_command = \"true\"\n");
    for target in ["workspace", "rules"] {
        let emit = repo.tool(&["emit", target]);
        assert_eq!(emit.code, 0, "{target}: {}", emit.output());
    }
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): правило с тестовыми путями",
    ]);
    repo
}

/// Шаг `rules` прошёл: другие шаги калитки во временном репозитории могут отказать (нет `Cargo.lock`,
/// нет списка внешних имён), но не этот, и в выводе нет ни одного нарушения правила.
fn assert_rules_pass(run: &common::Run) {
    assert!(
        !run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("r-size"), "{}", run.output());
}

/// Запись `FileLines` с пределом 3, тестовым пределом 30 и необязательным хвостом.
fn lines(extra: &str) -> String {
    format!(
        "dacc_work::rule!(\"r-size\",\n    origin: crate::adr::adr_direct_plan,\n    \
         measure: dacc_rules::Measure::FileLines {{ limit: 3, test_limit: 30 }},\n    known: &[],{extra}\n);\n"
    )
}

/// Атака: файл `tests_wide.rs` встроенная классификация не знает, и он нарушает производственный
/// предел в обоих членах. С полем `tests` он тестовый, предел для него 30, и калитка зелёная.
#[test]
fn the_gate_judges_a_file_by_the_test_paths_of_the_rule() {
    let plain = repo("gate-tests-plain", &lines(""));
    let run = plain.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
    for member in ["alpha", "beta"] {
        let line = format!(
            "{member}: src/query/tests_wide.rs: r-size: 5 production lines, limit 3 — {ACTION}"
        );
        assert!(run.stdout.contains(&line), "{}", run.output());
    }

    let with = repo(
        "gate-tests-field",
        &lines("\n    tests: &[\"**/tests_*.rs\"],"),
    );
    let run = with.tool(&["gate"]);
    assert_rules_pass(&run);
    let status = with.tool(&["status"]);
    assert!(
        !status.stdout.contains("tests_wide.rs"),
        "{}",
        status.output()
    );
}

/// Проекция: правило без поля записано побайтно как прежде, а с полем — ключом `tests=` в конце
/// колонки параметров, после области.
#[test]
fn the_projection_writes_tests_last() {
    let plain = repo("gate-tests-projection-plain", &lines(""));
    let text = std::fs::read_to_string(plain.root.join("dacc.rules")).expect("dacc.rules");
    assert!(
        text.ends_with("r-size\tfile-lines\tlimit=3,test_limit=30\n"),
        "{text}"
    );

    let with = repo(
        "gate-tests-projection",
        &lines("\n    scope: &[\"src/**\"],\n    tests: &[\"**/tests_*.rs\", \"**/*_tests/**\"],"),
    );
    let text = std::fs::read_to_string(with.root.join("dacc.rules")).expect("dacc.rules");
    assert!(
        text.ends_with(
            "r-size\tfile-lines\tlimit=3,test_limit=30,scope=src/**,tests=**/tests_*.rs;**/*_tests/**\n"
        ),
        "{text}"
    );
    let check = with.tool(&["emit", "rules", "--check"]);
    assert_eq!(check.code, 0, "{}", check.output());
}

/// Меру, которая тестов не различает, поле отказывает: порождение проекции останавливается и
/// называет меру, а не принимает поле, которое ничего не меняет.
#[test]
fn a_measure_that_does_not_tell_tests_apart_refuses_the_field() {
    let repo = repo("gate-tests-refused", &lines(""));
    repo.write(
        "doc/rule/r-size.rs",
        "dacc_work::rule!(\"r-size\",\n    origin: crate::adr::adr_direct_plan,\n    \
         measure: dacc_rules::Measure::FileBytes { limit: 100 },\n    known: &[],\n    \
         tests: &[\"**/tests_*.rs\"],\n);\n",
    );
    let emit = repo.tool(&["emit", "rules"]);
    assert_ne!(emit.code, 0, "{}", emit.output());
    let out = emit.output();
    assert!(
        out.contains("`file-bytes`") && out.contains("takes no test paths"),
        "{out}"
    );
}

/// Шаблоны сделали тестовыми все файлы области, а правило пропускает тестовый код: оно не
/// сканирует ничего, и пустая проверка не бывает зелёной. Контроль — те же шаблоны у предела строк:
/// он сканирует все файлы всегда.
#[test]
fn test_paths_that_leave_a_production_only_rule_no_file_are_refused() {
    let forbidden = |extra: &str| {
        format!(
            "dacc_work::rule!(\"r-size\",\n    origin: crate::adr::adr_direct_plan,\n    \
             measure: dacc_rules::Measure::ForbiddenPattern {{ pattern: \"Rc\", scope: &[\"src/**\"], production_only: true }},\n    known: &[],{extra}\n);\n"
        )
    };
    let swallowed = repo(
        "gate-tests-swallowed",
        &forbidden("\n    tests: &[\"**\"],"),
    );
    let run = swallowed.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: rules: ")
            && run.verdict().ends_with("[rule-scope-empty]"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains(
            "workspace: r-size: the scope `src/**` matches no file the rule scans in any member"
        ),
        "{}",
        run.output()
    );

    // Контроль: шаблоны, что оставляют часть файлов производственными, правило не опустошают.
    let partial = repo(
        "gate-tests-partial",
        &forbidden("\n    tests: &[\"**/tests_*.rs\"],"),
    );
    assert_rules_pass(&partial.tool(&["gate"]));
}
