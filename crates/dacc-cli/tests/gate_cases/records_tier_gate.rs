//! Ярус записей калитки (ADR-2026-077, работа w-gate-records-tier): шаги
//! формы и свежести, сборка реестра и проверки реестра и крейтов, которые от
//! него зависят; атаки и пробы кода не идут. Прогоны настоящие, на пробном
//! рабочем пространстве, где реестр `doc` (пакет `reg`) — член: `app` зависит
//! от него, `devapp` — dev-зависимостью, `other` не зависит.
//!
//! Ярус просит хук флагом `--records-tier`. Всё, что калитка не может
//! выполнить в этом ярусе, — команда проекта, нечитаемые метаданные, реестр
//! вне рабочего пространства, флаг `--commit-tier` — уходит на обычный ярус
//! коммита, и вердикт называет тот, что шёл.
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use crate::common;

use common::json::{parse, Json};
use common::tier::{
    detached_registry, workspace, APP, CLIPPY_FAIL, FAILING_TEST, OTHER_TEST, REG, STARTED,
};
use common::{Run, TempRepo};

const REGISTRY_ASKS: [&str; 2] = ["gate", "--records-tier"];

fn records(repo: &TempRepo) -> Run {
    repo.tool(&REGISTRY_ASKS)
}

/// Машинный вердикт прогона: строка JSON калитки.
fn structured(repo: &TempRepo, args: &[&str]) -> Json {
    let mut all = vec!["gate"];
    all.extend_from_slice(args);
    all.extend(["--format", "json"]);
    let run = repo.tool(&all);
    let line = run
        .stdout
        .lines()
        .find(|line| line.starts_with("{\"ok\""))
        .unwrap_or_else(|| panic!("no verdict line in:\n{}", run.output()));
    parse(line)
}

/// Отказ калитки на шаге, чей текст начинается с `step`.
fn refused_at(run: &Run, step: &str) {
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with(&format!("GATE FAIL: {step}")),
        "{}",
        run.output()
    );
}

