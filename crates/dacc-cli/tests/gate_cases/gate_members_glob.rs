//! Члены-шаблоны от записи `rule!` до суждения калитки (работа w-members-glob, ADR-2026-070).
//!
//! Главное, ради чего шаблон нужен: новый крейт движка попадает под правило без правки записи.
//! Сценарий идёт по настоящему дереву: запись правила в `doc/rule`, снимок и проекции порождены
//! командами, калитка судит членов по имени из снимка. Потом в рабочее пространство добавлен член;
//! запись правила и проекция `dacc.rules` остались побайтно теми же, снимок порождён заново.
//! Обратный случай — `["*", "!engine-*"]`: новый крейт движка под правило не попадает, а новый
//! прочий попадает. Шаблон, который ни одного члена снимка не выбирает, отказывает порождение.
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 4 места на 2026-12-15")]

use crate::common;

use common::TempRepo;

/// Корень члена с вызовом макроса; макрос объявлен тут же, чтобы член собирался.
const WITH_CALL: &str = "//! Member.\nmacro_rules! check_crate { () => {}; }\ncheck_crate!();\n";

/// Файл длиннее трёх строк: нарушает предел 3 у `file-lines`.
const LONG: &str = "//! Long.\nfn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\n";

const ACTION: &str = "fix the violation or record known debt";

/// Запись `FileLines` с пределом 3 и членами `members` (текст списка без скобок).
fn record(members: &str) -> String {
    format!(
        "dacc_work::rule!(\"r-size\",\n    origin: crate::adr::adr_direct_plan,\n    \
         measure: dacc_rules::Measure::FileLines {{ limit: 3, test_limit: 3 }},\n    known: &[],\n    members: &[{members}],\n);\n"
    )
}

fn add_member(repo: &TempRepo, name: &str) {
    repo.write(
        &format!("crates/{name}/Cargo.toml"),
        &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
    );
    repo.write(&format!("crates/{name}/src/lib.rs"), WITH_CALL);
    repo.write(&format!("crates/{name}/src/query/big.rs"), LONG);
}

/// Порождает снимок и проекции и фиксирует дерево, как делает работа над реестром.
fn settle(repo: &TempRepo, message: &str) {
    for target in ["workspace", "rules"] {
        let emit = repo.tool(&["emit", target]);
        assert_eq!(emit.code, 0, "{target}: {}", emit.output());
    }
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", message]);
}

/// Рабочее пространство из `crates`, у каждого члена по длинному файлу; правило с членами `members`.
fn repo(name: &str, members: &str, crates: &[&str]) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/journal/README.md", "журнал\n");
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    for member in crates {
        add_member(&repo, member);
    }
    repo.write(
        "doc/adr/adr-direct-plan.rs",
        "dacc_knowledge::adr!(status: DocStatus::Active,);",
    );
    repo.write("doc/rule/r-size.rs", &record(members));
    // Команда проекта заменяет шаги cargo: сценарии ждут отказ на шаге `rules` либо проход мимо.
    repo.write("dacc.toml", "gate_command = \"true\"\n");
    settle(&repo, "[CHORE](cli): правило с шаблонами членов");
    repo
}

fn line(member: &str) -> String {
    format!("{member}: src/query/big.rs: r-size: 5 production lines, limit 3 — {ACTION}")
}

fn read(repo: &TempRepo, path: &str) -> String {
    std::fs::read_to_string(repo.root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Новый крейт движка попадает под правило `["engine-*"]` без правки записи: запись правила и
/// проекция `dacc.rules` до и после побайтно те же, меняется только снимок членов.
#[test]
fn a_new_engine_crate_falls_under_an_engine_pattern_rule_without_touching_the_record() {
    let repo = repo("glob-gate-engine", "\"engine-*\"", &["engine-core", "app"]);
    let record_before = read(&repo, "doc/rule/r-size.rs");
    let rules_before = read(&repo, "dacc.rules");
    assert!(
        rules_before.ends_with("r-size\tfile-lines\tlimit=3,test_limit=3,members=engine-*\n"),
        "{rules_before}"
    );

    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains(&line("engine-core")),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("app:"), "{}", run.output());
    assert!(!run.stdout.contains("engine-new:"), "{}", run.output());

    add_member(&repo, "engine-new");
    // Имя целиком, а не подстрока: `legacy-engine-core` содержит `engine-`, но крейтом движка не
    // является.
    add_member(&repo, "legacy-engine-core");
    settle(&repo, "[CHORE](cli): новый крейт движка");
    assert_eq!(read(&repo, "doc/rule/r-size.rs"), record_before);
    assert_eq!(read(&repo, "dacc.rules"), rules_before);
    assert!(
        read(&repo, "doc/workspace.tsv").contains("engine-new\t"),
        "снимок не обновлён"
    );
    let check = repo.tool(&["emit", "rules", "--check"]);
    assert_eq!(check.code, 0, "{}", check.output());

    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains(&line("engine-core")),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains(&line("engine-new")), "{}", run.output());
    assert!(!run.stdout.contains("app:"), "{}", run.output());
    assert!(
        !run.stdout.contains("legacy-engine-core:"),
        "{}",
        run.output()
    );
}

