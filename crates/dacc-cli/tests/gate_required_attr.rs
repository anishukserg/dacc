//! Мера `RequiredAttr` на шаге калитки `rules` (работа w-rule-required-attr, решение 68): корень
//! каждого члена, как его называет снимок рабочего пространства, обязан нести внутренний
//! атрибут. Область у меры не бывает, поэтому `rule-scope-empty` её не касается; известный долг
//! корня — 1, и храповик двусторонний. Вердикт тот же, что у макроса, и `status` делит его с
//! калиткой.
#![expect(clippy::format_collect, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

mod common;

use common::{Run, TempRepo};

/// Атрибут пилота A: 23 корня крейтов несут его, два — нет.
const UNWRAP: &str = "#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]";
const SHOWN: &str = "#![cfg_attr(not(test),deny(clippy::unwrap_used,clippy::expect_used))]";

/// Корень члена с вызовом макроса, без атрибута или с ним; макрос объявлен тут же.
fn root(with_attr: bool) -> String {
    let attr = if with_attr {
        format!("{UNWRAP}\n")
    } else {
        String::new()
    };
    format!("//! Member.\n{attr}macro_rules! check_crate {{ () => {{}}; }}\ncheck_crate!();\n")
}

/// Запись правила `RequiredAttr` с долгом на корни `known` (пути от корня рабочего пространства).
fn record(known: &[&str]) -> String {
    let entries: String = known
        .iter()
        .map(|path| {
            format!(
                "        dacc_work::Known {{ path: \"{path}\", measure: 1, discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_gate) }},\n"
            )
        })
        .collect();
    format!(
        "dacc_work::rule!(\"r-unwrap\",\n    origin: crate::adr::adr_direct_plan,\n    \
         measure: dacc_rules::Measure::RequiredAttr {{ attr: r#\"{UNWRAP}\"# }},\n    \
         known: &[\n{entries}    ],\n);\n"
    )
}

/// Три члена: `alpha` и `beta` с корнем `src/lib.rs`, `gamma` с корнем `lib.rs` в каталоге
/// крейта. `attrs` — у каких из них корень несёт атрибут.
fn repo(name: &str, attrs: [bool; 3], known: &[&str]) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/journal/README.md", "журнал\n");
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    for (member, with_attr) in ["alpha", "beta"].into_iter().zip(attrs) {
        repo.write(
            &format!("crates/{member}/Cargo.toml"),
            &format!("[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        repo.write(&format!("crates/{member}/src/lib.rs"), &root(with_attr));
    }
    repo.write(
        "crates/gamma/Cargo.toml",
        "[package]\nname = \"gamma\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\npath = \"lib.rs\"\n",
    );
    repo.write("crates/gamma/lib.rs", &root(attrs[2]));
    repo.write(
        "doc/adr/adr-direct-plan.rs",
        "dacc_knowledge::adr!(status: DocStatus::Active,);",
    );
    repo.write(
        "doc/work/w-split-gate.rs",
        "dacc_work::work!(\"w-split-gate\", title: NonEmptyStr::new(\"x\"),);",
    );
    repo.write("doc/rule/r-unwrap.rs", &record(known));
    // Команда проекта заменяет шаги cargo: сценарии ждут отказ на шаге `rules` либо проход мимо.
    repo.write("dacc.toml", "gate_command = \"true\"\n");
    for target in ["workspace", "rules"] {
        let emit = repo.tool(&["emit", target]);
        assert_eq!(emit.code, 0, "{}", emit.output());
    }
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): правило с атрибутом"]);
    repo
}

/// Строка перечня нарушений члена: корень без атрибута.
fn missing(member: &str, root: &str) -> String {
    format!(
        "{member}: {root}: r-unwrap: required inner attribute `{SHOWN}` is missing from the crate root"
    )
}

fn assert_rules_step_passes(run: &Run) {
    assert!(
        !run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("rule-scope-empty"), "{}", run.output());
}

/// Атака: корень без атрибута. Калитка отказывает на шаге `rules`, называет член, корень по
/// снимку (`lib.rs` у `gamma`, не `src/lib.rs`), правило и атрибут — и не кодом пустой области.
#[test]
fn a_root_without_the_attribute_fails_the_rules_step_naming_member_rule_and_attribute() {
    let repo = repo("gate-attr-missing", [false, false, false], &[]);
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("rule-scope-empty"), "{}", run.output());
    for (member, file) in [
        ("alpha", "src/lib.rs"),
        ("beta", "src/lib.rs"),
        ("gamma", "lib.rs"),
    ] {
        assert!(
            run.stdout.contains(&missing(member, file)),
            "{member}: {}",
            run.output()
        );
    }
    // Тот же перечень в `status`.
    let status = repo.tool(&["status"]);
    assert!(
        status.stdout.contains("r-unwrap: required inner attribute"),
        "{}",
        status.output()
    );
}

/// Контроль: атрибут в каждом корне — шаг проходит, и правило без области не считается пустым.
#[test]
fn roots_with_the_attribute_pass_the_rules_step() {
    let repo = repo("gate-attr-present", [true, true, true], &[]);
    assert_rules_step_passes(&repo.tool(&["gate"]));
    let status = repo.tool(&["status"]);
    assert!(
        status.stdout.contains("rules: ok (3 members checked)"),
        "{}",
        status.output()
    );
}

/// Известный долг корня — 1: записанный корень без атрибута проходит; одна запись на корень,
/// где атрибут есть, устарела и отказывает; корень без записи и без атрибута отказывает.
#[test]
fn known_debt_covers_a_missing_attribute_and_a_stale_entry_is_refused() {
    let covered = repo(
        "gate-attr-debt",
        [true, false, false],
        &["crates/beta/src/lib.rs", "crates/gamma/lib.rs"],
    );
    assert_rules_step_passes(&covered.tool(&["gate"]));

    let stale = repo(
        "gate-attr-stale",
        [true, false, false],
        &[
            "crates/alpha/src/lib.rs",
            "crates/beta/src/lib.rs",
            "crates/gamma/lib.rs",
        ],
    );
    let run = stale.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains(
            "alpha: src/lib.rs: r-unwrap: file is within the rule but the allow entry (1) remains — remove the entry"
        ),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("beta: "), "{}", run.output());

    let partial = repo(
        "gate-attr-partial",
        [true, false, false],
        &["crates/beta/src/lib.rs"],
    );
    let run = partial.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains(&missing("gamma", "lib.rs")),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("beta: "), "{}", run.output());
}