/// Рабочее пространство, закоммиченное мимо хуков: калитка судит рабочее
/// дерево, но журнал и сверка с HEAD требуют репозитория с коммитом.
fn committed(name: &str) -> TempRepo {
    let repo = workspace(name);
    repo.write(".gitignore", "target/\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "база"]);
    repo
}

#[test]
fn the_records_tier_checks_the_registry_and_its_dependents_only() {
    let repo = committed("tier-gate-pass");
    // Проваленный тест независимого члена: ярус записей его не запускает.
    repo.write("other/tests/fine.rs", FAILING_TEST);
    let run = records(&repo);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE OK (records tier: "),
        "{}",
        run.verdict()
    );
    assert!(
        run.verdict().contains("checked: app, devapp, reg"),
        "{}",
        run.verdict()
    );
    // Атаки и проба кодов не идут: у них нет журналов.
    for log in ["attacks.log", "probe-build", "msrv-check.log"] {
        assert!(
            !repo.path("target/gate-tree").join(log).exists(),
            "{log} exists: the records tier ran a step it does not own"
        );
    }
    assert!(!repo.path("target/gate-tree-attacks").exists());
    // Контроль: обычный ярус коммита тот же тест запускает и отказывает.
    let commit = repo.tool(&["gate"]);
    refused_at(&commit, "cargo nextest run --all-targets");
}

#[test]
fn the_verdict_names_the_tier_in_prose_and_in_json() {
    let repo = committed("tier-gate-verdict");
    let verdict = structured(&repo, &["--records-tier"]);
    assert!(verdict.get("ok").flag());
    assert_eq!(verdict.get("tier").text(), "records");
    assert_eq!(
        verdict
            .get("packages")
            .list()
            .iter()
            .map(Json::text)
            .collect::<Vec<_>>(),
        ["app", "devapp", "reg"]
    );
    // Каждый шаг яруса пройден или назван невыполненным, и их сумма — итог.
    let skipped = if verdict.keys().contains(&"skipped") {
        verdict.get("skipped").list().len()
    } else {
        0
    };
    let passed = verdict.get("passed").number().expect("passed");
    let total = verdict.get("total").number().expect("total");
    assert_eq!(passed + skipped, total, "{verdict:?}");
    // Ярус записей не называет атаки и тулчейн: их он не проверял.
    for key in ["attacks", "msrv", "msrv_attacks", "journal_only"] {
        assert!(!verdict.keys().contains(&key), "{key} in {verdict:?}");
    }
    // Вердикт обычного яруса не меняется ни на байт: ни яруса, ни пакетов.
    let ordinary = structured(&repo, &["--commit-tier"]);
    assert!(ordinary.get("ok").flag());
    assert!(!ordinary.keys().contains(&"tier"), "{ordinary:?}");
    assert!(!ordinary.keys().contains(&"packages"), "{ordinary:?}");
    assert!(ordinary.keys().contains(&"attacks"), "{ordinary:?}");
}

#[test]
fn a_failure_in_the_registry_refuses_the_records_tier() {
    let repo = committed("tier-gate-registry");
    repo.write("doc/lib.rs", CLIPPY_FAIL);
    refused_at(&records(&repo), "cargo clippy -D warnings");
    repo.write("doc/lib.rs", REG);
    repo.write("doc/tests/broken.rs", FAILING_TEST);
    refused_at(&records(&repo), "cargo nextest run --all-targets");
    repo.write("doc/tests/broken.rs", OTHER_TEST);
    repo.write("doc/lib.rs", &format!("//! See [`missing`].\n{REG}"));
    refused_at(&records(&repo), "cargo doc -D warnings");
    // Форматирование: ярус записей его не пропускает.
    repo.write(
        "doc/lib.rs",
        "//! Registry probe.\npub fn value()->u32{1}\n",
    );
    refused_at(&records(&repo), "cargo fmt --check");
    // Контроль: починенное дерево проходит.
    repo.write("doc/lib.rs", REG);
    let run = records(&repo);
    assert_eq!(run.code, 0, "{}", run.output());
}

#[test]
fn a_failure_in_a_dependent_refuses_the_records_tier() {
    let repo = committed("tier-gate-dependents");
    repo.write(
        "app/src/lib.rs",
        "//! Consumer.\n\n/// Значение.\npub fn doubled() -> u32 {\n    return reg::value() * 2;\n}\n",
    );
    refused_at(&records(&repo), "cargo clippy -D warnings");
    repo.write("app/src/lib.rs", APP);
    repo.write("app/tests/doubled.rs", FAILING_TEST);
    refused_at(&records(&repo), "cargo nextest run --all-targets");
    // Зависимость в [dev-dependencies] тоже входит в замыкание.
    repo.write("app/tests/doubled.rs", common::tier::APP_TEST);
    repo.write("devapp/tests/value.rs", FAILING_TEST);
    refused_at(&records(&repo), "cargo nextest run --all-targets");
    // Контроль: нарушение независимого члена ярус записей не видит.
    repo.write("devapp/tests/value.rs", common::tier::DEVAPP_TEST);
    repo.write("other/tests/fine.rs", FAILING_TEST);
    repo.write(
        "other/src/lib.rs",
        "//! Other.\n\n/// Значение.\npub fn f() -> u32 {\n    return 1;\n}\n",
    );
    let run = records(&repo);
    assert_eq!(run.code, 0, "{}", run.output());
}

#[test]
fn a_broken_record_is_refused_by_the_shape_steps_and_by_the_registry_build() {
    let repo = committed("tier-gate-broken-record");
    // Ссылка в никуда в тексте записи — шаг ссылок markdown.
    repo.write(
        "doc/adr/note.md",
        "# Решение\n\nСм. [запись](missing.md).\n",
    );
    refused_at(&records(&repo), "relative links in markdown");
    repo.write("doc/adr/note.md", "# Решение\n");
    // Запись, ссылающаяся на несуществующую запись, — сборка реестра.
    repo.write(
        "doc/work/w-1.rs",
        "pub fn link() -> u32 {\n    crate::adr::missing()\n}\n",
    );
    repo.write(
        "doc/lib.rs",
        &format!("{REG}\ninclude!(\"work/w-1.rs\");\n"),
    );
    refused_at(&records(&repo), "cargo clippy -D warnings");
}

#[test]
fn the_steps_of_form_and_freshness_run_before_the_records_tier_builds_anything() {
    let repo = committed("tier-gate-shape");
    // Директивы агентов устарели: шаг свежести отказывает до сборки.
    repo.write("AGENTS.md", "# устарело\n");
    refused_at(&records(&repo), "directives: AGENTS.md is stale");
    repo.git(&["checkout", "-q", "--", "."]);
    repo.git(&["clean", "-fdq", "AGENTS.md"]);
    // Снимок рабочего пространства устарел.
    repo.write(
        "doc/workspace.tsv",
        "# снимок\nstale\t.\t-\tlints=none\tbuild=no\tdeps=\n",
    );
    refused_at(&records(&repo), "workspace: doc/workspace.tsv is stale");
    std::fs::remove_file(repo.path("doc/workspace.tsv")).expect("снимок убран");
    // Журнал переписан, а не дописан.
    repo.write("doc/journal.toml", &format!("{STARTED}\n"));
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "журнал"]);
    repo.write("doc/journal.toml", "# переписано\n");
    refused_at(&records(&repo), "journal differs from history");
}