/// Обратный случай: правило `["*", "!engine-*"]` судит всех, кроме крейтов движка. Новый крейт
/// движка под него не попадает, новый прочий попадает; запись правила не менялась.
#[test]
fn a_new_crate_falls_under_an_all_but_engine_rule_unless_it_is_an_engine_crate() {
    let repo = repo(
        "glob-gate-all-but",
        "\"*\", \"!engine-*\"",
        &["engine-core", "app"],
    );
    let record_before = read(&repo, "doc/rule/r-size.rs");
    let rules_before = read(&repo, "dacc.rules");
    assert!(
        rules_before.ends_with("r-size\tfile-lines\tlimit=3,test_limit=3,members=*;!engine-*\n"),
        "{rules_before}"
    );

    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains(&line("app")), "{}", run.output());
    assert!(!run.stdout.contains("engine-core:"), "{}", run.output());

    add_member(&repo, "engine-new");
    settle(&repo, "[CHORE](cli): новый крейт движка");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains(&line("app")), "{}", run.output());
    assert!(!run.stdout.contains("engine-new:"), "{}", run.output());
    assert!(!run.stdout.contains("engine-core:"), "{}", run.output());

    add_member(&repo, "tool-new");
    add_member(&repo, "legacy-engine-core");
    settle(&repo, "[CHORE](cli): новый прочий крейт");
    assert_eq!(read(&repo, "doc/rule/r-size.rs"), record_before);
    assert_eq!(read(&repo, "dacc.rules"), rules_before);
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains(&line("tool-new")), "{}", run.output());
    assert!(
        run.stdout.contains(&line("legacy-engine-core")),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains(&line("app")), "{}", run.output());
    assert!(!run.stdout.contains("engine-new:"), "{}", run.output());
}

/// Шаблон, который не выбирает ни одного члена снимка, отказывает порождение проекций и называет
/// шаблон; так же отказывает мёртвое исключение и правило без членов в итоге.
#[test]
fn a_pattern_that_selects_no_member_of_the_snapshot_is_refused_by_name() {
    let repo = repo("glob-gate-dead", "\"engine-*\"", &["engine-core", "app"]);
    for (members, needle) in [
        ("\"engine-*\", \"driver-*\"", "`driver-*`"),
        ("\"*\", \"!driver-*\"", "`!driver-*`"),
        ("\"engine-*\", \"!engine-*\"", "no member"),
    ] {
        repo.write("doc/rule/r-size.rs", &record(members));
        let emit = repo.tool(&["emit", "rules"]);
        assert_ne!(emit.code, 0, "{members}: {}", emit.output());
        let out = emit.output();
        assert!(out.contains(needle), "{members}: нет «{needle}»: {out}");
        assert!(out.contains("r-size"), "{members}: {out}");
    }
}

/// Последний крейт движка ушёл из рабочего пространства: правило с `engine-*` перестаёт что-либо
/// выбирать, и это видно сразу — порождение проекций отказывает, а не молчит.
#[test]
fn a_rule_whose_last_engine_crate_left_the_workspace_is_refused() {
    let repo = repo(
        "glob-gate-vanished",
        "\"engine-*\"",
        &["engine-core", "app"],
    );
    std::fs::remove_dir_all(repo.root.join("crates/engine-core")).expect("крейт удалён");
    let emit = repo.tool(&["emit", "workspace"]);
    assert_eq!(emit.code, 0, "{}", emit.output());
    let emit = repo.tool(&["emit", "rules"]);
    assert_ne!(emit.code, 0, "{}", emit.output());
    let out = emit.output();
    assert!(out.contains("`engine-*`"), "{out}");
    assert!(out.contains("workspace snapshot"), "{out}");

    let gate = repo.tool(&["gate"]);
    assert_ne!(gate.code, 0, "{}", gate.output());
    assert!(gate.output().contains("engine-*"), "{}", gate.output());
}
