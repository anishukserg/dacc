//! Команда `cargo dacc rules` (работа w-rules-command, заявка i-pilot-rules-run): правила всех
//! членов судятся тем же кодом, что шаг калитки `rules`, без сборки и прочих шагов; перечень
//! нарушений полный, по членам, вердикт `RULES OK` либо `RULES REFUSED` с кодом, код выхода — 0
//! либо 1. Свежесть снимка и проекций судится, как у калитки: устаревшая проекция не «чисто».
#![expect(clippy::panic, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use crate::common;

use common::json::{parse, Json};
use common::{Run, TempRepo};

/// Корень члена с вызовом макроса; макрос объявлен тут же, чтобы член собирался.
const WITH_CALL: &str = "macro_rules! check_crate { () => {}; }\ncheck_crate!();\n";

/// Правило размера файла: не больше 5 production-строк.
const RULE: &str = "dacc_work::rule!(\"r-file-size\",\n    origin: crate::adr::adr_2026_040,\n    measure: dacc_rules::Measure::FileLines { limit: 5, test_limit: 10 },\n    known: &[],\n);\n";

/// Файл длиннее предела правила.
const BIG: &str = "//! Big.\nfn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\nfn e() {}\nfn f() {}\n";

/// Правило графа: его судит скан реестра при сборке, а не эта команда.
const GRAPH_RULE: &str = "dacc_work::rule!(\"r-lints\",\n    origin: crate::adr::adr_2026_040,\n    measure: dacc_rules::Measure::LintsInherited,\n    known: &[],\n);\n";

/// Второе правило графа: цикл зависимостей членов, все виды рёбер.
const ACYCLIC_RULE: &str = "dacc_work::rule!(\"r-acyclic\",\n    origin: crate::adr::adr_2026_040,\n    measure: dacc_rules::Measure::Acyclic { kinds: &[] },\n    known: &[],\n);\n";

/// Правило с областью, которая не выбирает ни одного файла (опечатка `qeury`).
const EMPTY_SCOPE: &str = "dacc_work::rule!(\"r-env\",\n    origin: crate::adr::adr_2026_068,\n    measure: dacc_rules::Measure::ForbiddenPattern {\n        pattern: \"std::env::var\",\n        scope: &[\"src/qeury/**\"],\n        production_only: true,\n    },\n    known: &[],\n);\n";

/// Два члена с вызовом макроса и правило размера файла: чистое дерево в коммите. Команда проекта
/// заменяет шаги cargo, чтобы калитка того же дерева доходила до шагов о правилах.
fn repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/journal/README.md", "журнал\n");
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    for member in ["alpha", "beta"] {
        member_files(&repo, member);
    }
    repo.write("doc/rule/r-file-size.rs", RULE);
    repo.write("dacc.toml", "gate_command = \"true\"\n");
    emit(&repo);
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): два члена и правило"]);
    repo
}

