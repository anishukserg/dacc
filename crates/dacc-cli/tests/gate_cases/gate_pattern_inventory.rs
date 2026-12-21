//! Мера `PatternInventory` на шаге калитки `rules` (работа w-rule-pattern-inventory, решение 68):
//! вхождения шаблона в каждом члене сверяются с закреплениями его `dacc.allow`. В режиме `exact`
//! любое расхождение — отказ с файлом, ожидаемым и найденным числами; в режиме `ratchet-down`
//! отказ только за рост. Вердикт тот же, что у макроса, и `status` делит его с калиткой.

use crate::common;

use common::{Run, TempRepo};

/// Корень члена с вызовом макроса; макрос объявлен тут же, чтобы член собирался.
const WITH_CALL: &str = "//! Member.\nmacro_rules! check_crate { () => {}; }\ncheck_crate!();\n";

/// `n` функций по одному `unsafe {`: вхождения на строках 2, 5, 8, …
fn sites(n: usize) -> String {
    let mut out = String::new();
    for i in 1..=n {
        out.extend([
            "pub fn f",
            &i.to_string(),
            "(p: *const u8) -> u8 {\n    unsafe { *p }\n}\n",
        ]);
    }
    out
}

/// Запись правила: каждый `unsafe {` в `src/` закреплён, режим `mode`; закрепления — пути от
/// корня рабочего пространства.
fn record(mode: &str) -> String {
    format!(
        "dacc_work::rule!(\"r-unsafe\",\n    origin: crate::adr::adr_direct_plan,\n    \
         measure: dacc_rules::Measure::PatternInventory {{\n        pattern: \"unsafe {{\",\n        \
         scope: &[\"src/**\"],\n        production_only: true,\n        mode: \"{mode}\",\n    }},\n    \
         known: &[],\n    inventory: &[(\"crates/alpha/src/ffi.rs\", 2), (\"crates/beta/src/sys.rs\", 1)],\n);\n"
    )
}

/// Два члена: `alpha` с двумя вхождениями в `src/ffi.rs`, `beta` с одним в `src/sys.rs` — ровно
/// то, что закреплено.
fn repo(name: &str, mode: &str) -> TempRepo {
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
    repo.write("crates/alpha/src/ffi.rs", &sites(2));
    repo.write("crates/beta/src/sys.rs", &sites(1));
    repo.write(
        "doc/adr/adr-direct-plan.rs",
        "dacc_knowledge::adr!(status: DocStatus::Active,);",
    );
    repo.write("doc/rule/r-unsafe.rs", &record(mode));
    // Команда проекта заменяет шаги cargo: сценарии ждут отказ на шаге `rules` либо проход мимо.
    repo.write("dacc.toml", "gate_command = \"true\"\n");
    for target in ["workspace", "rules"] {
        let emit = repo.tool(&["emit", target]);
        assert_eq!(emit.code, 0, "{}", emit.output());
    }
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): инвентарь вхождений"]);
    repo
}

const NEW_SITE: &str = "remove the new occurrence or record it in the inventory";

fn assert_rules_step_passes(run: &Run) {
    assert!(
        !run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("rule-scope-empty"), "{}", run.output());
}

fn assert_rules_step_fails_with(run: &Run, line: &str) {
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains(line), "нет «{line}»: {}", run.output());
}

/// Контроль: закреплено ровно то, что есть, — шаг проходит в обоих режимах, и правило с областью
/// не считается пустым.
#[test]
fn sites_that_match_the_inventory_pass_the_rules_step() {
    for mode in ["exact", "ratchet-down"] {
        let repo = repo(&format!("gate-inventory-match-{mode}"), mode);
        assert_rules_step_passes(&repo.tool(&["gate"]));
        let status = repo.tool(&["status"]);
        assert!(
            status.stdout.contains("rules: ok (2 members checked)"),
            "{mode}: {}",
            status.output()
        );
    }
}

/// Атака: новый `unsafe {` в закреплённом файле и в файле без закрепления. Калитка отказывает на
/// шаге `rules`, называет член, файл, правило, ожидаемое и найденное числа, а `status` — то же.
#[test]
fn a_new_unsafe_site_fails_the_exact_rules_step_naming_expected_and_found() {
    let repo = repo("gate-inventory-new-site", "exact");
    repo.write("crates/alpha/src/ffi.rs", &sites(3));
    repo.write("crates/beta/src/extra.rs", &sites(1));
    let run = repo.tool(&["gate"]);
    assert_rules_step_fails_with(
        &run,
        &format!(
            "alpha: src/ffi.rs: r-unsafe: pattern `unsafe{{`: the inventory expects 2 occurrences, found 3 at lines 2, 5, 8 — {NEW_SITE}"
        ),
    );
    assert!(
        run.stdout.contains(&format!(
            "beta: src/extra.rs: r-unsafe: pattern `unsafe{{`: the inventory expects 0 occurrences, found 1 at line 2 — {NEW_SITE}"
        )),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("rule-scope-empty"), "{}", run.output());
    let status = repo.tool(&["status"]);
    assert!(
        status
            .stdout
            .contains("r-unsafe: pattern `unsafe{`: the inventory expects 2 occurrences, found 3"),
        "{}",
        status.output()
    );
}

/// Убранное вхождение: `exact` отказывает и называет число, к которому снизить закрепление;
/// `ratchet-down` проходит. Рост в `ratchet-down` по-прежнему отказ.
#[test]
fn a_removed_site_fails_exact_and_passes_ratchet_down() {
    let exact = repo("gate-inventory-removed-exact", "exact");
    exact.write("crates/alpha/src/ffi.rs", &sites(1));
    assert_rules_step_fails_with(
        &exact.tool(&["gate"]),
        "alpha: src/ffi.rs: r-unsafe: pattern `unsafe{`: the inventory expects 2 occurrences, found 1 — lower the inventory entry to 1",
    );

    let down = repo("gate-inventory-removed-down", "ratchet-down");
    down.write("crates/alpha/src/ffi.rs", &sites(1));
    std::fs::remove_file(down.path("crates/beta/src/sys.rs")).expect("файл убран");
    assert_rules_step_passes(&down.tool(&["gate"]));

    down.write("crates/alpha/src/ffi.rs", &sites(3));
    assert_rules_step_fails_with(
        &down.tool(&["gate"]),
        &format!(
            "alpha: src/ffi.rs: r-unsafe: pattern `unsafe{{`: the inventory allows at most 2 occurrences, found 3 at lines 2, 5, 8 — {NEW_SITE}"
        ),
    );
}

/// Закрепление не долг: потолок долга его не считает, и калитка не отказывает по ёмкости.
#[test]
fn pins_do_not_count_against_the_debt_capacity() {
    let repo = repo("gate-inventory-capacity", "exact");
    repo.write(
        "dacc.toml",
        "gate_command = \"true\"\ndebt_capacity = \"1\"\n",
    );
    let run = repo.tool(&["gate"]);
    assert!(
        !run.stdout.contains("exceeds debt_capacity"),
        "{}",
        run.output()
    );
    assert_rules_step_passes(&run);
}
