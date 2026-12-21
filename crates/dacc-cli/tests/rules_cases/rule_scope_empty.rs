//! Область правила, которая не выбирает ни одного файла ни в одном члене (работа
//! w-rule-forbidden-pattern): такое правило ничего не проверяет, и опечатка в области молча
//! выключила бы его. Пустая проверка не бывает зелёной: калитка отказывает кодом
//! `rule-scope-empty`, а `status` называет то же нарушение в перечне правил.
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;

use common::{Run, TempRepo};

/// Корень члена с вызовом макроса; макрос объявлен тут же, чтобы член собирался.
const WITH_CALL: &str = "//! Member.\nmacro_rules! check_crate { () => {}; }\ncheck_crate!();\n";

/// Запись правила `ForbiddenPattern` с областью `scope`.
fn record(scope: &[&str], production_only: bool) -> String {
    let globs: Vec<String> = scope.iter().map(|glob| format!("{glob:?}")).collect();
    format!(
        "dacc_work::rule!(\"r-env\",\n    origin: crate::adr::adr_2026_068,\n    \
         measure: dacc_rules::Measure::ForbiddenPattern {{\n        pattern: \"std::env::var\",\n        \
         scope: &[{}],\n        production_only: {production_only},\n    }},\n    known: &[],\n);\n",
        globs.join(", ")
    )
}

/// Запись правила `MarkerNear` с областью `scope` под тем же идентификатором `r-env`: проверки
/// отказа общие с `ForbiddenPattern`.
fn marker_record(scope: &[&str], production_only: bool) -> String {
    let globs: Vec<String> = scope.iter().map(|glob| format!("{glob:?}")).collect();
    format!(
        "dacc_work::rule!(\"r-env\",\n    origin: crate::adr::adr_2026_068,\n    \
         measure: dacc_rules::Measure::MarkerNear {{\n        pattern: \"unsafe {{\",\n        \
         marker: \"SAFETY:\",\n        window: 2,\n        scope: &[{}],\n        \
         production_only: {production_only},\n    }},\n    known: &[],\n);\n",
        globs.join(", ")
    )
}

/// Два члена с вызовом макроса, правило с областью `scope`, снимок и проекции. Файл в `src/query/`
/// лежит у `alpha` и, если `in_beta`, у `beta`; тестовый файл — в `tests/` у `alpha`.
fn repo(name: &str, scope: &[&str], production_only: bool, in_beta: bool) -> TempRepo {
    repo_with(name, &record(scope, production_only), in_beta)
}