/// Манифест и корень члена.
fn member_files(repo: &TempRepo, member: &str) {
    repo.write(
        &format!("crates/{member}/Cargo.toml"),
        &format!("[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
    );
    repo.write(
        &format!("crates/{member}/src/lib.rs"),
        &format!("//! Member.\n{WITH_CALL}"),
    );
}

/// Снимок и проекции в свежем виде.
fn emit(repo: &TempRepo) {
    for target in ["workspace", "rules"] {
        let run = repo.tool(&["emit", target]);
        assert_eq!(run.code, 0, "{}", run.output());
    }
}

/// Файлы-нарушители члена: по одному нарушению правила размера на файл.
fn break_member(repo: &TempRepo, member: &str, files: &[&str]) {
    for file in files {
        repo.write(&format!("crates/{member}/src/{file}.rs"), BIG);
    }
}

/// Исход команды: последняя строка JSON — `dacc-outcome` команды `rules`.
fn outcome(run: &Run) -> Json {
    let json = parse(run.stdout.lines().last().unwrap_or(""));
    assert_eq!(
        json.get("schema").text(),
        "dacc-outcome",
        "{}",
        run.output()
    );
    assert_eq!(json.get("command").text(), "rules", "{}", run.output());
    json
}

fn number(value: &str) -> Json {
    Json::Number(value.to_owned())
}

/// Отказ калитки и отказ `rules` на том же дереве совпадают кодом выхода, текстом причины и кодом
/// причины: шаги о правилах у них одни. Возвращает причину с кодом, как они стоят в вердикте.
fn same_refusal_as_the_gate(repo: &TempRepo) -> String {
    let gate = repo.tool(&["gate"]);
    let rules = repo.tool(&["rules"]);
    assert_eq!(gate.code, 1, "{}", gate.output());
    assert_eq!(rules.code, 1, "{}", rules.output());
    let gate_tail = gate
        .verdict()
        .strip_prefix("GATE FAIL: ")
        .unwrap_or_else(|| panic!("{}", gate.output()));
    let rules_tail = rules
        .verdict()
        .strip_prefix("RULES REFUSED: ")
        .unwrap_or_else(|| panic!("{}", rules.output()));
    assert_eq!(gate_tail, rules_tail, "{}", rules.output());
    rules_tail.to_owned()
}

/// Чистое дерево: код 0, вердикт называет число проверенных членов, а заметка говорит, что меры
/// графа здесь не судились.
#[test]
fn a_clean_tree_is_ok_and_names_the_members_checked() {
    let repo = repo("rules-cmd-clean");
    let run = repo.tool(&["rules"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(
        run.verdict(),
        "RULES OK (2 members checked)",
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("graph measures") && run.stdout.contains("not here"),
        "{}",
        run.output()
    );
}

/// Контроль формы: чистое дерево в JSON — исход OK и объект `dacc-rules` в данных.
#[test]
fn a_clean_tree_answers_json_with_the_counts() {
    let repo = repo("rules-cmd-clean-json");
    let run = repo.tool(&["rules", "--format", "json"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let json = outcome(&run);
    assert_eq!(json.get("verdict").text(), "OK", "{}", run.output());
    assert_eq!(*json.get("code"), Json::Null, "{}", run.output());
    let rules = json.get("data").get("rules");
    assert_eq!(rules.get("schema").text(), "dacc-rules");
    assert_eq!(*rules.get("ok"), Json::Bool(true));
    assert_eq!(*rules.get("checked"), Json::Bool(true));
    assert_eq!(*rules.get("members_checked"), number("2"));
    assert_eq!(*rules.get("violations"), number("0"));
    assert_eq!(rules.get("members").list().len(), 0);
}

/// Нарушения идут полным перечнем по членам, без «and N more»: `status` показывает по два на
/// члена, а CI нужны все. Вердикт — отказ с кодом шага, код выхода — 1.
#[test]
fn every_violation_is_listed_by_member_without_truncation() {
    let repo = repo("rules-cmd-full-list");
    break_member(&repo, "alpha", &["big1", "big2", "big3"]);
    break_member(&repo, "beta", &["big4"]);
    let run = repo.tool(&["rules"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(
        run.verdict(),
        "RULES REFUSED: rules: 4 violations in the tree — see the list above [step-failed]",
        "{}",
        run.output()
    );
    let at = |needle: &str| {
        run.stdout
            .find(needle)
            .unwrap_or_else(|| panic!("no {needle:?}:\n{}", run.output()))
    };
    let alpha = at("alpha: 3 violations");
    let beta = at("beta: 1 violation\n");
    for file in ["big1", "big2", "big3"] {
        let line = at(&format!("src/{file}.rs: r-file-size:"));
        assert!(alpha < line && line < beta, "{}", run.output());
    }
    assert!(beta < at("src/big4.rs: r-file-size:"), "{}", run.output());
    assert!(!run.stdout.contains("more"), "{}", run.output());
}

/// Перечень калитки и перечень `rules` — один и тот же: каждая строка калитки есть в выводе
/// `rules` (под заголовком своего члена), а причина отказа и её код совпадают.
#[test]
fn the_listing_and_the_refusal_are_the_gates() {
    let repo = repo("rules-cmd-parity-violations");
    break_member(&repo, "alpha", &["big1", "big2", "big3"]);
    break_member(&repo, "beta", &["big4"]);
    let reason = same_refusal_as_the_gate(&repo);
    assert!(reason.ends_with("[step-failed]"), "{reason}");
    let gate = repo.tool(&["gate"]);
    let rules = repo.tool(&["rules"]);
    let listed: Vec<&str> = gate
        .stdout
        .lines()
        .filter(|l| l.starts_with("  "))
        .collect();
    assert_eq!(listed.len(), 4, "{}", gate.output());
    for line in listed {
        let (_, violation) = line.trim().split_once(": ").expect("member: violation");
        assert!(
            rules.stdout.contains(violation),
            "{line}\n{}",
            rules.output()
        );
    }
}

/// JSON несёт те же нарушения: по каждому члену число и все строки, в порядке членов снимка.
#[test]
fn the_json_lists_all_violations_per_member() {
    let repo = repo("rules-cmd-json-list");
    break_member(&repo, "alpha", &["big1", "big2", "big3"]);
    break_member(&repo, "beta", &["big4"]);
    let run = repo.tool(&["rules", "--format", "json"]);
    assert_eq!(run.code, 1, "{}", run.output());
    let json = outcome(&run);
    assert_eq!(json.get("verdict").text(), "REFUSED", "{}", run.output());
    assert_eq!(json.get("code").text(), "step-failed", "{}", run.output());
    assert!(
        json.get("reason").text().contains("4 violations"),
        "{}",
        run.output()
    );
    let rules = json.get("data").get("rules");
    assert_eq!(rules.get("schema").text(), "dacc-rules");
    assert_eq!(*rules.get("ok"), Json::Bool(false));
    assert_eq!(*rules.get("violations"), number("4"));
    assert_eq!(*rules.get("members_checked"), number("2"));
    let members = rules.get("members");
    assert_eq!(members.column("member"), ["alpha", "beta"]);
    assert_eq!(*members.list()[0].get("violations"), number("3"));
    let lines = members.list()[0].get("lines").list();
    assert_eq!(lines.len(), 3, "{}", run.output());
    assert!(lines[0].text().starts_with("src/big1.rs: r-file-size:"));
    assert_eq!(members.list()[1].get("lines").list().len(), 1);
}

/// Правило, чья область не выбирает файла ни в одном члене, ничего не проверяет: отказ с
/// собственным кодом, нарушение названо у рабочего пространства, а не у члена.
#[test]
fn an_empty_rule_scope_is_refused_with_its_code() {
    let repo = repo("rules-cmd-scope-empty");
    repo.write("doc/rule/r-env.rs", EMPTY_SCOPE);
    emit(&repo);
    let run = repo.tool(&["rules"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("RULES REFUSED: rules: ")
            && run.verdict().ends_with("[rule-scope-empty]"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("workspace: 1 violation\n")
            && run
                .stdout
                .contains("r-env: the scope `src/qeury/**` matches no file"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout
            .contains("fix: the scope `src/qeury/**` of r-env matches no file"),
        "{}",
        run.output()
    );
    let reason = same_refusal_as_the_gate(&repo);
    assert!(reason.ends_with("[rule-scope-empty]"), "{reason}");
    let json = outcome(&repo.tool(&["rules", "--format", "json"]));
    assert_eq!(json.get("code").text(), "rule-scope-empty");
}

/// Устаревшая проекция правил — не «чисто»: запись правила изменена, `dacc.rules` нет. Отказ тот
/// же, что у калитки, с кодом `rules-stale` и командой исправления.
#[test]
fn a_stale_rules_projection_is_refused_like_the_gate() {
    let repo = repo("rules-cmd-stale-rules");
    repo.write(
        "doc/rule/r-file-size.rs",
        &RULE.replace("limit: 5", "limit: 7"),
    );
    let reason = same_refusal_as_the_gate(&repo);
    assert!(
        reason.starts_with("rules projections: ") && reason.ends_with("[rules-stale]"),
        "{reason}"
    );
    let run = repo.tool(&["rules"]);
    assert!(
        run.stdout.contains(
            "fix: cargo dacc emit rules, and name the regenerated file among the commit paths\n"
        ),
        "{}",
        run.output()
    );
}

/// Записи правил есть, проекции `dacc.rules` нет: отказ, как у калитки.
#[test]
fn a_missing_rules_projection_is_refused_like_the_gate() {
    let repo = repo("rules-cmd-missing-rules");
    std::fs::remove_file(repo.path("dacc.rules")).expect("проекция убрана");
    let reason = same_refusal_as_the_gate(&repo);
    assert!(reason.contains("dacc.rules"), "{reason}");
}

/// Член добавлен, снимок рабочего пространства не порождён заново: отказ `workspace-stale`, как
/// у калитки, — члены берутся из снимка, и по устаревшему судить нельзя.
#[test]
fn a_stale_workspace_snapshot_is_refused_like_the_gate() {
    let repo = repo("rules-cmd-stale-workspace");
    member_files(&repo, "gamma");
    let reason = same_refusal_as_the_gate(&repo);
    assert!(
        reason.starts_with("workspace: ") && reason.ends_with("[workspace-stale]"),
        "{reason}"
    );
    let run = repo.tool(&["rules"]);
    assert!(
        run.stdout.contains("fix: cargo dacc emit workspace, and name the regenerated file among the commit paths\n"),
        "{}",
        run.output()
    );
}

/// Маркер пакета в каталоге члена выключает `check_crate!()` в сборке: отказ с собственным
/// кодом, как у калитки.
#[test]
fn a_packaged_marker_is_refused_like_the_gate() {
    let repo = repo("rules-cmd-marker");
    repo.write(
        "crates/beta/Cargo.toml.orig",
        "[package]\nname = \"beta\"\n",
    );
    let reason = same_refusal_as_the_gate(&repo);
    assert!(reason.ends_with("[packaged-marker-in-tree]"), "{reason}");
}

/// Нет ни проекции, ни записей правил: проверять нечего, и вердикт говорит это словами, а не
/// «проверено» — шаг называется невыполненным, как у калитки.
#[test]
fn a_tree_without_rules_is_not_run() {
    let repo = repo("rules-cmd-no-rules");
    for path in [
        "dacc.rules",
        "doc/rule/r-file-size.rs",
        "crates/alpha/dacc.allow",
        "crates/beta/dacc.allow",
    ] {
        std::fs::remove_file(repo.path(path)).expect("правила убраны");
    }
    let run = repo.tool(&["rules"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.stdout.contains("step not run"), "{}", run.output());
    assert_eq!(run.verdict(), "RULES OK (not run)", "{}", run.output());
    let json = outcome(&repo.tool(&["rules", "--format", "json"]));
    let rules = json.get("data").get("rules");
    assert_eq!(*rules.get("checked"), Json::Bool(false));
    assert_eq!(*rules.get("ok"), Json::Bool(true));
}

/// Меры графа здесь не судятся: правило `LintsInherited` на членах без `lints.workspace` не даёт
/// нарушения, а вывод называет число таких правил — CI не решит, что граф проверен.
#[test]
fn graph_rules_are_counted_but_not_judged_here() {
    let repo = repo("rules-cmd-graph");
    repo.write("doc/rule/r-lints.rs", GRAPH_RULE);
    emit(&repo);
    let run = repo.tool(&["rules"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.contains("1 graph rule declared; graph measures")
            && run.stdout.contains("not here"),
        "{}",
        run.output()
    );
    let json = outcome(&repo.tool(&["rules", "--format", "json"]));
    let rules = json.get("data").get("rules");
    assert_eq!(*rules.get("graph_rules"), number("1"));
    assert!(
        rules.get("note").text().contains("registry compiles"),
        "{rules:?}"
    );
    // Второе правило графа: число правильно во множественном числе, а нарушений по-прежнему нет.
    repo.write("doc/rule/r-acyclic.rs", ACYCLIC_RULE);
    emit(&repo);
    let two = repo.tool(&["rules"]);
    assert_eq!(two.code, 0, "{}", two.output());
    assert!(
        two.stdout.contains("2 graph rules declared; "),
        "{}",
        two.output()
    );
}

/// Команда не выполняет прочие шаги калитки: устаревший `AGENTS.md` калитку роняет, а правила
/// чисты, и `rules` говорит о правилах.
#[test]
fn no_other_gate_step_runs() {
    let repo = repo("rules-cmd-only-rules");
    repo.write("AGENTS.md", "# Agent directives\n\nстарое\n");
    let gate = repo.tool(&["gate"]);
    assert!(
        gate.verdict().ends_with("[directives-stale]"),
        "{}",
        gate.output()
    );
    let run = repo.tool(&["rules"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(
        run.verdict(),
        "RULES OK (2 members checked)",
        "{}",
        run.output()
    );
}

/// Лишний аргумент — отказ использования с кодом 2, а не молчаливая проверка.
#[test]
fn an_extra_argument_is_a_usage_refusal() {
    let repo = repo("rules-cmd-usage");
    let run = repo.tool(&["rules", "alpha"]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(run.verdict().contains("[usage]"), "{}", run.output());
}

/// Таблица команд одна: справка называет `rules` чтением (не мутирует), с классом стоимости и
/// исходом в ответе; метка про меры графа стоит в назначении.
#[test]
fn help_lists_the_command_as_a_read_only_outcome() {
    let repo = repo("rules-cmd-help");
    let help = repo.tool(&["help", "--format", "json"]);
    let json = parse(help.stdout.trim());
    let entry = json
        .get("commands")
        .list()
        .iter()
        .find(|entry| entry.get("command").text() == "rules")
        .unwrap_or_else(|| panic!("help omits rules:\n{}", help.output()));
    assert_eq!(*entry.get("mutates"), Json::Bool(false));
    assert_eq!(entry.get("cost").text(), "registry");
    assert_eq!(entry.get("answer").text(), "outcome");
    assert!(entry.get("purpose").text().contains("graph"), "{entry:?}");
}
