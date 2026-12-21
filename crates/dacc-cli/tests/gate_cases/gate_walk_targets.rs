//! Обход членов на шаге калитки `rules`: `benches/`, `examples/` и `build.rs` (работа
//! w-walk-all-targets, дефект правила rfc-2026-002). Калитка судит членов тем же кодом `dacc-rules`,
//! что макрос, и до работы обход видел только каталог корня и `tests/`: запрещённое в цели cargo
//! проходило. Область `benches/**` не пуста, пока бенч есть хотя бы в одном члене, а область `src/**`
//! целей по-прежнему не выбирает.
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;

use common::TempRepo;

/// Корень члена с вызовом макроса; макрос объявлен тут же, чтобы член собирался.
const WITH_CALL: &str = "//! Member.\nmacro_rules! check_crate { () => {}; }\ncheck_crate!();\n";

/// Запрещённое имя, которое старый скрипт ловил, а обход крейта пропускал.
const FACADE: &str = "pub fn facade_v1() {}\n";

const ACTION: &str = "fix the violation or record known debt";

/// Запись `ForbiddenPattern` со своей областью; тестовый код правило пропускает.
fn record(scope: &str) -> String {
    format!(
        "dacc_work::rule!(\"r-facade\",\n    origin: crate::adr::adr_direct_plan,\n    \
         measure: dacc_rules::Measure::ForbiddenPattern {{ pattern: \"facade_v1\", scope: &[\"{scope}\"], production_only: true }},\n    \
         known: &[],\n);\n"
    )
}

/// Два члена; цели `alpha` задаёт вызывающий (путь и текст), у `beta` целей нет.
fn repo(name: &str, scope: &str, targets: &[(&str, &str)]) -> TempRepo {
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
    for (path, text) in targets {
        repo.write(&format!("crates/alpha/{path}"), text);
    }
    repo.write(
        "doc/adr/adr-direct-plan.rs",
        "dacc_knowledge::adr!(status: DocStatus::Active,);",
    );
    repo.write("doc/rule/r-facade.rs", &record(scope));
    // Команда проекта заменяет шаги cargo: сценарии ждут отказ на шаге `rules` либо проход мимо.
    repo.write("dacc.toml", "gate_command = \"true\"\n");
    for target in ["workspace", "rules"] {
        let emit = repo.tool(&["emit", target]);
        assert_eq!(emit.code, 0, "{target}: {}", emit.output());
    }
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): правило и цели члена"]);
    repo
}

fn line(path: &str) -> String {
    format!("alpha: {path}: r-facade: pattern `facade_v1` forbidden at line 1 — {ACTION}")
}

/// Шаг `rules` прошёл: другие шаги калитки во временном репозитории могут отказать, но не этот, и
/// в выводе нет ни одного нарушения правила.
fn assert_rules_pass(run: &common::Run) {
    assert!(
        !run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("r-facade"), "{}", run.output());
}

/// Атака: запрещённое имя в `benches/`, `examples/` и `build.rs` одного члена. Калитка называет все
/// три файла, пути от каталога члена, и молчит о члене без целей.
#[test]
fn the_gate_names_a_forbidden_pattern_in_benches_examples_and_the_build_script() {
    let repo = repo(
        "gate-targets-attack",
        "**",
        &[
            ("benches/zz.rs", FACADE),
            ("examples/zz.rs", FACADE),
            ("build.rs", FACADE),
        ],
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
    for path in ["benches/zz.rs", "build.rs", "examples/zz.rs"] {
        assert!(run.stdout.contains(&line(path)), "{}", run.output());
    }
    assert!(!run.stdout.contains("beta:"), "{}", run.output());
    // `status` делит вердикт с калиткой.
    let status = repo.tool(&["status"]);
    assert!(
        status.stdout.contains("benches/zz.rs"),
        "{}",
        status.output()
    );
}

/// Контроль: та же раскладка при области `src/**` — цели вне правила, калитка зелёная. Тот же вывод
/// и без запрещённого имени в целях при области `**`.
#[test]
fn a_src_scope_and_clean_targets_pass_the_gate() {
    let targets = [
        ("benches/zz.rs", FACADE),
        ("examples/zz.rs", FACADE),
        ("build.rs", FACADE),
    ];
    let narrow = repo("gate-targets-src-scope", "src/**", &targets);
    assert_rules_pass(&narrow.tool(&["gate"]));

    let clean = repo(
        "gate-targets-clean",
        "**",
        &[
            ("benches/zz.rs", "pub fn bench() {}\n"),
            ("build.rs", "fn main() {}\n"),
        ],
    );
    assert_rules_pass(&clean.tool(&["gate"]));
}

/// Область `benches/**` не пуста, когда бенч есть хотя бы в одном члене: нарушение названо, а отказ
/// `rule-scope-empty` не возникает. Контроль — область `benches/**` там, где бенчей нет ни у кого:
/// пустая проверка не бывает зелёной.
#[test]
fn a_scope_naming_benches_is_empty_only_when_no_member_has_one() {
    let with = repo(
        "gate-targets-benches-scope",
        "benches/**",
        &[("benches/zz.rs", FACADE)],
    );
    let run = with.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains(&line("benches/zz.rs")),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("rule-scope-empty"), "{}", run.output());

    let without = repo("gate-targets-benches-none", "benches/**", &[]);
    let run = without.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: rules: ")
            && run.verdict().ends_with("[rule-scope-empty]"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout
            .contains("workspace: r-facade: the scope `benches/**` matches no file the rule scans in any member"),
        "{}",
        run.output()
    );
}