#[test]
fn the_flag_commit_tier_turns_the_records_tier_off() {
    let repo = committed("tier-gate-flag");
    repo.write("other/tests/fine.rs", FAILING_TEST);
    // Просьба хука и запрет вместе: запрет главнее.
    let run = repo.tool(&["gate", "--records-tier", "--commit-tier"]);
    refused_at(&run, "cargo nextest run --all-targets");
    assert!(!run.stdout.contains("records tier"), "{}", run.output());
    // Без просьбы калитка и так идёт обычным ярусом.
    let run = repo.tool(&["gate", "--commit-tier"]);
    refused_at(&run, "cargo nextest run --all-targets");
    let run = repo.tool(&["gate"]);
    refused_at(&run, "cargo nextest run --all-targets");
}

#[test]
fn a_project_command_keeps_the_commit_tier() {
    let repo = committed("tier-gate-command");
    repo.write(
        "dacc.toml",
        "doctest_floor = \"0\"\ngate_command = \"false\"\n",
    );
    let run = records(&repo);
    // Команда проекта идёт и отказывает: ярус записей её не знает.
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(
        run.verdict(),
        "GATE FAIL: project command: false (code 1) [step-failed]",
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("records tier: gate_command is set"),
        "{}",
        run.output()
    );
}

#[test]
fn a_registry_outside_the_workspace_keeps_the_commit_tier() {
    let repo = detached_registry("tier-gate-detached");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "база"]);
    let run = records(&repo);
    // Обычный ярус видит проваленный тест корневого пакета.
    refused_at(&run, "cargo nextest run --all-targets");
    assert!(
        run.stdout.contains("records tier: ") && run.stdout.contains("not a member"),
        "{}",
        run.output()
    );
}

#[test]
fn unreadable_metadata_keeps_the_commit_tier() {
    let repo = committed("tier-gate-metadata");
    let cargo = common::fake_cargo::FakeCargo::new(&repo);
    // Метаданные не JSON; остальные вызовы cargo подставной скрипт принимает.
    let run = cargo.tool(&repo.root, &REGISTRY_ASKS, "bad-json", &[]);
    assert!(
        run.stdout.contains("records tier: "),
        "the tier did not say why it was not used:\n{}",
        run.output()
    );
    // Обычный ярус: тесты всего рабочего пространства, а не пакетов реестра.
    assert!(
        cargo.args().contains(&"--workspace".to_owned()),
        "{:?}",
        cargo.args()
    );
    assert!(
        !cargo.args().contains(&"-p".to_owned()),
        "{:?}",
        cargo.args()
    );
    assert!(
        !run.stdout.contains("GATE OK (records tier"),
        "{}",
        run.output()
    );
}

#[test]
fn a_dependents_list_that_cannot_be_read_keeps_the_commit_tier() {
    let repo = committed("tier-gate-packages");
    let cargo = common::fake_cargo::FakeCargo::new(&repo);
    // Подставные метаданные не называют ни одного члена: реестра среди них нет.
    let run = cargo.tool(&repo.root, &REGISTRY_ASKS, "", &[]);
    assert!(run.stdout.contains("not a member"), "{}", run.output());
    assert!(
        cargo.args().contains(&"--workspace".to_owned()),
        "{:?}",
        cargo.args()
    );
}

#[test]
fn the_request_for_the_commit_tier_does_not_reach_the_steps_of_the_gate() {
    // `DACC_COMMIT_TIER` просит хук о ярусе коммита; тесты проекта и вложенные
    // хуки под калиткой унаследовали бы его и приняли за просьбу о своём коммите.
    let repo = committed("tier-gate-env");
    let cargo = common::fake_cargo::FakeCargo::new(&repo);
    cargo.tool(&repo.root, &["gate"], "", &[("DACC_COMMIT_TIER", "1")]);
    assert_eq!(
        cargo.env("DACC_COMMIT_TIER"),
        "unset",
        "{:?}",
        cargo.record()
    );
}