/// То же с готовой записью правила `r-env`.
fn repo_with(name: &str, record_text: &str, in_beta: bool) -> TempRepo {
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
    repo.write(
        "crates/alpha/src/query/exec.rs",
        "//! Exec.\nfn exec() {}\n",
    );
    if in_beta {
        repo.write("crates/beta/src/query/plan.rs", "//! Plan.\nfn plan() {}\n");
    }
    repo.write("crates/alpha/tests/it.rs", "//! Test.\nfn it() {}\n");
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

/// Области из шаблонов в обратных кавычках, как их называет отказ.
fn shown(scope: &[&str]) -> String {
    let globs: Vec<String> = scope.iter().map(|glob| format!("`{glob}`")).collect();
    globs.join(", ")
}

/// Шаг `rules` отказал именно пустой областью.
fn assert_scope_empty(run: &Run, scope: &[&str]) {
    let shown = shown(scope);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: rules: ")
            && run.verdict().ends_with("[rule-scope-empty]"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains(&format!(
            "workspace: r-env: the scope {shown} matches no file"
        )),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains(&format!(
            "fix: the scope {shown} of r-env matches no file: correct it or remove the rule\n"
        )),
        "{}",
        run.output()
    );
}

/// Шаг `rules` прошёл: пустая область его не останавливает.
fn assert_rules_step_passes(run: &Run) {
    assert!(
        !run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("rule-scope-empty"), "{}", run.output());
}

/// Атака: опечатка в области (`qeury`) выключила бы правило молча. Калитка отказывает кодом,
/// именует правило и область и подсказывает исправление; машинный вердикт несёт тот же код.
#[test]
fn a_typo_in_the_scope_is_refused_by_the_gate() {
    let scope = ["src/qeury/**"];
    let repo = repo("scope-empty-typo", &scope, true, false);
    assert_scope_empty(&repo.tool(&["gate"]), &scope);
    let json = repo.tool(&["gate", "--format", "json"]);
    assert!(
        json.stdout.contains("\"code\":\"rule-scope-empty\""),
        "{}",
        json.output()
    );
}

/// Контроль: правильная область выбирает файл члена — та же калитка проходит шаг.
#[test]
fn the_same_rule_with_a_matching_scope_passes() {
    let repo = repo("scope-empty-control", &["src/query/**"], true, false);
    assert_rules_step_passes(&repo.tool(&["gate"]));
}

/// Достаточно одного члена: область, выбирающая файл только у `beta`, не пуста; без файла ни у
/// кого — отказ.
#[test]
fn a_scope_that_matches_a_file_in_one_member_only_passes() {
    let scope = ["src/query/plan.rs"];
    let one = repo("scope-empty-one-member", &scope, true, true);
    assert_rules_step_passes(&one.tool(&["gate"]));
    let none = repo("scope-empty-no-member", &scope, true, false);
    assert_scope_empty(&none.tool(&["gate"]), &scope);
}

/// Правило не смотрит тестовые файлы при `production_only`: область, выбирающая только их,
/// ничего не проверяет. Без `production_only` те же файлы сканируются.
#[test]
fn a_scope_that_selects_only_test_files_is_empty_under_production_only() {
    let scope = ["tests/**"];
    let strict = repo("scope-empty-tests-only", &scope, true, false);
    assert_scope_empty(&strict.tool(&["gate"]), &scope);
    let lax = repo("scope-empty-tests-scanned", &scope, false, false);
    assert_rules_step_passes(&lax.tool(&["gate"]));
}

/// Исключение, съедающее всю область, — та же пустота, и отказ называет все шаблоны области.
#[test]
fn an_exclusion_that_removes_everything_is_empty() {
    let scope = ["src/query/**", "!src/query/**"];
    let repo = repo("scope-empty-excluded", &scope, true, false);
    assert_scope_empty(&repo.tool(&["gate"]), &scope);
}

fn status(repo: &TempRepo) -> Run {
    let run = repo.tool(&["status"]);
    assert_eq!(run.code, 0, "{}", run.output());
    run
}

/// `status` делит с калиткой перечень нарушений правил: пустая область названа там же, а
/// следующий шаг — калитка с полным перечнем. Контроль: с верной областью status чист.
#[test]
fn status_lists_an_empty_scope_like_the_gate() {
    let repo = repo("scope-empty-status", &["src/qeury/**"], true, false);
    let run = status(&repo);
    assert!(
        run.stdout.contains("workspace: 1 violation"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("r-env: the scope `src/qeury/**`"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("next: cargo dacc gate\n"),
        "{}",
        run.output()
    );
    let json = repo.tool(&["status", "--format", "json"]);
    assert!(
        json.stdout.contains("\"violations\": 1"),
        "{}",
        json.output()
    );
    assert!(
        json.stdout.contains("\"member\": \"workspace\""),
        "{}",
        json.output()
    );

    let fine = self::repo("scope-empty-status-ok", &["src/query/**"], true, false);
    let run = status(&fine);
    assert!(
        run.stdout.contains("rules: ok (2 members checked)"),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("violation"), "{}", run.output());
}

/// Рядом с другим нарушением отказ сохраняет код пустой области, а перечень называет оба;
/// исправление отсылает к перечню.
#[test]
fn another_violation_does_not_hide_an_empty_scope() {
    let repo = repo("scope-empty-mixed", &["src/qeury/**"], true, false);
    repo.write(
        "doc/rule/r-file-size.rs",
        "dacc_work::rule!(\"r-file-size\",\n    origin: crate::adr::adr_2026_040,\n    measure: dacc_rules::Measure::FileLines { limit: 5, test_limit: 10 },\n    known: &[],\n);\n",
    );
    repo.write(
        "crates/beta/src/big.rs",
        "//! Big.\nfn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\nfn e() {}\nfn f() {}\n",
    );
    assert_eq!(repo.tool(&["emit", "rules"]).code, 0);
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().ends_with("[rule-scope-empty]"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("beta: src/big.rs: r-file-size:"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout
            .contains("workspace: r-env: the scope `src/qeury/**`"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains(
            "fix: correct each scope, pattern or test path the list above names, or remove it\n"
        ),
        "{}",
        run.output()
    );
}

// --- MarkerNear (работа w-rule-marker-near): та же пустота, тот же отказ ---

/// Опечатка в области правила `MarkerNear` выключила бы его так же молча: калитка отказывает тем
/// же кодом, называет правило и область, а `status` — то же нарушение. Контроль: верная область.
#[test]
fn a_typo_in_the_scope_of_a_marker_rule_is_refused() {
    let scope = ["src/qeury/**", "!src/gen/**"];
    let typo = repo_with(
        "scope-empty-marker-typo",
        &marker_record(&scope, true),
        false,
    );
    assert_scope_empty(&typo.tool(&["gate"]), &scope);
    let json = typo.tool(&["gate", "--format", "json"]);
    assert!(
        json.stdout.contains("\"code\":\"rule-scope-empty\""),
        "{}",
        json.output()
    );
    let run = status(&typo);
    assert!(
        run.stdout.contains("r-env: the scope `src/qeury/**`"),
        "{}",
        run.output()
    );

    let fine = repo_with(
        "scope-empty-marker-control",
        &marker_record(&["src/query/**"], true),
        false,
    );
    assert_rules_step_passes(&fine.tool(&["gate"]));
    assert!(
        status(&fine)
            .stdout
            .contains("rules: ok (2 members checked)"),
        "status of the control"
    );
}

/// Правило `MarkerNear` не смотрит тестовые файлы при `production_only`: область из одних
/// тестовых файлов пуста, а без `production_only` — нет.
#[test]
fn a_marker_scope_that_selects_only_test_files_is_empty_under_production_only() {
    let scope = ["tests/**"];
    let strict = repo_with(
        "scope-empty-marker-tests-only",
        &marker_record(&scope, true),
        false,
    );
    assert_scope_empty(&strict.tool(&["gate"]), &scope);
    let lax = repo_with(
        "scope-empty-marker-tests-scanned",
        &marker_record(&scope, false),
        false,
    );
    assert_rules_step_passes(&lax.tool(&["gate"]));
}

/// Достаточно одного члена, как у `ForbiddenPattern`.
#[test]
fn a_marker_scope_that_matches_a_file_in_one_member_only_passes() {
    let scope = ["src/query/plan.rs"];
    let one = repo_with(
        "scope-empty-marker-one-member",
        &marker_record(&scope, true),
        true,
    );
    assert_rules_step_passes(&one.tool(&["gate"]));
    let none = repo_with(
        "scope-empty-marker-no-member",
        &marker_record(&scope, true),
        false,
    );
    assert_scope_empty(&none.tool(&["gate"]), &scope);
}

// --- PatternInventory (работа w-rule-pattern-inventory): та же пустота, тот же отказ ---

/// Запись правила `PatternInventory` под тем же идентификатором `r-env`, режим `mode`, без
/// закреплений: проверки отказа общие с `ForbiddenPattern`.
fn inventory_record(scope: &[&str], production_only: bool, mode: &str) -> String {
    let globs: Vec<String> = scope.iter().map(|glob| format!("{glob:?}")).collect();
    format!(
        "dacc_work::rule!(\"r-env\",\n    origin: crate::adr::adr_2026_068,\n    \
         measure: dacc_rules::Measure::PatternInventory {{\n        pattern: \"unsafe {{\",\n        \
         scope: &[{}],\n        production_only: {production_only},\n        mode: \"{mode}\",\n    }},\n    \
         known: &[],\n    inventory: &[],\n);\n",
        globs.join(", ")
    )
}

/// Опечатка в области инвентаря выключила бы правило так же молча — и в `exact`, и в
/// `ratchet-down`: сверять нечего, и пустая проверка не бывает зелёной. Калитка отказывает тем же
/// кодом, называет правило и область, а `status` — то же нарушение. Контроль: верная область.
#[test]
fn a_typo_in_the_scope_of_an_inventory_rule_is_refused_in_both_modes() {
    let scope = ["src/qeury/**", "!src/gen/**"];
    for mode in ["exact", "ratchet-down"] {
        let typo = repo_with(
            &format!("scope-empty-inventory-typo-{mode}"),
            &inventory_record(&scope, true, mode),
            false,
        );
        assert_scope_empty(&typo.tool(&["gate"]), &scope);
        let json = typo.tool(&["gate", "--format", "json"]);
        assert!(
            json.stdout.contains("\"code\":\"rule-scope-empty\""),
            "{mode}: {}",
            json.output()
        );
        let run = status(&typo);
        assert!(
            run.stdout.contains("r-env: the scope `src/qeury/**`"),
            "{mode}: {}",
            run.output()
        );

        let fine = repo_with(
            &format!("scope-empty-inventory-control-{mode}"),
            &inventory_record(&["src/query/**"], true, mode),
            false,
        );
        assert_rules_step_passes(&fine.tool(&["gate"]));
    }
}

/// Область из одних тестовых файлов пуста при `production_only`, а без него — нет, как у
/// остальных мер с областью.
#[test]
fn an_inventory_scope_that_selects_only_test_files_is_empty_under_production_only() {
    let scope = ["tests/**"];
    let strict = repo_with(
        "scope-empty-inventory-tests-only",
        &inventory_record(&scope, true, "exact"),
        false,
    );
    assert_scope_empty(&strict.tool(&["gate"]), &scope);
    let lax = repo_with(
        "scope-empty-inventory-tests-scanned",
        &inventory_record(&scope, false, "exact"),
        false,
    );
    assert_rules_step_passes(&lax.tool(&["gate"]));
}
