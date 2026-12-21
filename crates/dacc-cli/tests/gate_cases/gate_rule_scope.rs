//! Охват правила на шаге калитки `rules` (работа w-rule-scope, ADR-2026-068): `members` ограничивает
//! правило названными членами, `scope` выбирает файлы у мер без собственной области, а мера
//! `FileBytes` судит размер в байтах. Калитка судит членов тем же кодом, что макрос, и знает имя
//! члена из снимка рабочего пространства. Правило, чьи члены и область не выбирают ни одного файла
//! нигде, отказывает кодом `rule-scope-empty`; член, которого нет в снимке, — отказ порождения.
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use crate::common;

use common::{Run, TempRepo};

/// Корень члена с вызовом макроса; макрос объявлен тут же, чтобы член собирался.
const WITH_CALL: &str = "//! Member.\nmacro_rules! check_crate { () => {}; }\ncheck_crate!();\n";

/// Файл длиннее трёх строк: нарушает предел 3 у `file-lines`.
const LONG: &str = "//! Long.\nfn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\n";

/// Запись `FileLines` с пределом 3 и необязательными полями охвата, записанными последними.
fn record(extra: &str) -> String {
    format!(
        "dacc_work::rule!(\"r-size\",\n    origin: crate::adr::adr_direct_plan,\n    \
         measure: dacc_rules::Measure::FileLines {{ limit: 3, test_limit: 3 }},\n    known: &[],{extra}\n);\n"
    )
}

/// Два члена `alpha` и `beta`; в каждом по длинному файлу `src/query/big.rs`, у `beta` ещё и
/// `src/other/big.rs`. Корни — по две строки, до предела 3.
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
        repo.write(&format!("crates/{member}/src/query/big.rs"), LONG);
    }
    repo.write("crates/beta/src/other/big.rs", LONG);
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
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): правило с охватом"]);
    repo
}

const ACTION: &str = "fix the violation or record known debt";

fn line(member: &str, path: &str) -> String {
    format!("{member}: {path}: r-size: 5 production lines, limit 3 — {ACTION}")
}

/// Атака: длинные файлы лежат в обоих членах, правило названо для `alpha`. Калитка называет
/// нарушения `alpha` и молчит о `beta`, а `status` делит с ней тот же перечень. Контроль: без
/// `members` правило судит обоих.
#[test]
fn a_member_limited_rule_is_judged_only_in_its_member() {
    let repo = repo(
        "gate-scope-members",
        &record("\n    members: &[\"alpha\"],"),
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains(&line("alpha", "src/query/big.rs")),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("beta:"), "{}", run.output());
    let status = repo.tool(&["status"]);
    assert!(
        status
            .stdout
            .contains("r-size: 5 production lines, limit 3"),
        "{}",
        status.output()
    );
    assert!(!status.stdout.contains("beta:"), "{}", status.output());

    let everywhere = self::repo("gate-scope-members-control", &record(""));
    let run = everywhere.tool(&["gate"]);
    for (member, path) in [
        ("alpha", "src/query/big.rs"),
        ("beta", "src/query/big.rs"),
        ("beta", "src/other/big.rs"),
    ] {
        assert!(run.stdout.contains(&line(member, path)), "{}", run.output());
    }
}

/// Область у меры без собственной области: правило для `beta` с областью `src/other/**` судит
/// только этот файл; такой же длинный файл `src/query/big.rs` в обоих членах остаётся вне правила.
#[test]
fn a_scope_selects_the_files_a_file_lines_rule_judges() {
    let repo = repo(
        "gate-scope-files",
        &record("\n    members: &[\"beta\"],\n    scope: &[\"src/other/**\"],"),
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains(&line("beta", "src/other/big.rs")),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("src/query"), "{}", run.output());
    assert!(!run.stdout.contains("alpha:"), "{}", run.output());
}

fn assert_scope_empty(run: &Run, needle: &str) {
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: rules: ")
            && run.verdict().ends_with("[rule-scope-empty]"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains(needle),
        "нет «{needle}»: {}",
        run.output()
    );
}

/// Члены и область вместе не выбирают ни одного файла: область есть у `alpha` (`src/query`), но
/// правило названо для `beta`, а у `beta` такого файла нет по другому пути. Пустая проверка не
/// бывает зелёной.
#[test]
fn members_and_scope_that_together_match_no_file_are_refused() {
    let repo = repo(
        "gate-scope-empty-together",
        &record("\n    members: &[\"beta\"],\n    scope: &[\"src/missing/**\"],"),
    );
    assert_scope_empty(
        &repo.tool(&["gate"]),
        "workspace: r-size: the members `beta` and the scope `src/missing/**` matches no file the rule scans in any member",
    );
    let json = repo.tool(&["gate", "--format", "json"]);
    assert!(
        json.stdout.contains("\"code\":\"rule-scope-empty\""),
        "{}",
        json.output()
    );
}

/// Область, которая есть у другого члена, не спасает правило, названное для этого: файлы `alpha`
/// лежат только в `src/query`, а `src/other` есть у `beta`. Контроль — правило для `beta` без
/// области: файлы у него есть, пустоты нет.
#[test]
fn members_that_hold_no_file_of_the_scope_are_empty() {
    let repo = repo(
        "gate-scope-empty-members",
        &record("\n    members: &[\"alpha\"],\n    scope: &[\"src/other/**\"],"),
    );
    assert_scope_empty(
        &repo.tool(&["gate"]),
        "workspace: r-size: the members `alpha` and the scope `src/other/**` matches no file the rule scans in any member",
    );

    let control = self::repo(
        "gate-scope-members-control-nonempty",
        &record("\n    members: &[\"beta\"],"),
    );
    let run = control.tool(&["gate"]);
    assert!(!run.stdout.contains("rule-scope-empty"), "{}", run.output());
}

/// Член, названный правилом, но отсутствующий в снимке рабочего пространства, — отказ порождения
/// проекций, и отказ называет член. Тихо ничего не проверяющее правило не рождается.
#[test]
fn a_member_absent_from_the_snapshot_is_refused_by_name() {
    let repo = repo("gate-scope-unknown-member", &record(""));
    repo.write(
        "doc/rule/r-size.rs",
        &record("\n    members: &[\"alpha\", \"gamma\"],"),
    );
    let emit = repo.tool(&["emit", "rules"]);
    assert_ne!(emit.code, 0, "{}", emit.output());
    let out = emit.output();
    assert!(out.contains("`gamma`"), "{out}");
    assert!(out.contains("workspace snapshot"), "{out}");
}

/// Проекция: правило без охвата записано побайтно как прежде, а с охватом — теми же ключами,
/// что читает макрос, после параметров меры: сначала `members`, затем `scope`.
#[test]
fn the_projection_writes_the_reach_after_the_measure_parameters() {
    let plain = repo("gate-scope-projection-plain", &record(""));
    let text = std::fs::read_to_string(plain.root.join("dacc.rules")).expect("dacc.rules");
    assert!(
        text.ends_with("r-size\tfile-lines\tlimit=3,test_limit=3\n"),
        "{text}"
    );

    let reach = repo(
        "gate-scope-projection-reach",
        &record(
            "\n    members: &[\"alpha\", \"beta\"],\n    scope: &[\"src/**\", \"!src/other/**\"],",
        ),
    );
    let text = std::fs::read_to_string(reach.root.join("dacc.rules")).expect("dacc.rules");
    assert!(
        text.ends_with(
            "r-size\tfile-lines\tlimit=3,test_limit=3,members=alpha;beta,scope=src/**;!src/other/**\n"
        ),
        "{text}"
    );
    let check = reach.tool(&["emit", "rules", "--check"]);
    assert_eq!(check.code, 0, "{}", check.output());
}
